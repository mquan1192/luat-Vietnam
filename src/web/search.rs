//! Chỉ mục tìm kiếm Tantivy dựng từ `data/`: mỗi Điều là một mục, cộng một mục cho mỗi văn bản.
//! Tìm được cả khi gõ không dấu (trường *_kd gập dấu về ASCII).
//!
//! Một lượt tìm chấm điểm mọi mục khớp một lần (bộ thu `MoiMuc`), rồi gom ở Rust: theo văn bản
//! (một văn bản một kết quả), theo "họ" văn bản cùng tên (vd. các nghị định lương cơ sở ban hành
//! lại mỗi năm: bản mới nhất đứng đầu, bản cũ ghi gọn bên dưới), và đếm cột lọc theo văn bản.

use crate::build::VanBan;
use crate::structure::Kind;
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use tantivy::collector::{Collector, DocSetCollector, SegmentCollector};
use tantivy::columnar::Column;
use tantivy::query::{
    BooleanQuery, BoostQuery, ConstScoreQuery, Occur, Query, QueryParser, TermQuery,
};
use tantivy::schema::{
    Field, IndexRecordOption, Schema, TextFieldIndexing, TextOptions, Value, FAST, STORED, STRING,
};
use tantivy::snippet::SnippetGenerator;
use tantivy::tokenizer::{
    AsciiFoldingFilter, LowerCaser, RemoveLongFilter, SimpleTokenizer, TextAnalyzer,
};
use tantivy::{
    doc, DocAddress, DocId, Index, IndexReader, ReloadPolicy, Score, SegmentOrdinal, SegmentReader,
    TantivyDocument, Term,
};
use unicode_normalization::UnicodeNormalization;

/// Đổi số này khi đổi schema để chỉ mục tự dựng lại.
const SCHEMA_VERSION: &str = "7";

/// File cạnh chỉ mục, ghi khi dựng chỉ mục vì lúc đó mới đọc từng văn bản (theo thứ tự danh mục).
const FILE_TAC_DONG: &str = "tac-dong.json";

/// Số liệu quan hệ của một văn bản dùng khi xếp hạng.
#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
struct TacDong {
    /// Số văn bản khác hướng dẫn, sửa đổi, thay thế... văn bản này.
    so: u32,
    /// Văn bản này hướng dẫn thi hành các văn bản đều đã hết hiệu lực.
    goc_het: bool,
}

/// Dưới ngưỡng này (số văn bản khớp đủ mọi từ) thì câu dài được tìm lại, cho thiếu một từ.
const NGUONG_NOI: usize = 30;

/// Mã loại mục trong `vbn`: cả văn bản (tên, đoạn đầu), một Điều, một đoạn ngoài điều.
const MA_VB: u64 = 0;
const MA_DIEU: u64 = 1;
const MA_DOAN: u64 = 2;
/// Cỡ một đoạn ngoài điều (phụ lục, phần mở đầu, nội dung dưới chương, mục) khi nạp chỉ mục, tính
/// bằng ký tự.
const DOAN_KY_TU: usize = 1500;
/// Giới hạn mỗi nút: văn xuôi và dòng bảng. Biểu, danh mục dài chỉ nạp phần đầu.
const NUT_VAN_XUOI: usize = 200_000;
const NUT_BANG: usize = 12_000;
/// Đoạn ngoài điều xếp dưới điều khớp ngang nhau.
const HE_SO_DOAN: f32 = 0.6;
/// Sắp theo ngày chỉ có nghĩa giữa các mục khớp tốt: mục có điểm dưới tỷ lệ này so với mục khớp
/// nhất thì để ra ngoài (nếu không, văn bản mới chỉ nhắc thoáng qua sẽ đứng đầu).
const NGUONG_SAP_NGAY: f32 = 0.5;

/// Cắt một dòng quá dài thành các khúc không quá `max` ký tự, tại khoảng trắng.
fn cat_dong(l: &str, max: usize) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = l;
    while rest.chars().count() > max {
        let gioi = rest.char_indices().nth(max).map_or(rest.len(), |x| x.0);
        let cat = rest[..gioi].rfind(char::is_whitespace).unwrap_or(gioi);
        let cat = if cat == 0 { gioi } else { cat };
        out.push(rest[..cat].trim_end());
        rest = rest[cat..].trim_start();
    }
    if !rest.is_empty() {
        out.push(rest);
    }
    out
}

