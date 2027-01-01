//! Giao diện tiếng Anh, tiếng Nhật.
//!
//! Các hàm dựng trang chỉ viết tiếng Việt. Yêu cầu tới `/en/...` hoặc `/ja/...` được đưa về đường
//! dẫn gốc, dựng như thường, rồi lớp này dịch HTML theo từ điển trong `dich/*.txt` và gắn tiền tố
//! ngôn ngữ vào liên kết. Thêm chuỗi mới vào trang thì thêm một mục vào từ điển, không phải sửa
//! hàm dựng trang. Cách viết từ điển: docs/NGON_NGU.md.
//!
//! Phần tử có thuộc tính `lang` (nội dung luật) hoặc `translate="no"` (chữ người dùng gõ) được giữ
//! nguyên; bên trong chỉ dịch nút bấm và phần tử có `data-dich`. Phần tử `data-ten` là tên văn bản,
//! tên điều, tên biển báo: có trong từ điển thì dịch, không có thì ghi `lang="vi"` và giữ nguyên.

use super::{html, App};
use axum::body::{to_bytes, Body};
use axum::extract::{Request, State};
use axum::http::{header, HeaderValue, Uri};
use axum::middleware::Next;
use axum::response::Response;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::{Arc, OnceLock};

/// Chỗ `layout` chừa cho nút chọn ngôn ngữ và cho thẻ hreflang; lớp này điền vì chỉ nó biết địa chỉ
/// đang mở.
pub const CHO_NUT: &str = "<!--nn:nut-->";
/// Chỗ cho các ngôn ngữ trong bảng Cài đặt (cửa sổ hẹp).
pub const CHO_NN: &str = "<!--nn:cai-->";
pub const CHO_DAU: &str = "<!--nn:dau-->";
pub const CHO_JS: &str = "<!--nn:js-->";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nn {
    Vi,
    En,
    Ja,
}

impl Nn {
    pub const HET: [Nn; 3] = [Nn::Vi, Nn::En, Nn::Ja];
    pub fn ma(self) -> &'static str {
        match self {
            Nn::Vi => "vi",
            Nn::En => "en",
            Nn::Ja => "ja",
        }
    }
    /// Tiền tố đường dẫn, sau `base`.
    pub fn tien_to(self) -> &'static str {
        match self {
            Nn::Vi => "",
            Nn::En => "/en",
            Nn::Ja => "/ja",
        }
    }
    fn ten(self) -> &'static str {
        match self {
            Nn::Vi => "Tiếng Việt",
            Nn::En => "English",
            Nn::Ja => "日本語",
        }
    }
    fn og(self) -> &'static str {
        match self {
            Nn::Vi => "vi_VN",
            Nn::En => "en_GB",
            Nn::Ja => "ja_JP",
        }
    }
}

// ---------- Từ điển ----------

macro_rules! tu_dien {
    ($($f:literal),* $(,)?) => {
        /// Các file từ điển, tách theo phần của trang để nhiều người sửa cùng lúc ít đụng nhau.
        const FILES: &[(&str, &str)] = &[$(($f, include_str!(concat!("dich/", $f)))),*];
    };
}
tu_dien!(
    "chung.txt",
    "ban-dich.txt",
    "trang-chu.txt",
    "tim.txt",
    "van-ban.txt",
    "danh-muc.txt",
    "thay-doi.txt",
    "giao-thong.txt",
    "luat-nhat.txt",
    "tinh.txt",
    "quoc-te.txt",
    "ve-qlaw.txt",
    "ten-rieng.txt",
    "js.txt",
);

/// Cách xử lý phần khớp vào chỗ trống.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kieu {
    /// `{1}`: phải dịch được, hoặc là số, mã; không thì cả mẫu không khớp.
    Dich,
    /// `{?1}`: dịch được thì dịch, không thì giữ nguyên (tên văn bản).
    Thu,
    /// `{=1}`: giữ nguyên.
    Giu,
}

/// Một mẩu của mẫu câu.
#[derive(Debug, Clone, PartialEq)]
enum Mau {
    Chu(String),
    Trong(usize, Kieu),
}

/// Tách "Năm {1}: {2} văn bản" thành các mẩu.
fn tach_mau(s: &str) -> Vec<Mau> {
    let mut out = Vec::new();
    let mut chu = String::new();
    let mut r = s;
    while let Some(i) = r.find('{') {
        let sau = &r[i + 1..];
        let (kieu, so) = match sau.as_bytes().first() {
            Some(b'=') => (Kieu::Giu, &sau[1..]),
            Some(b'?') => (Kieu::Thu, &sau[1..]),
            _ => (Kieu::Dich, sau),
        };
        let n = so.bytes().take_while(u8::is_ascii_digit).count();
        if n > 0 && so[n..].starts_with('}') {
            chu.push_str(&r[..i]);
            if !chu.is_empty() {
                out.push(Mau::Chu(std::mem::take(&mut chu)));
            }
            out.push(Mau::Trong(so[..n].parse().unwrap_or(0), kieu));
            r = &so[n + 1..];
        } else {
            chu.push_str(&r[..=i]);
            r = sau;
        }
    }
    chu.push_str(r);
    if !chu.is_empty() {
        out.push(Mau::Chu(chu));
    }
    out
}

struct Cau {
    vi: Vec<Mau>,
    /// Bản tiếng Anh, tiếng Nhật.
    dich: [Vec<Mau>; 2],
}

struct TuDien {
    dung: HashMap<String, [String; 2]>,
    /// Tên cơ quan viết hoa cả ("QUỐC HỘI") trong dữ liệu của nguồn.
    hoa: HashMap<String, [String; 2]>,
    /// Câu có chỗ trống, theo chữ đầu; None = câu mở đầu bằng chỗ trống. Câu nhiều chữ cố định
    /// đứng trước để câu cụ thể thắng câu chung.
    mau: HashMap<Option<char>, Vec<Cau>>,
}

/// Đọc các mục `câu tiếng Việt / en: / ja:` cách nhau bằng dòng trống. Dòng `# ` là ghi chú.
fn doc_file(ten: &str, s: &str) -> Result<Vec<[String; 3]>, String> {
    let mut out: Vec<[String; 3]> = Vec::new();
    let mut m: [String; 3] = Default::default();
    let mut dat = |m: &mut [String; 3], dong: usize| -> Result<(), String> {
        if m.iter().all(String::is_empty) {
            return Ok(());
        }
        if m.iter().any(String::is_empty) {
            return Err(format!(
                "{ten}:{dong}: mục thiếu dòng vi, en hoặc ja: {m:?}"
            ));
        }
        for i in 1..3 {
            if m[i] == "=" {
                m[i] = m[0].clone();
            }
        }
        out.push(std::mem::take(m));
        Ok(())
    };
    let mut cuoi = 0;
    for (i, l) in s.lines().enumerate() {
        cuoi = i + 1;
        let l = l.trim();
        if l.is_empty() {
            dat(&mut m, cuoi)?;
        } else if l == "#" || l.starts_with("# ") {
        } else if let Some(x) = l.strip_prefix("en: ") {
            m[1] = x.trim().into();
        } else if let Some(x) = l.strip_prefix("ja: ") {
            m[2] = x.trim().into();
        } else if m[0].is_empty() {
            m[0] = l.into();
        } else {
            return Err(format!(
                "{ten}:{cuoi}: thừa dòng, cần dòng trống giữa hai mục: {l}"
            ));
        }
    }
    dat(&mut m, cuoi)?;
    Ok(out)
}

