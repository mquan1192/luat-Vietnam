#!/usr/bin/env python3
"""Tách biển báo và vạch kẻ đường từ bản Word của QCVN 41:2024/BGTVT (Thông tư 51/2024/TT-BGTVT).

Công báo đăng quy chuẩn thành 5 phần, mỗi phần một file .doc. Hình màu và chữ nằm đúng thứ tự trong
file Word, nên mỗi hình được ghép với mã biển ghi ngay dưới nó. Bản PDF chỉ có hình đen trắng.

    python3 -I tools/bien_bao.py <thư mục chứa 5 file .doc>

Thư mục cần các file có tên và SHA-256 ghi ở raw/congbao/43387/meta.json (hoặc 1.doc, 3.doc... trùng
băm). Ghi data/giao-thong/bien-bao.json và data/giao-thong/hinh/*.webp. Chỗ nào không ghép được hình
với mã thì báo lỗi và không ghi gì. Cần LibreOffice (soffice), pdftoppm và Pillow.
"""
import hashlib
import io
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import unicodedata
import zipfile
from concurrent.futures import ThreadPoolExecutor
from xml.etree import ElementTree

from PIL import Image, ImageChops

ROOT = pathlib.Path(__file__).resolve().parent.parent
RA = ROOT / "data/giao-thong"
W = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"
A = "{http://schemas.openxmlformats.org/drawingml/2006/main}"
ANH = "\x01"

# Chữ quy chuẩn in nhầm, đối chiếu với phần lời của chính mục đó.
SUA_CHU = {
    "Biển số R.413p": "Biển số R.412p",
    "Biển số I.453c": "Biển số IE.453c",
    "Biển số 219": "Biển số W.219",
    "Biển sốR.302": "Biển số R.302",
    "E.42 F Biển số": "E.42 Biển số",
    "Biến số I.449": "Biển số I.449",
    # Phân số trong Word mất dấu gạch khi lấy chữ; bản PDF in V²W trên 155.
    "V²W155": "L = V²W / 155",
}
SYM = {"a3": "≤", "b3": "≥", "3e": ">", "c6": "Ø"}
MU = {"o": "°", "2": "²", "3": "³"}
MA = r"(?:DP|IE|S\.H|S\.G|R\.E|[PWRIS])[.,]? ?\d+(?:\.\d+)?[a-zđ]?"


def loi(s):
    sys.exit("Lỗi: " + s)


def doc_sang_docx(f, tam):
    subprocess.run(
        ["soffice", f"-env:UserInstallation=file://{tam}/lo-{f.stem[:1]}{abs(hash(f.name))}",
         "--headless", "--convert-to", "docx", "--outdir", str(tam / f.stem), str(f)],
        check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=280)
    return next((tam / f.stem).glob("*.docx"))


class Phan:
    """Một phần Công báo: các dòng chữ, hình đánh dấu bằng ANH + số thứ tự trong `hinh`."""

    def __init__(self, f):
        self.z = zipfile.ZipFile(f)
        r = ElementTree.fromstring(self.z.read("word/_rels/document.xml.rels"))
        self.rel = {x.get("Id"): x.get("Target") for x in r}
        self.hinh = []  # (tên file trong docx, khung cắt)
        self.dong = []  # (chữ, trong bảng)
        self._khoi(ElementTree.fromstring(self.z.read("word/document.xml")).find(W + "body"), False)

    def _di(self, e, out):
        t = e.tag.rsplit("}", 1)[-1]
        if t == "Fallback":
            return
        if t == "r":
            v = e.find(f"{W}rPr/{W}vertAlign")
            if v is not None and v.get(W + "val") == "superscript":
                con = []
                for c in e:
                    self._di(c, con)
                out += [MU.get(x.strip(), x) for x in con]
                return
        if t == "t":
            out.append(e.text or "")
        elif t == "sym":
            k = e.get(W + "char").lower()[-2:]
            if k not in SYM:
                loi(f"ký tự Symbol {k} chưa có trong bảng SYM")
            out.append(SYM[k])
        elif t in ("br", "tab"):
            out.append(" ")
        elif t == "blipFill":
            b = e.find(A + "blip")
            c = e.find(A + "srcRect")
            rid = b is not None and next((v for k, v in b.attrib.items() if k.endswith("}embed")), None)
            if rid:
                cat = tuple(int((c.get(k) if c is not None else None) or 0) for k in "ltrb")
                self._them(self.rel[rid], cat, out)
            return
        elif t == "imagedata":
            rid = next((v for k, v in e.attrib.items() if k.endswith("}id")), None)
            if rid:
                self._them(self.rel[rid], (0, 0, 0, 0), out)
        for c in e:
            self._di(c, out)

    def _them(self, ten, cat, out):
        self.hinh.append((ten, cat))
        out.append(f"{ANH}{len(self.hinh) - 1}{ANH}")

    def _khoi(self, e, bang):
        for c in e:
            if c.tag == W + "p":
                o = []
                self._di(c, o)
                s = re.sub(r"\s+", " ", unicodedata.normalize("NFC", "".join(o))).strip()
                for a, b in SUA_CHU.items():
                    s = s.replace(a, b)
                if s:
                    self.dong.append((s, bang))
            else:
                self._khoi(c, bang or c.tag == W + "tbl")


