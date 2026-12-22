"""Kiểm thử tools/canh_bao.py (không gọi mạng): python3 -m unittest discover -s tools"""

import unittest
from datetime import datetime, timezone

import canh_bao as cb

NAY = datetime(2026, 12, 22, 6, 0, tzinfo=timezone.utc)
REPO = "chu/repo"
CAN = {"tim_nghia", "doc_ky"}
ON_HET = {"tim_nghia": "ok", "nhung": "tat", "doc_ky": "ok"}


def luot(conclusion="success", created="2026-12-22T01:42:49Z", event="schedule", status="completed"):
    return {"id": 7, "status": status, "conclusion": conclusion, "created_at": created, "event": event}


def du_kien(**doi):
    d = {
        "runs": [luot()],
        "den_main": "2026-12-22T01:45:26.618854763Z",
        "co_trang": True,
        "trang": {"tong_hop_den": "2026-12-21T01:45:00Z", "ai": dict(ON_HET)},
        "pr_cho": [],
    }
    d.update(doi)
    return d


def danh_gia(**doi):
    return cb.danh_gia(du_kien(**doi), REPO, 4, CAN, NAY)


class DanhGia(unittest.TestCase):
    def test_moi_thu_on(self):
        self.assertEqual({k: v[0] for k, v in danh_gia().items()}, dict.fromkeys(cb.TIEU_DE, "on"))

    def test_doc_ngay_nano_giay(self):
        self.assertEqual(cb.luc("2026-12-22T01:45:26.618854763Z").second, 26)
        self.assertIsNone(cb.luc("hôm qua"))
        self.assertIsNone(cb.luc(None))

    def test_luot_thu_loi(self):
        t, dong = danh_gia(runs=[luot(status="in_progress", conclusion=None), luot("failure")])["lich-thu"]
        self.assertEqual(t, "loi")
        self.assertIn("/actions/runs/7", dong[0])

    def test_mat_lich(self):
        cu = [luot(created="2026-12-20T01:00:00Z"), luot(event="workflow_dispatch")]
        self.assertEqual(danh_gia(runs=cu)["lich-thu"][0], "loi")

    def test_chua_co_luot_nao(self):
        self.assertEqual(danh_gia(runs=[])["lich-thu"][0], "khong-ro")

    def test_main_cu_co_pr_cho(self):
        t, dong = danh_gia(den_main="2026-12-13T00:00:00Z", pr_cho=[50])["du-lieu-cu"]
        self.assertEqual(t, "loi")
        self.assertIn("#50", " ".join(dong))

    def test_trang_cu_hon_main(self):
        trang = {"tong_hop_den": "2026-12-13T00:00:00Z", "ai": ON_HET}
        t, dong = danh_gia(trang=trang)["du-lieu-cu"]
        self.assertEqual(t, "loi")
        self.assertIn("luat-keo-du-lieu", " ".join(dong))

    def test_trang_khong_tra_loi_thi_khong_ket_luan_ai(self):
        kq = danh_gia(trang=None, loi_trang="trang trả mã 502")
        self.assertEqual(kq["trang"][0], "loi")
        self.assertEqual(kq["ai"][0], "khong-ro")
        self.assertEqual(kq["du-lieu-cu"][0], "khong-ro")

    def test_chua_dat_dia_chi_trang(self):
        kq = danh_gia(co_trang=False, trang=None)
        self.assertEqual(kq["trang"][0], "khong-ro")
        self.assertEqual(kq["du-lieu-cu"][0], "on")

    def test_ai(self):
        def ai(**doi):
            return cb.danh_gia_ai({"ai": {**ON_HET, **doi}}, CAN)[0]

        self.assertEqual(ai(), "on")
        self.assertEqual(ai(doc_ky="loi"), "loi")
        self.assertEqual(ai(nhung="loi"), "loi")
        self.assertEqual(ai(doc_ky="tat"), "loi")
        self.assertEqual(ai(doc_ky="chua-kiem"), "khong-ro")


class DoiChieu(unittest.TestCase):
    def test_mo_mot_lan_va_dong_khi_on(self):
        kq = {"ai": ("loi", ["x"]), "trang": ("on", []), "lich-thu": ("khong-ro", [])}
        co = [
            {"number": 3, "body": cb.dau("trang") + "\n..."},
            {"number": 4, "body": cb.dau("lich-thu")},
        ]
        self.assertEqual(cb.doi_chieu(kq, co), [("mo", "ai", ["x"]), ("dong", "trang", 3)])
        co.append({"number": 5, "body": cb.dau("ai")})
        self.assertEqual(cb.doi_chieu(kq, co), [("dong", "trang", 3)])


if __name__ == "__main__":
    unittest.main()
