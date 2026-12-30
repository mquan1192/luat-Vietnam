//! Trường suy ra từ nội dung kho: lĩnh vực, quan hệ giữa các văn bản, tình trạng hiệu lực.
//!
//! Tất cả đều là phân loại tự động (theo trích yếu và điều "Hiệu lực thi hành"), không phải dữ liệu
//! chính thức của cơ quan ban hành; trang KB và web phải ghi rõ điều đó.
//! Kết quả chỉ phụ thuộc dữ liệu trong kho (không dùng ngày chạy) để CI dựng lại ra y hệt.

use crate::build::VanBan;
use crate::dich_sua::{self, Viec};
use crate::structure::Kind;
use crate::sua_doi::gap;
use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Một quan hệ có hướng giữa hai văn bản.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct QuanHe {
    /// sua_doi | huong_dan | thay_the (làm văn bản kia hết hiệu lực) | bai_bo_mot_phan
    pub loai: String,
    /// Số hiệu văn bản bên kia (rỗng nếu chỉ nhận ra theo tên).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub so_ky_hieu: String,
    /// Mã văn bản bên kia trong kho (None nếu kho chưa có).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

/// Khung lĩnh vực: 12 nhóm gom từ các chủ đề của Bộ pháp điển. Từ khóa so trên trích yếu (chữ thường).
pub const LINH_VUC: &[(&str, &[&str])] = &[
    (
        "Bộ máy nhà nước, cán bộ, công chức",
        &[
            "quốc hội",
            "chính phủ",
            "chính quyền địa phương",
            "hội đồng nhân dân",
            "cán bộ",
            "công chức",
            "viên chức",
            "thi đua",
            "khen thưởng",
            "tổ chức bộ máy",
            "đơn vị hành chính",
            "biên chế",
            "bầu cử",
            "trưng cầu",
            "chức năng, nhiệm vụ",
            "văn bản quy phạm pháp luật",
        ],
    ),
    (
        "Dân sự, gia đình, tư pháp",
        &[
            "dân sự",
            "hôn nhân",
            "gia đình",
            "hộ tịch",
            "quốc tịch",
            "công chứng",
            "chứng thực",
            "luật sư",
            "thi hành án",
            "tố tụng",
            "tòa án",
            "viện kiểm sát",
            "trợ giúp pháp lý",
            "giám định tư pháp",
            "thừa phát lại",
            "đấu giá",
            "trọng tài",
            "lý lịch tư pháp",
            "hòa giải",
        ],
    ),
    (
        "Hình sự, an ninh, quốc phòng",
        &[
            "hình sự",
            "an ninh",
            "quốc phòng",
            "công an",
            "quân đội",
            "quân sự",
            "nghĩa vụ quân sự",
            "biên giới",
            "cảnh sát",
            "phòng cháy",
            "ma túy",
            "trật tự",
            "vũ khí",
            "cơ yếu",
            "bí mật nhà nước",
            "tạm giữ",
            "tạm giam",
            "đặc xá",
            "xuất cảnh",
            "nhập cảnh",
            "cư trú",
            "căn cước",
        ],
    ),
    (
        "Doanh nghiệp, đầu tư, thương mại",
        &[
            "doanh nghiệp",
            "đầu tư",
            "thương mại",
            "cạnh tranh",
            "hợp tác xã",
            "kinh doanh",
            "xúc tiến",
            "quản lý thị trường",
            "phá sản",
            "đấu thầu",
            "xuất khẩu",
            "nhập khẩu",
            "hàng hóa",
            "thương nhân",
            "bảo vệ quyền lợi người tiêu dùng",
            "điện lực",
            "năng lượng",
            "công nghiệp",
            "hóa chất",
        ],
    ),
    (
        "Tài chính, thuế, ngân hàng",
        &[
            "thuế",
            "phí",
            "lệ phí",
            "ngân sách",
            "tài chính",
            "ngân hàng",
            "tiền tệ",
            "tín dụng",
            "kế toán",
            "kiểm toán",
            "chứng khoán",
            "kinh doanh bảo hiểm",
            "hải quan",
            "giá",
            "tài sản công",
            "nợ công",
            "kho bạc",
            "dự trữ quốc gia",
            "ngoại hối",
        ],
    ),
    (
        "Lao động, việc làm, an sinh xã hội",
        &[
            "lao động",
            "việc làm",
            "tiền lương",
            "bảo hiểm xã hội",
            "bảo hiểm y tế",
            "bảo hiểm thất nghiệp",
            "người có công",
            "trợ cấp",
            "bảo trợ xã hội",
            "an toàn, vệ sinh lao động",
            "công đoàn",
            "giáo dục nghề nghiệp",
            "người khuyết tật",
            "người cao tuổi",
            "trẻ em",
            "bình đẳng giới",
        ],
    ),
    (
        "Đất đai, xây dựng, giao thông",
        &[
            "đất đai",
            "sử dụng đất",
            "xây dựng",
            "nhà ở",
            "đô thị",
            "quy hoạch",
            "kiến trúc",
            "bất động sản",
            "giao thông",
            "đường bộ",
            "đường sắt",
            "hàng không",
            "hàng hải",
            "đường thủy",
            "vận tải",
            "phương tiện",
            "cảng",
        ],
    ),
    (
        "Tài nguyên, môi trường, nông nghiệp",
        &[
            "môi trường",
            "tài nguyên",
            "khoáng sản",
            "tài nguyên nước",
            "biển",
            "khí tượng",
            "biến đổi khí hậu",
            "nông nghiệp",
            "nông thôn",
            "thủy sản",
            "lâm nghiệp",
            "rừng",
            "trồng trọt",
            "chăn nuôi",
            "thú y",
            "bảo vệ thực vật",
            "thủy lợi",
            "đê điều",
            "phòng, chống thiên tai",
            "đa dạng sinh học",
        ],
    ),
    (
        "Giáo dục, khoa học, thông tin",
        &[
            "giáo dục",
            "đào tạo",
            "giáo viên",
            "học sinh",
            "sinh viên",
            "đại học",
            "khoa học",
            "công nghệ",
            "sở hữu trí tuệ",
            "chuyển giao công nghệ",
            "tiêu chuẩn",
            "đo lường",
            "chất lượng sản phẩm",
            "thông tin",
            "truyền thông",
            "báo chí",
            "xuất bản",
            "viễn thông",
            "bưu chính",
            "internet",
            "an toàn thông tin",
            "an ninh mạng",
            "giao dịch điện tử",
            "chuyển đổi số",
            "dữ liệu",
            "tần số",
        ],
    ),
    (
        "Y tế, dược, thực phẩm",
        &[
            "y tế",
            "khám bệnh",
            "chữa bệnh",
            "dược",
            "thuốc",
            "trang thiết bị y tế",
            "an toàn thực phẩm",
            "phòng, chống bệnh",
            "truyền nhiễm",
            "dân số",
            "hiến, lấy, ghép",
            "mỹ phẩm",
            "vắc xin",
            "dinh dưỡng",
        ],
    ),
    (
        "Văn hóa, thể thao, du lịch, dân tộc, tôn giáo",
        &[
            "văn hóa",
            "di sản",
            "thể dục",
            "thể thao",
            "du lịch",
            "điện ảnh",
            "nghệ thuật",
            "quảng cáo",
            "thư viện",
            "dân tộc",
            "tôn giáo",
            "tín ngưỡng",
            "lễ hội",
            "gia đình văn hóa",
        ],
    ),
    (
        "Đối ngoại, hội nhập",
        &[
            "điều ước quốc tế",
            "thỏa thuận quốc tế",
            "đối ngoại",
            "ngoại giao",
            "lãnh sự",
            "hội nhập",
            "người việt nam ở nước ngoài",
            "cơ quan đại diện",
            "viện trợ",
            "oda",
            "vốn vay ưu đãi",
            "hiệp định",
        ],
    ),
];

/// Gán tối đa 2 lĩnh vực theo số từ khóa khớp; không khớp gì thì để trống (web xếp "Chưa phân loại").
pub fn linh_vuc(trich_yeu: &str) -> Vec<String> {
    // "Đánh giá" không nói về giá cả.
    let t = trich_yeu.to_lowercase().replace("đánh giá", " ");
    let mut diem: Vec<(usize, usize)> = LINH_VUC
        .iter()
        .enumerate()
        .map(|(i, (_, kws))| (kws.iter().filter(|k| co_tu(&t, k)).count(), i))
        .filter(|(n, _)| *n > 0)
        .collect();
    // Nhiều từ khóa trước; hòa thì theo thứ tự khung.
    diem.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    diem.iter()
        .take(2)
        .map(|(_, i)| LINH_VUC[*i].0.to_string())
        .collect()
}

/// `k` có trong `t` như từ trọn vẹn: "giá" không khớp "giáo dục", "giám định".
fn co_tu(t: &str, k: &str) -> bool {
    let chu = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    t.match_indices(k)
        .any(|(i, m)| !chu(t[..i].chars().next_back()) && !chu(t[i + m.len()..].chars().next()))
}

/// Bậc của loại văn bản nhắc sau cùng trong `s` (chữ thường): 0 luật, 1 nghị quyết, 2 nghị định...
fn bac_nhac(s: &str) -> Option<usize> {
    const BAC: [&[&str]; 4] = [
        &["luật ", "pháp lệnh "],
        &["nghị quyết "],
        &["nghị định "],
        &["quyết định ", "thông tư ", "chỉ thị "],
    ];
    BAC.iter()
        .enumerate()
        .flat_map(|(i, ds)| ds.iter().filter_map(move |k| s.rfind(k).map(|p| (p, i))))
        .max()
        .map(|x| x.1)
}

fn re_so() -> &'static regex::Regex {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    R.get_or_init(|| {
        regex::Regex::new(r"\b\d{1,4}/(?:(?:19|20)\d{2}/)?[A-ZĐ][A-ZĐ0-9]*(?:[-/][A-ZĐ0-9]+)*")
            .unwrap()
    })
}

