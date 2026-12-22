#!/usr/bin/env python3
"""Khôi phục dấu tiếng Việt bị đổi phông nhầm trong bản đã trích sẵn ("khụng" → "không").

Trước 22/12/2026, `luat build` có lúc coi đoạn Unicode có tiêu đề in hoa ("CỘNG HÒA XÃ HỘI") là chữ
TCVN3 rồi đổi mã những từ chỉ có dấu Latin-1 (không, pháp, có...). Mã đã sửa ở src/tcvn3.rs, nhưng bản
trích sẵn (data/van-ban, goi/data/van-ban) của máy không có file gốc vẫn mang chữ sai. Công cụ này đảo
phép đổi: mỗi từ có hai cách đọc (giữ nguyên, đảo lại), chọn theo tần suất từ và cặp từ của các đoạn
lành trong kho. Phép đổi cũ chạy trên từng đoạn hoặc từng ô bảng: đã chạm vào thì mọi từ đủ điều kiện đều bị
đổi. Vì vậy đoạn còn một từ như "có", "không" nguyên vẹn là đoạn lành, chỉ được sửa những tiếng không có
nghĩa ("khụng"); nếu không, chữ đúng như "vỡ", "tỏi" sẽ bị sửa nhầm thành "vì", "tái".

Dùng: python3 -I tools/sua_dau.py [--ghi] [--do] THU_MUC_JSON...
  --do   đo độ đúng trên đoạn lành bị làm hỏng giả, không ghi gì
  --ghi  ghi lại file (mặc định chỉ đếm và in ví dụ)
"""
import collections
import glob
import json
import math
import multiprocessing
import random
import re
import sys

MA = {0xA7: "Đ", 0xAE: "đ", 0xC8: "ẩ", 0xC9: "ẫ", 0xCA: "ấ", 0xCC: "è", 0xD2: "ề", 0xD3: "ể",
      0xD4: "ễ", 0xD5: "ế", 0xDD: "í", 0xE1: "ỏ", 0xE2: "õ", 0xE3: "ó", 0xE8: "ố", 0xE9: "ộ",
      0xEA: "ờ", 0xEC: "ỡ", 0xED: "ớ", 0xF1: "ủ", 0xF2: "ũ", 0xF3: "ú", 0xF4: "ụ", 0xF5: "ừ",
      0xF9: "ự", 0xFA: "ỳ", 0xFD: "ý"}
TU = {chr(k): v for k, v in MA.items() if k not in (0xA7, 0xAE)}
DAO_THUONG = {v: k for k, v in TU.items() if k.islower() and k != "ý"}
DAO_HOA = {v: k for k, v in TU.items() if k.isupper()}
UNI = re.compile("[ĂăĐđƠơƯư\u1ea0-\u1ef9]")
TACH = re.compile(r"[^\W\d_]+")
NGAN = re.compile(r"(\n| \| )")  # ranh giới đoạn, ô bảng
DAU_HIEU = set("¡¢£¤¥¦§¨©ª«¬­®µ¶·¸¹»¼½¾ÆÇÈÉÊËÌÎÏÐÑÒÓÔÕÖ×ØÜÝÞßäåæçëîïñö÷øûüþ")


def hong(doan):
    """Phép đổi sai cũ trên một đoạn Unicode: từ nào không có chữ riêng của Unicode Việt thì đổi mã."""
    ra = []
    for w in doan.split(" "):
        if not UNI.search(w) and any(c in TU for c in w):
            w2 = "".join(TU.get(c, c) for c in w)
            a = [c for c in w if c.isascii() and c.isalpha()]
            if len(a) >= 2 and sum(c.isupper() for c in a) * 10 >= len(a) * 7:
                w2 = w2.upper()
            w = w2
        ra.append(w)
    return " ".join(ra)


def d_ngoai(w):
    """"ñ" còn sót: "đ" nếu đứng đầu tiếng trước nguyên âm, còn lại là "ủ" (ñy ban, chñ)."""
    if "ñ" not in w and "ð" not in w and "Ñ" not in w:
        return w
    w = w.replace("ð", "Đ").replace("Ñ", "Đ")
    return re.sub(r"(?<![^\W\d_])ñ(?=[^\W\d_nNyY])", "đ", w).replace("ñ", "ủ")


