//! Từ điển tìm kiếm: đổi cách nói đời thường, viết tắt ("đăng kiểm bán tải", "thuế tncn") thành
//! các cụm văn bản pháp luật thật sự dùng ("kiểm định", "ô tô tải", "thu nhập cá nhân").
//!
//! Nguồn ở `tu-dien.txt` (nhúng khi biên dịch). Mỗi khái niệm khớp được thành một nhóm
//! `("từ gõ"^2 OR "cụm văn bản" OR "nghĩa rộng"^0.3)`; các nhóm và từ còn lại nối bằng AND
//! như cũ, nên kết quả chỉ rộng ra chứ không mất văn bản chứa đúng từ đã gõ.

use std::sync::OnceLock;
use unicode_normalization::UnicodeNormalization;

const NGUON: &str = include_str!("tu-dien.txt");

/// Một khái niệm: các cụm người dùng gõ (đã gập dấu, tách từ), cụm văn bản, nghĩa rộng.
#[derive(Debug)]
struct KhaiNiem {
    /// Cụm gõ đầu tiên, giữ nguyên dấu, để hiện làm gợi ý.
    nhan: String,
    go: Vec<Vec<String>>,
    van_ban: Vec<String>,
    rong: Vec<String>,
}

/// Một chỗ được mở rộng, để trang kết quả nói rõ máy đã hiểu gì.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoRong {
    /// Cụm người dùng gõ, đúng như gõ.
    pub go: String,
    /// Các cụm tìm thêm (văn bản rồi nghĩa rộng), không lặp lại cụm đã gõ.
    pub them: Vec<String>,
}

/// Gập về chữ thường không dấu (đ → d) để so khớp cả khi gõ không dấu.
pub fn gap(s: &str) -> String {
    s.nfd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| match c {
            'đ' | 'Đ' => 'd',
            c => c,
        })
        .collect::<String>()
        .to_lowercase()
}

fn tach(s: &str) -> Vec<String> {
    gap(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// Tách câu người dùng gõ thành từ: (đã gập dấu, đúng như gõ nhưng viết thường).
pub fn tach_go(s: &str) -> Vec<(String, String)> {
    s.nfc()
        .collect::<String>()
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| (gap(w), w.to_string()))
        .collect()
}

fn cum(s: &str) -> Vec<String> {
    s.split(',')
        .map(|x| x.trim().nfc().collect::<String>())
        .filter(|x| !x.is_empty())
        .collect()
}

/// Đọc từ điển; dòng sai cú pháp bị bỏ qua (kiểm thử `tu_dien_hop_le` bắt lỗi này).
fn doc(src: &str) -> Vec<KhaiNiem> {
    src.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let (trai, phai) = l.split_once('=')?;
            let (vb, rong) = phai.split_once(';').unwrap_or((phai, ""));
            let go: Vec<Vec<String>> = cum(trai)
                .iter()
                .map(|x| tach(x))
                .filter(|w| !w.is_empty())
                .collect();
            let van_ban = cum(vb);
            let nhan = cum(trai).into_iter().next().unwrap_or_default();
            (!go.is_empty() && !van_ban.is_empty()).then(|| KhaiNiem {
                nhan,
                go,
                van_ban,
                rong: cum(rong),
            })
        })
        .collect()
}

fn tu_dien() -> &'static [KhaiNiem] {
    static T: OnceLock<Vec<KhaiNiem>> = OnceLock::new();
    T.get_or_init(|| doc(NGUON))
}

/// Số khái niệm và số dòng hỏng (để kiểm thử).
pub fn kiem() -> (usize, usize) {
    let dong = NGUON
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .count();
    let n = tu_dien().len();
    (n, dong - n)
}

/// Gợi ý khi gõ: cụm trong từ điển có một cách gõ bắt đầu bằng `q` (đã gập dấu), rồi tới cụm chứa `q`.
pub fn goi_y(q: &str, toi_da: usize) -> Vec<String> {
    let f = tach(q).join(" ");
    if f.is_empty() {
        return Vec::new();
    }
    let mut dau = Vec::new();
    let mut giua = Vec::new();
    for k in tu_dien() {
        let ghep: Vec<String> = k.go.iter().map(|g| g.join(" ")).collect();
        if ghep.iter().any(|g| g.starts_with(&f)) {
            dau.push(k.nhan.clone());
        } else if ghep.iter().any(|g| g.contains(&f)) {
            giua.push(k.nhan.clone());
        }
    }
    dau.extend(giua);
    dau.dedup();
    dau.truncate(toi_da);
    dau
}