fn re_mot_phan() -> &'static regex::Regex {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    R.get_or_init(|| {
        regex::Regex::new(r"(?i)\b(?:điều|khoản|điểm|chương|mục|phụ lục)\s+[\dIVXLa-zđ]").unwrap()
    })
}

/// Một bản của văn bản mang tên: (ngày ban hành, mã, số hiệu).
type Ban = (Option<NaiveDate>, String, String);

/// Tên để tra của một luật, bộ luật, pháp lệnh: chữ thường, bỏ dấu, luôn mở đầu bằng loại văn bản, bỏ
/// phần trong ngoặc ở cuối. Luật sửa đổi có tên dài, hiếm khi được nhắc lại đúng nguyên văn: bỏ qua.
fn ten_luat(loai: &str, trich_yeu: &str) -> Option<String> {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        regex::Regex::new(r"\s*\([^)]*\)$|^(?:bo luat|luat|phap lenh)\s+so:?\s+\d\S*\s+").unwrap()
    });
    const DAU: [&str; 3] = ["luat ", "bo luat ", "phap lenh "];
    let loai = gap(loai);
    let g = gap(trich_yeu.trim().trim_end_matches('.'));
    let g = r.replace_all(&g, "").into_owned();
    let co_dau = DAU.iter().any(|p| g.starts_with(p));
    if !co_dau && !DAU.iter().any(|p| p.trim_end() == loai) {
        return None;
    }
    let g = if co_dau { g } else { format!("{loai} {g}") };
    (!g.contains("sua đoi") && !g.contains("bo sung") && g.chars().count() <= 130).then_some(g)
}

/// Tên Luật, Bộ luật, Pháp lệnh trong kho (xem `ten_luat`) → các văn bản mang tên đó.
struct TenLuat {
    ten: Vec<(String, Vec<Ban>)>,
}

impl TenLuat {
    fn new(docs: &[&VanBan]) -> Self {
        let mut m: HashMap<String, Vec<Ban>> = HashMap::new();
        for d in docs {
            let Some(t) = ten_luat(&d.loai, &d.trich_yeu) else {
                continue;
            };
            m.entry(t)
                .or_default()
                .push((d.ngay_ban_hanh, d.id.clone(), d.so_ky_hieu.clone()));
        }
        let mut ten: Vec<_> = m.into_iter().collect();
        // Tên dài trước để "Luật Đầu tư công" không bị nhận thành "Luật Đầu tư".
        ten.sort_by(|a, b| {
            b.0.chars()
                .count()
                .cmp(&a.0.chars().count())
                .then(a.0.cmp(&b.0))
        });
        for (_, v) in ten.iter_mut() {
            v.sort();
        }
        TenLuat { ten }
    }

    /// Văn bản được nhắc tên trong `s`, lấy bản ban hành gần nhất không sau `ngay`.
    /// Xếp theo thứ tự xuất hiện trong câu.
    fn tim(&self, s: &str, ngay: Option<NaiveDate>, bo_qua: &str) -> Vec<(String, String)> {
        let t = gap(s);
        let mut da: Vec<(usize, usize)> = Vec::new();
        let mut out: Vec<(usize, (String, String))> = Vec::new();
        for (ten, ban) in &self.ten {
            let mut from = 0;
            while let Some(p) = t[from..].find(ten.as_str()) {
                let start = from + p;
                let end = start + ten.len();
                from = end;
                if da.iter().any(|(a, b)| start < *b && end > *a) {
                    continue;
                }
                if t[end..].chars().next().is_some_and(|c| c.is_alphanumeric()) {
                    continue;
                }
                da.push((start, end));
                let chon = ban
                    .iter()
                    .rev()
                    .find(|(n, id, _)| {
                        id != bo_qua && (ngay.is_none() || n.is_none() || *n <= ngay)
                    })
                    .or_else(|| ban.iter().find(|(_, id, _)| id != bo_qua));
                if let Some((_, id, so)) = chon {
                    out.push((start, (id.clone(), so.clone())));
                }
            }
        }
        out.sort_by_key(|x| x.0);
        out.into_iter().map(|x| x.1).collect()
    }
}

/// Bậc của loại văn bản trong hệ thống (nhỏ = cao hơn); loại không rõ xếp thấp nhất.
fn bac(d: &VanBan) -> u8 {
    let so = d.so_ky_hieu.to_uppercase();
    match d.loai.as_str() {
        "Hiến pháp" => 0,
        "Bộ luật" | "Luật" => 1,
        // Nghị quyết: của Quốc hội, của Ủy ban Thường vụ Quốc hội, rồi tới Chính phủ và cơ quan khác.
        "Nghị quyết" if so.contains("UBTVQH") => 2,
        "Nghị quyết" if so.contains("QH") => 1,
        "Pháp lệnh" | "Lệnh" => 2,
        "Nghị quyết" | "Nghị định" => 3,
        "Quyết định" | "Chỉ thị" => 4,
        _ => 5,
    }
}

/// Bậc suy từ số hiệu, dùng khi văn bản được nhắc không có trong kho; không rõ thì coi là thấp nhất.
fn bac_theo_so(so: &str) -> u8 {
    let so = so.to_uppercase();
    if so.contains("UBTVQH") {
        2
    } else if so.contains("/QH") {
        1
    } else if so.contains("NĐ-CP") {
        3
    } else {
        5
    }
}

