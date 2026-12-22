#!/usr/bin/env python3
"""Nạp bản sao công khai của Cơ sở dữ liệu quốc gia về pháp luật (vbpl.vn) vào kho.

Máy thu thập không đọc trực tiếp vbpl.vn được (HTTP 403, trang kiểm tra chống bot; không vượt). Bộ dữ
liệu `th1nhng0/vietnamese-legal-documents` trên Hugging Face (giấy phép CC BY 4.0) là bản chụp của
vbpl.vn, tải được bình thường. Công cụ lấy từ đó hai thứ:

1. Tình trạng hiệu lực của văn bản trung ương -> data/vbpl/tinh-trang.tsv (vào git, `luat build` đọc).
2. Toàn văn của văn bản trung ương còn hiệu lực mà kho chưa có, hoặc có số hiệu nhưng chưa có nội dung
   -> raw/vbpl/<mã>/ (meta.json vào git, noi-dung.html chỉ ở máy thu thập).

    pip install duckdb
    python3 tools/vbpl_nap.py                    # tải bản mới nếu bộ dữ liệu đã đổi, rồi nạp
    python3 tools/vbpl_nap.py --chi-tinh-trang   # chỉ mục 1 (tải khoảng 15 MB)
    python3 tools/vbpl_nap.py --loai "Quyết định"
    python3 tools/vbpl_nap.py --bu-goc           # dựng lại noi-dung.html cho văn bản gói goi/ chưa có

Sau đó chạy `luat build`. Chạy lại không tải, không ghi đè văn bản đã nạp.
"""
import argparse
import collections
import datetime
import hashlib
import html
import json
import os
import re
import sys
import unicodedata
import urllib.request

BO = "th1nhng0/vietnamese-legal-documents"
GOC = f"https://huggingface.co/datasets/{BO}"
API = f"https://huggingface.co/api/datasets/{BO}"
TEN_NGUON = "CSDL quốc gia về pháp luật (vbpl.vn), qua bản sao công khai trên Hugging Face"
LOAI = [
    "Luật", "Bộ luật", "Pháp lệnh", "Nghị định", "Nghị quyết", "Nghị quyết liên tịch", "Chỉ thị",
    "Thông tư", "Thông tư liên tịch",
]
TRUNG_UONG = ("Trung ương", "Toàn quốc")
MA_TINH_TRANG = {
    "Còn hiệu lực": "con",
    "Hết hiệu lực một phần": "het_mot_phan",
    "Hết hiệu lực toàn bộ": "het",
    "Chưa có hiệu lực": "chua",
    "Ngưng hiệu lực": "ngung",
    "Ngưng hiệu lực một phần": "ngung_mot_phan",
    "Không còn phù hợp": "khong_phu_hop",
}
CO_DAU = set("ăâđêôơưàáảãạằắẳẵặầấẩẫậèéẻẽẹềếểễệìíỉĩịòóỏõọồốổỗộờớởỡợùúủũụừứửữựỳýỷỹỵ")
KY_TEN = re.compile(
    r"Nơi nhận|KT\.|TM\.|TL\.|\./\.|BỘ TRƯỞNG|CHỦ TỊCH|CHỦ NHIỆM|THỦ TƯỚNG|THỐNG ĐỐC|TỔNG CỤC TRƯỞNG|CHÁNH ÁN|VIỆN TRƯỞNG|"
    r"Đã ký|hiệu lực thi hành|vướng mắc|bãi bỏ"
)


def chuan_so(s):
    """Số hiệu để so sánh: in hoa, NFC, bỏ khoảng trắng, bỏ số 0 đầu."""
    s = unicodedata.normalize("NFC", s or "").upper().replace("Ð", "Đ").strip("'’` ")
    return re.sub(r"^0+(?=\d)", "", re.sub(r"\s+", "", s))


def ngay_iso(s):
    m = re.fullmatch(r"(\d{1,2})/(\d{1,2})/(\d{4})", (s or "").strip())
    if not m:
        return ""
    d, t, n = map(int, m.groups())
    try:
        return datetime.date(n, t, d).isoformat() if 1900 < n < 2100 else ""
    except ValueError:
        return ""


