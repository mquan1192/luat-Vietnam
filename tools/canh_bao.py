#!/usr/bin/env python3
"""Canh QLaw và báo cho chủ repo bằng issue GitHub (GitHub tự gửi email, thông báo trên điện thoại).

Chạy bởi workflow canh-bao. Bốn mục, mỗi mục nhiều nhất một issue đang mở:

  lich-thu    lượt thu ban đêm (workflow cap-nhat) lỗi, hoặc không chạy
  du-lieu-cu  ngày "tổng hợp đến" trên main hoặc trên trang quá cũ
  trang       trang không trả lời /trang-thai
  ai          một phần AI ngừng trả lời

Ổn trở lại thì issue được đóng. Không kiểm được (vd. trang không vào được thì không biết AI ra sao)
thì giữ nguyên. Repo công khai nên nội dung issue không nêu địa chỉ, tên máy hay thông báo lỗi.

Biến môi trường:
  GH_TOKEN, GITHUB_REPOSITORY   do Actions cấp
  LUAT_SITE_URL       địa chỉ trang; trống thì không kiểm trang và AI
  LUAT_CANH_BAO_NGAY  dữ liệu cũ hơn chừng này ngày thì báo (mặc định 4)
  LUAT_AI_CAN         phần AI bắt buộc phải bật (mặc định "tim_nghia,doc_ky")

Tùy chọn: --thu mở rồi đóng một issue thử; --xem chỉ in việc sẽ làm, không ghi gì.
"""

import json
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from datetime import datetime, timedelta, timezone

NHAN = "canh-bao"
NGUOI_MO = "github-actions[bot]"
VN = timezone(timedelta(hours=7))
# Lịch GitHub hay trễ vài giờ: chạy mỗi ngày, quá 36 giờ không có lượt nào mới coi là mất lịch.
QUA_LICH = timedelta(hours=36)
TEN_AI = {
    "tim_nghia": "Tìm theo nghĩa",
    "nhung": "Dịch vụ đọc câu hỏi (embedding)",
    "doc_ky": "AI đọc kỹ (mô hình lớn)",
}
TIEU_DE = {
    "lich-thu": "Cảnh báo: lượt thu văn bản ban đêm có lỗi",
    "du-lieu-cu": "Cảnh báo: dữ liệu luật đã cũ",
    "trang": "Cảnh báo: trang QLaw không trả lời",
    "ai": "Cảnh báo: AI của QLaw ngừng chạy",
}
ON, LOI, KHONG_RO = "on", "loi", "khong-ro"


def luc(chuoi):
    """Đổi chuỗi RFC 3339 thành datetime; không đọc được thì None."""
    if not isinstance(chuoi, str):
        return None
    m = re.fullmatch(r"(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)(?:\.\d+)?(Z|[+-]\d\d:\d\d)", chuoi)
    if not m:
        return None
    try:
        return datetime.fromisoformat(m.group(1) + m.group(2).replace("Z", "+00:00"))
    except ValueError:
        return None


def ngay_vn(t):
    return t.astimezone(VN).strftime("%d/%m/%Y %H:%M")


def danh_gia_lich(runs, repo, now):
    """runs: các lượt của workflow cap-nhat, mới trước (REST API)."""
    if runs is None:
        return KHONG_RO, []
    loi = []
    xong = [r for r in runs if r.get("status") == "completed" and r.get("conclusion") != "skipped"]
    if xong and xong[0].get("conclusion") != "success":
        r = xong[0]
        t = luc(r.get("created_at"))
        loi.append(
            f"Lượt thu gần nhất{f' ({ngay_vn(t)})' if t else ''} không thành công. "
            f"Xem log: https://github.com/{repo}/actions/runs/{int(r['id'])}"
        )
    lich = [t for r in runs if r.get("event") == "schedule" and (t := luc(r.get("created_at")))]
    if lich and now - max(lich) > QUA_LICH:
        loi.append(
            f"Lịch thu ban đêm không chạy từ {ngay_vn(max(lich))}. "
            f"Xem: https://github.com/{repo}/actions/workflows/cap-nhat.yml"
        )
    if loi:
        return LOI, loi
    return (ON, []) if xong else (KHONG_RO, [])


def qua_cu(tong_hop_den, so_ngay, now):
    """Trả (đã đọc được ngày, câu mô tả nếu quá cũ)."""
    t = luc(tong_hop_den)
    if t is None:
        return False, None
    if now - t <= timedelta(days=so_ngay):
        return True, None
    return True, f"chỉ tổng hợp đến {ngay_vn(t)}, đã {(now - t).days} ngày"


