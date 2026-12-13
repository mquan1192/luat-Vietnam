//! Chuyển chữ mã TCVN3 (ABC, phông .VnTime/.VnTimeH) sang Unicode.
//!
//! Văn bản cũ (trước khoảng 2006) trên vanban.chinhphu.vn hay soạn bằng phông TCVN3: mỗi chữ có dấu
//! là một byte 0xA1–0xFE, LibreOffice đọc thành ký tự Latin-1 nên ra chữ kiểu "LuËt d©n sù".
//! Bảng dưới theo TCVN 5712:1993 (VN3). Phông chữ hoa (.VnTimeH) dùng cùng mã chữ thường;
//! đoạn có chữ Latin không dấu toàn in hoa thì in hoa cả đoạn sau khi chuyển.

/// Mã TCVN3 → chữ Unicode (NFC).
fn map(c: char) -> Option<char> {
    Some(match c as u32 {
        0xA1 => 'Ă',
        0xA2 => 'Â',
        0xA3 => 'Ê',
        0xA4 => 'Ô',
        0xA5 => 'Ơ',
        0xA6 => 'Ư',
        0xA7 => 'Đ',
        0xA8 => 'ă',
        0xA9 => 'â',
        0xAA => 'ê',
        0xAB => 'ô',
        0xAC => 'ơ',
        0xAD => 'ư',
        0xAE => 'đ',
        0xB5 => 'à',
        0xB6 => 'ả',
        0xB7 => 'ã',
        0xB8 => 'á',
        0xB9 => 'ạ',
        0xBB => 'ằ',
        0xBC => 'ẳ',
        0xBD => 'ẵ',
        0xBE => 'ắ',
        0xC6 => 'ặ',
        0xC7 => 'ầ',
        0xC8 => 'ẩ',
        0xC9 => 'ẫ',
        0xCA => 'ấ',
        0xCB => 'ậ',
        0xCC => 'è',
        0xCE => 'ẻ',
        0xCF => 'ẽ',
        0xD0 => 'é',
        0xD1 => 'ẹ',
        0xD2 => 'ề',
        0xD3 => 'ể',
        0xD4 => 'ễ',
        0xD5 => 'ế',
        0xD6 => 'ệ',
        0xD7 => 'ì',
        0xD8 => 'ỉ',
        0xDC => 'ĩ',
        0xDD => 'í',
        0xDE => 'ị',
        0xDF => 'ò',
        0xE1 => 'ỏ',
        0xE2 => 'õ',
        0xE3 => 'ó',
        0xE4 => 'ọ',
        0xE5 => 'ồ',
        0xE6 => 'ổ',
        0xE7 => 'ỗ',
        0xE8 => 'ố',
        0xE9 => 'ộ',
        0xEA => 'ờ',
        0xEB => 'ở',
        0xEC => 'ỡ',
        0xED => 'ớ',
        0xEE => 'ợ',
        0xEF => 'ù',
        0xF1 => 'ủ',
        0xF2 => 'ũ',
        0xF3 => 'ú',
        0xF4 => 'ụ',
        0xF5 => 'ừ',
        0xF6 => 'ử',
        0xF7 => 'ữ',
        0xF8 => 'ứ',
        0xF9 => 'ự',
        0xFA => 'ỳ',
        0xFB => 'ỷ',
        0xFC => 'ỹ',
        0xFD => 'ý',
        0xFE => 'ỵ',
        _ => return None,
    })
}

/// Ký tự chỉ gặp khi chữ TCVN3 bị đọc nhầm thành Latin-1 (chữ Việt Unicode không dùng tới).
fn is_marker(c: char) -> bool {
    let u = c as u32;
    (0xA1..=0xFE).contains(&u) && map(c).is_some() && !"àáâãèéêìíòóôõùúý".contains(c)
}

/// Đoạn có chữ Unicode tiếng Việt (ă, đ, ơ, ư, chữ có dấu khối U+1EA0) thì không phải TCVN3.
fn has_unicode_vi(s: &str) -> bool {
    s.chars().any(|c| {
        let u = c as u32;
        matches!(
            u,
            0x102 | 0x103 | 0x110 | 0x111 | 0x1A0 | 0x1A1 | 0x1AF | 0x1B0
        ) || (0x1EA0..=0x1EF9).contains(&u)
    })
}

/// Cả văn bản có phải mã TCVN3 không: đủ nhiều ký tự đánh dấu và gần như không có chữ Việt Unicode.
pub fn is_tcvn3<'a>(paras: impl Iterator<Item = &'a str>) -> bool {
    let (mut markers, mut uni) = (0usize, 0usize);
    for p in paras {
        markers += p.chars().filter(|&c| is_marker(c)).count();
        uni += usize::from(has_unicode_vi(p));
    }
    markers >= 20 && uni * 20 < markers
}