/// Gợi ý cho trang không có kết quả: khái niệm có cách gõ chung ít nhất một từ (hai chữ trở lên)
/// với truy vấn, ưu tiên khái niệm chung nhiều từ nhất.
pub fn gan_giong(q: &str, toi_da: usize) -> Vec<String> {
    let w: Vec<String> = tach(q)
        .into_iter()
        .filter(|x| x.chars().count() > 1)
        .collect();
    if w.is_empty() {
        return Vec::new();
    }
    let mut diem: Vec<(usize, &str)> = tu_dien()
        .iter()
        .filter_map(|k| {
            let n =
                k.go.iter()
                    .map(|g| w.iter().filter(|x| g.contains(x)).count())
                    .max()
                    .unwrap_or(0);
            (n > 0).then_some((n, k.nhan.as_str()))
        })
        .collect();
    diem.sort_by_key(|x| std::cmp::Reverse(x.0));
    let mut out: Vec<String> = Vec::new();
    for (_, t) in diem {
        if gap(t) != gap(q) && !out.iter().any(|o| o == t) {
            out.push(t.to_string());
        }
        if out.len() == toi_da {
            break;
        }
    }
    out
}

fn trich(s: &str) -> String {
    format!("\"{}\"", s.replace('"', ""))
}

/// Khái niệm có cụm gõ dài nhất khớp tại vị trí `i` của truy vấn (đã gập dấu), kèm số từ khớp.
fn khop_tai(gp: &[String], i: usize) -> Option<(usize, &'static KhaiNiem)> {
    let mut best: Option<(usize, &KhaiNiem)> = None;
    for k in tu_dien() {
        for g in &k.go {
            let n = g.len();
            if i + n <= gp.len()
                && gp[i..i + n] == g[..]
                && best.map(|(m, _)| n > m).unwrap_or(true)
            {
                best = Some((n, k));
            }
        }
    }
    best
}

/// Viết đủ chữ viết tắt trong câu hỏi trước khi đưa cho mô hình AI: "luật thuế tncn" thành "luật
/// thuế thu nhập cá nhân". Mô hình không biết các chữ này nên đoán sang chủ đề khác. Chỉ đổi chữ có
/// trong từ điển, từ ba chữ cái, không có nguyên âm; phần còn lại của câu giữ nguyên.
pub fn dien_viet_tat(q: &str) -> String {
    let viet_du = |w: &str| -> Option<String> {
        let t = tach(w);
        let [m] = t.as_slice() else { return None };
        if m.chars().count() < 3 || m.contains(['a', 'e', 'i', 'o', 'u', 'y']) {
            return None;
        }
        let k = tu_dien()
            .iter()
            .find(|k| k.go.iter().any(|g| g.len() == 1 && g[0] == *m))?;
        // Giữ dấu câu dính liền ("bhxh?").
        let chu = w.trim_matches(|c: char| !c.is_alphanumeric());
        Some(w.replacen(chu, &k.van_ban[0], 1))
    };
    let tu: Vec<String> = q
        .split_whitespace()
        .map(|w| viet_du(w).unwrap_or_else(|| w.to_string()))
        .collect();
    doi_cach_noi(tu).join(" ")
}

/// Cách nói đời thường mà mô hình AI hiểu lệch: "nợ lương" bị kéo sang quản lý nợ công, công ty mua
/// bán nợ. Đổi thành cách nói đủ nghĩa trước khi đưa cho mô hình (hai tiếng, không dấu).
const NOI_LECH: [([&str; 2], &str); 2] = [
    (["no", "luong"], "không trả lương"),
    (["quyt", "luong"], "không trả lương"),
];

fn doi_cach_noi(tu: Vec<String>) -> Vec<String> {
    let mut ra = Vec::with_capacity(tu.len());
    let mut i = 0;
    while i < tu.len() {
        let khop = tu.get(i + 1).and_then(|sau| {
            let (a, b) = (gap(&tu[i]), gap(sau));
            NOI_LECH.iter().find(|(c, _)| a == c[0] && b == c[1])
        });
        match khop {
            Some((_, moi)) => {
                ra.push(moi.to_string());
                i += 2;
            }
            None => {
                ra.push(tu[i].clone());
                i += 1;
            }
        }
    }
    ra
}