fn dau_mau(v: &[Mau]) -> Option<char> {
    match v.first() {
        Some(Mau::Chu(c)) => c.chars().next(),
        _ => None,
    }
}

fn tu_dien() -> &'static TuDien {
    static T: OnceLock<TuDien> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = TuDien {
            dung: HashMap::new(),
            hoa: HashMap::new(),
            mau: HashMap::new(),
        };
        for (ten, s) in FILES {
            // File hỏng bị chặn ở kiểm thử `tu_dien_dung_dang`; lúc chạy thì bỏ qua file đó.
            let muc = doc_file(ten, s).unwrap_or_else(|e| {
                eprintln!("Từ điển giao diện: {e}");
                Vec::new()
            });
            // js.txt chỉ dành cho app.js.
            for [vi, en, ja] in muc.into_iter().filter(|_| *ten != "js.txt") {
                let v = tach_mau(&vi);
                if v.iter().any(|m| matches!(m, Mau::Trong(..))) {
                    t.mau.entry(dau_mau(&v)).or_default().push(Cau {
                        vi: v,
                        dich: [tach_mau(&en), tach_mau(&ja)],
                    });
                } else {
                    if *ten == "ten-rieng.txt" {
                        t.hoa.insert(vi.to_uppercase(), [en.clone(), ja.clone()]);
                    }
                    t.dung.insert(vi, [en, ja]);
                }
            }
        }
        for v in t.mau.values_mut() {
            v.sort_by_key(|c| {
                std::cmp::Reverse(
                    c.vi.iter()
                        .map(|m| match m {
                            Mau::Chu(s) => s.len(),
                            _ => 0,
                        })
                        .sum::<usize>(),
                )
            });
        }
        t
    })
}

/// Khớp `s` với mẫu; trả phần nằm ở mỗi chỗ trống. Chỗ trống không rỗng và không chứa thẻ.
fn khop<'a>(mau: &[Mau], s: &'a str) -> Option<Vec<(usize, &'a str)>> {
    let mut o = Vec::new();
    let mut r = s;
    let mut i = 0;
    while i < mau.len() {
        match &mau[i] {
            Mau::Chu(c) => {
                r = r.strip_prefix(c.as_str())?;
                i += 1;
            }
            Mau::Trong(n, _) => {
                let het = match mau.get(i + 1) {
                    None => r.len(),
                    // Mẩu chữ cuối cùng phải nằm ở cuối chuỗi, các mẩu khác lấy chỗ gặp đầu tiên.
                    Some(Mau::Chu(c)) if i + 2 == mau.len() => {
                        r.ends_with(c.as_str()).then(|| r.len() - c.len())?
                    }
                    Some(Mau::Chu(c)) => {
                        let d = r.chars().next()?.len_utf8();
                        d + r[d..].find(c.as_str())?
                    }
                    Some(Mau::Trong(..)) => return None,
                };
                let g = &r[..het];
                // Chỗ trống giữa câu không nuốt sang câu sau.
                if g.is_empty() || g.contains('<') || (het < r.len() && g.contains(". ")) {
                    return None;
                }
                o.push((*n, g));
                r = &r[het..];
                i += 1;
            }
        }
    }
    r.is_empty().then_some(o)
}

fn co_chu(s: &str) -> bool {
    s.chars().any(|c| c.is_alphabetic() && !la_giu(c))
}

/// Tên tháng tiếng Anh viết tắt.
const TEN_THANG: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Ngày và số viết kiểu Việt Nam đổi sang cách viết của ngôn ngữ đích.
fn doi_so(nn: Nn, s: &str) -> Option<String> {
    if let Some(x) = s.strip_suffix('%') {
        return doi_so(nn, x).map(|d| d + "%");
    }
    let b = s.as_bytes();
    let so = |x: &str| !x.is_empty() && x.bytes().all(|c| c.is_ascii_digit());
    if b.len() == 10 && b[2] == b'/' && b[5] == b'/' {
        let (d, m, y) = (s.get(..2)?, s.get(3..5)?, s.get(6..)?);
        if !(so(d) && so(m) && so(y)) {
            return None;
        }
        let (d, m): (usize, usize) = (d.parse().ok()?, m.parse().ok()?);
        return Some(match nn {
            Nn::Ja => format!("{y}年{m}月{d}日"),
            _ => format!("{d} {} {y}", TEN_THANG.get(m.checked_sub(1)?)?),
        });
    }
    // "05/2027": tháng, năm.
    if b.len() == 7 && b[2] == b'/' {
        let (m, y) = (s.get(..2)?, s.get(3..)?);
        if !(so(m) && so(y)) {
            return None;
        }
        let m: usize = m.parse().ok()?;
        let ten = TEN_THANG.get(m.checked_sub(1)?)?;
        return Some(match nn {
            Nn::Ja => format!("{y}年{m}月"),
            _ => format!("{ten} {y}"),
        });
    }
    let (nguyen, le) = match s.split_once(',') {
        Some((a, l)) if so(l) => (a, Some(l)),
        Some(_) => return None,
        None => (s, None),
    };
    let mut p = nguyen.split('.');
    let dau = p.next()?;
    let nhom: Vec<&str> = p.collect();
    if !so(dau)
        || dau.len() > 3 && !nhom.is_empty()
        || nhom.iter().any(|x| x.len() != 3 || !so(x))
        || nhom.is_empty() && le.is_none()
    {
        return None;
    }
    let mut o = dau.to_string();
    for x in nhom {
        o.push(',');
        o.push_str(x);
    }
    if let Some(l) = le {
        let _ = write!(o, ".{l}");
    }
    Some(o)
}

/// "Điều 5", "Khoản 2 Điều 5", "điểm a khoản 1 Điều 3", và "Điều 5. Tên điều" (tên giữ nguyên khi
/// từ điển không có).
fn so_dieu(nn: Nn, s: &str) -> Option<String> {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        regex::Regex::new(
            r"^(?:[Đđ]iểm ([a-zđ]{1,2}\d?) )?(?:[Kk]hoản (\d+[a-zđ]?) )?[Đđ]iều (\d+(?:-\d+)*[a-zđ]?)(?:\.(?: ([^<]+))?)?$",
        )
        .expect("regex cố định")
    });
    let c = r.captures(s)?;
    let (diem, khoan, dieu) = (c.get(1), c.get(2), &c[3]);
    let ten = c
        .get(4)
        .map(|x| tra(nn, x.as_str(), 0).unwrap_or(x.as_str().into()));
    let mut o = String::new();
    if nn == Nn::Ja {
        let _ = write!(o, "第{dieu}条");
        if let Some(k) = khoan {
            let _ = write!(o, "第{}項", k.as_str());
        }
        if let Some(d) = diem {
            let _ = write!(o, "{}号", d.as_str());
        }
        if let Some(t) = ten {
            let _ = write!(o, " {t}");
        }
    } else {
        let _ = write!(o, "Article {dieu}");
        if let Some(k) = khoan {
            let _ = write!(o, ", Clause {}", k.as_str());
        }
        if let Some(d) = diem {
            let _ = write!(o, ", Point {}", d.as_str());
        }
        if let Some(t) = ten {
            let _ = write!(o, ". {t}");
        }
    }
    Some(o)
}

