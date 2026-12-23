//! Từ dữ kiện đã thu ra kết luận từng mục, và việc cần làm với các issue đang mở. Không gọi mạng.

use crate::github::NHAN;
use chrono::{DateTime, FixedOffset, TimeDelta, Utc};
use serde_json::Value;

/// Lịch GitHub hay trễ vài giờ: chạy mỗi ngày, quá 36 giờ không có lượt nào mới coi là mất lịch.
const QUA_LICH: TimeDelta = TimeDelta::hours(36);
const TEN_AI: [(&str, &str); 3] = [
    ("tim_nghia", "Tìm theo nghĩa"),
    ("nhung", "Dịch vụ đọc câu hỏi (embedding)"),
    ("doc_ky", "AI đọc kỹ (mô hình lớn)"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Muc {
    LichThu,
    DuLieuCu,
    Trang,
    Ai,
}

impl Muc {
    pub const TAT_CA: [Muc; 4] = [Muc::LichThu, Muc::DuLieuCu, Muc::Trang, Muc::Ai];

    pub fn khoa(self) -> &'static str {
        match self {
            Muc::LichThu => "lich-thu",
            Muc::DuLieuCu => "du-lieu-cu",
            Muc::Trang => "trang",
            Muc::Ai => "ai",
        }
    }

    pub fn tieu_de(self) -> &'static str {
        match self {
            Muc::LichThu => "Cảnh báo: lượt thu văn bản ban đêm có lỗi",
            Muc::DuLieuCu => "Cảnh báo: dữ liệu luật đã cũ",
            Muc::Trang => "Cảnh báo: trang QLaw không trả lời",
            Muc::Ai => "Cảnh báo: AI của QLaw ngừng chạy",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum KetQua {
    On,
    Loi(Vec<String>),
    KhongRo,
}

impl KetQua {
    pub fn ten(&self) -> &'static str {
        match self {
            KetQua::On => "on",
            KetQua::Loi(_) => "loi",
            KetQua::KhongRo => "khong-ro",
        }
    }

    pub fn dong(&self) -> &[String] {
        match self {
            KetQua::Loi(d) => d,
            _ => &[],
        }
    }
}

pub enum Trang {
    ChuaDatDiaChi,
    KhongTraLoi(String),
    TraLoi(Value),
}

impl Trang {
    fn noi_dung(&self) -> &Value {
        match self {
            Trang::TraLoi(v) => v,
            _ => &Value::Null,
        }
    }
}

pub struct DuKien {
    /// Các lượt của workflow cap-nhat, mới trước (REST API).
    pub runs: Vec<Value>,
    /// Ngày "tổng hợp đến" trên main.
    pub den_main: Option<String>,
    pub trang: Trang,
    /// Số của các PR dữ liệu đang mở.
    pub pr_cho: Vec<u64>,
}

fn luc(v: &Value) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(v.as_str()?)
        .ok()
        .map(|t| t.to_utc())
}

pub fn ngay_vn(t: DateTime<Utc>) -> String {
    let vn = FixedOffset::east_opt(7 * 3600).expect("UTC+7 hợp lệ");
    t.with_timezone(&vn).format("%d/%m/%Y %H:%M").to_string()
}

fn danh_gia_lich(runs: &[Value], repo: &str, now: DateTime<Utc>) -> KetQua {
    let mut loi = Vec::new();
    let xong = runs
        .iter()
        .find(|r| r["status"] == "completed" && r["conclusion"] != "skipped");
    if let Some(r) = xong.filter(|r| r["conclusion"] != "success") {
        let t = luc(&r["created_at"]).map_or(String::new(), |t| format!(" ({})", ngay_vn(t)));
        loi.push(format!(
            "Lượt thu gần nhất{t} không thành công. Xem log: https://github.com/{repo}/actions/runs/{}",
            r["id"].as_u64().unwrap_or(0)
        ));
    }
    let lich = runs
        .iter()
        .filter(|r| r["event"] == "schedule")
        .filter_map(|r| luc(&r["created_at"]))
        .max();
    if let Some(t) = lich.filter(|t| now - *t > QUA_LICH) {
        loi.push(format!(
            "Lịch thu ban đêm không chạy từ {}. Xem: https://github.com/{repo}/actions/workflows/cap-nhat.yml",
            ngay_vn(t)
        ));
    }
    match (loi.is_empty(), xong) {
        (false, _) => KetQua::Loi(loi),
        (true, Some(_)) => KetQua::On,
        (true, None) => KetQua::KhongRo,
    }
}

enum Tuoi {
    KhongRo,
    Moi,
    /// Câu mô tả, vd. "chỉ tổng hợp đến ..., đã 9 ngày".
    Cu(String),
}

fn tuoi(tong_hop_den: &Value, so_ngay: i64, now: DateTime<Utc>) -> Tuoi {
    match luc(tong_hop_den) {
        None => Tuoi::KhongRo,
        Some(t) if now - t <= TimeDelta::days(so_ngay) => Tuoi::Moi,
        Some(t) => Tuoi::Cu(format!(
            "chỉ tổng hợp đến {}, đã {} ngày",
            ngay_vn(t),
            (now - t).num_days()
        )),
    }
}

fn danh_gia_du_lieu(dk: &DuKien, repo: &str, so_ngay: i64, now: DateTime<Utc>) -> KetQua {
    let mut loi = Vec::new();
    let main = tuoi(&dk.den_main.as_deref().into(), so_ngay, now);
    if let Tuoi::Cu(cu) = &main {
        loi.push(format!("Dữ liệu trên nhánh main {cu}."));
        if dk.pr_cho.is_empty() {
            loi.push(format!(
                "Không có PR dữ liệu nào đang mở: https://github.com/{repo}/branches"
            ));
        } else {
            let ds: Vec<String> = dk.pr_cho.iter().map(|n| format!("#{n}")).collect();
            loi.push(format!(
                "PR dữ liệu đang chờ merge: {}. Merge thì main có dữ liệu mới.",
                ds.join(", ")
            ));
        }
    }
    let trang = tuoi(&dk.trang.noi_dung()["tong_hop_den"], so_ngay, now);
    if let Tuoi::Cu(cu) = &trang {
        loi.push(format!("Dữ liệu trên trang {cu}."));
        if matches!(main, Tuoi::Moi) {
            loi.push(
                "main đã mới hơn: kiểm lịch kéo dữ liệu trên máy chủ (luat-keo-du-lieu.timer)."
                    .into(),
            );
        }
    }
    if !loi.is_empty() {
        return KetQua::Loi(loi);
    }
    let trang_ro = !matches!(trang, Tuoi::KhongRo) || matches!(dk.trang, Trang::ChuaDatDiaChi);
    if trang_ro && !matches!(main, Tuoi::KhongRo) {
        KetQua::On
    } else {
        KetQua::KhongRo
    }
}

fn danh_gia_ai(trang: &Value, ai_can: &[&str]) -> KetQua {
    if !trang["ai"].is_object() {
        return KetQua::KhongRo;
    }
    let (mut loi, mut chua_ro) = (Vec::new(), false);
    for (khoa, ten) in TEN_AI {
        match trang["ai"][khoa].as_str() {
            Some("loi") => loi.push(format!("{ten}: không trả lời.")),
            Some("tat") if ai_can.contains(&khoa) => {
                loi.push(format!("{ten}: đang tắt trên trang."))
            }
            Some("ok" | "tat") => {}
            _ => chua_ro = true,
        }
    }
    if !loi.is_empty() {
        loi.push(
            "Trang vẫn tìm được nhưng kết quả kém hơn. Kiểm máy AI và token của trang.".into(),
        );
        KetQua::Loi(loi)
    } else if chua_ro {
        KetQua::KhongRo
    } else {
        KetQua::On
    }
}

pub fn danh_gia(
    dk: &DuKien,
    repo: &str,
    so_ngay: i64,
    ai_can: &[&str],
    now: DateTime<Utc>,
) -> Vec<(Muc, KetQua)> {
    Muc::TAT_CA
        .into_iter()
        .map(|muc| {
            let kq = match muc {
                Muc::LichThu => danh_gia_lich(&dk.runs, repo, now),
                Muc::DuLieuCu => danh_gia_du_lieu(dk, repo, so_ngay, now),
                Muc::Trang => match &dk.trang {
                    Trang::ChuaDatDiaChi => KetQua::KhongRo,
                    Trang::TraLoi(_) => KetQua::On,
                    Trang::KhongTraLoi(ly_do) => KetQua::Loi(vec![format!(
                        "Ba lần gọi liền trang đều không trả lời được ({ly_do})."
                    )]),
                },
                Muc::Ai => danh_gia_ai(dk.trang.noi_dung(), ai_can),
            };
            (muc, kq)
        })
        .collect()
}

/// Dấu ẩn trong thân issue để lượt sau nhận ra issue của mục nào.
pub fn dau(muc: Muc) -> String {
    format!("<!-- {NHAN}:{} -->", muc.khoa())
}

#[derive(Debug, PartialEq)]
pub enum Viec {
    Mo(Muc, Vec<String>),
    Dong(Muc, u64),
}

/// So kết quả với các issue đang mở: lỗi mà chưa có issue thì mở, ổn thì đóng mọi issue của mục đó.
pub fn doi_chieu(kq: &[(Muc, KetQua)], issues: &[Value]) -> Vec<Viec> {
    let mut viec = Vec::new();
    for (muc, k) in kq {
        let mo: Vec<u64> = issues
            .iter()
            .filter(|i| i["body"].as_str().is_some_and(|b| b.contains(&dau(*muc))))
            .filter_map(|i| i["number"].as_u64())
            .collect();
        match k {
            KetQua::Loi(dong) if mo.is_empty() => viec.push(Viec::Mo(*muc, dong.clone())),
            KetQua::On => viec.extend(mo.into_iter().map(|so| Viec::Dong(*muc, so))),
            _ => {}
        }
    }
    viec
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn nay() -> DateTime<Utc> {
        "2026-12-22T06:00:00Z".parse().unwrap()
    }

    fn luot(conclusion: &str, created: &str, event: &str) -> Value {
        json!({"id": 7, "status": "completed", "conclusion": conclusion, "created_at": created, "event": event})
    }

    fn trang(den: &str) -> Trang {
        Trang::TraLoi(
            json!({"tong_hop_den": den, "ai": {"tim_nghia": "ok", "nhung": "tat", "doc_ky": "ok"}}),
        )
    }

    fn du_kien() -> DuKien {
        DuKien {
            runs: vec![luot("success", "2026-12-22T01:42:49Z", "schedule")],
            den_main: Some("2026-12-22T01:45:26.618854763Z".into()),
            trang: trang("2026-12-21T01:45:00Z"),
            pr_cho: vec![],
        }
    }

    fn cham(dk: DuKien) -> Vec<(Muc, KetQua)> {
        danh_gia(&dk, "chu/repo", 4, &["tim_nghia", "doc_ky"], nay())
    }

    fn muc(dk: DuKien, m: Muc) -> KetQua {
        cham(dk).into_iter().find(|(k, _)| *k == m).unwrap().1
    }

    #[test]
    fn moi_thu_on() {
        assert!(cham(du_kien()).iter().all(|(_, k)| *k == KetQua::On));
    }

    #[test]
    fn doc_ngay_nano_giay() {
        use chrono::Timelike;
        assert_eq!(
            luc(&json!("2026-12-22T01:45:26.618854763Z"))
                .unwrap()
                .second(),
            26
        );
        assert_eq!(luc(&json!("hôm qua")), None);
        assert_eq!(luc(&Value::Null), None);
    }

    #[test]
    fn luot_thu_loi() {
        let mut dang = luot("", "2026-12-22T01:42:49Z", "schedule");
        dang["status"] = json!("in_progress");
        dang["conclusion"] = Value::Null;
        let dk = DuKien {
            runs: vec![dang, luot("failure", "2026-12-22T01:42:49Z", "schedule")],
            ..du_kien()
        };
        let k = muc(dk, Muc::LichThu);
        assert_eq!(k.ten(), "loi");
        assert!(k.dong()[0].contains("(22/12/2026 08:42)"));
        assert!(k.dong()[0].contains("/actions/runs/7"));
    }

    #[test]
    fn mat_lich() {
        let dk = DuKien {
            runs: vec![
                luot("success", "2026-12-20T01:00:00Z", "schedule"),
                luot("success", "2026-12-22T01:42:49Z", "workflow_dispatch"),
            ],
            ..du_kien()
        };
        assert_eq!(muc(dk, Muc::LichThu).ten(), "loi");
    }

    #[test]
    fn chua_co_luot_nao() {
        let dk = DuKien {
            runs: vec![],
            ..du_kien()
        };
        assert_eq!(muc(dk, Muc::LichThu), KetQua::KhongRo);
    }

    #[test]
    fn main_cu_co_pr_cho() {
        let dk = DuKien {
            den_main: Some("2026-12-13T00:00:00Z".into()),
            pr_cho: vec![50],
            ..du_kien()
        };
        let k = muc(dk, Muc::DuLieuCu);
        assert_eq!(k.ten(), "loi");
        assert!(k.dong().join(" ").contains("#50"));
        assert!(k.dong()[0].contains("đã 9 ngày"));
    }

    #[test]
    fn trang_cu_hon_main() {
        let dk = DuKien {
            trang: trang("2026-12-13T00:00:00Z"),
            ..du_kien()
        };
        let k = muc(dk, Muc::DuLieuCu);
        assert_eq!(k.ten(), "loi");
        assert!(k.dong().join(" ").contains("luat-keo-du-lieu"));
    }

    #[test]
    fn trang_khong_tra_loi_thi_khong_ket_luan_ai() {
        let dk = || DuKien {
            trang: Trang::KhongTraLoi("trang trả mã 502".into()),
            ..du_kien()
        };
        assert!(muc(dk(), Muc::Trang).dong()[0].contains("502"));
        assert_eq!(muc(dk(), Muc::Ai), KetQua::KhongRo);
        assert_eq!(muc(dk(), Muc::DuLieuCu), KetQua::KhongRo);
    }

    #[test]
    fn chua_dat_dia_chi_trang() {
        let dk = || DuKien {
            trang: Trang::ChuaDatDiaChi,
            ..du_kien()
        };
        assert_eq!(muc(dk(), Muc::Trang), KetQua::KhongRo);
        assert_eq!(muc(dk(), Muc::DuLieuCu), KetQua::On);
    }

    #[test]
    fn ai() {
        let ai = |khoa: &str, v: &str| {
            let mut t = json!({"ai": {"tim_nghia": "ok", "nhung": "tat", "doc_ky": "ok"}});
            t["ai"][khoa] = json!(v);
            danh_gia_ai(&t, &["tim_nghia", "doc_ky"]).ten()
        };
        assert_eq!(ai("nhung", "tat"), "on");
        assert_eq!(ai("doc_ky", "loi"), "loi");
        assert_eq!(ai("nhung", "loi"), "loi");
        assert_eq!(ai("doc_ky", "tat"), "loi");
        assert_eq!(ai("doc_ky", "chua-kiem"), "khong-ro");
    }

    #[test]
    fn mo_mot_lan_va_dong_khi_on() {
        let kq = [
            (Muc::Ai, KetQua::Loi(vec!["x".into()])),
            (Muc::Trang, KetQua::On),
            (Muc::LichThu, KetQua::KhongRo),
        ];
        let mut co = vec![
            json!({"number": 3, "body": dau(Muc::Trang) + "\n..."}),
            json!({"number": 4, "body": dau(Muc::LichThu)}),
        ];
        assert_eq!(
            doi_chieu(&kq, &co),
            [
                Viec::Mo(Muc::Ai, vec!["x".into()]),
                Viec::Dong(Muc::Trang, 3)
            ]
        );
        co.push(json!({"number": 5, "body": dau(Muc::Ai)}));
        assert_eq!(doi_chieu(&kq, &co), [Viec::Dong(Muc::Trang, 3)]);
    }
}