def danh_gia_du_lieu(den_main, trang, co_trang, pr_cho, repo, so_ngay, now):
    loi = []
    doc_main, cu_main = qua_cu(den_main, so_ngay, now)
    if cu_main:
        loi.append(f"Dữ liệu trên nhánh main {cu_main}.")
        if pr_cho:
            ds = ", ".join(f"#{int(n)}" for n in pr_cho)
            loi.append(f"PR dữ liệu đang chờ merge: {ds}. Merge thì main có dữ liệu mới.")
        else:
            loi.append(f"Không có PR dữ liệu nào đang mở: https://github.com/{repo}/branches")
    doc_trang, cu_trang = qua_cu((trang or {}).get("tong_hop_den"), so_ngay, now)
    if cu_trang:
        loi.append(f"Dữ liệu trên trang {cu_trang}.")
        if doc_main and not cu_main:
            loi.append("main đã mới hơn: kiểm lịch kéo dữ liệu trên máy chủ (luat-keo-du-lieu.timer).")
    if loi:
        return LOI, loi
    if doc_main and (doc_trang or not co_trang):
        return ON, []
    return KHONG_RO, []


def danh_gia_ai(trang, ai_can):
    ai = (trang or {}).get("ai")
    if not isinstance(ai, dict):
        return KHONG_RO, []
    loi, chua_ro = [], False
    for khoa, ten in TEN_AI.items():
        v = ai.get(khoa)
        if v == "loi":
            loi.append(f"{ten}: không trả lời.")
        elif v == "tat" and khoa in ai_can:
            loi.append(f"{ten}: đang tắt trên trang.")
        elif v not in ("ok", "tat"):
            chua_ro = True
    if loi:
        loi.append("Trang vẫn tìm được nhưng kết quả kém hơn. Kiểm máy AI và token của trang.")
        return LOI, loi
    return (KHONG_RO, []) if chua_ro else (ON, [])


def danh_gia(du_kien, repo, so_ngay, ai_can, now):
    """du_kien: runs, den_main, co_trang, trang (dict hoặc None), loi_trang (chuỗi hoặc None),
    pr_cho (số các PR dữ liệu đang mở). Trả {khóa: (trạng thái, các dòng mô tả)}."""
    trang = du_kien.get("trang")
    co_trang = du_kien.get("co_trang", False)
    if not co_trang:
        kq_trang = (KHONG_RO, [])
    elif trang is None:
        ly_do = du_kien.get("loi_trang") or "không rõ"
        kq_trang = (LOI, [f"Ba lần gọi liền trang đều không trả lời được ({ly_do})."])
    else:
        kq_trang = (ON, [])
    return {
        "lich-thu": danh_gia_lich(du_kien.get("runs"), repo, now),
        "du-lieu-cu": danh_gia_du_lieu(
            du_kien.get("den_main"), trang, co_trang, du_kien.get("pr_cho"), repo, so_ngay, now
        ),
        "trang": kq_trang,
        "ai": danh_gia_ai(trang, ai_can),
    }


def dau(khoa):
    return f"<!-- {NHAN}:{khoa} -->"


def doi_chieu(ket_qua, issues):
    """So kết quả với các issue đang mở. Trả danh sách ("mo", khóa, dòng) hoặc ("dong", khóa, số)."""
    dang_mo = {}
    for i in issues:
        for khoa in TIEU_DE:
            if dau(khoa) in (i.get("body") or ""):
                dang_mo.setdefault(khoa, []).append(i["number"])
    viec = []
    for khoa, (trang_thai, dong) in ket_qua.items():
        if trang_thai == LOI and khoa not in dang_mo:
            viec.append(("mo", khoa, dong))
        elif trang_thai == ON:
            viec.extend(("dong", khoa, so) for so in dang_mo.get(khoa, []))
    return viec


class GitHub:
    def __init__(self, repo, token):
        self.goc = f"https://api.github.com/repos/{repo}"
        self.token = token

    def goi(self, cach, duong, than=None):
        req = urllib.request.Request(
            self.goc + duong,
            method=cach,
            data=None if than is None else json.dumps(than).encode(),
            headers={
                "Authorization": f"Bearer {self.token}",
                "Accept": "application/vnd.github+json",
                "User-Agent": "qlaw-canh-bao",
            },
        )
        with urllib.request.urlopen(req, timeout=30) as r:
            return json.load(r)


def can_thu_lai(trang):
    ai = trang.get("ai")
    return isinstance(ai, dict) and any(v in ("loi", "chua-kiem") for v in ai.values())