/// "Luật 31/2024/QH15", "Nghị định 168/2024/NĐ-CP (2024)", "Luật 31/2024/QH15: Luật Đất đai".
fn so_hieu(nn: Nn, s: &str) -> Option<String> {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        regex::Regex::new(
            r"^([\p{Lu}][\p{L} ]+?) (\d+[^\s:<]*/[^\s:<]+)( \(\d{4}\))?(?:: ([^<]+))?$",
        )
        .expect("regex cố định")
    });
    let c = r.captures(s)?;
    let loai = tra(nn, &c[1], 0)?;
    let mut o = format!("{loai} {}{}", &c[2], c.get(3).map_or("", |x| x.as_str()));
    if let Some(t) = c.get(4) {
        let t = t.as_str();
        let _ = write!(o, ": {}", tra(nn, t, 0).unwrap_or(t.into()));
    }
    Some(o)
}

/// Mã, số hiệu, tên miền: không có gì để dịch.
fn la_ma(s: &str) -> bool {
    !s.contains(char::is_whitespace)
        && s.contains(|c: char| c.is_ascii_digit() || c == '/' || c == '.')
}

/// Dịch một chuỗi (chữ thường, thẻ viết trần `<b>`). None = từ điển không có.
fn tra(nn: Nn, s: &str, sau: u8) -> Option<String> {
    let k = match nn {
        Nn::Vi => return None,
        Nn::En => 0,
        Nn::Ja => 1,
    };
    let t = tu_dien();
    if let Some(d) = t.dung.get(s) {
        return Some(d[k].clone());
    }
    if let Some(x) = doi_so(nn, s) {
        return Some(x);
    }
    if let Some(x) = so_dieu(nn, s) {
        return Some(x);
    }
    if sau > 0 {
        if let Some(x) = so_hieu(nn, s) {
            return Some(x);
        }
    }
    if let Some(d) = t.hoa.get(s) {
        return Some(d[k].clone());
    }
    if sau == 0 {
        return None;
    }
    let dau = s.chars().next()?;
    for nhom in [Some(dau), None] {
        for c in t.mau.get(&nhom).into_iter().flatten() {
            let Some(g) = khop(&c.vi, s) else { continue };
            if let Some(o) = dien(nn, &c.dich[k], &g, sau) {
                return Some(o);
            }
        }
    }
    luat_nhat(nn, s, sau)
        .or_else(|| ghep(nn, s, ". ", sau))
        .or_else(|| ghep(nn, s, ", ", sau))
}

/// "vượt đèn đỏ" giữa câu: tra theo mục viết hoa chữ đầu "Vượt đèn đỏ".
fn dau_thuong(nn: Nn, s: &str) -> Option<String> {
    let c = s.chars().next().filter(|c| c.is_lowercase())?;
    let hoa: String = c.to_uppercase().chain(s.chars().skip(1)).collect();
    let d = tra(nn, &hoa, 1)?;
    let mut x = d.chars();
    Some(match (x.next(), x.clone().next()) {
        (Some(a), Some(b)) if b.is_lowercase() => a.to_lowercase().chain(x).collect(),
        _ => d,
    })
}

/// Điền các phần khớp `g` vào mẫu của ngôn ngữ đích.
fn dien(nn: Nn, mau: &[Mau], g: &[(usize, &str)], sau: u8) -> Option<String> {
    let mut o = String::new();
    for m in mau {
        match m {
            Mau::Chu(x) => match nn == Nn::En && (o == "1" || o.ends_with(" 1")) {
                true => o.push_str(&so_it(x)),
                false => o.push_str(x),
            },
            Mau::Trong(n, kieu) => {
                let v = g.iter().find(|(i, _)| i == n).map_or("", |(_, v)| *v);
                let t = v.trim();
                let d = match kieu {
                    Kieu::Giu => None,
                    _ => tra(nn, t, sau - 1).or_else(|| dau_thuong(nn, t)),
                };
                if *kieu == Kieu::Dich && d.is_none() && co_chu(t) && !la_ma(t) {
                    return None;
                }
                let dau = v.len() - v.trim_start().len();
                let _ = write!(
                    o,
                    "{}{}{}",
                    &v[..dau],
                    d.as_deref().unwrap_or(t),
                    &v[dau + t.len()..]
                );
            }
        }
    }
    Some(o)
}

/// " articles changed" sau số 1 thành " article changed".
fn so_it(x: &str) -> String {
    let n = x.len() - x.trim_start().len();
    let e = x[n..]
        .find(|c: char| !c.is_ascii_alphabetic())
        .map_or(x.len(), |i| n + i);
    // Từ thứ hai mới là danh từ: " matching articles".
    let (a, b) = match &x[n..e] {
        "matching" | "new" | "more" | "unchanged" => match x[e..].strip_prefix(' ') {
            Some(r) => {
                let d = r
                    .find(|c: char| !c.is_ascii_alphabetic())
                    .unwrap_or(r.len());
                (e + 1, e + 1 + d)
            }
            None => (n, e),
        },
        _ => (n, e),
    };
    match x[a..b].strip_suffix('s') {
        Some(t) if n > 0 && t.len() > 2 && !t.ends_with('s') => {
            format!("{}{t}{}", &x[..a], &x[b..])
        }
        _ => x.to_string(),
    }
}

/// "Luật Bảo hiểm việc làm (雇用保険法)": tên luật Nhật kèm tên gốc.
fn luat_nhat(nn: Nn, s: &str, sau: u8) -> Option<String> {
    let (ten, goc) = s.strip_suffix(')')?.split_once(" (")?;
    if !goc.contains(|c: char| ('\u{3400}'..='\u{9fff}').contains(&c)) {
        return None;
    }
    match nn {
        Nn::Ja => Some(goc.to_string()),
        _ => Some(format!("{} ({goc})", tra(nn, ten, sau - 1)?)),
    }
}

/// Nhiều câu, hoặc nhiều mục ("Nghị định, CHÍNH PHỦ"; "Điều 5, Luật Việc làm"): mọi phần đều có trong
/// từ điển thì ghép bản dịch, thiếu một phần thì thôi.
fn ghep(nn: Nn, s: &str, noi: &str, sau: u8) -> Option<String> {
    let v: Vec<&str> = s.split_inclusive(noi).collect();
    if v.len() < 2 {
        return None;
    }
    let cau = noi == ". ";
    let d: Option<Vec<String>> = v
        .iter()
        .map(|x| {
            tra(
                nn,
                if cau {
                    x.trim()
                } else {
                    x.strip_suffix(noi).unwrap_or(x)
                },
                sau - 1,
            )
        })
        .collect();
    Some(d?.join(match (nn, cau) {
        (Nn::Ja, true) => "",
        (_, true) => " ",
        (Nn::Ja, false) => "、",
        _ => ", ",
    }))
}

/// Dịch một câu trạng thái dạng chữ thường (không có thẻ); không có trong từ điển thì giữ nguyên.
pub fn chu(nn: Nn, s: &str) -> String {
    tra(nn, s.trim(), 3).unwrap_or_else(|| s.to_string())
}

// ---------- Dịch HTML ----------

/// Mỗi phần giữ nguyên trong câu (hình SVG, chữ `lang="vi"`) mang một ký tự riêng để vẫn nhận ra
/// khi câu dịch đổi thứ tự.
const GIU: u32 = 0xF0000;
/// Chữ "<" thật trong nội dung, để không lẫn với thẻ.
const NHO_HON: char = '\u{E002}';

fn la_giu(c: char) -> bool {
    c as u32 >= GIU
}

/// Mã phần tử HTML về chữ. Chỉ các mã mà trang này sinh ra.
fn mo_ma(s: &str) -> String {
    if !s.contains('&') {
        return s.replace('<', "\u{E002}");
    }
    s.replace("&lt;", "\u{E002}")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", "\u{a0}")
        .replace("&amp;", "&")
}

