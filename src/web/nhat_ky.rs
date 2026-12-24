//! Nhật ký câu tìm không ra kết quả hoặc kết quả kém: để biết người dùng hỏi gì mà kho, từ điển
//! hay trả lời soạn sẵn chưa đáp được, và làm bộ câu đo mới. Mỗi dòng chỉ có ngày, loại và câu
//! tìm; không ghi địa chỉ IP, giờ, trình duyệt hay bất kỳ thông tin nào về người gõ. Tắt bằng `LUAT_NHAT_KY=0`.
//!
//! Chữ trong nhật ký do người lạ gõ nên không tin được: có trần mỗi câu và mỗi loại một ngày, bỏ
//! câu có liên kết hay thông tin cá nhân, và chỉ dùng để người xem lại (xem `phan_hoi`).

use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Thư mục con trong thư mục chỉ mục; `search::clear_dir` giữ lại khi dựng lại chỉ mục.
pub const THU_MUC: &str = "nhat-ky";
const TEN_FILE: &str = "tim-khong-ra.tsv";
/// Nội dung góp ý kèm lượt báo sai: `ngày<TAB>câu tìm<TAB>góp ý`. File riêng để dạng ba cột của nhật ký giữ nguyên.
const TEN_GOP_Y: &str = "gop-y.tsv";
/// Góp ý ngắn hơn chừng này ký tự (không kể khoảng trắng) thì không đủ để người xem lại hiểu.
/// `app.js` dùng cùng hai số này.
const GOP_Y_IT_NHAT: usize = 10;
const GOP_Y_NHIEU_NHAT: usize = 500;
/// Quá cỡ này thì file đang ghi thành `.cu` (đè bản cũ trước đó): tổng dung lượng không quá 2 lần.
const TRAN_BYTE: u64 = 1024 * 1024;
const TRAN_KY_TU: usize = 160;

/// Mỗi câu (kể cả khi đổi cách viết) mỗi loại ghi tối đa chừng này lần một ngày.
const TRAN_CAU: u32 = 3;
/// Mỗi loại ghi tối đa chừng này dòng một ngày: gửi dồn cũng không đẩy mất câu của các ngày khác.
const TRAN_NGAY: u32 = 300;

/// Vì sao câu tìm được ghi lại.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Loai {
    /// Không có kết quả nào.
    Khong,
    /// Phải bỏ bớt một từ của câu mới có kết quả.
    Noi,
    /// AI xếp lại thấy cả các điều đầu đều không hợp câu hỏi (điểm thấp).
    Kem,
    /// Người dùng bấm "Kết quả này sai?" ở khối AI chọn, viết góp ý rồi kéo để gửi.
    Sai,
}

impl Loai {
    pub const MOI: [Loai; 4] = [Loai::Khong, Loai::Noi, Loai::Kem, Loai::Sai];

    fn ma(self) -> &'static str {
        match self {
            Loai::Khong => "khong",
            Loai::Noi => "noi",
            Loai::Kem => "kem",
            Loai::Sai => "sai",
        }
    }
}

/// Một dòng nhật ký đã đọc lại.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dong {
    pub ngay: String,
    pub loai: Loai,
    pub cau: String,
}

/// Một góp ý kèm lượt báo sai.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GopY {
    pub ngay: String,
    pub cau: String,
    pub noi_dung: String,
}

/// Góp ý đã gọn về một dòng. None = quá ngắn, gõ bừa một hai ký tự, hoặc có liên kết hay thông tin cá nhân.
pub fn gop_y_sach(s: &str) -> Option<String> {
    let s = mot_dong(s);
    if co_rieng_tu(&s.to_lowercase()) {
        return None;
    }
    let chu = s.chars().filter(|c| !c.is_whitespace()).count();
    let khac: std::collections::HashSet<char> = s.chars().filter(|c| c.is_alphanumeric()).collect();
    (chu >= GOP_Y_IT_NHAT && khac.len() >= 4).then(|| s.chars().take(GOP_Y_NHIEU_NHAT).collect())
}

fn doc_dong(l: &str) -> Option<Dong> {
    let mut o = l.splitn(3, '\t');
    let (ngay, ma, cau) = (o.next()?, o.next()?, o.next()?);
    Some(Dong {
        ngay: ngay.into(),
        loai: Loai::MOI.into_iter().find(|x| x.ma() == ma)?,
        cau: cau.into(),
    })
}

/// Hai câu hỏi cùng ý thì cùng khóa: bỏ dấu, bỏ từ hỏi, không kể thứ tự từ.
pub fn khoa_cau(q: &str) -> String {
    let sach: String = q
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let mut tu: Vec<String> = super::tu_dien::phan_tich(&sach)
        .tu
        .iter()
        .map(|w| super::tu_dien::gap(w))
        .collect();
    tu.sort();
    tu.dedup();
    tu.join(" ")
}

