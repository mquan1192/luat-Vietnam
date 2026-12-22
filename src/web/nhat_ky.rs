//! Nhật ký câu tìm không ra kết quả hoặc kết quả kém: để biết người dùng hỏi gì mà kho, từ điển
//! hay trả lời soạn sẵn chưa đáp được, và làm bộ câu đo mới. Mỗi dòng chỉ có ngày, loại và câu
//! tìm; không ghi địa chỉ IP, giờ, trình duyệt hay bất kỳ thông tin nào về người gõ. Tắt bằng `LUAT_NHAT_KY=0`.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Thư mục con trong thư mục chỉ mục; `search::clear_dir` giữ lại khi dựng lại chỉ mục.
pub const THU_MUC: &str = "nhat-ky";
const TEN_FILE: &str = "tim-khong-ra.tsv";
/// Quá cỡ này thì file đang ghi thành `.cu` (đè bản cũ trước đó): tổng dung lượng không quá 2 lần.
const TRAN_BYTE: u64 = 1024 * 1024;
const TRAN_KY_TU: usize = 160;

/// Vì sao câu tìm được ghi lại.
#[derive(Clone, Copy)]
pub enum Loai {
    /// Không có kết quả nào.
    Khong,
    /// Phải bỏ bớt một từ của câu mới có kết quả.
    Noi,
    /// AI xếp lại thấy cả các điều đầu đều không hợp câu hỏi (điểm thấp).
    Kem,
    /// Người dùng bấm "Kết quả này sai?" ở khối AI chọn.
    Sai,
}

pub struct NhatKy {
    /// `None` = tắt.
    duong: Option<PathBuf>,
    khoa: Mutex<()>,
}

impl NhatKy {
    pub fn tat() -> Self {
        NhatKy {
            duong: None,
            khoa: Mutex::new(()),
        }
    }

    pub fn mo(index_dir: &Path) -> Self {
        NhatKy {
            duong: Some(index_dir.join(THU_MUC).join(TEN_FILE)),
            khoa: Mutex::new(()),
        }
    }

    pub fn duong(&self) -> Option<&Path> {
        self.duong.as_deref()
    }

    /// Ghi một dòng `ngày<TAB>loại<TAB>câu tìm`. Lỗi ghi không làm hỏng trang kết quả.
    pub fn ghi(&self, loai: Loai, q: &str) {
        let Some(p) = &self.duong else { return };
        let Some(q) = gon(q) else { return };
        let Ok(_g) = self.khoa.lock() else { return };
        let dong = format!(
            "{}\t{}\t{}\n",
            chrono::Utc::now().format("%Y-%m-%d"),
            match loai {
                Loai::Khong => "khong",
                Loai::Noi => "noi",
                Loai::Kem => "kem",
                Loai::Sai => "sai",
            },
            q
        );
        let _ = ghi_dong(p, &dong);
    }
}

fn ghi_dong(p: &Path, dong: &str) -> std::io::Result<()> {
    if let Some(d) = p.parent() {
        fs::create_dir_all(d)?;
    }
    if fs::metadata(p).map(|m| m.len()).unwrap_or(0) >= TRAN_BYTE {
        fs::rename(p, p.with_extension("tsv.cu"))?;
    }
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(p)?
        .write_all(dong.as_bytes())
}

/// Gọn câu tìm về một dòng: bỏ ký tự điều khiển, gộp khoảng trắng, viết thường, cắt độ dài.
/// Câu có vẻ là thông tin cá nhân (thư điện tử, dãy số dài như số điện thoại, số định danh)
/// thì không ghi.
fn gon(q: &str) -> Option<String> {
    let s: String = q
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    if s.is_empty() || s.contains('@') {
        return None;
    }
    let mut lien = 0;
    for c in s.chars() {
        if c.is_ascii_digit() {
            lien += 1;
            if lien >= 9 {
                return None;
            }
        } else if !matches!(c, ' ' | '.' | '-') {
            lien = 0;
        }
    }
    Some(s.chars().take(TRAN_KY_TU).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gon_cau_tim() {
        assert_eq!(
            gon("  Cách  tính\tlương\nhưu ").as_deref(),
            Some("cách tính lương hưu")
        );
        assert_eq!(gon("   "), None);
        // Thư điện tử, số điện thoại, số định danh: không ghi.
        assert_eq!(gon("nguyen van a a@example.com"), None);
        assert_eq!(gon("tra cứu 0912 345 678"), None);
        assert_eq!(gon("mã số 012345678901"), None);
        // Số hiệu văn bản thì vẫn ghi.
        assert_eq!(
            gon("nghị định 168/2024/NĐ-CP").as_deref(),
            Some("nghị định 168/2024/nđ-cp")
        );
        assert_eq!(gon(&"a".repeat(500)).unwrap().chars().count(), TRAN_KY_TU);
    }

    #[test]
    fn ghi_va_xoay_file() {
        let d = std::env::temp_dir().join(format!("luat-nhat-ky-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let nk = NhatKy::mo(&d);
        nk.ghi(Loai::Khong, "tố cáo nặc danh");
        nk.ghi(Loai::Noi, "Mức phạt\txây nhà");
        let p = nk.duong().unwrap().to_path_buf();
        let s = fs::read_to_string(&p).unwrap();
        let dong: Vec<&str> = s.lines().collect();
        assert_eq!(dong.len(), 2);
        assert!(dong[0].ends_with("\tkhong\ttố cáo nặc danh"));
        assert!(dong[1].ends_with("\tnoi\tmức phạt xây nhà"));
        // Mỗi dòng đúng 3 cột: ngày, loại, câu tìm.
        assert!(dong.iter().all(|l| l.split('\t').count() == 3));
        // Quá trần thì xoay sang file .cu.
        fs::write(&p, vec![b'x'; TRAN_BYTE as usize]).unwrap();
        nk.ghi(Loai::Khong, "abc");
        assert!(p.with_extension("tsv.cu").exists());
        assert_eq!(fs::read_to_string(&p).unwrap().lines().count(), 1);
        // Tắt thì không ghi gì.
        NhatKy::tat().ghi(Loai::Khong, "abc");
        let _ = fs::remove_dir_all(&d);
    }
}