fn dong_ma(s: &str) -> String {
    html::esc(s).replace(NHO_HON, "&lt;")
}

#[derive(Debug)]
enum Mot {
    /// Chữ đã mở mã.
    Chu(String),
    Mo(&'static str, String),
    Dong(&'static str),
    Giu(String),
}

/// Thẻ nằm trong dòng: không cắt câu.
fn trong_dong(ten: &str) -> Option<&'static str> {
    const T: [&str; 16] = [
        "a", "b", "strong", "em", "i", "span", "small", "mark", "code", "sup", "sub", "kbd", "u",
        "abbr", "time", "s",
    ];
    T.iter().find(|x| **x == ten).copied()
}

/// Thẻ không có thẻ đóng.
fn rong(ten: &str) -> bool {
    matches!(
        ten,
        "br" | "img" | "input" | "meta" | "link" | "hr" | "wbr" | "col" | "source"
    )
}

pub struct Dich<'a> {
    pub nn: Nn,
    pub base: &'a str,
    ra: String,
    cau: Vec<Mot>,
    /// Chữ chưa có trong từ điển (dùng để soát).
    pub thieu: Vec<String>,
}

/// Dịch cả trang hoặc một mảnh HTML.
pub fn dich(nn: Nn, base: &str, s: &str) -> String {
    dich_soat(nn, base, s).0
}

/// Như [`dich`], kèm các chuỗi chưa có trong từ điển.
pub fn dich_soat(nn: Nn, base: &str, s: &str) -> (String, Vec<String>) {
    let mut d = Dich {
        nn,
        base,
        ra: String::with_capacity(s.len() + s.len() / 8),
        cau: Vec::new(),
        thieu: Vec::new(),
    };
    d.chay(s);
    (d.ra, d.thieu)
}

/// Vị trí ngay sau thẻ đóng của phần tử vừa mở tại `s[0]` (thẻ mở dài `mo` byte).
fn het_phan_tu(s: &str, ten: &str, mo: usize) -> usize {
    // Dấu "<" trong mã JavaScript không phải là thẻ.
    if ten == "script" || ten == "style" {
        let d = format!("</{ten}>");
        return s[mo..].find(&d).map_or(s.len(), |x| mo + x + d.len());
    }
    let (mut i, mut sau) = (mo, 1usize);
    while let Some(k) = s[i..].find('<') {
        let p = i + k;
        let r = &s[p + 1..];
        let (dong, r) = match r.strip_prefix('/') {
            Some(x) => (true, x),
            None => (false, r),
        };
        let la = r.starts_with(ten) && r[ten.len()..].starts_with(['>', ' ', '\n']);
        let e = p + s[p..].find('>').map_or(s.len() - p, |x| x + 1);
        if la {
            sau = if dong { sau - 1 } else { sau + 1 };
            if sau == 0 {
                return e;
            }
        }
        i = e;
    }
    s.len()
}