/// Gom các dòng của một nút ngoài điều thành những đoạn cỡ `DOAN_KY_TU` để nạp chỉ mục. Bỏ dòng
/// căn cứ ban hành ("Căn cứ Luật ...": văn bản nào cũng viện dẫn, không phải nội dung quy định).
fn doan_cua_nut(dong: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let (mut dai, mut van, mut bang) = (0usize, 0usize, 0usize);
    for l in dong {
        let l = l.trim();
        if l.is_empty() || l.starts_with("Căn cứ ") || l.starts_with("Theo đề nghị ") {
            continue;
        }
        let n = l.chars().count();
        if l.starts_with('|') {
            if bang >= NUT_BANG {
                continue;
            }
            bang += n;
        } else {
            if van >= NUT_VAN_XUOI {
                continue;
            }
            van += n;
        }
        for khuc in cat_dong(l, DOAN_KY_TU * 2) {
            if !cur.is_empty() {
                cur.push('\n');
            }
            cur.push_str(khuc);
            dai += khuc.chars().count();
            if dai >= DOAN_KY_TU {
                out.push(std::mem::take(&mut cur));
                dai = 0;
            }
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

#[derive(Clone, Copy)]
pub struct Fields {
    id: Field,
    kind: Field,
    anchor: Field,
    title: Field,
    heading: Field,
    heading_kd: Field,
    body: Field,
    body_kd: Field,
    vb: Field,
    vb_kd: Field,
    /// Số thứ tự văn bản trong danh mục × 4, cộng mã loại mục `MA_*` (FAST, để gom nhanh).
    vbn: Field,
}

/// Thuộc tính một văn bản dùng khi gom, lọc và xếp hạng (lấy từ danh mục, cùng thứ tự `ids`).
#[derive(Debug, Clone, Default)]
pub struct DocMeta {
    pub id: String,
    pub loai: String,
    pub so_ky_hieu: String,
    pub co_quan: String,
    pub trich_yeu: String,
    pub ngay_ban_hanh: Option<chrono::NaiveDate>,
    /// Lĩnh vực (có thể nhiều); trống = chưa xếp loại ("-" ở cột lọc).
    pub linh_vuc: Vec<String>,
    /// Tình trạng hiệu lực; trống = chưa rõ.
    pub tinh_trang: String,
}

impl DocMeta {
    fn nam(&self) -> String {
        self.ngay_ban_hanh
            .map(|d| d.format("%Y").to_string())
            .unwrap_or_default()
    }
}

pub struct Search {
    index: Index,
    reader: IndexReader,
    f: Fields,
    meta: Vec<DocMeta>,
    nam_of: Vec<String>,
    /// Mã "họ" của mỗi văn bản: văn bản cùng loại, cùng cơ quan, cùng chủ đề chung một mã.
    ho: Vec<u32>,
    /// Hệ số ưu tiên văn bản gốc của mỗi văn bản (xem `he_so_goc`).
    goc: Vec<f32>,
    /// Cơ quan ban hành đã chuẩn hóa tên (văn bản liên tịch có nhiều cơ quan).
    cq: Vec<Vec<&'static str>>,
    /// Tìm theo nghĩa (kho vectơ + mô hình); không có thì chỉ tìm theo từ.
    nghia: Option<Nghia>,
    /// Bảng thêm dấu cho câu gõ không dấu. Chưa có file thì dựng ở luồng nền (khoảng 2 phút);
    /// trong lúc đó, hoặc khi dựng lỗi, câu không dấu tìm như cũ.
    them_dau: std::sync::Arc<std::sync::OnceLock<super::them_dau::ThemDau>>,
}

/// Loại của điều ước quốc tế trong danh mục.
const DIEU_UOC: &str = "Điều ước quốc tế";

/// Số dòng gần nghĩa nhất lấy từ kho vectơ cho mỗi câu hỏi.
const NGHIA_DONG: usize = 300;
/// Chỉ trộn chừng này họ văn bản gần nghĩa nhất vào kết quả.
const NGHIA_HO: usize = 20;
/// Hằng số của phép trộn hạng (RRF): điểm = 1 / (K + hạng).
const NGHIA_K: f32 = 10.0;
/// Trọng số của hạng theo nghĩa so với hạng theo từ.
const NGHIA_TRONG_SO: f32 = 2.0;
/// Độ giống nghĩa (cosin, 0 đến 1) trừ đi chừng này với điều của văn bản đã hết hiệu lực.
const NGHIA_PHAT_HET: f32 = 0.03;
/// Như trên với văn bản đã ban hành nhưng chưa có hiệu lực: người hỏi cần quy định đang áp dụng.
const NGHIA_PHAT_CHUA: f32 = 0.015;
/// Độ giống nghĩa trừ tối đa chừng này theo tuổi văn bản (đủ mức với văn bản trước năm 2000).
const NGHIA_PHAT_CU: f32 = 0.06;
/// Chỉ lấy điều có độ giống nghĩa kém điều gần nhất không quá chừng này.
const NGHIA_KHOANG: f32 = 0.08;
/// Câu tiếng Việt không khớp từ nào: điều gần nhất phải giống nghĩa từ chừng này. Đo 23/12/2026: câu hỏi
/// thật có dấu từ 0,853 (9 trên 10 câu từ 0,875), chữ gõ bừa tới 0,847.
const NGHIA_SAN: f32 = 0.86;
/// Câu gắn sẵn vào điều luật (`cau_hoi`) phải giống câu đang hỏi từ chừng này. Hai câu hỏi so với
/// nhau cho độ giống cao hơn hẳn câu hỏi so với điều luật, nên ngưỡng này không dùng cho `kho`.
const HOI_SAN: f32 = 0.935;
/// Chỉ lấy điều có câu gắn sẵn kém câu giống nhất không quá chừng này.
const HOI_KHOANG: f32 = 0.02;
/// Một câu hỏi lấy tối đa chừng này điều gắn sẵn.
const HOI_TOI_DA: usize = 3;
/// Điều có câu gắn sẵn chưa đạt `HOI_SAN` vẫn được đưa cho mô hình đọc kỹ xét (`dieu_hoi_rong`):
/// lấy chừng này điều, độ giống từ `HOI_RONG_SAN`. Đo 23/12/2026 với 2.046 câu gắn sẵn: khối "AI
/// chọn" đúng trong ba điều đầu 103/115 câu cũ, không lấy thêm thì 98.
const HOI_RONG_SO: usize = 10;
const HOI_RONG_SAN: f32 = 0.86;
/// Trọng số của hạng theo câu gắn sẵn so với hạng theo từ.
const HOI_TRONG_SO: f32 = 3.0;
/// Số lần thử lại khi tính vectơ cho câu gắn sẵn mà dịch vụ nhúng lỗi.
const HOI_THU_LAI: usize = 40;
/// Họ văn bản đứng trong chừng này hạng đầu theo từ thì giữ thứ tự điều theo từ.
const NGHIA_TU_DAN: usize = 3;
/// Số vectơ câu hỏi giữ lại (sang trang, đổi bộ lọc không phải tính lại).
const NGHIA_DEM: usize = 128;

/// Câu hỏi được đổi thành vectơ ở đâu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NguonNhung {
    /// Dịch vụ embedding dùng chung (qai-embed).
    DichVu,
    /// Mô hình chạy trong tiến trình này.
    TaiCho,
}

/// Lượt tìm đã dùng cách nào; trang kết quả ghi nhãn theo đây.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CachTim {
    /// Máy chủ không bật tìm theo nghĩa.
    #[default]
    Tu,
    /// Có tìm theo nghĩa nhưng kiểu tìm này không dùng (một từ, ngoặc kép, tìm đúng từ, tên văn
    /// bản, xem từng điều, sắp theo ngày).
    KhongAp,
    /// Câu hỏi đã được so nghĩa. `ms`: thời gian đổi câu hỏi thành vectơ; `nho`: vectơ lấy từ bộ
    /// đệm (câu hỏi này vừa được tìm), khi đó `ms` là 0.
    Nghia {
        nguon: NguonNhung,
        ms: u32,
        nho: bool,
    },
    /// Không đổi được câu hỏi thành vectơ (dịch vụ và mô hình đều không dùng được): lượt này chỉ
    /// tìm theo từ.
    Lui,
}

/// Hàm đổi câu hỏi thành vectơ đơn vị `nghia::CHIEU` chiều (mô hình thật, hoặc hàm giả khi kiểm
/// thử), kèm nơi đã tính.
pub type NhungCauHoi = Box<dyn Fn(&str) -> Result<(Vec<f32>, NguonNhung)> + Send + Sync>;

/// Vectơ câu hỏi đang nhớ: câu hỏi, vectơ, nơi đã tính.
type DemNhung = std::collections::VecDeque<(String, std::sync::Arc<Vec<f32>>, NguonNhung)>;

/// Câu hỏi đời thường gắn sẵn vào điều luật, đã đổi thành vectơ.
#[derive(Default)]
struct KhoHoi {
    /// Điều được gắn: dòng trong kho vectơ.
    dieu: Vec<usize>,
    /// Mỗi câu: vị trí trong `dieu`, câu hỏi, vectơ.
    cau: Vec<(usize, String, Vec<f32>)>,
}

impl KhoHoi {
    /// Các điều có câu gắn sẵn giống câu đang hỏi, giống nhất trước: (dòng kho, độ giống, câu).
    fn khop(&self, v: &[f32]) -> Vec<(usize, f32, &str)> {
        let mut nhat: HashMap<usize, (f32, &str)> = HashMap::new();
        for (i, hoi, w) in &self.cau {
            let s: f32 = w.iter().zip(v).map(|(a, b)| a * b).sum();
            let x = nhat.entry(*i).or_insert((f32::MIN, hoi));
            if s > x.0 {
                *x = (s, hoi);
            }
        }
        let mut ra: Vec<(usize, f32, &str)> = nhat
            .into_iter()
            .filter(|(_, (s, _))| *s >= HOI_SAN)
            .map(|(i, (s, h))| (self.dieu[i], s, h))
            .collect();
        ra.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let dinh = ra.first().map_or(0.0, |x| x.1);
        ra.retain(|x| x.1 >= dinh - HOI_KHOANG);
        ra.truncate(HOI_TOI_DA);
        ra
    }

    /// Các điều có câu gắn sẵn gần câu đang hỏi nhất, không cần đạt `HOI_SAN`: (dòng kho, độ giống,
    /// câu). Dùng để mô hình đọc kỹ xét thêm, không đổi thứ tự trên trang.
    fn gan(&self, v: &[f32], san: f32, toi_da: usize) -> Vec<(usize, f32, &str)> {
        let mut nhat: HashMap<usize, (f32, &str)> = HashMap::new();
        for (i, hoi, w) in &self.cau {
            let s: f32 = w.iter().zip(v).map(|(a, b)| a * b).sum();
            let x = nhat.entry(*i).or_insert((f32::MIN, hoi));
            if s > x.0 {
                *x = (s, hoi);
            }
        }
        let mut ra: Vec<(usize, f32, &str)> = nhat
            .into_iter()
            .filter(|(_, (s, _))| *s >= san)
            .map(|(i, (s, h))| (self.dieu[i], s, h))
            .collect();
        ra.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        ra.truncate(toi_da);
        ra
    }
}

/// Cờ "đang nạp", tự hạ khi việc kết thúc theo bất kỳ cách nào.
struct DangNap(std::sync::Arc<std::sync::atomic::AtomicBool>);

impl DangNap {
    fn bat(co: &std::sync::Arc<std::sync::atomic::AtomicBool>) -> Self {
        co.store(true, std::sync::atomic::Ordering::Relaxed);
        DangNap(co.clone())
    }
}

impl Drop for DangNap {
    fn drop(&mut self) {
        self.0.store(false, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Phần tìm theo nghĩa của máy tìm.
struct Nghia {
    kho: crate::nghia::Kho,
    nhung: std::sync::Arc<NhungCauHoi>,
    /// Câu hỏi gắn sẵn; trống tới khi luồng nền tính xong vectơ.
    hoi: std::sync::Arc<std::sync::OnceLock<KhoHoi>>,
    /// Luồng nền đang tính vectơ cho câu hỏi gắn sẵn.
    dang_nap_hoi: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// Số thứ tự văn bản (trong `meta`) của từng dòng kho; `u32::MAX` = văn bản không còn trong danh mục.
    vb: Vec<u32>,
    dem: std::sync::Mutex<DemNhung>,
    da_bao_loi: std::sync::atomic::AtomicBool,
    /// Máy chủ được cấu hình gọi dịch vụ embedding dùng chung (để ghi nhãn dự phòng).
    co_dich_vu: bool,
}

impl Nghia {
    /// Vectơ của câu hỏi (có bộ đệm) và cách đã lấy. Lỗi mô hình: báo một lần ra stderr, trả None.
    fn vec_cau_hoi(&self, q: &str) -> Option<(std::sync::Arc<Vec<f32>>, CachTim)> {
        if let Ok(dem) = self.dem.lock() {
            if let Some(x) = dem.iter().find(|x| x.0 == q) {
                let cach = CachTim::Nghia {
                    nguon: x.2,
                    ms: 0,
                    nho: true,
                };
                return Some((x.1.clone(), cach));
            }
        }
        let t = std::time::Instant::now();
        match (self.nhung)(&super::tu_dien::dien_viet_tat(q)) {
            Ok((v, nguon)) => {
                let ms = t.elapsed().as_millis().min(u32::MAX as u128) as u32;
                let v = std::sync::Arc::new(v);
                if let Ok(mut dem) = self.dem.lock() {
                    if dem.len() >= NGHIA_DEM {
                        dem.pop_front();
                    }
                    dem.push_back((q.to_string(), v.clone(), nguon));
                }
                let cach = CachTim::Nghia {
                    nguon,
                    ms,
                    nho: false,
                };
                Some((v, cach))
            }
            Err(e) => {
                if !self
                    .da_bao_loi
                    .swap(true, std::sync::atomic::Ordering::Relaxed)
                {
                    eprintln!("Tìm theo nghĩa lỗi, tạm chỉ tìm theo từ: {e:#}");
                }
                None
            }
        }
    }
}

/// Loại văn bản được đẩy lên khi chọn "Ưu tiên luật trước".
pub const LOAI_LUAT: [&str; 4] = ["Luật", "Bộ luật", "Hiến pháp", "Văn bản hợp nhất"];

/// Cách gom kết quả.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Xem {
    /// Mỗi văn bản (hoặc họ văn bản cùng tên) một kết quả.
    VanBan,
    /// Từng điều, mỗi điều một kết quả.
    Dieu,
}

#[derive(Debug, Clone)]
pub struct Hit {
    pub id: String,
    pub kind: String,
    pub anchor: String,
    pub title: String,
    pub heading: String,
    /// HTML đã thoát ký tự, có <b> quanh từ khớp.
    pub snippet_html: String,
}

/// Một văn bản khớp: vài điều khớp nhất (đã có đoạn trích) và tổng số điều khớp.
#[derive(Debug, Clone)]
pub struct VbHit {
    pub id: String,
    pub hits: Vec<Hit>,
    /// Số điều khớp trong văn bản (không tính mục "cả văn bản").
    pub so_dieu: usize,
    /// Số đoạn ngoài điều khớp (phụ lục, phần mở đầu, nội dung dưới chương, mục).
    pub so_doan: usize,
    /// Neo của điều khớp nhất (rỗng nếu chỉ khớp tên văn bản).
    pub anchor: String,
    /// true = văn bản không khớp từ đã gõ, có mặt vì điều của nó gần nghĩa câu hỏi.
    pub nghia: bool,
    /// true = điều đứng đầu (`anchor`) được chọn theo nghĩa, không phải điều khớp từ nhất.
    pub dieu_nghia: bool,
}

/// Một kết quả khi gom theo văn bản: văn bản đứng đầu (mới nhất trong họ) và các bản khác
/// cùng tên, mới trước (chỉ có mã, số điều khớp và neo; không có đoạn trích).
#[derive(Debug, Clone)]
pub struct Nhom {
    pub dau: VbHit,
    pub ban_khac: Vec<VbHit>,
}

/// Bộ lọc của trang tìm; chuỗi rỗng = không lọc. `lv` "-" = chưa xếp lĩnh vực.
#[derive(Clone, Copy, Default)]
pub struct Filt<'a> {
    pub loai: &'a str,
    pub nam: &'a str,
    pub lv: &'a str,
    pub tt: &'a str,
    /// true = tìm đúng từ đã gõ, không mở rộng theo từ điển đồng nghĩa.
    pub dung: bool,
    /// Cơ quan ban hành (tên đã chuẩn hóa; "-" = chưa nhận ra).
    pub cq: &'a str,
    /// true = chỉ tìm trong tên văn bản (loại, số hiệu, trích yếu, cơ quan).
    pub td: bool,
    /// Thứ tự kết quả: "" khớp nhất, "moi" ban hành mới trước, "cu" cũ trước.
    pub sx: &'a str,
}

pub const TINH_TRANG: [&str; 3] = ["con_hieu_luc", "het_hieu_luc", "chua_co_hieu_luc"];

/// Điều khớp nhất của một câu hỏi, trích nguyên văn để hiện ngay đầu trang kết quả.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DieuDau {
    pub id: String,
    pub anchor: String,
    /// "Điều 66. Mức lương hưu hằng tháng".
    pub heading: String,
    /// Các dòng đầu của điều, đúng như trong văn bản.
    pub dong: Vec<String>,
    /// true = điều còn nội dung sau phần trích.
    pub con_nua: bool,
    /// true = điều được chọn vì gần nghĩa câu hỏi, không phải vì khớp từ nhất.
    pub nghia: bool,
}

/// Điểm cộng cho mỗi từ của câu tìm, khi tên điều cùng tên chương, mục chứa nó có đủ mọi từ.
const PHU_TEN: f32 = 15.0;

/// Hệ số cộng điểm khi từ chỉ ý hỏi của câu tìm nằm trong tên điều.
const Y_HOI_TEN: f32 = 4.0;

/// Phần trích của `dieu_dau` dừng khi đã đủ chừng này ký tự.
const TRICH_DIEU: usize = 900;

pub struct Results {
    /// Số văn bản khớp (sau lọc).
    pub total: usize,
    /// Số điều khớp (sau lọc).
    pub total_dieu: usize,
    /// Số mục để phân trang theo cách xem: số họ văn bản, hoặc số điều.
    pub so_muc: usize,
    /// Khi sắp theo ngày: số mục khớp yếu đã để ra ngoài danh sách (xem `NGUONG_SAP_NGAY`).
    pub bo_yeu: usize,
    /// Kết quả từng điều của trang (cách xem `Dieu`).
    pub hits: Vec<Hit>,
    /// Kết quả gom của trang (cách xem `VanBan`).
    pub nhom: Vec<Nhom>,
    /// Số văn bản theo từng loại (đã áp bộ lọc năm), chỉ các loại có kết quả.
    pub loai: Vec<(String, usize)>,
    /// Số văn bản theo từng năm (đã áp bộ lọc loại), năm mới trước.
    pub nam: Vec<(String, usize)>,
    /// Số văn bản theo lĩnh vực (đã áp các bộ lọc khác); "-" = chưa xếp loại, xếp cuối.
    pub lv: Vec<(String, usize)>,
    /// Số văn bản theo tình trạng hiệu lực (đã áp các bộ lọc khác), theo thứ tự `TINH_TRANG`.
    pub tt: Vec<(String, usize)>,
    /// Số văn bản theo cơ quan ban hành (đã áp các bộ lọc khác); "-" = chưa nhận ra, xếp cuối.
    pub cq: Vec<(String, usize)>,
    /// Các cụm đã được mở rộng theo từ điển (trống nếu tìm đúng từ đã gõ).
    pub mo_rong: Vec<super::tu_dien::MoRong>,
    /// Cụm hỏi, từ đệm đã bỏ khi tìm ("cách", "bao nhiêu"), đúng như gõ.
    pub da_bo: Vec<String>,
    /// Câu đã thêm dấu (khi câu gõ toàn không dấu), để trang cho biết máy đã hiểu thế nào.
    pub them_dau: Option<String>,
    /// Câu hỏi viết bằng tiếng Anh hoặc tiếng Nhật: kết quả tìm theo nghĩa.
    pub tieng: Option<super::ngon_ngu::Tieng>,
    /// true = ít văn bản khớp đủ mọi từ, kết quả gồm cả mục thiếu một từ của câu hỏi.
    pub noi: bool,
    /// true = câu tìm là một câu hỏi (có cụm hỏi đã bỏ hoặc từ chỉ ý hỏi như "điều kiện", "mức").
    pub hoi: bool,
    /// Điều khớp nhất, trích nguyên văn (trang tìm điền bằng `dieu_dau` khi `hoi`).
    pub dieu_dau: Option<DieuDau>,
    /// Văn bản mà câu tìm gọi tên, để vẽ sơ đồ quan hệ (trang tìm điền bằng `van_ban_duoc_goi`).
    pub so_do: Option<Box<VanBan>>,
    /// Khối "AI chọn" của câu này đã có sẵn trong bộ nhớ (trang tìm điền).
    pub ai: Option<std::sync::Arc<super::ai_chon::KetQua>>,
    /// Số văn bản (trong `total`) không khớp từ đã gõ, có mặt nhờ tìm theo nghĩa.
    pub gan_nghia: usize,
    /// Lượt tìm này có so nghĩa không, câu hỏi được đổi thành vectơ ở đâu.
    pub cach: CachTim,
}

/// Điều đứng đầu kết quả gom theo văn bản, kèm phần đầu nguyên văn của điều. Trong họ văn bản đứng
/// đầu, lấy bản còn hiệu lực trước (luật mới chưa có hiệu lực thì người hỏi vẫn đang theo luật cũ);
/// không có bản nào còn hiệu lực thì lấy bản đứng đầu. Không có khi mục khớp nhất không phải một
/// điều (khớp tên văn bản, khớp phụ lục) hoặc điều trống. `tinh_trang`: mã văn bản → tình trạng.
pub fn dieu_dau<'a>(
    data_root: &Path,
    r: &Results,
    tinh_trang: impl Fn(&str) -> Option<&'a str>,
) -> Option<DieuDau> {
    let g = r.nhom.first()?;
    let la_dieu = |v: &&VbHit| v.anchor.starts_with("dieu-");
    let v = std::iter::once(&g.dau)
        .chain(&g.ban_khac)
        .filter(la_dieu)
        .find(|v| tinh_trang(&v.id) == Some("con_hieu_luc"))
        .or_else(|| Some(&g.dau).filter(la_dieu))?;
    // Bản đứng đầu: điều khớp nhất phải là mục khớp nhất của văn bản (không phải tên văn bản).
    if std::ptr::eq(v, &g.dau) && v.hits.first().is_none_or(|h| h.kind != "dieu") {
        return None;
    }
    let ten = v.hits.first().map(|h| h.heading.as_str()).unwrap_or("");
    let d = load_doc(data_root, &v.id).ok()?;
    let cung_neo = |n: &&crate::structure::Node| {
        n.kind == crate::structure::Kind::Dieu && anchor_of(&n.so) == v.anchor
    };
    // Văn bản kèm quy chế có thể lặp số điều: ưu tiên điều trùng cả tên.
    let n = d
        .cau_truc
        .iter()
        .filter(cung_neo)
        .find(|n| !n.tieu_de.is_empty() && ten.contains(n.tieu_de.as_str()))
        .or_else(|| d.cau_truc.iter().find(cung_neo))?;
    let mut dong = Vec::new();
    let mut dai = 0;
    for l in &n.noi_dung {
        // Bảng không trích vào thẻ; người đọc mở điều để xem.
        if dai >= TRICH_DIEU || l.trim_start().starts_with('|') {
            break;
        }
        let k = l.chars().count();
        if k > TRICH_DIEU + 300 {
            let cat: String = l.chars().take(TRICH_DIEU).collect();
            dong.push(format!("{} …", cat.trim_end()));
            break;
        }
        dong.push(l.clone());
        dai += k;
    }
    if dong.is_empty() {
        return None;
    }
    let con_nua = dong.len() < n.noi_dung.len() || dong.last().is_some_and(|l| l.ends_with(" …"));
    Some(DieuDau {
        id: v.id.clone(),
        anchor: v.anchor.clone(),
        heading: n.heading(),
        dong,
        con_nua,
        nghia: v.dieu_nghia,
    })
}

