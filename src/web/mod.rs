//! Web tra cứu: axum + Tantivy, HTML dựng ở máy chủ.

pub mod ai_chon;
pub mod anh_bang;
pub mod ban_dich;
pub mod bang;
pub mod bien_bao;
pub mod co_quan;
pub mod da_ngu;
pub mod doi;
pub mod giao_thong;
pub mod hang_cho;
pub mod html;
pub mod luong_vung;
pub mod luot_ai;
pub mod moi;
pub mod ngon_ngu;
pub mod nhat;
pub mod nhat_ky;
pub mod phan_hoi;
pub mod quoc_te;
pub mod search;
pub mod so_ghi;
pub mod them_dau;
pub mod tinh;
pub mod tra_bang;
pub mod tra_loi;
pub mod trang_thai;
pub mod tu_dien;
pub mod ve;
pub mod viec_nen;
pub mod y_dinh;

use crate::store::Manifest;
use anyhow::{Context, Result};
use axum::extract::{Path as AxPath, Query, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::Extension;
use axum::Router;
use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use tower_http::set_header::SetResponseHeaderLayer;
use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Clone, Deserialize)]
pub struct CatItem {
    pub id: String,
    pub so_ky_hieu: String,
    pub loai: String,
    pub co_quan: String,
    pub ngay_ban_hanh: Option<NaiveDate>,
    #[allow(dead_code)]
    pub ngay_hieu_luc: Option<NaiveDate>,
    pub trich_yeu: String,
    pub so_dieu: usize,
    /// URL trang nguồn của văn bản.
    #[serde(default)]
    pub nguon: String,
    /// Tên nguồn (vd. "Công báo", "vanban.chinhphu.vn"). Danh mục cũ chưa có trường này.
    #[serde(default)]
    pub nguon_ten: Option<String>,
    /// Lĩnh vực (0 đến 2 nhóm, tự phân loại). Danh mục cũ chưa có trường này.
    #[serde(default)]
    pub linh_vuc: Vec<String>,
    /// het_hieu_luc | chua_co_hieu_luc | con_hieu_luc | "" (chưa rõ).
    #[serde(default)]
    pub tinh_trang: String,
    /// Nhóm ở trang tổng quan (vị trí trong `moi::NHOM`), tính lúc nạp danh mục.
    #[serde(skip)]
    pub nhom: Vec<u8>,
    /// Văn bản mới có làm hết hiệu lực văn bản khác; chỉ tính cho văn bản gần đây.
    #[serde(skip)]
    pub thay_the: bool,
    /// Văn bản đã ban hành nhưng chưa có hiệu lực sẽ thay văn bản này: (mã, ngày bắt đầu thay).
    /// Tính lúc nạp danh mục từ quan hệ của các văn bản chưa có hiệu lực.
    #[serde(skip)]
    pub thay_boi: Option<(String, NaiveDate)>,
    /// Văn bản chưa có hiệu lực: mã các văn bản đang áp dụng mà nó sẽ thay.
    #[serde(skip)]
    pub thay_cho: Vec<String>,
    /// Ngày nội dung đổi lần cuối (`data/ngay-doi.tsv`); None = kho cũ chưa ghi.
    #[serde(skip)]
    pub ngay_doi: Option<NaiveDate>,
}

impl CatItem {
    pub fn nam(&self) -> String {
        self.ngay_ban_hanh
            .map(|d| d.format("%Y").to_string())
            .unwrap_or_default()
    }
}

#[derive(Deserialize)]
struct Catalog {
    van_ban: Vec<CatItem>,
}

/// Trích yếu nói tới phương tiện (xe cơ giới, tàu biển, tàu bay...) mà bộ xếp lĩnh vực theo từ khóa
/// của kho chưa xếp vào giao thông (vd. "kiểm định xe cơ giới" bị xếp vào môi trường vì có chữ
/// "bảo vệ môi trường"): web đặt giao thông lên đầu, giữ tối đa 2 lĩnh vực. Chỉ chỉnh khi hiển thị;
/// lần dựng dữ liệu sau có thể đưa luật này vào `quan_he::linh_vuc`.
fn bo_sung_linh_vuc(c: &mut CatItem) {
    const GT: &str = "Đất đai, xây dựng, giao thông";
    const KW: [&str; 10] = [
        "xe cơ giới",
        "xe máy chuyên dùng",
        "đăng kiểm",
        "kiểm định xe",
        "giấy phép lái xe",
        "xe mô tô",
        "xe gắn máy",
        "xe ô tô",
        "tàu biển",
        "tàu bay",
    ];
    if c.linh_vuc.iter().any(|l| l == GT) {
        return;
    }
    let t = c.trich_yeu.to_lowercase();
    if KW.iter().any(|k| t.contains(k)) {
        c.linh_vuc.insert(0, GT.to_string());
        c.linh_vuc.truncate(2);
    }
}

/// Số lượt tìm chạy cùng lúc khi máy chủ không đặt khác (`cua_tim`).
const LUOT_TIM: usize = 4;
/// Số trang văn bản đọc cùng lúc.
pub const LUOT_VAN_BAN: usize = 2;
/// Chờ tới lượt lâu hơn mức này thì báo đang đông.
const CHO_LUOT: std::time::Duration = std::time::Duration::from_secs(15);

/// Cửa của trang tìm: `cung_luc` lượt chạy, tối đa 50 lượt đứng chờ.
pub fn cua_tim(cung_luc: usize) -> hang_cho::Cua {
    hang_cho::Cua::moi(cung_luc, 50, CHO_LUOT)
}

pub struct App {
    pub data_root: PathBuf,
    /// Tiền tố đường dẫn khi chạy sau reverse proxy, vd. "/luat".
    pub base: String,
    /// Gốc URL kho bản gốc (vd. R2 có tên miền riêng). Không đặt = trỏ về URL của nguồn.
    pub goc_base: Option<String>,
    /// Địa chỉ công khai của trang, gồm cả tiền tố (vd. https://example.com/luat): dùng cho
    /// canonical, Open Graph và sitemap. Không đặt = dùng đường dẫn tương đối theo `base`.
    pub site_url: Option<String>,
    pub as_of: Option<DateTime<Utc>>,
    pub catalog: Vec<CatItem>,
    pub ids: HashSet<String>,
    /// Vị trí của mỗi văn bản trong `catalog`, để gắn nguồn vào từng kết quả tìm.
    pub by_id: HashMap<String, usize>,
    pub loai_counts: Vec<(String, usize)>,
    pub years: Vec<String>,
    pub search: search::Search,
    /// Số ký hiệu (chuẩn hóa bằng `thieu::norm`) → mã văn bản, để nối các số hiệu nhắc trong nội dung.
    pub so_map: HashMap<String, String>,
    /// Số hiệu đã chuẩn hóa → mọi văn bản mang số đó. Chỉ sổ ghi theo tài khoản cần, dựng lúc dùng.
    theo_so: std::sync::OnceLock<HashMap<String, Vec<usize>>>,
    /// Đăng nhập và sổ ghi theo tài khoản; None = trang chạy không có tài khoản.
    pub tai_khoan: Option<so_ghi::TaiKhoan>,
    /// Nhật ký câu tìm không ra kết quả (không ghi thông tin người gõ).
    pub nhat_ky: nhat_ky::NhatKy,
    /// Văn bản chỉ đạo điều hành (chỉ có số hiệu, ngày, trích yếu, liên kết nguồn), mới trước.
    pub dieu_hanh: Vec<DhMuc>,
    /// Danh mục điều ước quốc tế (trang /quoc-te).
    pub quoc_te: quoc_te::QuocTe,
    /// Khối "AI chọn" (mô hình xếp lại); None = không có mô hình hoặc đã tắt.
    pub ai_chon: Option<ai_chon::AiChon>,
    /// Phép thử các phần AI, cho `/trang-thai`.
    pub do_ai: trang_thai::DoAi,
    /// Số lượt tìm chạy cùng lúc, số người đứng chờ.
    pub cua_tim: hang_cho::Cua,
    /// Như `cua_tim`, cho trang văn bản.
    pub cua_van_ban: hang_cho::Cua,
    /// Trả lời soạn sẵn (`data/tra-loi`), gồm cả thẻ đang ẩn vì cần soát lại.
    pub tra_loi: Vec<tra_loi::The>,
    /// Hiện cả bản nháp chưa duyệt (máy thử).
    pub tra_loi_nhap: bool,
    /// Câu hỏi gắn sẵn vào điều luật, để gợi ý khi gõ.
    pub cau_san: Vec<y_dinh::CauSan>,
    /// Bảng mức phạt giao thông và các lý do bảng có thể đã cũ; None = kho không có bảng.
    pub muc_phat: Option<(crate::muc_phat::Bang, Vec<String>)>,
    /// Biển báo và vạch kẻ đường, tách từ quy chuẩn báo hiệu đường bộ.
    pub bien_bao: Option<bien_bao::Bo>,
    /// Nghị định lương tối thiểu đã tách Phụ lục địa bàn, cũ trước.
    pub luong_vung: Vec<luong_vung::Nd>,
    /// Căn cứ của công cụ tính (`data/tinh`), đã soát với kho.
    pub tinh: Vec<tra_loi::The>,
    /// Ảnh trang gốc của bảng trong bản scan, theo mã văn bản.
    pub anh_bang: anh_bang::Bo,
    /// Các lần luật sửa luật, cho trang "Thay đổi gì?" (đọc ở luồng nền sau khi mở).
    pub thay_doi: Arc<doi::KhoLuoi>,
    /// Luật Nhật Bản cho người Việt (`data/nuoc-ngoai/jp`), tách khỏi luật Việt Nam; None = không có dữ liệu.
    pub nhat: Option<nhat::Kho>,
    /// Bản dịch tham khảo tiếng Anh, tiếng Nhật theo mã văn bản (`data/ban-dich`).
    pub ban_dich: ban_dich::Kho,
}

/// Một văn bản chỉ đạo điều hành kèm các từ đã tách sẵn để lọc theo từ khóa.
pub struct DhMuc {
    pub m: crate::dieu_hanh::Muc,
    /// Từ có dấu (chữ thường, NFC) của tên loại và trích yếu.
    tu: Vec<String>,
    /// Như `tu` nhưng đã bỏ dấu.
    kd: Vec<String>,
    /// Số hiệu chữ thường, có dấu và không dấu.
    so: String,
    so_kd: String,
}