def ma_gon(m):
    return re.sub(r"\s+", "", m)


def cac_ma(s):
    """Mọi mã biển trong câu, mở cả dạng rút gọn "W.201 (a,b)"."""
    ra = []
    for m in re.finditer(rf"({MA})(?:\s*\(([a-zđ](?:\s*,\s*[a-zđ])*)\))?", s):
        goc = ma_gon(m[1])
        ds = [goc + x.strip() for x in m[2].split(",")] if m[2] and goc[-1].isdigit() else [goc]
        ra += [x for x in ds if x not in ra]
    return ra


def la_chu_thich(s):
    """Dòng chỉ gồm mã các hình ngay trên: 'a) Biển số P.123a b) Biển số P.123b'."""
    con = re.sub(rf"(?:[a-zđ]\)\s*)?(?:Hình [A-Z]\.\d+[a-z]? - )?Biển số {MA}", "", s)
    return re.fullmatch(r"[\s.;,]*", con) is not None


def ten_bien(ds):
    """Mã -> tên trong ngoặc kép đứng ngay sau mã. Tên ghi cho đúng một mã được ưu tiên hơn tên cả bộ."""
    ten, bo = {}, {}
    for s in ds:
        for m in re.finditer(
            rf"({MA}(?:\s*\([a-zđ, ]+\))?(?:\s+và\s+{MA})*)\s*[.:]?\s*(?:báo hiệu đoạn )?[\"“”]\s*([^\"“”]+?)\s*[\"“”]", s
        ):
            xs = cac_ma(m[1])
            for x in xs:
                (ten if len(xs) == 1 else bo).setdefault(x, m[2][0].upper() + m[2][1:])
    return {**bo, **ten}


def ta_bien(ds):
    """Mã -> lời tả riêng ở dòng '- Biển số R.301a: các xe chỉ được đi thẳng;'."""
    ta = {}
    for s in ds:
        m = re.fullmatch(rf"- Biển số ({MA})\s*:? ([^\"“”:]{{4,120}}?)[;.]", s)
        if m and not m[2].startswith("hoặc"):
            ta[ma_gon(m[1])] = m[2][0].upper() + m[2][1:]
    return ta


MOC = [
    (re.compile(r"^([B-F]\.\d+[a-z]?)\.? +(.+)"), "bien"),
    (re.compile(r"^(47\.\d+)\. +(.+)"), "cao-toc"),
    (re.compile(r"^(?:[a-zđ]\. )?(Vạch) (?:số )?(\d\.\d+)\.? ?: *(.+)"), "vach"),
    (re.compile(r"^([b-g])\. ((?:Sử dụng|Bố trí|Minh họa|Một số loại) .+)"), "vach"),
    (re.compile(r"^(G2\.9)\. (.+)"), "vach"),
]


