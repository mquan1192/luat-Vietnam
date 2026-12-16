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
            (!go.is_empty() && !van_ban.is_empty()).then(|| KhaiNiem {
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

fn trich(s: &str) -> String {
    format!("\"{}\"", s.replace('"', ""))
}

/// Viết lại truy vấn thường (chỉ chữ, số, khoảng trắng) thành truy vấn Tantivy có nhóm đồng nghĩa.
/// Trả `None` nếu không có cụm nào trong từ điển (giữ nguyên truy vấn).
pub fn mo_rong(q: &str) -> Option<(String, Vec<MoRong>)> {
    let goc: Vec<&str> = q.split_whitespace().collect();
    let gp: Vec<String> = goc.iter().map(|w| gap(w)).collect();
    let td = tu_dien();
    let mut phan: Vec<String> = Vec::new();
    let mut ghi: Vec<MoRong> = Vec::new();
    let mut i = 0;
    while i < goc.len() {
        // Cụm dài nhất khớp tại vị trí i.
        let mut best: Option<(usize, &KhaiNiem)> = None;
        for k in td {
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
        match best {
            Some((n, k)) => {
                let go = goc[i..i + n].join(" ");
                let go_gap = gp[i..i + n].join(" ");
                let mut nhom = vec![format!("{}^2", trich(&go))];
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
                    phan.push(trich(&go));
                } else {
                    phan.push(format!("({})", nhom.join(" OR ")));
                    ghi.push(MoRong { go, them });
                }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tu_dien_hop_le() {
        let (n, hong) = kiem();
        assert!(n > 50, "từ điển quá ít khái niệm: {n}");
        assert_eq!(hong, 0, "có dòng sai cú pháp trong tu-dien.txt");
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
}
