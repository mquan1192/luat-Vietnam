//! Bảng trong văn bản: dựng lại hàng tiêu đề, cột số, ô gộp; và trang `/van-ban/{mã}/bang` tìm tới
//! từng dòng của bảng dài (biểu thuế, danh mục), kèm các dòng cấp trên của dòng tìm được.

use std::fmt::Write;
use std::sync::OnceLock;

use regex::Regex;
use unicode_normalization::UnicodeNormalization;

use super::html::{esc, layout, qs, Page};
use super::tu_dien::gap;
use super::App;
use crate::build::{fmt_num, VanBan};

/// Văn bản có từ chừng này dòng bảng thì có ô tra riêng.
const DU_DAI: usize = 20;
const MOI_TRANG: usize = 50;

/// Các ô của một dòng bảng; None khi không phải dòng bảng.
pub fn o_dong(line: &str) -> Option<Vec<&str>> {
    let t = line.strip_prefix("| ")?.strip_suffix(" |")?;
    Some(t.split(" | ").map(str::trim).collect())
}

fn la_so(s: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^[-+−]?\d[\d.,]*\s*%?$").expect("regex cố định"))
        .is_match(s)
}

/// Số viết kiểu Việt Nam (1.234,5), để canh phải; mã "0101.21.00" thì không.
fn la_so_luong(s: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"^[-+−]?(?:\d{1,3}(?:\.\d{3})+|\d+)(?:,\d+)?\s*%?$").expect("regex cố định")
    })
    .is_match(s)
}

/// Số hàng đầu bảng: hàng đầu đủ chữ ở mọi ô, hàng tiếp theo khi hàng đầu có ô gộp, và hàng đánh số
/// cột "(1) | (2) | (3)".
fn so_hang_dau(b: &[Vec<&str>], cot: usize) -> usize {
    let Some(d) = b.first().filter(|_| b.len() >= 3 && cot >= 2) else {
        return 0;
    };
    if d.len() < 2 || d.iter().any(|c| c.is_empty() || la_so(c)) {
        return 0;
    }
    let mut n = 1;
    if d.len() < cot && b[1].len() == cot && b[1][0].is_empty() {
        n += 1;
    }
    let danh_so = |v: &Vec<&str>| {
        v.len() > 1
            && v.iter()
                .enumerate()
                .all(|(i, c)| c.trim_matches(['(', ')', '[', ']']) == (i + 1).to_string())
    };
    if b.get(n).is_some_and(danh_so) {
        n += 1;
    }
    n
}

fn hang(s: &mut String, v: &[&str], cot: usize, the: &str) {
    s.push_str("<tr>");
    for (i, c) in v.iter().enumerate() {
        // Dòng thiếu ô là dòng có ô gộp; bản trích không giữ độ rộng nên trải ô cuối cho đủ cột.
        let gop = if i + 1 == v.len() && v.len() < cot {
            format!(r#" colspan="{}""#, cot - v.len() + 1)
        } else {
            String::new()
        };
        let so = if the == "td" && i > 0 && la_so_luong(c) {
            r#" class="so""#
        } else if the == "td" && la_so(c) {
            r#" class="ma""#
        } else {
            ""
        };
        // Ô tiêu đề trống không phải là tiêu đề: để `td` cho trình đọc màn hình khỏi đọc cột không tên.
        let the = if c.trim().is_empty() { "td" } else { the };
        let _ = write!(s, "<{the}{gop}{so}>{}</{the}>", esc(c));
    }
    s.push_str("</tr>");
}

/// Bảng HTML từ các dòng liền nhau. `id` để trang tra bảng nhảy tới.
pub fn html(b: &[Vec<&str>], id: &str) -> String {
    let cot = b.iter().map(Vec::len).max().unwrap_or(0);
    let dau = so_hang_dau(b, cot);
    let mut s = format!(r#"<table id="{id}">"#);
    if dau > 0 {
        s.push_str("<thead>");
        for v in &b[..dau] {
            hang(&mut s, v, cot, "th");
        }
        s.push_str("</thead><tbody>");
    }
    for v in &b[dau..] {
        hang(&mut s, v, cot, "td");
    }
    s.push_str(if dau > 0 {
        "</tbody></table>"
    } else {
        "</table>"
    });
    s
}

struct Bang<'a> {
    /// Thứ tự bảng trong văn bản, trùng `id="b{so}"` ở trang văn bản.
    so: usize,
    /// Tên phần chứa bảng (phụ lục, điều).
    noi: String,
    hang: Vec<Vec<&'a str>>,
}

fn cac_bang(d: &VanBan) -> Vec<Bang<'_>> {
    let mut ra: Vec<Bang> = vec![];
    for n in &d.cau_truc {
        let mut mo = false;
        for l in &n.noi_dung {
            let Some(v) = o_dong(l) else {
                mo = false;
                continue;
            };
            if !mo {
                ra.push(Bang {
                    so: ra.len() + 1,
                    noi: n.heading(),
                    hang: vec![],
                });
                mo = true;
            }
            if let Some(b) = ra.last_mut() {
                b.hang.push(v);
            }
        }
    }
    ra
}