/// Từ còn lại của tên văn bản hoặc câu tìm sau khi bỏ tên loại, từ chỉ thời điểm và số.
fn tu_noi_dung(s: &str) -> Vec<String> {
    const BO: [&str; 18] = [
        "luật", "bộ", "nghị", "định", "thông", "tư", "pháp", "lệnh", "số", "năm", "mới", "nhất",
        "hiện", "hành", "của", "về", "và", "việt",
    ];
    let s: String = s.nfc().collect::<String>().to_lowercase();
    let mut v: Vec<String> = s
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty() && !BO.contains(t) && !t.chars().all(|c| c.is_ascii_digit()))
        .map(String::from)
        .collect();
    v.sort();
    v.dedup();
    v
}

/// Câu tìm có gọi tên văn bản có trích yếu này không: có từ chỉ loại ("luật", "nghị định"...), mọi
/// từ nội dung đều nằm trong tên và phủ ít nhất 70% tên. "luật bảo hiểm xã hội" gọi tên Luật Bảo
/// hiểm xã hội; "mức đóng bảo hiểm xã hội" thì không.
fn goi_ten(cau: &str, trich_yeu: &str) -> bool {
    let thuong: String = cau.nfc().collect::<String>().to_lowercase();
    if !["luật", "nghị định", "thông tư", "pháp lệnh", "nghị quyết"]
        .iter()
        .any(|l| thuong.contains(l))
    {
        return false;
    }
    let (c, t) = (tu_noi_dung(cau), tu_noi_dung(trich_yeu));
    !c.is_empty() && c.iter().all(|x| t.contains(x)) && c.len() * 10 >= t.len() * 7
}

/// Bỏ dấu câu của câu hỏi ("... thì làm gì?", "bị phạt, có đi tù không"): dấu câu không phải toán tử
/// tìm, để lại thì câu bị coi là truy vấn có toán tử và mất phần mở rộng từ, tìm theo nghĩa. Dấu phẩy
/// trong số ("1,5") và câu có ngoặc kép giữ nguyên.
fn bo_dau_cau(q: &str) -> String {
    if q.contains('"') {
        return q.to_string();
    }
    let c: Vec<char> = q.chars().collect();
    let so = |i: Option<usize>| i.and_then(|i| c.get(i)).is_some_and(char::is_ascii_digit);
    let s: String = c
        .iter()
        .enumerate()
        .map(|(i, &x)| match x {
            ',' if so(i.checked_sub(1)) && so(Some(i + 1)) => x,
            ',' | ';' | '?' | '!' | '%' | '…' | '、' | '。' | '？' | '！' | '，' => ' ',
            _ => x,
        })
        .collect();
    s.trim_end_matches(|c: char| c == '.' || c.is_whitespace())
        .to_string()
}

/// Văn bản mà câu tìm gọi tên, lấy trong ba họ văn bản đầu: còn hiệu lực trước, rồi mới nhất. Văn
/// bản hợp nhất không có quan hệ riêng nên không tính.
pub fn van_ban_duoc_goi<'a>(
    data_root: &Path,
    cau: &str,
    r: &Results,
    muc: impl Fn(&str) -> Option<&'a super::CatItem>,
) -> Option<Box<VanBan>> {
    let c = r
        .nhom
        .iter()
        .take(3)
        .flat_map(|g| std::iter::once(&g.dau).chain(&g.ban_khac))
        .filter_map(|v| muc(&v.id))
        .filter(|c| c.loai != "Văn bản hợp nhất" && goi_ten(cau, &c.trich_yeu))
        .max_by_key(|c| (c.tinh_trang == "con_hieu_luc", c.ngay_ban_hanh))?;
    load_doc(data_root, &c.id).ok().map(Box::new)
}

/// Bộ thu mọi mục khớp kèm điểm: (giá trị `vbn`, điểm, địa chỉ).
struct MoiMuc {
    field: String,
}

struct MoiMucSeg {
    ord: SegmentOrdinal,
    col: Column<u64>,
    out: Vec<(u64, Score, DocAddress)>,
}

impl Collector for MoiMuc {
    type Fruit = Vec<(u64, Score, DocAddress)>;
    type Child = MoiMucSeg;

    fn for_segment(&self, ord: SegmentOrdinal, seg: &SegmentReader) -> tantivy::Result<MoiMucSeg> {
        Ok(MoiMucSeg {
            ord,
            col: seg.fast_fields().u64(&self.field)?,
            out: Vec::new(),
        })
    }

    fn requires_scoring(&self) -> bool {
        true
    }

    fn merge_fruits(&self, parts: Vec<Self::Fruit>) -> tantivy::Result<Self::Fruit> {
        Ok(parts.into_iter().flatten().collect())
    }
}

impl SegmentCollector for MoiMucSeg {
    type Fruit = Vec<(u64, Score, DocAddress)>;

    fn collect(&mut self, doc: DocId, score: Score) {
        if let Some(v) = self.col.first(doc) {
            self.out.push((v, score, DocAddress::new(self.ord, doc)));
        }
    }

    fn harvest(self) -> Self::Fruit {
        self.out
    }
}

/// Trích yếu chuẩn hóa thành dãy từ thường, bỏ dấu câu.
fn tu_trich_yeu(t: &str) -> Vec<String> {
    t.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .map(str::to_string)
        .collect()
}

/// Văn bản có thể gom họ: đủ dài (dễ trùng nhầm nếu ngắn), không phải văn bản sửa đổi, hợp nhất,
/// đính chính (những loại này trỏ tới văn bản khác, gom vào sẽ lẫn).
fn gom_duoc(m: &DocMeta, w: &[String]) -> bool {
    w.len() >= 6
        && !m.loai.is_empty()
        && m.loai != "Văn bản hợp nhất"
        && m.loai != "Đính chính"
        && !la_sua_doi(w)
}

fn la_sua_doi(w: &[String]) -> bool {
    w.iter().take(3).any(|x| x == "sửa")
}

/// Luật, pháp lệnh, văn bản hợp nhất: trích yếu là tên gọi ("Luật Đất đai", "Hợp nhất Luật Công
/// chứng"), trùng hẳn tên thì là các lần ban hành / hợp nhất của cùng một văn bản, gom dù tên ngắn.
fn gom_theo_ten(m: &DocMeta, w: &[String]) -> bool {
    matches!(
        m.loai.as_str(),
        "Luật" | "Bộ luật" | "Pháp lệnh" | "Hiến pháp" | "Văn bản hợp nhất"
    ) && w.len() >= 2
        && !la_sua_doi(w)
}

/// Hai trích yếu cùng chủ đề: trùng hẳn, hoặc bản ngắn (≥ 10 từ) nằm trọn trong bản dài với cùng
/// 5 từ đầu và 5 từ cuối, vd. "Quy định mức lương cơ sở đối với ... lực lượng vũ trang" và
/// "Quy định mức lương cơ sở và chế độ tiền thưởng đối với ... lực lượng vũ trang".
fn cung_chu_de(a: &[String], b: &[String]) -> bool {
    if a == b {
        return true;
    }
    let (ngan, dai) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    if ngan.len() < 10 || dai.len() > ngan.len() * 3 / 2 {
        return false;
    }
    let k = 5;
    if ngan[..k] != dai[..k] || ngan[ngan.len() - k..] != dai[dai.len() - k..] {
        return false;
    }
    let set: std::collections::HashSet<&String> = dai.iter().collect();
    ngan.iter().all(|w| set.contains(w))
}

/// Gán mã họ cho mỗi văn bản. Chỉ so trong cùng loại, cùng cơ quan, cùng 5 từ đầu trích yếu,
/// nên mỗi nhóm so rất nhỏ. Văn bản không gom được có mã riêng.
fn gan_ho(meta: &[DocMeta]) -> Vec<u32> {
    let words: Vec<Vec<String>> = meta.iter().map(|m| tu_trich_yeu(&m.trich_yeu)).collect();
    let mut cha: Vec<usize> = (0..meta.len()).collect();
    fn goc(cha: &mut [usize], mut i: usize) -> usize {
        while cha[i] != i {
            cha[i] = cha[cha[i]];
            i = cha[i];
        }
        i
    }
    let mut xo: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, m) in meta.iter().enumerate() {
        if gom_theo_ten(m, &words[i]) {
            // Cơ quan không đưa vào khóa: văn bản hợp nhất cùng tên có thể ghi cơ quan khác nhau.
            let k = format!("ten|{}|{}", m.loai.to_lowercase(), words[i].join(" "));
            xo.entry(k).or_default().push(i);
        } else if gom_duoc(m, &words[i]) {
            let k = format!(
                "{}|{}|{}",
                m.loai.to_lowercase(),
                m.co_quan.to_lowercase(),
                words[i][..5].join(" ")
            );
            xo.entry(k).or_default().push(i);
        }
    }
    for v in xo.values() {
        for (x, &i) in v.iter().enumerate() {
            for &j in &v[x + 1..] {
                if words[i] == words[j] || cung_chu_de(&words[i], &words[j]) {
                    let (gi, gj) = (goc(&mut cha, i), goc(&mut cha, j));
                    if gi != gj {
                        cha[gi.max(gj)] = gi.min(gj);
                    }
                }
            }
        }
    }
    (0..meta.len()).map(|i| goc(&mut cha, i) as u32).collect()
}

/// Hệ số ưu tiên văn bản mới: 1,0 cho văn bản trước 2000, tăng đều tới 1,3 cho năm 2026 trở đi.
/// Người tra thường cần văn bản đang áp dụng: bản mới lên trên bản cũ khớp gần ngang nhau,
/// nhưng một văn bản cũ khớp rõ hơn nhiều vẫn đứng trên.
fn he_so_moi(d: Option<chrono::NaiveDate>) -> f32 {
    use chrono::Datelike;
    let y = d.map(|d| d.year()).unwrap_or(2000);
    1.0 + 0.3 * ((y - 2000).clamp(0, 26) as f32 / 26.0)
}

/// Hệ số ưu tiên văn bản gốc. Câu hỏi chung ("cách tính lương hưu") cần luật và nghị định khung
/// trước văn bản cho một nhóm riêng có cùng tên điều; văn bản được nhiều văn bản khác hướng dẫn,
/// sửa đổi là văn bản khung. Mức nhẹ: văn bản khớp rõ hơn hẳn vẫn đứng trên.
fn he_so_goc(m: &DocMeta, t: TacDong) -> f32 {
    let loai = match m.loai.as_str() {
        "Luật" | "Bộ luật" | "Hiến pháp" | "Pháp lệnh" => 1.25,
        // Văn bản hợp nhất của Văn phòng Quốc hội là bản hợp nhất luật, pháp lệnh.
        "Văn bản hợp nhất" if m.so_ky_hieu.contains("VPQH") => 1.25,
        "Nghị định" => 1.12,
        "Văn bản hợp nhất" => 1.08,
        "Thông tư" | "Thông tư liên tịch" => 1.0,
        // Câu hỏi luật trong nước không để điều ước chen lên đầu; câu có tên điều ước vẫn khớp rõ hơn.
        crate::dieu_uoc::LOAI => 0.8,
        _ => 0.9,
    };
    // Luật đã hết hiệu lực thì văn bản quy định chi tiết nó phần lớn cũng không còn áp dụng, dù kho
    // chưa ghi nhận tình trạng: xếp sau văn bản hướng dẫn luật hiện hành.
    let het = if t.goc_het && m.tinh_trang != "het_hieu_luc" {
        0.7
    } else {
        1.0
    };
    loai * (1.0 + 0.03 * t.so.min(10) as f32) * het
}

