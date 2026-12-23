//! Sửa tiếng bị nhận dạng sai dấu trong văn bản scan ("hêt hiệu lực" → "hết hiệu lực").
//!
//! Chỉ sửa khi tiếng sai đứng cạnh đúng tiếng ghi trong bảng `sua-ocr.txt`: cặp đó không có trong văn
//! bản lành, còn cặp đã sửa thì rất thường gặp. Tên riêng (chữ hoa giữa câu) giữ nguyên, trừ vài từ hay
//! viết hoa trong văn bản pháp luật.

use crate::build::VanBan;
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Câu ghi thêm vào ghi chú của văn bản đã được sửa.
pub const GHI_CHU: &str =
    "Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn.";

/// Từ thường viết hoa giữa câu mà không phải tên riêng.
const HOA_DUOC: [&str; 32] = [
    "điều", "luật", "đất", "đai", "quốc", "nghị", "quyết", "định", "số", "tòa", "án", "thủ",
    "tướng", "chính", "phủ", "bộ", "ủy", "hội", "đồng", "nhà", "nước", "viện", "kiểm", "sát", "tổ",
    "chức", "khoản", "điểm", "đấu", "thầu", "chương", "quyền",
];

/// Ngữ cảnh: (tiếng sai, tiếng bên cạnh, tiếng bên cạnh đứng trước?).
type Khoa = (&'static str, &'static str, bool);

fn bang() -> &'static HashMap<Khoa, &'static str> {
    static B: OnceLock<HashMap<Khoa, &'static str>> = OnceLock::new();
    B.get_or_init(|| {
        let mut b = HashMap::new();
        for l in include_str!("sua-ocr.txt").lines() {
            if l.starts_with('#') {
                continue;
            }
            let c: Vec<&str> = l.split('\t').collect();
            if let [sai, dung, truoc, sau] = c[..] {
                b.extend(
                    truoc
                        .split(' ')
                        .filter(|x| !x.is_empty())
                        .map(|x| ((sai, x, true), dung)),
                );
                b.extend(
                    sau.split(' ')
                        .filter(|x| !x.is_empty())
                        .map(|x| ((sai, x, false), dung)),
                );
            }
        }
        b
    })
}

/// Một tiếng (chuỗi chữ cái), một số hoặc một dấu câu trong dòng.
struct Tieng {
    tu: usize,
    den: usize,
    /// Chữ thường để tra bảng; số là "0".
    khoa: String,
    la_chu: bool,
}

fn tach(s: &str) -> Vec<Tieng> {
    let loai = |c: char| {
        if c.is_alphabetic() {
            1
        } else if c.is_ascii_digit() {
            2
        } else {
            0
        }
    };
    let mut ra: Vec<Tieng> = Vec::new();
    let mut truoc = 0;
    for (i, c) in s.char_indices().filter(|x| !x.1.is_whitespace()) {
        let l = loai(c);
        let den = i + c.len_utf8();
        match ra.last_mut() {
            Some(t) if l != 0 && l == truoc && t.den == i => {
                t.den = den;
            }
            _ => ra.push(Tieng {
                tu: i,
                den,
                khoa: String::new(),
                la_chu: l == 1,
            }),
        }
        truoc = l;
    }
    for t in &mut ra {
        let x = &s[t.tu..t.den];
        t.khoa = if x.starts_with(|c: char| c.is_ascii_digit()) {
            "0".into()
        } else {
            x.to_lowercase()
        };
    }
    ra
}

/// Viết tiếng đã sửa theo kiểu hoa, thường của tiếng cũ.
fn theo_kieu(cu: &str, moi: &str) -> String {
    let hoa: Vec<bool> = cu.chars().map(char::is_uppercase).collect();
    if hoa.len() > 1 && hoa.iter().all(|&h| h) {
        return moi.to_uppercase();
    }
    let mut c = moi.chars();
    match c.next() {
        Some(d) if hoa.first() == Some(&true) => d.to_uppercase().chain(c).collect(),
        _ => moi.to_string(),
    }
}

/// Sửa một dòng; không có gì để sửa thì trả lại nguyên dòng.
pub fn sua(s: &str) -> Cow<'_, str> {
    static QH: OnceLock<regex::Regex> = OnceLock::new();
    // "QHI5", "QHI15": số khóa Quốc hội có chữ số 1 đọc thành chữ I.
    let qh = QH.get_or_init(|| regex::Regex::new(r"/QHI1?(\d)\b").unwrap());
    // "quy định chỉ tiết" và "kê từ ngày" cần nhìn cả hai bên: "quy định chỉ" và "thống kê từ ngày" là chữ lành.
    static HAI_BEN: OnceLock<regex::Regex> = OnceLock::new();
    let hai_ben = HAI_BEN.get_or_init(|| {
        regex::Regex::new(r"(định )chỉ( tiết(?: kiệm)?)|(\w+[,;]? )?kê( từ (?:ngày|thời|khi))")
            .unwrap()
    });
    let mut kq = qh.replace_all(s, "/QH1$1");
    let moi = hai_ben.replace_all(&kq, |c: &regex::Captures| {
        if let (Some(a), Some(b)) = (c.get(1), c.get(2)) {
            let chi = if b.as_str().ends_with("kiệm") {
                "chỉ"
            } else {
                "chi"
            };
            return format!("{}{chi}{}", a.as_str(), b.as_str());
        }
        let truoc = c.get(3).map_or("", |x| x.as_str());
        let ke = if ["liệt ", "thống ", "bảng "].contains(&truoc.to_lowercase().as_str()) {
            "kê"
        } else {
            "kể"
        };
        format!("{truoc}{ke}{}", &c[4])
    });
    if moi != kq {
        kq = Cow::Owned(moi.into_owned());
    }
    // Sửa xong một tiếng thì tiếng bên cạnh mới có đủ ngữ cảnh, nên đi vài lượt.
    for _ in 0..4 {
        match mot_luot(&kq) {
            Some(moi) => kq = Cow::Owned(moi),
            None => break,
        }
    }
    kq
}