def tach(phan):
    muc, cur, cho = [], None, []
    bo, g, ngat = True, "", False

    def gan(ma, chu=""):
        """Ghép các hình đang chờ với các mã vừa đọc."""
        nonlocal cho
        n = len(cho)
        if not n:
            return
        if len(ma) == n:
            nhom = [([x], [m]) for x, m in zip(cho, ma)]
        elif n == 1 or len(ma) <= 1:
            nhom = [([x], ma) for x in cho]
        elif n % len(ma) == 0:
            k = n // len(ma)
            nhom = [([x], [m]) for i, m in enumerate(ma) for x in cho[i * k:(i + 1) * k]]
        else:
            loi(f"{cur['so']}: {n} hình nhưng {len(ma)} mã ({chu})")
        for (x,), m in nhom:
            cur["hinh"].append({"anh": x, "ma": m, "chu": chu})
        cho = []

    for p, (s, bang) in ((p, d) for p in phan for d in p.dong):
        # Chân và đầu mỗi số Công báo chen giữa hai phần.
        if s.startswith("(Xem tiếp Công báo"):
            ngat = True
        if ngat:
            ngat = not s.startswith("(Tiếp theo Công báo")
            continue
        if re.fullmatch(r"Phụ lục [B-Z]", s) or s.startswith("Điều 47."):
            if cho:
                gan([])
            cur, bo = None, s[-1] not in "BCDEFG" and not s.startswith("Điều 47.")
            continue
        mg = re.match(r"(G[34]|G\d\.\d)\. ", s)
        if mg:
            g = mg[1]
        if g != "G2.9" and re.match(r"(CHƯƠNG \d|Điều 48\.|G\d?\.?\d|g\. Màu sắc|\d\.\d+\.? |G[1-9]\.)", s) or re.match(r"G3\.", s):
            if cho and cur:
                gan([])
            cur = None
            continue
        if bo:
            continue
        if not bang:
            for r, loai in MOC:
                m = r.match(s)
                if m and loai == "vach" and not g:
                    m = None
                if m and not (loai == "cao-toc" and re.match(r"47\.\d+\.\d", s)):
                    if cho and cur:
                        gan([])
                    so, td = (f"Vạch {m[2]}", m[3]) if m[1] == "Vạch" else (m[1], m[2])
                    if len(so) == 1:
                        so = g + so
                    cur = {"so": so, "loai": loai, "can": g if loai == "vach" else so,
                           "tieu_de": td[0].upper() + td[1:].rstrip("."), "noi": [], "hinh": [], "bang": False}
                    muc.append(cur)
                    break
            else:
                m = None
            if m:
                continue
        if cur is None:
            continue
        ds = [(p, int(x)) for x in re.findall(f"{ANH}(\\d+){ANH}", s)]
        chu = re.sub(f"{ANH}\\d+{ANH}", " ", s).strip(" .")
        if ds:
            if cho and cur["loai"] == "vach":
                gan([])
            cho += [x for x in ds if x not in cho]
            continue
        if bang and not la_chu_thich(chu):
            cur["bang"] = True
            continue
        if re.match(r"Hình [A-Z0-9]", chu) and not la_chu_thich(chu):
            for h in cur["hinh"]:
                h["chu"] = h["chu"] or chu
            truoc = len(cur["hinh"])
            gan(cac_ma(chu) if cur["loai"] != "vach" else [], chu)
            for h in cur["hinh"][truoc:]:
                h["chu"] = chu
        elif cho and la_chu_thich(chu):
            gan(cac_ma(chu))
        elif re.fullmatch(r"(và “.+”|có tốc độ xe chạy (thấp|cao)|cùng chiều)", chu) and cur["hinh"]:
            # Dòng thứ hai của chú thích hình.
            cu = cur["hinh"][-1]["chu"]
            for h in cur["hinh"]:
                h["chu"] = f"{cu} {chu}" if h["chu"] == cu else h["chu"]
        elif re.match(r"(Hình [A-Z]\.\d+[a-z]? - Biển số|Đơn vị|Chú dẫn|Biển có |Bảng |có tốc độ khác|kết thúc đường cao tốc$|\(?[Vv]í dụ: Biển)", chu):
            pass
        elif cur["loai"] == "cao-toc" and re.match(r"([a-d]\) )?(Biển|Hướng)", chu) and cho:
            m = cac_ma(chu)
            if len(m) == len(cho) or len(m) == 1:
                gan(m, "")
        else:
            cur["noi"].append(chu if chu[-1] in ".;:!" else chu + ".")
    if cho:
        gan([])
    return muc


