//! Đọc văn bản sửa đổi thành danh sách lệnh ("Sửa đổi, bổ sung khoản 3 Điều 40 như sau: ...",
//! "Bãi bỏ điểm d khoản 1 Điều 80", "Thay thế cụm từ ... bằng ... tại ...") rồi áp lần lượt vào các
//! điều của văn bản gốc để biết chữ cũ và chữ mới.
//!
//! Lệnh nào không đọc được hoặc không tìm thấy chỗ để áp thì giữ lại kèm lý do, không bỏ qua lặng lẽ:
//! người đọc phải biết chỗ nào máy chưa ghép được.

use crate::build::VanBan;
use crate::structure::{Kind, Node};
use regex::Regex;
use std::sync::OnceLock;

macro_rules! re {
    ($s:expr) => {{
        static R: OnceLock<Regex> = OnceLock::new();
        // OnceLock chỉ dựng một lần, kể cả khi gọi trong vòng lặp.
        #[allow(clippy::regex_creation_in_loops)]
        let r = R.get_or_init(|| Regex::new($s).expect("biểu thức chính quy viết sẵn"));
        r
    }};
}

/// Bỏ dấu thanh, dấu mũ và đổi về chữ thường, mỗi ký tự ra đúng một ký tự; giữ "đ" vì điểm d và
/// điểm đ là hai chỗ khác nhau. Nhờ vậy chữ OCR sai dấu ("bỗ sung", "sửa đôi") vẫn khớp.
pub fn gap(s: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    s.chars()
        .map(|c| {
            let c = c.to_lowercase().next().unwrap_or(c);
            if c == 'đ' || c.is_ascii() {
                c
            } else {
                std::iter::once(c).nfd().next().unwrap_or(c)
            }
        })
        .collect()
}

/// Phần nào của đơn vị bị tác động.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phan {
    #[default]
    CaDonVi,
    /// Chỉ tên của điều.
    Ten,
    /// Đoạn mở đầu, đứng trước điểm hoặc khoản đầu tiên.
    MoDau,
}

/// Chỗ bị tác động trong văn bản gốc. Chuỗi rỗng = không nêu cấp đó.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ViTri {
    pub dieu: String,
    pub khoan: String,
    pub diem: String,
    pub phan: Phan,
}

impl ViTri {
    /// "điểm d khoản 1 Điều 80".
    pub fn nhan(&self) -> String {
        let mut v: Vec<String> = Vec::new();
        match self.phan {
            Phan::Ten => v.push("tên".into()),
            Phan::MoDau => v.push("đoạn mở đầu".into()),
            Phan::CaDonVi => {}
        }
        if !self.diem.is_empty() {
            v.push(format!("điểm {}", self.diem));
        }
        if !self.khoan.is_empty() {
            v.push(format!("khoản {}", self.khoan));
        }
        if !self.dieu.is_empty() {
            v.push(format!("Điều {}", self.dieu));
        }
        v.join(" ")
    }