/// Phần truy vấn Tantivy cho một cụm khớp từ điển: nhóm `("gõ"^2 OR "văn bản" OR "rộng"^0.3)`,
/// hoặc chỉ cụm gõ khi từ điển không thêm được gì.
fn nhom(k: &KhaiNiem, go: &str) -> (String, Option<MoRong>) {
    let go_gap = gap(go);
    let mut nhom = vec![format!("{}^2", trich(go))];
    let mut them = Vec::new();
    for v in &k.van_ban {
        if gap(v) != go_gap {
            nhom.push(trich(v));
            them.push(v.clone());
        }
    }
    for r in &k.rong {
        if gap(r) != go_gap {
            nhom.push(format!("{}^0.3", trich(r)));
            them.push(r.clone());
        }
    }
    if them.is_empty() {
        (trich(go), None)
    } else {
        (
            format!("({})", nhom.join(" OR ")),
            Some(MoRong {
                go: go.to_string(),
                them,
            }),
        )
    }
}

/// Cụm hỏi, từ đệm của câu hỏi đời thường. Văn bản pháp luật không viết những cụm này ("cách tính
/// lương hưu" được viết là "mức lương hưu hằng tháng"), nên bắt chúng phải khớp sẽ loại mất điều
/// luật đúng. Viết không dấu, cụm dài đứng trước cụm ngắn cùng đầu.
const CUM_HOI: &[&str] = &[
    "cho toi hoi",
    "cho em hoi",
    "xin hoi",
    "nhu the nao",
    "the nao",
    "ra sao",
    "lam sao",
    "bao nhieu phan tram",
    "bao nhieu tien",
    "la bao nhieu",
    "bao nhieu",
    "bao lau",
    "can nhung giay to gi",
    "can giay to gi",
    "gom nhung gi",
    "can nhung gi",
    "la gi",
    "phai lam gi",
    "lam gi",
    "gi",
    "khi nao",
    "luc nao",
    "nao",
    "co duoc khong",
    "duoc khong",
    "co phai",
    "co can",
    "co bi",
    "hay khong",
    "moi nhat",
    "hien nay",
    "hien hanh",
    "may",
];
/// Từ nối: chỉ bỏ khi câu từ 4 từ trở lên và vẫn còn hơn hai từ khác.
const TU_NOI: &[&str] = &[
    "thi", "la", "khi", "ve", "cua", "va", "nhung", "cac", "phai",
];
/// Từ chỉ ý hỏi ("thủ tục ly hôn", "điều kiện kết hôn", "mức phạt"): có trong điều thì điều đó lên
/// trên, nhưng không bắt buộc, vì điều luật trả lời câu hỏi thường không nhắc lại chính từ này
/// (Điều 56 "Ly hôn theo yêu cầu của một bên" không có chữ "thủ tục").
const TU_Y_HOI: &[&str] = &[
    "thu tuc",
    "trinh tu",
    "ho so",
    "dieu kien",
    "quy dinh",
    "muc",
];
/// "cách" đứng đầu câu là từ hỏi ("cách tính ..."), trừ khi đi với các từ này ("cách ly", "cách chức").
const SAU_CACH: &[&str] = &["ly", "chuc", "mang", "thuc", "am", "nhiet", "dien", "tan"];

/// Kết quả phân tích một truy vấn thường (chỉ chữ, số, khoảng trắng).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PhanTich {
    /// Các phần của truy vấn Tantivy, theo thứ tự gõ: từ lẻ hoặc nhóm đồng nghĩa trong ngoặc.
    pub phan: Vec<String>,
    /// Các từ giữ lại, đúng như gõ (để cộng điểm cụm và cặp từ đứng liền).
    pub tu: Vec<String>,
    /// Các cụm đã mở rộng theo từ điển.
    pub mo_rong: Vec<MoRong>,
    /// Cụm hỏi, từ đệm đã bỏ, đúng như gõ.
    pub da_bo: Vec<String>,
    /// Từ chỉ ý hỏi ("thủ tục", "điều kiện"): không bắt buộc, có thì cộng điểm. Không nằm trong
    /// `phan`; vẫn nằm trong `tu`.
    pub tuy: Vec<String>,
}