def chu_thuan(h):
    """Chữ trong HTML, mỗi khối một dòng (chỉ để kiểm độ đầy đủ; phần tách điều do Rust làm)."""
    h = re.sub(r"(?is)<(script|style|title|head)\b.*?</\1>", " ", h)
    h = re.sub(r"\s+", " ", h)
    h = re.sub(r"(?i)</?(p|div|br|tr|li|h\d|table)\b[^>]*>", "\n", h)
    t = html.unescape(re.sub(r"<[^>]+>", "", h)).replace("\xa0", " ")
    return unicodedata.normalize("NFC", t)


def du_noi_dung(t):
    """(đủ hay không, lý do). Trang vbpl.vn nhiều khi chỉ có vài dòng, toàn văn nằm ở file đính kèm."""
    chu = [c for c in t.lower() if c.isalpha()]
    tu = len(t.split())
    if tu < 150:
        return False, "quá ngắn"
    if sum(c in CO_DAU for c in chu) < 0.12 * len(chu):
        return False, "sai bảng mã"
    so = [int(x) for x in re.findall(r"(?m)^\s*Điều\s+(\d{1,3})\b", t)]
    if so:
        lien = 0
        for x in so:
            if x == lien + 1:
                lien = x
        return (True, "") if lien == max(so) else (False, "thiếu điều")
    if tu >= 300 and KY_TEN.search(" ".join(t.split()[-250:])):
        return True, ""
    return False, "không thấy điều, không thấy phần ký"


def tai(url, dich=None):
    r = urllib.request.Request(url, headers={"User-Agent": "luat-kb-crawler/0.1"})
    with urllib.request.urlopen(r, timeout=120) as f:
        if dich is None:
            return f.read()
        with open(dich + ".tam", "wb") as o:
            while b := f.read(1 << 20):
                o.write(b)
    os.replace(dich + ".tam", dich)


def kho_dang_co(root):
    """(mọi khóa số|năm đã có nội dung, khóa có số hiệu nhưng chưa có nội dung)."""
    co, trong = set(), set()
    for p in ("data", "goi/data"):
        f = os.path.join(root, p, "catalog.json")
        if not os.path.exists(f):
            sys.exit(f"Thiếu {f}: cần cả danh mục trong git và gói goi/ để không nạp trùng.")
        thieu = {
            v["id"]
            for v in json.load(open(os.path.join(root, p, "kiem-tra.json"), encoding="utf-8"))["van_de"]
            if v["muc"] in ("chua_co_toan_van", "nguon_chi_co_bia")
        }
        for v in json.load(open(f, encoding="utf-8"))["van_ban"]:
            k = chuan_so(v["so_ky_hieu"]) + "|" + (v.get("ngay_ban_hanh") or "")[:4]
            (trong if v["id"] in thieu else co).add(k)
    return co, trong - co


