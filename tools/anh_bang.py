#!/usr/bin/env python3
"""Cắt ảnh các trang có bảng kẻ khung trong bản scan, để hiện cạnh chữ OCR.

Máy nhận dạng chữ đọc bảng scan hay sai số và vỡ cột, nên trang văn bản hiện ảnh trang gốc.
Đọc danh sách văn bản OCR trong data/van-ban, tải PDF từ nguồn (kiểm SHA-256), tìm trang có
khung bảng rồi ghi data/anh-bang/<mã>/<file>-<trang>.webp và data/anh-bang.json.

Chạy từ gốc repo, cần poppler (pdfinfo, pdftoppm), numpy, Pillow:
    python3 -I tools/anh_bang.py --tam /thu/muc/tam [mã văn bản ...]
"""
import argparse
import hashlib
import json
import subprocess
import sys
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from io import BytesIO
from pathlib import Path

import numpy as np
from PIL import Image

DATA = Path("data")
CANH = 1500  # cạnh dài của ảnh, đủ đọc cỡ chữ 9 trên trang A4
# Trang máy đoán sai chiều chữ (mẫu biểu gần như trống, hình vẽ), đã xem bằng mắt: (file, có xoay).
CHIEU = {
    "congbao-22235/1-5": True,
    "congbao-22235/1-7": True,
    "congbao-22235/1-8": True,
    "congbao-22235/1-19": True,
    "congbao-22235/1-45": True,
    "vanban-220541/0-41": False,
}


def van_ban(chon):
    # data/van-ban còn file của bản trùng đã gộp; chỉ lấy văn bản có trong danh mục.
    co = {x["id"] for x in json.loads((DATA / "catalog.json").read_text(encoding="utf-8"))["van_ban"]}
    for f in sorted((DATA / "van-ban").glob("*.json")):
        if f.stem not in co:
            continue
        s = f.read_text(encoding="utf-8")
        if "OCR (tesseract)" not in s:
            continue
        d = json.loads(s)
        if "OCR (tesseract)" not in d.get("ghi_chu", "") or d.get("tinh_trang") == "het_hieu_luc":
            continue
        if not chon or d["id"] in chon:
            yield d


def tai(viec):
    """Tải một PDF; trả None khi không tải được hoặc khác bản đã ghi trong kho."""
    ma, k, url, sha, p = viec
    if not p.exists():
        subprocess.run(["curl", "-sfL", "--proto", "=https", "--max-time", "180", "-o", str(p), url])
    if not p.exists() or hashlib.sha256(p.read_bytes()).hexdigest() != sha:
        print(f"BỎ QUA {ma} file {k}: không tải được hoặc khác SHA-256", file=sys.stderr)
        return None
    return ma, k, p


def so_trang(p):
    r = subprocess.run(["pdfinfo", str(p)], capture_output=True, text=True).stdout
    return next((int(x.split()[1]) for x in r.splitlines() if x.startswith("Pages")), 0)


def doan_dai(a, dai):
    """Các hàng có một đoạn tối gần như liền mạch dài ít nhất `dai`."""
    c = np.cumsum(np.pad(a.astype(np.int32), ((0, 0), (1, 0))), axis=1)
    return (c[:, dai:] - c[:, :-dai]).max(axis=1) >= 0.93 * dai


def so_nhom(m):
    d = np.flatnonzero(m)
    return 0 if len(d) == 0 else 1 + int((np.diff(d) > 6).sum())


def so_doan(b, khe=4):
    """Số đoạn mực theo hàng khi coi khe trắng tới `khe` điểm là liền: chữ chạy dọc theo hàng thì ít đoạn."""
    c = b.copy()
    for i in range(1, khe + 1):
        c[:, i:] |= b[:, :-i]
    return int((c[:, 1:] & ~c[:, :-1]).sum())