/// Sửa ngày hiệu lực khi thuộc tính của trang nguồn rõ ràng sai: để trống, ghi năm 1900, hoặc chép
/// ngày ban hành, hoặc gõ nhầm thành một ngày trước đó, trong khi điều hiệu lực của chính văn bản ghi
/// một ngày sau ngày ban hành. Nghị quyết áp dụng lùi ngày thì điều hiệu lực không ghi ngày sau, nên
/// không đổi. Các trường hợp lệch khác giữ theo nguồn (văn bản có thể có nhiều mốc hiệu lực, hoặc đã được luật khác đổi ngày).
pub fn sua_ngay_hieu_luc(d: &mut VanBan) {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    let re = R.get_or_init(|| {
        regex::Regex::new(
            r"(?i)(?:bộ luật|luật|pháp lệnh|nghị định|nghị quyết|thông tư|thông tư liên tịch|quyết định)(?: liên tịch)?(?: số \S+)? này có hiệu lực(?: thi hành)?(?: kể)? từ ngày (\d{1,2})\s?(?:tháng|/|-)\s?(\d{1,2})\s?(?:năm|/|-)\s?(\d{4})",
        )
        .unwrap()
    });
    // Không đọc được ngày nào thì giữ nguyên theo nguồn, kể cả năm 1900 (trang web đã ẩn ngày đó).
    // Văn bản cũ để trống ngày thì giữ trống: kho chưa nhận hết quan hệ thay thế thời đó, điền ngày
    // vào là văn bản bị ghi "Còn hiệu lực" (vd. Luật Đất đai 1993) trong khi thật ra chưa rõ.
    let nghi_sai = match (d.ngay_hieu_luc, d.ngay_ban_hanh) {
        (None, bh) => bh.is_some_and(|b| b.year() >= 2016),
        (Some(h), bh) => h.year() < 1945 || bh.is_some_and(|b| h <= b),
    };
    if d.loai == "Văn bản hợp nhất" || !nghi_sai {
        return;
    }
    let so_dieu = d.cau_truc.iter().filter(|n| n.kind == Kind::Dieu).count();
    let ngay = d
        .cau_truc
        .iter()
        .filter(|n| n.kind == Kind::Dieu)
        .enumerate()
        .filter(|(i, n)| la_dieu_hieu_luc(&n.tieu_de, so_dieu - i - 1))
        .flat_map(|(_, n)| n.noi_dung.iter())
        .find_map(|l| {
            let c = re.captures(l)?;
            NaiveDate::from_ymd_opt(c[3].parse().ok()?, c[2].parse().ok()?, c[1].parse().ok()?)
        });
    if let (Some(n), Some(bh)) = (ngay, d.ngay_ban_hanh) {
        // Quá 5 năm sau ngày ban hành thì nhiều khả năng đọc nhầm (chữ OCR).
        if n >= bh && n.year() - bh.year() <= 5 {
            d.ngay_hieu_luc = Some(n);
        }
    }
}

/// Điều nào được đọc để tìm văn bản bị thay thế, bãi bỏ. `tu_cuoi`: vị trí tính từ điều cuối (0 =
/// điều cuối). Tên có "hiệu lực" thì luôn đọc; các tên khác (điều khoản thi hành, tổ chức thực
/// hiện, điều không tên) chỉ đọc khi nằm ở cuối văn bản.
fn la_dieu_hieu_luc(tieu_de: &str, tu_cuoi: usize) -> bool {
    let t = tieu_de.trim().to_lowercase();
    if t.contains("hiệu lực") {
        return true;
    }
    tu_cuoi < 8
        && (t.is_empty()
            || t == "thi hành"
            || [
                "điều khoản thi hành",
                "tổ chức thực hiện",
                "tổ chức thi hành",
                "trách nhiệm thi hành",
                "điều khoản cuối cùng",
            ]
            .iter()
            .any(|k| t.contains(k)))
}

fn re_thay_the() -> &'static regex::Regex {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    R.get_or_init(|| {
        regex::Regex::new(
            r"(?:này thay thế(?: cho)?(?: các)?|thay thế(?: cho)?(?: các)?) (?:bộ luật|luật|pháp lệnh|nghị định|nghị quyết|quyết định|thông tư liên tịch|thông tư|chỉ thị|văn bản)",
        )
        .unwrap()
    })
}

fn re_muc_liet_ke() -> &'static regex::Regex {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"^(?:[a-zđ]{1,2}\)|[-+–]|\d+\.\d+\.?\s)").unwrap())
}

fn re_tu_het() -> &'static regex::Regex {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    R.get_or_init(|| {
        regex::Regex::new(
            r"(?:^|[.;:] )(?:\d+\. )?(?:bộ luật|luật|pháp lệnh|nghị định|nghị quyết|quyết định|thông tư liên tịch|thông tư) này (?:có hiệu lực(?: thi hành)?(?: kể)? từ ngày [^.;,]{3,40}? (?:và được thực hiện )?đến (?:hết )?ngày (\d{1,2})(?: tháng |[/-])(\d{1,2})(?: năm |[/-])(\d{4})|hết hiệu lực(?: thi hành)?(?: kể)? từ ngày (\d{1,2})(?: tháng |[/-])(\d{1,2})(?: năm |[/-])(\d{4}))",
        )
        .unwrap()
    })
}

/// Một quan hệ đọc từ điều hiệu lực.
struct HieuLuc {
    loai: &'static str,
    so: String,
    /// Năm ban hành ghi ngay sau số hiệu, nếu có.
    nam: Option<i32>,
    /// Câu gọi văn bản là nghị quyết (Some(true)) hay luật (Some(false)), nếu rõ.
    la_nq: Option<bool>,
    /// Ngày hết hiệu lực câu ghi riêng cho văn bản này, có thể sau ngày văn bản thay thế có hiệu lực.
    tu: Option<NaiveDate>,
}

/// "... số A ... hết hiệu lực thi hành kể từ ngày 01 tháng 4 năm 2027": ngày ghi trong cùng vế câu.
fn ngay_het(sau: &str) -> Option<NaiveDate> {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        regex::Regex::new(
            r"^[^;]*?hết hiệu lực(?: thi hành)?(?: kể)? từ ngày (\d{1,2})(?: tháng |[/-])(\d{1,2})(?: năm |[/-])(\d{4})",
        )
        .unwrap()
    });
    let sau = sau.to_lowercase();
    let c = r.captures(&sau)?;
    NaiveDate::from_ymd_opt(c[3].parse().ok()?, c[2].parse().ok()?, c[1].parse().ok()?)
}

/// Văn bản nhắc sau cùng trong `s` (chữ thường) là nghị quyết (Some(true)) hay luật (Some(false)).
fn la_nghi_quyet(s: &str) -> Option<bool> {
    match bac_nhac(s) {
        Some(0) => Some(false),
        Some(1) => Some(true),
        _ => None,
    }
}

/// Số hiệu có năm ở giữa ("43/2014/NĐ-CP") thì đủ để xác định văn bản.
fn re_co_nam() -> &'static regex::Regex {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"/(?:19|20)\d{2}/").unwrap())
}

/// Năm ban hành ghi ngay sau số hiệu: "... ngày 05 tháng 7 năm 1994", "... ngày 5/7/1994".
fn nam_sau(sau: &str) -> Option<i32> {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        regex::Regex::new(
            r"^\s*,?\s*ngày \d{1,2}(?: tháng \d{1,2} năm |[/-]\d{1,2}[/-])((?:19|20)\d{2})",
        )
        .unwrap()
    });
    r.captures(&sau.to_lowercase())
        .and_then(|c| c[1].parse().ok())
}

/// Dấu hiệu chỉ một phần văn bản bị tác động, tìm trong cụm dẫn ngay trước số hiệu.
const DAU_MOT_PHAN: [&str; 7] = [
    "quy định về",
    "nội dung",
    "cụm từ",
    "mẫu số",
    "biểu mẫu",
    "một số",
    "phụ lục",
];

const LOAI_VB: &str = r"(?:bộ luật|luật|pháp lệnh|nghị định|nghị quyết|quyết định|thông tư liên tịch|thông tư|chỉ thị)";

/// Cách cụm dẫn nhắc tới văn bản mang số hiệu đứng sau nó.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Dan {
    /// Nhắc cả văn bản: "Nghị định số ...", "Các quy định tại Thông tư số ...".
    Dau,
    /// Nhắc một phần: "Điều 5 Thông tư số ...", "... quy định tại Nghị định số ...".
    MotPhan,
    /// Số hiệu nằm trong tên của văn bản khác: "... hướng dẫn thi hành Nghị định số ...".
    Nhung,
}

/// Cụm dẫn chỉ gồm tên loại văn bản: "nghị định số", "b) thông tư liên tịch số".
fn re_dan_thuan() -> &'static regex::Regex {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    R.get_or_init(|| {
        regex::Regex::new(&format!(
            r"^(?:\d+\.\s*|[a-zđ]{{1,2}}\)\s*|[-+–]\s*)?(?:các\s+)?{LOAI_VB}(?:\s+số)?$"
        ))
        .unwrap()
    })
}

/// Số hiệu vừa đọc trong cùng dòng: vế chứa nó, vị trí kết thúc, đã hiểu là một phần hay không,
/// và có phải vì chữ "tại" (cách hiểu đó lan sang số hiệu nối liền sau).
#[derive(Clone, Copy)]
struct SoTruoc {
    /// Bậc của loại văn bản mang số này (xem `bac_nhac`).
    bac: Option<usize>,
    ve_dau: usize,
    het: usize,
    mot_phan: bool,
    tai: bool,
}