def dao(tieng):
    """Các cách đảo lại một tiếng (chuỗi chữ cái liền nhau); rỗng nếu không đảo được."""
    chu = [c for c in tieng if not c.isascii()]
    if not chu:
        return []
    hoa = tieng.isupper() and len(tieng) > 1
    kq = []
    if not hoa:
        # Chữ thường: có → cú; "đ" đầu tiếng từng là "ñ" nên thành "ủ".
        s, ok = [], True
        for i, c in enumerate(tieng):
            if i == 0 and c == "ủ" and len(tieng) > 1 and tieng[1] not in "nyNY":
                s.append("đ")
            elif c in DAO_THUONG:
                s.append(DAO_THUONG[c])
            elif c.isascii() or c in "àăâ" and c == "à" or c == "ý":
                s.append("ý" if c == "ý" else c)
            else:
                ok = False
                break
        if ok:
            kq.append("".join(s))
        # Chữ hoa đầu tiếng: Ông → ễng, Úy không đổi.
        if tieng[0] in DAO_HOA and all(c.isascii() for c in tieng[1:]):
            kq.append(DAO_HOA[tieng[0]] + tieng[1:])
        if tieng[0].isupper() and any(c in DAO_HOA for c in tieng[1:]):
            s = [DAO_HOA.get(c, c) for c in tieng]
            if all(c.isascii() or c in DAO_HOA.values() for c in s) and sum(x.isupper() for x in s) == len(s):
                kq.append("".join(s))
    if hoa or tieng.upper() == tieng or sum(c.isupper() for c in tieng) * 2 >= len(tieng):
        s = [DAO_HOA.get(c.lower(), c) if not c.isascii() else c for c in tieng]
        if all(c.isascii() or c in "ÀÁÂÃÈÉÊÌÍÒÓÔÕÙÚÝ" for c in s):
            kq.append("".join(s).upper())
    return [x for x in dict.fromkeys(kq) if x != tieng]


class Dem:
    def __init__(self):
        self.mot = collections.Counter()
        self.doi = collections.Counter()
        self.n = 0

    def them(self, doan):
        t = [x.lower() for x in TACH.findall(doan)]
        self.mot.update(t)
        self.doi.update(zip(["^"] + t, t + ["$"]))
        self.n += len(t)

    def p(self, a, b):
        ca = self.mot.get(a, 0)
        nen = (self.mot.get(b, 0) + 0.02) / (self.n + 1)
        return math.log(0.8 * self.doi.get((a, b), 0) / ca + 0.2 * nen if ca else nen)


def tot(dem, doan):
    """(đoạn sau sửa, số từ sửa, điểm tăng) theo Viterbi trên hai cách đọc của từng tiếng."""
    vt = list(TACH.finditer(doan))
    if not vt:
        return doan, 0, 0.0
    lop = [[m.group()] + dao(m.group()) for m in vt]
    if all(len(x) == 1 for x in lop):
        return doan, 0, 0.0
    truoc = [(0.0, [], "^")]
    for x in lop:
        nay = []
        for w in x:
            lo = w.lower()
            d, duong = max(((d + dem.p(k, lo), duong) for d, duong, k in truoc), key=lambda z: z[0])
            nay.append((d, duong + [w], lo))
        truoc = nay
    d, duong, _ = max(truoc, key=lambda z: z[0])
    goc = 0.0
    k = "^"
    for m in vt:
        lo = m.group().lower()
        goc += dem.p(k, lo)
        k = lo
    ra, i, n = [], 0, 0
    for m, w in zip(vt, duong):
        ra += [doan[i:m.start()], w]
        i = m.end()
        n += w != m.group()
    ra.append(doan[i:])
    return "".join(ra), n, d - goc


def nguyen(dem, w):
    """Từ đáng ra đã bị đổi nếu đoạn hỏng, mà vẫn đúng chính tả: dấu hiệu đoạn lành."""
    return len(w) > 1 and not UNI.search(w) and any(c in TU for c in w) and dem.mot.get(w.lower(), 0) >= 200


def chu_hoa(w):
    """Từ in hoa, kể cả "Mễ", "Lí": mã cũ để lại nguyên âm thường sau phụ âm hoa."""
    c = [x for x in w if x.isascii()]
    return len(w) > 1 and all(x.isupper() for x in c)


