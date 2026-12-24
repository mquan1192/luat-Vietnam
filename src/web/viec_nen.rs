//! Việc nền của máy chủ, chỉ làm khi không ai chờ AI:
//!
//! - tính sẵn khối "AI chọn" cho các câu mà ô tìm hay gợi ý (tối đa `TINH_SAN` câu), để bấm vào
//!   là có ngay. Kết quả nằm trong bộ nhớ, máy chủ chạy lại khi dữ liệu đổi nên không có kết quả cũ;
//! - mỗi ngày một lần soát nhật ký câu tìm trượt (`phan_hoi`), ghi danh sách cần xem.
//!
//! Tắt bằng `LUAT_VIEC_NEN=0`.

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::ai_chon::KetQua;
use super::hang_cho::TrangThai;
use super::luot_ai::LuotAi;
use super::{html, phan_hoi, tra_loi, App};

/// Đợi máy chủ mở xong rồi mới làm.
const DOI_DAU: Duration = Duration::from_secs(60);
/// Sau mỗi câu, nghỉ gấp chừng này lần thời gian vừa tính: máy AI dùng chung không bị chiếm.
const NGHI_GAP: u32 = 3;
const NGHI_IT_NHAT: Duration = Duration::from_secs(1);
/// Mô hình lỗi hoặc bận: nghỉ lâu dần, từ mức đầu tới mức cuối.
const NGHI_LOI: (Duration, Duration) = (Duration::from_secs(60), Duration::from_secs(3600));
/// Khi không còn câu nào để tính, bao lâu xem lại một lần (đã sang ngày mới chưa).
const NHIP: Duration = Duration::from_secs(600);
/// Số câu tính sẵn tối đa. Máy chủ chạy lại mỗi khi có dữ liệu mới và tính lại từ đầu, nên cả hơn
/// 2.000 câu gắn sẵn sẽ làm máy AI bận nhiều giờ mỗi ngày, và vượt số kết quả hàng chờ nhớ được.
/// Các câu hay hỏi của đợt đầu đứng đầu `data/cau-hoi.txt` nên được tính trước.
const TINH_SAN: usize = 700;

pub fn bat(app: Arc<App>) -> std::io::Result<()> {
    std::thread::Builder::new()
        .name("viec-nen".into())
        .spawn(move || vong(&app))
        .map(|_| ())
}

/// Các câu tính sẵn: tên thẻ trả lời, rồi câu gắn vào điều luật.
fn cac_cau(app: &App) -> VecDeque<String> {
    if app.ai_chon.is_none() {
        return VecDeque::new();
    }
    tra_loi::dang_hien(&app.tra_loi, app.tra_loi_nhap)
        .map(|t| t.tieu_de.clone())
        .chain(app.cau_san.iter().map(|c| c.cau().to_string()))
        .filter(|c| html::ai_chon_ap_dung(c, false, ""))
        .take(TINH_SAN)
        .collect()
}

fn dang_dung(app: &App) -> bool {
    app.ai_chon.as_ref().is_some_and(|a| a.hang.da_dung())
}

fn vong(app: &Arc<App>) {
    std::thread::sleep(DOI_DAU);
    while app.search.dang_nap_hoi() {
        std::thread::sleep(Duration::from_secs(5));
    }
    let mut con = cac_cau(app);
    let tong = con.len();
    let mut nghi_loi = NGHI_LOI.0;
    let mut da_soat = None;
    while !dang_dung(app) {
        let nay = html::today_vn();
        if da_soat != Some(nay) {
            da_soat = Some(nay);
            if let Err(e) = soat(app) {
                eprintln!("Soát câu tìm trượt: lỗi ({e:#}).");
            }
        }
        let Some(cau) = con.pop_front() else {
            std::thread::sleep(NHIP);
            continue;
        };
        let tu = Instant::now();
        match hoi(app, &LuotAi::cau(&cau)) {
            Some(kq) if !kq.tam && !tam_thoi(&kq) => {
                nghi_loi = NGHI_LOI.0;
                if con.is_empty() {
                    eprintln!("Tính sẵn AI chọn: xong {tong} câu hay hỏi.");
                }
                std::thread::sleep((tu.elapsed() * NGHI_GAP).max(NGHI_IT_NHAT));
            }
            _ => {
                con.push_back(cau);
                std::thread::sleep(nghi_loi);
                nghi_loi = (nghi_loi * 2).min(NGHI_LOI.1);
            }
        }
    }
}

fn tam_thoi(kq: &KetQua) -> bool {
    kq.cach == super::ai_chon::Cach::DuPhong
}

/// Lấy kết quả "AI chọn" của một lượt: có sẵn thì dùng, chưa có thì đợi hàng rảnh rồi mới xếp vào,
/// để không ai phải đứng sau việc nền quá một câu. None = lỗi, hàng đầy hoặc máy chủ đang dừng.
pub fn hoi(app: &Arc<App>, l: &LuotAi) -> Option<Arc<KetQua>> {
    let ai = app.ai_chon.as_ref()?;
    let khoa = l.khoa();
    if let Some(kq) = ai.hang.xem(&khoa) {
        return Some(kq);
    }
    while !ai.hang.ranh() {
        if ai.hang.da_dung() {
            return None;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    loop {
        match ai.hang.hoi(&khoa, || l.viec(app)) {
            TrangThai::Xong(kq) => return Some(kq),
            TrangThai::Loi | TrangThai::Day => return None,
            // Hỏi lại đều để hàng chờ không coi là đã bỏ đi.
            TrangThai::DangChay | TrangThai::Cho(_) => {
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
}

/// Soát nhật ký, ghi `can-xem.md` cạnh nhật ký. Không có nhật ký thì thôi.
pub fn soat(app: &Arc<App>) -> anyhow::Result<()> {
    let Some(p) = app.nhat_ky.duong() else {
        return Ok(());
    };
    let ds = app.nhat_ky.doc();
    if ds.is_empty() {
        return Ok(());
    }
    let s = phan_hoi::bao_cao(app, &ds, &app.nhat_ky.doc_gop_y(), |c| {
        html::ai_chon_ap_dung(c, false, "")
            .then(|| hoi(app, &LuotAi::cau(c)))
            .flatten()
    });
    let dich = p.with_file_name(phan_hoi::TEN_FILE);
    let tam = p.with_file_name(format!("{}.tam", phan_hoi::TEN_FILE));
    std::fs::write(&tam, s)?;
    std::fs::rename(&tam, &dich)?;
    Ok(())
}