def nam_ngang(a, ngang, doc):
    """Bảng in xoay (chữ chạy dọc trang): bỏ đường kẻ và dòng đầu trang rồi so số đoạn theo hai chiều."""
    b = a.copy()
    for m, truc in ((ngang, 0), (doc, 1)):
        for i in np.flatnonzero(m):
            v = slice(max(0, i - 1), i + 2)
            if truc == 0:
                b[v, :] = False
            else:
                b[:, v] = False
    h = b.shape[0]
    b = b[int(h * 0.09) : int(h * 0.95)]
    return so_doan(b.T) < 0.9 * so_doan(b)


def mot_trang(viec):
    p, n, ra = viec
    r = subprocess.run(["pdftoppm", "-r", "90", "-gray", "-f", str(n), "-l", str(n), str(p)], capture_output=True)
    if not r.stdout:
        return None
    goc = np.array(Image.open(BytesIO(r.stdout))) < 150
    a = goc | np.roll(goc, 1, 0) | np.roll(goc, 1, 1)
    h, w = a.shape
    giua = (slice(int(h * 0.03), int(h * 0.97)), slice(int(w * 0.03), int(w * 0.97)))
    a, goc = a[giua], goc[giua]
    ngang, doc = doan_dai(a, int(w * 0.35)), doan_dai(a.T, int(h * 0.08))
    if so_nhom(ngang) < 3 or so_nhom(doc) < 3:
        return None
    xoay = CHIEU.get(f"{ra.parent.name}/{ra.stem}")
    if xoay is None:
        xoay = nam_ngang(goc, ngang, doc)
    r = subprocess.run(
        ["pdftoppm", "-scale-to", str(CANH), "-gray", "-f", str(n), "-l", str(n), str(p)], capture_output=True
    )
    im = Image.open(BytesIO(r.stdout)).convert("L")
    if xoay:
        im = im.rotate(-90, expand=True)
    # Bốn mức xám, nền giấy về trắng: nét chữ vẫn mịn mà ảnh nhẹ bằng một nửa ảnh nén mất dữ liệu.
    im = im.point(lambda v: 255 if v > 190 else 170 if v > 135 else 85 if v > 80 else 0).convert("RGB")
    ra.parent.mkdir(parents=True, exist_ok=True)
    im.save(ra, "WEBP", lossless=True, method=6)
    return {"tep": ra.name, "trang": n, "rong": im.width, "cao": im.height}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--tam", required=True, type=Path, help="thư mục tạm chứa PDF tải về")
    ap.add_argument("ma", nargs="*")
    o = ap.parse_args()
    o.tam.mkdir(parents=True, exist_ok=True)
    viec = []
    for d in van_ban(set(o.ma)):
        for k, f in enumerate(d["nguon"].get("files", [])):
            if ".pdf" in f["url"].lower() or f["name"].lower().endswith(".pdf"):
                viec.append((d["id"], k, f["url"], f.get("sha256"), o.tam / f"{d['id']}-{k}.pdf"))
    with ThreadPoolExecutor(6) as e:
        co = [x for x in e.map(tai, viec) if x]
    f_ra = DATA / "anh-bang.json"
    ket = json.loads(f_ra.read_text(encoding="utf-8")) if o.ma and f_ra.exists() else {}
    for ma in o.ma:
        ket.pop(ma, None)
    J, chu = [], []
    for ma, k, p in co:
        for n in range(1, so_trang(p) + 1):
            J.append((p, n, DATA / "anh-bang" / ma / f"{k}-{n}.webp"))
            chu.append((ma, k))
    with ProcessPoolExecutor() as e:
        for (ma, k), r in zip(chu, e.map(mot_trang, J, chunksize=4)):
            if r:
                ket.setdefault(ma, []).append({"file": k, **r})
    f_ra.write_text(json.dumps(dict(sorted(ket.items())), ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"{len(ket)} văn bản, {sum(map(len, ket.values()))} trang có bảng")


if __name__ == "__main__":
    main()