/// Trả về cách nhắc và cờ "một phần vì chữ tại".
fn phan_loai_dan(dan: &str) -> (Dan, bool) {
    static TAI: OnceLock<regex::Regex> = OnceLock::new();
    static CA: OnceLock<regex::Regex> = OnceLock::new();
    static NHUNG: OnceLock<regex::Regex> = OnceLock::new();
    let tai = TAI.get_or_init(|| {
        regex::Regex::new(&format!(r"(?:tại|trong)\s+(?:các\s+)?{LOAI_VB}(?:\s+số)?$")).unwrap()
    });
    // "Các quy định tại Nghị định số A hết hiệu lực": cả văn bản.
    let ca = CA.get_or_init(|| {
        regex::Regex::new(&format!(
            r"^(?:\d+\.\s*|[a-zđ]{{1,2}}\)\s*|[-+–]\s*)?(?:toàn bộ\s+)?(?:các\s+)?(?:quy định|nội dung)\s+(?:tại|của)\s+{LOAI_VB}(?:\s+số)?$"
        ))
        .unwrap()
    });
    let nhung = NHUNG.get_or_init(|| {
        regex::Regex::new(&format!(
            r"(?:của|thi hành|hướng dẫn|thực hiện|chi tiết|căn cứ)\s+(?:các\s+)?{LOAI_VB}(?:\s+số)?$"
        ))
        .unwrap()
    });
    if ca.is_match(dan) {
        return (Dan::Dau, false);
    }
    if tai.is_match(dan) {
        return (Dan::MotPhan, true);
    }
    if re_mot_phan().is_match(dan) || DAU_MOT_PHAN.iter().any(|k| dan.contains(k)) {
        return (Dan::MotPhan, false);
    }
    if nhung.is_match(dan) {
        return (Dan::Nhung, false);
    }
    (Dan::Dau, false)
}

/// Đọc các dòng của một điều hiệu lực. Trả về quan hệ (loại, số hiệu) và ngày văn bản tự hết
/// hiệu lực nếu điều ghi rõ. Chỉ coi là "thay_the" (làm văn bản kia hết hiệu lực toàn bộ) khi câu
/// nói rõ; nhắc điều, khoản, "quy định tại", "nội dung"... thì ghi "bai_bo_mot_phan". Vế "trừ
/// trường hợp quy định tại điều chuyển tiếp" đi kèm hầu hết các câu thay thế nên không tính là
/// một phần.
fn doc_hieu_luc(dong: &[String]) -> (Vec<HieuLuc>, Option<NaiveDate>) {
    #[derive(Clone, Copy, PartialEq)]
    enum Ke {
        Khong,
        ToanBo,
        MotPhan,
    }
    let mut out: Vec<HieuLuc> = Vec::new();
    let mut tu_het = None;
    let mut ke = Ke::Khong;
    for line in dong {
        let l = line.to_lowercase();
        if let Some(c) = re_tu_het().captures(l.trim()) {
            let g = |a: usize, b: usize| {
                c.get(a)
                    .or_else(|| c.get(b))
                    .and_then(|m| m.as_str().parse::<u32>().ok())
            };
            if let (Some(ng), Some(th), Some(nam)) = (g(1, 4), g(2, 5), g(3, 6)) {
                // "đến hết ngày 31/12": còn hiệu lực trong ngày đó; "hết hiệu lực từ ngày": hết từ hôm trước.
                let n = NaiveDate::from_ymd_opt(nam as i32, th, ng);
                tu_het = if c.get(4).is_some() {
                    n.and_then(|x| x.pred_opt())
                } else {
                    n
                };
            }
        }
        let het = l.contains("hết hiệu lực");
        let bai = l.contains("bãi bỏ");
        let thay = re_thay_the().find(&l).filter(|_| !l.contains("cụm từ"));
        let muc = re_muc_liet_ke().is_match(l.trim_start());
        let co_dau = het || bai || thay.is_some();
        if !co_dau && !(muc && ke != Ke::Khong) {
            ke = Ke::Khong;
            continue;
        }
        // Chỉ có "thay thế": số hiệu đứng trước cụm đó là văn bản đang nói, không phải văn bản bị thay.
        // Vị trí tính trên chuỗi chữ thường; chữ hoa tiếng Việt cùng độ dài byte với chữ thường.
        let tu = match thay {
            Some(m) if !het && !bai && l.len() == line.len() => m.start(),
            _ => 0,
        };
        // Số hiệu đứng trước trong cùng vế: (đầu vế, đã coi là một phần). Số hiệu nối tiếp bằng
        // "và", "," thừa hưởng cách hiểu của số đứng trước.
        let mut truoc_so: Option<SoTruoc> = None;
        for m in re_so().find_iter(line) {
            if m.start() < tu {
                continue;
            }
            // Vế câu chứa số hiệu (tách theo dấu ";").
            let ve_dau = line[..m.start()].rfind(';').map(|i| i + 1).unwrap_or(0);
            let ve = &line[ve_dau..m.start()];
            let ve_l = ve.to_lowercase();
            // "Luật X số A đã được sửa đổi, bổ sung theo Luật số B, C..." : B, C là luật sửa
            // đổi được liệt kê kèm, không phải văn bản bị làm hết hiệu lực.
            // "theo Nghị định số X" là căn cứ của điều đang nói ("giấy phép cấp theo ..."), trừ "ban
            // hành kèm theo" (phụ lục, quy chế của chính văn bản đó).
            if ve_l.contains("sửa đổi")
                || ve_l.contains("bổ sung")
                || ve_l.replace("kèm theo ", "").contains(" theo ")
            {
                continue;
            }
            // Cụm dẫn ngay trước số hiệu: phần sau dấu nối gần nhất. Tên của văn bản đứng trước
            // (thường có "quy định về", "một số điều") nằm ngoài cụm này nên không gây nhầm.
            let dan_dau = [", ", " và ", ": ", ") ", ". "]
                .iter()
                .filter_map(|k| ve_l.rfind(k).map(|i| i + k.len()))
                .max()
                .unwrap_or(0);
            let dan = ve_l[dan_dau..].trim();
            let cung_ve = truoc_so.filter(|t| t.ve_dau == ve_dau);
            // "Nghị quyết số A về việc thi hành Bộ luật Hình sự số B hết hiệu lực": B nằm trong tên
            // của A. Nhận ra vì B thuộc loại cao hơn A và đứng sau chữ "về" trong tên A.
            if let Some(t) = cung_ve {
                let trong = line[t.het..m.start()].to_lowercase();
                if trong.contains(" về ") && bac_nhac(&trong).zip(t.bac).is_some_and(|(b, a)| b < a)
                {
                    continue;
                }
            }
            let bac_so = bac_nhac(&ve_l);
            // Số hiệu đứng sát số trước ("... tại Nghị định số A và Nghị định số B"): cùng cách hiểu.
            let sat = cung_ve.filter(|t| line[t.het..m.start()].chars().count() <= 30);
            let (mut cach, mut tai) = if dan.is_empty() || dan == "số" {
                (Dan::Dau, false)
            } else {
                phan_loai_dan(dan)
            };
            if cach == Dan::Dau && (dan.is_empty() || dan == "số" || re_dan_thuan().is_match(dan))
            {
                if let Some(t) = sat.filter(|t| t.mot_phan && t.tai) {
                    cach = Dan::MotPhan;
                    tai = t.tai;
                }
            }
            if cach == Dan::Nhung {
                continue;
            }
            // Trong dòng có dấu hiệu: "bãi bỏ" mà không nói "hết hiệu lực" chỉ là toàn bộ khi ngay
            // sau đó là tên loại văn bản ("Bãi bỏ Thông tư số ..."), hoặc số hiệu nối tiếp một số
            // đã hiểu là toàn bộ. Dòng liệt kê thì theo câu dẫn.
            let bai_toan_bo = ve_l
                .rfind("bãi bỏ")
                .map(|i| ve_l[i + "bãi bỏ".len()..].chars().count() <= 40)
                .unwrap_or(false)
                || cung_ve.is_some_and(|t| !t.mot_phan);
            let nen_toan_bo = if co_dau {
                het || thay.is_some() || (bai && bai_toan_bo)
            } else {
                ke == Ke::ToanBo
            };
            let mot_phan = !nen_toan_bo || cach == Dan::MotPhan;
            truoc_so = Some(SoTruoc {
                bac: bac_so,
                ve_dau,
                het: m.end(),
                mot_phan,
                tai: tai && cach == Dan::MotPhan,
            });
            let loai = if mot_phan {
                "bai_bo_mot_phan"
            } else {
                "thay_the"
            };
            let so = m.as_str().to_string();
            if !out.iter().any(|x| x.so == so) {
                let sau = &line[m.end()..];
                out.push(HieuLuc {
                    loai,
                    so,
                    nam: nam_sau(sau),
                    la_nq: la_nghi_quyet(&ve_l),
                    tu: ngay_het(sau),
                });
            }
        }
        // Câu dẫn kết thúc bằng ":" thì các dòng liệt kê sau đó thuộc về nó.
        if co_dau {
            ke = if !l.trim_end().ends_with(':') {
                Ke::Khong
            } else if l.contains("cụm từ") || l.contains("nội dung sau") {
                Ke::MotPhan
            } else {
                Ke::ToanBo
            };
        }
    }
    (out, tu_het)
}