/// Số dòng đã ghi trong ngày.
#[derive(Default)]
struct Dem {
    ngay: String,
    cau: HashMap<(Loai, String), u32>,
    loai: HashMap<Loai, u32>,
}

impl Dem {
    /// Còn chỗ thì tính thêm một dòng.
    fn them(&mut self, loai: Loai, khoa: String) -> bool {
        let n = self.loai.entry(loai).or_default();
        let c = self.cau.entry((loai, khoa)).or_default();
        if *n >= TRAN_NGAY || *c >= TRAN_CAU {
            return false;
        }
        *n += 1;
        *c += 1;
        true
    }
}

pub struct NhatKy {
    /// `None` = tắt.
    duong: Option<PathBuf>,
    khoa: Mutex<Dem>,
}

impl NhatKy {
    pub fn tat() -> Self {
        NhatKy {
            duong: None,
            khoa: Default::default(),
        }
    }

    pub fn mo(index_dir: &Path) -> Self {
        NhatKy {
            duong: Some(index_dir.join(THU_MUC).join(TEN_FILE)),
            khoa: Default::default(),
        }
    }

    pub fn duong(&self) -> Option<&Path> {
        self.duong.as_deref()
    }

    /// Ghi một dòng `ngày<TAB>loại<TAB>câu tìm`. Lỗi ghi không làm hỏng trang kết quả.
    pub fn ghi(&self, loai: Loai, q: &str) {
        self.ghi_kem(loai, q, None);
    }

    /// Ghi một lượt báo sai cùng góp ý (đã qua `gop_y_sach`). Chung trần với lượt báo: lượt không
    /// được ghi thì góp ý cũng không.
    pub fn bao_sai(&self, q: &str, gop_y: &str) {
        self.ghi_kem(Loai::Sai, q, Some(gop_y));
    }

    fn ghi_kem(&self, loai: Loai, q: &str, gop_y: Option<&str>) {
        let Some(p) = &self.duong else { return };
        let Some(q) = gon(q) else { return };
        let khoa = khoa_cau(&q);
        let Ok(mut dem) = self.khoa.lock() else {
            return;
        };
        let ngay = chrono::Utc::now().format("%Y-%m-%d").to_string();
        if dem.ngay != ngay {
            // Sang ngày mới, hoặc máy chủ vừa chạy lại: đếm tiếp từ các dòng đã ghi hôm nay.
            *dem = Dem {
                ngay: ngay.clone(),
                ..Default::default()
            };
            for d in self.doc().into_iter().filter(|d| d.ngay == ngay) {
                dem.them(d.loai, khoa_cau(&d.cau));
            }
        }
        if dem.them(loai, khoa) {
            let _ = ghi_dong(p, &format!("{ngay}\t{}\t{q}\n", loai.ma()));
            if let Some(g) = gop_y {
                let _ = ghi_dong(&p.with_file_name(TEN_GOP_Y), &format!("{ngay}\t{q}\t{g}\n"));
            }
        }
    }

    /// Mọi dòng còn giữ, cũ trước; dòng hỏng thì bỏ qua.
    pub fn doc(&self) -> Vec<Dong> {
        let Some(p) = &self.duong else {
            return Vec::new();
        };
        doc_file(p, doc_dong)
    }

    /// Mọi góp ý còn giữ, cũ trước.
    pub fn doc_gop_y(&self) -> Vec<GopY> {
        let Some(p) = &self.duong else {
            return Vec::new();
        };
        doc_file(&p.with_file_name(TEN_GOP_Y), |l| {
            let mut o = l.splitn(3, '\t');
            Some(GopY {
                ngay: o.next()?.into(),
                cau: o.next()?.into(),
                noi_dung: o.next()?.into(),
            })
        })
    }
}