fn tach_tu(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

impl DhMuc {
    pub fn moi(m: crate::dieu_hanh::Muc) -> Self {
        let chu: String = format!("{} {}", m.loai(), m.trich_yeu)
            .nfc()
            .collect::<String>()
            .to_lowercase();
        let so: String = m.so.nfc().collect::<String>().to_lowercase();
        DhMuc {
            tu: tach_tu(&chu),
            kd: tach_tu(&tu_dien::gap(&chu)),
            so_kd: tu_dien::gap(&so),
            so,
            m,
        }
    }

    /// Một từ của câu lọc khớp khi nó là một từ của tên loại hoặc trích yếu, hoặc nằm trong số
    /// hiệu. Từ gõ có dấu thì so đúng dấu ("bão" không khớp "bảo đảm"); gõ không dấu thì so
    /// không dấu.
    fn khop(&self, w: &str) -> bool {
        let wk = tu_dien::gap(w);
        if self.so.contains(w) || self.so_kd.contains(wk.as_str()) {
            return true;
        }
        let co_dau = wk != w;
        tach_tu(w).iter().zip(tach_tu(&wk)).all(|(a, k)| {
            if co_dau {
                self.tu.contains(a)
            } else {
                self.kd.contains(&k)
            }
        })
    }
}

impl App {
    /// Văn bản chỉ đạo điều hành có số hiệu, tên loại hoặc trích yếu chứa mọi từ của `q`, lọc
    /// thêm theo năm và loại; chuỗi rỗng = không lọc.
    pub fn loc_dieu_hanh(&self, q: &str, nam: &str, loai: &str) -> Vec<&DhMuc> {
        let q: String = q.nfc().collect::<String>().to_lowercase();
        let tu: Vec<&str> = q.split_whitespace().collect();
        self.dieu_hanh
            .iter()
            .filter(|d| nam.is_empty() || d.m.ngay.starts_with(nam))
            .filter(|d| loai.is_empty() || d.m.loai() == loai)
            .filter(|d| tu.iter().all(|t| d.khop(t)))
            .collect()
    }
}

pub struct Config {
    pub data_root: PathBuf,
    pub index_dir: PathBuf,
    pub base: String,
    pub goc_base: Option<String>,
    pub site_url: Option<String>,
    /// Ghi nhật ký câu tìm không ra kết quả vào thư mục chỉ mục.
    pub nhat_ky: bool,
    /// Thư mục mô hình tìm theo nghĩa (xem `crate::nghia`); None = tắt tìm theo nghĩa.
    pub mo_hinh_dir: Option<PathBuf>,
    /// Dịch vụ embedding dùng chung (xem `crate::nghia_xa`); None = nhúng câu hỏi tại chỗ.
    pub nhung_xa: Option<crate::nghia_xa::CauHinh>,
    /// Dịch vụ đọc kỹ cho khối "AI chọn" (xem `crate::xep_xa`); None = dùng mô hình ở
    /// `<mô hình>/doc-ky` nếu có, không thì chỉ mô hình nhỏ.
    pub doc_ky_xa: Option<crate::nghia_xa::CauHinh>,
    /// Số luồng cho mô hình chạy tại chỗ của khối "AI chọn"; 0 = tắt khối này.
    pub ai_chon_luong: usize,
    /// Hiện cả trả lời soạn sẵn chưa duyệt (chỉ dùng ở máy thử).
    pub tra_loi_nhap: bool,
}

/// Nạp khối "AI chọn". Mô hình lớn (đọc kỹ) lấy ở dịch vụ nếu đã cấu hình, không thì ở
/// `<mô hình>/doc-ky`; mô hình nhỏ ở `<mô hình>/xep-lai` làm dự phòng, hoặc làm chính khi không có
/// mô hình lớn. Đây là phần thêm: không có mô hình nào thì trang không có khối này.
/// Kèm theo là cách thử mô hình lớn cho `/trang-thai`.
fn nap_ai_chon(cfg: &Config) -> (Option<ai_chon::AiChon>, trang_thai::Phan) {
    use crate::nghia::{co_doc_ky, co_xep_lai, XepLai, DOC_KY_TEN, XEP_LAI_TEN};
    let mut thu = trang_thai::Phan::Tat;
    let Some(dir) = cfg.mo_hinh_dir.as_ref().filter(|_| cfg.ai_chon_luong > 0) else {
        return (None, thu);
    };
    let luong = cfg.ai_chon_luong;
    let bao_loi = |ten: &str, e: anyhow::Error| {
        eprintln!("AI chọn: không nạp được mô hình {ten} ({e:#}).");
    };
    let mut mo_ta: Vec<String> = Vec::new();
    let mut ky: Option<ai_chon::Cham> = None;
    if let Some(c) = &cfg.doc_ky_xa {
        match crate::xep_xa::XepXa::mo(c.clone()) {
            Ok(x) => {
                // Trang kết quả không ghi địa chỉ; chỉ nhật ký của máy chủ có.
                mo_ta.push(format!("đọc kỹ {DOC_KY_TEN} qua {}", x.url()));
                let x = Arc::new(x);
                let x2 = x.clone();
                thu = trang_thai::Phan::Xa(Box::new(move || {
                    x2.cham("kiểm tra", &["Điều 1. Phạm vi điều chỉnh".to_string()])
                        .is_ok()
                }));
                ky = Some(Box::new(move |q, d| x.cham(q, d)));
            }
            Err(e) => {
                thu = trang_thai::Phan::Xa(Box::new(|| false));
                bao_loi(DOC_KY_TEN, e);
            }
        }
    } else if co_doc_ky(dir) {
        match XepLai::mo_doc_ky(dir, luong) {
            Ok(m) => {
                mo_ta.push(format!("đọc kỹ {DOC_KY_TEN} tại chỗ"));
                thu = trang_thai::Phan::TaiCho;
                ky = Some(Box::new(move |q, d| m.cham(q, d)));
            }
            Err(e) => bao_loi(DOC_KY_TEN, e),
        }
    }
    let mut nhanh: Option<ai_chon::Cham> = None;
    if co_xep_lai(dir) {
        match XepLai::mo(dir, luong) {
            Ok(m) => {
                mo_ta.push(format!("đọc nhanh {XEP_LAI_TEN}"));
                nhanh = Some(Box::new(move |q, d| m.cham(q, d)));
            }
            Err(e) => bao_loi(XEP_LAI_TEN, e),
        }
    }
    if nhanh.is_none() && ky.is_none() {
        eprintln!("AI chọn: tắt (chưa có mô hình ở {}).", dir.display());
        return (None, thu);
    }
    match ai_chon::AiChon::voi(nhanh, ky) {
        Ok(a) => {
            eprintln!("AI chọn: bật, {} ({luong} luồng).", mo_ta.join(", "));
            (Some(a), thu)
        }
        Err(e) => {
            eprintln!("AI chọn: tắt ({e:#}).");
            (None, thu)
        }
    }
}

/// Hàm nhúng câu hỏi qua dịch vụ dùng chung, có đường lui. Dịch vụ lỗi (quá hạn chờ, đang nghỉ sau
/// ngắt mạch, lệch mô hình) thì lượt đó trả lỗi để máy tìm chỉ tìm theo từ; nếu máy có mô hình
/// tại chỗ thì nạp nó ở luồng nền (một lần) và các lượt lỗi sau dùng mô hình tại chỗ. Bình thường
/// mô hình tại chỗ không nằm trong bộ nhớ.
fn nhung_co_duong_lui(
    xa: Arc<crate::nghia_xa::NhungXa>,
    tai_cho: Option<PathBuf>,
) -> search::NhungCauHoi {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::OnceLock;
    let du_phong: Arc<OnceLock<Option<crate::nghia::MoHinh>>> = Arc::new(OnceLock::new());
    let dang_nap = AtomicBool::new(false);
    Box::new(move |q| {
        let loi = match xa.nhung_cau_hoi(q) {
            Ok(v) => return Ok((v, search::NguonNhung::DichVu)),
            Err(e) => e,
        };
        if let Some(Some(mh)) = du_phong.get() {
            return Ok((mh.nhung_cau_hoi(q)?, search::NguonNhung::TaiCho));
        }
        if let Some(dir) = &tai_cho {
            if !dang_nap.swap(true, Ordering::Relaxed) {
                let (dir, o) = (dir.clone(), du_phong.clone());
                std::thread::spawn(move || {
                    let mh = crate::nghia::MoHinh::mo(&dir, 1);
                    match &mh {
                        Ok(_) => eprintln!(
                            "Tìm theo nghĩa: qai-embed chưa dùng được, đã nạp mô hình tại chỗ làm dự phòng."
                        ),
                        Err(e) => eprintln!(
                            "Tìm theo nghĩa: không nạp được mô hình dự phòng tại chỗ ({e:#})."
                        ),
                    }
                    let _ = o.set(mh.ok());
                });
            }
        }
        Err(loi)
    })
}

/// Nối văn bản chưa có hiệu lực với văn bản đang áp dụng mà nó sẽ thay, để trang tìm và trang văn
/// bản nói rõ hiện áp dụng bản nào, tới ngày nào. Chỉ đọc file của văn bản chưa có hiệu lực (ít).
fn ghi_sap_thay(root: &std::path::Path, ds: &mut [CatItem]) {
    let vi_tri: HashMap<String, usize> = ds
        .iter()
        .enumerate()
        .map(|(i, c)| (c.id.clone(), i))
        .collect();
    for i in 0..ds.len() {
        if ds[i].tinh_trang != "chua_co_hieu_luc" {
            continue;
        }
        let Some(ngay) = ds[i].ngay_hieu_luc else {
            continue;
        };
        let Ok(d) = search::load_doc(root, &ds[i].id) else {
            continue;
        };
        for q in d.quan_he.iter().filter(|q| q.loai == "thay_the") {
            let Some(&j) = q.id.as_ref().and_then(|id| vi_tri.get(id)) else {
                continue;
            };
            if j == i
                || matches!(
                    ds[j].tinh_trang.as_str(),
                    "het_hieu_luc" | "chua_co_hieu_luc"
                )
            {
                continue;
            }
            // Hai văn bản cùng thay một văn bản: lấy bản có hiệu lực sớm hơn.
            if ds[j].thay_boi.as_ref().is_none_or(|x| ngay < x.1) {
                ds[j].thay_boi = Some((ds[i].id.clone(), ngay));
            }
            let cu = ds[j].id.clone();
            if !ds[i].thay_cho.contains(&cu) {
                ds[i].thay_cho.push(cu);
            }
        }
    }
}

impl App {
    pub fn load(cfg: Config) -> Result<Self> {
        let cat_path = cfg.data_root.join("data/catalog.json");
        let mut cat: Catalog = serde_json::from_slice(
            &std::fs::read(&cat_path).with_context(|| format!("đọc {}", cat_path.display()))?,
        )?;
        // Gói Thông tư, Quyết định (goi/, tải từ GitHub Releases): có thì gộp vào danh mục.
        let goi_cat = cfg
            .data_root
            .join(crate::build::GOI_DIR)
            .join("data/catalog.json");
        if let Ok(b) = std::fs::read(&goi_cat) {
            let g: Catalog =
                serde_json::from_slice(&b).with_context(|| format!("đọc {}", goi_cat.display()))?;
            eprintln!("Gói dữ liệu: {} văn bản.", g.van_ban.len());
            cat.van_ban.extend(g.van_ban);
            cat.van_ban.sort_by(|a, b| {
                b.ngay_ban_hanh
                    .cmp(&a.ngay_ban_hanh)
                    .then(a.so_ky_hieu.cmp(&b.so_ky_hieu))
            });
        }
        let manifest: Manifest = std::fs::read(cfg.data_root.join("data/manifest.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let as_of = crate::build::as_of(&manifest);
        // Danh mục cũ còn văn bản trống loại (nguồn để trống): bù theo số ký hiệu.
        for c in cat.van_ban.iter_mut().filter(|c| c.loai.trim().is_empty()) {
            if let Some(l) = crate::build::loai_theo_so(&c.so_ky_hieu) {
                c.loai = l.to_string();
            }
        }
        for c in cat.van_ban.iter_mut() {
            bo_sung_linh_vuc(c);
            c.nhom = moi::xep_nhom(c);
        }
        // Khung "3 tháng gần đây" chỉ trôi tới theo ngày, nên lúc nạp đọc quan hệ của văn bản
        // trong khung là đủ cho tới lần khởi động sau.
        let nay = html::today_vn();
        let moi_nhat = cat.van_ban.iter().filter_map(|c| c.ngay_ban_hanh).max();
        let tu = moi::tu_ngay(moi_nhat.map_or(nay, |d| d.min(nay)));
        for c in cat.van_ban.iter_mut() {
            if c.ngay_ban_hanh.is_some_and(|d| d >= tu) {
                c.thay_the = moi::doc_thay_the(&cfg.data_root, &c.id);
            }
        }
        ghi_sap_thay(&cfg.data_root, &mut cat.van_ban);
        let mut ngay_doi = crate::ngay_doi::doc(&cfg.data_root)?;
        ngay_doi.extend(crate::ngay_doi::doc(
            &cfg.data_root.join(crate::build::GOI_DIR),
        )?);
        for c in cat.van_ban.iter_mut() {
            c.ngay_doi = ngay_doi.get(&c.id).copied();
        }
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for c in &cat.van_ban {
            *counts.entry(c.loai.clone()).or_default() += 1;
        }
        let mut loai_counts: Vec<(String, usize)> = counts.into_iter().collect();
        loai_counts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut years: Vec<String> = cat
            .van_ban
            .iter()
            .map(|c| c.nam())
            .filter(|y| !y.is_empty())
            .collect();
        years.sort();
        years.dedup();
        years.reverse();
        let id_list: Vec<String> = cat.van_ban.iter().map(|c| c.id.clone()).collect();
        let t = std::time::Instant::now();
        let meta = cat
            .van_ban
            .iter()
            .map(|c| search::DocMeta {
                id: c.id.clone(),
                loai: c.loai.clone(),
                so_ky_hieu: c.so_ky_hieu.clone(),
                co_quan: c.co_quan.clone(),
                trich_yeu: c.trich_yeu.clone(),
                ngay_ban_hanh: c.ngay_ban_hanh,
                linh_vuc: c.linh_vuc.clone(),
                tinh_trang: c.tinh_trang.clone(),
            })
            .collect();
        let mut search = search::Search::open_or_build(&cfg.data_root, &cfg.index_dir, meta)?;
        eprintln!(
            "Chỉ mục sẵn sàng sau {:.1}s ({} văn bản).",
            t.elapsed().as_secs_f32(),
            id_list.len()
        );
        // Tìm theo nghĩa là phần thêm: thiếu mô hình, thiếu kho vectơ hay nạp lỗi thì máy chủ
        // vẫn chạy, chỉ tìm theo từ.
        // Đã cấu hình dịch vụ nhúng mà không nối được (lệch mô hình, thiếu kho vectơ) thì
        // `/trang-thai` vẫn phải báo lỗi.
        let mut do_nhung = match (&cfg.nhung_xa, &cfg.mo_hinh_dir) {
            (Some(_), Some(_)) => trang_thai::Phan::Xa(Box::new(|| false)),
            _ => trang_thai::Phan::Tat,
        };
        if let Some(dir) = &cfg.mo_hinh_dir {
            use crate::nghia_xa::{Khop, NhungXa, HAN_CHO_KIEM};
            let kho_dir = cfg.index_dir.join(crate::nghia::THU_MUC);
            let tai_cho = crate::nghia::co_mo_hinh(dir);
            let t = std::time::Instant::now();
            // Dịch vụ dùng chung (qai-embed) được ưu tiên khi đã cấu hình: mô hình khỏi nằm trong
            // bộ nhớ của trang. Lệch mô hình với kho thì bỏ dịch vụ, dùng mô hình tại chỗ nếu có.
            let xa = cfg
                .nhung_xa
                .clone()
                .and_then(|c| match NhungXa::mo(c) {
                    Ok(x) => Some(x),
                    Err(e) => {
                        eprintln!("qai-embed: không tạo được máy khách ({e:#}).");
                        None
                    }
                })
                .filter(|x| x.kiem(HAN_CHO_KIEM) != Khop::Lech);
            if xa.is_none() && !tai_cho {
                eprintln!("Tìm theo nghĩa: tắt (chưa có mô hình ở {}).", dir.display());
            } else {
                match crate::nghia::Kho::doc(&kho_dir) {
                    Ok(kho) if kho.is_empty() => eprintln!(
                        "Tìm theo nghĩa: tắt (chưa có kho vectơ ở {}; chạy `luat nhung`).",
                        kho_dir.display()
                    ),
                    Ok(kho) => {
                        let tong = kho.len();
                        // Trang kết quả chỉ cần biết có dịch vụ hay không; địa chỉ chỉ ghi vào nhật ký.
                        let co_dich_vu = xa.is_some();
                        let nhung: Result<(search::NhungCauHoi, String)> = match xa {
                            Some(xa) => {
                                let xa = Arc::new(xa);
                                let x2 = xa.clone();
                                do_nhung = trang_thai::Phan::Xa(Box::new(move || {
                                    x2.nhung_cau_hoi("kiểm tra").is_ok()
                                }));
                                let mo_ta = format!(
                                    "câu hỏi nhúng qua qai-embed ({}{}), dự phòng: {}",
                                    xa.url(),
                                    if xa.khop() == Khop::Khop {
                                        ""
                                    } else {
                                        ", chưa trả lời"
                                    },
                                    if tai_cho {
                                        "mô hình tại chỗ"
                                    } else {
                                        "tìm theo từ"
                                    }
                                );
                                Ok((nhung_co_duong_lui(xa, tai_cho.then(|| dir.clone())), mo_ta))
                            }
                            None => crate::nghia::MoHinh::mo(dir, 1).map(|mh| {
                                let f: search::NhungCauHoi = Box::new(move |q| {
                                    Ok((mh.nhung_cau_hoi(q)?, search::NguonNhung::TaiCho))
                                });
                                (f, "mô hình tại chỗ".to_string())
                            }),
                        };
                        match nhung {
                            Ok((f, mo_ta)) => {
                                let n = search.bat_nghia(kho, f);
                                if co_dich_vu {
                                    search.dat_co_dich_vu();
                                }
                                eprintln!(
                                    "Tìm theo nghĩa: bật, {n} điều ({tong} trong kho), {mo_ta}, nạp {:.1}s.",
                                    t.elapsed().as_secs_f32()
                                );
                            }
                            Err(e) => {
                                eprintln!("Tìm theo nghĩa: tắt (không nạp được mô hình: {e:#}).")
                            }
                        }
                    }
                    Err(e) => eprintln!("Tìm theo nghĩa: tắt (kho vectơ lỗi: {e:#})."),
                }
            }
        }
        let cau_hoi = nap_cau_hoi(&cfg.data_root, &search);
        let (ai_chon, do_doc_ky) = nap_ai_chon(&cfg);
        let do_ai = trang_thai::DoAi::moi(do_nhung, do_doc_ky);
        let tra_loi = tra_loi::nap(&cfg.data_root, tra_loi::THU_MUC);
        let nay = tra_loi::hom_nay();
        for t in &tra_loi {
            let l = t.ly_do_an(nay);
            if !l.is_empty() {
                eprintln!(
                    "Trả lời soạn sẵn {}: ẩn, cần soát lại ({}).",
                    t.id,
                    l.join("; ")
                );
            }
        }
        let tinh = tra_loi::nap(&cfg.data_root, tra_loi::THU_MUC_TINH);
        for t in &tinh {
            let l = t.ly_do_an(nay);
            if !l.is_empty() {
                eprintln!(
                    "Công cụ tính {}: hiện cảnh báo, cần soát lại ({}).",
                    t.id,
                    l.join("; ")
                );
            }
        }
        let muc_phat = if cfg.data_root.join(crate::muc_phat::FILE).exists() {
            match crate::muc_phat::nap(&cfg.data_root) {
                Ok(x) => {
                    if !x.1.is_empty() {
                        eprintln!("Bảng mức phạt giao thông có thể đã cũ: {}.", x.1.join("; "));
                    }
                    Some(x)
                }
                Err(e) => {
                    eprintln!("Bảng mức phạt giao thông: không đọc được ({e:#}).");
                    None
                }
            }
        } else {
            None
        };
        let bien_bao = if cfg.data_root.join(bien_bao::FILE).exists() {
            bien_bao::nap(&cfg.data_root)
                .map_err(|e| eprintln!("Biển báo giao thông: không đọc được ({e:#})."))
                .ok()
        } else {
            None
        };
        let anh_bang = if cfg.data_root.join(anh_bang::FILE).exists() {
            anh_bang::nap(&cfg.data_root).unwrap_or_else(|e| {
                eprintln!("Ảnh bảng scan: không đọc được ({e:#}).");
                Default::default()
            })
        } else {
            Default::default()
        };
        let luong_vung = luong_vung::nap(&cfg.data_root, &cat.van_ban);
        let base = cfg.base.trim_end_matches('/').to_string();
        let nhat_ky = if cfg.nhat_ky {
            nhat_ky::NhatKy::mo(&cfg.index_dir)
        } else {
            nhat_ky::NhatKy::tat()
        };
        let dieu_hanh = crate::dieu_hanh::doc(&cfg.data_root)
            .into_iter()
            .map(DhMuc::moi)
            .collect();
        let thay_doi = Arc::new(doi::KhoLuoi::moi(cfg.data_root.clone()));
        {
            let k = thay_doi.clone();
            std::thread::spawn(move || {
                let t = std::time::Instant::now();
                let n = k.lay().lan_sua().len();
                eprintln!(
                    "Thay đổi gì: {n} luật sửa đổi, đọc {:.1}s.",
                    t.elapsed().as_secs_f32()
                );
            });
        }
        // Phần thêm: dữ liệu luật Nhật lỗi thì trang luật Việt Nam vẫn chạy.
        let nhat = nhat::Kho::nap(&cfg.data_root).unwrap_or_else(|e| {
            eprintln!("Luật Nhật: tắt ({e:#}).");
            None
        });
        let by_id: HashMap<String, usize> = cat
            .van_ban
            .iter()
            .enumerate()
            .map(|(i, c)| (c.id.clone(), i))
            .collect();
        Ok(App {
            cau_san: y_dinh::cau_san(&cau_hoi, &cat.van_ban, &by_id),
            thay_doi,
            nhat,
            ban_dich: ban_dich::nap(&cfg.data_root),
            nhat_ky,
            dieu_hanh,
            quoc_te: quoc_te::QuocTe::doc(&cfg.data_root)?,
            ai_chon,
            do_ai,
            cua_tim: cua_tim(LUOT_TIM),
            cua_van_ban: hang_cho::Cua::moi(LUOT_VAN_BAN, 100, CHO_LUOT),
            tra_loi,
            tra_loi_nhap: cfg.tra_loi_nhap,
            muc_phat,
            bien_bao,
            luong_vung,
            tinh,
            anh_bang,
            data_root: cfg.data_root,
            base,
            goc_base: cfg.goc_base,
            site_url: cfg
                .site_url
                .map(|u| u.trim().trim_end_matches('/').to_string())
                .filter(|u| u.starts_with("https://") || u.starts_with("http://")),
            as_of,
            ids: id_list.into_iter().collect(),
            by_id,
            theo_so: std::sync::OnceLock::new(),
            tai_khoan: None,
            so_map: {
                // Danh mục xếp mới trước: số hiệu trùng thì giữ bản đầu (mới nhất). Luật và nghị
                // quyết của Quốc hội trùng số thì lấy Luật.
                let mut m = HashMap::new();
                for nq in [false, true] {
                    let ds = cat
                        .van_ban
                        .iter()
                        .filter(|c| c.so_ky_hieu.contains('/') && (c.loai == "Nghị quyết") == nq);
                    for c in ds {
                        m.entry(crate::thieu::norm(&c.so_ky_hieu))
                            .or_insert_with(|| c.id.clone());
                    }
                }
                m
            },
            catalog: cat.van_ban,
            loai_counts,
            years,
            search,
        })
    }
}

/// Nạp các câu hỏi đời thường gắn vào điều luật (`cau_hoi`). Vectơ tính ở luồng nền; trong lúc đó,
/// hoặc khi lỗi, máy tìm chạy như không có chúng. Trả các điều dùng được, để gợi ý khi gõ.
fn nap_cau_hoi(
    data_root: &std::path::Path,
    search: &search::Search,
) -> Vec<crate::cau_hoi::DieuHoi> {
    let ds = match crate::cau_hoi::nap(data_root) {
        Ok((ds, bo)) => {
            if !bo.is_empty() {
                eprintln!(
                    "Câu hỏi gắn sẵn: bỏ {} điều cần soát lại (xem `luat cau-hoi`).",
                    bo.len()
                );
            }
            ds
        }
        Err(e) => {
            eprintln!("Câu hỏi gắn sẵn: tắt ({e:#}).");
            return Vec::new();
        }
    };
    let so_dieu = ds.len();
    let Some(viec) = search
        .viec_cau_hoi(ds.clone(), std::time::Duration::from_secs(30))
        .filter(|_| so_dieu > 0)
    else {
        return ds;
    };
    std::thread::spawn(move || {
        let t = std::time::Instant::now();
        match viec() {
            Ok(n) => eprintln!(
                "Câu hỏi gắn sẵn: bật, {n} câu cho {so_dieu} điều, tính {:.1}s.",
                t.elapsed().as_secs_f32()
            ),
            Err(e) => eprintln!("Câu hỏi gắn sẵn: tắt (không tính được vectơ: {e:#})."),
        }
    });
    ds
}

impl App {
    /// Vị trí trong danh mục của mọi văn bản mang số hiệu `so` (đã chuẩn hóa).
    fn theo_so(&self, so: &str) -> &[usize] {
        let m = self.theo_so.get_or_init(|| {
            let mut m: HashMap<String, Vec<usize>> = HashMap::new();
            for (i, c) in self.catalog.iter().enumerate() {
                m.entry(crate::thieu::norm(&c.so_ky_hieu))
                    .or_default()
                    .push(i);
            }
            m
        });
        m.get(so).map_or(&[], Vec::as_slice)
    }

    /// Gốc cho liên kết tuyệt đối: `site_url` nếu có, nếu không thì `base` (liên kết tương đối).
    pub fn site_origin(&self) -> &str {
        self.site_url.as_deref().unwrap_or(&self.base)
    }
}

type St = State<Arc<App>>;

#[derive(Deserialize, Default)]
struct ListQ {
    #[serde(default)]
    q: String,
    #[serde(default)]
    loai: String,
    #[serde(default)]
    nam: String,
    /// Lĩnh vực (tên nhóm; "-" = chưa xếp loại).
    #[serde(default)]
    lv: String,
    /// Tình trạng hiệu lực: het_hieu_luc | chua_co_hieu_luc | con_hieu_luc.
    #[serde(default)]
    tt: String,
    /// Thứ tự trong danh mục: "" mới trước, "cu", "ten". Trang tìm: "" khớp nhất, "moi", "cu".
    #[serde(default)]
    sx: String,
    /// Cơ quan ban hành (tên đã chuẩn hóa; trang tìm có thêm "-" = chưa nhận ra).
    #[serde(default)]
    cq: String,
    /// Trang tìm: "1" = chỉ tìm trong tên văn bản.
    #[serde(default)]
    td: String,
    /// Cách xem kết quả tìm: "" gom theo văn bản, "dieu" từng điều, "luat" ưu tiên luật trước.
    #[serde(default)]
    xem: String,
    /// "1" = tìm đúng từ đã gõ (không mở rộng đồng nghĩa).
    #[serde(default)]
    dung: String,
    /// Danh mục: nhóm ở trang tổng quan (khóa trong `moi::NHOM`; "-" = chưa xếp nhóm).
    #[serde(default)]
    nhom: String,
    /// Danh mục: "3t" = chỉ văn bản ban hành trong 3 tháng gần đây.
    #[serde(default)]
    gan: String,
    /// Kiểu hiển thị danh mục: "" thẻ, "bang".
    #[serde(default)]
    kieu: String,
    /// Số văn bản mỗi trang của danh mục.
    #[serde(default)]
    moi: Option<usize>,
    #[serde(default)]
    trang: Option<usize>,
    /// Chỉ `/phan-hoi`: góp ý viết kèm lượt báo sai.
    #[serde(default)]
    noi_dung: String,
}

const PER_PAGE: usize = 20;

async fn home(State(app): St) -> Html<String> {
    Html(html::home(&app))
}

async fn danh_muc(State(app): St, Query(q): Query<ListQ>) -> Html<String> {
    let page = q.trang.unwrap_or(1).max(1) - 1;
    Html(html::danh_muc(
        &app,
        &html::ListParams {
            loai: &q.loai,
            nam: &q.nam,
            lv: &q.lv,
            tt: &q.tt,
            // Khóa nhóm lạ thì bỏ qua, coi như không lọc.
            nhom: if moi::ten_nhom(&q.nhom).is_empty() {
                ""
            } else {
                &q.nhom
            },
            cq: &q.cq,
            tu: (q.gan == "3t").then(|| moi::tu_ngay(html::today_vn())),
            q: &q.q,
            sx: &q.sx,
            kieu: &q.kieu,
            per: match q.moi {
                Some(20) => 20,
                Some(100) => 100,
                _ => html::PER_DEFAULT,
            },
            page,
        },
    ))
}

async fn tong_hop(State(app): St) -> Html<String> {
    Html(html::tong_hop(&app))
}

#[derive(serde::Deserialize)]
struct DhQ {
    #[serde(default)]
    q: String,
    #[serde(default)]
    nam: String,
    #[serde(default)]
    loai: String,
    trang: Option<usize>,
}

async fn dieu_hanh(State(app): St, Query(q): Query<DhQ>) -> Html<String> {
    let page = q.trang.unwrap_or(1).max(1) - 1;
    Html(html::dieu_hanh(&app, q.q.trim(), &q.nam, &q.loai, page))
}

#[derive(Deserialize, Default)]
struct QtQ {
    #[serde(default)]
    q: String,
    #[serde(default)]
    cd: String,
    #[serde(default)]
    dt: String,
    #[serde(default)]
    nhom: String,
    #[serde(default)]
    tv: String,
    trang: Option<usize>,
}

async fn quoc_te_trang(State(app): St, Query(q): Query<QtQ>) -> Html<String> {
    let l = quoc_te::Loc {
        q: q.q.trim(),
        cd: &q.cd,
        dt: &q.dt,
        nhom: &q.nhom,
        tv: &q.tv,
    };
    Html(quoc_te::trang(&app, l, q.trang.unwrap_or(1).max(1) - 1))
}

/// Tìm theo đúng số hiệu (vd. 45/2013/QH13) thì mở thẳng văn bản.
fn exact_so(app: &App, q: &str) -> Option<String> {
    let k = q.trim().to_uppercase();
    if !k.contains('/') {
        return None;
    }
    let hits: Vec<&CatItem> = app
        .catalog
        .iter()
        .filter(|c| c.so_ky_hieu.to_uppercase() == k)
        .collect();
    (hits.len() == 1).then(|| hits[0].id.clone())
}

/// Loại văn bản theo cách gõ (đã gập dấu), kể cả viết tắt.
fn loai_go(s: &str) -> Option<&'static str> {
    Some(match s {
        "luat" => "Luật",
        "bo luat" => "Bộ luật",
        "nghi dinh" | "nd" => "Nghị định",
        "thong tu" | "tt" => "Thông tư",
        "thong tu lien tich" | "ttlt" => "Thông tư liên tịch",
        "quyet dinh" | "qd" => "Quyết định",
        "nghi quyet" | "nq" => "Nghị quyết",
        _ => return None,
    })
}

/// Tìm văn bản theo cách gõ tắt: số hiệu đủ ("31/2024/QH15"), loại + số ("nghị định 43",
/// "nđ 168/2024"), hoặc tên luật ("Luật Đất đai"). Nhiều bản trùng thì lấy bản
/// đang áp dụng mới nhất; không có mới lấy bản chưa có hiệu lực, rồi bản đã hết hiệu lực.
fn tim_van_ban(app: &App, ten: &str) -> Option<String> {
    if let Some(id) = exact_so(app, ten) {
        return Some(id);
    }
    let g = tu_dien::gap(ten);
    let g = g.trim().trim_end_matches('.');
    let re = regex::Regex::new(
        r"^(luat|bo luat|nghi dinh|nd|thong tu lien tich|ttlt|thong tu|tt|quyet dinh|qd|nghi quyet|nq)\s+(?:so\s+)?(\d+)(?:/(\d{4}))?$",
    )
    .ok()?;
    let moi = |v: Vec<&CatItem>| {
        v.into_iter()
            .max_by_key(|c| {
                let bac = match c.tinh_trang.as_str() {
                    "het_hieu_luc" => 0,
                    "chua_co_hieu_luc" => 1,
                    _ => 2,
                };
                (bac, c.ngay_ban_hanh)
            })
            .map(|c| c.id.clone())
    };
    if let Some(m) = re.captures(g) {
        let loai = loai_go(&m[1])?;
        let so = format!("{}/", &m[2]);
        let nam = m.get(3).map(|x| format!("{}/{}/", &m[2], x.as_str()));
        return moi(app
            .catalog
            .iter()
            .filter(|c| c.loai == loai && c.so_ky_hieu.starts_with(&so))
            .filter(|c| nam.as_ref().is_none_or(|n| c.so_ky_hieu.starts_with(n)))
            .collect());
    }
    // Tên luật: trích yếu là đúng tên (bỏ chữ "luật" đầu), không tính luật sửa đổi.
    let ten = g
        .strip_prefix("bo luat ")
        .or_else(|| g.strip_prefix("luat "))?
        .trim();
    if ten.is_empty() {
        return None;
    }
    moi(app
        .catalog
        .iter()
        .filter(|c| c.loai == "Luật" || c.loai == "Bộ luật")
        .filter(|c| {
            let t = tu_dien::gap(&c.trich_yeu);
            let t = t.trim().trim_end_matches('.');
            let t = t
                .strip_prefix("bo luat ")
                .or_else(|| t.strip_prefix("luat "))
                .unwrap_or(t);
            t == ten
        })
        .collect())
}

/// "Điều 100 Luật Đất đai", "điều 34 nghị định 43", "Đ5 47/2024/TT-BGTVT": mở thẳng tới điều.
fn dieu_cua_van_ban(app: &App, q: &str) -> Option<String> {
    let re = regex::Regex::new(
        r"(?i)^\s*(?:điều|dieu|đ\.?)\s*(\d+[a-zđ]?)\.?\s+(?:của\s+|cua\s+)?(.+)$",
    )
    .ok()?;
    let m = re.captures(q)?;
    let id = tim_van_ban(app, &m[2])?;
    let so = m[1].to_lowercase();
    let co = search::load_doc(&app.data_root, &id)
        .map(|d| {
            d.cau_truc
                .iter()
                .any(|n| n.kind == crate::structure::Kind::Dieu && n.so.to_lowercase() == so)
        })
        .unwrap_or(false);
    Some(if co {
        format!("{}/van-ban/{id}#{}", app.base, search::anchor_of(&so))
    } else {
        format!("{}/van-ban/{id}", app.base)
    })
}

/// Cụm "còn hiệu lực", "hiện hành", "mới nhất" trong câu tìm: bỏ khỏi câu, đổi thành bộ lọc.
fn tach_hieu_luc(q: &str) -> Option<String> {
    let w: Vec<&str> = q.split_whitespace().collect();
    let g: Vec<String> = w.iter().map(|x| tu_dien::gap(x)).collect();
    for cum in [
        &["con", "hieu", "luc"][..],
        &["dang", "co", "hieu", "luc"][..],
        &["hien", "hanh"][..],
        &["moi", "nhat"][..],
    ] {
        let n = cum.len();
        if let Some(i) =
            (0..=g.len().saturating_sub(n)).find(|&i| g.len() >= n && g[i..i + n] == *cum)
        {
            let rest: Vec<&str> = w[..i].iter().chain(w[i + n..].iter()).copied().collect();
            let rest = rest.join(" ");
            return (!rest.trim().is_empty()).then_some(rest);
        }
    }
    None
}

async fn tim(State(app): St, Query(q): Query<ListQ>) -> Response {
    let query = q.q.trim().to_string();
    if query.is_empty() {
        return axum::response::Redirect::to(&format!("{}/", app.base)).into_response();
    }
    if let Some(id) = exact_so(&app, &query) {
        return axum::response::Redirect::to(&format!("{}/van-ban/{id}", app.base)).into_response();
    }
    if let Some(u) = dieu_cua_van_ban(&app, &query) {
        return axum::response::Redirect::to(&u).into_response();
    }
    if q.tt.is_empty() {
        if let Some(rest) = tach_hieu_luc(&query) {
            let mut u = format!("{}/tim?q={}&tt=con_hieu_luc", app.base, html::qs(&rest));
            for (k, v) in [
                ("loai", &q.loai),
                ("nam", &q.nam),
                ("lv", &q.lv),
                ("cq", &q.cq),
                ("sx", &q.sx),
                ("td", &q.td),
                ("xem", &q.xem),
                ("dung", &q.dung),
            ] {
                if !v.is_empty() {
                    u.push_str(&format!("&{k}={}", html::qs(v)));
                }
            }
            return axum::response::Redirect::to(&u).into_response();
        }
    }
    let page = q.trang.unwrap_or(1).clamp(1, 50) - 1;
    let app2 = app.clone();
    let (loai, nam, lv, tt) = (q.loai.clone(), q.nam.clone(), q.lv.clone(), q.tt.clone());
    let cq = q.cq.clone();
    let sx: &'static str = match q.sx.as_str() {
        "moi" => "moi",
        "cu" => "cu",
        _ => "",
    };
    let td = q.td == "1";
    let qq = query.clone();
    let xem = match q.xem.as_str() {
        x @ ("dieu" | "luat") => x,
        _ => "",
    };
    let luat = xem == "luat";
    let dung = q.dung == "1";
    let che_do = if xem == "dieu" {
        search::Xem::Dieu
    } else {
        search::Xem::VanBan
    };
    // Tìm kiếm là việc tính toán: chạy ngoài luồng async, có giới hạn số lượt cùng lúc.
    let Some(phep) = app.cua_tim.vao().await else {
        return dang_dong(&app);
    };
    let r = tokio::task::spawn_blocking(move || {
        let _phep = phep;
        let fl = search::Filt {
            loai: &loai,
            nam: &nam,
            lv: &lv,
            tt: &tt,
            dung,
            cq: &cq,
            td,
            sx,
        };
        let mut r = app2
            .search
            .search_ex(&qq, fl, page * PER_PAGE, PER_PAGE, luat, che_do)?;
        if page == 0 && !td && sx.is_empty() {
            let cau = r.them_dau.as_deref().unwrap_or(&qq);
            r.so_do = search::van_ban_duoc_goi(&app2.data_root, cau, &r, |id| {
                app2.by_id.get(id).map(|&i| &app2.catalog[i])
            });
        }
        // Câu hỏi, trang đầu, xếp theo độ khớp và khớp đủ mọi từ: trích điều đứng đầu.
        if page == 0 && r.hoi && !r.noi && che_do == search::Xem::VanBan && !td && sx.is_empty() {
            r.dieu_dau = search::dieu_dau(&app2.data_root, &r, |id| {
                app2.by_id
                    .get(id)
                    .map(|&i| app2.catalog[i].tinh_trang.as_str())
            });
        }
        anyhow::Ok(r)
    })
    .await;
    let mut r = r;
    // Câu này đã có kết quả "AI chọn" trong bộ nhớ thì gửi luôn cùng trang.
    if let (Ok(Ok(res)), Some(ai), Some(luot)) = (&mut r, &app.ai_chon, luot_ai::LuotAi::tu(&q)) {
        if page == 0 {
            res.ai = ai.hang.xem(&luot.khoa());
        }
        if let Some(kq) = &res.ai {
            ghi_ai_kem(&app, &luot, kq);
        }
    }
    // Câu hỏi kho chưa đáp được: ghi lại để bổ sung từ điển, văn bản. Chỉ tính trang đầu và khi
    // không có bộ lọc nào, để lỗi là ở câu tìm chứ không phải ở bộ lọc.
    if let Ok(Ok(res)) = &r {
        let co_loc = [&q.loai, &q.nam, &q.lv, &q.tt, &q.cq]
            .iter()
            .any(|v| !v.is_empty());
        if page == 0 && !co_loc && !td && !dung {
            // Kết quả chỉ nhờ tìm theo nghĩa vẫn tính là "không văn bản nào chứa từ đã gõ".
            // Câu tiếng Anh, tiếng Nhật thì luôn vậy, nên chỉ ghi khi không có gì.
            if res.total == res.gan_nghia && (res.tieng.is_none() || res.total == 0) {
                app.nhat_ky.ghi(nhat_ky::Loai::Khong, &query);
            } else if res.noi {
                app.nhat_ky.ghi(nhat_ky::Loai::Noi, &query);
            }
        }
    }
    match r {
        Ok(Ok(res)) => Html(html::results_ex(
            &app,
            &query,
            search::Filt {
                loai: &q.loai,
                nam: &q.nam,
                lv: &q.lv,
                tt: &q.tt,
                dung,
                cq: &q.cq,
                td,
                sx,
            },
            xem,
            page,
            &res,
            PER_PAGE,
        ))
        .into_response(),
        Ok(Err(e)) => {
            // Không ghi câu tìm: nhật ký máy chủ không giữ chữ người dùng gõ.
            eprintln!("Lỗi tìm kiếm ({} ký tự): {e:#}", query.chars().count());
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Html(html::server_error(&app)),
            )
                .into_response()
        }
        Err(e) => {
            eprintln!("Lỗi luồng tìm kiếm: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Html(html::server_error(&app)),
            )
                .into_response()
        }
    }
}