    /// Bậc của đơn vị: 1 điều, 2 khoản, 3 điểm, 0 chưa nêu.
    fn bac(&self) -> u8 {
        if !self.diem.is_empty() {
            3
        } else if !self.khoan.is_empty() {
            2
        } else {
            u8::from(!self.dieu.is_empty())
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Viec {
    /// Thay nội dung đơn vị bằng nội dung mới.
    Sua,
    /// Thêm đơn vị mới, đứng sau `Lenh::canh` nếu có nêu.
    Them,
    BaiBo,
    ThayCum {
        cu: String,
        moi: String,
    },
    BoCum {
        cu: String,
    },
    ThemCum {
        them: String,
        canh: String,
        truoc: bool,
    },
    /// Thêm chữ vào cuối đơn vị.
    ThemCuoi {
        them: String,
    },
}

/// Một lệnh sửa đổi tác động tới một chỗ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lenh {
    /// Câu lệnh nguyên văn trong văn bản sửa đổi.
    pub cau: String,
    /// Điều của văn bản sửa đổi chứa câu lệnh.
    pub o_dieu: String,
    pub viec: Viec,
    pub vi_tri: ViTri,
    /// Đơn vị đứng cạnh chỗ thêm: (vị trí, true = thêm vào trước nó).
    pub canh: Option<(ViTri, bool)>,
    pub moi: Vec<String>,
    /// Lý do không áp được, biết ngay từ lúc đọc.
    pub loi: Option<&'static str>,
}

/// Các lệnh cùng sửa một văn bản gốc.
#[derive(Debug, Clone)]
pub struct Nhom {
    /// Mã văn bản gốc, theo hàm tra do nơi gọi đưa vào.
    pub dich: String,
    pub lenh: Vec<Lenh>,
}

const LOI_KHONG_HO_TRO: &str =
    "câu lệnh sửa phần mà máy chưa đọc được (tên chương, đoạn giữa khoản...)";
/// Áp vào cả khoản, cả điều chứa nó sẽ xóa nhầm phần còn lại.
const LOI_MOT_PHAN: &str = "câu lệnh chỉ sửa một đoạn trong khoản, điểm, máy chưa tách được";
/// Phụ lục, biểu mẫu không chia điều nên không đặt cạnh nhau được; đếm riêng, không tính là lỗi ghép.
pub const LOI_PHU_LUC: &str = "câu lệnh sửa phụ lục hoặc biểu mẫu, xem ở văn bản sửa đổi";
const LOI_THIEU_DIEU: &str = "không đọc được câu lệnh sửa điều nào";
const LOI_THIEU_CHU: &str = "không thấy nội dung mới đi kèm câu lệnh";
const LOI_NHIEU_LUAT: &str = "câu lệnh sửa nhiều văn bản cùng lúc, máy chưa tách được";
const LOI_TACH: &str = "không tách được nội dung mới cho từng khoản, điểm";

// ---------------------------------------------------------------- Đọc câu lệnh

fn la_mo_nhay(c: char) -> bool {
    matches!(c, '“' | '"' | '”' | '«' | '„')
}

fn la_dong_nhay(c: char) -> bool {
    matches!(c, '”' | '"' | '“' | '»')
}

/// Dòng kết thúc bằng dấu đóng ngoặc kép (có thể kèm dấu câu): hết nội dung trích.
fn het_trich(l: &str) -> bool {
    l.trim_end_matches(|c: char| c.is_whitespace() || matches!(c, '.' | ';' | ',' | ':'))
        .ends_with(la_dong_nhay)
}

/// Các chuỗi trong ngoặc kép và câu đã che phần trong ngoặc (giữ nguyên số ký tự).
fn che_nhay(s: &str) -> (String, Vec<(usize, String)>) {
    let mut che = String::with_capacity(s.len());
    let mut ds = Vec::new();
    let mut trong: Option<(usize, String)> = None;
    for (i, c) in s.chars().enumerate() {
        match trong.as_mut() {
            Some(t) if la_dong_nhay(c) => {
                che.push('\u{1}');
                ds.push(std::mem::take(t));
                trong = None;
            }
            Some(t) => {
                che.push('\u{1}');
                t.1.push(c);
            }
            None if la_mo_nhay(c) => {
                che.push('\u{1}');
                trong = Some((i, String::new()));
            }
            None => che.push(c),
        }
    }
    (che, ds)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dong {
    Sua,
    Them,
    BaiBo,
    Thay,
    BoCum,
}

#[derive(Debug, Clone, PartialEq)]
enum Tu {
    Dong(Dong),
    /// "vào sau" / "vào trước".
    Canh(bool),
    /// (bậc, các nhãn)
    DonVi(u8, Vec<String>),
    Ten,
    MoDau,
    KhongHoTro,
    /// Một phần nhỏ hơn điểm, khoản ("đoạn cuối", "gạch đầu dòng thứ hai", "tiết c", "điểm 3"):
    /// các đơn vị trong câu chỉ là chỗ chứa nó, không được thay cả đơn vị.
    MotPhan,
    PhuLuc,
}

const CHU_DIEM: &str = "abcdđeghiklmnopqrstuvxy";

/// "1, 2 và 4" / "từ 1 đến 4" → từng nhãn.
fn tach_nhan(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut den = false;
    for w in s.split(|c: char| c.is_whitespace() || c == ',') {
        match w {
            "" | "va" | "khoan" | "điem" | "điêu" | "đieu" => {}
            "đen" => den = true,
            _ => {
                if den {
                    if let (Some(Ok(a)), Ok(b)) =
                        (out.last().map(|x| x.parse::<u32>()), w.parse::<u32>())
                    {
                        out.extend((a + 1..b.min(a + 60)).map(|n| n.to_string()));
                    } else if let (Some(a), Some(b)) = (
                        out.last().and_then(|x| CHU_DIEM.find(x.as_str())),
                        CHU_DIEM.find(w),
                    ) {
                        out.extend(
                            CHU_DIEM
                                .char_indices()
                                .filter(|(i, _)| *i > a && *i < b)
                                .map(|(_, c)| c.to_string()),
                        );
                    }
                    den = false;
                }
                out.push(w.to_string());
            }
        }
    }
    out
}

/// Số hay bị OCR đọc nhầm ngay sau chữ "khoản", "Điều": "khoản l", "Điều 4l", "Điều §". Giữ nguyên
/// số byte để vị trí trong câu không lệch ("§" dài hai byte nên thêm dấu cách ở sau).
fn sua_so_ocr(g: &str) -> String {
    re!(r"\b(khoan|[dđ]i?eu)( +)([\dil§]{1,4})(\W|$)")
        .replace_all(g, |c: &regex::Captures| {
            let so = c[3].replace(['i', 'l'], "1");
            let n = so.matches('§').count();
            format!(
                "{}{}{}{}{}",
                &c[1],
                &c[2],
                so.replace('§', "8"),
                " ".repeat(n),
                &c[4]
            )
        })
        .into_owned()
}

/// Tách câu lệnh (đã gập dấu, đã che ngoặc kép) thành các từ có nghĩa: (từ, đầu, cuối).
fn tach_tu(g: &str) -> Vec<(Tu, usize, usize)> {
    let r = re!(concat!(
        r"(?P<sua>\bs[uư]a\s*[dđ][oô]i(?:\s*,?\s*bo+\s*sung)?)",
        r"|(?P<them>\bbo+\s*sung\b)",
        r"|(?P<bocum>\b(?:bai\s+)?bo+\s+(?:mot\s+so\s+|cac\s+)?(?:cum\s+)?tu\b)",
        r"|(?P<baibo>\bbai\s*bo+\b)",
        r"|(?P<thay>\bthay(?:\s+the)?\b)",
        r"|(?P<ten>\bten\s+(?:goi\s+)?(?:cua\s+)?(?:[dđ]i?eu))",
        r"|(?P<phuluc>\bphu\s+luc\b|\bbieu\s+mau\b|\bmau\s+(?:so|[dđ]on|to\s+khai|bieu|ke\s+khai|[a-z]*\d)|\bdanh\s+muc\s+[a-z]\b)",
        r"|(?P<khac>\bten\s+(?:chuong|muc|phan|goi)|\bthu\s+tu\b|\b(?:chuong|muc)\s+[ivxl\d]+\b)",
        r"|(?P<motphan>\b[dđ]oan\s+(?:thu\s+(?:hai|ba|tu|nam)|cuoi|vao\s+cuoi|hai|ba|[2-9])|\bmot\s+[dđ]oan\b|\bgach\s+[dđ]au\s+dong\b|\btiet\s+(?:thu\s+)?[a-zđ\d]\b|\b[dđ]iem\s+\d+[a-z]?\b)",
        r"|(?P<tenkhoan>\bten\s+(?:khoan|[dđ]iem)\b)",
        r"|(?P<modau>\b(?:[dđ]oan|phan)\s+(?:mo\s+[dđ]au|[dđ]au|thu\s+nhat|dan|1\b)|\b(?:cau|loi)\s+dan\b)",
        r"|(?P<canh>\b(?:vao\s+)?(?:lien\s+|ngay\s+)?(?:sau|truoc)\s+(?:cac\s+)?(?:[dđ]ieu|khoan|[dđ]iem)\b)",
        r"|(?P<dieu>\b[dđ]i?eu\s+(?:tu\s+)?\d+[a-zđ]?\d?\b(?:(?:\s*,\s*|\s+va\s+|\s+đen\s+)\d+[a-zđ]?\d?\b)*)",
        r"|(?P<khoan>\bkhoan\s+(?:tu\s+)?\d+[a-zđ]?\d?\b(?:(?:\s*,\s*|\s+va\s+|\s+đen\s+)\d+[a-zđ]?\d?\b)*)",
        r"|(?P<diem>\b[dđ]iem\s+(?:tu\s+)?[a-zđ]\d?\b(?:(?:\s*,\s*|\s+va\s+|\s+đen\s+)[a-zđ]\d?\b)*)",
    ));
    // "điểm (m)": bỏ ngoặc quanh nhãn, giữ nguyên độ dài chuỗi.
    let g = &re!(r"\((\w{1,2})\)")
        .replace_all(&sua_so_ocr(g), " $1 ")
        .into_owned();
    let mut out = Vec::new();
    let mut tu = 0;
    while let Some(c) = r.captures_at(g, tu) {
        let m = c.get(0).expect("nhóm 0 luôn có");
        let mut het = m.end();
        let co = |n: &str| c.name(n).is_some();
        let nhan = || {
            let s = m.as_str();
            tach_nhan(
                s.split_once(char::is_whitespace)
                    .map_or("", |x| x.1)
                    .trim_start_matches("tu "),
            )
        };
        let t = if co("sua") {
            Tu::Dong(Dong::Sua)
        } else if co("them") {
            Tu::Dong(Dong::Them)
        } else if co("bocum") {
            Tu::Dong(Dong::BoCum)
        } else if co("baibo") {
            Tu::Dong(Dong::BaiBo)
        } else if co("thay") {
            Tu::Dong(Dong::Thay)
        } else if co("ten") {
            // Chữ "Điều" đọc lại ở lượt sau để lấy số.
            het = m.start() + 3;
            Tu::Ten
        } else if co("phuluc") {
            Tu::PhuLuc
        } else if co("khac") {
            Tu::KhongHoTro
        } else if co("motphan") {
            Tu::MotPhan
        } else if co("tenkhoan") {
            // "Tên khoản 2": dòng đầu của khoản, các dòng dưới giữ nguyên.
            het = m.start() + 3;
            Tu::MoDau
        } else if co("modau") {
            Tu::MoDau
        } else if co("canh") {
            let s = m.as_str();
            let k = ["sau", "truoc"]
                .iter()
                .find_map(|k| s.find(k).map(|i| i + k.len()))
                .unwrap_or(s.len());
            het = m.start() + k;
            Tu::Canh(s[..k].ends_with("truoc"))
        } else if co("dieu") {
            Tu::DonVi(1, nhan())
        } else if co("khoan") {
            Tu::DonVi(2, nhan())
        } else {
            Tu::DonVi(3, nhan())
        };
        out.push((t, m.start(), het));
        tu = het;
    }
    out
}

/// Một chỗ được nhắc trong câu lệnh, kèm động từ và vai của nó.
#[derive(Debug, Clone)]
struct Cho {
    dong: Option<Dong>,
    vi_tri: ViTri,
    /// Some = đây là mốc "vào sau / vào trước" của các chỗ đứng trước nó.
    moc: Option<bool>,
    ve: usize,
    /// Câu chỉ nói tới một phần của đơn vị này ("đoạn 2 khoản 1 Điều 27").
    mot_phan: bool,
}

/// Hiểu các chỗ trong câu: "điểm a khoản 1, khoản 2 Điều 5" là điểm a khoản 1 Điều 5 và khoản 2
/// Điều 5. Đơn vị bậc cao bổ nghĩa cho mọi đơn vị bậc thấp đứng trước mà chưa có bậc đó.
fn cac_cho(g: &str, tus: &[(Tu, usize, usize)]) -> (Vec<Cho>, Option<&'static str>) {
    let mut ds: Vec<Cho> = Vec::new();
    let mut dong = None;
    let mut canh: Option<bool> = None;
    let mut phan = Phan::CaDonVi;
    let mut phan_het = 0;
    let mut ve = 0;
    let mut khong_ho_tro = None;
    let mut mot_phan = false;
    for (t, dau, het) in tus {
        match t {
            Tu::Dong(d) => {
                dong = Some(*d);
                canh = None;
                ve += 1;
            }
            Tu::Canh(truoc) => canh = Some(*truoc),
            Tu::PhuLuc => khong_ho_tro = Some(LOI_PHU_LUC),
            Tu::KhongHoTro => khong_ho_tro = khong_ho_tro.or(Some(LOI_KHONG_HO_TRO)),
            Tu::MotPhan => mot_phan = true,
            Tu::Ten | Tu::MoDau => {
                phan = if *t == Tu::Ten {
                    Phan::Ten
                } else {
                    Phan::MoDau
                };
                phan_het = *het;
                // Chỗ này chờ đơn vị đứng sau (hoặc phạm vi của dòng cha) cho biết là của điều nào.
                ds.push(Cho {
                    dong,
                    vi_tri: ViTri {
                        phan,
                        ..ViTri::default()
                    },
                    moc: None,
                    ve,
                    mot_phan: false,
                });
            }
            Tu::DonVi(bac, nhan) => {
                let sat = phan != Phan::CaDonVi
                    && g.get(phan_het..*dau)
                        .is_some_and(|x| matches!(x.trim(), "" | "cua"));
                phan = Phan::CaDonVi;
                let thieu = |c: &Cho| match bac {
                    1 => c.vi_tri.dieu.is_empty(),
                    2 => {
                        c.vi_tri.dieu.is_empty()
                            && c.vi_tri.khoan.is_empty()
                            && c.vi_tri.phan != Phan::Ten
                            && (c.vi_tri.bac() == 3 || (c.vi_tri.bac() == 0 && sat))
                    }
                    _ => {
                        sat && c.vi_tri.bac() == 0
                            && c.vi_tri.dieu.is_empty()
                            && c.vi_tri.phan == Phan::MoDau
                    }
                };
                let cho: Vec<usize> = (0..ds.len()).filter(|&i| thieu(&ds[i])).collect();
                let dat = |v: &mut ViTri, n: &String| match bac {
                    1 => v.dieu.clone_from(n),
                    2 => v.khoan.clone_from(n),
                    _ => v.diem.clone_from(n),
                };
                if cho.is_empty() || canh.is_some() {
                    for n in nhan {
                        let mut v = ViTri::default();
                        dat(&mut v, n);
                        ds.push(Cho {
                            dong,
                            vi_tri: v,
                            moc: canh,
                            ve,
                            mot_phan,
                        });
                    }
                    canh = None;
                } else {
                    // Nhiều nhãn cùng bổ nghĩa ("điểm a các khoản 1, 2"): nhân ra từng cặp.
                    let mut them = Vec::new();
                    for &i in &cho {
                        ds[i].mot_phan |= mot_phan;
                        for n in nhan.iter().skip(1) {
                            let mut c = ds[i].clone();
                            dat(&mut c.vi_tri, n);
                            them.push(c);
                        }
                        if let Some(n) = nhan.first() {
                            dat(&mut ds[i].vi_tri, n);
                        }
                    }
                    ds.extend(them);
                }
                mot_phan = false;
            }
        }
    }
    if mot_phan {
        // Không có đơn vị nào đứng sau: "Điều 9 bổ sung thêm một đoạn vào cuối như sau:".
        ds.iter_mut().for_each(|c| c.mot_phan = true);
        khong_ho_tro = khong_ho_tro.or(Some(LOI_MOT_PHAN));
    } else if ds.iter().any(|c| c.mot_phan) {
        // "Điều 4 được sửa đổi đoạn cuối khoản 3": điều đứng trước động từ chỉ là nơi chứa.
        ds.iter_mut()
            .filter(|c| c.dong.is_none())
            .for_each(|c| c.mot_phan = true);
    }
    (ds, khong_ho_tro)
}

/// Phạm vi mở bởi dòng cha: "1. Sửa đổi, bổ sung một số khoản của Điều 12 như sau:".
#[derive(Debug, Clone, Default)]
struct PhamVi {
    dieu: String,
    khoan: String,
    dong: Option<Dong>,
    /// Dòng cha nói về một phụ lục: khoản, điểm ở dòng con là của phụ lục đó.
    phu_luc: bool,
    /// Phần đầu của câu "Thay thế cụm từ ... bằng cụm từ ... tại:", các chỗ liệt kê ở dòng con.
    cum: String,
}

/// Điều và khoản chung của mọi chỗ nhắc trong dòng cha. Các chỗ khác điều (hoặc khác khoản) thì để
/// trống cấp đó, không đoán.
fn pham_vi_chung(cho: &[Cho]) -> (String, String) {
    // "Sửa đổi khoản 1; bổ sung điểm k vào sau điểm i khoản 2 Điều 6": tên điều đi với mốc.
    let mut dieu: Vec<&str> = cho
        .iter()
        .map(|c| c.vi_tri.dieu.as_str())
        .filter(|d| !d.is_empty())
        .collect();
    dieu.dedup();
    let mut khoan: Vec<&str> = cho
        .iter()
        .filter(|c| c.moc.is_none())
        .map(|c| c.vi_tri.khoan.as_str())
        .collect();
    khoan.dedup();
    let mot = |v: &[&str]| match v {
        [x] => x.to_string(),
        _ => String::new(),
    };
    if dieu.len() > 1 {
        return Default::default();
    }
    (mot(&dieu), mot(&khoan))
}

fn dien_pham_vi(v: &mut ViTri, pv: &PhamVi) {
    if v.dieu.is_empty() {
        v.dieu.clone_from(&pv.dieu);
        if v.khoan.is_empty() && (v.bac() == 3 || v.phan == Phan::MoDau) {
            v.khoan.clone_from(&pv.khoan);
        }
    }
}

/// Nhãn đầu dòng của văn bản sửa đổi: (bậc 1 "12." | 2 "a)" | 0 không có, phần còn lại).
fn dau_dong(l: &str) -> (u8, &str) {
    let r = re!(r"^\s*(?:((?:\d|§){1,3}[a-zđ]?)\s?[.,]\s?|([a-zđ]{1,2}\d?)\s?\)\s?|[-–+]\s)");
    let c = r.captures(l).or_else(|| {
        // Nguồn mất dấu chấm sau số thứ tự: "3 Sửa đổi, bổ sung một số khoản của Điều 4".
        re!(r"^\s*(\d{1,2})\s+(?:(?:Sửa đổi|Bổ sung|Bãi bỏ|Thay thế)\b.*)").captures(l)
    });
    match c {
        Some(c) if c.get(0).is_some_and(|m| m.end() == l.len()) && c.get(1).is_some() => {
            // Mẫu thứ hai lấy cả dòng để kiểm chữ đứng sau số: phần còn lại bắt đầu ngay sau số.
            let het = c.get(1).map_or(0, |m| m.end());
            (1, l[het..].trim_start_matches(['.', ',', ' ']))
        }
        Some(c) => (
            if c.get(1).is_some() { 1 } else { 2 },
            &l[c.get(0).map_or(0, |m| m.end())..],
        ),
        None => (0, l),
    }
}

fn mo_dau_lenh(g: &str) -> bool {
    re!(r"^(?:s[uư]a\s*[dđ]oi|bo+\s*sung|bai\s*bo+|thay\s+(?:the|cum|tu)|bo+\s+(?:mot|cac|cum|tu))\b")
        .is_match(g.trim_start())
        // Cách viết trước năm 2013: "Khoản 2 Điều 8 được sửa đổi, bổ sung như sau:".
        || re!(r"^(?:cac\s+|ten\s+)?(?:khoan|[dđ]iem|[dđ]ieu)\s+\S+[^\x01]*\s[dđ]uoc\s+(?:s[uư]a|bo\s*sung|bai\s*bo|thay)[^\x01]*\bsau\s*:?\s*$")
            .is_match(g.trim())
}

/// Dòng con "a) ..." là một lệnh có nội dung mới đi kèm.
fn goc_lenh_con(l: &str) -> bool {
    let g = gap(&che_nhay(l).0);
    mo_dau_lenh(&g) || g.trim_end().ends_with("nhu sau:")
}

/// Câu chắc chắn là lệnh, dùng để biết nội dung trích trước đó đã hết dù thiếu dấu đóng ngoặc.
fn lenh_ro(l: &str) -> bool {
    let (b, con) = dau_dong(l);
    if b == 0 {
        return false;
    }
    let g = gap(&che_nhay(con).0);
    mo_dau_lenh(&g)
        && (g.trim_end().trim_end_matches([' ', '.']).ends_with("sau:")
            || re!(r"^(?:bai|thay|bo)\b.*\b(?:khoan|[dđ]iem|[dđ]ieu)\s+\S+[.;]?\s*$").is_match(&g))
}

/// Một câu lệnh có thể gồm nhiều vế cách bằng ";", mỗi vế một động từ.
fn tach_ve(cau: &str) -> Vec<String> {
    let che: Vec<char> = che_nhay(cau).0.chars().collect();
    let goc: Vec<char> = cau.chars().collect();
    let mut out = Vec::new();
    let mut dau = 0;
    for i in 0..che.len() {
        if che[i] == ';' {
            let sau: String = che[i + 1..].iter().collect();
            if mo_dau_lenh(&gap(&sau)) {
                out.push(goc[dau..i].iter().collect());
                dau = i + 1;
            }
        }
    }
    out.push(goc[dau..].iter().collect());
    out
}

/// Đọc một câu lệnh đã tách khỏi nhãn đầu dòng. `trich`: nội dung trong ngoặc kép đi sau câu.
fn doc_cau(cau: &str, trich: &[String], pv: &PhamVi, o_dieu: &str, out: &mut Vec<Lenh>) {
    // Nguồn có chỗ dính chữ: "bổ sungĐiều 24".
    let cau = &re!(r"(\p{Ll})(Điều|Khoản|Điểm)\b").replace_all(cau, "$1 $2");
    let ve = if trich.is_empty() {
        tach_ve(cau)
    } else {
        vec![cau.to_string()]
    };
    for v in ve {
        let v = v.trim();
        let tu = out.len();
        doc_ve(bo_lich_su(v).trim(), trich, pv, o_dieu, out);
        for l in &mut out[tu..] {
            l.cau = v.to_string();
        }
    }
}

fn doc_ve(cau: &str, trich: &[String], pv: &PhamVi, o_dieu: &str, out: &mut Vec<Lenh>) {
    let (che, nhay) = che_nhay(cau);
    let g = gap(&che);
    // "Điều 15 được sửa đổi điểm d khoản 1 và bổ sung điểm đ khoản 2 như sau:": điều đứng trước.
    if let Some(c) = re!(concat!(
        r"^\s*([dđ]i?eu\s+\d+[a-zđ]?)\s+[dđ]uoc\s+",
        r"((?:s[uư]a\s*[dđ]oi|bo\s*sung|bai\s*bo)[,\s]+(?:bo\s*sung\s+)?(?:them\s+)?(?:cac\s+)?(?:khoan|[dđ]iem)\s)"
    ))
    .captures(&g)
    {
        let (dieu, con) = (&c[1], c.get(2).map_or(0, |m| m.start()));
        let pv = PhamVi {
            dieu: dieu.rsplit(' ').next().unwrap_or_default().to_string(),
            ..PhamVi::default()
        };
        let con: String = cau.chars().skip(g[..con].chars().count()).collect();
        return doc_ve(&con, trich, &pv, o_dieu, out);
    }
    let tus = tach_tu(&g);
    let (cho, khong_ho_tro) = cac_cho(&g, &tus);
    let dong_dau = tus.iter().find_map(|t| match t.0 {
        Tu::Dong(d) => Some(d),
        _ => None,
    });
    let moi = |viec: Viec, vi_tri: ViTri| Lenh {
        cau: cau.to_string(),
        o_dieu: o_dieu.to_string(),
        viec,
        vi_tri,
        canh: None,
        moi: Vec::new(),
        loi: None,
    };
    let dong_dau = dong_dau.or(pv.dong);
    let trong_phu_luc = khong_ho_tro == Some(LOI_PHU_LUC)
        && !tus.iter().any(|t| matches!(t.0, Tu::DonVi(1, _)))
        || pv.phu_luc;
    let pv = if trong_phu_luc {
        &PhamVi::default()
    } else {
        pv
    };
    // Lệnh theo cụm từ: cụm nằm trong ngoặc kép ngay ở câu lệnh.
    if !nhay.is_empty() && trich.is_empty() {
        doc_cum(cau, &g, &nhay, pv, o_dieu, dong_dau, out);
        return;
    }

    let tu_dau = out.len();
    let co_mot_phan = cho.iter().any(|c| c.mot_phan);
    for (i, c) in cho.iter().enumerate() {
        if c.moc.is_some() {
            continue;
        }
        let mut v = c.vi_tri.clone();
        dien_pham_vi(&mut v, pv);
        let viec = match c.dong.or(dong_dau) {
            Some(Dong::Them) => Viec::Them,
            Some(Dong::BaiBo | Dong::BoCum) => Viec::BaiBo,
            _ => Viec::Sua,
        };
        let mut l = moi(viec, v);
        l.canh = cho[i + 1..]
            .iter()
            .find(|m| m.ve == c.ve && m.moc.is_some())
            .map(|m| {
                let mut v = m.vi_tri.clone();
                dien_pham_vi(&mut v, pv);
                (v, m.moc == Some(true))
            });
        // Nội dung mới trích chung cho cả câu: không biết phần nào của chỗ nào.
        if c.mot_phan || co_mot_phan && !trich.is_empty() {
            l.loi = Some(LOI_MOT_PHAN);
        } else if l.vi_tri.dieu.is_empty() {
            l.loi = Some(if trong_phu_luc {
                LOI_PHU_LUC
            } else {
                LOI_THIEU_DIEU
            });
        }
        out.push(l);
    }
    if khong_ho_tro.is_some()
        && khong_ho_tro != Some(LOI_MOT_PHAN)
        && !trong_phu_luc
        && out.len() > tu_dau
        && dong_dau != Some(Dong::Them)
    {
        // Câu còn sửa cả tên chương, phụ lục...: ghi lại phần chưa đọc được bên cạnh phần đã đọc.
        let mut l = moi(Viec::Sua, ViTri::default());
        l.loi = khong_ho_tro;
        out.push(l);
    }
    if out.len() == tu_dau {
        // Dòng con không nhắc đơn vị nào ("a) Sửa đổi như sau:") hoặc sửa chương, phụ lục.
        let mut l = moi(
            Viec::Sua,
            ViTri {
                dieu: pv.dieu.clone(),
                khoan: pv.khoan.clone(),
                ..ViTri::default()
            },
        );
        if khong_ho_tro.is_some() || l.vi_tri.dieu.is_empty() {
            l.loi = khong_ho_tro.or(Some(LOI_KHONG_HO_TRO));
        }
        out.push(l);
    }
    chia_trich(&mut out[tu_dau..], trich);
}

/// Đọc lệnh theo cụm từ. Một câu có thể gồm nhiều cặp "cụm từ ... tại ..." cách nhau bằng dấu ";"
/// nên phải ghép từng cụm với đúng các chỗ đứng sau nó.
fn doc_cum(
    cau: &str,
    g: &str,
    nhay: &[(usize, String)],
    pv: &PhamVi,
    o_dieu: &str,
    dong_dau: Option<Dong>,
    out: &mut Vec<Lenh>,
) {
    let moi = |viec: Viec, vi_tri: ViTri| Lenh {
        cau: cau.to_string(),
        o_dieu: o_dieu.to_string(),
        viec,
        vi_tri,
        canh: None,
        moi: Vec::new(),
        loi: None,
    };
    // Vị trí ký tự → vị trí byte trong câu đã gập dấu.
    let vt: Vec<usize> = g.char_indices().map(|x| x.0).chain([g.len()]).collect();
    // Đoạn chữ thường nằm trước mỗi cụm trong ngoặc kép, và đoạn cuối câu.
    let mut khuc: Vec<(&str, Option<&str>)> = Vec::new();
    let mut tu = 0;
    for (i, q) in nhay {
        let het = (i + q.chars().count() + 2).min(vt.len() - 1);
        khuc.push((&g[vt[tu]..vt[*i]], Some(q.trim())));
        tu = het;
    }
    khuc.push((&g[vt[tu]..], None));

    /// Cụm đã đọc, chờ biết nằm ở đâu.
    struct Cum {
        viec: Option<Viec>,
        cu: String,
        cho: Vec<ViTri>,
        /// Chữ cần thêm, chưa biết thêm vào đâu.
        them: bool,
    }
    let mut cum: Vec<Cum> = Vec::new();
    let mut dong = dong_dau;
    let mut hong = false;
    let mut khac = None;
    for (truoc, q) in khuc {
        let tus = tach_tu(truoc);
        let dong_truoc = dong;
        if let Some(d) = tus.iter().rev().find_map(|t| match t.0 {
            Tu::Dong(d) => Some(d),
            _ => None,
        }) {
            dong = Some(d);
        }
        let (cho, k) = cac_cho(truoc, &tus);
        // Đổi cụm từ ở "đoạn 2 khoản 1": tìm cụm trong cả khoản vẫn đúng chỗ.
        let k = k.filter(|k| *k != LOI_MOT_PHAN);
        if !re!(r"\b(?:vao|cua|thuoc|trong)\s+(?:chuong|muc)").is_match(truoc) {
            khac = khac.or(k);
        }
        if let Some(x) = cum.last_mut().filter(|x| x.them && x.viec.is_none()) {
            if re!(r"^\s*(?:va\s+)?(?:vao\s+)?(?:phan\s+)?cuoi\b").is_match(truoc) {
                x.viec = Some(Viec::ThemCuoi { them: x.cu.clone() });
            }
        }
        // "Bãi bỏ khoản 5 Điều 5; cụm từ ... tại ...; Điều 63": các chỗ không đi sau chữ "tại" là
        // bãi bỏ cả đơn vị.
        let mut p_tai = cum.is_empty();
        for c in cho.iter().filter(|c| c.moc.is_none()) {
            let mut v = c.vi_tri.clone();
            dien_pham_vi(&mut v, pv);
            if p_tai {
                let d = c.dong.or(dong_truoc);
                if d == Some(Dong::BaiBo) {
                    out.push(moi(Viec::BaiBo, v));
                } else {
                    // "Tại khoản 1 Điều 5, thay cụm từ ...": chỗ đứng trước cụm.
                    cum.push(Cum {
                        viec: None,
                        cu: String::new(),
                        cho: vec![v],
                        them: false,
                    });
                    p_tai = false;
                }
                continue;
            }
            if let Some(i) = cum.iter().rposition(|x| !x.cu.is_empty()) {
                // Mọi cụm liền nhau chưa có chỗ cùng nhận các chỗ này.
                let mut a = i;
                while a > 0
                    && cum[a - 1].cho.len() < cum[i].cho.len() + 1
                    && cum[a - 1].cho == cum[i].cho
                    && !cum[a - 1].cu.is_empty()
                {
                    a -= 1;
                }
                for x in &mut cum[a..=i] {
                    x.cho.push(v.clone());
                }
            }
        }
        let Some(q) = q else { break };
        let bang = re!(r"\b(?:bang|thanh)\b[^;]*$|\bnhu\s+sau\s*:?\s*$").is_match(truoc)
            && cum.iter().any(|x| !x.cu.is_empty());
        match dong {
            Some(Dong::Thay | Dong::Sua) if bang => {
                if truoc.contains("lan luot") {
                    hong = true;
                }
                for x in cum
                    .iter_mut()
                    .filter(|x| x.viec.is_none() && !x.cu.is_empty())
                {
                    x.viec = Some(Viec::ThayCum {
                        cu: x.cu.clone(),
                        moi: q.to_string(),
                    });
                }
            }
            Some(Dong::Them) => {
                let truoc_no = re!(r"\btruoc\b[^;]*$").is_match(truoc);
                let canh = re!(r"\b(?:sau|truoc)\b[^;]*$").is_match(truoc);
                match cum
                    .last_mut()
                    .filter(|x| canh && x.viec.is_none() && !x.cu.is_empty())
                {
                    Some(x) => {
                        x.viec = Some(Viec::ThemCum {
                            them: x.cu.clone(),
                            canh: q.to_string(),
                            truoc: truoc_no,
                        });
                    }
                    None => cum.push(Cum {
                        viec: None,
                        cu: q.to_string(),
                        cho: Vec::new(),
                        them: true,
                    }),
                }
            }
            Some(Dong::BoCum | Dong::BaiBo) => cum.push(Cum {
                viec: Some(Viec::BoCum { cu: q.to_string() }),
                cu: q.to_string(),
                cho: Vec::new(),
                them: false,
            }),
            _ => cum.push(Cum {
                viec: None,
                cu: q.to_string(),
                cho: Vec::new(),
                them: false,
            }),
        }
    }
    // Chỗ nêu trước cụm ("Tại khoản 1 Điều 5, thay ...") dùng cho các cụm không có chỗ riêng.
    let dau: Vec<ViTri> = cum
        .iter()
        .filter(|x| x.cu.is_empty())
        .flat_map(|x| x.cho.clone())
        .collect();
    for x in cum.into_iter().filter(|x| !x.cu.is_empty()) {
        let cho = if !x.cho.is_empty() {
            x.cho
        } else if !dau.is_empty() {
            dau.clone()
        } else {
            vec![ViTri {
                dieu: pv.dieu.clone(),
                khoan: pv.khoan.clone(),
                ..ViTri::default()
            }]
        };
        for v in cho {
            let mut l = match &x.viec {
                Some(w) if !hong => moi(w.clone(), v),
                _ => {
                    let mut l = moi(Viec::Sua, v);
                    l.loi = Some(LOI_KHONG_HO_TRO);
                    l
                }
            };
            if l.vi_tri.dieu.is_empty() {
                // "Thay cụm từ A bằng B tại toàn bộ Nghị định số ...": áp cho mọi điều có cụm đó.
                l.loi = match khac {
                    Some(LOI_PHU_LUC) => continue,
                    None if toan_van(g) && l.vi_tri == ViTri::default() && l.loi.is_none() => None,
                    _ => Some(LOI_THIEU_DIEU),
                };
            }
            out.push(l);
        }
    }
    if khac.is_some() {
        let mut l = moi(Viec::Sua, ViTri::default());
        l.loi = khac;
        out.push(l);
    }
}

/// Câu đổi cụm từ không nêu chỗ nào, hoặc nói rõ là toàn bộ văn bản.
fn toan_van(g: &str) -> bool {
    re!(r"\b(?:toan\s+(?:bo|van|nghi)|(?:tai|trong|cua)\s+(?:cac\s+[dđ]ieu\s+(?:khoan\s+)?cua\s+)?nghi\s+[dđ]inh)\b")
        .is_match(g)
        || !re!(r"\b(?:tai|trong|cua|vao)\b").is_match(g)
}

/// Bỏ dấu ngoặc kép bọc ngoài nội dung trích.
fn bo_nhay(trich: &[String]) -> Vec<String> {
    let mut v: Vec<String> = trich.to_vec();
    if let Some(d) = v.first_mut() {
        if let Some(c) = d.trim_start().chars().next().filter(|c| la_mo_nhay(*c)) {
            *d = d.trim_start()[c.len_utf8()..].trim_start().to_string();
        }
    }
    if let Some(d) = v.last_mut() {
        if het_trich(d) {
            let t = d.trim_end_matches(|c: char| {
                c.is_whitespace() || matches!(c, '.' | ';' | ',' | ':')
            });
            if let Some(c) = t.chars().last() {
                *d = t[..t.len() - c.len_utf8()].trim_end().to_string();
            }
        }
    }
    v.retain(|l| !l.trim().is_empty());
    v
}

/// Chia nội dung trích cho từng đơn vị được sửa hoặc thêm, theo nhãn đầu dòng.
fn chia_trich(ds: &mut [Lenh], trich: &[String]) {
    let can: Vec<usize> = (0..ds.len())
        .filter(|&i| matches!(ds[i].viec, Viec::Sua | Viec::Them) && ds[i].loi.is_none())
        .collect();
    if can.is_empty() {
        return;
    }
    let nd = bo_nhay(trich);
    if nd.is_empty() {
        for i in can {
            ds[i].loi = Some(LOI_THIEU_CHU);
        }
        return;
    }
    if let [i] = can[..] {
        let v = &mut ds[i].vi_tri;
        // OCR hay đọc "điểm đ" thành "điểm d" ở câu lệnh; nhãn trong nội dung trích đáng tin hơn.
        if v.diem == "d" && nhan_dong(&nd[0]) == Nhan::Diem("đ".into()) {
            v.diem = "đ".into();
        }
        ds[i].moi = nd;
        return;
    }
    let khop = |v: &ViTri, l: &str| {
        let l = l.trim_start_matches(|c: char| la_mo_nhay(c) || c.is_whitespace());
        match v.bac() {
            _ if v.phan == Phan::Ten => dieu_dong(l).is_some(),
            _ if v.phan == Phan::MoDau && v.bac() == 1 => true,
            3 => nhan_dong(l) == Nhan::Diem(v.diem.clone()),
            2 => nhan_dong(l) == Nhan::Khoan(v.khoan.clone()),
            _ => dieu_dong(l).is_some_and(|(so, _)| so == v.dieu),
        }
    };
    // Dòng mở ngoặc kép là chỗ bắt đầu chắc chắn; "d)" nằm giữa một khoản khác thì không.
    let mo = |k: usize| k == 0 || nd[k].trim_start().starts_with(la_mo_nhay);
    let mut dau: Vec<Option<usize>> = Vec::new();
    let mut tu = 0;
    for &i in &can {
        let v = &ds[i].vi_tri;
        let con: Vec<usize> = (0..nd.len())
            .filter(|k| !dau.contains(&Some(*k)) && khop(v, &nd[*k]))
            .collect();
        let p = con
            .iter()
            .find(|k| **k >= tu && mo(**k))
            .or_else(|| con.iter().find(|k| **k >= tu))
            .or_else(|| con.first())
            .copied();
        if let Some(p) = p {
            tu = p + 1;
        }
        dau.push(p);
    }
    // "Sửa đổi điểm b khoản 1 Điều 16, điểm b khoản 1 Điều 18 như sau: “b) ...”": một nội dung dùng
    // chung cho mọi chỗ có cùng nhãn.
    let nhan = |i: usize| {
        let v = &ds[i].vi_tri;
        match v.bac() {
            3 => Nhan::Diem(v.diem.clone()),
            2 => Nhan::Khoan(v.khoan.clone()),
            _ => Nhan::Khong,
        }
    };
    let chung = nhan(can[0]);
    if chung != Nhan::Khong
        && can
            .iter()
            .all(|&i| nhan(i) == chung && ds[i].viec == Viec::Sua)
        && dau[1..].iter().all(Option::is_none)
        && dau[0] == Some(0)
    {
        for i in can {
            ds[i].moi.clone_from(&nd);
        }
        return;
    }
    for (k, &i) in can.iter().enumerate() {
        match dau[k] {
            None => ds[i].loi = Some(LOI_TACH),
            Some(a) => {
                let b = dau.iter().flatten().filter(|x| **x > a).min().copied();
                ds[i].moi = bo_nhay(&nd[a..b.unwrap_or(nd.len())]);
            }
        }
    }
}

/// "Điều 49. Bắt buộc chữa bệnh" → ("49", "Bắt buộc chữa bệnh").
fn dieu_dong(l: &str) -> Option<(String, String)> {
    let g = gap(l);
    let c = re!(r"^\s*[dđ]i?eu\s+(\d+\s?[a-zđ]?\d?)\s*[.:]?\s*").captures(&g)?;
    let so = c[1].replace(' ', "");
    let het = g[..c.get(0)?.end()].chars().count();
    let ten: String = l.chars().skip(het).collect();
    Some((so, ten.trim().to_string()))
}

/// Dòng của văn bản sửa đổi: các điều nối liền nhau, đánh dấu điều chứa nó.
struct DieuSua<'a> {
    so: &'a str,
    ten: &'a str,
    dong: Vec<String>,
    /// Văn bản gốc nêu ở tên chương, mục chứa điều này. Some(None): có nêu mà kho không có.
    chuong: Option<Option<String>>,
}

/// Bản scan ngắt câu lệnh giữa chừng ("tại khoản 7 Điều 6, khoản 2" / "Điều 7."): nối lại. Chỉ nối
/// câu lệnh, không đụng tới nội dung trích.
/// Dòng lệnh của bản scan xấu: bỏ rác trước số thứ tự ("| 2. Sửa đổi..."), "Điều .9" thành "Điều 9",
/// và tách nội dung mới nằm chung dòng ("... như sau: - "Điều 19. ..."). Dòng khác giữ nguyên.
fn sach_ocr(l: &str) -> Vec<String> {
    let g = gap(l);
    let Some(m) =
        re!(r"^[^\p{L}\d§\x22“”]{0,6}(?:_\s*)?(\d{1,3}[.,]\s+(?:sua|bo\s+sung|bai|thay)\b)")
            .captures(&g)
            .and_then(|c| c.get(1))
    else {
        // `_ "Điều 9. Phân loại tội phạm`: rác đứng trước ngoặc mở của một điều.
        let r = re!(r"^[\s_.~|-]+([\x22“]\s*Điều \d)");
        return vec![r.replace(l, "$1").into_owned()];
    };
    // `gap` giữ nguyên số ký tự, không giữ số byte.
    let k = g[..m.start()].chars().count();
    let l: String = l.chars().skip(k).collect();
    let l = re!(r"(?i)(điều) \.\s?(\d)")
        .replace(&l, "$1 $2")
        .into_owned();
    let tach = re!(r"^(.{0,200}?như sau:)[\s.,_-]*((?:[\x22“]\s*){1,2}\S.*)$")
        .captures(&l)
        .map(|c| {
            let mut moi = c[2].trim_start_matches(['"', '“', ' ']);
            // Dấu ở cuối tên điều là rác của bản scan, không phải ngoặc đóng.
            if dieu_dong(moi).is_some() {
                moi = moi.trim_end_matches(['"', '”', '\'', '’', '.', ' ']);
            }
            vec![c[1].to_string(), format!("“{moi}")]
        });
    tach.unwrap_or_else(|| vec![l])
}

/// "Bổ sung điểm đ khoản 1 Điều 40 như sau: “đ) Giảm 50% ..." nằm chung một dòng: tách câu lệnh khỏi
/// nội dung mới. Cụm từ trong ngoặc kép ("thay cụm từ “a) ...”") không phải nội dung mới.
fn tach_noi_dung(l: &str) -> Vec<String> {
    let c = re!(
        r"^([^“\x22]{5,300}?)\s*([“\x22]\s*(?:\d{1,3}[a-zđ]?\d?\.|[a-zđ]\d?\)|Điều\s+\d+)\s*\S.*)$"
    )
    .captures(l)
    .filter(|c| {
        let g = gap(dau_dong(&c[1]).1);
        mo_dau_lenh(&g) && !re!(r"\b(?:tu|doan|đoan|noi dung|chu)\s*:?\s*$").is_match(&g)
    });
    match c {
        Some(c) => vec![c[1].to_string(), c[2].to_string()],
        None => vec![l.to_string()],
    }
}

fn noi_dong_lenh(dong: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(dong.len());
    let dong: Vec<String> = dong
        .iter()
        .flat_map(|l| sach_ocr(l))
        .flat_map(|l| tach_noi_dung(&l))
        .collect();
    for l in &dong {
        // Dấu ngoặc kép gõ bằng hai dấu nháy đơn.
        let l = &l.replace("’’", "”").replace("‘‘", "“").replace("''", "\"");
        let noi = out.last().is_some_and(|t| {
            !t.trim_end().ends_with(['.', ';', ':', '”', '"'])
                && dau_dong(t).0 > 0
                && mo_dau_lenh(&gap(dau_dong(t).1))
        }) && dau_dong(l).0 == 0
            && !l.trim_start().starts_with(la_mo_nhay);
        match out.last_mut() {
            Some(t) if noi => {
                t.push(' ');
                t.push_str(l.trim_start());
            }
            _ => out.push(l.clone()),
        }
    }
    out
}

/// Bỏ phần kể lịch sử của chỗ bị sửa: "(được sửa đổi, bổ sung tại khoản 2 Điều 1 Nghị định số ...)"
/// và "đã được sửa đổi, bổ sung theo Luật số ...". Các điều, khoản, văn bản nhắc trong đó không phải
/// chỗ bị sửa lần này.
fn bo_lich_su(s: &str) -> String {
    let g = gap(s);
    let ky_tu: Vec<char> = s.chars().collect();
    let vt = |byte: usize| g[..byte].chars().count();
    let ngoac = re!(concat!(
        r"\(\s*(?:(?:[dđ]a|[dđ]uoc|theo|nhu)\s+)*(?:s[uư]a|bo\s*sung|thay|bai)[^()]*",
        r"(?:\([^()]*\)[^()]*)*\)"
    ));
    let mut out = String::new();
    let mut tu = 0;
    for m in ngoac.find_iter(&g) {
        out.extend(&ky_tu[tu..vt(m.start())]);
        tu = vt(m.end());
    }
    out.extend(&ky_tu[tu..]);
    let g = gap(&out);
    let n = re!(concat!(
        r"\b[dđ]a\s+[dđ]uoc\s+(?:s[uư]a|bo\s*sung|thay)",
        r"|,?\s*[dđ]uoc\s+(?:s[uư]a\s*[dđ]oi|bo\s*sung|thay\s+the)[^:;]{0,40}?\s(?:tai|boi|theo)\s",
        r"[^:;]*\b(?:luat|nghi\s+[dđ]inh)\b"
    ))
    .find(&g)
    .map(|m| g[..m.start()].chars().count());
    match n {
        // Chữ "như sau:" ở cuối câu vẫn phải còn để biết đây là câu dẫn.
        Some(n) if g.trim_end().ends_with("sau:") => {
            let dau: String = out.chars().take(n).collect();
            format!("{} như sau:", dau.trim_end())
        }
        Some(n) => out.chars().take(n).collect(),
        None => out,
    }
}

/// Phần tên trước đoạn mô tả nội dung của văn bản gốc: "Nghị định số 168/2024/NĐ-CP | của Chính
/// phủ quy định chi tiết một số điều của Luật ...". Các luật nhắc ở phần sau không phải bị sửa.
fn ten_dau(s: &str) -> String {
    let s = bo_lich_su(s)
        .replace(", Luật ", " của Luật ")
        .replace(" và Luật ", " của Luật ");
    let g = gap(&s);
    let n =
        re!(r"\bcua\s+(?:chinh\s+phu|thu\s+tuong|bo\s+truong)|\b(?:quy\s+[dđ]inh|huong\s+dan)\s")
            .find(&g)
            .map_or(usize::MAX, |m| g[..m.start()].chars().count());
    s.chars().take(n).collect()
}

/// Số lần câu nhắc "của Luật ...", không tính "của Luật này".
fn so_luat(che: &str) -> usize {
    let g = gap(che);
    re!(r"\bcua\s+(?:bo\s+)?(?:luat|phap\s+lenh|nghi\s+[dđ]inh)\s+(\S+)")
        .captures_iter(&g)
        .filter(|c| &c[1] != "nay")
        .count()
}

/// Các nghị định bị sửa nhắc trong câu, theo số hiệu, không lặp. Nghị định đứng sau chữ "sửa đổi",
/// "hướng dẫn" chỉ mô tả nội dung của nghị định trước nó ("Nghị định số 64/2016/NĐ-CP sửa đổi một số
/// điều của Nghị định số 11/2010/NĐ-CP") thì không tính.
fn cac_nghi_dinh(s: &str) -> Vec<String> {
    let g = gap(&bo_lich_su(s));
    let mut out: Vec<String> = Vec::new();
    let mut het = 0;
    for c in re!(r"\bnghi\s+[dđ]inh\s+(?:so\s*:?\s*)?(\d+\s*/\s*\d{4})").captures_iter(&g) {
        let m = c.get(0).expect("nhóm 0 luôn có");
        let mo_ta = re!(r"s[uư]a\s*[dđ]oi|bai\s*bo|thay\s+the|huong\s+dan");
        if !out.is_empty() && mo_ta.is_match(&g[het..m.start()]) {
            break;
        }
        het = m.end();
        let so: String = c[1].split_whitespace().collect();
        if !out.contains(&so) {
            out.push(so);
        }
    }
    out
}

/// Tách câu bãi bỏ hoặc đổi cụm từ ở nhiều nghị định thành từng câu cho mỗi nghị định. None khi
/// không chắc chỗ nào thuộc nghị định nào.
fn tach_nghi_dinh(cau: &str) -> Option<Vec<String>> {
    let cau = bo_lich_su(cau);
    let (che, nhay) = che_nhay(&cau);
    let g = gap(&che);
    let ky_tu: Vec<char> = cau.chars().collect();
    let vt = |byte: usize| g[..byte].chars().count();
    let dau = match nhay.last() {
        Some((i, q)) => i + q.chars().count() + 2,
        None => tach_tu(&g)
            .iter()
            .find(|t| matches!(t.0, Tu::Dong(_)))
            .map(|t| vt(t.2))?,
    };
    let mo_ta = re!(r"s[uư]a\s*[dđ]oi|bai\s*bo|thay\s+the|huong\s+dan");
    let mut cat: Vec<usize> = Vec::new();
    let mut truoc = 0;
    for m in re!(r"\bnghi\s+[dđ]inh\s+(?:so\s*:?\s*)?\d+\s*/\s*\d{4}\S*").find_iter(&g) {
        if vt(m.start()) < dau {
            return None;
        }
        if cat.is_empty() || !mo_ta.is_match(&g[truoc..m.start()]) {
            cat.push(vt(m.end()));
        }
        truoc = m.end();
    }
    let cuoi: String = ky_tu[*cat.last()?..].iter().collect();
    let co_cho = |s: &str| {
        tach_tu(&gap(s))
            .iter()
            .any(|t| matches!(t.0, Tu::DonVi(..) | Tu::PhuLuc))
    };
    if cat.len() < 2 || co_cho(&cuoi) {
        return None;
    }
    let ten: String = ky_tu[..dau].iter().collect();
    let mut tu = dau;
    cat.iter()
        .map(|&b| {
            let khuc: String = ky_tu[tu..b].iter().collect();
            tu = b;
            co_cho(&khuc).then(|| format!("{ten} {}", khuc.trim_start_matches([' ', ';', ','])))
        })
        .collect()
}

/// Câu nhắc nhiều văn bản bị sửa. `nd`: văn bản sửa đổi là nghị định.
fn nhieu_luat(che: &str, nd: bool) -> bool {
    if nd {
        cac_nghi_dinh(che).len() > 1
    } else {
        so_luat(che) > 1
    }
}

/// Câu có nêu đích danh một văn bản bị sửa.
fn neu_ten(che: &str, nd: bool) -> bool {
    if nd {
        !cac_nghi_dinh(che).is_empty()
    } else {
        so_luat(che) > 0
    }
}

/// Đọc văn bản sửa đổi. `tra`: nhận một câu, trả mã văn bản đầu tiên được nhắc tên hoặc số hiệu
/// trong câu (không tính chính văn bản này).
pub fn doc(d: &VanBan, tra: &dyn Fn(&str) -> Option<String>) -> Vec<Nhom> {
    let g_ty = gap(&d.trich_yeu);
    let vb_sua = re!(r"s[uư]a\s*[dđ]oi|bai\s*bo").is_match(&g_ty);
    // Tên văn bản chỉ nhắc một văn bản gốc: các điều không nêu tên hiểu là sửa văn bản đó.
    let nd = d.loai == "Nghị định";
    let ten = if nd {
        d.trich_yeu.clone()
    } else {
        ten_dau(&d.trich_yeu)
    };
    let chung = if vb_sua && !nhieu_luat(&ten, nd) {
        tra(&if nd {
            bo_lich_su(&d.trich_yeu)
        } else {
            d.trich_yeu.clone()
        })
    } else {
        None
    };
    let mut ds: Vec<DieuSua> = Vec::new();
    // "Chương II. Sửa đổi, bổ sung một số điều của Nghị định số ...": mọi điều trong chương sửa
    // văn bản đó. Mục nằm trong chương nên tên mục được ưu tiên.
    let (mut chuong, mut muc) = (None, None);
    for n in &d.cau_truc {
        match n.kind {
            Kind::Chuong | Kind::Phan => (chuong, muc) = (dich_chuong(n, vb_sua, nd, tra), None),
            Kind::Muc => muc = dich_chuong(n, vb_sua, nd, tra),
            Kind::Dieu => {}
            _ => continue,
        }
        if n.kind != Kind::Dieu {
            continue;
        }
        ds.push(DieuSua {
            so: &n.so,
            ten: &n.tieu_de,
            dong: noi_dong_lenh(&n.noi_dung),
            chuong: muc.clone().or_else(|| chuong.clone()),
        });
    }
    let mut nhom: Vec<Nhom> = Vec::new();
    for x in &ds {
        let chung = match &x.chuong {
            Some(c) => c.as_deref(),
            None => chung.as_deref(),
        };
        doc_dieu(x, chung, vb_sua, nd, tra, &mut nhom);
    }
    nhom
}

/// Văn bản gốc nêu ở tên chương, mục của văn bản sửa đổi. None: tên không nêu văn bản nào.
fn dich_chuong(
    n: &Node,
    vb_sua: bool,
    nd: bool,
    tra: &dyn Fn(&str) -> Option<String>,
) -> Option<Option<String>> {
    let ten = std::iter::once(n.tieu_de.as_str())
        .chain(n.noi_dung.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join(" ");
    if !vb_sua || !neu_ten(&format!(" của {ten}"), nd) && !neu_ten(&ten, nd) {
        return None;
    }
    Some(if nhieu_luat(&ten, nd) {
        None
    } else {
        tra(&bo_lich_su(&ten))
    })
}

fn doc_dieu(
    x: &DieuSua,
    chung: Option<&str>,
    vb_sua: bool,
    la_nd: bool,
    tra: &dyn Fn(&str) -> Option<String>,
    nhom: &mut Vec<Nhom>,
) {
    let g_ten = gap(x.ten);
    let ten_lenh = mo_dau_lenh(&g_ten);
    let ten_luat = tra(&bo_lich_su(x.ten));
    // Điều không mở đầu bằng động từ sửa đổi (vd. "Hiệu lực thi hành"): chỉ nhận dòng nêu đích
    // danh văn bản bị sửa.
    let luat_dieu: Option<String> = if ten_lenh {
        // Tên điều nêu một luật mà kho không có: để trống, không gán nhầm sang luật khác.
        let co_ten = neu_ten(&bo_lich_su(x.ten), la_nd);
        ten_luat.or_else(|| chung.filter(|_| !co_ten).map(str::to_string))
    } else if vb_sua && x.ten.trim().is_empty() {
        // Điều không có tên, dòng đầu là "Sửa đổi, bổ sung một số điều của Nghị định số ... như sau:".
        let dau = x
            .dong
            .first()
            .filter(|l| dau_dong(l).0 == 0 && l.trim_end().ends_with(':'))
            .map(|l| bo_lich_su(l))
            .filter(|l| mo_dau_lenh(&gap(l)) && neu_ten(l, la_nd) && !nhieu_luat(l, la_nd));
        match dau {
            Some(l) => tra(&l),
            None => chung.map(str::to_string),
        }
    } else {
        None
    };
    let mut luat = luat_dieu.clone();
    // "Điều 2. Sửa đổi, bổ sung một số điểm, khoản của Điều 6": các dòng con nói về Điều 6.
    let mut pv_dieu = if ten_lenh {
        let g = gap(&bo_lich_su(x.ten));
        let (cho, _) = cac_cho(&g, &tach_tu(&g));
        let mut v = PhamVi::default();
        (v.dieu, v.khoan) = pham_vi_chung(&cho);
        v
    } else {
        PhamVi::default()
    };
    let mut pv = pv_dieu.clone();
    let mut dua = |dich: &Option<String>, l: Vec<Lenh>| {
        let Some(dich) = dich else { return };
        match nhom.iter_mut().find(|n| n.dich == *dich) {
            Some(n) => n.lenh.extend(l),
            None => nhom.push(Nhom {
                dich: dich.clone(),
                lenh: l,
            }),
        }
    };
    let dong: &[&str] = &x.dong.iter().map(String::as_str).collect::<Vec<_>>();
    let mut i = 0;
    // Cả điều là một lệnh: "Điều 1. Sửa đổi, bổ sung khoản 1 Điều 9 của Luật Quốc phòng".
    if ten_lenh && luat_dieu.is_some() {
        let k = lay_trich(dong, 0);
        if k > 0 {
            let mut l = Vec::new();
            let nd: Vec<String> = dong[..k].iter().map(|s| s.to_string()).collect();
            doc_cau(x.ten, &nd, &pv, x.so, &mut l);
            dua(&luat_dieu, l);
            i = k;
        } else if dong.is_empty() {
            let mut l = Vec::new();
            doc_cau(x.ten, &[], &pv, x.so, &mut l);
            dua(&luat_dieu, l);
        }
    }
    while i < dong.len() {
        let goc = dong[i];
        let (bac, con) = dau_dong(goc);
        let (che, nhay) = che_nhay(con);
        let g = gap(&che);
        let la_lenh = mo_dau_lenh(&g);
        if bac == 1 {
            pv = pv_dieu.clone();
            luat.clone_from(&luat_dieu);
        }
        if la_lenh {
            if let Some(l) = tra(&bo_lich_su(&che)) {
                luat = Some(l);
            }
        }
        let k = lay_trich(dong, i + 1);
        if la_lenh && luat.is_some() {
            // "1. Sửa đổi khoản 2 Điều 11" không có dấu hai chấm, ngay dưới là "a) Sửa đổi ...".
            let co_con = bac == 1
                && nhay.is_empty()
                && dong.get(i + 1).is_some_and(|l| {
                    let (b, con) = dau_dong(l);
                    b == 2 && goc_lenh_con(con)
                });
            let mo = k == 0 && (g.trim_end().ends_with(':') || co_con);
            if mo {
                // Dòng cha: giữ điều, khoản cho các dòng con.
                // "một số khoản của Điều 30 (được sửa đổi tại khoản 22 Điều 1 Nghị định ...)".
                let g = gap(&bo_lich_su(&che));
                let tus = tach_tu(&g);
                let (cho, _) = cac_cho(&g, &tus);
                let mut moi = PhamVi {
                    dong: tus.iter().find_map(|t| match t.0 {
                        Tu::Dong(d) => Some(d),
                        _ => None,
                    }),
                    ..PhamVi::default()
                };
                (moi.dieu, moi.khoan) = pham_vi_chung(&cho);
                moi.phu_luc = tus.iter().any(|t| t.0 == Tu::PhuLuc)
                    && !tus.iter().any(|t| matches!(t.0, Tu::DonVi(1, _)));
                if !nhay.is_empty() {
                    moi.cum = con.trim_end().trim_end_matches(':').to_string();
                }
                if moi.dieu.is_empty() && !moi.phu_luc {
                    moi.dieu.clone_from(&pv.dieu);
                    if moi.khoan.is_empty() {
                        moi.khoan.clone_from(&pv.khoan);
                    }
                }
                pv = moi;
                if i == 0 && bac == 0 {
                    // Dòng đầu không đánh số ("Sửa đổi, bổ sung khoản 1, khoản 3 Điều 3 như sau:")
                    // là phạm vi của mọi khoản bên dưới.
                    pv_dieu.clone_from(&pv);
                }
            } else {
                let mut l = Vec::new();
                let nd: Vec<String> = dong[i + 1..i + 1 + k]
                    .iter()
                    .map(|s| s.to_string())
                    .collect();
                // "Bãi bỏ khoản 5 Điều 10 của Nghị định số A và khoản 1 Điều 6 của Nghị định số B":
                // mỗi chỗ thuộc nghị định đứng ngay sau nó.
                if la_nd && k == 0 && nhieu_luat(&che, la_nd) {
                    if let Some(v) = tach_nghi_dinh(con) {
                        for cau in v {
                            let mut l = Vec::new();
                            doc_cau(&cau, &nd, &pv, x.so, &mut l);
                            for x in &mut l {
                                x.cau = con.to_string();
                            }
                            dua(&tra(&bo_lich_su(&che_nhay(&cau).0)), l);
                        }
                        i += 1 + k;
                        continue;
                    }
                }
                doc_cau(con, &nd, &pv, x.so, &mut l);
                // "Bỏ cụm từ ... tại Điều 101 của Luật Giáo dục, Điều 64 của Luật Giáo dục đại học":
                // không biết điều nào của luật nào thì thà báo chưa ghép được còn hơn ghép nhầm.
                if nhieu_luat(&bo_lich_su(&che), la_nd) {
                    for x in &mut l {
                        x.loi = x.loi.or(Some(LOI_NHIEU_LUAT));
                    }
                }
                dua(&luat, l);
            }
        } else if bac == 2 && luat.is_some() && pv.dong.is_some() {
            // Dòng con không có động từ: "a) Khoản 3 Điều 5;" dưới "Bãi bỏ các quy định sau đây:".
            let tus = tach_tu(&g);
            if tus
                .iter()
                .any(|t| matches!(t.0, Tu::DonVi(..) | Tu::PhuLuc))
            {
                let dich = if neu_ten(&bo_lich_su(&che), la_nd) {
                    tra(&bo_lich_su(&che))
                } else {
                    luat.clone()
                };
                let cau = if pv.cum.is_empty() || !nhay.is_empty() {
                    con.to_string()
                } else {
                    format!("{} {con}", pv.cum)
                };
                let mut l = Vec::new();
                let nd: Vec<String> = dong[i + 1..i + 1 + k]
                    .iter()
                    .map(|s| s.to_string())
                    .collect();
                doc_cau(&cau, &nd, &pv, x.so, &mut l);
                dua(&dich, l);
            }
        }
        i += 1 + k;
    }
}

/// Số dòng nội dung trích bắt đầu ở `tu` (0 nếu dòng đó không mở ngoặc kép).
fn lay_trich(dong: &[&str], tu: usize) -> usize {
    let mut k = 0;
    loop {
        // Nhiều đoạn trích nối nhau (“Điều 54. ...” rồi “Điều 54a. ...”) cùng thuộc một lệnh.
        let n = mot_trich(dong, tu + k);
        if n == 0 {
            return k;
        }
        k += n;
    }
}

/// Dấu đóng ngoặc ở dòng `tu + k` là gõ nhầm: ngay sau vẫn là nội dung mới. Nhận ra khi các dòng tiếp
/// theo còn một dấu đóng nữa trước lệnh kế tiếp, hoặc khi dòng vừa đóng mới chỉ là tên điều.
fn dong_som(dong: &[&str], tu: usize, k: usize) -> bool {
    let la_lenh = |l: &str| {
        let (b, con) = dau_dong(l);
        mo_dau_lenh(&gap(&che_nhay(con).0)) || b == 0 && dieu_dong(l).is_some()
    };
    let sau = &dong[tu + k + 1..];
    if sau
        .first()
        .is_none_or(|l| l.trim_start().starts_with(la_mo_nhay) || la_lenh(l))
    {
        return false;
    }
    if k == 0 && dieu_dong(dong[tu].trim_start().trim_start_matches(la_mo_nhay)).is_some() {
        return true;
    }
    for l in sau {
        if l.trim_start().starts_with(la_mo_nhay) || la_lenh(l) {
            return false;
        }
        let (mo, dong) = (l.matches('“').count(), l.matches('”').count());
        if dong > mo && het_trich(l) {
            return true;
        }
    }
    false
}

fn mot_trich(dong: &[&str], tu: usize) -> usize {
    let Some(d) = dong.get(tu) else { return 0 };
    if !d.trim_start().starts_with(la_mo_nhay) {
        return 0;
    }
    let mut sau = 0i32;
    for (k, l) in dong[tu..].iter().enumerate() {
        if k > 0 && lenh_ro(l) {
            return k;
        }
        sau += l.matches('“').count() as i32 - l.matches('”').count() as i32;
        if het_trich(l) {
            let ke = dong.get(tu + k + 1);
            let nhay_thang = !l.contains('”');
            if dong_som(dong, tu, k) {
                continue;
            }
            if sau <= 0 && !nhay_thang {
                return k + 1;
            }
            // Ngoặc thẳng, ngoặc lệch: hết khi dòng sau là lệnh mới hoặc không còn dòng nào.
            if ke.is_none_or(|s| {
                let (b, con) = dau_dong(s);
                (b > 0 && mo_dau_lenh(&gap(con))) || s.trim_start().starts_with(la_mo_nhay)
            }) || (nhay_thang && l.matches('"').count() % 2 == 1)
            {
                return k + 1;
            }
        }
    }
    dong.len() - tu
}

// ---------------------------------------------------------------- Áp vào văn bản gốc

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Nhan {
    Khoan(String),
    Diem(String),
    Khong,
}

/// Nhãn khoản, điểm ở đầu dòng nội dung, kể cả "2a." và "c1)".
pub fn nhan_dong(l: &str) -> Nhan {
    let r = re!(r"^\s*(?:(\d{1,3}[a-zđ]?\d?)[.,]\s|([a-zđ]\d?)\s?\)\s?)");
    match r.captures(l) {
        Some(c) => match (c.get(1), c.get(2)) {
            (Some(k), _) => Nhan::Khoan(k.as_str().to_string()),
            (_, Some(x)) => Nhan::Diem(x.as_str().to_string()),
            _ => Nhan::Khong,
        },
        None => Nhan::Khong,
    }
}

/// Một điều của văn bản gốc ở một thời điểm.
#[derive(Debug, Clone)]
pub struct Dieu {
    pub so: String,
    pub ten: String,
    pub dong: Vec<String>,
    /// Các văn bản đã sửa điều này trước đó (mã), theo thứ tự áp.
    pub da_sua: Vec<String>,
    /// Có lệnh trước đó nhắm vào điều này mà máy chưa áp được: chữ cũ có thể chưa đủ.
    pub thieu: Vec<String>,
}

/// Toàn bộ điều của một văn bản, áp dần các lệnh sửa đổi.
#[derive(Debug, Clone, Default)]
pub struct BanGoc {
    pub dieu: Vec<Dieu>,
}

/// Kết quả áp một lệnh.
#[derive(Debug, Clone)]
pub struct ThayDoi {
    pub lenh: Lenh,
    /// Tên điều trước khi sửa.
    pub ten_dieu: String,
    /// Chữ cũ; None khi thêm mới hoặc chưa ghép được.
    pub cu: Option<Vec<String>>,
    /// Chữ mới; None khi bãi bỏ hoặc chưa ghép được.
    pub moi: Option<Vec<String>>,
    pub loi: Option<&'static str>,
    pub da_sua: Vec<String>,
    pub thieu: Vec<String>,
}

impl ThayDoi {
    /// Câu lệnh sửa phụ lục, biểu mẫu: không có điều nào để đặt cạnh nhau, không phải lỗi ghép.
    pub fn la_phu_luc(&self) -> bool {
        self.loi == Some(LOI_PHU_LUC)
    }
}

const LOI_KHONG_CO_DIEU: &str = "không thấy điều này trong bản đang có của văn bản được sửa";
const LOI_KHONG_CO_CHO: &str = "không thấy khoản, điểm này trong bản đang có của văn bản được sửa";
const LOI_KHONG_CO_CUM: &str = "không thấy cụm từ này ở chỗ câu lệnh nêu";

impl BanGoc {
    pub fn tu(d: &VanBan) -> Self {
        BanGoc {
            dieu: d
                .cau_truc
                .iter()
                .filter(|n| n.kind == Kind::Dieu)
                .map(|n| {
                    let (mut ten, mut dong) = (n.tieu_de.clone(), n.noi_dung.clone());
                    // Bản PDF ngắt tên điều dài xuống dòng: nối lại khi ngay sau đó là khoản 1.
                    if !ten.is_empty()
                        && !ten.ends_with(['.', ':', ';'])
                        && dong.len() > 1
                        && dong[0].chars().count() < 120
                        && !dong[0].trim_end().ends_with(['.', ':', ';'])
                        && nhan_dong(&dong[0]) == Nhan::Khong
                        && nhan_dong(&dong[1]) == Nhan::Khoan("1".into())
                    {
                        ten = format!("{ten} {}", dong.remove(0).trim());
                    }
                    Dieu {
                        so: n.so.to_lowercase(),
                        ten,
                        dong,
                        da_sua: Vec::new(),
                        thieu: Vec::new(),
                    }
                })
                .collect(),
        }
    }

    /// Áp các lệnh của văn bản `boi`, trả kết quả từng lệnh. Chữ cũ là chữ trước khi áp lệnh đó.
    pub fn ap(&mut self, boi: &str, lenh: &[Lenh]) -> Vec<ThayDoi> {
        // Lịch sử trước văn bản này; các lệnh của chính nó không tính là "đã sửa trước đó".
        let truoc: Vec<(String, Vec<String>, Vec<String>)> = self
            .dieu
            .iter()
            .map(|d| (d.so.clone(), d.da_sua.clone(), d.thieu.clone()))
            .collect();
        let mut kq: Vec<ThayDoi> = Vec::new();
        for l in lenh {
            // Tách theo chữ lúc này: lệnh đứng trước trong cùng văn bản có thể đã đổi cụm đó.
            for l in &self.moi_dieu(l) {
                let so = l.vi_tri.dieu.as_str();
                let ls = truoc.iter().find(|x| x.0 == so);
                let ten_dieu = self
                    .tim(so)
                    .map(|i| self.dieu[i].ten.clone())
                    .unwrap_or_default();
                let ket = match l.loi {
                    Some(e) => Err(e),
                    None => self.ap_mot(l),
                };
                if let Some(i) = self.tim(so) {
                    let d = &mut self.dieu[i];
                    let v = if ket.is_ok() {
                        &mut d.da_sua
                    } else {
                        &mut d.thieu
                    };
                    if !v.iter().any(|x| x == boi) {
                        v.push(boi.to_string());
                    }
                }
                let (cu, moi, loi) = match ket {
                    Ok((c, m)) => (c, m, None),
                    Err(e) => (None, (!l.moi.is_empty()).then(|| l.moi.clone()), Some(e)),
                };
                kq.push(ThayDoi {
                    lenh: l.clone(),
                    ten_dieu,
                    cu,
                    moi,
                    loi,
                    da_sua: ls.map(|x| x.1.clone()).unwrap_or_default(),
                    thieu: ls.map(|x| x.2.clone()).unwrap_or_default(),
                });
            }
        }
        // "Thay cụm từ A, B bằng C tại ...": mỗi chỗ thường chỉ có một trong hai cụm.
        let co: std::collections::HashSet<(String, String)> = kq
            .iter()
            .filter(|t| t.loi.is_none())
            .map(|t| (t.lenh.cau.clone(), t.lenh.vi_tri.nhan()))
            .collect();
        kq.retain(|t| {
            t.loi != Some(LOI_KHONG_CO_CUM)
                || !co.contains(&(t.lenh.cau.clone(), t.lenh.vi_tri.nhan()))
        });
        kq
    }

    /// Lệnh đổi cụm từ ở toàn văn bản (không nêu điều): tách thành từng điều có cụm đó.
    fn moi_dieu(&self, l: &Lenh) -> Vec<Lenh> {
        if l.loi.is_some() || !l.vi_tri.dieu.is_empty() {
            return vec![l.clone()];
        }
        let cum = match &l.viec {
            Viec::ThayCum { cu, .. } | Viec::BoCum { cu } => cu,
            Viec::ThemCum { canh, .. } => canh,
            _ => return vec![l.clone()],
        };
        let v: Vec<Lenh> = self
            .dieu
            .iter()
            .filter(|d| {
                std::iter::once(&d.ten)
                    .chain(&d.dong)
                    .any(|x| thay_cum(x, cum, "").is_some())
            })
            .map(|d| {
                let mut l = l.clone();
                l.vi_tri.dieu.clone_from(&d.so);
                l
            })
            .collect();
        if v.is_empty() {
            let mut l = l.clone();
            l.loi = Some(LOI_KHONG_CO_CUM);
            return vec![l];
        }
        v
    }

    fn tim(&self, so: &str) -> Option<usize> {
        self.dieu.iter().position(|d| d.so == so)
    }

    #[allow(clippy::type_complexity)]
    fn ap_mot(
        &mut self,
        l: &Lenh,
    ) -> Result<(Option<Vec<String>>, Option<Vec<String>>), &'static str> {
        let v = &l.vi_tri;
        let i = self.tim(&v.dieu);
        match &l.viec {
            Viec::ThayCum { cu, moi } => self.doi_cum(v, |s| thay_cum(s, cu, moi)),
            Viec::BoCum { cu } => self.doi_cum(v, |s| thay_cum(s, cu, "")),
            Viec::ThemCum { them, canh, truoc } => {
                let moi = if *truoc {
                    format!("{them} {canh}")
                } else if them.starts_with([',', ';', '.']) {
                    format!("{canh}{them}")
                } else {
                    format!("{canh} {them}")
                };
                self.doi_cum(v, |s| thay_cum(s, canh, &moi))
            }
            Viec::ThemCuoi { them } => {
                let d = &mut self.dieu[i.ok_or(LOI_KHONG_CO_DIEU)?];
                let (_, b) = khoang(&d.dong, v).ok_or(LOI_KHONG_CO_CHO)?;
                let dong = b
                    .checked_sub(1)
                    .and_then(|k| d.dong.get_mut(k))
                    .ok_or(LOI_KHONG_CO_CHO)?;
                let goc = dong.trim_end().trim_end_matches(['.', ';', ',']);
                let duoi = &dong.trim_end()[goc.len()..];
                let cach = if them.starts_with([',', ';', '.']) {
                    ""
                } else {
                    " "
                };
                let duoi = if them.ends_with(['.', ';']) { "" } else { duoi };
                let moi = format!("{goc}{cach}{them}{duoi}");
                let cu = std::mem::replace(dong, moi.clone());
                Ok((Some(vec![cu]), Some(vec![moi])))
            }
            Viec::BaiBo => {
                let i = i.ok_or(LOI_KHONG_CO_DIEU)?;
                if v.bac() == 1 {
                    let d = &mut self.dieu[i];
                    let mut cu = vec![format!("Điều {}. {}", d.so, d.ten)];
                    cu.append(&mut d.dong);
                    d.ten = "(được bãi bỏ)".into();
                    return Ok((Some(cu), None));
                }
                let (a, b) = khoang(&self.dieu[i].dong, v).ok_or(LOI_KHONG_CO_CHO)?;
                Ok((Some(self.dieu[i].dong.drain(a..b).collect()), None))
            }
            Viec::Sua | Viec::Them if v.bac() == 1 && v.phan == Phan::CaDonVi => {
                let (ten, dong) = match l.moi.first().and_then(|x| dieu_dong(x)) {
                    Some((_, ten)) => (ten, l.moi[1..].to_vec()),
                    None => match i {
                        Some(i) => (self.dieu[i].ten.clone(), l.moi.clone()),
                        None => (String::new(), l.moi.clone()),
                    },
                };
                let moi: Vec<String> = std::iter::once(format!("Điều {}. {ten}", v.dieu))
                    .chain(dong.iter().cloned())
                    .collect();
                // Chỉ đọc được tên điều: nội dung mới bị sót, thà báo chưa ghép còn hơn xóa cả điều.
                if dong.is_empty() && i.is_some_and(|i| !self.dieu[i].dong.is_empty()) {
                    return Err(LOI_TACH);
                }
                if let Some(i) = i {
                    let d = &mut self.dieu[i];
                    let mut cu = vec![format!("Điều {}. {}", d.so, d.ten)];
                    cu.append(&mut d.dong);
                    (d.ten, d.dong) = (ten, dong);
                    return Ok((Some(cu), Some(moi)));
                }
                if l.viec == Viec::Sua {
                    return Err(LOI_KHONG_CO_DIEU);
                }
                let cho = match &l.canh {
                    Some((c, truoc)) => self
                        .tim(&c.dieu)
                        .map(|k| k + usize::from(!truoc))
                        .ok_or(LOI_KHONG_CO_DIEU)?,
                    None => self.dieu.len(),
                };
                self.dieu.insert(
                    cho,
                    Dieu {
                        so: v.dieu.clone(),
                        ten,
                        dong,
                        da_sua: Vec::new(),
                        thieu: Vec::new(),
                    },
                );
                Ok((None, Some(moi)))
            }
            Viec::Sua | Viec::Them => {
                let d = &mut self.dieu[i.ok_or(LOI_KHONG_CO_DIEU)?];
                // "Bổ sung điểm g vào khoản 3 Điều 38 như sau: “3. ...: a) ... g) ...”": trích lại
                // cả khoản, không chỉ điểm được nêu.
                if v.bac() == 3
                    && !v.khoan.is_empty()
                    && l.moi
                        .first()
                        .is_some_and(|x| nhan_dong(x) == Nhan::Khoan(v.khoan.clone()))
                {
                    let khoan = ViTri {
                        diem: String::new(),
                        ..v.clone()
                    };
                    let (a, b) = khoang(&d.dong, &khoan).ok_or(LOI_KHONG_CO_CHO)?;
                    let so_diem = |v: &[String]| {
                        v.iter()
                            .filter(|l| matches!(nhan_dong(l), Nhan::Diem(_)))
                            .count()
                    };
                    let mut l = l.clone();
                    if so_diem(&l.moi) >= so_diem(&d.dong[a..b]) {
                        l.vi_tri = khoan;
                    } else {
                        // Chỉ trích câu dẫn của khoản rồi tới điểm được sửa.
                        let k = l
                            .moi
                            .iter()
                            .position(|x| nhan_dong(x) == Nhan::Diem(v.diem.clone()))
                            .ok_or(LOI_TACH)?;
                        l.moi.drain(..k);
                    }
                    return self.ap_mot(&l);
                }
                if v.phan == Phan::Ten {
                    let ten = match l.moi.first() {
                        Some(x) => dieu_dong(x).map_or_else(|| x.clone(), |t| t.1),
                        None => return Err(LOI_THIEU_CHU),
                    };
                    let cu = std::mem::replace(&mut d.ten, ten.clone());
                    return Ok((Some(vec![cu]), Some(vec![ten])));
                }
                if let Some((a, mut b)) = khoang(&d.dong, v) {
                    // Nội dung mới chỉ là câu dẫn ("1. ... sau đây:") trong khi khoản cũ còn các
                    // điểm: chỉ thay câu dẫn, các điểm giữ nguyên.
                    let co_con = d.dong[a + 1..b]
                        .iter()
                        .any(|l| matches!(nhan_dong(l), Nhan::Diem(_)));
                    if v.bac() == 2
                        && co_con
                        && l.moi.len() == 1
                        && l.moi[0].trim_end().ends_with(':')
                    {
                        b = a + 1;
                    }
                    // "Bổ sung khoản 5" khi đã có khoản 5 nói chuyện khác: thêm bên cạnh, không xóa.
                    if l.viec == Viec::Them && !cung_chuyen(&d.dong[a..b], &l.moi) {
                        d.dong.splice(b..b, l.moi.iter().cloned());
                        return Ok((None, Some(l.moi.clone())));
                    }
                    let cu: Vec<String> = d.dong.splice(a..b, l.moi.iter().cloned()).collect();
                    return Ok((Some(cu), Some(l.moi.clone())));
                }
                // Chưa có đơn vị này: thêm mới. "Sửa đổi, bổ sung khoản 5" khi điều mới có tới khoản
                // 4 cũng là thêm mới; còn lại thì coi là không ghép được.
                let cho = cho_them(&d.dong, l).ok_or(LOI_KHONG_CO_CHO)?;
                d.dong.splice(cho..cho, l.moi.iter().cloned());
                Ok((None, Some(l.moi.clone())))
            }
        }
    }

    /// Đổi chữ trong một đơn vị; kết quả chỉ gồm các dòng có đổi.
    #[allow(clippy::type_complexity)]
    fn doi_cum(
        &mut self,
        v: &ViTri,
        f: impl Fn(&str) -> Option<String>,
    ) -> Result<(Option<Vec<String>>, Option<Vec<String>>), &'static str> {
        let i = self.tim(&v.dieu).ok_or(LOI_KHONG_CO_DIEU)?;
        let d = &mut self.dieu[i];
        let (mut cu, mut moi) = (Vec::new(), Vec::new());
        if v.phan == Phan::Ten || (v.bac() == 1 && v.phan == Phan::CaDonVi) {
            if let Some(t) = f(&d.ten) {
                cu.push(format!("Điều {}. {}", d.so, d.ten));
                moi.push(format!("Điều {}. {t}", d.so));
                d.ten = t;
            }
        }
        if v.phan != Phan::Ten {
            let (a, b) = khoang(&d.dong, v).ok_or(LOI_KHONG_CO_CHO)?;
            for l in &mut d.dong[a..b] {
                if let Some(t) = f(l) {
                    moi.push(t.clone());
                    cu.push(std::mem::replace(l, t));
                }
            }
        }
        if cu.is_empty() {
            return Err(LOI_KHONG_CO_CUM);
        }
        // Bỏ cụm từ chiếm cả dòng: chỉ còn dấu chấm thì coi như bỏ cả dòng.
        let con_chu = |l: &String| l.chars().any(char::is_alphanumeric);
        d.dong.retain(con_chu);
        moi.retain(con_chu);
        Ok((Some(cu), (!moi.is_empty()).then_some(moi)))
    }
}

/// Hai đoạn có chung từ 40% số từ trở lên.
fn cung_chuyen(a: &[String], b: &[String]) -> bool {
    let tu = |v: &[String]| {
        let mut m = std::collections::HashMap::<String, usize>::new();
        for w in gap(&v.join(" ")).split(|c: char| !c.is_alphanumeric()) {
            if !w.is_empty() {
                *m.entry(w.to_string()).or_default() += 1;
            }
        }
        m
    };
    let (a, b) = (tu(a), tu(b));
    let tong: usize = a.values().chain(b.values()).sum();
    let chung: usize = a.iter().map(|(k, n)| *n.min(b.get(k).unwrap_or(&0))).sum();
    chung * 2 * 10 >= tong * 4
}

/// Khoảng dòng của một đơn vị trong điều.
fn khoang(dong: &[String], v: &ViTri) -> Option<(usize, usize)> {
    let nhan: Vec<Nhan> = dong.iter().map(|l| nhan_dong(l)).collect();
    let (mut a, mut b) = (0, dong.len());
    if !v.khoan.is_empty() {
        a = nhan
            .iter()
            .position(|n| matches!(n, Nhan::Khoan(k) if *k == v.khoan))?;
        b = (a + 1..b)
            .find(|&i| matches!(nhan[i], Nhan::Khoan(_)))
            .unwrap_or(b);
    }
    if !v.diem.is_empty() {
        a = (a..b).find(|&i| matches!(&nhan[i], Nhan::Diem(x) if *x == v.diem))?;
        b = (a + 1..b).find(|&i| nhan[i] != Nhan::Khong).unwrap_or(b);
    }
    if v.phan == Phan::MoDau {
        let dau = if v.bac() == 1 { a } else { a + 1 };
        b = (dau..b).find(|&i| nhan[i] != Nhan::Khong).unwrap_or(b);
        if a == b {
            return None;
        }
    }
    Some((a, b))
}

/// Số thứ tự của một nhãn để so trước sau: "2" < "2a" < "2b" < "3"; điểm theo bảng chữ tiếng Việt.
fn thu_tu(n: &str) -> (usize, usize) {
    let so: String = n.chars().take_while(char::is_ascii_digit).collect();
    if so.is_empty() {
        let mut c = n.chars();
        let chu = c.next().and_then(|x| CHU_DIEM.chars().position(|y| y == x));
        return (
            chu.map_or(99, |x| x + 1),
            c.as_str().parse().unwrap_or_default(),
        );
    }
    let sau = n[so.len()..].chars().next();
    (
        so.parse().unwrap_or_default(),
        sau.and_then(|x| CHU_DIEM.chars().position(|y| y == x))
            .map_or(0, |x| x + 1),
    )
}

/// Chỗ chèn một khoản hoặc điểm mới.
fn cho_them(dong: &[String], l: &Lenh) -> Option<usize> {
    if l.vi_tri.phan != Phan::CaDonVi {
        return None;
    }
    if let Some((c, truoc)) = &l.canh {
        let (a, b) = khoang(dong, c)?;
        return Some(if *truoc { a } else { b });
    }
    let v = &l.vi_tri;
    let cha = ViTri {
        diem: String::new(),
        khoan: if v.bac() == 3 {
            v.khoan.clone()
        } else {
            String::new()
        },
        ..v.clone()
    };
    let (a, b) = khoang(dong, &cha)?;
    // Đứng ngay sau đơn vị cùng bậc gần nhất có nhãn nhỏ hơn.
    let moi = thu_tu(if v.bac() == 3 { &v.diem } else { &v.khoan });
    let truoc = (a..b)
        .filter_map(|i| match nhan_dong(&dong[i]) {
            Nhan::Diem(x) if v.bac() == 3 => Some(x),
            Nhan::Khoan(x) if v.bac() == 2 => Some(x),
            _ => None,
        })
        .rfind(|x| thu_tu(x) < moi)?;
    let t = thu_tu(&truoc);
    if l.viec == Viec::Sua && moi.0 > t.0 + 1 {
        return None;
    }
    let mut canh = cha;
    if v.bac() == 3 {
        canh.diem = truoc;
    } else {
        canh.khoan = truoc;
    }
    khoang(dong, &canh).map(|x| x.1)
}

/// Thay mọi chỗ có cụm từ (đúng ranh giới từ). None = dòng không có cụm đó.
fn thay_cum(s: &str, cu: &str, moi: &str) -> Option<String> {
    if cu.is_empty() {
        return None;
    }
    let lam = |tim: &str, moi: &str| -> Option<String> {
        let mut out = String::with_capacity(s.len());
        let mut tu = 0;
        let mut co = false;
        for (i, m) in s.match_indices(tim) {
            let truoc = s[..i].chars().next_back();
            let sau = s[i + m.len()..].chars().next();
            let chu = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
            if (chu(truoc) && chu(tim.chars().next())) || (chu(sau) && chu(tim.chars().last())) {
                continue;
            }
            out.push_str(&s[tu..i]);
            out.push_str(moi);
            tu = i + m.len();
            co = true;
        }
        out.push_str(&s[tu..]);
        co.then_some(out)
    };
    // Không khớp nguyên văn thì so chữ đã gập dấu: "hoá chất" và "hóa chất", chữ hoa đầu câu, chữ
    // OCR sai dấu. Câu lệnh đã chỉ đúng khoản, điểm nên khó nhầm sang cụm khác.
    let kq = lam(cu, moi).or_else(|| {
        let goc: Vec<char> = s.chars().collect();
        let g: Vec<char> = gap(s).chars().collect();
        let t: Vec<char> = gap(cu).chars().collect();
        let mut out = String::with_capacity(s.len());
        let mut i = 0;
        let mut co = false;
        while i < g.len() {
            let het = i + t.len();
            let bien = |a: Option<&char>, b: &char| {
                a.is_some_and(|c| c.is_alphanumeric()) && b.is_alphanumeric()
            };
            if het <= g.len()
                && g[i..het] == t[..]
                && !(i > 0 && bien(g.get(i - 1), &t[0]))
                && !bien(g.get(het), &t[t.len() - 1])
            {
                let hoa =
                    goc[i].is_uppercase() && cu.chars().next().is_some_and(char::is_lowercase);
                let mut m = moi.chars();
                match m.next() {
                    Some(c) if hoa => out.extend(c.to_uppercase().chain(m)),
                    _ => out.push_str(moi),
                }
                i = het;
                co = true;
            } else {
                out.push(goc[i]);
                i += 1;
            }
        }
        co.then_some(out)
    })?;
    Some(
        re!(r"\s+([,;.])")
            .replace_all(&re!(r"[ \t]{2,}").replace_all(&kq, " "), "$1")
            .trim()
            .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dong(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn ban() -> BanGoc {
        BanGoc {
            dieu: vec![Dieu {
                so: "5".into(),
                ten: "Chính sách".into(),
                dong: dong(&[
                    "1. Nhà nước hỗ trợ.",
                    "2. Bộ có trách nhiệm:",
                    "a) Lập quy hoạch;",
                    "b) Kiểm tra.",
                    "3. Khen thưởng.",
                ]),
                da_sua: Vec::new(),
                thieu: Vec::new(),
            }],
        }
    }

    fn lenh(cau: &str, trich: &[&str]) -> Vec<Lenh> {
        let mut out = Vec::new();
        doc_cau(cau, &dong(trich), &PhamVi::default(), "1", &mut out);
        out
    }

    #[test]
    fn doc_nhieu_vi_tri() {
        let l = lenh("Bãi bỏ điểm a khoản 2, khoản 3 Điều 5 và Điều 7", &[]);
        let v: Vec<_> = l.iter().map(|x| x.vi_tri.nhan()).collect();
        assert_eq!(v, ["điểm a khoản 2 Điều 5", "khoản 3 Điều 5", "Điều 7"]);
        assert!(l.iter().all(|x| x.viec == Viec::BaiBo));
    }

    #[test]
    fn them_khoan_dung_cho() {
        let mut b = ban();
        let r = b.ap(
            "x",
            &lenh(
                "Bổ sung khoản 2a vào sau khoản 2 Điều 5 như sau:",
                &["“2a. Khoản mới.”."],
            ),
        );
        assert_eq!(r[0].loi, None);
        assert_eq!(b.dieu[0].dong[4], "2a. Khoản mới.");
        assert_eq!(b.dieu[0].dong[5], "3. Khen thưởng.");
        assert_eq!(b.dieu[0].da_sua, ["x"]);
    }

    /// Sửa câu dẫn của khoản không được làm mất các điểm bên dưới.
    #[test]
    fn sua_cau_dan_giu_cac_diem() {
        let mut b = ban();
        let r = b.ap(
            "x",
            &lenh(
                "Sửa đổi, bổ sung đoạn mở đầu khoản 2 Điều 5 như sau:",
                &["“2. Chính phủ có trách nhiệm:”."],
            ),
        );
        assert_eq!(r[0].loi, None);
        assert_eq!(b.dieu[0].dong[1], "2. Chính phủ có trách nhiệm:");
        assert_eq!(b.dieu[0].dong[2], "a) Lập quy hoạch;");
    }

    /// "Điều 2. Sửa đổi một số điểm của khoản 2 Điều 5": dòng con không nhắc lại điều, khoản.
    #[test]
    fn ten_dieu_neu_pham_vi() {
        let x = DieuSua {
            so: "2",
            ten: "Sửa đổi, bổ sung một số điểm của khoản 2 Điều 5",
            dong: dong(&["1. Sửa đổi, bổ sung điểm b như sau:", "“b) Thanh tra.”."]),
            chuong: None,
        };
        let mut nhom = Vec::new();
        doc_dieu(&x, Some("goc"), true, false, &|_| None, &mut nhom);
        assert_eq!(nhom[0].lenh[0].vi_tri.nhan(), "điểm b khoản 2 Điều 5");
        assert_eq!(nhom[0].lenh[0].moi, ["b) Thanh tra."]);
    }

    #[test]
    fn dong_lenh_ban_scan() {
        assert_eq!(
            sach_ocr(
                "| 5. Sửa đổi, bổ sung Điều .19 như sau: - \"Điều 19. Không tố giác tội phạm ' \"."
            ),
            [
                "5. Sửa đổi, bổ sung Điều 19 như sau:",
                "“Điều 19. Không tố giác tội phạm"
            ]
        );
        let thuong = "2. Người nào sửa chữa nhà ở thì phải xin phép.";
        assert_eq!(sach_ocr(thuong), [thuong]);
    }

    /// Nội dung mới bị sót, chỉ còn tên điều: không được coi là xóa hết nội dung cũ.
    #[test]
    fn khong_xoa_dieu_khi_thieu_noi_dung() {
        let mut b = ban();
        let r = b.ap(
            "x",
            &lenh(
                "Sửa đổi, bổ sung Điều 5 như sau:",
                &["“Điều 5. Chính sách”."],
            ),
        );
        assert_eq!(r[0].loi, Some(LOI_TACH));
        assert_eq!(b.dieu[0].dong.len(), 5);
    }

    /// Lệnh nêu một điểm nhưng trích lại câu dẫn của khoản: chỉ điểm đó đổi, các điểm khác còn nguyên.
    #[test]
    fn trich_ca_khoan_cho_mot_diem() {
        let mut b = ban();
        let r = b.ap(
            "x",
            &lenh(
                "Sửa đổi, bổ sung điểm a khoản 2 Điều 5 như sau:",
                &["“2. Bộ có trách nhiệm:", "a) Lập, duyệt quy hoạch;”."],
            ),
        );
        assert_eq!(r[0].loi, None);
        assert_eq!(b.dieu[0].dong[2], "a) Lập, duyệt quy hoạch;");
        assert_eq!(b.dieu[0].dong[3], "b) Kiểm tra.");
        assert_eq!(b.dieu[0].dong.len(), 5);
    }

    /// Câu lệnh chỉ sửa một đoạn: báo chưa tách được, không thay cả khoản.
    #[test]
    fn sua_mot_doan_thi_bao() {
        let mut b = ban();
        let r = b.ap(
            "x",
            &lenh(
                "Sửa đổi đoạn cuối khoản 1 Điều 5 như sau:",
                &["“Mức hỗ trợ do Chính phủ quy định.”."],
            ),
        );
        assert!(r.iter().all(|x| x.loi == Some(LOI_MOT_PHAN)), "{r:?}");
        assert_eq!(b.dieu[0].dong, ban().dieu[0].dong);
    }

    /// "Bổ sung khoản 3" khi đã có khoản 3 nói chuyện khác: thêm bên cạnh, không xóa khoản cũ.
    #[test]
    fn them_trung_so_khong_xoa_khoan_cu() {
        let mut b = ban();
        let r = b.ap(
            "x",
            &lenh(
                "Bổ sung khoản 3 Điều 5 như sau:",
                &["“3. Doanh nghiệp nộp báo cáo tài chính hằng năm cho cơ quan thuế.”."],
            ),
        );
        assert_eq!((r[0].loi, &r[0].cu), (None, &None));
        assert!(b.dieu[0].dong.contains(&"3. Khen thưởng.".to_string()));
        assert_eq!(b.dieu[0].dong.len(), 6);
    }

    #[test]
    fn them_chu_vao_cuoi_khoan() {
        let mut b = ban();
        let l = Lenh {
            cau: String::new(),
            o_dieu: "1".into(),
            viec: Viec::ThemCuoi {
                them: "hằng năm".into(),
            },
            vi_tri: ViTri {
                dieu: "5".into(),
                khoan: "3".into(),
                ..ViTri::default()
            },
            canh: None,
            moi: Vec::new(),
            loi: None,
        };
        assert_eq!(b.ap("x", &[l])[0].loi, None);
        assert_eq!(b.dieu[0].dong[4], "3. Khen thưởng hằng năm.");
    }

    #[test]
    fn cum_tu_khong_co_thi_bao() {
        let mut b = ban();
        let r = b.ap(
            "x",
            &lenh(
                "Thay thế cụm từ “Tổng cục” bằng cụm từ “Cục” tại khoản 1 Điều 5",
                &[],
            ),
        );
        assert_eq!(r[0].loi, Some(LOI_KHONG_CO_CUM));
        assert_eq!(b.dieu[0].dong, ban().dieu[0].dong);
    }
}