/// Điền linh_vuc, quan_he, bi_tac_dong, tinh_trang cho `docs`.
/// `ngoai`: văn bản ở tập khác (vd. phần trong git khi dựng gói) để nhận ra đích của quan hệ;
/// quan hệ ngược (bi_tac_dong) chỉ tính trong `docs` để kết quả không phụ thuộc tập kia.
/// Trả về ngày hết hiệu lực muộn nhất suy được cho từng văn bản đã hết (theo id).
pub fn dien(
    docs: &mut [VanBan],
    ngoai: &[VanBan],
    moc: Option<NaiveDate>,
) -> HashMap<String, NaiveDate> {
    // Số hiệu → các văn bản mang số đó (kèm năm ban hành). Số hiệu kiểu cũ không có năm ("61/CP")
    // lặp lại mỗi năm, nên phải có năm trong câu viện dẫn mới biết là văn bản nào.
    let mut so_map: HashMap<String, Vec<(String, Option<i32>, bool)>> = HashMap::new();
    for d in ngoai.iter().chain(docs.iter()) {
        if !d.so_ky_hieu.is_empty() {
            so_map
                .entry(crate::thieu::norm(&d.so_ky_hieu))
                .or_default()
                .push((
                    d.id.clone(),
                    d.ngay_ban_hanh.map(|n| n.year()),
                    d.loai == "Nghị quyết",
                ));
        }
    }
    let ten = {
        let all: Vec<&VanBan> = ngoai.iter().chain(docs.iter()).collect();
        TenLuat::new(&all)
    };
    // `la_nq`: câu viện dẫn gọi văn bản là nghị quyết (Some(true)), luật (Some(false)) hay không rõ. Luật
    // và nghị quyết của Quốc hội đánh số riêng nên trùng số: 97/2015/QH13 vừa là Luật Phí và lệ phí vừa
    // là nghị quyết về chất vấn.
    let tra_so = |so: &str, nam: Option<i32>, la_nq: Option<bool>| -> Option<String> {
        let cung_so = so_map.get(&crate::thieu::norm(so))?;
        // Câu không nói rõ mà có cả hai thì lấy Luật.
        let la_nq = la_nq.or_else(|| cung_so.iter().any(|x| !x.2).then_some(false));
        let mut ds = cung_so
            .iter()
            .filter(|x| !so.contains("/QH") || la_nq.is_none_or(|n| n == x.2));
        if re_co_nam().is_match(so) {
            return ds.next().map(|x| x.0.clone());
        }
        let nam = nam?;
        ds.find(|x| x.1 == Some(nam)).map(|x| x.0.clone())
    };

    let bac_id: HashMap<String, u8> = ngoai
        .iter()
        .chain(docs.iter())
        .map(|d| (d.id.clone(), bac(d)))
        .collect();

    let ngay_id: HashMap<String, NaiveDate> = ngoai
        .iter()
        .chain(docs.iter())
        .filter_map(|d| Some((d.id.clone(), d.ngay_ban_hanh?)))
        .collect();

    // (văn bản mới, văn bản cũ) → ngày hết hiệu lực ghi riêng cho văn bản cũ.
    let mut het_rieng: HashMap<(String, String), NaiveDate> = HashMap::new();
    let mut tu_het_ds: Vec<Option<NaiveDate>> = Vec::with_capacity(docs.len());
    for d in docs.iter_mut() {
        d.linh_vuc = linh_vuc(&d.trich_yeu);
        let mut qh: Vec<QuanHe> = Vec::new();
        // Ngày văn bản tự hết hiệu lực, nếu điều hiệu lực ghi rõ ("đến hết ngày ...").
        let mut tu_het: Option<NaiveDate> = None;
        let rieng = crate::thieu::norm(&d.so_ky_hieu);
        let them = |loai: &str, so: String, id: Option<String>, qh: &mut Vec<QuanHe>| {
            if (!so.is_empty() && crate::thieu::norm(&so) == rieng)
                || id.as_deref() == Some(d.id.as_str())
            {
                return;
            }
            let q = QuanHe {
                loai: loai.into(),
                so_ky_hieu: so,
                id,
            };
            if !qh.contains(&q) {
                qh.push(q);
            }
        };
        // Văn bản hợp nhất nhắc lại điều hiệu lực của các văn bản gốc: không suy quan hệ từ nó.
        if d.loai != "Văn bản hợp nhất" {
            let ty = d.trich_yeu.to_lowercase();
            let loai_ty = if ty.contains("sửa đổi") || ty.contains("bổ sung một số") {
                Some("sua_doi")
            } else if ty.contains("hướng dẫn") || ty.contains("quy định chi tiết") {
                Some("huong_dan")
            } else {
                None
            };
            if let Some(l) = loai_ty {
                for m in re_so().find_iter(&d.trich_yeu) {
                    let so = m.as_str().to_string();
                    let id = tra_so(
                        &so,
                        nam_sau(&d.trich_yeu[m.end()..]),
                        la_nghi_quyet(&d.trich_yeu[..m.start()].to_lowercase()),
                    );
                    them(l, so, id, &mut qh);
                }
                for (id, so) in ten.tim(&d.trich_yeu, d.ngay_ban_hanh, &d.id) {
                    them(l, so, Some(id), &mut qh);
                }
            }
            // Điều hiệu lực, điều khoản thi hành: văn bản bị thay thế, bãi bỏ; ngày tự hết hiệu lực.
            let so_dieu = d.cau_truc.iter().filter(|n| n.kind == Kind::Dieu).count();
            let mut thu = 0;
            for n in d.cau_truc.iter().filter(|n| n.kind == Kind::Dieu) {
                thu += 1;
                if !la_dieu_hieu_luc(&n.tieu_de, so_dieu - thu) {
                    continue;
                }
                let (ds, het) = doc_hieu_luc(&n.noi_dung);
                for h in ds {
                    let id = tra_so(&h.so, h.nam, h.la_nq);
                    if let (Some(id), Some(tu)) = (&id, h.tu) {
                        het_rieng.insert((d.id.clone(), id.clone()), tu);
                    }
                    them(h.loai, h.so, id, &mut qh);
                }
                if het.is_some() {
                    tu_het = het;
                }
            }
            // Tên điều và câu lệnh: "Điều 3. Sửa đổi, bổ sung một số điều của Luật ...", danh sách văn
            // bản bị bãi bỏ. Chỉ thêm khi câu trên chưa cho biết quan hệ với văn bản đó.
            for x in dich_sua::doc(&d.cau_truc) {
                let (so, id) = if x.so.is_empty() {
                    match ten.tim(&x.truoc, d.ngay_ban_hanh, &d.id).into_iter().next() {
                        Some((id, so)) => (so, Some(id)),
                        None => continue,
                    }
                } else {
                    let id = tra_so(
                        &x.so,
                        nam_sau(&x.sau),
                        la_nghi_quyet(&x.truoc.to_lowercase()),
                    );
                    (x.so, id)
                };
                // Không sửa, bãi bỏ được văn bản ban hành sau mình: số hiệu bị đọc sai.
                if id.as_ref().and_then(|i| ngay_id.get(i)) > d.ngay_ban_hanh.as_ref() {
                    continue;
                }
                let khoa = crate::thieu::norm(&so);
                let co = |ds: &[&str]| {
                    qh.iter().any(|q| {
                        ds.contains(&q.loai.as_str())
                            && (id.is_some() && q.id == id
                                || crate::thieu::norm(&q.so_ky_hieu) == khoa)
                    })
                };
                let loai = match x.viec {
                    Viec::Sua if !co(&["sua_doi", "thay_the"]) => "sua_doi",
                    Viec::BoMotPhan if !co(&["sua_doi", "thay_the", "bai_bo_mot_phan"]) => {
                        "bai_bo_mot_phan"
                    }
                    Viec::BoCa if !co(&["thay_the"]) => "thay_the",
                    _ => continue,
                };
                them(loai, so, id, &mut qh);
            }
        }
        // Văn bản cấp dưới không sửa, không bãi bỏ được luật hay nghị định. Trích yếu dạng "sửa đổi
        // nghị định quy định chi tiết Luật X" nhắc tên luật mà nghị định hướng dẫn, không phải sửa luật.
        let huong_dan = ["chi tiết", "hướng dẫn"]
            .iter()
            .any(|k| d.trich_yeu.to_lowercase().contains(k));
        let bac_d = bac(d);
        let mut qh: Vec<QuanHe> = qh
            .into_iter()
            .filter_map(|mut q| {
                let cao_hon = match q.id.as_ref().and_then(|id| bac_id.get(id)) {
                    Some(b) => *b,
                    None => bac_theo_so(&q.so_ky_hieu),
                };
                if q.loai == "huong_dan" || bac_d < 3 || cao_hon > 3 || cao_hon >= bac_d {
                    return Some(q);
                }
                if q.loai == "sua_doi" && huong_dan {
                    q.loai = "huong_dan".into();
                    return Some(q);
                }
                None
            })
            .collect();
        qh.sort();
        qh.dedup();
        d.quan_he = qh;
        d.bi_tac_dong.clear();
        tu_het_ds.push(tu_het);
    }

    // Quan hệ ngược trong cùng tập.
    let idx: HashMap<String, usize> = docs
        .iter()
        .enumerate()
        .map(|(i, d)| (d.id.clone(), i))
        .collect();
    let mut nguoc: Vec<(usize, QuanHe, Option<NaiveDate>)> = Vec::new();
    for d in docs.iter() {
        for q in &d.quan_he {
            if let Some(&j) = q.id.as_ref().and_then(|id| idx.get(id)) {
                nguoc.push((
                    j,
                    QuanHe {
                        loai: q.loai.clone(),
                        so_ky_hieu: d.so_ky_hieu.clone(),
                        id: Some(d.id.clone()),
                    },
                    d.ngay_hieu_luc
                        .or(d.ngay_ban_hanh)
                        .max(het_rieng.get(&(d.id.clone(), docs[j].id.clone())).copied()),
                ));
            }
        }
    }
    // Văn bản đã hết hiệu lực và ngày hết muộn nhất, nếu biết.
    let mut het: HashMap<usize, Option<NaiveDate>> = HashMap::new();
    // Văn bản tự ghi ngày hết hiệu lực và ngày đó đã qua.
    for (i, h) in tu_het_ds.iter().enumerate() {
        if let (Some(h), Some(m)) = (h, moc) {
            if *h < m {
                het.insert(i, Some(*h));
            }
        }
    }
    for (j, q, hl) in nguoc {
        // Văn bản cấp dưới không làm hết hiệu lực văn bản cấp trên; văn bản ban hành trước không
        // thay thế văn bản ban hành sau. Gặp thì coi là nhận nhầm, không đổi tình trạng.
        let hop_le = q.id.as_ref().and_then(|id| idx.get(id)).is_none_or(|&i| {
            bac(&docs[i]) <= bac(&docs[j])
                && match (docs[i].ngay_ban_hanh, docs[j].ngay_ban_hanh) {
                    (Some(a), Some(b)) => a >= b,
                    _ => true,
                }
        });
        if q.loai == "thay_the" && hop_le && (moc.is_none() || hl.is_none() || hl <= moc) {
            let e = het.entry(j).or_default();
            *e = hl.max(*e);
        }
        let v = &mut docs[j].bi_tac_dong;
        if !v.contains(&q) {
            v.push(q);
        }
    }
    for (i, d) in docs.iter_mut().enumerate() {
        d.bi_tac_dong.sort();
        d.tinh_trang = if het.contains_key(&i) {
            "het_hieu_luc".into()
        } else {
            match (d.ngay_hieu_luc, moc) {
                (Some(h), Some(m)) if h > m => "chua_co_hieu_luc".into(),
                (Some(_), _) => "con_hieu_luc".into(),
                _ => String::new(),
            }
        };
    }
    het.into_iter()
        .filter_map(|(i, n)| Some((docs[i].id.clone(), n?)))
        .collect()
}