/// Trang báo đang đông: quá nhiều lượt cùng lúc, mời thử lại sau vài giây.
fn dang_dong(app: &App) -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        [
            (header::RETRY_AFTER, "5"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        Html(html::dang_dong(app)),
    )
        .into_response()
}

/// Khối "AI chọn" của một lượt tìm (trang `/tim` gọi sau khi đã hiện kết quả nhanh):
/// - 200: mảnh HTML của khối;
/// - 202: chưa xong, thân là câu trạng thái ("phía trước còn 3 câu hỏi"); trình duyệt hỏi lại;
/// - 204: không áp dụng (không có mô hình, câu một từ, có bộ sắp xếp khác...);
/// - 503: hàng chờ đầy, thử lại sau; 500: mô hình lỗi.
async fn tim_ai(State(app): St, Query(q): Query<ListQ>) -> Response {
    let (Some(ai), Some(luot)) = (&app.ai_chon, luot_ai::LuotAi::tu(&q)) else {
        return StatusCode::NO_CONTENT.into_response();
    };
    let khong_luu = (header::CACHE_CONTROL, "no-store");
    let cho = match ai
        .hang
        .doi(
            &luot.khoa(),
            ai_chon::GIU_KET_NOI,
            ai_chon::GIU_KHI_XEP,
            || luot.viec(&app),
        )
        .await
    {
        hang_cho::TrangThai::Xong(kq) => {
            ghi_ai_kem(&app, &luot, &kq);
            let khoi = html::ai_chon_khoi(&app, q.q.trim(), &kq);
            return ([khong_luu], Html(khoi)).into_response();
        }
        hang_cho::TrangThai::Loi => {
            return (StatusCode::INTERNAL_SERVER_ERROR, [khong_luu]).into_response()
        }
        hang_cho::TrangThai::Day => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                [khong_luu, (header::RETRY_AFTER, "5")],
            )
                .into_response()
        }
        hang_cho::TrangThai::DangChay => 0,
        hang_cho::TrangThai::Cho(n) => n,
    };
    // Còn đứng sau người khác thì 2 giây nữa hỏi lại là đủ. app.js dựa vào Retry-After lớn hơn 0
    // để biết câu hỏi còn xếp hàng và cho khung chờ đứng yên.
    let hoi_lai = if cho == 0 { "0" } else { "2" };
    (
        StatusCode::ACCEPTED,
        [khong_luu, (header::RETRY_AFTER, hoi_lai)],
        html::ai_chon_dang_cho(cho, ai.doc_ky()),
    )
        .into_response()
}