fn nhac_dieu_uoc(q: &str) -> bool {
    let q = format!(
        " {} ",
        super::tu_dien::gap(q)
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    );
    [
        "cong uoc",
        "hiep dinh",
        "hiep uoc",
        "dieu uoc",
        "nghi dinh thu",
        "cptpp",
        "evfta",
        "rcep",
        "trips",
    ]
    .iter()
    .any(|k| q.contains(&format!(" {k} ")))
}

fn schema() -> (Schema, Fields) {
    let mut b = Schema::builder();
    let text = |tok: &str, stored: bool| {
        let o = TextOptions::default().set_indexing_options(
            TextFieldIndexing::default()
                .set_tokenizer(tok)
                .set_index_option(IndexRecordOption::WithFreqsAndPositions),
        );
        if stored {
            o.set_stored()
        } else {
            o
        }
    };
    let f = Fields {
        id: b.add_text_field("id", STRING | STORED),
        kind: b.add_text_field("kind", STRING | STORED),
        // Có chỉ mục (nguyên chuỗi) để tra thẳng một điều theo mã văn bản + neo (tìm theo nghĩa).
        anchor: b.add_text_field("anchor", STRING | STORED),
        title: b.add_text_field("title", STORED),
        heading: b.add_text_field("heading", text("vi", true)),
        heading_kd: b.add_text_field("heading_kd", text("vi_kd", false)),
        body: b.add_text_field("body", text("vi", true)),
        body_kd: b.add_text_field("body_kd", text("vi_kd", false)),
        vb: b.add_text_field("vb", text("vi", false)),
        vb_kd: b.add_text_field("vb_kd", text("vi_kd", false)),
        vbn: b.add_u64_field("vbn", FAST),
    };
    (b.build(), f)
}

fn register_tokenizers(index: &Index) {
    let vi = TextAnalyzer::builder(SimpleTokenizer::default())
        .filter(RemoveLongFilter::limit(40))
        .filter(LowerCaser)
        .build();
    let kd = TextAnalyzer::builder(SimpleTokenizer::default())
        .filter(RemoveLongFilter::limit(40))
        .filter(LowerCaser)
        .filter(AsciiFoldingFilter)
        .build();
    index.tokenizers().register("vi", vi);
    index.tokenizers().register("vi_kd", kd);
}

pub fn anchor_of(so: &str) -> String {
    format!("dieu-{so}")
}

fn fingerprint(data_root: &Path) -> Result<String> {
    let mut cat = fs::read(data_root.join("data/catalog.json"))
        .context("thiếu data/catalog.json (chạy luat build)")?;
    // Gói goi/ đổi (tải bản mới) thì cũng dựng lại chỉ mục.
    if let Ok(g) = fs::read(
        data_root
            .join(crate::build::GOI_DIR)
            .join("data/catalog.json"),
    ) {
        cat.extend_from_slice(&g);
    }
    Ok(format!(
        "{SCHEMA_VERSION}:{}",
        crate::store::sha256_hex(&cat)
    ))
}

/// Xóa nội dung bên trong `dir` nhưng giữ nguyên chính thư mục đó.
/// Dưới systemd (ProtectSystem=strict, ReadWritePaths=<dir>) tiến trình chỉ ghi được bên trong
/// `dir`, không xóa được chính nó. File fingerprint xóa trước tiên: bị ngắt giữa chừng thì lần
/// chạy sau vẫn thấy thiếu fingerprint và dựng lại.
fn clear_dir(dir: &Path, fp_path: &Path) -> Result<()> {
    match fs::remove_file(fp_path) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => {
            return Err(e).with_context(|| format!("xóa {}", fp_path.display()));
        }
    }
    for entry in fs::read_dir(dir).with_context(|| format!("đọc {}", dir.display()))? {
        let entry = entry?;
        // Nhật ký câu tìm không thuộc chỉ mục: giữ qua các lần dựng lại.
        // Kho vectơ tìm theo nghĩa tự theo dõi thay đổi bằng băm từng điều (`luat nhung`).
        if entry.file_name() == super::nhat_ky::THU_MUC
            || entry.file_name() == crate::nghia::THU_MUC
        {
            continue;
        }
        let path = entry.path();
        // file_type() không đi theo symlink: symlink tới thư mục chỉ gỡ link, không xóa đích.
        let r = if entry.file_type()?.is_dir() {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path)
        };
        r.with_context(|| format!("xóa {}", path.display()))?;
    }
    Ok(())
}

impl Search {
    /// Văn bản `id` có mục mang neo này (`dieu-5`) không.
    pub fn co_neo(&self, id: &str, neo: &str) -> bool {
        let tq = |fd: Field, v: &str| -> Box<dyn Query> {
            Box::new(TermQuery::new(
                Term::from_field_text(fd, v),
                IndexRecordOption::Basic,
            ))
        };
        let q = BooleanQuery::new(vec![
            (Occur::Must, tq(self.f.id, id)),
            (Occur::Must, tq(self.f.anchor, neo)),
        ]);
        let s = self.reader.searcher();
        s.search(&q, &tantivy::collector::Count)
            .is_ok_and(|n| n > 0)
    }

    /// Mở chỉ mục ở `index_dir`; dựng lại nếu dữ liệu hoặc schema đổi.
    /// `meta` theo đúng thứ tự danh mục: vị trí trong `meta` là số thứ tự văn bản trong chỉ mục.
    pub fn open_or_build(data_root: &Path, index_dir: &Path, meta: Vec<DocMeta>) -> Result<Self> {
        let fp = format!("{}:{}", fingerprint(data_root)?, meta_fp(&meta));
        let fp_path = index_dir.join("fingerprint");
        let fresh = fs::read_to_string(&fp_path)
            .map(|s| s == fp)
            .unwrap_or(false);
        let (schema, f) = schema();
        let index = if fresh {
            Index::open_in_dir(index_dir)?
        } else {
            if index_dir.exists() {
                clear_dir(index_dir, &fp_path)?;
            } else {
                fs::create_dir_all(index_dir)
                    .with_context(|| format!("tạo {}", index_dir.display()))?;
            }
            let index = Index::create_in_dir(index_dir, schema)?;
            register_tokenizers(&index);
            let tac_dong = Self::fill(&index, f, data_root, &meta)?;
            fs::write(
                index_dir.join(FILE_TAC_DONG),
                serde_json::to_vec(&tac_dong)?,
            )?;
            fs::write(&fp_path, &fp)?;
            index
        };
        register_tokenizers(&index);
        let reader = index
            .reader_builder()
            .reload_policy(ReloadPolicy::Manual)
            .try_into()?;
        let ho = gan_ho(&meta);
        let nam_of = meta.iter().map(DocMeta::nam).collect();
        // Thiếu file (chỉ mục dựng bởi bản cũ) thì coi như chưa có số liệu, không dừng máy chủ.
        let tac_dong: Vec<TacDong> = fs::read(index_dir.join(FILE_TAC_DONG))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let goc = meta
            .iter()
            .enumerate()
            .map(|(i, m)| he_so_goc(m, tac_dong.get(i).copied().unwrap_or_default()))
            .collect();
        let cq = meta
            .iter()
            .map(|m| super::co_quan::chuan(&m.co_quan))
            .collect();
        let them_dau = std::sync::Arc::new(std::sync::OnceLock::new());
        match super::them_dau::ThemDau::doc(&index_dir.join(super::them_dau::FILE)) {
            Ok(b) => {
                let _ = them_dau.set(b);
            }
            Err(_) => {
                let (dich, data_root, index_dir) = (
                    them_dau.clone(),
                    data_root.to_path_buf(),
                    index_dir.to_path_buf(),
                );
                let ids: Vec<String> = meta.iter().map(|m| m.id.clone()).collect();
                std::thread::spawn(move || {
                    match super::them_dau::ThemDau::mo_hoac_dung(&index_dir, ids.len(), |i| {
                        load_doc(&data_root, &ids[i]).map(|d| super::them_dau::van_cua(&d))
                    }) {
                        Ok(b) => {
                            let _ = dich.set(b);
                        }
                        Err(e) => {
                            eprintln!("Không dựng được bảng thêm dấu, tìm không dấu như cũ: {e:#}")
                        }
                    }
                });
            }
        }
        Ok(Search {
            index,
            reader,
            f,
            meta,
            nam_of,
            ho,
            goc,
            cq,
            nghia: None,
            them_dau,
        })
    }

    /// Bật tìm theo nghĩa với kho vectơ đã nạp và hàm nhúng câu hỏi. Trả số điều của kho thuộc
    /// văn bản đang có trong danh mục.
    pub fn bat_nghia(&mut self, kho: crate::nghia::Kho, nhung: NhungCauHoi) -> usize {
        let theo_id: HashMap<&str, u32> = self
            .meta
            .iter()
            .enumerate()
            .map(|(i, m)| (m.id.as_str(), i as u32))
            .collect();
        let vb: Vec<u32> = kho
            .muc
            .iter()
            .map(|m| theo_id.get(m.id.as_str()).copied().unwrap_or(u32::MAX))
            .collect();
        let n = vb.iter().filter(|&&v| v != u32::MAX).count();
        self.nghia = Some(Nghia {
            kho,
            nhung: std::sync::Arc::new(nhung),
            hoi: Default::default(),
            dang_nap_hoi: Default::default(),
            vb,
            dem: Default::default(),
            da_bao_loi: Default::default(),
            co_dich_vu: false,
        });
        n
    }