/// Số từ của cụm hỏi bắt đầu tại `i`, 0 nếu không có. `ban[j]` = từ `j` đã thuộc cụm từ điển
/// hoặc đã bỏ (không xét lại).
fn cum_hoi_tai(gp: &[String], ban: &[bool], i: usize) -> usize {
    let n = gp.len();
    let ranh = |len: usize| i + len <= n && ban[i..i + len].iter().all(|b| !*b);
    let mut best = 0;
    for c in CUM_HOI {
        let w: Vec<&str> = c.split(' ').collect();
        if w.len() > best
            && ranh(w.len())
            && gp[i..i + w.len()]
                .iter()
                .map(String::as_str)
                .eq(w.iter().copied())
        {
            best = w.len();
        }
    }
    if best > 0 {
        return best;
    }
    // "không" cuối câu hỏi: "... có cần bằng lái không".
    if i == n - 1 && n >= 4 && gp[i] == "khong" {
        return 1;
    }
    // Năm trong câu hỏi ("tuổi nghỉ hưu năm 2026"): người hỏi cần quy định đang áp dụng, và thứ tự
    // kết quả đã ưu tiên văn bản mới, còn hiệu lực.
    if gp[i] == "nam"
        && ranh(2)
        && gp[i + 1].len() == 4
        && gp[i + 1].starts_with("20")
        && gp[i + 1].chars().all(|c| c.is_ascii_digit())
    {
        return 2;
    }
    if i == 0 && n >= 2 && gp[0] == "cach" && !SAU_CACH.contains(&gp[1].as_str()) {
        // "cách tính lương hưu": văn bản viết "Mức lương hưu hằng tháng ... được tính như sau", nên
        // "tính" cũng thôi bắt buộc (xem `phan_tich`, phần từ chỉ ý hỏi).
        return if n >= 3 && gp[1] == "tinh" && ranh(2) {
            2
        } else {
            1
        };
    }
    0
}

/// Phân tích truy vấn thường: nhận cụm trong từ điển trước (cụm dài nhất), rồi bỏ cụm hỏi và từ đệm
/// ở các từ còn lại. Không còn từ nào thì giữ nguyên mọi từ.
pub fn phan_tich(q: &str) -> PhanTich {
    let goc: Vec<&str> = q.split_whitespace().collect();
    let gp: Vec<String> = goc.iter().map(|w| gap(w)).collect();
    let n = goc.len();
    // 1. Cụm từ điển: khop[i] = (số từ, khái niệm) cho cụm bắt đầu tại i.
    let mut khop: Vec<Option<(usize, &KhaiNiem)>> = vec![None; n];
    let mut ban = vec![false; n];
    let mut i = 0;
    while i < n {
        match khop_tai(&gp, i) {
            Some((len, k)) => {
                khop[i] = Some((len, k));
                ban[i..i + len].iter_mut().for_each(|b| *b = true);
                i += len;
            }
            None => i += 1,
        }
    }
    // 2. Cụm hỏi và từ đệm ở phần còn lại.
    let mut bo = vec![false; n];
    let mut da_bo = Vec::new();
    let mut i = 0;
    while i < n {
        let len = if ban[i] { 0 } else { cum_hoi_tai(&gp, &ban, i) };
        if len > 0 {
            da_bo.push(goc[i..i + len].join(" "));
            for j in i..i + len {
                bo[j] = true;
                ban[j] = true;
            }
            i += len;
        } else {
            i += 1;
        }
    }
    if n >= 4 {
        for i in 0..n {
            let con = bo.iter().filter(|b| !**b).count();
            if !ban[i] && con > 2 && TU_NOI.contains(&gp[i].as_str()) {
                bo[i] = true;
                da_bo.push(goc[i].to_string());
            }
        }
    }
    if bo.iter().all(|b| *b) {
        bo.iter_mut().for_each(|b| *b = false);
        da_bo.clear();
    }
    // 3. Từ chỉ ý hỏi: không bắt buộc, miễn là còn ít nhất một phần bắt buộc khác.
    let mut y = vec![0usize; n];
    for i in 0..n {
        if ban[i] {
            continue;
        }
        for c in TU_Y_HOI {
            let w: Vec<&str> = c.split(' ').collect();
            if i + w.len() <= n
                && ban[i..i + w.len()].iter().all(|b| !*b)
                && gp[i..i + w.len()]
                    .iter()
                    .map(String::as_str)
                    .eq(w.iter().copied())
            {
                y[i] = w.len();
            }
        }
    }
    let la_y: Vec<bool> = {
        let mut v = vec![false; n];
        for (i, dai) in y.iter().enumerate() {
            v[i..i + dai].fill(true);
        }
        v
    };
    let con_bat_buoc = (0..n).any(|i| !bo[i] && !la_y[i]);
    // 4. Dựng các phần theo thứ tự gõ.
    let cach_tinh = da_bo.iter().any(|c| gap(c) == "cach tinh");
    let mut pt = PhanTich {
        da_bo,
        ..PhanTich::default()
    };
    // Hỏi "cách tính X": điều trả lời thường mang tên "Mức X" và có chữ "tính" trong nội dung.
    if cach_tinh {
        pt.tuy.extend(["mức".to_string(), "tính".to_string()]);
    }
    let mut i = 0;
    while i < n {
        if let Some((len, k)) = khop[i] {
            let go = goc[i..i + len].join(" ");
            let (p, m) = nhom(k, &go);
            pt.phan.push(p);
            pt.mo_rong.extend(m);
            pt.tu.extend(goc[i..i + len].iter().map(|s| s.to_string()));
            i += len;
        } else if y[i] > 0 && con_bat_buoc {
            pt.tuy.push(trich(&goc[i..i + y[i]].join(" ")));
            pt.tu.extend(goc[i..i + y[i]].iter().map(|s| s.to_string()));
            i += y[i];
        } else {
            if !bo[i] {
                pt.phan.push(goc[i].to_string());
                pt.tu.push(goc[i].to_string());
            }
            i += 1;
        }
    }
    pt
}