def vo_nghia(dem, a, b):
    """Tiếng a gần như không có trong văn bản lành, còn b thì thường gặp."""
    n, m = dem.mot.get(a.lower(), 0), dem.mot.get(b.lower(), 0)
    return n < 40 and m >= 50 * (n + 1) or m >= (100 if chu_hoa(a) else 1000) * (n + 1)


def xet(dem, o):
    """Cách sửa một đoạn (hoặc ô bảng) và chứng cứ kèm theo; None nếu không có gì để xét."""
    r, n, tang = tot(dem, o)
    a, b = TACH.findall(o), TACH.findall(r)
    giu = [x for x, y in zip(a, b) if x == y and nguyen(dem, x)]
    lanh, lanh_hoa = any(not x.isupper() for x in giu), any(x.isupper() for x in giu)
    if not n or tang < max(4.0, 1.5 * n):
        return (None, 0, lanh, lanh_hoa, False) if giu else None
    manh = sum(x != y and vo_nghia(dem, x, y) for x, y in zip(a, b))
    return r, manh, lanh, lanh_hoa, sum(c in DAU_HIEU for c in r) >= 3


def ca_vung(xets, k=12):
    """Vị trí nằm trong vùng mà mã cũ coi cả file là TCVN3: quanh đó có nhiều đoạn hỏng dù ít dấu hiệu,
    và gần như không có đoạn lành. Văn bản ghép nhiều file nên xét theo vùng, không theo cả bản."""
    dau = []  # (vị trí, hỏng?)
    for i, x in enumerate(xets):
        if x and x[1] and not x[2] and not x[4]:
            dau.append((i, True))
        elif x and x[2] and not x[1]:
            dau.append((i, False))
    vung = [False] * len(xets)
    j = 0
    for i in range(len(xets)):
        while j < len(dau) and dau[j][0] < i:
            j += 1
        gan = dau[max(0, j - k // 2):j + k // 2]
        vung[i] = len(gan) >= 6 and sum(h for _, h in gan) >= 0.9 * len(gan)
    return vung


def ap(dem, o, x, vung):
    """(đoạn sau sửa, số tiếng sửa) theo chứng cứ của đoạn."""
    if not x or x[0] is None:
        return o, 0
    r, manh, lanh, lanh_hoa, du = x
    ca_doan = manh or du or vung
    i, s, n = 0, [], 0
    goc = TACH.findall(o)
    for j, (m, w) in enumerate(zip(TACH.finditer(o), TACH.findall(r))):
        g = m.group()
        if g != w and w.isupper() and not g.isupper() and not any(
                len(x) > 1 and chu_hoa(x) for x in goc[max(0, j - 1):j] + goc[j + 1:j + 2]):
            w = g  # "Kí hiệu" giữa câu thường, không phải tiêu đề in hoa
        if g != w:
            hoa = g.isupper() and len(g) > 1
            if vo_nghia(dem, g, w) or ca_doan and not lanh and not (hoa and lanh_hoa):
                n += 1
            else:
                w = g
        s += [o[i:m.start()], w]
        i = m.end()
    return "".join(s) + o[i:], n


def sua_doan(dem, doan):
    """Sửa một đoạn đứng riêng (không biết vùng quanh nó)."""
    ra = [ap(dem, o, xet(dem, o), False) for o in NGAN.split(doan)]
    return "".join(x for x, _ in ra), sum(n for _, n in ra)


def chuoi(v, f):
    if isinstance(v, str):
        return f(v)
    if isinstance(v, list):
        return [chuoi(x, f) for x in v]
    if isinstance(v, dict):
        # Khóa kind, so là mã, không phải lời văn.
        return {k: (x if k in ("kind", "so") else chuoi(x, f)) for k, x in v.items()}
    return v


def sua_file(f):
    """Sửa một file; trả về (số đếm, ví dụ)."""
    dem, nghi, ghi = MO_HINH
    tk, vd = collections.Counter(), []
    with open(f, encoding="utf-8") as i:
        t = i.read()
    # Chỉ đụng tới văn bản chắc chắn có đoạn hỏng.
    if not nghi.search(t):
        return tk, vd
    d = json.loads(t)
    xets = []

    def doc(s):
        xets.extend(xet(dem, o) for o in NGAN.split(d_ngoai(s)))
        return s

    chuoi(d.get("cau_truc"), doc)
    vung = ca_vung(xets)
    tk["có vùng hỏng cả file"] += any(vung)
    vi_tri = iter(zip(xets, vung))

    def sua(s):
        ra = []
        for o in NGAN.split(d_ngoai(s)):
            x, v = next(vi_tri)
            o, n = ap(dem, o, x, v)
            tk["tiếng"] += n
            ra.append(o)
        s2 = "".join(ra)
        if s2 != s:
            tk["đoạn"] += 1
            if random.random() < 0.004:
                vd.append((d["id"], s[:260], s2[:260]))
        return s2

    moi = chuoi(d.get("cau_truc"), sua)
    if moi != d.get("cau_truc"):
        tk["văn bản"] += 1
        d["cau_truc"] = moi
        cau = "Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn."
        g = d.get("ghi_chu") or ""
        if cau not in g:
            d["ghi_chu"] = (g + " " + cau).strip()
        if ghi:
            with open(f, "w", encoding="utf-8") as o:
                json.dump(d, o, ensure_ascii=False, indent=2)
                o.write("\n" if t.endswith("\n") else "")
    return tk, vd


def main():
    doi = [a for a in sys.argv[1:] if not a.startswith("--")]
    ghi, do = "--ghi" in sys.argv, "--do" in sys.argv
    files = [f for d in doi for f in sorted(glob.glob(d + "/*.json"))]
    nghi = re.compile(r"\b(?:khụng|phỏp|cỏc|phỳc|thỡ|hỡnh|trỡnh|cỏ nhõn|sỏch|nhõn|toỏn|khỏc|cụng ty|cụng tỏc|cụng trỡnh|thỏng|thụng|trờn|viờn|chớnh|"
                      r"tớnh|xó hội|kốm|bỏo|phộp|tiờu|yờu)\b|[ñð]|CỄNG|HỀA|PHỀNG|THỄNG|VIẤN|QUYẪT", re.I)
    dem = Dem()
    mau = []
    rnd = random.Random(1)
    for f in files:
        if rnd.random() > 0.45:
            continue
        t = open(f, encoding="utf-8").read()
        if nghi.search(t):
            continue

        def nap(s):
            if len(s) > 15:
                # Đoạn để đo thì không đưa vào mô hình.
                if do and len(s) < 1500 and rnd.random() < 0.004:
                    mau.append(s)
                else:
                    dem.them(s)
            return s
        chuoi(json.loads(t).get("cau_truc"), nap)
    print(f"mô hình: {dem.n:,} tiếng, {len(dem.mot):,} tiếng khác nhau", file=sys.stderr)
    if do:
        tong = sai0 = sai1 = nhan = lanh = 0
        vd = []
        for s in mau:
            h = hong(s)
            lanh += sua_doan(dem, s)[1]
            if h == s:
                continue
            a, b = TACH.findall(s), TACH.findall(h)
            r, n = sua_doan(dem, h)
            nhan += n > 0
            c = TACH.findall(r)
            tong += len(a)
            sai0 += sum(x != y for x, y in zip(a, b))
            e = [(x, y, z) for x, y, z in zip(a, b, c) if x != z]
            sai1 += len(e)
            vd += e
        print(f"{len(mau)} đoạn, {tong} tiếng; hỏng {sai0}; sau sửa còn sai {sai1}; nhận ra {nhan} đoạn; tiếng ở đoạn lành bị sửa nhầm {lanh}")
        print(collections.Counter(vd).most_common(40))
        return
    global MO_HINH
    MO_HINH = (dem, nghi, ghi)
    tk = collections.Counter()
    vd = []
    # fork: các tiến trình con dùng chung mô hình đã đếm.
    with multiprocessing.get_context("fork").Pool() as pool:
        for k, v in pool.imap_unordered(sua_file, files, chunksize=8):
            tk.update(k)
            vd += v
    print(dict(tk))
    for v in vd[:25]:
        print("--", v[0], "\n  ", v[1], "\n  ", v[2])


if __name__ == "__main__":
    main()