def ghi_neu_doi(p, s):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    if os.path.exists(p) and open(p, encoding="utf-8").read() == s:
        return
    with open(p, "w", encoding="utf-8", newline="\n") as f:
        f.write(s)


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("--root", default=".")
    a.add_argument("--kho-tam", default=os.environ.get("LUAT_VBPL_TAM", "/tmp/luat-vbpl"))
    a.add_argument("--loai", help="loại văn bản cần nạp toàn văn, cách nhau dấu phẩy")
    a.add_argument("--chi-tinh-trang", action="store_true")
    a.add_argument("--bu-goc", action="store_true",
                   help="chỉ dựng lại noi-dung.html của văn bản đã nạp mà cả data/ lẫn goi/ đều chưa có bản trích")
    a.add_argument("--ep", action="store_true", help="chạy cả khi bộ dữ liệu chưa đổi")
    o = a.parse_args()
    if o.bu_goc:
        return bu_goc(o)
    import duckdb

    nguon_f = os.path.join(o.root, "data/vbpl/nguon.json")
    tt = json.loads(tai(API))
    ban, ngay = tt["sha"], tt["lastModified"]
    cu = json.load(open(nguon_f, encoding="utf-8")) if os.path.exists(nguon_f) else {}
    if cu.get("ban") == ban and not o.ep:
        print(f"Bộ dữ liệu vbpl chưa đổi (bản {ban[:8]}, {ngay[:10]}); bỏ qua.")
        return
    tam = os.path.join(o.kho_tam, ban)
    os.makedirs(tam, exist_ok=True)
    can = ["metadata"] if o.chi_tinh_trang else ["metadata", "content"]
    for t in can:
        p = os.path.join(tam, t + ".parquet")
        if not os.path.exists(p):
            print(f"Tải {t}.parquet")
            tai(f"{GOC}/resolve/{ban}/data/{t}.parquet", p)
    db = duckdb.connect()
    cur = db.execute("select * from read_parquet(?)", [os.path.join(tam, "metadata.parquet")])
    cot = [d[0] for d in cur.description]
    ds = [dict(zip(cot, r)) for r in cur.fetchall()]
    ds = [d for d in ds if d["pham_vi"] in TRUNG_UONG and (d["so_ky_hieu"] or "").strip()]

    # 1. Tình trạng hiệu lực. Văn bản hợp nhất đánh số lại mỗi năm ở mỗi cơ quan nên không dùng.
    gop = collections.defaultdict(set)
    for d in ds:
        ma = MA_TINH_TRANG.get(d["tinh_trang_hieu_luc"])
        nbh = ngay_iso(d["ngay_ban_hanh"])
        if ma and nbh and d["loai_van_ban"] not in ("Văn bản hợp nhất", "Bản dịch văn bản"):
            gop[(chuan_so(d["so_ky_hieu"]), nbh)].add((ma, ngay_iso(d["ngay_het_hieu_luc"]), d["id"]))
    dong = []
    for (so, nbh), v in sorted(gop.items()):
        # Hai văn bản cùng số, cùng ngày mà tình trạng khác nhau: không biết là văn bản nào, bỏ.
        if len({x[0] for x in v}) == 1:
            ma, het, id_ = max(v, key=lambda x: (x[1], x[2]))
            dong.append("\t".join((so, nbh, ma, het, id_)))
    dau = "# so_ky_hieu\tngay_ban_hanh\ttinh_trang\tngay_het_hieu_luc\tma_vbpl (sinh bởi tools/vbpl_nap.py)\n"
    ghi_neu_doi(os.path.join(o.root, "data/vbpl/tinh-trang.tsv"), dau + "\n".join(dong) + "\n")
    print(f"Tình trạng hiệu lực: {len(dong)} văn bản trung ương")

    # 2. Toàn văn còn thiếu.
    moi = collections.Counter()
    bo = collections.Counter()
    if not o.chi_tinh_trang:
        loai = [x.strip() for x in o.loai.split(",")] if o.loai else LOAI
        co, trong = kho_dang_co(o.root)
        chon = {}
        for d in ds:
            nbh = ngay_iso(d["ngay_ban_hanh"])
            k = chuan_so(d["so_ky_hieu"]) + "|" + nbh[:4]
            con = MA_TINH_TRANG.get(d["tinh_trang_hieu_luc"]) in ("con", "het_mot_phan", "chua")
            if not nbh or k in co or os.path.exists(os.path.join(o.root, "raw/vbpl", d["id"], "meta.json")):
                continue
            if k in trong or (con and d["loai_van_ban"] in loai):
                if d["loai_van_ban"] != "Bản dịch văn bản":
                    chon[d["id"]] = d
        db.execute("create temp table chon(id varchar)")
        if chon:
            db.executemany("insert into chon values (?)", [(i,) for i in chon])
        cur = db.execute(
            "select c.id, c.content_html from read_parquet(?) c join chon using (id)",
            [os.path.join(tam, "content.parquet")],
        )
        while lo := cur.fetchmany(200):
            for id_, h in lo:
                d = chon.pop(id_, None)
                if d is None:
                    continue
                ok, ly_do = du_noi_dung(chu_thuan(h or ""))
                if not ok:
                    bo[ly_do] += 1
                    continue
                ghi_van_ban(o.root, d, h, ban, ngay)
                moi[d["loai_van_ban"]] += 1
        bo["không có nội dung"] += len(chon)
        print(f"Nạp toàn văn: {sum(moi.values())} văn bản {dict(moi)}")
        print(f"Bỏ, không đủ nội dung: {sum(bo.values())} {dict(bo)}")
    ghi_neu_doi(
        nguon_f,
        json.dumps(
            {
                "bo_du_lieu": GOC,
                "giay_phep": "CC BY 4.0 (Thịnh Ngô); nguồn gốc vbpl.vn, Bộ Tư pháp",
                "ban": ban,
                "ngay_cap_nhat": ngay[:10],
                "so_tinh_trang": len(dong),
            },
            ensure_ascii=False,
            indent=2,
        )
        + "\n",
    )