/// Nhãn tiếng Việt của loại quan hệ (chiều đi, chiều về).
pub fn nhan(loai: &str) -> (&'static str, &'static str) {
    match loai {
        "sua_doi" => ("Sửa đổi, bổ sung", "Được sửa đổi, bổ sung bởi"),
        "huong_dan" => ("Hướng dẫn, quy định chi tiết", "Được hướng dẫn bởi"),
        "thay_the" => ("Làm hết hiệu lực", "Bị làm hết hiệu lực bởi"),
        "hop_nhat" => ("Hợp nhất từ", "Được hợp nhất trong"),
        "bai_bo_mot_phan" => ("Bãi bỏ một phần", "Bị bãi bỏ một phần bởi"),
        _ => ("Liên quan", "Liên quan"),
    }
}

pub fn nhan_tinh_trang(t: &str) -> &'static str {
    match t {
        "het_hieu_luc" => "Hết hiệu lực",
        "chua_co_hieu_luc" => "Chưa có hiệu lực",
        "con_hieu_luc" => "Còn hiệu lực",
        _ => "Chưa rõ",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phan_linh_vuc() {
        assert_eq!(linh_vuc("Luật Đất đai")[0], "Đất đai, xây dựng, giao thông");
        assert!(linh_vuc("Nghị định quy định về thuế giá trị gia tăng")
            .contains(&"Tài chính, thuế, ngân hàng".to_string()));
        assert!(linh_vuc("về việc phê chuẩn kết quả").is_empty());
    }

    /// Nghị định nhắc tên luật trong trích yếu thì hướng dẫn luật đó, không phải sửa luật.
    #[test]
    fn nghi_dinh_khong_sua_luat() {
        let vb = |id: &str, so: &str, loai: &str, ty: &str| -> VanBan {
            serde_json::from_value(serde_json::json!({
                "id": id, "so_ky_hieu": so, "loai": loai, "co_quan": "", "trich_yeu": ty,
                "nguoi_ky": "", "kb_path": "", "so_dieu": 0, "cau_truc": [],
                "nguon": {"ten": "", "url": "", "fetched_at": "2026-01-01T00:00:00Z", "page_sha256": "", "files": []},
            }))
            .unwrap()
        };
        let mut ds = vec![
            vb("l", "31/2024/QH15", "Luật", "Luật Đất đai"),
            vb("l2", "43/2024/QH15", "Luật", "Luật sửa đổi, bổ sung một số điều của Luật số 31/2024/QH15"),
            vb("n1", "102/2024/NĐ-CP", "Nghị định", "Nghị định quy định về đất"),
            vb(
                "n2",
                "49/2026/NĐ-CP",
                "Nghị định",
                "Nghị định sửa đổi, bổ sung một số điều của Nghị định số 102/2024/NĐ-CP quy định chi tiết Luật số 31/2024/QH15",
            ),
            vb("n3", "50/2026/NĐ-CP", "Nghị định", "Nghị định sửa đổi thủ tục nêu tại Luật số 31/2024/QH15"),
        ];
        super::dien(&mut ds, &[], None);
        let qh = |i: usize| -> Vec<(&str, &str)> {
            ds[i]
                .quan_he
                .iter()
                .map(|q| (q.loai.as_str(), q.so_ky_hieu.as_str()))
                .collect()
        };
        assert_eq!(qh(1), [("sua_doi", "31/2024/QH15")]);
        assert_eq!(
            qh(3),
            [("huong_dan", "31/2024/QH15"), ("sua_doi", "102/2024/NĐ-CP")]
        );
        assert!(qh(4).is_empty());
    }

    #[test]
    fn sua_ngay_hieu_luc_theo_dieu_cuoi() {
        let ngay = |s: &str| s.parse::<NaiveDate>().ok();
        let sua = |loai: &str, bh: &str, hl: &str, cau: &str| {
            let mut d: VanBan = serde_json::from_value(serde_json::json!({
                "id": "x", "so_ky_hieu": "1/2024/QH15", "loai": loai, "co_quan": "QUỐC HỘI",
                "trich_yeu": "Luật thử", "nguoi_ky": "", "kb_path": "", "so_dieu": 1,
                "nguon": {"ten": "", "url": "", "fetched_at": "2026-01-01T00:00:00Z", "page_sha256": "", "files": []},
                "cau_truc": [{"kind": "dieu", "so": "1", "tieu_de": "Hiệu lực thi hành", "noi_dung": [cau]}],
            }))
            .unwrap();
            d.ngay_ban_hanh = ngay(bh);
            d.ngay_hieu_luc = ngay(hl);
            super::sua_ngay_hieu_luc(&mut d);
            d.ngay_hieu_luc
        };
        let cau = "1. Luật này có hiệu lực thi hành từ ngày 01 tháng 7 năm 2025.";
        // Nguồn chép ngày ban hành, ghi 1900, để trống hoặc gõ nhầm năm (Bộ luật Hình sự
        // 36/2026/QH16): lấy ngày trong điều hiệu lực.
        for hl in ["2024-06-29", "1900-01-01", "", "2024-01-07"] {
            assert_eq!(
                sua("Luật", "2024-06-29", hl, cau),
                ngay("2025-07-01"),
                "{hl}"
            );
        }
        // Áp dụng lùi ngày thật: điều hiệu lực cũng ghi ngày trước ngày ban hành.
        assert_eq!(
            sua(
                "Nghị quyết",
                "2024-06-29",
                "2024-06-01",
                "Nghị quyết này có hiệu lực từ ngày 01 tháng 6 năm 2024."
            ),
            ngay("2024-06-01")
        );
        // Nguồn ghi ngày khác: giữ theo nguồn. Không đọc được ngày: giữ nguyên.
        assert_eq!(
            sua("Luật", "2024-06-29", "2025-01-01", cau),
            ngay("2025-01-01")
        );
        assert_eq!(
            sua("Luật", "2024-06-29", "1900-01-01", "Không ghi."),
            ngay("1900-01-01")
        );
        // Văn bản hợp nhất, văn bản cũ để trống ngày, ngày quá xa: không sửa.
        assert_eq!(
            sua("Văn bản hợp nhất", "2024-06-29", "1900-01-01", cau),
            ngay("1900-01-01")
        );
        let cu = "Luật này có hiệu lực từ ngày 15 tháng 10 năm 1993.";
        assert_eq!(sua("Luật", "1993-07-14", "", cu), None);
        assert_eq!(sua("Luật", "2017-06-29", "", cau), None);
    }

    fn hl(dong: &[&str]) -> Vec<(&'static str, String)> {
        let v: Vec<String> = dong.iter().map(|x| x.to_string()).collect();
        doc_hieu_luc(&v)
            .0
            .into_iter()
            .map(|h| (h.loai, h.so))
            .collect()
    }

    #[test]
    fn ngay_het_rieng_va_loai_van_ban() {
        let h = &doc_hieu_luc(&["4. Nghị quyết số 98/2023/QH15 ngày 24 tháng 6 năm 2023 của Quốc hội về thí điểm một số cơ chế hết hiệu lực thi hành kể từ ngày 01 tháng 4 năm 2027, trừ khoản 9 Điều 5.".to_string()]).0[0];
        assert_eq!(
            (h.loai, h.la_nq, h.tu),
            ("thay_the", Some(true), NaiveDate::from_ymd_opt(2027, 4, 1))
        );
        let h = &doc_hieu_luc(&["2. Luật Thanh tra số 11/2022/QH15 hết hiệu lực kể từ ngày Luật này có hiệu lực thi hành.".to_string()]).0[0];
        assert_eq!((h.la_nq, h.tu), (Some(false), None));
    }

    #[test]
    fn doc_dieu_hieu_luc() {
        let tt = |s: &str| ("thay_the", s.to_string());
        let mp = |s: &str| ("bai_bo_mot_phan", s.to_string());
        // "hết hiệu lực", kèm vế "trừ trường hợp chuyển tiếp": vẫn là thay thế.
        assert_eq!(
            hl(&["2. Luật Thanh tra số 11/2022/QH15 hết hiệu lực kể từ ngày Luật này có hiệu lực thi hành, trừ quy định tại khoản 1 và khoản 3 Điều 64 của Luật này."]),
            [tt("11/2022/QH15")]
        );
        // "thay thế" không kèm "hết hiệu lực".
        assert_eq!(
            hl(&["2. Nghị định này thay thế Nghị định số 103/2012/NĐ-CP ngày 04 tháng 12 năm 2012 của Chính phủ quy định mức lương tối thiểu vùng."]),
            [tt("103/2012/NĐ-CP")]
        );
        // "Thay thế cụm từ ... của Luật số ...": không phải thay thế văn bản.
        assert!(hl(&["3. Thay thế cụm từ “doanh nghiệp nhà nước” bằng cụm từ “doanh nghiệp” tại điểm m khoản 1 Điều 35 của Luật Ngân sách nhà nước số 83/2015/QH13."]).is_empty());
        // Luật sửa đổi được liệt kê kèm không bị coi là hết hiệu lực.
        assert_eq!(
            hl(&["2. Luật Đầu tư công số 39/2019/QH14 đã được sửa đổi, bổ sung theo Luật số 64/2020/QH14, Luật số 72/2020/QH14 hết hiệu lực kể từ ngày Luật này có hiệu lực thi hành."]),
            [tt("39/2019/QH14")]
        );
        // Chỉ một phần: nhắc điều, khoản; "nội dung ... quy định tại"; "các quy định về ... tại A và B".
        assert_eq!(
            hl(&["3. Điều 8 và Mục 2 Phụ lục II ban hành kèm theo Nghị định số 128/2025/NĐ-CP ngày 11 tháng 6 năm 2025 của Chính phủ hết hiệu lực thi hành kể từ ngày Nghị định này có hiệu lực."]),
            [mp("128/2025/NĐ-CP")]
        );
        assert_eq!(
            hl(&["2. Nội dung về lao động nước ngoài làm việc tại Việt Nam quy định tại Nghị định số 152/2020/NĐ-CP ngày 30 tháng 12 năm 2020 của Chính phủ hết hiệu lực."]),
            [mp("152/2020/NĐ-CP")]
        );
        assert_eq!(
            hl(&["b) Trừ trường hợp quy định tại điểm a khoản 2 Điều 2 Nghị định này, các quy định về tổng đại lý tại Nghị định số 95/2021/NĐ-CP và Nghị định số 83/2014/NĐ-CP hết hiệu lực thi hành kể từ ngày Nghị định này có hiệu lực."]),
            [mp("95/2021/NĐ-CP"), mp("83/2014/NĐ-CP")]
        );
        // "Các quy định tại Nghị định số A ... hết hiệu lực": cả văn bản; số nhắc kèm điều, khoản thì một phần.
        assert_eq!(
            hl(&["2. Các quy định tại Nghị định số 44/2017/NĐ-CP ngày 14 tháng 4 năm 2017 của Chính phủ quy định mức đóng bảo hiểm xã hội bắt buộc vào Quỹ bảo hiểm tai nạn lao động, bệnh nghề nghiệp và điểm b khoản 1 Điều 13 Nghị định số 143/2018/NĐ-CP ngày 15 tháng 10 năm 2018 của Chính phủ hết hiệu lực."]),
            [tt("44/2017/NĐ-CP"), mp("143/2018/NĐ-CP")]
        );
        // Tên của văn bản đứng trước ("quy định về đường ngang") không làm văn bản sau thành một phần.
        assert_eq!(
            hl(&["2. Thông tư số 62/2015/TT-BGTVT ngày 04 tháng 11 năm 2015 của Bộ trưởng Bộ Giao thông vận tải quy định về đường ngang và Thông tư số 80/2015/TT-BGTVT ngày 11 tháng 12 năm 2015 của Bộ trưởng Bộ Giao thông vận tải quy định về việc cấp giấy phép hết hiệu lực kể từ ngày Thông tư này có hiệu lực thi hành."]),
            [tt("62/2015/TT-BGTVT"), tt("80/2015/TT-BGTVT")]
        );
        // Danh sách điều của văn bản đầu không lan sang các văn bản liệt kê sau.
        assert_eq!(
            hl(&["2. Các Điều 14, 15, 16 Chương 3 Nghị định số 178/2004/NĐ-CP ngày 15 tháng 10 năm 2004 quy định chi tiết thi hành một số điều của Pháp lệnh phòng, chống mại dâm, Nghị định số 110/2009/NĐ-CP ngày 10 tháng 12 năm 2009 quy định xử phạt vi phạm hành chính trong lĩnh vực phòng, chống bạo lực gia đình, Nghị định số 73/2010/NĐ-CP ngày 12 tháng 7 năm 2010 hết hiệu lực kể từ ngày Nghị định này có hiệu lực."]),
            [mp("178/2004/NĐ-CP"), tt("110/2009/NĐ-CP"), tt("73/2010/NĐ-CP")]
        );
        // Số hiệu nằm trong tên văn bản khác ("hướng dẫn một số điều của Nghị định số ...") bị bỏ qua;
        // câu dẫn có ":" áp cho các dòng liệt kê sau, dòng thường thì thôi.
        assert_eq!(
            hl(&[
                "2. Các quy định sau hết hiệu lực kể từ ngày 01 tháng 7 năm 2024:",
                "a) Thông tư số 38/2014/TT-BTC ngày 28/3/2014 của Bộ trưởng Bộ Tài chính hướng dẫn thi hành Nghị định số 89/2013/NĐ-CP ngày 06 tháng 8 năm 2013 của Chính phủ;",
                "b) Điều 2 của Thông tư số 76/2020/TT-BTC ngày 14/8/2020 của Bộ trưởng Bộ Tài chính;",
                "c) Thông tư số 323/2016/TT-BTC ngày 16/12/2016 của Bộ trưởng Bộ Tài chính quy định về kiểm tra, giám sát.",
                "3. Trường hợp văn bản dẫn chiếu tại Thông tư số 01/2020/TT-BTC được thay thế thì thực hiện theo văn bản mới.",
            ]),
            [
                tt("38/2014/TT-BTC"),
                mp("76/2020/TT-BTC"),
                tt("323/2016/TT-BTC")
            ]
        );
        // "Bãi bỏ Thông tư số ...": cả văn bản; "Bãi bỏ Điều 5 Thông tư số ...": một phần.
        assert_eq!(
            hl(&["2. Bãi bỏ Thông tư số 12/2010/TT-BYT ngày 29 tháng 4 năm 2010 và Thông tư số 04/2011/TT-BYT; bãi bỏ Điều 5 Thông tư số 30/2012/TT-BYT."]),
            [
                tt("12/2010/TT-BYT"),
                tt("04/2011/TT-BYT"),
                mp("30/2012/TT-BYT")
            ]
        );
    }

    #[test]
    fn van_ban_tu_het_hieu_luc() {
        let ngay = |s: &str| doc_hieu_luc(&[s.to_string()]).1;
        let d = |y, m, dd| NaiveDate::from_ymd_opt(y, m, dd);
        assert_eq!(
            ngay("1. Nghị quyết này có hiệu lực thi hành kể từ ngày 01 tháng 5 năm 2026 đến hết ngày 30 tháng 6 năm 2026. Từ ngày 01 tháng 7 năm 2026, mức thuế trở lại như cũ."),
            d(2026, 6, 30)
        );
        assert_eq!(
            ngay("Thông tư này có hiệu lực kể từ ngày 01 tháng 7 năm 2023 đến ngày 31 tháng 12 năm 2023."),
            d(2023, 12, 31)
        );
        assert_eq!(
            ngay("1. Nghị quyết này có hiệu lực thi hành từ ngày 28 tháng 11 năm 2023 và được thực hiện đến hết ngày 30 tháng 6 năm 2025."),
            d(2025, 6, 30)
        );
        // Chỉ một điều, một quy định có thời hạn: không phải cả văn bản.
        assert_eq!(
            ngay("3. Điều 56 của Luật này có hiệu lực thi hành từ ngày Luật này được thông qua đến hết ngày 28 tháng 02 năm 2026."),
            None
        );
        assert_eq!(
            ngay("2. Quy định tại Điều 2 Thông tư này hết hiệu lực thi hành kể từ ngày 01 tháng 6 năm 2026."),
            None
        );
    }

    #[test]
    fn dieu_nao_duoc_doc() {
        assert!(la_dieu_hieu_luc("Hiệu lực thi hành", 40));
        assert!(la_dieu_hieu_luc("Điều khoản thi hành", 0));
        assert!(la_dieu_hieu_luc("", 2));
        // Điều giữa văn bản có chữ "thi hành" không phải điều hiệu lực.
        assert!(!la_dieu_hieu_luc("Điều khoản thi hành", 30));
        assert!(!la_dieu_hieu_luc("Thi hành quyết định xử phạt", 1));
    }

    #[test]
    fn nam_cua_so_hieu_cu() {
        assert_eq!(
            nam_sau(" ngày 09 tháng 5 năm 1996 của Chính phủ"),
            Some(1996)
        );
        assert_eq!(nam_sau(" ngày 20/1/1995"), Some(1995));
        assert_eq!(nam_sau(" của Chính phủ ngày 20/1/1995"), None);
        assert!(re_co_nam().is_match("43/2014/NĐ-CP") && !re_co_nam().is_match("30/CP"));
    }

    /// Số hiệu nằm trong tên của văn bản hết hiệu lực không phải là văn bản hết hiệu lực.
    #[test]
    fn so_trong_ten_van_ban_het_hieu_luc() {
        let (ds, _) = doc_hieu_luc(&["2. Nghị quyết số 109/2015/QH13 ngày 27 tháng 11 năm 2015 của Quốc hội về việc thi hành Bộ luật Hình sự số 100/2015/QH13 và Nghị quyết số 144/2016/QH13 ngày 29 tháng 6 năm 2016 của Quốc hội về việc lùi hiệu lực thi hành của Bộ luật Hình sự số 100/2015/QH13, Bộ luật Tố tụng hình sự số 101/2015/QH13, Luật Thi hành tạm giữ, tạm giam số 94/2015/QH13 hết hiệu lực kể từ ngày Nghị quyết này có hiệu lực thi hành.".to_string()]);
        let so: Vec<&str> = ds.iter().map(|x| x.so.as_str()).collect();
        assert_eq!(so, ["109/2015/QH13", "144/2016/QH13"]);
        // Liệt kê các văn bản cùng loại thì mọi số đều tính.
        let (ds, _) = doc_hieu_luc(&[
            "Nghị định số 1/2010/NĐ-CP về phí, Nghị định số 2/2011/NĐ-CP về giá hết hiệu lực."
                .to_string(),
        ]);
        assert_eq!(ds.len(), 2);
    }

    #[test]
    fn gia_khong_khop_giao_duc() {
        assert_eq!(linh_vuc("Quy định về giáo dục phổ thông").len(), 1);
        assert!(!linh_vuc("Quy chế đánh giá học sinh")
            .iter()
            .any(|l| l.contains("Tài chính") || l.contains("Thuế")));
    }

    #[test]
    fn so_hieu() {
        let s =
            "Nghị định số 43/2014/NĐ-CP và Thông tư liên tịch 36/2009/TTLT-BTC-BTP, 44/VBHN-VPQH";
        let v: Vec<&str> = re_so().find_iter(s).map(|m| m.as_str()).collect();
        assert_eq!(v, ["43/2014/NĐ-CP", "36/2009/TTLT-BTC-BTP", "44/VBHN-VPQH"]);
    }
}