    /// Tính vectơ cho các câu hỏi gắn sẵn vào điều luật (`cau_hoi`). Gọi sau `bat_nghia`; chạy vài
    /// giây tới vài chục giây nên máy chủ gọi ở luồng nền: hàm này trả việc để chạy. Nhúng lỗi thì
    /// nghỉ `nghi` rồi thử lại, tối đa `HOI_THU_LAI` lần cho cả lượt.
    pub fn viec_cau_hoi(
        &self,
        ds: Vec<crate::cau_hoi::DieuHoi>,
        nghi: std::time::Duration,
    ) -> Option<impl FnOnce() -> Result<usize> + Send + 'static> {
        let ng = self.nghia.as_ref()?;
        let dong: HashMap<(&str, &str), usize> = ng
            .kho
            .muc
            .iter()
            .enumerate()
            .map(|(i, m)| ((m.id.as_str(), m.anchor.as_str()), i))
            .collect();
        // Điều chưa có vectơ hoặc văn bản không còn trong danh mục thì thôi.
        let ds: Vec<(usize, Vec<String>)> = ds
            .into_iter()
            .filter_map(|d| {
                let i = *dong.get(&(d.id.as_str(), anchor_of(&d.so).as_str()))?;
                (ng.vb[i] != u32::MAX).then_some((i, d.hoi))
            })
            .collect();
        let (nhung, hoi) = (ng.nhung.clone(), ng.hoi.clone());
        // Bật cờ ngay ở đây chứ không đợi luồng nền chạy; hạ khi việc xong, lỗi hoặc bị bỏ.
        let co = DangNap::bat(&ng.dang_nap_hoi);
        Some(move || {
            let _co = co;
            let mut kho = KhoHoi::default();
            // Dịch vụ nhúng có thể khởi động sau trang web hoặc lỗi chốc lát: nghỉ rồi làm tiếp.
            let mut con_thu = HOI_THU_LAI;
            for (dong, cau) in ds {
                for c in cau {
                    let v = loop {
                        match nhung(&c) {
                            Ok((v, _)) => break v,
                            Err(_) if con_thu > 0 => con_thu -= 1,
                            Err(e) => return Err(e),
                        }
                        std::thread::sleep(nghi);
                    };
                    kho.cau.push((kho.dieu.len(), c, v));
                }
                kho.dieu.push(dong);
            }
            let n = kho.cau.len();
            let _ = hoi.set(kho);
            Ok(n)
        })
    }

    /// Câu hỏi gắn sẵn còn đang tính vectơ: lượt chọn lúc này có thể thiếu điều đã gắn.
    pub fn dang_nap_hoi(&self) -> bool {
        self.nghia
            .as_ref()
            .is_some_and(|n| n.dang_nap_hoi.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// Ghi rằng máy chủ gọi dịch vụ embedding dùng chung (gọi sau `bat_nghia`). Khi đó câu hỏi
    /// nhúng tại chỗ được coi là đường dự phòng. Chỉ giữ cờ, không giữ địa chỉ: tên máy nội bộ
    /// không được lên trang.
    pub fn dat_co_dich_vu(&mut self) {
        if let Some(n) = self.nghia.as_mut() {
            n.co_dich_vu = true;
        }
    }
    /// Máy chủ có được cấu hình gọi dịch vụ embedding dùng chung không.
    pub fn co_dich_vu(&self) -> bool {
        self.nghia.as_ref().is_some_and(|n| n.co_dich_vu)
    }

    /// Có tìm theo nghĩa không, và kho có bao nhiêu điều.
    pub fn so_dieu_nghia(&self) -> Option<usize> {
        self.nghia.as_ref().map(|n| n.kho.len())
    }

    /// Nạp mọi văn bản vào chỉ mục. Trả số văn bản tác động tới từng văn bản (thứ tự danh mục).
    fn fill(index: &Index, f: Fields, data_root: &Path, meta: &[DocMeta]) -> Result<Vec<TacDong>> {
        use super::tu_dien::la_tinh;
        let het: std::collections::HashSet<&str> = meta
            .iter()
            .filter(|m| m.tinh_trang == "het_hieu_luc")
            .map(|m| m.id.as_str())
            .collect();
        let mut tac_dong = Vec::with_capacity(meta.len());
        // Một luồng, 50 MB, đọc từng văn bản một: chậm hơn chút nhưng giữ RAM thấp trên máy nhà.
        let mut w = index.writer_with_num_threads(1, 50_000_000)?;
        for (i, m) in meta.iter().enumerate() {
            let d = load_doc(data_root, &m.id)?;
            let d = &d;
            let goc: Vec<&crate::quan_he::QuanHe> =
                d.quan_he.iter().filter(|q| q.loai == "huong_dan").collect();
            tac_dong.push(TacDong {
                so: d.bi_tac_dong.len() as u32,
                goc_het: !goc.is_empty()
                    && goc
                        .iter()
                        .all(|q| q.id.as_deref().is_some_and(|id| het.contains(id))),
            });
            let so = la_tinh(&d.so_ky_hieu);
            let vbn = (i as u64) * 4;
            // Loại và trích yếu lấy từ danh mục (đã bù khi nguồn để trống).
            let ty = if m.trich_yeu.is_empty() {
                &d.trich_yeu
            } else {
                &m.trich_yeu
            };
            let ty = la_tinh(ty);
            let title = if so.is_empty() {
                format!("{}: {}", m.loai, ty)
            } else {
                format!("{} {}: {}", m.loai, so, ty)
            };
            let vb = format!("{} {} {} {}", m.loai, so, ty, d.co_quan);
            let intro: String = d
                .cau_truc
                .iter()
                .find(|n| n.kind != Kind::Dieu)
                .map(|n| {
                    n.noi_dung
                        .iter()
                        .take(6)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default();
            let intro = la_tinh(&intro).into_owned();
            w.add_document(doc!(
                f.id => d.id.clone(), f.kind => "vb", f.anchor => "", f.title => title.clone(),
                f.heading => title.clone(), f.heading_kd => title.clone(),
                f.body => intro.clone(), f.body_kd => intro,
                f.vb => vb.clone(), f.vb_kd => vb.clone(),
                f.vbn => vbn + MA_VB,
            ))?;
            // Tên chương, mục chứa điều đi cùng tên điều: Điều 38 "Điều kiện hưởng" nằm trong mục
            // "Trợ cấp thất nghiệp" thì tìm "điều kiện hưởng trợ cấp thất nghiệp" phải ra điều đó.
            let (mut chuong, mut muc) = (String::new(), String::new());
            for n in &d.cau_truc {
                match n.kind {
                    Kind::Phan | Kind::Chuong => {
                        chuong = la_tinh(&n.tieu_de).into_owned();
                        muc.clear();
                    }
                    Kind::Muc => muc = la_tinh(&n.tieu_de).into_owned(),
                    Kind::PhuLuc => {
                        chuong.clear();
                        muc.clear();
                    }
                    _ => {}
                }
                if n.kind != Kind::Dieu {
                    continue;
                }
                let body = la_tinh(&n.noi_dung.join("\n")).into_owned();
                let heading = la_tinh(&n.heading()).into_owned();
                // Ngữ cảnh nằm ở trường tên điều không dấu (không lưu, không hiện): tìm có dấu hay
                // không dấu đều khớp, và không lẫn vào tên văn bản.
                let ten_kd = if chuong.is_empty() && muc.is_empty() {
                    heading.clone()
                } else {
                    format!("{heading} {chuong} {muc}")
                };
                w.add_document(doc!(
                    f.id => d.id.clone(), f.kind => "dieu", f.anchor => anchor_of(&n.so), f.title => title.clone(),
                    f.heading => heading, f.heading_kd => ten_kd,
                    f.body => body.clone(), f.body_kd => body,
                    f.vb => vb.clone(), f.vb_kd => vb.clone(),
                    f.vbn => vbn + MA_DIEU,
                ))?;
            }
            // Nội dung ngoài các Điều: phụ lục, phần mở đầu (trừ 6 đoạn đã nạp ở mục "cả văn bản"),
            // nội dung nằm ngay dưới phần, chương, mục. Văn bản không chia điều tìm được nhờ phần này.
            let dau = d.cau_truc.iter().position(|n| n.kind != Kind::Dieu);
            for (j, n) in d.cau_truc.iter().enumerate() {
                if matches!(n.kind, Kind::Dieu | Kind::Cuoi) {
                    continue;
                }
                let bo = if Some(j) == dau { 6 } else { 0 };
                let dong = n.noi_dung.get(bo..).unwrap_or(&[]);
                let heading = la_tinh(&n.heading()).into_owned();
                for body in doan_cua_nut(dong) {
                    let body = la_tinh(&body).into_owned();
                    w.add_document(doc!(
                        f.id => d.id.clone(), f.kind => "doan", f.anchor => format!("m{j}"), f.title => title.clone(),
                        f.heading => heading.clone(), f.heading_kd => heading.clone(),
                        f.body => body.clone(), f.body_kd => body,
                        f.vb => vb.clone(), f.vb_kd => vb.clone(),
                        f.vbn => vbn + MA_DOAN,
                    ))?;
                }
            }
        }
        w.commit()?;
        w.wait_merging_threads()?;
        Ok(tac_dong)
    }

    /// Lĩnh vực của văn bản; "-" = chưa xếp.
    fn lv_of(&self, vb: usize) -> Vec<&str> {
        let l = &self.meta[vb].linh_vuc;
        if l.is_empty() {
            vec!["-"]
        } else {
            l.iter().map(String::as_str).collect()
        }
    }

    fn tt_of(&self, vb: usize) -> &str {
        let t = self.meta[vb].tinh_trang.as_str();
        if t.is_empty() {
            "-"
        } else {
            t
        }
    }

    fn cq_of(&self, vb: usize) -> Vec<&str> {
        let c = &self.cq[vb];
        if c.is_empty() {
            vec!["-"]
        } else {
            c.to_vec()
        }
    }

    /// Văn bản có qua từng nhóm lọc [loai, nam, lv, tt, cq] không.
    fn qua(&self, fl: &Filt, vb: usize) -> [bool; 5] {
        [
            fl.loai.is_empty() || fl.loai == self.meta[vb].loai,
            fl.nam.is_empty() || fl.nam == self.nam_of[vb],
            fl.lv.is_empty() || self.lv_of(vb).contains(&fl.lv),
            fl.tt.is_empty() || fl.tt == self.tt_of(vb),
            fl.cq.is_empty() || self.cq_of(vb).contains(&fl.cq),
        ]
    }

    /// Các điều gần nghĩa câu hỏi nhất cho "AI chọn": trong `n` điều đầu của kho vectơ, giữ điều
    /// qua bộ lọc của văn bản đang áp dụng (chưa hết hiệu lực, không phải chưa có hiệu lực). Trả (mã văn bản, neo của điều, hạng từ 0). Rỗng khi không
    /// tìm theo nghĩa được. `q` là câu đã thêm dấu. Điều ước quốc tế chỉ lấy khi người dùng lọc
    /// đúng loại đó: chúng viết gần giống nhau và sẽ lấn chỗ luật trong nước.
    pub fn dieu_gan(&self, q: &str, fl: &Filt, n: usize) -> Vec<(String, String, usize)> {
        let Some(ng) = self.nghia.as_ref().filter(|_| !fl.dung && !fl.td) else {
            return Vec::new();
        };
        let q = super::tu_dien::la_tinh(&q.nfc().collect::<String>()).into_owned();
        let Some((v, _)) = ng.vec_cau_hoi(q.trim()) else {
            return Vec::new();
        };
        let bo_qua = |vb: usize| {
            let m = &self.meta[vb];
            m.loai == DIEU_UOC && fl.loai != DIEU_UOC
        };
        // Lấy dư: điều ước, điều ngoài bộ lọc và văn bản không còn trong kho không chiếm hạng.
        // Điều hết hiệu lực vẫn chiếm hạng rồi mới bị bỏ (cách đã đo).
        ng.kho
            .gan(&v, n * 25)
            .into_iter()
            .map(|(dong, _)| (dong, ng.vb[dong] as usize))
            .filter(|&(_, vb)| {
                vb < self.meta.len() && !bo_qua(vb) && self.qua(fl, vb).iter().all(|&x| x)
            })
            .take(n)
            .enumerate()
            .filter(|&(_, (_, vb))| {
                let tt = self.meta[vb].tinh_trang.as_str();
                fl.tt == tt || !matches!(tt, "het_hieu_luc" | "chua_co_hieu_luc")
            })
            .map(|(hang, (dong, _))| {
                let m = &ng.kho.muc[dong];
                (m.id.clone(), m.anchor.clone(), hang)
            })
            .collect()
    }

    /// Như `dieu_hoi` nhưng không đòi đạt `HOI_SAN`: `HOI_RONG_SO` điều có câu gắn sẵn gần câu hỏi
    /// nhất. Chỉ để mô hình đọc kỹ xét thêm, không đổi thứ tự trên trang.
    pub fn dieu_hoi_rong(&self, q: &str, fl: &Filt) -> Vec<(String, String, String)> {
        let Some(ng) = self.nghia.as_ref().filter(|_| !fl.dung && !fl.td) else {
            return Vec::new();
        };
        let Some(hoi) = ng.hoi.get() else {
            return Vec::new();
        };
        let q = super::tu_dien::la_tinh(&q.nfc().collect::<String>()).into_owned();
        let Some((v, _)) = ng.vec_cau_hoi(q.trim()) else {
            return Vec::new();
        };
        hoi.gan(&v, HOI_RONG_SAN, HOI_RONG_SO * 2)
            .into_iter()
            .filter(|&(dong, _, _)| {
                let vb = ng.vb[dong] as usize;
                self.dang_ap_dung(vb) && self.qua(fl, vb).iter().all(|&x| x)
            })
            .take(HOI_RONG_SO)
            .map(|(dong, _, cau)| {
                let m = &ng.kho.muc[dong];
                (m.id.clone(), m.anchor.clone(), cau.to_string())
            })
            .collect()
    }

    /// Các điều có câu gắn sẵn giống câu hỏi `q`: (mã văn bản, neo, câu gắn sẵn), giống nhất trước.
    /// Chỉ trả điều của văn bản đang áp dụng và lọt bộ lọc.
    pub fn dieu_hoi(&self, q: &str, fl: &Filt) -> Vec<(String, String, String)> {
        let Some(ng) = self.nghia.as_ref().filter(|_| !fl.dung && !fl.td) else {
            return Vec::new();
        };
        let Some(hoi) = ng.hoi.get() else {
            return Vec::new();
        };
        let q = super::tu_dien::la_tinh(&q.nfc().collect::<String>()).into_owned();
        let Some((v, _)) = ng.vec_cau_hoi(q.trim()) else {
            return Vec::new();
        };
        hoi.khop(&v)
            .into_iter()
            .filter(|&(dong, _, _)| {
                let vb = ng.vb[dong] as usize;
                self.dang_ap_dung(vb) && self.qua(fl, vb).iter().all(|&x| x)
            })
            .map(|(dong, _, cau)| {
                let m = &ng.kho.muc[dong];
                (m.id.clone(), m.anchor.clone(), cau.to_string())
            })
            .collect()
    }

    /// Văn bản số `vb` không phải bản đã hết hoặc chưa có hiệu lực.
    fn dang_ap_dung(&self, vb: usize) -> bool {
        let tt = self.meta[vb].tinh_trang.as_str();
        !matches!(tt, "het_hieu_luc" | "chua_co_hieu_luc")
    }

    /// Tìm từng điều (giữ cho mã cũ và kiểm thử).
    pub fn search(
        &self,
        q: &str,
        loai: Option<&str>,
        nam: Option<&str>,
        offset: usize,
        limit: usize,
    ) -> Result<Results> {
        let fl = Filt {
            loai: loai.unwrap_or(""),
            nam: nam.unwrap_or(""),
            ..Filt::default()
        };
        self.search_ex(q, fl, offset, limit, false, Xem::Dieu)
    }

    /// `luat_truoc`: cộng điểm cho Luật, Bộ luật, Hiến pháp, Văn bản hợp nhất để chúng lên đầu
    /// trong các kết quả khớp ngang nhau (không loại kết quả nào, không đổi tổng số).
    pub fn search_ex(
        &self,
        q: &str,
        fl: Filt,
        offset: usize,
        limit: usize,
        luat_truoc: bool,
        xem: Xem,
    ) -> Result<Results> {
        let f = self.f;
        let q: String = super::tu_dien::la_tinh(&q.nfc().collect::<String>()).into_owned();
        let q = if fl.dung { q } else { bo_dau_cau(&q) };
        // Câu gõ toàn không dấu: thêm dấu theo thống kê của kho rồi tìm như câu có dấu (trường
        // không dấu vẫn khớp nên thêm sai một âm tiết không làm mất kết quả đúng).
        // Câu tiếng Anh, tiếng Nhật: không khớp từ được với văn bản tiếng Việt, chỉ so theo nghĩa.
        let tieng = if fl.dung || fl.td {
            None
        } else {
            super::ngon_ngu::nhan_ra(&q)
        };
        let them_dau = if fl.dung || tieng.is_some() {
            None
        } else {
            self.them_dau.get().and_then(|t| t.them(&q))
        };
        let q = them_dau.clone().unwrap_or(q);
        let mut qp = QueryParser::for_index(
            &self.index,
            if fl.td {
                vec![f.vb, f.vb_kd]
            } else {
                vec![f.heading, f.body, f.vb, f.heading_kd, f.body_kd, f.vb_kd]
            },
        );
        qp.set_conjunction_by_default();
        qp.set_field_boost(f.heading, 3.0);
        qp.set_field_boost(f.vb, 1.5);
        qp.set_field_boost(f.heading_kd, 1.5);
        qp.set_field_boost(f.body_kd, 0.5);
        qp.set_field_boost(f.vb_kd, 0.7);
        // Truy vấn thường (chỉ chữ, số): mở rộng cách nói đời thường, viết tắt theo từ điển, và bỏ
        // cụm hỏi ("cách", "như thế nào", "bao nhiêu") mà văn bản pháp luật không viết.
        // Câu tiếng Anh, tiếng Nhật chỉ so nghĩa, nên dấu nháy trong "someone else's" không tính là toán tử.
        let thuong = tieng.is_some() || q.chars().all(|c| c.is_alphanumeric() || c.is_whitespace());
        let pt = if thuong && !fl.dung {
            super::tu_dien::phan_tich(&q)
        } else {
            super::tu_dien::PhanTich {
                tu: q.split_whitespace().map(str::to_string).collect(),
                ..Default::default()
            }
        };
        let q_tim = if pt.phan.is_empty() {
            q.clone()
        } else {
            pt.phan.join(" ")
        };
        // Từ chỉ ý hỏi ("thủ tục", "điều kiện"): không bắt buộc, có thì cộng điểm.
        let qp_ten = QueryParser::for_index(&self.index, vec![f.heading, f.heading_kd]);
        let them_y = |bat_buoc: Box<dyn Query>| -> Box<dyn Query> {
            if pt.tuy.is_empty() {
                return bat_buoc;
            }
            let mut sub: Vec<(Occur, Box<dyn Query>)> = vec![(Occur::Must, bat_buoc)];
            for t in &pt.tuy {
                sub.push((Occur::Should, qp.parse_query_lenient(t).0));
                // Từ ý hỏi nằm ngay trong tên điều ("Điều kiện hưởng", "Mức lương hưu hằng tháng")
                // là dấu hiệu mạnh rằng điều đó trả lời câu hỏi.
                let (ten, _) = qp_ten.parse_query_lenient(&format!("\"{t}\""));
                sub.push((Occur::Should, Box::new(BoostQuery::new(ten, Y_HOI_TEN))));
            }
            Box::new(BooleanQuery::new(sub))
        };
        let mut main = them_y(qp.parse_query_lenient(&q_tim).0);
        // Gõ nhiều từ thường (chưa có ngoặc kép, toán tử): mục có các từ đứng liền nhau đúng thứ
        // tự được cộng điểm, để "luong co so" xếp "lương cơ sở" lên trên "so sánh ... lương".
        // Từng cặp từ liền nhau cũng được cộng điểm: từ tiếng Việt phần lớn ghép từ hai âm tiết, cặp
        // đứng liền ("lương hưu", "thử việc") cho biết đúng từ, không phải hai âm tiết rải rác.
        let tron = pt.tu.len() > 1 && pt.tu.len() <= 8 && thuong;
        let mut qp_phu = QueryParser::for_index(&self.index, vec![f.heading, f.heading_kd]);
        qp_phu.set_conjunction_by_default();
        let cham = |main: &dyn Query| -> Box<dyn Query> {
            if !tron {
                return main.box_clone();
            }
            let (cum, _) = qp.parse_query_lenient(&format!("\"{}\"", pt.tu.join(" ")));
            let mut sub: Vec<(Occur, Box<dyn Query>)> = vec![
                (Occur::Must, main.box_clone()),
                (Occur::Should, Box::new(BoostQuery::new(cum, 2.0))),
            ];
            if pt.tu.len() > 2 {
                for w in pt.tu.windows(2) {
                    let (cap, _) = qp.parse_query_lenient(&format!("\"{} {}\"", w[0], w[1]));
                    sub.push((Occur::Should, Box::new(BoostQuery::new(cap, 0.6))));
                }
            }
            // Mọi từ của câu hỏi (kể cả từ ý hỏi) nằm trong tên điều cùng tên chương, mục chứa nó:
            // điều đó nói đúng chủ đề được hỏi, dù nội dung điều khác nhắc các từ này nhiều hơn.
            let (phu, _) = qp_phu.parse_query_lenient(&pt.tu.join(" "));
            // Điểm cộng cố định: tên điều lặp một từ hai lần không được hơn tên điều nói gọn.
            // Tính theo số từ của câu, vì điểm khớp của các mục cũng lớn dần theo số từ.
            let phu = ConstScoreQuery::new(phu, PHU_TEN * pt.tu.len() as f32);
            sub.push((Occur::Should, Box::new(phu)));
            Box::new(BooleanQuery::new(sub))
        };
        let searcher = self.reader.searcher();
        let thu = MoiMuc {
            field: "vbn".into(),
        };
        // Chỉ tìm trong tên văn bản: mỗi văn bản một mục "cả văn bản".
        let tim = |q: &dyn Query| -> Result<Vec<(u64, Score, DocAddress)>> {
            let mut all = searcher.search(q, &thu)?;
            if fl.td {
                all.retain(|x| x.0 % 4 == MA_VB);
            }
            Ok(all)
        };
        let mut all = tim(&*cham(&*main))?;
        // Câu dài mà ít văn bản khớp đủ mọi từ: tìm lại, cho thiếu một phần (hai phần khi câu từ 7
        // phần). Văn bản viết "không quá 180 ngày", người hỏi gõ "tối đa": bắt đủ từ sẽ loại điều
        // đúng. Mục khớp đủ vẫn có điểm cao hơn nên đứng trên.
        let so_vb = |all: &[(u64, Score, DocAddress)]| {
            all.iter()
                .map(|x| x.0 / 4)
                .collect::<std::collections::HashSet<_>>()
                .len()
        };
        let mut noi = false;
        if pt.phan.len() >= 4 {
            let du = so_vb(&all);
            if du < NGUONG_NOI {
                let thieu = if pt.phan.len() >= 7 { 2 } else { 1 };
                let sub: Vec<(Occur, Box<dyn Query>)> = pt
                    .phan
                    .iter()
                    .map(|p| (Occur::Should, qp.parse_query_lenient(p).0))
                    .collect();
                let can = sub.len() - thieu;
                let long = them_y(Box::new(BooleanQuery::with_minimum_required_clauses(
                    sub, can,
                )));
                let all2 = tim(&*cham(&*long))?;
                if so_vb(&all2) > du {
                    all = all2;
                    main = long;
                    noi = true;
                }
            }
        }
        let (mo_rong, da_bo) = (pt.mo_rong.clone(), pt.da_bo.clone());
        let hoi = !pt.da_bo.is_empty() || !pt.tuy.is_empty();

        // Câu nêu đích danh điều ước ("công ước Berne") thì điều ước lên ngang luật trong nước.
        let hoi_dieu_uoc = nhac_dieu_uoc(&q);

        // Điểm từng mục sau khi cộng ưu tiên (luật trước, văn bản mới).
        let n_vb = self.meta.len();
        let diem = |vb: usize, s: Score| -> f32 {
            let m = &self.meta[vb];
            let mut s = s * he_so_moi(m.ngay_ban_hanh);
            // Văn bản đã hết hiệu lực xuống dưới văn bản đang áp dụng khớp ngang nhau.
            if m.tinh_trang == "het_hieu_luc" {
                s *= 0.6;
            } else if m.tinh_trang == "chua_co_hieu_luc" {
                // Chưa áp dụng được: đứng sau văn bản đang áp dụng khớp ngang nhau.
                s *= 0.85;
            }
            s *= self.goc[vb];
            if hoi_dieu_uoc && m.loai == crate::dieu_uoc::LOAI {
                s *= 1.7;
            }
            if luat_truoc && LOAI_LUAT.contains(&m.loai.as_str()) {
                s += 12.0;
            }
            s
        };

        let by_diem = |a: f32, b: f32| b.partial_cmp(&a).unwrap_or(std::cmp::Ordering::Equal);
        // Gom theo văn bản: điểm cao nhất, số điều khớp, các mục khớp nhất.
        struct Acc {
            best: f32,
            so_dieu: usize,
            so_doan: usize,
            /// (điểm, địa chỉ, mã loại mục)
            muc: Vec<(f32, DocAddress, u64)>,
        }
        let mut by_vb: HashMap<usize, Acc> = HashMap::new();
        for &(v, s, addr) in &all {
            let vb = (v / 4) as usize;
            if vb >= n_vb {
                continue;
            }
            let ma = v % 4;
            let d = diem(vb, s) * if ma == MA_DOAN { HE_SO_DOAN } else { 1.0 };
            let a = by_vb.entry(vb).or_insert(Acc {
                best: f32::MIN,
                so_dieu: 0,
                so_doan: 0,
                muc: Vec::new(),
            });
            a.best = a.best.max(d);
            a.so_dieu += (ma == MA_DIEU) as usize;
            a.so_doan += (ma == MA_DOAN) as usize;
            a.muc.push((d, addr, ma));
        }

        // Tìm theo nghĩa: câu hỏi thường, nhiều từ, xem gom theo văn bản, xếp theo độ khớp. Các
        // điều gần nghĩa nhất đưa thêm văn bản của chúng vào kết quả (dù không chứa từ đã gõ) và
        // góp hạng khi xếp. `nghia_vb`: văn bản → (hạng dòng, dòng kho), gần nhất trước.
        let mut nghia_vb: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
        // Điều có câu hỏi gắn sẵn giống câu đang hỏi: văn bản → (hạng, dòng kho).
        let mut hoi_vb: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
        let mut hoi_vb_so = 0;
        let nghia = self.nghia.as_ref().filter(|_| {
            xem == Xem::VanBan
                && thuong
                && !fl.dung
                && !fl.td
                && fl.sx.is_empty()
                && super::ngon_ngu::du_dai(&q)
        });
        let mut cach = match (&self.nghia, nghia) {
            (None, _) => CachTim::Tu,
            (Some(_), None) => CachTim::KhongAp,
            (Some(_), Some(_)) => CachTim::Lui,
        };
        if let Some(ng) = nghia {
            if let Some((v, c)) = ng.vec_cau_hoi(q.trim()) {
                cach = c;
                // Điều của văn bản đã hết hiệu lực hoặc ban hành lâu lùi xuống: độ giống nghĩa không
                // biết văn bản nào đang áp dụng, và nghị định cũ viết gần giống nghị định thay thế nó
                // (kho cũng chưa ghi nhận hết văn bản nào đã bị thay thế).
                let gan_nhat = ng.kho.gan(&v, NGHIA_DONG);
                // Điều kém điều gần nhất quá xa thì không coi là gần nghĩa (kho nhỏ, câu hỏi lạ).
                let dinh = gan_nhat.first().map_or(0.0, |x| x.1);
                // Câu tiếng Việt không khớp từ nào mà điều gần nhất cũng không đủ gần: chữ gõ bừa.
                let bua = tieng.is_none() && by_vb.is_empty() && dinh < NGHIA_SAN;
                let san = if bua { f32::MAX } else { dinh - NGHIA_KHOANG };
                let mut gan: Vec<(f32, usize, usize)> = gan_nhat
                    .into_iter()
                    .filter(|x| x.1 >= san)
                    .filter_map(|(dong, giong)| {
                        let vb = ng.vb[dong] as usize;
                        (vb < n_vb).then(|| {
                            let m = &self.meta[vb];
                            let phat = match m.tinh_trang.as_str() {
                                "het_hieu_luc" => NGHIA_PHAT_HET,
                                "chua_co_hieu_luc" => NGHIA_PHAT_CHUA,
                                _ => 0.0,
                            };
                            // Cùng thang với `he_so_moi`: 0 cho năm 2026 trở đi, 1 cho trước 2000.
                            // Luật, bộ luật dùng lâu dài (Bộ luật Dân sự 2015 vẫn là bản hiện hành);
                            // nghị định cũ phần lớn đã có nghị định khác thay, văn bản hợp nhất cũ
                            // đã có bản hợp nhất mới hơn.
                            let lau_dai = matches!(
                                m.loai.as_str(),
                                "Luật" | "Bộ luật" | "Hiến pháp" | "Pháp lệnh"
                            );
                            let cu = if lau_dai {
                                0.0
                            } else {
                                NGHIA_PHAT_CU * (1.3 - he_so_moi(m.ngay_ban_hanh)) / 0.3
                            };
                            (giong - phat - cu, dong, vb)
                        })
                    })
                    .collect();
                gan.sort_by(|a, b| by_diem(a.0, b.0).then(a.1.cmp(&b.1)));
                let mut ho_thay: Vec<u32> = Vec::new();
                for (hang, (_, dong, vb)) in gan.into_iter().enumerate() {
                    let h = self.ho[vb];
                    if !ho_thay.contains(&h) {
                        if ho_thay.len() >= NGHIA_HO {
                            continue;
                        }
                        ho_thay.push(h);
                    }
                    nghia_vb.entry(vb).or_default().push((hang, dong));
                }
                for (dong, _, _) in ng.hoi.get().map(|h| h.khop(&v)).unwrap_or_default() {
                    let vb = ng.vb[dong] as usize;
                    if self.dang_ap_dung(vb) {
                        hoi_vb.entry(vb).or_default().push((hoi_vb_so, dong));
                        hoi_vb_so += 1;
                    }
                }
                if tieng.is_some() && !nghia_vb.is_empty() {
                    by_vb.clear();
                    noi = false;
                }
                for &vb in nghia_vb.keys().chain(hoi_vb.keys()) {
                    by_vb.entry(vb).or_insert(Acc {
                        best: f32::MIN,
                        so_dieu: 0,
                        so_doan: 0,
                        muc: Vec::new(),
                    });
                }
            }
        }

        // Cột lọc: mỗi nhóm đếm văn bản theo từng giá trị, áp bộ lọc của các nhóm khác.
        let lv_of = |vb: usize| self.lv_of(vb);
        let tt_of = |vb: usize| self.tt_of(vb);
        let cq_of = |vb: usize| self.cq_of(vb);
        let qua = |vb: usize| self.qua(&fl, vb);
        let tru = |q: [bool; 5], i: usize| q.iter().enumerate().all(|(j, &x)| j == i || x);
        let mut dem: [HashMap<&str, usize>; 5] = Default::default();
        for &vb in by_vb.keys() {
            let q = qua(vb);
            let l = self.meta[vb].loai.as_str();
            if tru(q, 0) && !l.is_empty() {
                *dem[0].entry(l).or_default() += 1;
            }
            let y = self.nam_of[vb].as_str();
            if tru(q, 1) && !y.is_empty() {
                *dem[1].entry(y).or_default() += 1;
            }
            if tru(q, 2) {
                for v in lv_of(vb) {
                    *dem[2].entry(v).or_default() += 1;
                }
            }
            if tru(q, 3) {
                *dem[3].entry(tt_of(vb)).or_default() += 1;
            }
            if tru(q, 4) {
                for v in cq_of(vb) {
                    *dem[4].entry(v).or_default() += 1;
                }
            }
        }
        let vec_of = |m: &HashMap<&str, usize>| -> Vec<(String, usize)> {
            m.iter().map(|(k, v)| (k.to_string(), *v)).collect()
        };
        let mut loai_v = vec_of(&dem[0]);
        loai_v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut nam_v = vec_of(&dem[1]);
        nam_v.sort_by(|a, b| b.0.cmp(&a.0));
        let mut lv_v = vec_of(&dem[2]);
        lv_v.sort_by(|a, b| {
            (a.0 == "-")
                .cmp(&(b.0 == "-"))
                .then(b.1.cmp(&a.1))
                .then(a.0.cmp(&b.0))
        });
        let tt_v: Vec<(String, usize)> = TINH_TRANG
            .iter()
            .filter_map(|t| dem[3].get(t).map(|n| (t.to_string(), *n)))
            .collect();
        let mut cq_v = vec_of(&dem[4]);
        cq_v.sort_by(|a, b| {
            (a.0 == "-")
                .cmp(&(b.0 == "-"))
                .then(b.1.cmp(&a.1))
                .then(a.0.cmp(&b.0))
        });

        let keep = |vb: usize| qua(vb).iter().all(|&x| x);
        by_vb.retain(|&vb, _| keep(vb));
        nghia_vb.retain(|vb, _| by_vb.contains_key(vb));
        hoi_vb.retain(|vb, _| by_vb.contains_key(vb));
        let total = by_vb.len();
        let total_dieu: usize = by_vb.values().map(|a| a.so_dieu).sum();
        let gan_nghia = by_vb.values().filter(|a| a.muc.is_empty()).count();

        let nhieu_tu = pt.tu.len() > 1;
        let mut snip = SnippetGenerator::create(&searcher, &*main, f.body)?;
        snip.set_max_num_chars(240);
        let make_hit = |addr: DocAddress| -> Result<Hit> {
            let d: TantivyDocument = searcher.doc(addr)?;
            let s = |fl: Field| {
                d.get_first(fl)
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string()
            };
            let mut snippet_html = gop_to(&snip.snippet_from_doc(&d).to_html(), nhieu_tu);
            if snippet_html.trim().is_empty() {
                // Gõ không dấu: bộ tô sáng không khớp được trường có dấu, lấy đoạn đầu.
                let body = s(f.body);
                let cut: String = body.chars().take(240).collect();
                snippet_html = super::html::esc(&cut);
                if body.chars().count() > 240 {
                    snippet_html.push('…');
                }
            }
            Ok(Hit {
                id: s(f.id),
                kind: s(f.kind),
                anchor: s(f.anchor),
                title: s(f.title),
                heading: s(f.heading),
                snippet_html,
            })
        };
        let by_score = |a: f32, b: f32| b.partial_cmp(&a).unwrap_or(std::cmp::Ordering::Equal);
        // Sắp theo ngày ban hành khi người dùng chọn; mặc định (khớp nhất) coi mọi văn bản ngang nhau.
        let theo_ngay = |a: usize, b: usize| {
            let (x, y) = (self.meta[a].ngay_ban_hanh, self.meta[b].ngay_ban_hanh);
            match fl.sx {
                "moi" => y.cmp(&x),
                "cu" => x.is_none().cmp(&y.is_none()).then(x.cmp(&y)),
                _ => std::cmp::Ordering::Equal,
            }
        };

        if xem == Xem::Dieu {
            // Từng điều; mục "cả văn bản" chỉ giữ khi văn bản không có điều nào khớp.
            let mut flat: Vec<(f32, DocAddress, usize)> = by_vb
                .iter()
                .flat_map(|(&vb, a)| {
                    let co_muc = a.so_dieu + a.so_doan > 0;
                    a.muc
                        .iter()
                        .filter(move |m| m.2 != MA_VB || !co_muc)
                        .map(move |m| (m.0, m.1, vb))
                })
                .collect();
            let bo_yeu = if fl.sx.is_empty() {
                0
            } else {
                let dinh = flat.iter().map(|m| m.0).fold(f32::MIN, f32::max);
                let n = flat.len();
                flat.retain(|m| m.0 >= dinh * NGUONG_SAP_NGAY);
                n - flat.len()
            };
            flat.sort_by(|a, b| {
                theo_ngay(a.2, b.2)
                    .then(by_score(a.0, b.0))
                    .then(a.1.cmp(&b.1))
            });
            let so_muc = flat.len();
            let hits = flat
                .iter()
                .skip(offset)
                .take(limit)
                .map(|m| make_hit(m.1))
                .collect::<Result<Vec<_>>>()?;
            return Ok(Results {
                total,
                total_dieu,
                so_muc,
                bo_yeu,
                hits,
                nhom: Vec::new(),
                loai: loai_v,
                nam: nam_v,
                lv: lv_v,
                tt: tt_v,
                cq: cq_v,
                mo_rong,
                da_bo,
                them_dau: them_dau.clone(),
                tieng,
                noi,
                hoi,
                dieu_dau: None,
                so_do: None,
                ai: None,
                gan_nghia,
                cach,
            });
        }

        // Gom theo họ văn bản cùng tên.
        let mut ho_map: HashMap<u32, Vec<usize>> = HashMap::new();
        for &vb in by_vb.keys() {
            ho_map.entry(self.ho[vb]).or_default().push(vb);
        }
        let mut ho_list: Vec<(f32, Vec<usize>)> = ho_map
            .into_values()
            .map(|mut v| {
                // Bản đang áp dụng trước (khi xếp theo độ khớp), rồi mới trước; cùng ngày thì
                // điểm cao trước. Xếp theo ngày thì giữ đúng thứ tự ngày.
                let bac = |vb: usize| match self.meta[vb].tinh_trang.as_str() {
                    _ if !fl.sx.is_empty() => 0u8,
                    "chua_co_hieu_luc" => 1,
                    "het_hieu_luc" => 2,
                    _ => 0,
                };
                v.sort_by(|&a, &b| {
                    // Văn bản có điều gắn sẵn đúng câu hỏi đứng đầu họ.
                    let hoi = |vb: usize| !hoi_vb.contains_key(&vb);
                    hoi(a)
                        .cmp(&hoi(b))
                        .then(bac(a).cmp(&bac(b)))
                        .then(self.meta[b].ngay_ban_hanh.cmp(&self.meta[a].ngay_ban_hanh))
                        .then(by_score(by_vb[&a].best, by_vb[&b].best))
                        .then(a.cmp(&b))
                });
                let best = v.iter().map(|vb| by_vb[vb].best).fold(f32::MIN, f32::max);
                (best, v)
            })
            .collect();
        let bo_yeu = if fl.sx.is_empty() {
            0
        } else {
            let dinh = ho_list.iter().map(|h| h.0).fold(f32::MIN, f32::max);
            let n = ho_list.len();
            ho_list.retain(|h| h.0 >= dinh * NGUONG_SAP_NGAY);
            n - ho_list.len()
        };
        // Mỗi họ đã xếp mới trước: "mới nhất" so bản đầu, "cũ nhất" so bản cuối.
        ho_list.sort_by(|a, b| {
            let (x, y) = if fl.sx == "cu" {
                (a.1[a.1.len() - 1], b.1[b.1.len() - 1])
            } else {
                (a.1[0], b.1[0])
            };
            theo_ngay(x, y)
                .then(by_score(a.0, b.0))
                .then(a.1[0].cmp(&b.1[0]))
        });
        // Trộn hạng theo từ với hạng theo nghĩa (RRF): họ văn bản đứng cao ở cả hai danh sách lên
        // đầu; họ chỉ có ở một danh sách vẫn có mặt, xếp theo hạng của nó.
        // Văn bản của các họ mà tìm theo từ không đưa vào nhóm đầu: trong các văn bản này điều gần
        // nghĩa nhất đứng trước điều khớp từ. Họ đã đứng đầu theo từ thì giữ thứ tự điều theo từ
        // (bộ xếp theo từ đã hiểu câu hỏi), điều gần nghĩa chỉ lên đầu khi cũng khớp từ.
        let mut nghia_dan: std::collections::HashSet<usize> = std::collections::HashSet::new();
        if nghia.is_some() && !(nghia_vb.is_empty() && hoi_vb.is_empty()) {
            // `ho_list` đang xếp theo điểm khớp từ; họ chỉ gần nghĩa (điểm f32::MIN) nằm cuối.
            for (i, h) in ho_list.iter().enumerate() {
                if i >= NGHIA_TU_DAN || h.0 == f32::MIN {
                    nghia_dan.extend(h.1.iter().copied());
                }
            }
            let hang_dong = |h: &(f32, Vec<usize>)| {
                h.1.iter()
                    .filter_map(|vb| nghia_vb.get(vb).map(|d| d[0].0))
                    .min()
            };
            let mut theo_nghia: Vec<(usize, usize)> = ho_list
                .iter()
                .enumerate()
                .filter_map(|(i, h)| hang_dong(h).map(|r| (r, i)))
                .collect();
            theo_nghia.sort_unstable();
            let mut tron: Vec<f32> = ho_list
                .iter()
                .enumerate()
                .map(|(i, h)| {
                    if h.0 > f32::MIN {
                        1.0 / (NGHIA_K + i as f32 + 1.0)
                    } else {
                        0.0
                    }
                })
                .collect();
            for (r, &(_, i)) in theo_nghia.iter().enumerate() {
                tron[i] += NGHIA_TRONG_SO / (NGHIA_K + r as f32 + 1.0);
            }
            for (i, h) in ho_list.iter().enumerate() {
                let hang = h.1.iter().filter_map(|vb| hoi_vb.get(vb)).flatten();
                if let Some(r) = hang.map(|x| x.0).min() {
                    tron[i] += HOI_TRONG_SO / (NGHIA_K + r as f32 + 1.0);
                }
            }
            for (h, t) in ho_list.iter_mut().zip(tron) {
                h.0 = t;
            }
            ho_list.sort_by(|a, b| by_score(a.0, b.0).then(a.1[0].cmp(&b.1[0])));
        }
        let so_muc = ho_list.len();
        // Địa chỉ trong chỉ mục của một dòng kho vectơ (tra theo mã văn bản + neo của điều).
        let tra_dong = |ng: &Nghia, dong: usize| -> Result<Option<DocAddress>> {
            let m = &ng.kho.muc[dong];
            let tq = |fd: Field, v: &str| -> Box<dyn Query> {
                Box::new(TermQuery::new(
                    Term::from_field_text(fd, v),
                    IndexRecordOption::Basic,
                ))
            };
            let bq = BooleanQuery::new(vec![
                (Occur::Must, tq(f.id, &m.id)),
                (Occur::Must, tq(f.anchor, &m.anchor)),
            ]);
            Ok(searcher.search(&bq, &DocSetCollector)?.into_iter().min())
        };
        let vb_hit = |vb: usize, n_snip: usize| -> Result<VbHit> {
            let a = &by_vb[&vb];
            let gan = nghia.zip(nghia_vb.get(&vb));
            let mut muc: Vec<&(f32, DocAddress, u64)> = a.muc.iter().collect();
            // Điều và đoạn ngoài điều xếp theo điểm; mục "cả văn bản" chỉ dùng khi không có mục nào khác.
            if a.so_dieu + a.so_doan > 0 || gan.is_some() {
                muc.retain(|m| m.2 != MA_VB);
            }
            muc.sort_by(|x, y| by_score(x.0, y.0).then(x.1.cmp(&y.1)));
            let mut xep: Vec<DocAddress> = muc.iter().map(|m| m.1).collect();
            let dau_tu = xep.first().copied();
            let mut anchor_nghia = "";
            if let Some((ng, dn)) = gan {
                if n_snip == 0 {
                    // Bản cũ trong họ: chỉ cần neo, không tra chỉ mục.
                    if xep.is_empty() {
                        anchor_nghia = ng.kho.muc[dn[0].1].anchor.as_str();
                    }
                } else {
                    // Trong một văn bản cũng trộn hạng: điều vừa khớp từ vừa gần nghĩa lên đầu.
                    let mut tron: Vec<(f32, DocAddress)> = xep
                        .iter()
                        .enumerate()
                        .map(|(i, &addr)| (1.0 / (NGHIA_K + i as f32 + 1.0), addr))
                        .collect();
                    let nang = if nghia_dan.contains(&vb) {
                        NGHIA_TRONG_SO
                    } else {
                        1.0
                    };
                    for (j, &(_, dong)) in dn.iter().take(n_snip).enumerate() {
                        let Some(addr) = tra_dong(ng, dong)? else {
                            continue;
                        };
                        let s = nang / (NGHIA_K + j as f32 + 1.0);
                        match tron.iter_mut().find(|x| x.1 == addr) {
                            Some(x) => x.0 += s,
                            None => tron.push((s, addr)),
                        }
                    }
                    tron.sort_by(|x, y| by_score(x.0, y.0));
                    xep = tron.into_iter().map(|x| x.1).collect();
                }
            }
            // Điều có câu gắn sẵn giống câu đang hỏi đứng đầu văn bản.
            if let (Some(ng), Some(dn)) = (nghia.filter(|_| n_snip > 0), hoi_vb.get(&vb)) {
                for &(_, dong) in dn.iter().rev() {
                    if let Some(addr) = tra_dong(ng, dong)? {
                        xep.retain(|&x| x != addr);
                        xep.insert(0, addr);
                    }
                }
            }
            let hits = xep
                .iter()
                .take(n_snip)
                .map(|&addr| make_hit(addr))
                .collect::<Result<Vec<_>>>()?;
            let anchor = match (hits.first(), xep.first()) {
                (Some(h), _) => h.anchor.clone(),
                (None, Some(&addr)) => {
                    let d: TantivyDocument = searcher.doc(addr)?;
                    d.get_first(f.anchor)
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string()
                }
                (None, None) => anchor_nghia.to_string(),
            };
            Ok(VbHit {
                id: self.meta[vb].id.clone(),
                hits,
                so_dieu: a.so_dieu,
                so_doan: a.so_doan,
                anchor,
                nghia: a.muc.is_empty(),
                dieu_nghia: gan.is_some() && (xep.is_empty() || xep.first().copied() != dau_tu),
            })
        };
        let mut nhom = Vec::new();
        for (_, v) in ho_list.iter().skip(offset).take(limit) {
            let dau = vb_hit(v[0], 3)?;
            let ban_khac = v[1..]
                .iter()
                .take(12)
                .map(|&vb| vb_hit(vb, 0))
                .collect::<Result<Vec<_>>>()?;
            nhom.push(Nhom { dau, ban_khac });
        }
        Ok(Results {
            total,
            total_dieu,
            so_muc,
            bo_yeu,
            hits: Vec::new(),
            nhom,
            loai: loai_v,
            nam: nam_v,
            lv: lv_v,
            tt: tt_v,
            cq: cq_v,
            mo_rong,
            da_bo,
            them_dau: them_dau.clone(),
            tieng,
            noi,
            hoi,
            dieu_dau: None,
            so_do: None,
            ai: None,
            gan_nghia,
            cach,
        })
    }
}

/// Gộp các âm tiết được tô liền nhau thành một cụm (`<b>kiểm</b> <b>định</b>` → `<b>kiểm định</b>`).
/// Truy vấn nhiều từ: bỏ tô âm tiết đứng lẻ (chữ "xe", "cơ" rải khắp đoạn làm rối mắt), trừ khi
/// đoạn trích không còn cụm nào thì giữ nguyên.
pub fn gop_to(html: &str, nhieu_tu: bool) -> String {
    static RE_GOP: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    static RE_B: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let gop = RE_GOP
        .get_or_init(|| regex::Regex::new(r"</b>(\s+)<b>").unwrap())
        .replace_all(html, "$1")
        .into_owned();
    if !nhieu_tu {
        return gop;
    }
    let re_b = RE_B.get_or_init(|| regex::Regex::new(r"<b>([^<]*)</b>").unwrap());
    if !re_b
        .captures_iter(&gop)
        .any(|c| c[1].split_whitespace().count() > 1)
    {
        return gop;
    }
    re_b.replace_all(&gop, |c: &regex::Captures| {
        if c[1].split_whitespace().count() > 1 {
            c[0].to_string()
        } else {
            c[1].to_string()
        }
    })
    .into_owned()
}

/// Dấu vân tay của phần danh mục ảnh hưởng tới chỉ mục (thứ tự, loại, trích yếu).
fn meta_fp(meta: &[DocMeta]) -> String {
    let mut s = String::new();
    for m in meta {
        s.push_str(&m.id);
        s.push('\u{1f}');
        s.push_str(&m.loai);
        s.push('\u{1f}');
        s.push_str(&m.trich_yeu);
        s.push('\u{1e}');
    }
    crate::store::sha256_hex(s.as_bytes())[..16].to_string()
}

pub fn load_doc(data_root: &Path, id: &str) -> Result<VanBan> {
    let mut p = data_root.join("data/van-ban").join(format!("{id}.json"));
    if !p.exists() {
        p = data_root
            .join(crate::build::GOI_DIR)
            .join("data/van-ban")
            .join(format!("{id}.json"));
    }
    let bytes = fs::read(&p).with_context(|| format!("đọc {}", p.display()))?;
    Ok(serde_json::from_slice(&bytes)?)
}

pub fn default_index_dir(data_root: &Path) -> PathBuf {
    data_root.join(".index")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(loai: &str, ty: &str) -> DocMeta {
        DocMeta {
            loai: loai.into(),
            co_quan: "CHÍNH PHỦ".into(),
            trich_yeu: ty.into(),
            ..Default::default()
        }
    }

    #[test]
    fn khop_cau_gan_san() {
        // Vectơ hai chiều, câu đang hỏi là (1, 0): độ giống chính là số thứ nhất.
        let cau = |i: usize, s: f32| (i, format!("{i}:{s}"), vec![s, 0.0]);
        let kho = |cau: Vec<(usize, String, Vec<f32>)>| KhoHoi {
            dieu: (10..20).collect(),
            cau,
        };
        let v = [1.0, 0.0];
        assert!(kho(vec![cau(0, HOI_SAN - 0.01)]).khop(&v).is_empty());
        // Một điều lấy câu giống nhất; điều kém quá `HOI_KHOANG` thì bỏ.
        let k = kho(vec![
            cau(0, 0.94),
            cau(1, 0.99),
            cau(0, 0.98),
            cau(2, 0.99 - HOI_KHOANG - 0.005),
        ]);
        assert_eq!(k.khop(&v), [(11, 0.99, "1:0.99"), (10, 0.98, "0:0.98")]);
        let k = kho((0..6).map(|i| cau(i, 0.99)).collect());
        assert_eq!(k.khop(&v).len(), HOI_TOI_DA);
        assert!(KhoHoi::default().khop(&v).is_empty());
    }

    #[test]
    fn gan_cau_gan_san_khong_can_dat_nguong() {
        let cau = |i: usize, s: f32| (i, format!("{i}:{s}"), vec![s, 0.0]);
        let k = KhoHoi {
            dieu: (10..20).collect(),
            cau: vec![cau(0, 0.88), cau(1, 0.91), cau(0, 0.9), cau(2, 0.5)],
        };
        let v = [1.0, 0.0];
        // Dưới `HOI_SAN` vẫn lấy; mỗi điều một câu giống nhất; dưới sàn thì bỏ.
        assert!(k.khop(&v).is_empty());
        assert_eq!(
            k.gan(&v, 0.86, 5),
            [(11, 0.91, "1:0.91"), (10, 0.9, "0:0.9")]
        );
        assert_eq!(k.gan(&v, 0.86, 1).len(), 1);
    }

    #[test]
    fn dau_cau_trong_cau_hoi() {
        for (a, b) in [
            (
                "công ty nợ lương thì làm gì?",
                "công ty nợ lương thì làm gì",
            ),
            ("mức 1,5 triệu.", "mức 1,5 triệu"),
            ("tỷ lệ 61%", "tỷ lệ 61"),
            ("\"đất ở?\"", "\"đất ở?\""),
            ("168/2024/NĐ-CP", "168/2024/NĐ-CP"),
        ] {
            assert_eq!(bo_dau_cau(a).trim(), b);
        }
    }

    #[test]
    fn cau_goi_ten_van_ban() {
        let bhxh = "Luật Bảo hiểm xã hội";
        assert!(goi_ten("luật bảo hiểm xã hội", bhxh));
        assert!(goi_ten("Luật bảo hiểm xã hội mới nhất 2024", bhxh));
        assert!(goi_ten("luật đất đai", "Đất đai"));
        assert!(!goi_ten("mức đóng bảo hiểm xã hội", bhxh));
        assert!(!goi_ten("bảo hiểm xã hội", bhxh));
        assert!(!goi_ten("luật bảo hiểm", bhxh));
        assert!(!goi_ten("luật", bhxh));
    }

    #[test]
    fn to_theo_cum() {
        let h = "a <b>kiểm</b> <b>định</b> xe <b>xe</b> b";
        assert_eq!(gop_to(h, false), "a <b>kiểm định</b> xe <b>xe</b> b");
        assert_eq!(gop_to(h, true), "a <b>kiểm định</b> xe xe b");
        // Không có cụm nào: giữ các âm tiết lẻ.
        assert_eq!(
            gop_to("<b>xe</b> và <b>cơ</b>", true),
            "<b>xe</b> và <b>cơ</b>"
        );
    }

    #[test]
    fn gom_ho_van_ban() {
        let meta = vec![
            m("Nghị định", "Quy định mức lương cơ sở đối với cán bộ, công chức, viên chức và lực lượng vũ trang."),
            m("Nghị định", "quy định mức lương cơ sở đối với cán bộ, công chức, viên chức và lực lượng vũ trang"),
            m("Nghị định", "Quy định mức lương cơ sở và chế độ tiền thưởng đối với cán bộ, công chức, viên chức và lực lượng vũ trang"),
            m("Nghị định", "Quy định chi tiết một số điều của Luật Bảo hiểm xã hội"),
            m("Nghị định", "Quy định chi tiết một số điều của Luật Bảo hiểm y tế"),
            m("Thông tư", "Quy định mức lương cơ sở đối với cán bộ, công chức, viên chức và lực lượng vũ trang"),
            m("Nghị định", "Sửa đổi, bổ sung một số điều của Nghị định về lương cơ sở"),
            m("Nghị định", "Sửa đổi, bổ sung một số điều của Nghị định về lương cơ sở"),
            m("Luật", "Luật Đất đai"),
            m("Luật", "Luật Đất đai."),
            m("Luật", "Luật Đầu tư"),
            m("Luật", "Luật sửa đổi, bổ sung một số điều của Luật Đất đai"),
            m("Luật", "Luật sửa đổi, bổ sung một số điều của Luật Đất đai"),
        ];
        let ho = gan_ho(&meta);
        assert_eq!(ho[0], ho[1]);
        assert_eq!(ho[0], ho[2], "thêm vài từ ở giữa vẫn cùng chủ đề");
        assert_ne!(ho[3], ho[4], "khác tên luật là khác văn bản");
        assert_ne!(ho[0], ho[5], "khác loại không gom");
        assert_ne!(ho[6], ho[7], "văn bản sửa đổi không gom");
        assert_eq!(
            ho[8], ho[9],
            "luật cùng tên là các lần ban hành của một luật"
        );
        assert_ne!(ho[8], ho[10]);
        assert_ne!(ho[11], ho[12], "luật sửa đổi không gom");
    }
}