def goi_trang(site_url, lan=3, nghi=65):
    """Gọi /trang-thai. Lỗi hoặc AI báo lỗi thì thử lại sau `nghi` giây (dài hơn 60 giây trang nhớ
    kết quả), để một lúc chập chờn không thành cảnh báo. Trả (dict hoặc None, mô tả lỗi)."""
    url = site_url.rstrip("/") + "/trang-thai"
    trang, loi = None, None
    for i in range(lan):
        if i:
            time.sleep(nghi)
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "qlaw-canh-bao"})
            with urllib.request.urlopen(req, timeout=60) as r:
                v = json.loads(r.read(20_000))
            if not isinstance(v, dict) or "ai" not in v:
                raise ValueError
            trang = v
            if not can_thu_lai(v):
                break
        except urllib.error.HTTPError as e:
            loi = f"trang trả mã {e.code}"
        except ValueError:
            loi = "trang trả nội dung không đúng"
        except OSError:
            loi = "không kết nối được hoặc quá hạn chờ"
    return trang, None if trang else loi


def thu_thap(gh, site_url):
    du_kien = {"co_trang": bool(site_url)}
    du_kien["runs"] = gh.goi("GET", "/actions/workflows/cap-nhat.yml/runs?per_page=20")["workflow_runs"]
    try:
        with open("data/catalog.json", encoding="utf-8") as f:
            du_kien["den_main"] = json.load(f).get("tong_hop_den")
    except (OSError, ValueError):
        du_kien["den_main"] = None
    prs = gh.goi("GET", "/pulls?state=open&base=main&per_page=100")
    du_kien["pr_cho"] = [p["number"] for p in prs if p["head"]["ref"].startswith("du-lieu/")]
    if site_url:
        du_kien["trang"], du_kien["loi_trang"] = goi_trang(site_url)
    return du_kien


def mo_issue(gh, chu, tieu_de, than):
    try:
        gh.goi("POST", "/labels", {"name": NHAN, "color": "d73a4a"})
    except urllib.error.HTTPError as e:
        if e.code != 422:  # 422 = đã có nhãn
            raise
    return gh.goi(
        "POST", "/issues", {"title": tieu_de, "body": than, "labels": [NHAN], "assignees": [chu]}
    )["number"]


def dong_issue(gh, so, loi_nhan):
    gh.goi("POST", f"/issues/{so}/comments", {"body": loi_nhan})
    gh.goi("PATCH", f"/issues/{so}", {"state": "closed", "state_reason": "completed"})


def main(argv):
    repo = os.environ["GITHUB_REPOSITORY"]
    chu = repo.split("/")[0]
    gh = GitHub(repo, os.environ["GH_TOKEN"])
    now = datetime.now(timezone.utc)

    if "--thu" in argv:
        so = mo_issue(
            gh, chu, "Thử cảnh báo QLaw", f"@{chu} đây là tin thử. Nhận được là cảnh báo đã tới nơi."
        )
        dong_issue(gh, so, "Chỉ là thử, đóng luôn.")
        print(f"Đã mở và đóng issue thử #{so}.")
        return 0

    site_url = os.environ.get("LUAT_SITE_URL", "").strip()
    so_ngay = int(os.environ.get("LUAT_CANH_BAO_NGAY", "").strip() or 4)
    ai_can = os.environ.get("LUAT_AI_CAN", "").strip() or "tim_nghia,doc_ky"
    ai_can = {x.strip() for x in ai_can.split(",")}
    if not site_url:
        print("::notice::Chưa đặt biến LUAT_SITE_URL: chưa kiểm trang và AI.")

    ket_qua = danh_gia(thu_thap(gh, site_url), repo, so_ngay, ai_can, now)
    for khoa, (trang_thai, dong) in ket_qua.items():
        print(f"{khoa}: {trang_thai}", *dong, sep="\n  ")

    loc = urllib.parse.urlencode({"state": "open", "labels": NHAN, "creator": NGUOI_MO, "per_page": 100})
    for viec, khoa, x in doi_chieu(ket_qua, gh.goi("GET", f"/issues?{loc}")):
        if "--xem" in argv:
            print("sẽ làm:", viec, khoa)
        elif viec == "mo":
            than = "\n".join(
                [dau(khoa), f"@{chu} phát hiện lúc {ngay_vn(now)} (giờ Việt Nam):", ""]
                + [f"- {d}" for d in x]
                + ["", "Issue này tự đóng khi mọi thứ ổn lại."]
            )
            print(f"Mở issue #{mo_issue(gh, chu, TIEU_DE[khoa], than)} ({khoa}).")
        else:
            dong_issue(gh, x, f"Đã ổn lại lúc {ngay_vn(now)} (giờ Việt Nam).")
            print(f"Đóng issue #{x} ({khoa}).")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
