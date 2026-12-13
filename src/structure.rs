//! Tách văn bản thành Phần / Chương / Mục / Điều để tra cứu tới từng điều.

use crate::docx::Block;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    MoDau,
    Phan,
    Chuong,
    Muc,
    Dieu,
    PhuLuc,
    Cuoi,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Node {
    pub kind: Kind,
    /// Số hiệu của đơn vị (I, 2, 15a...). Rỗng với phần mở đầu / cuối.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub so: String,
    /// Tiêu đề (vd. "Phạm vi điều chỉnh").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tieu_de: String,
    /// Đường dẫn ngữ cảnh, vd. "Chương II > Mục 1".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub vi_tri: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub noi_dung: Vec<String>,
}

impl Node {
    fn new(kind: Kind, so: &str, tieu_de: &str, vi_tri: &str) -> Self {
        Node {
            kind,
            so: so.into(),
            tieu_de: tieu_de.into(),
            vi_tri: vi_tri.into(),
            noi_dung: vec![],
        }
    }
    pub fn heading(&self) -> String {
        let label = match self.kind {
            Kind::MoDau => return "Phần mở đầu".into(),
            Kind::Cuoi => return "Phần cuối".into(),
            Kind::Phan => "Phần",
            Kind::Chuong => "Chương",
            Kind::Muc => "Mục",
            Kind::Dieu => "Điều",
            Kind::PhuLuc => "Phụ lục",
        };
        let head = if self.so.is_empty() {
            label.to_string()
        } else {
            format!("{label} {}", self.so)
        };
        if self.tieu_de.is_empty() {
            head
        } else {
            format!("{head}. {}", self.tieu_de)
        }
    }
}

struct Re {
    dieu: Regex,
    chuong: Regex,
    muc: Regex,
    phan: Regex,
    phu_luc: Regex,
    cuoi: Regex,
}

fn re() -> &'static Re {
    static R: OnceLock<Re> = OnceLock::new();
    R.get_or_init(|| Re {
        dieu: Regex::new(r"^Điều\s+(\d+[a-zđ]?)(?:\s*[\.:]\s*(.*)|\s*)$").unwrap(),
        chuong: Regex::new(r"^(?i:chương)\s+([IVXLCDM]+|\d+)\b\.?\s*(.*)$").unwrap(),
        muc: Regex::new(r"^Mục\s+(\d+)\b\.?\s*(.*)$").unwrap(),
        phan: Regex::new(r"^(?i:phần\s+thứ)\s+(\S+)\s*\.?\s*(.*)$").unwrap(),
        phu_luc: Regex::new(r"^(?:Phụ lục|PHỤ LỤC)(?:\s+([IVXLC0-9]+[a-z]?))?\s*$").unwrap(),
        cuoi: Regex::new(r"^(?:Hiến pháp|Bộ luật|Luật|Pháp lệnh|Nghị quyết|Lệnh) này (?:đã )?được (?:.{0,200}thông qua|Quốc hội)").unwrap(),
    })
}

fn is_upper_title(s: &str) -> bool {
    let letters: Vec<char> = s.chars().filter(|c| c.is_alphabetic()).collect();
    letters.len() >= 3 && letters.iter().all(|c| !c.is_lowercase())
}

/// Đếm độ sâu ngoặc kép cong để không nhầm "Điều" trong đoạn trích sửa đổi với điều của văn bản.
fn quote_delta(s: &str) -> i32 {
    s.chars()
        .map(|c| match c {
            '“' => 1,
            '”' => -1,
            _ => 0,
        })
        .sum()
}

/// Dòng tiêu đề điều: ngắn, không phải khoản / điểm, không kết thúc như một câu.
fn looks_like_title(s: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    let item = R.get_or_init(|| Regex::new(r"^(\d+[a-zđ]?[\.\)]|[a-zđ]\)|[-+•“])").unwrap());
    s.chars().count() <= 300 && !item.is_match(s) && !s.ends_with(['.', ':', ';'])
}

fn leading_int(s: &str) -> Option<u32> {
    let d: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
    d.parse().ok()
}

/// Số điều phải đi tiếp theo thứ tự (cho phép 11a sau 11, và hụt tối đa 2 điều).
/// Dòng "Điều 11a. ..." xuất hiện sau Điều 2 của luật sửa đổi là nội dung được trích, không phải điều mới.
fn plausible_next(last: Option<u32>, so: &str) -> bool {
    match (last, leading_int(so)) {
        (None, _) => true,
        (Some(l), Some(n)) => n >= l && n <= l + 3,
        _ => false,
    }
}