/// AI thấy không điều nào hợp câu hỏi: ghi nhật ký (trừ khi có bộ lọc).
fn ghi_ai_kem(app: &App, luot: &luot_ai::LuotAi, kq: &ai_chon::KetQua) {
    if kq.chac == ai_chon::Chac::Kem && !luot.co_loc() {
        app.nhat_ky.ghi(nhat_ky::Loai::Kem, &luot.cau);
    }
}

/// Trần số lượt báo sai cả trang nhận mỗi phút: nhật ký nhỏ, một máy gửi dồn sẽ đẩy mất câu thật.
/// Đếm chung, không theo địa chỉ, vì trang không giữ gì về người gửi.
const PHAN_HOI_MOI_PHUT: u32 = 30;

fn con_luot_phan_hoi() -> bool {
    static DEM: std::sync::Mutex<Option<(std::time::Instant, u32)>> = std::sync::Mutex::new(None);
    let mut g = DEM.lock().unwrap_or_else(|e| e.into_inner());
    let nay = std::time::Instant::now();
    let (tu, n) = match *g {
        Some((tu, n)) if nay.duration_since(tu).as_secs() < 60 => (tu, n),
        _ => (nay, 0),
    };
    *g = Some((tu, n.saturating_add(1)));
    n < PHAN_HOI_MOI_PHUT
}