fn mot_luot(s: &str) -> Option<String> {
    if s.is_ascii() {
        return None;
    }
    let t = tach(s);
    let b = bang();
    let mut ra = String::new();
    let mut xong = 0;
    for i in 0..t.len() {
        if !t[i].la_chu {
            continue;
        }
        let tra = |j: Option<usize>, truoc: bool| {
            let k = t.get(j?)?;
            b.get(&(t[i].khoa.as_str(), k.khoa.as_str(), truoc))
                .copied()
        };
        let (a, c) = (tra(i.checked_sub(1), true), tra(Some(i + 1), false));
        // Hai bên gợi ý khác nhau thì để yên.
        let dung = match (a, c) {
            (Some(a), Some(c)) if a != c => continue,
            (a, c) => a.or(c),
        };
        let Some(dung) = dung else { continue };
        let cu = &s[t[i].tu..t[i].den];
        let mut chu = cu.chars();
        let hoa_dau = chu.next().is_some_and(char::is_uppercase);
        let hoa_het = hoa_dau && cu.chars().count() > 1 && chu.all(char::is_uppercase);
        let dau_cau = i == 0 || !t[i - 1].la_chu;
        if hoa_dau && !hoa_het && !dau_cau && !HOA_DUOC.contains(&dung) {
            continue;
        }
        ra.push_str(&s[xong..t[i].tu]);
        ra.push_str(&theo_kieu(cu, dung));
        xong = t[i].den;
    }
    if xong == 0 {
        return None;
    }
    ra.push_str(&s[xong..]);
    Some(ra)
}

/// Sửa nội dung một văn bản nhận dạng từ bản scan, ghi rõ trong ghi chú khi có sửa. Trả về có sửa hay không.
pub fn sua_van_ban(d: &mut VanBan) -> bool {
    if !d.ghi_chu.as_deref().is_some_and(|g| g.contains("OCR")) {
        return false;
    }
    let mut co = false;
    let dong = d
        .cau_truc
        .iter_mut()
        .flat_map(|n| std::iter::once(&mut n.tieu_de).chain(n.noi_dung.iter_mut()));
    for l in dong {
        if let Cow::Owned(moi) = sua(l) {
            if moi != *l {
                *l = moi;
                co = true;
            }
        }
    }
    if let Some(g) = d.ghi_chu.as_mut().filter(|g| co && !g.contains(GHI_CHU)) {
        g.push(' ');
        g.push_str(GHI_CHU);
    }
    co
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sua_dieu_hieu_luc() {
        assert_eq!(
            sua("2. Luật Đất đai số 31/2024/QHI5 hêt hiệu lực kê từ ngày Luật này có hiệu lực, trừ khoản 4 Điêu 5."),
            "2. Luật Đất đai số 31/2024/QH15 hết hiệu lực kể từ ngày Luật này có hiệu lực, trừ khoản 4 Điều 5."
        );
        assert_eq!(sua("Luật sô 142/2025/QHI15"), "Luật số 142/2025/QH15");
        assert_eq!(
            sua("Chính phủ quy định chỉ tiết Điều này; có hiệu lực 03 năm kê từ ngày ký đôi với đất."),
            "Chính phủ quy định chi tiết Điều này; có hiệu lực 03 năm kể từ ngày ký đối với đất."
        );
        assert_eq!(sua("SỬA ĐÔI, BÔ SUNG"), "SỬA ĐỔI, BỔ SUNG");
    }

    #[test]
    fn de_yen_chu_lanh_va_ten_rieng() {
        for s in [
            "Kê khai thuế theo quy định tại Điều 5",
            "Số liệu thống kê từ ngày 01/01",
            "quy định chỉ tiết kiệm phần này",
            "Hộ gia đình ông Trần Văn Câp",
            "sô cô la và cô dâu",
            "",
        ] {
            assert!(matches!(sua(s), Cow::Borrowed(_)), "{s}");
        }
    }

    #[test]
    fn sua_hai_lan_nhu_mot_lan() {
        let s = "thâm quyên quyêt định đâu tư của Thủ tướng Chính phú";
        let mot = sua(s).into_owned();
        assert_eq!(mot, "thẩm quyền quyết định đầu tư của Thủ tướng Chính phủ");
        assert_eq!(sua(&mot), mot);
    }
}