/// Chuyển chuỗi ngắn (vd. mẫu đánh số "§iÒu %1." trong numbering.xml) khi có ký tự chỉ TCVN3 mới có.
/// Văn bản Unicode đôi khi giữ mẫu đánh số cũ gõ bằng phông TCVN3.
pub fn convert_if_marked(s: &str) -> String {
    if s.chars().any(is_marker) && !has_unicode_vi(s) {
        convert(s)
    } else {
        s.to_string()
    }
}

/// Đoạn lẻ gõ TCVN3 trong văn bản Unicode (hay gặp ở bản .rtf cũ: tiêu đề "§iÒu 13. KiÓm ®Þnh"):
/// chuyển khi có từ 3 ký tự chỉ TCVN3 mới có và không có chữ Việt Unicode.
pub fn convert_mixed(s: &str) -> String {
    if s.chars().filter(|&c| is_marker(c)).count() < 3 {
        return s.to_string();
    }
    convert_tokens(s)
}

/// Chuyển đoạn trong văn bản đã xác định là TCVN3: đoạn lẫn chữ Unicode thì chuyển từng từ.
pub fn convert_tokens(s: &str) -> String {
    if !has_unicode_vi(s) {
        return convert(s);
    }
    // Một đoạn có cả chữ TCVN3 lẫn Unicode (mỗi đoạn chạy một phông): chuyển từng từ không có chữ
    // Việt Unicode.
    s.split(' ')
        .map(|w| {
            if has_unicode_vi(w) {
                w.to_string()
            } else {
                convert(w)
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Chuyển một đoạn (bỏ qua đoạn đã là Unicode).
pub fn convert(s: &str) -> String {
    if has_unicode_vi(s) || !s.chars().any(|c| map(c).is_some()) {
        return s.to_string();
    }
    let out: String = s.chars().map(|c| map(c).unwrap_or(c)).collect();
    let ascii_letters: Vec<char> = s.chars().filter(|c| c.is_ascii_alphabetic()).collect();
    // Phông .VnTimeH: người soạn gõ chữ thường nhưng hiện in hoa; lấy đa số chữ Latin in hoa làm dấu hiệu.
    let upper = ascii_letters.iter().filter(|c| c.is_uppercase()).count();
    if ascii_letters.len() >= 2 && upper * 10 >= ascii_letters.len() * 7 {
        out.to_uppercase()
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chuyen_tcvn3() {
        let paras = [
            "Céng hoµ x· héi chñ nghÜa ViÖt Nam",
            "§éc lËp - Tù do - H¹nh phóc",
            "§iÒu 1. NhiÖm vô vµ ph¹m vi ®iÒu chØnh cña Bé luËt d©n sù",
        ];
        assert!(is_tcvn3(paras.iter().cycle().take(9).copied()));
        assert_eq!(convert(paras[0]), "Cộng hoà xã hội chủ nghĩa Việt Nam");
        assert_eq!(convert(paras[1]), "Độc lập - Tự do - Hạnh phúc");
        assert_eq!(
            convert(paras[2]),
            "Điều 1. Nhiệm vụ và phạm vi điều chỉnh của Bộ luật dân sự"
        );
        assert_eq!(convert("Ch\u{ad}\u{ac}ng I"), "Chương I");
        assert_eq!(convert("PH\u{c7}N TH\u{f8} NH\u{ca}t"), "PHẦN THỨ NHẤT");
        // Chữ Unicode không bị đụng tới.
        assert_eq!(convert("Điều 1. Phạm vi"), "Điều 1. Phạm vi");
        assert!(!is_tcvn3(
            ["Bộ luật này quy định về dân sự."].iter().copied()
        ));
        assert_eq!(convert_if_marked("\u{a7}i\u{d2}u %2. "), "Điều %2. ");
        assert_eq!(convert_if_marked("Điều %1."), "Điều %1.");
        assert_eq!(convert_if_marked("%1."), "%1.");
        assert_eq!(
            convert_mixed("\u{a7}i\u{d2}u 13. Ki\u{d3}m \u{ae}\u{de}nh"),
            "Điều 13. Kiểm định"
        );
        assert_eq!(convert_mixed("Sản phẩm® ©"), "Sản phẩm® ©");
        assert_eq!(
            convert_mixed("\u{a7}i\u{d2}u 13. Ki\u{d3}m \u{ae}\u{de}nh thiết bị"),
            "Điều 13. Kiểm định thiết bị"
        );
    }
}