def cat_vien(im):
    im = im.convert("RGB")
    d = ImageChops.difference(im, Image.new("RGB", im.size, "white")).convert("L")
    b = d.point(lambda v: 255 if v > 24 else 0).getbbox()
    return im.crop(b) if b else im


def tach_dai(im, n):
    """Cắt một dải gồm n biển đứng cạnh nhau tại n - 1 khoảng trắng rộng nhất."""
    x = ImageChops.difference(im, Image.new("RGB", im.size, "white")).convert("L").point(lambda v: 255 if v > 40 else 0)
    cot = [x.crop((c, 0, c + 1, im.height)).getbbox() is None for c in range(im.width)]
    khe, dau = [], None
    for c, t in enumerate(cot + [False]):
        if t and dau is None:
            dau = c
        elif not t and dau is not None:
            khe.append((c - dau, dau, c))
            dau = None
    khe = sorted(sorted(khe, reverse=True)[:n - 1], key=lambda k: k[1])
    if len(khe) != n - 1:
        return None
    moc = [0] + [(a + b) // 2 for _, a, b in khe] + [im.width]
    return [cat_vien(im.crop((a, 0, b, im.height))) for a, b in zip(moc, moc[1:])]


def lay_hinh(p, i, tam):
    ten, (l, t, r, b) = p.hinh[i]
    d = p.z.read("word/" + ten)
    if ten.endswith(("wmf", "emf")):
        g = tam / hashlib.sha256(d).hexdigest()[:12]
        im = Image.open(str(g) + ".png")
    else:
        im = Image.open(io.BytesIO(d))
        if im.mode in ("RGBA", "LA", "P"):
            im = im.convert("RGBA")
            nen = Image.new("RGBA", im.size, "white")
            im = Image.alpha_composite(nen, im)
        w, h = im.size
        c = [max(0, x) / 100000 for x in (l, t, r, b)]
        im = im.crop((int(w * c[0]), int(h * c[1]), int(w * (1 - c[2])), int(h * (1 - c[3]))))
    return cat_vien(im)


def doi_wmf(phan, tam):
    """WMF -> PDF -> PNG 200 dpi, tên theo băm nội dung."""
    ds = {}
    for p in phan:
        for ten, _ in p.hinh:
            if ten.endswith(("wmf", "emf")):
                d = p.z.read("word/" + ten)
                ds[hashlib.sha256(d).hexdigest()[:12]] = (d, ten[-3:])
    fs = []
    for b, (d, duoi) in ds.items():
        fs.append(tam / f"{b}.{duoi}")
        fs[-1].write_bytes(d)
    if fs:
        subprocess.run(["soffice", f"-env:UserInstallation=file://{tam}/lo-wmf", "--headless", "--convert-to",
                        "pdf", "--outdir", str(tam), *map(str, fs)], check=True,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=280)
    for b in ds:
        subprocess.run(["pdftoppm", "-r", "200", "-png", "-singlefile", str(tam / f"{b}.pdf"), str(tam / b)], check=True)


def main():
    if len(sys.argv) != 2:
        loi(__doc__)
    thu = pathlib.Path(sys.argv[1]).resolve()
    meta = json.loads((ROOT / "raw/congbao/43387/meta.json").read_text())
    can = [f["sha256"] for f in meta["files"] if f["name"].endswith(".doc")]
    co = {hashlib.sha256(f.read_bytes()).hexdigest(): f for f in thu.glob("*.doc")}
    if [x for x in can if x not in co]:
        loi(f"{thu} thiếu file .doc đúng băm ghi ở meta.json")
    tam = pathlib.Path(tempfile.mkdtemp(prefix="bien-bao-"))
    try:
        with ThreadPoolExecutor(5) as ex:
            phan = list(ex.map(lambda f: Phan(doc_sang_docx(f, tam)), [co[x] for x in can[:3]]))
        muc = tach(phan)
        doi_wmf(phan, tam)
        # Hình 13 đến 15 (trạm dừng nghỉ) in sau tiêu đề mục 47.8 nhưng thuộc mục 47.7.
        theo = {m["so"]: m for m in muc}
        dung = [h for h in theo["47.8"]["hinh"] if any(x.startswith("IE.456") for x in h["ma"])]
        theo["47.8"]["hinh"] = [h for h in theo["47.8"]["hinh"] if h not in dung]
        theo["47.7"]["hinh"] += dung
        ra, dem = tam / "hinh", {}
        ra.mkdir()
        for m in muc:
            m["ten"] = ten_bien([m["tieu_de"], *m["noi"]])
            goc = ten_bien([m["tieu_de"]])
            ta = ta_bien(m["noi"])
            if m["so"] == "D.15":
                # Lời của mục ghi R.413i đến R.413p, tiêu đề và hình ghi R.412i đến R.412p.
                for x in "ijklmnop":
                    m["ten"][f"R.412{x}"] = m["ten"][f"R.413{x}"]
                m["ghi_chu"] = "Công báo in mã không thống nhất: tiêu đề và hình ghi R.412i đến R.412p, phần lời ghi R.413i đến R.413p."
            hinh = []
            for h in m["hinh"]:
                im = lay_hinh(*h["anh"], tam)
                manh = tach_dai(im, len(h["ma"])) if len(h["ma"]) > 1 else None
                if len(h["ma"]) > 1 and not manh:
                    loi(f"{m['so']}: không cắt được dải hình {h['ma']}")
                for im, ma in zip(manh, ([x] for x in h["ma"])) if manh else [(im, h["ma"])]:
                    toi = 900 if m["loai"] == "vach" else 420
                    im.thumbnail((toi, toi), Image.LANCZOS)
                    t = ma[0] if ma else m["so"].replace("Vạch ", "vach-")
                    t = t.replace(",", "-").replace(".", "-")
                    dem[t] = dem.get(t, 0) + 1
                    ten = f"{t}{'' if dem[t] == 1 else f'_{dem[t]}'}.webp"
                    im.save(ra / ten, "WEBP", quality=84, method=6)
                    hinh.append({"ma": ma[0] if ma else "", "chu": h["chu"], "file": ten, "rong": im.width, "cao": im.height})
                    x = hinh[-1]["ma"]
                    # Biển trong bộ (a, b, c) không có tên riêng thì dùng tên chung của bộ.
                    if x and x not in m["ten"]:
                        chung = m["ten"].get(x.rstrip("abcdefghijklmnopqrstđ")) or next(iter(goc.values()), None)
                        if chung and m["loai"] == "bien":
                            m["ten"][x] = chung
            m["hinh"] = hinh
            co_hinh = {h["ma"] for h in hinh}
            m["ten"] = {k: v for k, v in m["ten"].items() if k in co_hinh}
            m["ta"] = {k: v for k, v in ta.items() if k in co_hinh}
            for k in ("ten", "ta"):
                if not m[k]:
                    del m[k]
            if not m["bang"]:
                del m["bang"]
        j = {
            "quy_chuan": "QCVN 41:2024/BGTVT",
            "id": "congbao-43387",
            "so_ky_hieu": meta["attrs"]["Số, ký hiệu"],
            "url": meta["url"],
            "sha256": can[:3],
            "muc": muc,
        }
        RA.mkdir(parents=True, exist_ok=True)
        if (RA / "hinh").exists():
            shutil.rmtree(RA / "hinh")
        shutil.copytree(ra, RA / "hinh")
        (RA / "bien-bao.json").write_text(json.dumps(j, ensure_ascii=False, indent=1) + "\n")
        n = sum(len(m["hinh"]) for m in muc)
        print(f"{len(muc)} mục, {n} hình, {sum(f.stat().st_size for f in (RA / 'hinh').iterdir()) // 1024} KB")
    finally:
        shutil.rmtree(tam, ignore_errors=True)


if __name__ == "__main__":
    main()