/// Cấp của dòng theo số gạch đầu dòng ("- - Loại khác" là cấp 2).
fn cap(v: &[&str]) -> usize {
    v.iter()
        .map(|c| {
            c.split(' ')
                .take_while(|x| ["-", "–", "−"].contains(x))
                .count()
        })
        .max()
        .unwrap_or(0)
}

fn bo_gach(s: &str) -> &str {
    s.trim_start_matches(['-', '–', '−', ' '])
        .trim_end_matches(':')
}

/// Câu tìm trong bảng: từ có dấu so cả dấu, không dấu so không dấu, mã số so bỏ dấu chấm.
struct Cau {
    tu: Vec<String>,
    co_dau: bool,
}

impl Cau {
    fn moi(q: &str) -> Self {
        let q: String = q.nfc().collect::<String>().to_lowercase();
        Cau {
            co_dau: !q.is_ascii(),
            tu: q
                .split(|c: char| c.is_whitespace() || c == ',')
                .map(|w| w.trim_matches(['.', ';', ':', '"', '-']).to_string())
                .filter(|w| !w.is_empty())
                .collect(),
        }
    }

    fn chuan(&self, s: &str) -> String {
        if self.co_dau {
            s.to_lowercase()
        } else {
            gap(s)
        }
    }

    /// Từ `w` có trong chữ đã chuẩn hóa: chữ khớp từ đầu một từ, mã số khớp từ đầu mã.
    fn co(chu: &str, w: &str) -> bool {
        let dau_tu = |chu: &str, w: &str| {
            chu.match_indices(w).any(|(i, _)| {
                !chu[..i]
                    .chars()
                    .next_back()
                    .is_some_and(char::is_alphanumeric)
                    // Từ ngắn phải khớp trọn, để "la" không ra "lan".
                    && (w.chars().count() > 3
                        || !chu[i + w.len()..]
                            .chars()
                            .next()
                            .is_some_and(char::is_alphanumeric))
            })
        };
        if dau_tu(chu, w) {
            return true;
        }
        let ma: String = w.chars().filter(|c| *c != '.').collect();
        ma.len() >= 4
            && ma.bytes().all(|c| c.is_ascii_digit())
            && chu.split_whitespace().any(|x| {
                x.bytes().all(|c| c.is_ascii_digit() || c == b'.')
                    && x.replace('.', "").starts_with(&ma)
            })
    }
}

struct Trung<'a, 'b> {
    bang: &'b Bang<'a>,
    hang: usize,
    tren: Vec<&'b str>,
}

fn tim<'a, 'b>(ds: &'b [Bang<'a>], c: &Cau) -> Vec<Trung<'a, 'b>> {
    let mut ra = vec![];
    if c.tu.is_empty() {
        return ra;
    }
    for b in ds {
        let cot = b.hang.iter().map(Vec::len).max().unwrap_or(0);
        let dau = so_hang_dau(&b.hang, cot);
        // Dòng cấp trên đang mở: (cấp, chữ gốc, chữ chuẩn hóa).
        let mut mo: Vec<(usize, &str, String)> = vec![];
        for (i, v) in b.hang.iter().enumerate().skip(dau) {
            let k = cap(v);
            while mo.last().is_some_and(|x| x.0 >= k) {
                mo.pop();
            }
            let chu = c.chuan(&v.join(" "));
            let mut rieng = false;
            let du = c.tu.iter().all(|w| {
                let o_day = Cau::co(&chu, w);
                rieng |= o_day;
                o_day || mo.iter().any(|m| Cau::co(&m.2, w))
            });
            if du && rieng {
                ra.push(Trung {
                    bang: b,
                    hang: i,
                    tren: mo.iter().map(|m| bo_gach(m.1)).collect(),
                });
            }
            // Ô chữ dài nhất là phần mô tả của dòng.
            if let Some(m) = v.iter().max_by_key(|x| x.len()).filter(|x| !la_so(x)) {
                mo.push((k, m, c.chuan(m)));
            }
        }
    }
    ra
}