/// Nút "Kết quả này sai?" ở khối AI chọn: ghi câu tìm và góp ý (không ghi gì về người gửi).
/// Góp ý là bắt buộc, để một cú bấm nhầm hay lệnh gửi trống không thành lượt báo sai: thiếu thì 422.
/// Chỉ nhận câu mà máy chủ vừa trả khối AI, từ nút trên chính trang này: gửi bừa câu bất kỳ thì
/// không vào được nhật ký. Lượt báo chỉ để người xem lại (`phan_hoi`), không đổi kết quả tìm.
async fn phan_hoi(
    State(app): St,
    dau: axum::http::HeaderMap,
    axum::Form(q): axum::Form<ListQ>,
) -> StatusCode {
    // Trình duyệt tự ghi đầu này; trang khác gửi hộ thì không phải người đọc bấm nút.
    let noi = dau.get("sec-fetch-site").map(HeaderValue::as_bytes);
    if noi.is_some_and(|v| v != b"same-origin") {
        return StatusCode::FORBIDDEN;
    }
    let Some(gop_y) = nhat_ky::gop_y_sach(&q.noi_dung) else {
        return StatusCode::UNPROCESSABLE_ENTITY;
    };
    if !con_luot_phan_hoi() {
        return StatusCode::TOO_MANY_REQUESTS;
    }
    let co = |l: &luot_ai::LuotAi| {
        let ai = app.ai_chon.as_ref();
        ai.is_some_and(|ai| ai.hang.da_lam(&l.khoa()))
    };
    match luot_ai::LuotAi::tu(&q).filter(co) {
        Some(l) => {
            app.nhat_ky.bao_sai(&l.cau, &gop_y);
            StatusCode::NO_CONTENT
        }
        // Khối trên trang đã cũ (máy chủ vừa chạy lại) hoặc câu gửi bừa.
        None => StatusCode::CONFLICT,
    }
}