fn closes_quote(line: &str, last: Option<u32>, r: &Re) -> bool {
    if r.cuoi.is_match(line) {
        return true;
    }
    let Some(c) = r.dieu.captures(line) else {
        return false;
    };
    let next = matches!((last, leading_int(&c[1])), (Some(l), Some(n)) if n == l + 1);
    let rest = c.get(2).map_or("", |m| m.as_str()).to_lowercase();
    next && [
        "hiệu lực",
        "chuyển tiếp",
        "quy định chi tiết",
        "tổ chức thực hiện",
        "trách nhiệm thi hành",
    ]
    .iter()
    .any(|k| rest.contains(k))
}

/// Văn bản hợp nhất bản PDF: số chú thích viết lên trên dính vào số điều ("Điều 43." = Điều 4,
/// chú thích 3). Chỉ nhận khi bỏ 1–2 chữ số cuối thì đúng điều kế tiếp.
fn footnote_fix(last: Option<u32>, so: &str) -> Option<String> {
    let l = last?;
    if !so.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    (1..=2).find_map(|k| {
        let head = so.get(..so.len().checked_sub(k)?)?;
        (head.parse::<u32>().ok()? == l + 1).then(|| head.to_string())
    })
}

pub fn split(blocks: &[Block]) -> Vec<Node> {
    let r = re();
    let mut nodes: Vec<Node> = vec![Node::new(Kind::MoDau, "", "", "")];
    let (mut phan, mut chuong, mut muc) = (String::new(), String::new(), String::new());
    let mut quote_depth: i32 = 0;
    let mut expect_title = false; // dòng ngay sau "Chương I" / "Mục 1" thường là tiêu đề in hoa
    let mut ended = false; // đã qua phần chữ ký: chỉ còn Phụ lục mới mở node mới
    let mut last_dieu: Option<u32> = None;
    let mut expect_dieu_title = false; // "Điều 16" xuống dòng rồi mới tới tiêu đề

    let ctx = |p: &str, c: &str, m: &str| -> String {
        [p, c, m]
            .iter()
            .filter(|s| !s.is_empty())
            .copied()
            .collect::<Vec<&str>>()
            .join(" > ")
    };

    for b in blocks {
        let line = match b {
            Block::Para(p) => p.clone(),
            Block::Row(cells) => {
                expect_title = false;
                // Câu kết "Luật này được ... thông qua" đôi khi nằm trong bảng chữ ký.
                let joined = cells.join(" ");
                if !ended && r.cuoi.is_match(joined.trim()) {
                    ended = true;
                    quote_depth = 0;
                    nodes.push(Node::new(Kind::Cuoi, "", "", ""));
                }
                nodes
                    .last_mut()
                    .unwrap()
                    .noi_dung
                    .push(format!("| {} |", cells.join(" | ")));
                continue;
            }
        };
        // Nguồn đôi khi mất dấu ” đóng (nhất là trong bảng của bản PDF), làm cả phần sau bị coi là
        // đoạn trích. Câu kết "Luật này được ... thông qua" và điều kế tiếp nói về hiệu lực, chuyển
        // tiếp, quy định chi tiết thì chắc chắn ở cấp văn bản: đóng hết ngoặc đang mở.
        if quote_depth > 0 && !line.starts_with('“') && closes_quote(&line, last_dieu, r) {
            quote_depth = 0;
        }
        let at_top = quote_depth <= 0;
        quote_depth = (quote_depth + quote_delta(&line)).max(0);

        if expect_title {
            expect_title = false;
            if at_top && is_upper_title(&line) {
                let n = nodes.last_mut().unwrap();
                if n.tieu_de.is_empty() {
                    n.tieu_de = line.clone();
                } else {
                    n.tieu_de = format!("{} {}", n.tieu_de, line);
                }
                // Tiêu đề in hoa có thể xuống nhiều dòng.
                expect_title = n.tieu_de.chars().count() < 300;
                continue;
            }
        }
        if expect_dieu_title {
            expect_dieu_title = false;
            if at_top && looks_like_title(&line) {
                nodes.last_mut().unwrap().tieu_de = line;
                continue;
            }
        }
        if !at_top {
            nodes.last_mut().unwrap().noi_dung.push(line);
            continue;
        }
        if let Some(c) = r.phu_luc.captures(&line) {
            ended = true;
            let so = c.get(1).map(|m| m.as_str()).unwrap_or("");
            nodes.push(Node::new(Kind::PhuLuc, so, "", ""));
            expect_title = true;
            continue;
        }
        if ended {
            nodes.last_mut().unwrap().noi_dung.push(line);
            continue;
        }
        if r.cuoi.is_match(&line) {
            ended = true;
            let mut n = Node::new(Kind::Cuoi, "", "", "");
            n.noi_dung.push(line);
            nodes.push(n);
            continue;
        }
        if let Some(c) = r.phan.captures(&line) {
            phan = format!("Phần thứ {}", &c[1]);
            chuong.clear();
            muc.clear();
            nodes.push(Node::new(Kind::Phan, &c[1], c[2].trim(), ""));
            expect_title = true;
            continue;
        }
        if let Some(c) = r.chuong.captures(&line) {
            chuong = format!("Chương {}", &c[1]);
            muc.clear();
            nodes.push(Node::new(Kind::Chuong, &c[1], c[2].trim(), &phan));
            expect_title = true;
            continue;
        }
        if let Some(c) = r.muc.captures(&line) {
            muc = format!("Mục {}", &c[1]);
            nodes.push(Node::new(
                Kind::Muc,
                &c[1],
                c[2].trim(),
                &ctx(&phan, &chuong, ""),
            ));
            expect_title = true;
            continue;
        }
        if let Some((c, so)) = r.dieu.captures(&line).and_then(|c| {
            let so = c[1].to_string();
            if plausible_next(last_dieu, &so) {
                Some((c, so))
            } else {
                footnote_fix(last_dieu, &so).map(|s| (c, s))
            }
        }) {
            last_dieu = leading_int(&so);
            let rest = c.get(2).map_or("", |m| m.as_str().trim());
            // Điều không có tiêu đề (hay gặp ở Quyết định): câu dài kết thúc bằng dấu câu là nội dung.
            let sentence = rest.ends_with('.') || rest.ends_with(':') || rest.ends_with(';');
            let (title, body) = if (sentence && rest.chars().count() > 80) || rest.ends_with("./.")
            {
                ("", Some(rest))
            } else {
                (rest, None)
            };
            let mut n = Node::new(Kind::Dieu, &so, title, &ctx(&phan, &chuong, &muc));
            if let Some(b) = body {
                n.noi_dung.push(b.to_string());
            }
            expect_dieu_title = rest.is_empty();
            nodes.push(n);
            continue;
        }
        nodes.last_mut().unwrap().noi_dung.push(line);
    }
    nodes.retain(|n| !(n.kind == Kind::MoDau && n.noi_dung.is_empty()));
    nodes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Block {
        Block::Para(s.into())
    }

    #[test]
    fn splits_chapters_articles_and_ignores_quoted() {
        let blocks = vec![
            p("QUỐC HỘI"),
            p("Căn cứ Hiến pháp"),
            p("Chương I"),
            p("NHỮNG QUY ĐỊNH"),
            p("CHUNG"),
            p("Điều 1. Phạm vi điều chỉnh"),
            p("Luật này quy định..."),
            p("Điều 2. Sửa đổi Điều 6"),
            p("“Điều 6a. Ngành nghề"),
            p("Điều 7. vẫn trong trích dẫn"),
            p("kết thúc.”."),
            p("Điều 11a. trích dẫn không có ngoặc"),
            p("Mục 2. QUY ĐỊNH RIÊNG"),
            p("Điều 3"),
            p("Hiệu lực"),
            p("Luật này được Quốc hội nước Cộng hòa xã hội chủ nghĩa Việt Nam khóa XVI thông qua ngày 24 tháng 8 năm 2026."),
            p("Điều 9. trong phần chữ ký không tách"),
            p("Phụ lục"),
            p("DANH MỤC NGÀNH NGHỀ"),
            Block::Row(vec!["1".into(), "A".into()]),
        ];
        let n = split(&blocks);
        let heads: Vec<String> = n.iter().map(|x| x.heading()).collect();
        assert_eq!(
            heads,
            vec![
                "Phần mở đầu",
                "Chương I. NHỮNG QUY ĐỊNH CHUNG",
                "Điều 1. Phạm vi điều chỉnh",
                "Điều 2. Sửa đổi Điều 6",
                "Mục 2. QUY ĐỊNH RIÊNG",
                "Điều 3. Hiệu lực",
                "Phần cuối",
                "Phụ lục. DANH MỤC NGÀNH NGHỀ",
            ]
        );
        assert_eq!(n[3].noi_dung.len(), 4);
        assert_eq!(n[5].vi_tri, "Chương I > Mục 2");
        assert_eq!(n[7].noi_dung, vec!["| 1 | A |"]);
    }
}