def bu_goc(o):
    """Gói goi/ ở bản phát hành có thể cũ hơn raw/vbpl trong git: thiếu bản trích thì văn bản mất nội dung
    khi dựng lại. Lấy lại đúng nội dung đã ghi trong meta.json, đối chiếu sha256."""
    can = collections.defaultdict(dict)
    goc = os.path.join(o.root, "raw/vbpl")
    for i in sorted(os.listdir(goc)) if os.path.isdir(goc) else []:
        if any(os.path.exists(os.path.join(o.root, p, "van-ban", f"vbpl-{i}.json")) for p in ("data", "goi/data")):
            continue
        f = json.load(open(os.path.join(goc, i, "meta.json"), encoding="utf-8"))["files"][0]
        if not os.path.exists(os.path.join(o.root, f["path"])):
            can[re.search(r"/blob/([0-9a-f]+)/", f["url"])[1]][i] = f
    if not can:
        print("Bản trích của văn bản vbpl đã đủ.")
        return
    import duckdb

    db = duckdb.connect()
    for ban, ds in can.items():
        p = os.path.join(o.kho_tam, ban, "content.parquet")
        os.makedirs(os.path.dirname(p), exist_ok=True)
        if not os.path.exists(p):
            print(f"Tải content.parquet (bản {ban[:8]})")
            tai(f"{GOC}/resolve/{ban}/data/content.parquet", p)
        db.execute("create or replace temp table chon(id varchar)")
        db.executemany("insert into chon values (?)", [(i,) for i in ds])
        cur = db.execute("select c.id, c.content_html from read_parquet(?) c join chon using (id)", [p])
        n = 0
        while lo := cur.fetchmany(200):
            for i, h in lo:
                b = (h or "").encode("utf-8")
                if hashlib.sha256(b).hexdigest() != ds[i]["sha256"]:
                    print(f"::warning::vbpl-{i}: nội dung khác sha256 đã ghi, bỏ qua")
                    continue
                with open(os.path.join(o.root, ds[i]["path"]), "wb") as f:
                    f.write(b)
                n += 1
        print(f"Dựng lại nội dung gốc: {n}/{len(ds)} văn bản")


def ghi_van_ban(root, d, h, ban, ngay):
    thu_muc = os.path.join(root, "raw/vbpl", d["id"])
    os.makedirs(thu_muc, exist_ok=True)
    b = h.encode("utf-8")
    with open(os.path.join(thu_muc, "noi-dung.html"), "wb") as f:
        f.write(b)
    sha = hashlib.sha256(b).hexdigest()
    loai = "Luật" if d["loai_van_ban"] == "Bộ luật" else d["loai_van_ban"]
    # Tiêu đề của vbpl.vn mở đầu bằng "Thông tư số 22/2009/TT-BTTTT ": kho để riêng loại và số hiệu.
    so = d["so_ky_hieu"].strip()
    ty = re.sub(r"\s+", " ", unicodedata.normalize("NFC", d["title"] or "")).strip()
    ty = re.sub(rf"(?i)^{re.escape(d['loai_van_ban'])}\s+(số\s*:?\s*)?{re.escape(so)}\s*", "", ty).strip() or ty
    attrs = {
        "Cơ quan ban hành": d["co_quan_ban_hanh"],
        "Loại văn bản": loai,
        "Nguồn": TEN_NGUON,
        "Ngày ban hành": d["ngay_ban_hanh"],
        "Ngày hiệu lực": d["ngay_co_hieu_luc"],
        "Người ký": d["nguoi_ky"],
        "Số, ký hiệu": so,
        "Trích yếu": ty,
    }
    url = (
        f"https://vbpl.vn/TW/Pages/vbpq-toanvan.aspx?ItemID={d['id']}" if d["id"].isdigit() else "https://vbpl.vn/van-ban/trung-uong"
    )
    meta = {
        "source": "vbpl",
        "id": d["id"],
        "url": url,
        "fetched_at": ngay,
        "page_sha256": sha,
        "attrs": {k: attrs[k].strip() for k in sorted(attrs) if (attrs[k] or "").strip()},
        "files": [
            {
                "name": "noi-dung.html",
                "url": f"{GOC}/blob/{ban}/data/content.parquet",
                "path": f"raw/vbpl/{d['id']}/noi-dung.html",
                "sha256": sha,
                "bytes": len(b),
                "content_type": "text/html",
            }
        ],
    }
    with open(os.path.join(thu_muc, "meta.json"), "w", encoding="utf-8", newline="\n") as f:
        f.write(json.dumps(meta, ensure_ascii=False, indent=2) + "\n")


if __name__ == "__main__":
    main()