async fn trang_ban_dich(State(app): St, nn: Option<Extension<da_ngu::Nn>>) -> Response {
    if app.ban_dich.is_empty() {
        return (StatusCode::NOT_FOUND, Html(html::not_found(&app))).into_response();
    }
    let nn = nn.map_or(da_ngu::Nn::Vi, |x| x.0);
    Html(ban_dich::trang(&app, nn)).into_response()
}

async fn van_ban(
    State(app): St,
    AxPath(id): AxPath<String>,
    nn: Option<Extension<da_ngu::Nn>>,
) -> Response {
    let nn = nn.map_or(da_ngu::Nn::Vi, |x| x.0);
    // Chỉ nhận mã có trong danh mục: chặn đọc file ngoài data/.
    if !app.ids.contains(&id) {
        return (StatusCode::NOT_FOUND, Html(html::not_found(&app))).into_response();
    }
    let Some(phep) = app.cua_van_ban.vao().await else {
        return dang_dong(&app);
    };
    // Dựng trang cũng nặng (văn bản dài hàng nghìn điều), nên làm luôn ngoài luồng async.
    let app2 = app.clone();
    let trang = tokio::task::spawn_blocking(move || {
        let _phep = phep;
        search::load_doc(&app2.data_root, &id).map(|d| html::van_ban_nn(&app2, &d, nn))
    });
    match trang.await {
        Ok(Ok(h)) => Html(h).into_response(),
        r => {
            if let Ok(Err(e)) = r {
                eprintln!("Không đọc được văn bản: {e:#}");
            }
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Html(html::server_error(&app)),
            )
                .into_response()
        }
    }
}

#[derive(Deserialize, Default)]
struct BangQ {
    #[serde(default)]
    q: String,
    #[serde(default)]
    trang: usize,
}

/// Tra từng dòng trong bảng của một văn bản.
async fn van_ban_bang(
    State(app): St,
    AxPath(id): AxPath<String>,
    Query(p): Query<BangQ>,
) -> Response {
    if !app.ids.contains(&id) {
        return (StatusCode::NOT_FOUND, Html(html::not_found(&app))).into_response();
    }
    let Some(phep) = app.cua_van_ban.vao().await else {
        return dang_dong(&app);
    };
    let app2 = app.clone();
    let r = tokio::task::spawn_blocking(move || {
        let _phep = phep;
        search::load_doc(&app2.data_root, &id).map(|d| bang::trang(&app2, &d, p.q.trim(), p.trang))
    });
    match r.await {
        Ok(Ok(s)) => Html(s).into_response(),
        r => {
            if let Ok(Err(e)) = r {
                eprintln!("Không đọc được văn bản: {e:#}");
            }
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Html(html::server_error(&app)),
            )
                .into_response()
        }
    }
}

#[derive(serde::Deserialize)]
struct DoiQ {
    #[serde(default)]
    loai: String,
}

/// Danh sách văn bản sửa đổi có trang so sánh.
async fn thay_doi_ds(State(app): St, Query(q): Query<DoiQ>) -> Response {
    let a = app.clone();
    match tokio::task::spawn_blocking(move || doi::danh_sach(&a, doi::Nhom::tu(&q.loai))).await {
        Ok(h) => Html(h).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Html(html::server_error(&app)),
        )
            .into_response(),
    }
}

/// "Thay đổi gì?" của một luật sửa đổi.
async fn thay_doi(app: St, AxPath(id): AxPath<String>) -> Response {
    trang_doi(app, id, doi::trang).await
}

/// Luật mới so với luật cũ mà nó thay.
async fn thay_the(app: St, AxPath((moi, cu)): AxPath<(String, String)>) -> Response {
    trang_doi(app, moi, move |a, d| doi::trang_thay(a, d, &cu)).await
}

/// Dựng một trang so sánh ở luồng được phép chặn; không có gì để so thì 404.
async fn trang_doi(
    State(app): St,
    id: String,
    dung: impl FnOnce(&App, &crate::build::VanBan) -> Option<String> + Send + 'static,
) -> Response {
    if !app.ids.contains(&id) {
        return (StatusCode::NOT_FOUND, Html(html::not_found(&app))).into_response();
    }
    let Some(phep) = app.cua_van_ban.vao().await else {
        return dang_dong(&app);
    };
    let a = app.clone();
    let r = tokio::task::spawn_blocking(move || {
        let _phep = phep;
        search::load_doc(&a.data_root, &id).map(|d| dung(&a, &d))
    })
    .await;
    match r {
        Ok(Ok(Some(h))) => Html(h).into_response(),
        Ok(Ok(None)) => (StatusCode::NOT_FOUND, Html(html::not_found(&app))).into_response(),
        r => {
            if let Ok(Err(e)) = r {
                eprintln!("Không đọc được văn bản: {e:#}");
            }
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Html(html::server_error(&app)),
            )
                .into_response()
        }
    }
}

pub(crate) const STYLE_CSS: &str = concat!(
    include_str!("style.css"),
    include_str!("nhat.css"),
    include_str!("ve.css")
);
/// `menu.js` chép nguyên từ hợp đồng header chung của QHome, không sửa ở đây.
pub(crate) const APP_JS: &str = concat!(include_str!("qhome/menu.js"), include_str!("app.js"));
/// Logo động (SVG tự chạy khi nhúng bằng thẻ ảnh); trang nhà cũng lấy file này cho thẻ dẫn.
/// Phát ở /static/logo.svg, không kèm mã phiên bản nên chỉ cache 1 ngày (không dùng CACHE_LONG).
pub(crate) const LOGO_SVG: &str = include_str!("logo.svg");

macro_rules! fonts {
    ($($name:literal),* $(,)?) => {
        /// Font tự lưu (giấy phép OFL), nhúng vào file chạy để không gọi máy chủ ngoài.
        const FONTS: &[(&str, &[u8])] = &[$(($name, include_bytes!(concat!("fonts/", $name)))),*];
    };
}
fonts!(
    "be-vietnam-pro-vietnamese-400-normal.woff2",
    "be-vietnam-pro-latin-400-normal.woff2",
    "be-vietnam-pro-vietnamese-500-normal.woff2",
    "be-vietnam-pro-latin-500-normal.woff2",
    "be-vietnam-pro-vietnamese-600-normal.woff2",
    "be-vietnam-pro-latin-600-normal.woff2",
    "be-vietnam-pro-vietnamese-700-normal.woff2",
    "be-vietnam-pro-latin-700-normal.woff2",
    "source-serif-4-vietnamese-wght-normal.woff2",
    "source-serif-4-latin-wght-normal.woff2",
);

/// Bộ icon: favicon, icon màn hình chính iOS, icon cài ứng dụng (PWA).
/// Chép từ bộ logo chung bằng `cong-cu logo`, xem cong-cu/kho.
pub(crate) const ICONS: &[(&str, &str, &[u8])] = &[
    (
        "favicon.ico",
        "image/x-icon",
        include_bytes!("icons/favicon.ico"),
    ),
    (
        "favicon-16.png",
        "image/png",
        include_bytes!("icons/favicon-16.png"),
    ),
    (
        "favicon-32.png",
        "image/png",
        include_bytes!("icons/favicon-32.png"),
    ),
    (
        "favicon-48.png",
        "image/png",
        include_bytes!("icons/favicon-48.png"),
    ),
    (
        "favicon.svg",
        "image/svg+xml",
        include_bytes!("icons/favicon.svg"),
    ),
    (
        "apple-touch-icon.png",
        "image/png",
        include_bytes!("icons/apple-touch-icon.png"),
    ),
    (
        "icon-192.png",
        "image/png",
        include_bytes!("icons/icon-192.png"),
    ),
    (
        "icon-512.png",
        "image/png",
        include_bytes!("icons/icon-512.png"),
    ),
    (
        "icon-maskable-512.png",
        "image/png",
        include_bytes!("icons/icon-maskable-512.png"),
    ),
];