/// Ô tra bảng ở đầu trang văn bản; trống khi văn bản ít bảng hoặc bảng do OCR đọc (sai số nhiều).
pub fn o_tim(app: &App, d: &VanBan) -> String {
    let n = d
        .cau_truc
        .iter()
        .flat_map(|n| &n.noi_dung)
        .filter(|l| o_dong(l).is_some())
        .count();
    if n < DU_DAI || super::anh_bang::la_ocr(d) {
        return String::new();
    }
    form(app, d, "", &format!("Tra trong bảng ({} dòng)", fmt_num(n)))
}

fn form(app: &App, d: &VanBan, q: &str, nhan: &str) -> String {
    format!(
        r#"<form class="bg-f" action="{}/van-ban/{}/bang" method="get" role="search"><label for="bgQ">{nhan}</label><div><input id="bgQ" type="search" name="q" value="{}" placeholder="Tên hàng, mã số, địa danh" autocomplete="off"><button>Tìm trong bảng</button></div></form>"#,
        app.base,
        esc(&d.id),
        esc(q)
    )
}

/// Các dòng tìm được, gom theo bảng, kèm hàng tiêu đề và dòng cấp trên. `vb` là đường dẫn văn bản.
fn ve<'a: 'b, 'b>(s: &mut String, vb: &str, ds: impl Iterator<Item = &'b Trung<'a, 'b>>) {
    let mut dang = 0;
    for x in ds {
        let b = x.bang;
        let cot = b.hang.iter().map(Vec::len).max().unwrap_or(0);
        if b.so != dang {
            if dang > 0 {
                s.push_str("</tbody></table>");
            }
            dang = b.so;
            let _ = write!(
                s,
                r##"<p class="bg-noi"><a href="{vb}#b{}">Bảng {}</a>{}</p><table lang="vi">"##,
                b.so,
                b.so,
                if b.noi.is_empty() {
                    String::new()
                } else {
                    format!(r#" <span lang="vi">({})</span>"#, esc(&b.noi))
                }
            );
            let dau = so_hang_dau(&b.hang, cot);
            if dau > 0 {
                s.push_str("<thead>");
                for v in &b.hang[..dau] {
                    hang(s, v, cot, "th");
                }
                s.push_str("</thead>");
            }
            s.push_str("<tbody>");
        }
        if !x.tren.is_empty() {
            let _ = write!(
                s,
                r#"<tr class="bg-tren"><td colspan="{cot}">{}</td></tr>"#,
                esc(&x.tren.join(" › "))
            );
        }
        hang(s, &b.hang[x.hang], cot, "td");
    }
    if dang > 0 {
        s.push_str("</tbody></table>");
    }
}

/// Dòng khớp `q` trong mọi bảng của `d`: số dòng khớp và HTML của `toi_da` dòng đầu.
/// None khi bản trích của văn bản không có bảng dữ liệu nào.
pub fn khop(app: &App, d: &VanBan, q: &str, toi_da: usize) -> Option<(usize, String)> {
    let ds = cac_bang(d);
    // Khối tiêu ngữ và khối chữ ký cũng ghi dạng bảng, một hai dòng.
    if !ds.iter().any(|b| b.hang.len() >= 3) {
        return None;
    }
    let t = tim(&ds, &Cau::moi(q));
    let mut s = String::new();
    let vb = format!("{}/van-ban/{}", app.base, esc(&d.id));
    ve(&mut s, &vb, t.iter().take(toi_da));
    Some((t.len(), s))
}

pub fn trang(app: &App, d: &VanBan, q: &str, trang: usize) -> String {
    let ds = cac_bang(d);
    let tong: usize = ds.iter().map(|b| b.hang.len()).sum();
    let ten = if d.so_ky_hieu.is_empty() {
        d.loai.clone()
    } else {
        format!("{} {}", d.loai, d.so_ky_hieu)
    };
    let vb = format!("{}/van-ban/{}", app.base, esc(&d.id));
    let mut s = format!(
        r#"<h1>Tra trong bảng</h1><p class="lede"><a href="{vb}">{}</a>: {}. {} bảng, {} dòng.</p>{}{}"#,
        esc(&ten),
        esc(d.trich_yeu.trim().trim_end_matches('.')),
        fmt_num(ds.len()),
        fmt_num(tong),
        if d.tinh_trang == "het_hieu_luc" {
            r#"<div class="warn het"><div><b>Văn bản này đã hết hiệu lực.</b> Hãy tìm văn bản thay thế trước khi dùng số liệu.</div></div>"#
        } else {
            ""
        },
        form(app, d, q, "Từ cần tìm")
    );
    let t = tim(&ds, &Cau::moi(q));
    if q.is_empty() {
        s.push_str("<p>Gõ tên hoặc mã số. Mỗi kết quả là một dòng của bảng, kèm hàng tiêu đề và các dòng cấp trên của nó.</p>");
    } else if t.is_empty() {
        s.push_str(r#"<p class="empty">Không có dòng nào chứa đủ các từ này. Thử bỏ bớt từ hoặc gõ mã số ngắn hơn.</p>"#);
    } else {
        let cuoi = (t.len() - 1) / MOI_TRANG;
        let tr = trang.min(cuoi);
        let _ = write!(
            s,
            r#"<p class="gt-dem" role="status"><b class="num">{}</b> dòng khớp{}</p><div class="body">"#,
            fmt_num(t.len()),
            if cuoi > 0 {
                format!(", trang {} trên {}", tr + 1, cuoi + 1)
            } else {
                String::new()
            }
        );
        ve(&mut s, &vb, t.iter().skip(tr * MOI_TRANG).take(MOI_TRANG));
        s.push_str("</div>");
        if cuoi > 0 {
            s.push_str(r#"<nav class="bg-tr" aria-label="Trang kết quả">"#);
            for (co, n, nhan) in [
                (tr > 0, tr.saturating_sub(1), "Trang trước"),
                (tr < cuoi, tr + 1, "Trang sau"),
            ] {
                if co {
                    let _ = write!(
                        s,
                        r#"<a class="pill" href="{vb}/bang?q={}&amp;trang={n}">{nhan}</a>"#,
                        qs(q)
                    );
                }
            }
            s.push_str("</nav>");
        }
    }
    let _ = write!(
        s,
        r#"<p class="soan-ft">Bảng tách tự động từ file gốc, có thể lệch cột ở ô gộp. Khi cần căn cứ pháp lý, hãy đối chiếu <a href="{}" rel="noopener">bản gốc</a>.</p>"#,
        esc(&d.nguon.url)
    );
    layout(
        app,
        Page {
            title: &format!("Tra trong bảng, {ten}"),
            q: "",
            cur: "tim",
            hero: None,
            body: s,
            desc: format!("Tra từng dòng trong bảng của {ten}."),
            canon: None,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const D: [&str; 9] = [
        "| Mã hàng | Mô tả hàng hóa | Thuế suất (%) |",
        "|  |  | 2026 | 2027 |",
        "|  | Động vật sống |  |  |",
        "| 01.01 | Ngựa, lừa, la sống. |  |  |",
        "|  | - Ngựa: |  |  |",
        "| 0101.21.00 | - - Loại thuần chủng để nhân giống | 0 | 0 |",
        "| 0101.29.00 | - - Loại khác | 4,4 | 3,8 |",
        "| 0101.30 | - Lừa: |  |  |",
        "| 0101.30.90 | - - Loại khác | 4,5 | 3,9 |",
    ];

    fn bang() -> Vec<Bang<'static>> {
        vec![Bang {
            so: 1,
            noi: String::new(),
            hang: D.iter().map(|l| o_dong(l).unwrap()).collect(),
        }]
    }

    #[test]
    fn dau_bang_va_o_gop() {
        let b = bang();
        let h = html(&b[0].hang, "b1");
        assert!(h.contains(r#"<th colspan="2">Thuế suất (%)</th></tr><tr><td></td>"#));
        assert_eq!(h.matches("</thead>").count(), 1);
        assert!(h.contains(
            r#"<td class="ma">0101.29.00</td><td>- - Loại khác</td><td class="so">4,4</td>"#
        ));
        // Khối chữ ký không có hàng tiêu đề.
        assert!(!html(&[vec!["", "TM. CHÍNH PHỦ"]], "b2").contains("<thead>"));
    }

    #[test]
    fn tim_dong_kem_cap_tren() {
        let b = bang();
        let ra = |q: &str| -> Vec<&str> {
            tim(&b, &Cau::moi(q))
                .iter()
                .map(|t| b[0].hang[t.hang][0])
                .collect()
        };
        // Từ ở dòng cấp trên cũng tính, nhưng dòng tìm được phải tự có ít nhất một từ.
        assert_eq!(ra("ngựa loại khác"), ["0101.29.00", "0101.30.90"]);
        assert_eq!(ra("ngua nhan giong"), ["0101.21.00"]);
        assert_eq!(ra("01012100"), ["0101.21.00"]);
        assert_eq!(ra("0101.30"), ["0101.30", "0101.30.90"]);
        assert!(ra("").is_empty() && ra("xe đạp").is_empty());
        let c = Cau::moi("0101.29.00");
        assert_eq!(tim(&b, &c)[0].tren, ["Ngựa, lừa, la sống.", "Ngựa"]);
    }
}
