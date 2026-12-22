//! Nhận ra câu hỏi tiếng Anh, tiếng Nhật. Kho chỉ có văn bản tiếng Việt, nên các câu này không
//! khớp từ được; máy tìm so thẳng theo nghĩa (mô hình nhúng và mô hình đọc kỹ đều đa ngữ).

/// Thứ tiếng của câu hỏi, khi không phải tiếng Việt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tieng {
    Anh,
    Nhat,
}

/// Các vần tiếng Việt viết không dấu, không kể phụ âm cuối.
const VAN: [&str; 50] = [
    "a", "e", "i", "o", "u", "y", "ai", "ao", "au", "ay", "eo", "eu", "ia", "ie", "ieu", "iu",
    "oa", "oai", "oao", "oay", "oe", "oeo", "oi", "oo", "ua", "uai", "uao", "uau", "uay", "ue",
    "ueo", "ueu", "ui", "uia", "uie", "uo", "uoi", "uou", "uu", "uy", "uya", "uye", "uyu", "ye",
    "yeu", "ya", "yu", "uoa", "uoe", "uoai",
];
const DAU: [&str; 28] = [
    "ngh", "ng", "nh", "ch", "gh", "gi", "kh", "ph", "qu", "th", "tr", "b", "c", "d", "g", "h",
    "k", "l", "m", "n", "p", "q", "r", "s", "t", "v", "x", "",
];
const CUOI: [&str; 9] = ["ch", "ng", "nh", "c", "m", "n", "p", "t", ""];

/// Từ viết không dấu này có thể là một âm tiết tiếng Việt không.
fn am_tiet_viet(w: &str) -> bool {
    DAU.iter()
        .filter_map(|d| w.strip_prefix(d))
        .flat_map(|con| CUOI.iter().filter_map(move |c| con.strip_suffix(c)))
        .any(|van| VAN.contains(&van))
}

/// Từ hỏi tiếng Anh không trùng với âm tiết tiếng Việt nào viết không dấu.
const TU_HOI_ANH: [&str; 9] = [
    "what", "how", "when", "which", "where", "who", "does", "is", "are",
];

fn chu_nhat(c: char) -> bool {
    matches!(c, '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{ff66}'..='\u{ff9d}')
}

/// Thứ tiếng của câu hỏi; None = tiếng Việt (có dấu hoặc không dấu) hoặc không rõ.
pub fn nhan_ra(q: &str) -> Option<Tieng> {
    if q.chars().any(chu_nhat) {
        return Some(Tieng::Nhat);
    }
    // Có chữ ngoài bảng chữ cái tiếng Anh ("đ", "ư", "ế"): tiếng Việt.
    if q.chars().any(|c| c.is_alphabetic() && !c.is_ascii()) {
        return None;
    }
    let q = q.to_ascii_lowercase();
    // Bỏ chữ viết tắt không nguyên âm ("tncn", "gplx") và chữ dính số: không cho biết thứ tiếng.
    let tu: Vec<&str> = q
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| w.len() > 1 && w.bytes().all(|b| b.is_ascii_alphabetic()))
        .filter(|w| w.contains(['a', 'e', 'i', 'o', 'u', 'y']))
        .collect();
    let la = tu.iter().filter(|w| !am_tiet_viet(w)).count();
    // Câu có từ hỏi tiếng Anh thì ít từ lạ hơn cũng đủ ("what can I do if my company...").
    let hoi = tu.iter().any(|w| TU_HOI_ANH.contains(w));
    (la >= 2 && la * if hoi { 3 } else { 2 } >= tu.len()).then_some(Tieng::Anh)
}

/// Câu đủ dài để tìm theo nghĩa: từ hai từ, hoặc từ bốn chữ Nhật (tiếng Nhật viết liền).
pub fn du_dai(q: &str) -> bool {
    q.split_whitespace().count() >= 2 || q.chars().filter(|&c| chu_nhat(c)).count() >= 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tieng_viet_khong_nham() {
        for q in [
            "điều kiện kết hôn",
            "dieu kien ket hon",
            "thoi han su dung dat",
            "cach tinh thue tncn",
            "nghi thai san duoc bao nhieu thang",
            "muc phat o to chay qua toc do",
            "quyen thua ke cua con ngoai gia thu",
            "nguoi khuyet tat duoc tro cap gi",
            "nghiep vu ke toan",
            "ban hang facebook co phai nop thue",
            "dang ky kinh doanh online tren facebook",
            "nd 168/2024/nd-cp",
            "31/2024/QH15",
            "VAT",
            "",
        ] {
            assert_eq!(nhan_ra(q), None, "{q}");
        }
    }

    #[test]
    fn nhan_ra_anh_va_nhat() {
        for q in [
            "conditions for marriage",
            "What is the maximum probation period?",
            "how many days of annual leave",
            "minimum wage",
            "What can I do if my company does not pay my salary on time?",
        ] {
            assert_eq!(nhan_ra(q), Some(Tieng::Anh), "{q}");
        }
        assert_eq!(nhan_ra("産休は何か月取れますか"), Some(Tieng::Nhat));
        assert_eq!(nhan_ra("VATの税率"), Some(Tieng::Nhat));
    }

    #[test]
    fn do_dai() {
        assert!(du_dai("kết hôn"));
        assert!(!du_dai("hưu"));
        assert!(du_dai("結婚の条件"));
        assert!(!du_dai("結婚"));
    }
}