async fn icon(AxPath(name): AxPath<String>) -> Response {
    match ICONS.iter().find(|(n, _, _)| *n == name) {
        Some((_, mime, bytes)) => (
            [
                (header::CONTENT_TYPE, *mime),
                (header::CACHE_CONTROL, "public, max-age=604800"),
            ],
            *bytes,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// Trình duyệt hay hỏi thẳng /favicon.ico ở gốc, kể cả khi trang đã khai thẻ link.
async fn favicon() -> Response {
    icon(AxPath("favicon.ico".to_string())).await
}

/// Khai báo ứng dụng web: tên, màu, icon; đường dẫn theo LUAT_BASE.
async fn manifest(State(app): St) -> Response {
    let b = &app.base;
    let v = html::asset_v();
    let body = format!(
        r##"{{"name":"QLaw · Tra cứu luật Việt Nam","short_name":"QLaw","lang":"vi","start_url":"{b}/","scope":"{b}/","display":"standalone","background_color":"#F7F4F0","theme_color":"#7C0B13","icons":[{{"src":"{b}/static/icons/icon-192.png?v={v}","sizes":"192x192","type":"image/png"}},{{"src":"{b}/static/icons/icon-512.png?v={v}","sizes":"512x512","type":"image/png"}},{{"src":"{b}/static/icons/icon-maskable-512.png?v={v}","sizes":"512x512","type":"image/png","purpose":"maskable"}}]}}"##
    );
    (
        [
            (
                header::CONTENT_TYPE,
                "application/manifest+json; charset=utf-8",
            ),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        body,
    )
        .into_response()
}

// CSS và JS mang mã phiên bản trên URL (xem html::asset_v) nên trình duyệt được giữ lâu.
const CACHE_LONG: &str = "public, max-age=31536000, immutable";

async fn style() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, CACHE_LONG),
        ],
        STYLE_CSS,
    )
        .into_response()
}

async fn logo() -> Response {
    (
        [
            (header::CONTENT_TYPE, "image/svg+xml"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        LOGO_SVG,
    )
        .into_response()
}

/// Ảnh thẻ chia sẻ 1200 × 630 (og:image): nhiều mạng xã hội không nhận ảnh SVG.
async fn og_png() -> Response {
    (
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        &include_bytes!("og.png")[..],
    )
        .into_response()
}

async fn app_js() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, CACHE_LONG),
        ],
        APP_JS,
    )
        .into_response()
}

/// Từ điển của app.js cho bản tiếng Anh, tiếng Nhật.
async fn dich_js(nn: da_ngu::Nn) -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, CACHE_LONG),
        ],
        da_ngu::js(nn),
    )
        .into_response()
}