impl Dich<'_> {
    fn chay(&mut self, s: &str) {
        let mut i = 0;
        while i < s.len() {
            let r = &s[i..];
            if !r.starts_with('<') {
                let e = r.find('<').unwrap_or(r.len());
                self.cau.push(Mot::Chu(mo_ma(&r[..e])));
                i += e;
                continue;
            }
            if r.starts_with("<!--") {
                let e = r.find("-->").map_or(r.len(), |x| x + 3);
                self.xa();
                self.ra.push_str(&r[..e]);
                i += e;
                continue;
            }
            let e = r.find('>').map_or(r.len(), |x| x + 1);
            let the = &r[..e];
            let dong = the.starts_with("</");
            let ten: String = the[1 + usize::from(dong)..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '!')
                .collect::<String>()
                .to_ascii_lowercase();
            i += e;
            if dong {
                match trong_dong(&ten) {
                    Some(t) => self.cau.push(Mot::Dong(t)),
                    None => {
                        self.xa();
                        self.ra.push_str(the);
                    }
                }
                continue;
            }
            // `lang` trên thẻ <html> là ngôn ngữ của cả trang; ở các thẻ khác là "đừng dịch".
            if ten == "html" {
                self.ra
                    .push_str(&the.replace(r#"lang="vi""#, &format!(r#"lang="{}""#, self.nn.ma())));
                continue;
            }
            let giu = the.contains(r#" lang=""#) || the.contains(r#" translate="no""#);
            let la_ten = the.contains(" data-ten");
            let moi = self.thuoc_tinh(&ten, the, giu || la_ten);
            if ten == "svg" || ten == "script" || ten == "style" {
                let h = i - e + het_phan_tu(r, &ten, e);
                let khoi = format!("{moi}{}", &s[i..h]);
                if ten == "svg" {
                    self.cau.push(Mot::Giu(khoi));
                } else {
                    self.xa();
                    self.ra.push_str(&khoi);
                }
                i = h;
            } else if (giu || la_ten) && !rong(&ten) {
                let h = i - e + het_phan_tu(r, &ten, e);
                let khoi = if la_ten {
                    self.ten(&moi, &s[i..h])
                } else {
                    format!("{moi}{}", self.vung_giu(&s[i..h]))
                };
                if trong_dong(&ten).is_some() {
                    self.cau.push(Mot::Giu(khoi));
                } else {
                    self.xa();
                    self.ra.push_str(&khoi);
                }
                i = h;
            } else if let Some(t) = trong_dong(&ten) {
                self.cau.push(Mot::Mo(t, moi));
            } else if ten == "wbr" {
                self.cau.push(Mot::Giu(moi));
            } else {
                self.xa();
                self.ra.push_str(&moi);
            }
        }
        self.xa();
    }

    /// Phần tử `data-ten` kể từ sau thẻ mở `the`.
    fn ten(&self, the: &str, s: &str) -> String {
        let (chu, dong) = s.split_at(s.rfind("</").unwrap_or(s.len()));
        let k = mo_ma(chu);
        match (!chu.contains('<'))
            .then(|| tra(self.nn, k.trim(), 2))
            .flatten()
        {
            Some(d) => format!("{}{}{dong}", the.replacen(" data-ten", "", 1), dong_ma(&d)),
            None => format!("{}{s}", the.replacen(" data-ten", r#" lang="vi""#, 1)),
        }
    }

    /// Vùng giữ nguyên: chỉ gắn tiền tố vào liên kết, và dịch các nút bấm nằm trong đó.
    fn vung_giu(&mut self, s: &str) -> String {
        let mut o = String::with_capacity(s.len() + 64);
        let mut i = 0;
        while let Some(k) = s[i..].find('<') {
            o.push_str(&s[i..i + k]);
            let r = &s[i + k..];
            let e = r.find('>').map_or(r.len(), |x| x + 1);
            if r.starts_with("<button") || r[..e].contains(" data-dich") {
                let ten: String = r[1..]
                    .chars()
                    .take_while(char::is_ascii_alphanumeric)
                    .collect();
                let h = het_phan_tu(r, &ten, e);
                let mut con = Dich {
                    nn: self.nn,
                    base: self.base,
                    ra: String::new(),
                    cau: Vec::new(),
                    thieu: Vec::new(),
                };
                con.chay(&r[..h]);
                o.push_str(&con.ra);
                self.thieu.append(&mut con.thieu);
                i += k + h;
                continue;
            }
            if r.starts_with("<a ") {
                o.push_str(&self.lien_ket(&r[..e]));
            } else {
                o.push_str(&r[..e]);
            }
            i += k + e;
        }
        o.push_str(&s[i..]);
        o
    }

    /// Gắn tiền tố ngôn ngữ vào `href`, `action`, `data-ai` cùng trang.
    fn lien_ket(&self, the: &str) -> String {
        let mut o = the.to_string();
        for t in [" href=\"", " action=\"", " data-ai=\""] {
            let Some(p) = o.find(t) else { continue };
            let p = p + t.len();
            if let Some(m) = self.duong(&o[p..]) {
                o.insert_str(p + m, self.nn.tien_to());
            }
        }
        o
    }

    /// Chỗ chèn tiền tố trong một đường dẫn của trang; None = ngoài trang, hoặc tài nguyên tĩnh.
    fn duong(&self, u: &str) -> Option<usize> {
        let r = u.strip_prefix(self.base)?;
        if !r.starts_with('/') || r.starts_with("//") {
            return None;
        }
        const TINH: [&str; 5] = [
            "/static/",
            "/manifest.",
            "/favicon",
            "/giao-thong/hinh/",
            "/sitemap",
        ];
        (!TINH.iter().any(|t| r.starts_with(t))).then_some(self.base.len())
    }

    /// Dịch các thuộc tính có chữ hiện ra hoặc được đọc lên, gắn tiền tố vào liên kết.
    fn thuoc_tinh(&mut self, ten: &str, the: &str, giu: bool) -> String {
        let mut o = self.lien_ket(the);
        let ds: &[&str] = if ten == "meta" {
            if the.contains("description\"") || the.contains("og:title") {
                &[" content=\""]
            } else {
                &[]
            }
        } else {
            &[
                " title=\"",
                " aria-label=\"",
                " placeholder=\"",
                " alt=\"",
                " label=\"",
                " data-c=\"",
            ]
        };
        for t in ds {
            let Some(p) = o.find(t) else { continue };
            let a = p + t.len();
            let Some(l) = o[a..].find('"') else { continue };
            let goc = mo_ma(&o[a..a + l]);
            // Thuộc tính của phần giữ nguyên thường là chính nội dung đó: không có thì thôi.
            let moi = match giu {
                true => tra(self.nn, &goc, 3).unwrap_or_else(|| goc.clone()),
                false => self.mot_chuoi(&goc),
            };
            if moi != goc {
                o.replace_range(a..a + l, &dong_ma(&moi));
            }
        }
        o
    }

    /// Dịch một chuỗi không có thẻ; ghi lại nếu từ điển chưa có.
    fn mot_chuoi(&mut self, s: &str) -> String {
        let t = s.trim();
        if !co_chu(t) && doi_so(self.nn, t).is_none() {
            return s.to_string();
        }
        if la_ma(t) && tra(self.nn, t, 0).is_none() {
            return s.to_string();
        }
        if let Some(d) = tra(self.nn, t, 3) {
            return s.replacen(t, &d, 1);
        }
        // Tiêu đề trang: "<tên trang> | QLaw".
        if let Some(d) = t
            .strip_suffix(html::DUOI_TIEU_DE)
            .and_then(|x| tra(self.nn, x, 3))
        {
            return format!("{d}{}", html::DUOI_TIEU_DE);
        }
        // Mô tả trang bị cắt ngắn: dịch tới chỗ còn trọn câu.
        if let Some(x) = t.strip_suffix('…') {
            let het = x.rfind(". ").map_or(x, |i| &x[..=i]);
            if let Some(d) = tra(self.nn, x.trim(), 3).or_else(|| tra(self.nn, het, 3)) {
                return d;
            }
        }
        self.thieu.push(t.to_string());
        s.to_string()
    }

    /// Cắt một đoạn ở chỗ hết câu (". " nằm ngoài mọi thẻ). Một câu thì trả None.
    fn tach_cau(v: &[Mot]) -> Option<Vec<Vec<Mot>>> {
        let mut o: Vec<Vec<Mot>> = vec![Vec::new()];
        let mut sau = 0i32;
        for m in v {
            match m {
                Mot::Chu(s) if sau == 0 => {
                    for x in s.split_inclusive(". ") {
                        if let Some(c) = o.last_mut() {
                            c.push(Mot::Chu(x.to_string()));
                        }
                        if x.ends_with(". ") {
                            o.push(Vec::new());
                        }
                    }
                }
                Mot::Mo(t, r) => {
                    sau += 1;
                    o.last_mut()?.push(Mot::Mo(t, r.clone()));
                }
                Mot::Dong(t) => {
                    sau -= 1;
                    o.last_mut()?.push(Mot::Dong(t));
                }
                Mot::Chu(s) => o.last_mut()?.push(Mot::Chu(s.clone())),
                Mot::Giu(s) => o.last_mut()?.push(Mot::Giu(s.clone())),
            }
        }
        o.retain(|x| !x.is_empty());
        (o.len() > 1).then_some(o)
    }

    /// Dịch câu đang gom rồi ghi ra.
    fn xa(&mut self) {
        if self.cau.is_empty() {
            return;
        }
        let v = std::mem::take(&mut self.cau);
        let o = self.doan(&v);
        self.ra.push_str(&o);
    }

    fn doan(&mut self, v: &[Mot]) -> String {
        // Hình và khoảng trắng ở hai đầu không thuộc về câu.
        let ngoai = |m: &Mot| match m {
            Mot::Giu(_) => true,
            Mot::Chu(s) => s.trim().is_empty(),
            _ => false,
        };
        let a = v.iter().take_while(|m| ngoai(m)).count();
        let b = v.len() - v[a..].iter().rev().take_while(|m| ngoai(m)).count();
        let mut o = String::new();
        for m in &v[..a] {
            self.nguyen(m, &mut o);
        }
        if a < b {
            // Phần giữ nguyên ở đầu, cuối cũng có thể thuộc về câu ("{1} ban hành"): thử cả câu trước.
            if (a > 0 || b < v.len()) && v.iter().any(|m| matches!(m, Mot::Giu(_))) {
                if let Some(x) = self.ca_cau(v) {
                    return x;
                }
            }
            match self.ca_cau(&v[a..b]) {
                Some(x) => o.push_str(&x),
                None => match Self::tach_cau(&v[a..b]) {
                    Some(ds) => {
                        for c in ds {
                            o.push_str(&self.doan(&c));
                        }
                    }
                    None => {
                        // Chữ xen thẻ: ghi thiếu cả câu, vì dịch rời từng mẩu dễ sai trật tự.
                        let v = &v[a..b];
                        let n = self.thieu.len();
                        self.tung_phan(v, &mut o);
                        if self.thieu.len() > n && Self::chu_xen_the(v) {
                            self.thieu.truncate(n);
                            self.thieu.extend(Self::khoa(v));
                        }
                    }
                },
            }
        }
        for m in &v[b.max(a)..] {
            self.nguyen(m, &mut o);
        }
        o
    }

    fn chu_xen_the(v: &[Mot]) -> bool {
        let (mut sau, mut chu) = (0, false);
        for m in v {
            match m {
                Mot::Mo(..) => sau += 1,
                Mot::Dong(_) => sau -= 1,
                Mot::Chu(s) if sau == 0 => chu |= co_chu(s),
                _ => {}
            }
        }
        chu && v.len() > 1
    }

    fn nguyen(&self, m: &Mot, o: &mut String) {
        match m {
            Mot::Chu(s) => o.push_str(&dong_ma(s)),
            Mot::Mo(_, r) | Mot::Giu(r) => o.push_str(r),
            Mot::Dong(t) => {
                let _ = write!(o, "</{t}>");
            }
        }
    }

    /// Câu viết trần để tra: thẻ không thuộc tính, phần giữ nguyên là một ký tự, khoảng trắng gọn.
    fn khoa(v: &[Mot]) -> Option<String> {
        let (mut k, mut n) = (String::new(), 0);
        for m in v {
            match m {
                Mot::Chu(s) => k.push_str(s),
                Mot::Mo(t, _) => {
                    let _ = write!(k, "<{t}>");
                }
                Mot::Dong(t) => {
                    let _ = write!(k, "</{t}>");
                }
                Mot::Giu(_) => {
                    k.push(char::from_u32(GIU + n)?);
                    n += 1;
                }
            }
        }
        // Chuỗi trong mã nguồn xuống dòng, thụt lề: coi mọi khoảng trắng liền nhau là một dấu cách.
        Some(
            k.split([' ', '\n', '\t'])
                .filter(|x| !x.is_empty())
                .collect::<Vec<_>>()
                .join(" "),
        )
    }

    /// Tra cả câu, thẻ viết trần; khớp thì gắn lại thẻ đủ thuộc tính theo thứ tự xuất hiện.
    fn ca_cau(&self, v: &[Mot]) -> Option<String> {
        let mo: Vec<(&str, &str)> = v
            .iter()
            .filter_map(|m| match m {
                Mot::Mo(t, r) => Some((*t, r.as_str())),
                _ => None,
            })
            .collect();
        let giu: Vec<&str> = v
            .iter()
            .filter_map(|m| match m {
                Mot::Giu(r) => Some(r.as_str()),
                _ => None,
            })
            .collect();
        let k = Self::khoa(v)?;
        if !co_chu(&k) && doi_so(self.nn, &k).is_none() {
            return None;
        }
        let d = tra(self.nn, &k, 3)?;
        // Ghép lại: thẻ mở thứ n cùng tên lấy thuộc tính của thẻ gốc thứ n; <a2> chỉ rõ thẻ thứ 2.
        let mut o = String::new();
        let mut dem: HashMap<&str, usize> = HashMap::new();
        let chu = |s: &str, o: &mut String| {
            for c in s.chars() {
                match la_giu(c) {
                    true => o.push_str(giu.get((c as u32 - GIU) as usize).unwrap_or(&"")),
                    false => o.push_str(&dong_ma(c.encode_utf8(&mut [0; 4]))),
                }
            }
        };
        let mut r = d.as_str();
        while let Some(p) = r.find('<') {
            chu(&r[..p], &mut o);
            let e = p + r[p..].find('>')? + 1;
            let ten = &r[p + 1..e - 1];
            if ten.starts_with('/') {
                let _ = write!(
                    o,
                    "<{}>",
                    ten.trim_end_matches(|c: char| c.is_ascii_digit())
                );
            } else {
                let t = ten.trim_end_matches(|c: char| c.is_ascii_digit());
                let n = match ten[t.len()..].parse::<usize>() {
                    Ok(n) => n,
                    Err(_) => {
                        let c = dem.entry(t).or_default();
                        *c += 1;
                        *c
                    }
                };
                o.push_str(mo.iter().filter(|x| x.0 == t).nth(n.checked_sub(1)?)?.1);
            }
            r = &r[e..];
        }
        chu(r, &mut o);
        let trai = matches!(v.first(), Some(Mot::Chu(s)) if s.starts_with(char::is_whitespace));
        let phai = matches!(v.last(), Some(Mot::Chu(s)) if s.ends_with(char::is_whitespace));
        Some(format!(
            "{}{o}{}",
            if trai { " " } else { "" },
            if phai { " " } else { "" }
        ))
    }

    /// Từ điển không có cả câu: dịch từng chữ, từng thẻ con.
    fn tung_phan(&mut self, v: &[Mot], o: &mut String) {
        let mut i = 0;
        while i < v.len() {
            match &v[i] {
                Mot::Chu(s) => {
                    let d = self.mot_chuoi(s);
                    o.push_str(&dong_ma(&d));
                    i += 1;
                }
                Mot::Mo(t, r) => {
                    // Tìm thẻ đóng tương ứng.
                    let (mut sau, mut j) = (1, i + 1);
                    while j < v.len() {
                        match &v[j] {
                            Mot::Mo(x, _) if x == t => sau += 1,
                            Mot::Dong(x) if x == t => sau -= 1,
                            _ => {}
                        }
                        if sau == 0 {
                            break;
                        }
                        j += 1;
                    }
                    o.push_str(r);
                    let con = self.doan(&v[i + 1..j]);
                    o.push_str(&con);
                    if j < v.len() {
                        let _ = write!(o, "</{t}>");
                    }
                    i = j + 1;
                }
                m => {
                    self.nguyen(m, o);
                    i += 1;
                }
            }
        }
    }
}

// ---------- Lớp nối với máy chủ ----------

/// Từ điển cho `app.js`, phát thành một file JavaScript đặt `window.QLAW_DICH`.
pub fn js(nn: Nn) -> &'static str {
    static S: OnceLock<[String; 2]> = OnceLock::new();
    let s = S.get_or_init(|| {
        let f = FILES.iter().find(|f| f.0 == "js.txt").map_or("", |f| f.1);
        let m = doc_file("js.txt", f).unwrap_or_default();
        [1, 2].map(|k| {
            let o: serde_json::Map<String, serde_json::Value> = m
                .iter()
                .map(|x| (x[0].clone(), x[k].clone().into()))
                .collect();
            format!("window.QLAW_DICH={};", serde_json::Value::Object(o))
        })
    });
    match nn {
        Nn::Vi => "",
        Nn::En => &s[0],
        Nn::Ja => &s[1],
    }
}

/// Mọi file từ điển nối lại, để tính mã phiên bản của tài nguyên tĩnh.
pub fn moi_file() -> impl Iterator<Item = u8> {
    FILES.iter().flat_map(|f| f.1.bytes())
}

/// Nút chọn ngôn ngữ; `duong` là đường dẫn kèm tham số của trang đang mở, không có tiền tố ngôn ngữ.
fn nut(nn: Nn, base: &str, duong: &str) -> String {
    let nhan = match nn {
        Nn::Vi => "Ngôn ngữ",
        Nn::En => "Language",
        Nn::Ja => "言語",
    };
    // Tên cho trình đọc màn hình bắt đầu bằng đúng chữ đang hiện trên nút ("VI").
    let ma = nn.ma().to_uppercase();
    let lk = cac_ngon_ngu(nn, base, duong);
    format!(
        r#"<div class="qh-m nn qh-rong" translate="no"><button type="button" translate="no" aria-expanded="false" aria-controls="m-nn" aria-label="{ma}, {nhan}: {}">{ma}</button><div class="qh-bang" id="m-nn">{lk}</div></div>"#,
        nn.ten()
    )
}

fn cac_ngon_ngu(nn: Nn, base: &str, duong: &str) -> String {
    let mut s = String::new();
    for x in Nn::HET {
        let _ = write!(
            s,
            r#"<a href="{base}{}{}" lang="{}" hreflang="{}"{}>{}</a>"#,
            x.tien_to(),
            html::esc(duong),
            x.ma(),
            x.ma(),
            if x == nn {
                r#" aria-current="true""#
            } else {
                ""
            },
            x.ten()
        );
    }
    s
}

/// Trang mà phần lớn nội dung là giao diện nên bản tiếng Anh, tiếng Nhật đáng được lập chỉ mục.
/// Trang nội dung luật chưa dịch thì trỏ canonical về bản tiếng Việt.
fn co_ban_rieng(app: &App, duong: &str) -> bool {
    if let Some(id) = duong.strip_prefix("/van-ban/") {
        return app.ban_dich.contains_key(id);
    }
    matches!(
        duong,
        "/" | "/ban-dich"
            | "/danh-muc"
            | "/tong-hop"
            | "/huong-dan"
            | super::ve::DUONG
            | "/thay-doi"
            | "/quoc-te"
            | "/giao-thong/bien-bao"
    ) || duong == super::giao_thong::DUONG
}

/// Điền nút ngôn ngữ, thẻ hreflang và canonical vào trang đã dựng (và đã dịch).
fn hoan_tat(app: &App, nn: Nn, duong: &str, mut s: String) -> String {
    if let Some(p) = s.find(CHO_NUT) {
        s.replace_range(p..p + CHO_NUT.len(), &nut(nn, &app.base, duong));
    }
    if let Some(p) = s.find(CHO_NN) {
        let lk = cac_ngon_ngu(nn, &app.base, duong);
        let muc = format!(r#"<div class="cai-nn" translate="no">{lk}</div>"#);
        s.replace_range(p..p + CHO_NN.len(), &muc);
    }
    if let Some(p) = s.rfind(CHO_JS) {
        // Từ điển của app.js phải chạy trước app.js.
        let js = if nn == Nn::Vi {
            String::new()
        } else {
            format!(
                r#"<script src="{}/static/dich-{}.js?v={}"></script>"#,
                app.base,
                nn.ma(),
                html::asset_v()
            )
        };
        s.replace_range(p..p + CHO_JS.len(), &js);
    }
    let Some(p) = s.find(CHO_DAU) else { return s };
    let mut dau = String::new();
    const CAN: &str = r#"<link rel="canonical" href=""#;
    let goc = app.site_origin();
    let can = s[..p].find(CAN).map(|c| c + CAN.len()).and_then(|a| {
        let l = s[a..].find('"')?;
        let path = s[a..a + l].strip_prefix(goc)?.to_string();
        Some((a, l, path))
    });
    let rieng = can.as_ref().filter(|c| co_ban_rieng(app, &c.2));
    if let Some((_, _, path)) = rieng {
        for x in Nn::HET {
            let _ = write!(
                dau,
                r#"<link rel="alternate" hreflang="{}" href="{goc}{}{path}">"#,
                x.ma(),
                x.tien_to()
            );
        }
        let _ = write!(
            dau,
            r#"<link rel="alternate" hreflang="x-default" href="{goc}{path}">"#
        );
    }
    s.replace_range(p..p + CHO_DAU.len(), &dau);
    if nn != Nn::Vi {
        if let Some((a, ..)) = rieng {
            s.insert_str(a + goc.len(), nn.tien_to());
        }
        if let Some((_, _, path)) = rieng {
            // Thẻ chia sẻ cũng trỏ về đúng bản ngôn ngữ đang xem.
            s = s.replacen(
                &format!(r#"og:url" content="{goc}{path}""#),
                &format!(r#"og:url" content="{goc}{}{path}""#, nn.tien_to()),
                1,
            );
        }
        s = s.replacen(
            r#"og:locale" content="vi_VN""#,
            &format!(r#"og:locale" content="{}""#, nn.og()),
            1,
        );
    }
    s
}

/// Tách tiền tố ngôn ngữ khỏi đường dẫn (sau `base`).
fn tach(duong: &str) -> (Nn, &str) {
    for nn in [Nn::En, Nn::Ja] {
        if let Some(r) = duong.strip_prefix(nn.tien_to()) {
            if r.is_empty() {
                return (nn, "/");
            }
            if r.starts_with('/') {
                return (nn, r);
            }
        }
    }
    (Nn::Vi, duong)
}

/// Lớp ngôn ngữ, bọc ngoài toàn bộ đường dẫn của trang.
pub async fn lop(State(app): State<Arc<App>>, mut req: Request, next: Next) -> Response {
    let uri = req.uri().clone();
    let Some(sau) = uri.path().strip_prefix(app.base.as_str()) else {
        return next.run(req).await;
    };
    let (nn, duong) = tach(sau);
    let duong = match uri.query() {
        Some(q) => format!("{duong}?{q}"),
        None => duong.to_string(),
    };
    if nn != Nn::Vi {
        match format!("{}{duong}", app.base).parse::<Uri>() {
            Ok(u) => *req.uri_mut() = u,
            Err(_) => return next.run(req).await,
        }
    }
    req.extensions_mut().insert(nn);
    let r = next.run(req).await;
    let loai = r
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let (mut p, body) = r.into_parts();
    if nn != Nn::Vi {
        let toi = p
            .headers
            .get(header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|u| u.strip_prefix(app.base.as_str()))
            .filter(|u| u.starts_with('/'))
            .map(|u| format!("{}{}{u}", app.base, nn.tien_to()));
        if let Some(v) = toi.and_then(|u| HeaderValue::from_str(&u).ok()) {
            p.headers.insert(header::LOCATION, v);
        }
    }
    let html = loai.starts_with("text/html");
    let khac = nn != Nn::Vi
        && (duong.starts_with("/tim/ai") && loai.starts_with("text/plain")
            || duong.starts_with("/goi-y") && loai.starts_with("application/json"));
    if !html && !khac {
        return Response::from_parts(p, body);
    }
    // Trang do chính máy này dựng nên không giới hạn cỡ.
    let Ok(b) = to_bytes(body, usize::MAX).await else {
        p.status = axum::http::StatusCode::INTERNAL_SERVER_ERROR;
        return Response::from_parts(p, Body::empty());
    };
    p.headers.remove(header::CONTENT_LENGTH);
    let s = String::from_utf8_lossy(&b).into_owned();
    let a = app.clone();
    let viec = move || {
        if html {
            let s = match nn {
                Nn::Vi => s,
                _ => dich(nn, &a.base, &s),
            };
            hoan_tat(&a, nn, &duong, s)
        } else if loai.starts_with("text/plain") {
            chu(nn, &s)
        } else {
            goi_y(nn, &a.base, &s)
        }
    };
    // Văn bản dài vài MB: dịch ngoài luồng async. Trang tiếng Việt chỉ chèn hai chỗ nên làm ngay.
    let s = if nn == Nn::Vi {
        viec()
    } else {
        tokio::task::spawn_blocking(viec).await.unwrap_or_default()
    };
    Response::from_parts(p, Body::from(s))
}

/// Gợi ý khi gõ, `[[giá trị, nhãn, địa chỉ], ...]`: dịch nhãn, gắn tiền tố vào địa chỉ. Chữ chính
/// chỉ dịch khi nó là tên công cụ, tên bảng của trang; câu hỏi và tên thẻ giữ tiếng Việt.
fn goi_y(nn: Nn, base: &str, s: &str) -> String {
    let Ok(mut v) = serde_json::from_str::<Vec<(String, String, String)>>(s) else {
        return s.to_string();
    };
    for x in v.iter_mut() {
        if ["Công cụ tính", "Mức phạt giao thông", "Tra bảng"].contains(&x.1.as_str()) {
            x.0 = chu(nn, &x.0);
        }
        x.1 = chu(nn, &x.1);
        if x.2.starts_with(base) {
            x.2.insert_str(base.len(), nn.tien_to());
        }
    }
    serde_json::to_string(&v).unwrap_or_else(|_| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chỗ trống và thẻ của một câu, để so câu gốc với câu dịch.
    fn khung(s: &str) -> Vec<String> {
        let re = regex::Regex::new(r"\{[=?]?(\d+)\}|</?([a-z]+)\d*>").unwrap();
        let mut v: Vec<String> = re
            .captures_iter(s)
            .map(|c| {
                c.get(1).map_or_else(
                    || {
                        c[0].trim_end_matches(|x: char| x == '>' || x.is_ascii_digit())
                            .into()
                    },
                    |x| x.as_str().to_string(),
                )
            })
            .collect();
        v.sort();
        v
    }

    #[test]
    fn tu_dien_dung_dang() {
        let mut thay: HashMap<String, String> = HashMap::new();
        for (ten, s) in FILES {
            for m in doc_file(ten, s).unwrap() {
                for k in 1..3 {
                    assert_eq!(
                        khung(&m[0]),
                        khung(&m[k]),
                        "{ten}: thẻ hoặc chỗ trống lệch: {m:?}"
                    );
                }
                // js.txt là từ điển riêng của app.js nên được phép lặp lại câu ở file khác.
                if *ten != "js.txt" {
                    if let Some(cu) = thay.insert(m[0].clone(), ten.to_string()) {
                        panic!("câu lặp ở {cu} và {ten}: {}", m[0]);
                    }
                }
            }
        }
    }

    #[test]
    fn mau_cau_va_so() {
        let m = tach_mau("Năm {1}: {2} văn bản");
        assert_eq!(
            khop(&m, "Năm 2024: 1.234 văn bản").unwrap(),
            vec![(1, "2024"), (2, "1.234")]
        );
        assert!(khop(&m, "Năm : 3 văn bản").is_none());
        assert!(khop(&m, "Năm 2024: 3 văn bản khác").is_none());
        assert_eq!(doi_so(Nn::En, "1.234.567").as_deref(), Some("1,234,567"));
        assert_eq!(doi_so(Nn::En, "12,5").as_deref(), Some("12.5"));
        assert_eq!(doi_so(Nn::En, "2024"), None);
        assert_eq!(doi_so(Nn::En, "01/07/2025").as_deref(), Some("1 Jul 2025"));
        assert_eq!(
            doi_so(Nn::Ja, "01/07/2025").as_deref(),
            Some("2025年7月1日")
        );
        assert_eq!(doi_so(Nn::En, "31/2024/QH"), None);
    }

    #[test]
    fn giu_noi_dung_luat_va_gan_tien_to() {
        let s = r##"<p>Đóng</p><div lang="vi"><p>Đóng <a href="/luat/van-ban/x">Đóng</a></p><div>Đóng</div><button title="Đóng">Đóng</button></div><a href="/luat/tim?q=a">Đóng</a><a href="/luat/static/x.css">Đóng</a><a href="https://a.vn/">a &lt; b</a><a href="#d">x</a>"##;
        let o = dich(Nn::En, "/luat", s);
        assert!(o.starts_with("<p>Close</p>"), "{o}");
        assert!(
            o.contains(r#"<p>Đóng <a href="/luat/en/van-ban/x">Đóng</a></p><div>Đóng</div>"#),
            "{o}"
        );
        assert!(o.contains(r#"<button title="Close">Close</button>"#), "{o}");
        assert!(o.contains(r#"<a href="/luat/en/tim?q=a">Close</a>"#), "{o}");
        assert!(
            o.contains(r#"href="/luat/static/x.css""#) && o.contains(r#"href="https://a.vn/""#)
        );
        assert!(o.contains("a &lt; b") && o.contains(r##"href="#d""##));
    }

    #[test]
    fn khong_dich_lam_ten_ngoai_tu_dien() {
        // Tên chưa có bản dịch giữ nguyên cả câu, không bị thay từng mẩu.
        for t in [
            "Điều kiện cấp chứng chỉ",
            "Số ngày hưởng trợ cấp",
            "Xây dựng, thẩm định, ban hành quy chuẩn",
            "Trách nhiệm đối với gia đình đến 18 tuổi",
        ] {
            assert_eq!(tra(Nn::En, t, 3), None, "{t}");
        }
        assert_eq!(
            tra(Nn::En, "Điều 12. Điều kiện cấp chứng chỉ", 3).as_deref(),
            Some("Article 12. Điều kiện cấp chứng chỉ")
        );
        assert_eq!(
            tra(Nn::Ja, "điểm đ khoản 2 Điều 5a", 3).as_deref(),
            Some("第5a条第2項đ号")
        );
        assert_eq!(
            tra(Nn::En, "Nghị định, CHÍNH PHỦ", 3).as_deref(),
            Some("Decree, Government")
        );
        assert_eq!(
            tra(Nn::En, "1 văn bản, 1 điều khớp.", 3).as_deref(),
            Some("1 document, 1 matching article.")
        );
    }

    /// Mọi câu app.js đưa qua T() phải có trong js.txt.
    #[test]
    fn app_js_du_tu() {
        let s = FILES.iter().find(|f| f.0 == "js.txt").unwrap().1;
        let co: Vec<String> = doc_file("js.txt", s)
            .unwrap()
            .into_iter()
            .map(|m| m[0].clone())
            .collect();
        let re = regex::Regex::new(r"\bT\('([^']+)'").unwrap();
        let js = include_str!("app.js");
        assert!(re.captures_iter(js).count() > 40);
        for c in re.captures_iter(js) {
            assert!(co.iter().any(|x| *x == c[1]), "js.txt thiếu: {}", &c[1]);
        }
    }

    #[test]
    fn tach_tien_to() {
        assert_eq!(tach("/en"), (Nn::En, "/"));
        assert_eq!(tach("/ja/tim"), (Nn::Ja, "/tim"));
        assert_eq!(tach("/english"), (Nn::Vi, "/english"));
        assert_eq!(tach("/"), (Nn::Vi, "/"));
    }

    /// Câu chỉ hiện khi máy có mô hình AI hoặc bản scan có bảng, test trang web không dựng được.
    #[test]
    fn cau_hiem_du_ban_dich() {
        let html = r##"<p><b>AI chọn</b><em>Khớp cao</em><span>AI đã đọc 31 điều gần với câu hỏi trong <span class="num">4,2</span> giây và chọn 3 điều phù hợp nhất.</span></p>
<p><b>AI chọn</b><em>AI chưa chắc</em><span>AI đã đọc 20 điều gần với câu hỏi trong <span class="num">0,8</span> giây và chọn 3 điều phù hợp nhất. Mô hình đọc kỹ đang bận nên lượt này dùng mô hình nhỏ hơn.</span></p>
<p>Đang chờ tới lượt, phía trước còn 2 câu hỏi. Kết quả bên dưới đã đủ để đọc trước.</p>
<p>AI đang đọc kỹ khoảng 30 điều để chọn điều hợp câu hỏi nhất, mất vài giây…</p>
<h2>Ảnh trang gốc có bảng</h2><p>Bảng trong bản scan bị máy đọc sai số và vỡ cột. 5 trang dưới đây là ảnh chụp từ file gốc; bấm vào ảnh để xem to.</p>
<img alt="Trang 3 của bản gốc, có bảng"><figcaption>Trang 3, <a href="#">mở file gốc</a></figcaption>
<summary>Chữ máy đọc từ một bảng, có thể sai số; <a href="#anh-bang">xem ảnh gốc</a></summary>"##;
        for nn in [Nn::En, Nn::Ja] {
            assert_eq!(dich_soat(nn, "", html).1, Vec::<String>::new(), "{nn:?}");
        }
    }
}