/// Viết lại truy vấn thường (chỉ chữ, số, khoảng trắng) thành truy vấn Tantivy có nhóm đồng nghĩa,
/// không bỏ cụm hỏi. Trả `None` nếu không có cụm nào trong từ điển (giữ nguyên truy vấn).
pub fn mo_rong(q: &str) -> Option<(String, Vec<MoRong>)> {
    let goc: Vec<&str> = q.split_whitespace().collect();
    let gp: Vec<String> = goc.iter().map(|w| gap(w)).collect();
    let mut phan: Vec<String> = Vec::new();
    let mut ghi: Vec<MoRong> = Vec::new();
    let mut i = 0;
    while i < goc.len() {
        match khop_tai(&gp, i) {
            Some((n, k)) => {
                let (p, m) = nhom(k, &goc[i..i + n].join(" "));
                phan.push(p);
                ghi.extend(m);
                i += n;
            }
            None => {
                phan.push(goc[i].to_string());
                i += 1;
            }
        }
    }
    (!ghi.is_empty()).then(|| (phan.join(" "), ghi))
}

pub use crate::build::la_tinh;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cach_noi_lech_nghia() {
        assert_eq!(
            dien_viet_tat("công ty nợ lương thì làm gì"),
            "công ty không trả lương thì làm gì"
        );
        for q in ["giảm lương", "quản lý nợ công", "lương hưu"] {
            assert_eq!(dien_viet_tat(q), q);
        }
    }

    #[test]
    fn viet_du_chu_viet_tat() {
        assert_eq!(
            dien_viet_tat("luật thuế tncn"),
            "luật thuế thu nhập cá nhân"
        );
        assert_eq!(
            dien_viet_tat("rút BHXH, BHTN?"),
            "rút bảo hiểm xã hội, bảo hiểm thất nghiệp?"
        );
        // Chữ thường, số hiệu và chữ viết tắt ngắn giữ nguyên.
        for q in [
            "nghỉ phép năm mấy ngày",
            "168/2024/NĐ-CP",
            "phạt trộm chó tt nđ",
        ] {
            assert_eq!(dien_viet_tat(q), q);
        }
    }

    #[test]
    fn tu_dien_hop_le() {
        let (n, hong) = kiem();
        assert!(n > 50, "từ điển quá ít khái niệm: {n}");
        assert_eq!(hong, 0, "có dòng sai cú pháp trong tu-dien.txt");
    }

    #[test]
    fn goi_y_va_gan_giong() {
        let g = goi_y("dang ki", 5);
        assert!(g.iter().any(|x| x.starts_with("đăng kiểm")), "{g:?}");
        assert!(goi_y("", 5).is_empty());
        let n = gan_giong("đăng kiểm xe máy cũ", 4);
        assert!(!n.is_empty() && n.len() <= 4, "{n:?}");
    }

    #[test]
    fn dang_kiem_ban_tai() {
        let (q, ghi) = mo_rong("đăng kiểm bán tải").unwrap();
        assert!(q.contains("\"kiểm định\""), "{q}");
        assert!(q.contains("\"pickup\""), "{q}");
        assert!(q.contains("\"đăng kiểm\"^2"), "{q}");
        assert_eq!(ghi.len(), 2);
        // Không dấu cũng khớp.
        let (q2, _) = mo_rong("dang kiem ban tai").unwrap();
        assert!(q2.contains("\"pickup\""), "{q2}");
    }

    #[test]
    fn cum_dai_nhat_va_tu_le() {
        let (q, ghi) = mo_rong("phạt xe máy vượt đèn đỏ").unwrap();
        assert!(q.starts_with("phạt "), "{q}");
        assert_eq!(ghi[0].go, "xe máy");
        assert_eq!(ghi[1].go, "vượt đèn đỏ");
        assert!(mo_rong("thời hạn sử dụng đất").is_none());
    }

    #[test]
    fn bo_cum_hoi() {
        let p = phan_tich("cách tính lương hưu");
        assert_eq!(p.tu, ["lương", "hưu"]);
        assert_eq!(p.da_bo, ["cách tính"]);
        assert_eq!(p.tuy, ["mức", "tính"]);
        assert_eq!(phan_tich("cách xin giấy phép xây dựng").da_bo, ["cách"]);
        // "cách" trong từ ghép hoặc không đứng đầu câu thì giữ.
        assert!(phan_tich("cách ly y tế").da_bo.is_empty());
        assert!(phan_tich("cải cách tiền lương").da_bo.is_empty());
        let p = phan_tich("thời gian thử việc tối đa bao lâu");
        assert_eq!(p.da_bo, ["bao lâu"]);
        assert_eq!(p.tu.len(), 6);
        let p = phan_tich("tuoi nghi huu nam 2026");
        assert_eq!(p.da_bo, ["nam 2026"]);
        // Chỉ có cụm hỏi: giữ nguyên, không tìm rỗng.
        let p = phan_tich("như thế nào");
        assert!(p.da_bo.is_empty());
        assert_eq!(p.phan.len(), 3);
    }

    #[test]
    fn tu_dien_truoc_cum_hoi() {
        // "khi" là từ nối nhưng nằm trong cụm từ điển thì không bỏ; từ điển vẫn mở rộng.
        let p = phan_tich("xe máy điện có cần bằng lái không");
        assert_eq!(p.da_bo, ["có cần", "không"]);
        assert_eq!(p.mo_rong.len(), 2, "{p:?}");
        assert_eq!(p.phan.len(), 2, "{p:?}");
        // Không có cụm hỏi, không có trong từ điển: các phần là từng từ.
        let p = phan_tich("thời hạn sử dụng đất");
        assert!(p.da_bo.is_empty() && p.mo_rong.is_empty() && p.tuy.is_empty());
        assert_eq!(p.phan, p.tu);
    }

    #[test]
    fn tu_y_hoi_khong_bat_buoc() {
        let p = phan_tich("điều kiện kết hôn");
        assert_eq!(p.tuy, ["\"điều kiện\""]);
        assert_eq!(p.tu.len(), 4);
        assert!(!p.phan.iter().any(|x| x == "điều" || x == "kiện"), "{p:?}");
        // Chỉ có từ chỉ ý hỏi: vẫn bắt buộc, không tìm rỗng.
        let p = phan_tich("thủ tục");
        assert!(p.tuy.is_empty());
        assert_eq!(p.phan, ["thủ", "tục"]);
    }

    #[test]
    fn doi_chu_kirin() {
        assert_eq!(la_tinh("436/2026/NĐ-C\u{420}"), "436/2026/NĐ-CP");
        assert!(matches!(
            la_tinh("436/2026/NĐ-CP"),
            std::borrow::Cow::Borrowed(_)
        ));
    }
}