async fn font(AxPath(name): AxPath<String>) -> Response {
    match FONTS.iter().find(|(n, _)| *n == name) {
        Some((_, bytes)) => (
            [
                (header::CONTENT_TYPE, "font/woff2"),
                (header::CACHE_CONTROL, CACHE_LONG),
            ],
            *bytes,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// robots.txt: cho phép lập chỉ mục, chặn trang kết quả tìm (vô hạn tổ hợp truy vấn).
/// Máy tìm kiếm chỉ đọc robots.txt ở gốc tên miền: khi chạy dưới tiền tố (/luat),
/// trang nhà phải thêm các dòng này (xem docs/WEB.md, mục "Máy tìm kiếm và bảo mật").
async fn robots(State(app): St) -> Response {
    let b = &app.base;
    let mut s = format!("User-agent: *\nAllow: {b}/\n");
    for nn in da_ngu::Nn::HET {
        for d in ["/tim", "/goi-y", "/luat-nhat/tim"] {
            s.push_str(&format!("Disallow: {b}{}{d}\n", nn.tien_to()));
        }
    }
    if let Some(u) = &app.site_url {
        s.push_str(&format!("Sitemap: {u}/sitemap.xml\n"));
    }
    (
        [
            (header::CONTENT_TYPE, "text/plain; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        s,
    )
        .into_response()
}

/// sitemap.xml: các trang chính và mọi văn bản (dưới giới hạn 50.000 URL của một file).
/// Cần `site_url` vì sitemap chỉ nhận URL tuyệt đối. `lastmod` chỉ ghi ở trang biết chắc ngày đổi:
/// trang văn bản, và ba trang liệt kê văn bản (lấy ngày của văn bản đổi gần nhất).
async fn sitemap(State(app): St) -> Response {
    let Some(u) = &app.site_url else {
        return (StatusCode::NOT_FOUND, Html(html::not_found(&app))).into_response();
    };
    let lastmod = |d: Option<NaiveDate>| {
        d.map(|d| format!("<lastmod>{d}</lastmod>"))
            .unwrap_or_default()
    };
    let moi_nhat = app.catalog.iter().filter_map(|c| c.ngay_doi).max();
    let mut s = String::with_capacity(app.catalog.len() * 120 + 512);
    s.push_str(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
"#,
    );
    for nn in da_ngu::Nn::HET {
        for p in [
            "/",
            "/danh-muc",
            "/tong-hop",
            "/thay-doi",
            "/quoc-te",
            "/huong-dan",
            ve::DUONG,
        ] {
            let ngay = matches!(p, "/" | "/danh-muc" | "/tong-hop")
                .then_some(moi_nhat)
                .flatten();
            s.push_str(&format!(
                "<url><loc>{u}{}{p}</loc>{}</url>\n",
                nn.tien_to(),
                lastmod(ngay)
            ));
        }
    }
    if app.muc_phat.is_some() {
        s.push_str(&format!("<url><loc>{u}{}</loc></url>\n", giao_thong::DUONG));
        for n in giao_thong::nhom() {
            s.push_str(&format!(
                "<url><loc>{u}{}?nhom={}</loc></url>\n",
                giao_thong::DUONG,
                n.id
            ));
        }
    }
    if let Some(b) = &app.bien_bao {
        s.push_str(&format!("<url><loc>{u}{}</loc></url>\n", bien_bao::DUONG));
        for d in b.trang_con() {
            s.push_str(&format!("<url><loc>{u}{d}</loc></url>\n"));
        }
    }
    for d in tinh::cac_trang() {
        s.push_str(&format!("<url><loc>{u}{d}</loc></url>\n"));
    }
    for d in tra_bang::cac_trang(&app) {
        s.push_str(&format!("<url><loc>{u}{d}</loc></url>\n"));
    }
    if !app.ban_dich.is_empty() {
        for nn in da_ngu::Nn::HET {
            let t = nn.tien_to();
            s.push_str(&format!(
                "<url><loc>{u}{t}{}</loc></url>\n",
                ban_dich::DUONG
            ));
            if nn != da_ngu::Nn::Vi {
                let mut ds: Vec<&String> = app.ban_dich.keys().collect();
                ds.sort();
                for id in ds {
                    s.push_str(&format!("<url><loc>{u}{t}/van-ban/{id}</loc></url>\n"));
                }
            }
        }
    }
    if let Some(k) = &app.nhat {
        s.push_str(&format!("<url><loc>{u}/luat-nhat</loc></url>\n"));
        for m in &k.muc {
            s.push_str(&format!(
                "<url><loc>{u}/luat-nhat/{}</loc></url>\n",
                m.m.khoa
            ));
        }
    }
    for c in &app.catalog {
        s.push_str(&format!(
            "<url><loc>{u}/van-ban/{}</loc>{}</url>\n",
            html::esc(&c.id),
            lastmod(c.ngay_doi)
        ));
    }
    s.push_str("</urlset>\n");
    (
        [
            (header::CONTENT_TYPE, "application/xml; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        s,
    )
        .into_response()
}

#[derive(Deserialize, Default)]
struct GoiYQ {
    #[serde(default)]
    q: String,
}

/// Số gợi ý nhiều nhất, và phần dành cho câu hỏi có sẵn đáp án.
const GOI_Y: usize = 8;
const GOI_Y_CAU: usize = 4;

/// Gợi ý khi gõ ở ô tìm: số hiệu văn bản (khi có chữ số), nơi trả lời thẳng (thẻ, công cụ, bảng),
/// câu hỏi có sẵn đáp án, tên luật, cụm trong từ điển.
/// Trả mảng `[giá trị, nhãn, địa chỉ]`; bấm vào gợi ý thì mở địa chỉ đó.
pub fn goi_y(app: &App, go: &str) -> Vec<(String, String, String)> {
    let q = go.trim();
    let n = q.chars().count();
    if !(2..=60).contains(&n) {
        return Vec::new();
    }
    let mut out: Vec<(String, String, String)> = Vec::new();
    let them = |v: String, l: String, u: String, out: &mut Vec<(String, String, String)>| {
        if !out.iter().any(|x| y_dinh::trung(&x.0, &v) || x.2 == u) {
            out.push((v, l, u));
        }
    };
    let mo = |c: &CatItem| format!("{}/van-ban/{}", app.base, c.id);
    let nhan = |c: &CatItem| {
        let ty: String = c.trich_yeu.trim().chars().take(90).collect();
        let nam = c.nam();
        if nam.is_empty() {
            format!("{} · {ty}", c.loai)
        } else {
            format!("{} {nam} · {ty}", c.loai)
        }
    };
    let moi = |a: &&CatItem, b: &&CatItem| b.ngay_ban_hanh.cmp(&a.ngay_ban_hanh);
    if q.chars().any(|c| c.is_ascii_digit()) {
        let k = crate::thieu::norm(q);
        let mut v: Vec<&CatItem> = app
            .catalog
            .iter()
            .filter(|c| crate::thieu::norm(&c.so_ky_hieu).starts_with(&k))
            .collect();
        v.sort_by(moi);
        for c in v.into_iter().take(6) {
            them(c.so_ky_hieu.clone(), nhan(c), mo(c), &mut out);
        }
    }
    for d in y_dinh::goi_y(app, q) {
        them(d.ten, d.loai.into(), d.url, &mut out);
    }
    // Giữ khoảng trắng cuối: từ cuối đã gõ xong hay chưa là hai chuyện khác nhau.
    for (v, l, u) in y_dinh::goi_y_cau(app, go.trim_start(), GOI_Y_CAU) {
        them(v, l, u, &mut out);
    }
    let f = tu_dien::gap(q);
    let mut luat: Vec<&CatItem> = app
        .catalog
        .iter()
        .filter(|c| c.loai == "Luật" || c.loai == "Bộ luật" || c.loai == "Hiến pháp")
        .filter(|c| tu_dien::gap(&c.trich_yeu).contains(&f))
        .collect();
    // Tên ngắn trước (đúng "Luật Đất đai" hơn là các luật sửa đổi nhắc tới nó), cùng độ dài thì bản mới trước.
    luat.sort_by(|a, b| {
        a.trich_yeu
            .chars()
            .count()
            .cmp(&b.trich_yeu.chars().count())
            .then(b.ngay_ban_hanh.cmp(&a.ngay_ban_hanh))
    });
    for c in luat.into_iter().take(4) {
        let ty: String = c
            .trich_yeu
            .trim()
            .trim_end_matches('.')
            .chars()
            .take(90)
            .collect();
        let l = match c.nam() {
            n if n.is_empty() => ty,
            n => format!("{ty} ({n})"),
        };
        them(c.so_ky_hieu.clone(), l, mo(c), &mut out);
    }
    // Cụm trùng chữ đang gõ thì bấm vào cũng như Enter: bỏ.
    let cum = tu_dien::goi_y(q, 5);
    for t in cum.into_iter().filter(|t| !y_dinh::trung(t, q)) {
        let u = format!("{}/tim?q={}", app.base, html::qs(&t));
        them(t, "Cụm hay tìm".into(), u, &mut out);
    }
    out.truncate(GOI_Y);
    out
}

async fn goi_y_api(State(app): St, Query(q): Query<GoiYQ>) -> Response {
    let body = serde_json::to_string(&goi_y(&app, &q.q)).unwrap_or_else(|_| "[]".into());
    (
        [
            (header::CONTENT_TYPE, "application/json; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        body,
    )
        .into_response()
}

async fn healthz() -> &'static str {
    "ok"
}

async fn huong_dan(State(app): St) -> Response {
    Html(html::huong_dan(&app)).into_response()
}

async fn ve_qlaw(State(app): St) -> Response {
    Html(ve::trang(&app)).into_response()
}

#[derive(Deserialize, Default)]
struct MucPhatQ {
    #[serde(default)]
    q: String,
    #[serde(default)]
    xe: String,
    #[serde(default)]
    nhom: String,
}

async fn muc_phat_trang(State(app): St, Query(p): Query<MucPhatQ>) -> Response {
    let l = giao_thong::Loc {
        q: p.q.trim(),
        xe: &p.xe,
        nhom: &p.nhom,
    };
    match giao_thong::trang(&app, l, html::today_vn()) {
        Some(s) => Html(s).into_response(),
        None => not_found(State(app)).await,
    }
}

async fn bien_bao_trang(State(app): St, Query(p): Query<MucPhatQ>) -> Response {
    match bien_bao::trang(&app, p.q.trim(), &p.nhom) {
        Some(s) => Html(s).into_response(),
        None => not_found(State(app)).await,
    }
}

async fn bien_bao_muc(State(app): St, AxPath(k): AxPath<String>) -> Response {
    match bien_bao::mot_muc(&app, &k) {
        Some(s) => Html(s).into_response(),
        None => not_found(State(app)).await,
    }
}

async fn tra_bang_chinh(State(app): St) -> Response {
    match tra_bang::chinh(&app) {
        Some(s) => Html(s).into_response(),
        None => not_found(State(app)).await,
    }
}

#[derive(Deserialize, Default)]
struct LuongQ {
    #[serde(default)]
    q: String,
    #[serde(default)]
    tinh: String,
}

async fn luong_vung_trang(State(app): St, Query(p): Query<LuongQ>) -> Response {
    match luong_vung::trang(&app, p.q.trim(), &p.tinh, html::today_vn()) {
        Some(s) => Html(s).into_response(),
        None => not_found(State(app)).await,
    }
}

async fn tinh_chinh(State(app): St) -> Html<String> {
    Html(tinh::chinh(&app))
}

/// Công cụ tính: trang trống, số ví dụ, kỳ tính thuế.
async fn tinh_cong_cu(
    State(app): St,
    AxPath(k): AxPath<String>,
    Query(p): Query<HashMap<String, String>>,
) -> Response {
    tinh_ra(app, &k, &p).await
}

/// Số người dùng nhập gửi trong thân POST để không vào địa chỉ trang và nhật ký truy cập.
async fn tinh_cong_cu_gui(
    State(app): St,
    AxPath(k): AxPath<String>,
    Query(mut p): Query<HashMap<String, String>>,
    axum::Form(nhap): axum::Form<HashMap<String, String>>,
) -> Response {
    p.extend(nhap);
    tinh_ra(app, &k, &p).await
}

async fn tinh_ra(app: Arc<App>, k: &str, p: &HashMap<String, String>) -> Response {
    match tinh::trang(&app, k, p, html::today_vn()) {
        Some(s) => ([(header::CACHE_CONTROL, "no-store")], Html(s)).into_response(),
        None => not_found(State(app)).await,
    }
}

/// Tra một nhóm bảng (thuế, hóa chất, phòng cháy): đọc cả văn bản gốc và các văn bản sửa đổi.
async fn tra_bang_nhom(
    State(app): St,
    AxPath(k): AxPath<String>,
    Query(p): Query<BangQ>,
) -> Response {
    let Some(n) = tra_bang::nhom(&app, &k) else {
        return not_found(State(app)).await;
    };
    let Some(phep) = app.cua_van_ban.vao().await else {
        return dang_dong(&app);
    };
    let app2 = app.clone();
    let r = tokio::task::spawn_blocking(move || {
        let _phep = phep;
        tra_bang::trang(&app2, n, p.q.trim())
    });
    match r.await {
        Ok(Ok(s)) => Html(s).into_response(),
        r => {
            if let Ok(Err(e)) = r {
                eprintln!("Tra bảng: không đọc được văn bản: {e:#}");
            }
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Html(html::server_error(&app)),
            )
                .into_response()
        }
    }
}

/// Hình biển báo; tên phải có trong dữ liệu nên không đọc được file ngoài thư mục hình.
async fn bien_bao_hinh(State(app): St, AxPath(ten): AxPath<String>) -> Response {
    let f = app
        .bien_bao
        .as_ref()
        .and_then(|b| b.hinh(&app.data_root, &ten));
    anh_webp(f).await
}

/// Ảnh trang scan có bảng; tên phải có trong `data/anh-bang.json`.
async fn anh_bang_hinh(State(app): St, AxPath((id, ten)): AxPath<(String, String)>) -> Response {
    anh_webp(anh_bang::tep(&app, &id, &ten)).await
}

async fn anh_webp(f: Option<PathBuf>) -> Response {
    let Some(f) = f else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match tokio::task::spawn_blocking(move || std::fs::read(f)).await {
        Ok(Ok(d)) => (
            [
                (header::CONTENT_TYPE, "image/webp"),
                (header::CACHE_CONTROL, "public, max-age=604800"),
            ],
            d,
        )
            .into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn tra_loi_trang(State(app): St) -> Response {
    Html(html::tra_loi(&app)).into_response()
}

async fn not_found(State(app): St) -> Response {
    (StatusCode::NOT_FOUND, Html(html::not_found(&app))).into_response()
}

/// Chính sách nội dung: chỉ tải tài nguyên cùng nguồn. Script đầu trang (đặt sáng / tối trước khi vẽ)
/// được phép theo mã băm SHA-256 của chính nó; thuộc tính `style="--h:…"` cần 'unsafe-inline' cho style.
/// `frame-src` mở cho khung ẩn mà `qid.js` dùng để hỏi nơi đăng nhập chung.
pub fn csp() -> &'static str {
    static CSP: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CSP.get_or_init(|| {
        use sha2::{Digest, Sha256};
        let h = b64(&Sha256::digest(html::HEAD_JS.as_bytes()));
        format!(
            "default-src 'self'; script-src 'self' 'sha256-{h}'; style-src 'self' 'unsafe-inline'; \
             img-src 'self' data:; font-src 'self'; connect-src 'self'; object-src 'none'; \
             base-uri 'self'; form-action 'self'; frame-src 'self' https://id.qhome.cloud; \
             frame-ancestors 'self'"
        )
    })
}

/// Base64 chuẩn (có đệm) cho mã băm trong CSP; tránh thêm thư viện cho vài chục byte.
fn b64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                o.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                o.push('=');
            }
        }
    }
    o
}

pub fn router(app: Arc<App>) -> Router {
    let inner = Router::new()
        .route("/", get(home))
        .route("/tim", get(tim))
        .route("/tim/ai", get(tim_ai))
        .route(
            "/phan-hoi",
            axum::routing::post(phan_hoi).layer(axum::extract::DefaultBodyLimit::max(16 * 1024)),
        )
        .route("/danh-muc", get(danh_muc))
        .route("/tong-hop", get(tong_hop))
        .route("/dieu-hanh", get(dieu_hanh))
        .route("/quoc-te", get(quoc_te_trang))
        .route("/huong-dan", get(huong_dan))
        .route(ve::DUONG, get(ve_qlaw))
        .route("/tra-loi", get(tra_loi_trang))
        .route(giao_thong::DUONG, get(muc_phat_trang))
        .route(bien_bao::DUONG, get(bien_bao_trang))
        .route("/giao-thong/bien-bao/{khoa}", get(bien_bao_muc))
        .route("/giao-thong/hinh/{ten}", get(bien_bao_hinh))
        .route("/anh-bang/{id}/{ten}", get(anh_bang_hinh))
        .route(tra_bang::DUONG, get(tra_bang_chinh))
        .route(luong_vung::DUONG, get(luong_vung_trang))
        .route(tinh::DUONG, get(tinh_chinh))
        .route(
            "/tinh/{khoa}",
            get(tinh_cong_cu)
                .post(tinh_cong_cu_gui)
                .layer(axum::extract::DefaultBodyLimit::max(8 * 1024)),
        )
        .route("/tra-bang/{khoa}", get(tra_bang_nhom))
        .route(ban_dich::DUONG, get(trang_ban_dich))
        .route("/luat-nhat", get(nhat::chinh))
        .route("/luat-nhat/tim", get(nhat::tim))
        .route("/luat-nhat/{khoa}", get(nhat::luat))
        .route("/van-ban/{id}", get(van_ban))
        .route("/van-ban/{id}/bang", get(van_ban_bang))
        .route("/thay-doi", get(thay_doi_ds))
        .route("/thay-doi/{id}", get(thay_doi))
        .route("/thay-doi/{moi}/{cu}", get(thay_the))
        .route("/static/style.css", get(style))
        .route("/static/app.js", get(app_js))
        .route("/static/dich-en.js", get(|| dich_js(da_ngu::Nn::En)))
        .route("/static/dich-ja.js", get(|| dich_js(da_ngu::Nn::Ja)))
        .route("/static/logo.svg", get(logo))
        .route("/static/og.png", get(og_png))
        .route("/static/icons/{name}", get(icon))
        .route("/favicon.ico", get(favicon))
        .route("/manifest.webmanifest", get(manifest))
        .route("/static/fonts/{name}", get(font))
        .route("/healthz", get(healthz))
        .route("/trang-thai", get(trang_thai::trang))
        .route("/goi-y", get(goi_y_api))
        .route("/robots.txt", get(robots))
        .route("/sitemap.xml", get(sitemap))
        .fallback(not_found)
        .with_state(app.clone());
    let r = if app.base.is_empty() {
        inner
    } else {
        // nest() không khớp "/luat/" (có gạch cuối) nên thêm riêng: liên kết về trang chủ dùng dạng này.
        Router::new()
            .route(&format!("{}/", app.base), get(home).with_state(app.clone()))
            .nest(&app.base, inner)
    };
    // Lớp ngôn ngữ đổi đường dẫn (/en/tim → /tim) nên phải nằm ngoài bộ định tuyến.
    let mut trang = Router::new()
        .fallback_service(r)
        .layer(axum::middleware::from_fn_with_state(
            app.clone(),
            da_ngu::lop,
        ));
    if let Some(tk) = app.tai_khoan.clone() {
        trang = trang.merge(so_ghi::duong(app, tk));
    }
    trang
        .layer(tower_http::compression::CompressionLayer::new())
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(csp()),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::REFERRER_POLICY,
            HeaderValue::from_static("strict-origin-when-cross-origin"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::X_FRAME_OPTIONS,
            HeaderValue::from_static("SAMEORIGIN"),
        ))
}