/// Đọc file `.cu` rồi file đang ghi.
fn doc_file<T>(p: &Path, dong: impl Fn(&str) -> Option<T>) -> Vec<T> {
    [p.with_extension("tsv.cu"), p.to_path_buf()]
        .iter()
        .filter_map(|p| fs::read(p).ok())
        .flat_map(|b| {
            String::from_utf8_lossy(&b)
                .lines()
                .filter_map(&dong)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Câu có liên kết hoặc tên miền: quảng cáo, không phải câu hỏi luật.
fn co_lien_ket(s: &str) -> bool {
    const DUOI: [&str; 14] = [
        "com", "net", "org", "vn", "info", "xyz", "io", "me", "top", "site", "shop", "online",
        "club", "link",
    ];
    s.contains("://")
        || s.split_whitespace().any(|w| {
            let mien = w.split(['/', '?', ':']).next().unwrap_or("");
            w.starts_with("www.")
                || mien.rsplit_once('.').is_some_and(|(ten, duoi)| {
                    DUOI.contains(&duoi) && ten.ends_with(|c: char| c.is_ascii_alphanumeric())
                })
        })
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

/// Bỏ ký tự điều khiển, gộp khoảng trắng về một dòng.
fn mot_dong(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Có vẻ là thông tin cá nhân (thư điện tử, dãy số dài như số điện thoại, số định danh) hoặc có
/// liên kết. Nhận chữ đã viết thường.
fn co_rieng_tu(s: &str) -> bool {
    if s.contains('@') || co_lien_ket(s) {
        return true;
    }
    let mut lien = 0;
    for c in s.chars() {
        if c.is_ascii_digit() {
            lien += 1;
            if lien >= 9 {
                return true;
            }
        } else if !matches!(c, ' ' | '.' | '-') {
            lien = 0;
        }
    }
    false
}

/// Gọn câu tìm về một dòng, viết thường, cắt độ dài. Câu rỗng hoặc có thông tin cá nhân, liên kết
/// thì không ghi.
fn gon(q: &str) -> Option<String> {
    let s = mot_dong(q).to_lowercase();
    if s.is_empty() || co_rieng_tu(&s) {
        return None;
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
        // Liên kết, tên miền: không ghi. Dấu chấm trong câu thường thì không sao.
        for q in [
            "xem https://a.b/c",
            "vay tiền nhanh tại abc.com",
            "www.abc.vn/x",
        ] {
            assert_eq!(gon(q), None, "{q}");
        }
        assert!(gon("lương 5.310.000 đồng. phạt thế nào").is_some());
        // Số hiệu văn bản thì vẫn ghi.
        assert_eq!(
            gon("nghị định 168/2024/NĐ-CP").as_deref(),
            Some("nghị định 168/2024/nđ-cp")
        );
        assert_eq!(gon(&"a".repeat(500)).unwrap().chars().count(), TRAN_KY_TU);
    }

    #[test]
    fn gop_y_phai_co_noi_dung() {
        assert_eq!(
            gop_y_sach("  Phải là\tLuật Đất đai\n2024 ").as_deref(),
            Some("Phải là Luật Đất đai 2024")
        );
        for s in [
            "",
            "sai rồi",
            "aaaaaaaaaaaaaaaa",
            "..........................",
            "gọi tôi số 0912 345 678 nhé",
            "xem trang www.abc.vn/x nhé",
            "thư về A@example.com giúp",
        ] {
            assert_eq!(gop_y_sach(s), None, "{s}");
        }
        let dai = gop_y_sach(&"điều luật ".repeat(200)).unwrap();
        assert_eq!(dai.chars().count(), GOP_Y_NHIEU_NHAT);
    }

    #[test]
    fn gop_y_chung_tran_voi_luot_bao() {
        let d = std::env::temp_dir().join(format!("luat-gop-y-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let nk = NhatKy::mo(&d);
        for i in 0..TRAN_CAU + 2 {
            nk.bao_sai("Tuổi nghỉ hưu", &format!("góp ý thứ {i}"));
        }
        let g = nk.doc_gop_y();
        assert_eq!(
            (g.len(), nk.doc().len()),
            (TRAN_CAU as usize, TRAN_CAU as usize)
        );
        assert_eq!(
            (g[0].cau.as_str(), g[0].noi_dung.as_str()),
            ("tuổi nghỉ hưu", "góp ý thứ 0")
        );
        let _ = fs::remove_dir_all(&d);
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
        // Gửi dồn một câu, đổi cách viết cho khác: vẫn tính là một câu, có trần mỗi ngày.
        for q in [
            "mức phạt xây nhà",
            "XÂY NHÀ mức phạt",
            "muc phat xay nha",
            "phạt mức xây nhà",
        ] {
            nk.ghi(Loai::Noi, q);
        }
        assert_eq!(nk.doc().len(), 4);
        // Máy chủ chạy lại thì đếm tiếp, không đếm lại từ đầu; loại khác tính riêng.
        let nk = NhatKy::mo(&d);
        nk.ghi(Loai::Noi, "mức phạt xây nhà");
        assert_eq!(nk.doc().len(), 4);
        nk.ghi(Loai::Sai, "mức phạt xây nhà");
        assert_eq!(nk.doc().last().unwrap().loai, Loai::Sai);
        // Trần cả ngày của một loại.
        for i in 0..TRAN_NGAY + 20 {
            nk.ghi(Loai::Kem, &format!("câu số{i}"));
        }
        let kem = nk.doc().iter().filter(|x| x.loai == Loai::Kem).count();
        assert_eq!(kem, TRAN_NGAY as usize);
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
