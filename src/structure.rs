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
    pub(crate) fn new(kind: Kind, so: &str, tieu_de: &str, vi_tri: &str) -> Self {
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
/// `dang_mo` là độ sâu trước dòng này.
///
/// Nguồn hay mở bằng “ mà đóng bằng dấu thẳng ("Buôn bán"), hoặc quên đóng. Dấu thẳng đóng được
/// ngoặc cong mở trong cùng dòng, hoặc đoạn trích nhiều dòng khi nó đứng cuối dòng. Ngoặc mở giữa
/// câu thường (định nghĩa, tên gọi) không kéo sang dòng sau: chỉ đoạn trích của lệnh sửa đổi mới kéo.
fn quote_delta(s: &str, dang_mo: i32) -> i32 {
    let (mut mo, mut dong) = (0, 0);
    let mut thang_mo = false;
    let ky_tu: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < ky_tu.len() {
        let doi = ky_tu[i] == '’' && ky_tu.get(i + 1) == Some(&'’');
        match ky_tu[i] {
            '“' => mo += 1,
            '”' if mo > 0 => mo -= 1,
            '”' => dong += 1,
            '"' if thang_mo => thang_mo = false,
            '"' if mo > 0 => mo -= 1,
            '"' if dang_mo > dong
                && ky_tu[i + 1..]
                    .iter()
                    .all(|c| matches!(c, '.' | ';' | ',' | ' ')) =>
            {
                dong += 1
            }
            '"' => thang_mo = true,
            '’' if doi && mo > 0 => {
                mo -= 1;
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    if mo > 0 && dang_mo <= dong && !mo_trich(s) {
        mo = 0;
    }
    mo - dong
}

/// Dòng có thể mở một đoạn trích nhiều dòng: bắt đầu bằng ngoặc, hoặc là lệnh sửa đổi.
fn mo_trich(s: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    s.starts_with('“')
        || R.get_or_init(|| {
            Regex::new(r"(?i)sửa đổi|bổ sung|thay thế|thay cụm|thay bằng|như sau|:\s*“").unwrap()
        })
        .is_match(s)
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
        // "Điều 4b" chỉ có thể đứng sau Điều 4, hoặc sau Điều 3 khi Điều 4 đã bị bãi bỏ.
        (Some(l), Some(n)) if !so.chars().all(|c| c.is_ascii_digit()) => n >= l && n <= l + 1,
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
    // "Điều 8. Sửa đổi, bổ sung Điều 22 như sau:" ngay sau Điều 7 là điều kế tiếp của văn bản sửa đổi.
    let lenh = ["sửa đổi", "sửa tên", "bổ sung", "bãi bỏ", "thay thế"]
        .iter()
        .any(|k| rest.starts_with(k))
        && [
            "điều",
            "khoản",
            "điểm",
            "biểu mẫu",
            "phụ lục",
            "chương",
            "mục",
            "cụm từ",
            "nghị định",
            "luật",
        ]
        .iter()
        .any(|k| rest.contains(k));
    next && (lenh
        || [
            "hiệu lực",
            "chuyển tiếp",
            "quy định chi tiết",
            "tổ chức thực hiện",
            "trách nhiệm thi hành",
        ]
        .iter()
        .any(|k| rest.contains(k)))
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

/// Tiêu đề điều thiếu dấu chấm ("Điều 47 Trách nhiệm của chính quyền"): thêm dấu chấm khi đúng là điều
/// kế tiếp và dòng trông như tiêu đề. "Điều 5 Luật Đất đai ..." là câu dẫn xuống dòng, không phải tiêu đề.
fn them_cham(s: &str, last: Option<u32>) -> Option<String> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| Regex::new(r"^Điều\s+(\d+)\s+(\p{Lu}\p{Ll}.*)$").unwrap());
    let c = r.captures(s.trim())?;
    let (so, ten) = (c[1].parse::<u32>().ok()?, &c[2]);
    let vien_dan = [
        "Luật",
        "Bộ luật",
        "Nghị",
        "Thông tư",
        "Quyết định số",
        "Hiến pháp",
        "Pháp lệnh",
        "Quy chế",
        "Quy định này",
        "Hiệp định",
        "Công ước",
        "Chương",
    ];
    (so == last.map_or(1, |l| l + 1)
        && ten.chars().count() <= 200
        && !ten.ends_with(['.', ',', ';', ':'])
        && !vien_dan.iter().any(|v| ten.starts_with(v)))
    .then(|| format!("Điều {so}. {ten}"))
}

/// Toàn văn thành một khối mở đầu, không tách điều (án lệ).
pub fn mot_khoi(blocks: &[Block]) -> Vec<Node> {
    let mut n = Node::new(Kind::MoDau, "", "", "");
    n.noi_dung = blocks
        .iter()
        .map(|b| match b {
            Block::Para(p) => p.clone(),
            Block::Row(r) => r.join(" | "),
        })
        .filter(|l| !l.trim().is_empty())
        .collect();
    vec![n]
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
            Block::Para(p) if quote_depth <= 0 && !ended => {
                them_cham(p, last_dieu).unwrap_or_else(|| p.clone())
            }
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
        quote_depth = (quote_depth + quote_delta(&line, quote_depth)).max(0);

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

/// File của một số Công báo in chung nhiều văn bản: đầu file là văn bản khác, còn văn bản cần tìm
/// (có dòng "Số: <số hiệu>" của chính nó) bị dồn vào phụ lục. Khi phần sau dòng đó tách ra được nhiều
/// điều hơn phần đang có thì chỉ giữ từ đó trở đi.
pub fn bo_van_ban_dung_truoc(nodes: &mut Vec<Node>, so_ky_hieu: &str) -> bool {
    if so_ky_hieu.is_empty() {
        return false;
    }
    let dau = format!("Số: {so_ky_hieu} ");
    let cho = nodes.iter().enumerate().skip(1).find_map(|(i, n)| {
        (n.kind == Kind::PhuLuc)
            .then(|| n.noi_dung.iter().position(|l| l.contains(&dau)))
            .flatten()
            .map(|k| (i, k))
    });
    let Some((i, k)) = cho else {
        return false;
    };
    let mut blocks = Vec::new();
    thanh_dong(&nodes[i].noi_dung[k..], &mut blocks);
    let mut moi = split(&blocks);
    let dem = |v: &[Node]| v.iter().filter(|n| n.kind == Kind::Dieu).count();
    if dem(&moi) <= dem(nodes) {
        return false;
    }
    moi.extend(nodes.drain(i + 1..));
    *nodes = moi;
    true
}

/// Đổi các dòng đã lưu về lại đoạn và dòng bảng như lúc đọc từ file gốc.
fn thanh_dong(dong: &[String], blocks: &mut Vec<Block>) {
    blocks.extend(dong.iter().map(
        |l| match l.strip_prefix("| ").and_then(|x| x.strip_suffix(" |")) {
            Some(o) => Block::Row(o.split(" | ").map(str::to_string).collect()),
            None => Block::Para(l.clone()),
        },
    ));
}

/// OCR đọc nhầm số điều thành chữ ("Điều ã." thay vì "Điều 5.") nên điều đó dính vào điều trước. Chỉ
/// sửa khi giữa hai điều liền nhau thiếu đúng một số và dòng viết như tiêu đề điều.
fn sua_so_dieu_ocr(nodes: &mut [Node]) {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| Regex::new(r"^Điều\s+(\p{L}{1,2})\.\s+(\p{Lu}.*)$").unwrap());
    let dieu: Vec<(usize, u32)> = nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.kind == Kind::Dieu)
        .filter_map(|(i, n)| Some((i, n.so.parse().ok()?)))
        .collect();
    for w in dieu.windows(2) {
        let ((i, truoc), (_, sau)) = (w[0], w[1]);
        if sau != truoc + 2 {
            continue;
        }
        let dong = &mut nodes[i].noi_dung;
        let mut khop = (0..dong.len()).filter(|&k| r.is_match(&dong[k]));
        if let (Some(k), None) = (khop.next(), khop.next()) {
            dong[k] = r
                .replace(&dong[k], format!("Điều {}. $2", truoc + 1))
                .into_owned();
        }
    }
}

/// "Điều 4b" đứng ngay sau Điều 1 là chữ trích trong lệnh "bổ sung Điều 4b", bị nhận nhầm thành điều:
/// trả về làm nội dung của điều trước.
fn gop_dieu_trich(nodes: &mut Vec<Node>) -> bool {
    let mut last: Option<u32> = None;
    let mut co = false;
    let mut i = 0;
    while i < nodes.len() {
        let n = &nodes[i];
        if n.kind != Kind::Dieu {
            i += 1;
            continue;
        }
        let so = leading_int(&n.so);
        let co_chu = !n.so.chars().all(|c| c.is_ascii_digit());
        if co_chu && last.is_some() && !plausible_next(last, &n.so) && so > last {
            if nodes[i - 1].kind == Kind::Dieu {
                let n = nodes.remove(i);
                let truoc = &mut nodes[i - 1].noi_dung;
                truoc.push(
                    format!("Điều {}. {}", n.so, n.tieu_de)
                        .trim_end()
                        .to_string(),
                );
                truoc.extend(n.noi_dung);
                co = true;
                continue;
            }
        } else if so.is_some() {
            last = so;
        }
        i += 1;
    }
    co
}

/// Chữ đứng trước "Điều N." trong cùng dòng có phải rác OCR, hết câu, hay tiêu đề chương in hoa không.
/// Trả về phần cần giữ lại; None khi "Điều N" là viện dẫn giữa câu.
fn chu_truoc_dieu(s: &str) -> Option<&str> {
    let mut t = s.trim_end();
    // Bỏ các mẩu rác ngắn ở cuối: "ị", "Ộ", "- |", ". x".
    loop {
        let cuoi = t.rsplit(char::is_whitespace).next().unwrap_or("");
        let chu = cuoi.chars().filter(|c| c.is_alphanumeric()).count();
        if t.is_empty() || cuoi.ends_with(['.', ';', ':', '”']) && chu > 0 {
            break;
        }
        if chu <= 1 || cuoi.chars().all(|c| c == 'ư') || cuoi == "Điều" {
            t = t[..t.len() - cuoi.len()].trim_end();
        } else {
            break;
        }
    }
    // Sau câu cuối chỉ còn tiêu đề chương, mục in hoa hoặc mẩu rác viết hoa.
    let duoi = t.rfind(['.', ';']).map_or(t, |i| &t[i + 1..]);
    let hoa = !duoi.chars().any(char::is_lowercase)
        || duoi
            .trim_start_matches(|c: char| !c.is_alphabetic())
            .starts_with("Mục ")
            && is_upper_title(duoi.split_once("Mục ").map_or("", |x| x.1));
    let giu = t.ends_with('”') || hoa;
    giu.then_some(t)
}

/// Điều N còn thiếu nằm lẫn trong các đoạn này: (đoạn, dòng hoặc None nếu ở tiêu đề, chữ trước, chữ sau).
fn tim_dieu_lan(nodes: &[Node], so: u32) -> Option<(usize, Option<usize>, String, String)> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        Regex::new(r"[ĐÐD][iìí][êeềếểễ]u\s*(\d{1,3})(\s*[.,:]\s*|\s*[-–]\s+|\s+|$)").unwrap()
    });
    // Trong điều sửa đổi, "Điều N" thường là chữ trích của văn bản khác.
    static SUA: OnceLock<Regex> = OnceLock::new();
    let sua = SUA.get_or_init(|| {
        Regex::new(r"(?i)(?:sửa đổi|bổ sung|thay thế|thay cụm)[^.]*(?:như sau|sau đây)?\s*:")
            .unwrap()
    });
    // Tên thường gặp của điều kế tiếp trong văn bản sửa đổi.
    static LENH: OnceLock<Regex> = OnceLock::new();
    let lenh = LENH.get_or_init(|| {
        Regex::new(r"^(?:Sửa đổi|Bổ sung|Bãi bỏ|Thay thế|Thay cụm|Hiệu lực|Điều khoản (?:thi hành|chuyển tiếp)|Quy định chuyển tiếp|Trách nhiệm (?:thi hành|tổ chức)|Tổ chức thực hiện)").unwrap()
    });
    let mut thay = None;
    for (i, n) in nodes.iter().enumerate() {
        let dong = std::iter::once((None, &n.tieu_de))
            .chain(n.noi_dung.iter().enumerate().map(|(k, l)| (Some(k), l)));
        let mut la_sua = false;
        for (k, l) in dong {
            let da_sua = la_sua;
            la_sua |= sua.is_match(l) || n.kind == Kind::Dieu && k.is_none() && lenh.is_match(l);
            if l.starts_with('|') || l.starts_with('“') || k.is_none() && n.kind == Kind::Dieu {
                continue;
            }
            for c in r.captures_iter(l) {
                if c[1].parse() != Ok(so) {
                    continue;
                }
                let m = c.get(0).unwrap();
                let (truoc, sau) = (&l[..m.start()], l[m.end()..].trim());
                let Some(truoc) = chu_truoc_dieu(truoc) else {
                    continue;
                };
                let co_cham = !c[2].trim().is_empty();
                let hoa = sau.chars().next().is_none_or(char::is_uppercase);
                // Không có dấu chấm thì phải đứng riêng một dòng, hoặc trông như tiêu đề.
                let duoc = if co_cham {
                    hoa || k.is_some() && truoc.is_empty() && !sau.is_empty() && c[2].trim() != ","
                } else {
                    truoc.is_empty()
                        && (sau.is_empty()
                            || them_cham(&format!("Điều {so} {sau}"), Some(so - 1)).is_some())
                };
                let ten = if sau.is_empty() {
                    n.noi_dung
                        .get(k.map_or(0, |k| k + 1))
                        .map_or("", String::as_str)
                } else {
                    sau
                };
                if !duoc || da_sua && !(truoc.is_empty() && lenh.is_match(ten)) {
                    continue;
                }
                if thay.is_some() {
                    return None; // hai chỗ cùng khớp: không đoán
                }
                thay = Some((i, k, truoc.to_string(), sau.to_string()));
            }
        }
    }
    thay
}

/// Vị trí của một điều nằm trong đoạn này.
fn vi_tri_trong(n: &Node) -> String {
    if n.kind == Kind::Dieu {
        return n.vi_tri.clone();
    }
    let ten = n.heading();
    let ten = ten.split(". ").next().unwrap_or_default();
    [n.vi_tri.as_str(), ten]
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join(" > ")
}

/// Nguồn in tên điều đầu chương mà quên "Điều N." (Điều 5 của 111/VBHN-VPQH: "Căn cứ và phương pháp
/// tính thuế"): chữ nằm ngay dưới tiêu đề chương, giữa hai điều hụt đúng một số.
fn mo_dieu_thieu_so(nodes: &mut Vec<Node>, vung: std::ops::Range<usize>, so: u32) -> bool {
    let mut co_chu = vung.filter(|&k| !nodes[k].noi_dung.is_empty());
    let (Some(k), None) = (co_chu.next(), co_chu.next()) else {
        return false;
    };
    let n = &mut nodes[k];
    let ten = &n.noi_dung[0];
    if !matches!(n.kind, Kind::Chuong | Kind::Muc)
        || n.noi_dung.len() < 2
        || ten.starts_with('|')
        || ten.chars().count() > 200
        || !looks_like_title(ten)
        || !ten.starts_with(char::is_uppercase)
        || is_upper_title(ten)
    {
        return false;
    }
    let mut moi = Node::new(Kind::Dieu, &so.to_string(), "", &vi_tri_trong(n));
    moi.noi_dung = std::mem::take(&mut n.noi_dung);
    moi.tieu_de = moi.noi_dung.remove(0);
    nodes.insert(k + 1, moi);
    true
}

/// Giữa hai điều liền nhau hụt số: điều thiếu thường vẫn còn chữ, chỉ là đầu dòng dính rác nhận dạng,
/// dấu phẩy thay dấu chấm, hoặc dính vào tiêu đề chương. Tách ra khi tìm thấy đúng một chỗ.
pub fn va_khoang(nodes: &mut Vec<Node>) -> bool {
    let mut co = false;
    let mut i = 0;
    while i < nodes.len() {
        let so_cua = |n: &Node| {
            (n.kind == Kind::Dieu)
                .then(|| n.so.parse::<u32>().ok())
                .flatten()
        };
        let Some(a) = so_cua(&nodes[i]) else {
            i += 1;
            continue;
        };
        let ke = (i + 1..nodes.len())
            .take_while(|&j| !matches!(nodes[j].kind, Kind::Cuoi | Kind::PhuLuc))
            .find(|&j| nodes[j].kind == Kind::Dieu);
        let b = ke.and_then(|j| so_cua(&nodes[j]));
        let (Some(j), Some(b)) = (ke, b) else {
            i += 1;
            continue;
        };
        if b <= a + 1 || b > a + 6 {
            i += 1;
            continue;
        }
        let tim = (a + 1..b).find_map(|n| tim_dieu_lan(&nodes[i..j], n).map(|x| (n, x)));
        let Some((so, (k, dong, truoc, sau))) = tim else {
            if b == a + 2 && mo_dieu_thieu_so(nodes, i + 1..j, a + 1) {
                co = true;
            } else {
                i += 1;
            }
            continue;
        };
        let k = i + k;
        let chu = &mut nodes[k];
        let vi_tri = vi_tri_trong(chu);
        let mut con = match dong {
            Some(d) => {
                let con = chu.noi_dung.split_off(d + 1);
                chu.noi_dung.pop();
                if !truoc.is_empty() {
                    chu.noi_dung.push(truoc);
                }
                con
            }
            None => {
                chu.tieu_de = truoc;
                std::mem::take(&mut chu.noi_dung)
            }
        };
        let cau = sau.ends_with(['.', ':', ';']) && sau.chars().count() > 80
            || sau.ends_with("./.")
            || sau.chars().count() > 250;
        let mut moi = Node::new(Kind::Dieu, &so.to_string(), "", &vi_tri);
        if cau {
            con.insert(0, sau);
        } else if sau.is_empty()
            && con
                .first()
                .is_some_and(|l| looks_like_title(l) && !l.starts_with('|'))
        {
            moi.tieu_de = con.remove(0);
        } else {
            moi.tieu_de = sau;
        }
        moi.noi_dung = con;
        nodes.insert(k + 1, moi);
        co = true;
        // Xét lại từ điều trước: có thể còn hụt số khác.
    }
    co
}

/// Bản đã trích lúc trước còn điều nằm lẫn trong điều khác (thường do một ngoặc kép không đóng làm
/// cả phần sau bị coi là đoạn trích): ghép lại thành dòng rồi tách lại phần trước chữ ký.
/// Chỉ nhận khi số điều tăng và mọi điều cũ vẫn còn nguyên thứ tự; trả về true khi có đổi.
pub fn tach_sot(nodes: &mut Vec<Node>) -> bool {
    let co = gop_dieu_trich(nodes);
    tach_sot_dong(nodes) | co
}

fn tach_sot_dong(nodes: &mut Vec<Node>) -> bool {
    sua_so_dieu_ocr(nodes);
    let het = nodes
        .iter()
        .position(|n| matches!(n.kind, Kind::Cuoi | Kind::PhuLuc))
        .unwrap_or(nodes.len());
    let r = re();
    if !nodes[..het].iter().any(|n| {
        let so = leading_int(&n.so).filter(|_| n.kind == Kind::Dieu);
        n.noi_dung
            .iter()
            .any(|l| r.dieu.is_match(l) || them_cham(l, so).is_some())
    }) {
        return false;
    }
    let mut blocks = Vec::new();
    for n in &nodes[..het] {
        let dau = match n.kind {
            Kind::Dieu => Some(format!("Điều {}.", n.so)),
            Kind::Chuong => Some(format!("Chương {}", n.so)),
            Kind::Muc => Some(format!("Mục {}", n.so)),
            Kind::Phan => Some(format!("Phần thứ {}", n.so)),
            _ => None,
        };
        if let Some(dau) = dau {
            blocks.push(Block::Para(
                format!("{dau} {}", n.tieu_de).trim_end().to_string(),
            ));
        }
        thanh_dong(&n.noi_dung, &mut blocks);
    }
    let moi = split(&blocks);
    let so = |v: &[Node]| -> Vec<String> {
        v.iter()
            .filter(|n| n.kind == Kind::Dieu)
            .map(|n| n.so.clone())
            .collect()
    };
    let (cu, sau) = (so(&nodes[..het]), so(&moi));
    let mut it = sau.iter();
    if sau.len() <= cu.len() || !cu.iter().all(|x| it.any(|y| y == x)) {
        return false;
    }
    nodes.splice(..het, moi);
    true
}

/// Các ô có chữ của một dòng: dòng bảng "| a | b |" cho ["a", "b"], dòng thường cho chính nó.
fn cac_o(line: &str) -> Vec<&str> {
    let t = line.trim();
    if t.starts_with('|') {
        t.split('|')
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .collect()
    } else if t.is_empty() {
        Vec::new()
    } else {
        vec![t]
    }
}

/// Dòng mở khối chữ ký hoặc nơi nhận: "TM. CHÍNH PHỦ", "KT. BỘ TRƯỞNG THỨ TRƯỞNG", "Nơi nhận:",
/// kể cả khi nằm trong một ô bảng. Chức danh đứng một mình chỉ tính khi viết hoa cả ô, để không
/// nhầm câu "Bộ trưởng ... chịu trách nhiệm thi hành".
fn la_chu_ky(line: &str) -> bool {
    const CHUC_DANH: [&str; 14] = [
        "BỘ TRƯỞNG",
        "THỨ TRƯỞNG",
        "THỦ TƯỚNG",
        "PHÓ THỦ TƯỚNG",
        "CHỦ TỊCH",
        "PHÓ CHỦ TỊCH",
        "CHÁNH ÁN",
        "VIỆN TRƯỞNG",
        "THỐNG ĐỐC",
        "PHÓ THỐNG ĐỐC",
        "TỔNG THANH TRA",
        "TỔNG KIỂM TOÁN",
        "CHỦ NHIỆM",
        "TỔNG GIÁM ĐỐC",
    ];
    cac_o(line).iter().any(|t| {
        let hoa = t.to_uppercase();
        if ["TM.", "KT.", "TL.", "TUQ.", "T.M.", "K.T."]
            .iter()
            .any(|k| hoa.starts_with(k))
            || hoa.starts_with("NƠI NHẬN")
        {
            return true;
        }
        t.chars().count() <= 80 && is_upper_title(t) && CHUC_DANH.iter().any(|k| hoa.starts_with(k))
    })
}

/// Dòng còn thuộc khối chữ ký, nơi nhận: chức danh, tên người ký, dòng "- Như Điều 3;", dòng ngắn.
/// Câu dài và dòng bảng nhiều ô là nội dung.
fn giong_chu_ky(line: &str) -> bool {
    if la_chu_ky(line) {
        return true;
    }
    let o = cac_o(line);
    let t = line.trim();
    if t.starts_with('|') {
        return o.len() <= 2
            && o.iter().all(|c| {
                c.starts_with('-')
                    || (c.chars().count() <= 40 && !c.chars().any(|ch| ch.is_ascii_digit()))
            });
    }
    t.is_empty() || t.starts_with(['-', '+']) || t.ends_with([';', ',']) || t.chars().count() <= 60
}

/// Tiêu đề phụ lục: trả về (số, phần còn lại của dòng). "Phụ lục này ..." là câu văn, không tính.
fn dau_phu_luc(line: &str) -> Option<(String, String)> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        Regex::new(
            r"^(?:PHỤ LỤC|Phụ lục|PHỤ BIỂU|Phụ biểu)(?:\s+(?:số|SỐ|Số)\s*)?(?:\s*([IVXLC]+|\d+[a-zA-Z]?|[A-HK-Z])\b)?\s*[:.\-–]?\s*(.*)$",
        )
        .unwrap()
    });
    let c = r.captures(line.trim())?;
    let so = c.get(1).map_or("", |m| m.as_str());
    let con = c.get(2).map_or("", |m| m.as_str()).trim();
    let dau = con.chars().next();
    // Sau "Phụ lục I" phải hết dòng, mở ngoặc, hoặc một tên viết hoa.
    if dau.is_some_and(|ch| ch.is_lowercase()) {
        return None;
    }
    Some((so.to_string(), con.to_string()))
}

/// Như `dau_phu_luc`, nhận cả tiêu đề nằm trong bảng: "| Phụ lục số 01 BÁO CÁO ... |" hoặc
/// "| BỘ Y TẾ | Phụ lục I |". Dòng bảng nhiều ô hơn là nội dung bảng có nhắc tới phụ lục.
fn mo_phu_luc(line: &str) -> Option<(String, String)> {
    let o = cac_o(line);
    match o[..] {
        [a] => dau_phu_luc(a),
        [a, b] if line.trim().starts_with('|') => match (dau_phu_luc(a), dau_phu_luc(b)) {
            (Some(x), None) if is_upper_title(b) => Some(x),
            (None, Some(x)) if is_upper_title(a) => Some(x),
            _ => None,
        },
        _ => None,
    }
}

/// Tên của một văn bản kèm theo không mang chữ "Phụ lục": "QUY CHẾ ...", "DANH MỤC ...", viết hoa
/// cả dòng hoặc có "(Ban hành kèm theo ...)" đi liền.
fn ten_kem_theo(line: &str) -> Option<&str> {
    const TU_DAU: [&str; 22] = [
        "QUY CHẾ",
        "QUY ĐỊNH",
        "ĐIỀU LỆ",
        "DANH MỤC",
        "DANH SÁCH",
        "BIỂU",
        "BẢNG",
        "MẪU",
        "CHƯƠNG TRÌNH",
        "KẾ HOẠCH",
        "ĐỀ ÁN",
        "PHƯƠNG ÁN",
        "CHIẾN LƯỢC",
        "QUY HOẠCH",
        "QUY CHUẨN",
        "TIÊU CHUẨN",
        "HƯỚNG DẪN",
        "NỘI DUNG",
        "ĐỊNH MỨC",
        "QUY TRÌNH",
        "BỘ TIÊU CHÍ",
        "BIỂU THUẾ",
    ];
    let [t] = cac_o(line)[..] else {
        return None;
    };
    if t.chars().count() > 400 || !TU_DAU.iter().any(|k| t.starts_with(k)) {
        return None;
    }
    let thuong = t.to_lowercase();
    (is_upper_title(t) || thuong.contains("(ban hành kèm theo") || thuong.contains("(kèm theo"))
        .then_some(t)
}

/// Dòng mở phần kèm theo đầu tiên sau chữ ký: tên văn bản kèm theo, dòng có "ban hành kèm theo",
/// hoặc quốc hiệu mở đầu một biểu mẫu.
fn mo_kem_theo(line: &str) -> bool {
    let thuong = line.to_lowercase();
    ten_kem_theo(line).is_some()
        || thuong.contains("ban hành kèm theo")
        || thuong.contains("(kèm theo")
        || line.contains("CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM")
}

/// Tách phần đứng sau câu kết ("./.") hoặc sau khối chữ ký ra khỏi điều cuối. Nguồn không đánh dấu
/// chỗ văn bản kết thúc, nên bộ tách điều gom cả chữ ký, nơi nhận, phụ lục, quy chế kèm theo vào
/// điều cuối cùng. Chữ ký và nơi nhận thành nút "Phần cuối"; mỗi phụ lục, văn bản kèm theo thành
/// một nút Phụ lục. Chạy lại trên kết quả đã tách thì không đổi gì.
pub fn tach_cuoi(nodes: &mut Vec<Node>) {
    let Some(i) = nodes.iter().rposition(|n| n.kind == Kind::Dieu) else {
        return;
    };
    let dong = &nodes[i].noi_dung;
    let cat = dong
        .iter()
        .position(|l| {
            l.trim_end()
                .trim_end_matches('|')
                .trim_end()
                .ends_with("./.")
        })
        .map(|k| k + 1)
        .or_else(|| {
            let tu = usize::from(nodes[i].tieu_de.is_empty());
            dong.iter()
                .enumerate()
                .skip(tu)
                .find(|(_, l)| la_chu_ky(l))
                .map(|(k, _)| k)
        });
    let Some(cat) = cat.filter(|&k| k < dong.len()) else {
        return;
    };
    let duoi = nodes[i].noi_dung.split_off(cat);
    // Khối chữ ký kéo tới dòng mở phụ lục, văn bản kèm theo đầu tiên. Không thấy dòng mở nào mà
    // sau chữ ký có từ 4 dòng nội dung (câu dài, dòng bảng) thì phần đó cũng là nội dung kèm theo,
    // tính từ dòng nội dung đầu tiên. Vài dòng lẻ (chân trang Công báo) thì để yên trong phần cuối.
    let (mut dai, mut lien, mut dau) = (0, 0, 0);
    let mo = duoi.iter().enumerate().find_map(|(k, l)| {
        if mo_phu_luc(l).is_some() || mo_kem_theo(l) {
            return Some(k);
        }
        if giong_chu_ky(l) {
            lien += 1;
            if lien >= 6 {
                dai = 0;
            }
            return None;
        }
        // Một dòng rất dài (bảng, biểu mẫu bị dồn thành một dòng) đã là nội dung kèm theo.
        if l.len() >= 1500 {
            return Some(if dai == 0 { k } else { dau });
        }
        if dai == 0 {
            dau = k;
        }
        (dai, lien) = (dai + 1, 0);
        let con: usize = duoi[dau..].iter().map(|x| x.len()).sum();
        (dai >= 4 && con >= 1200).then_some(dau)
    });
    let (chu_ky, kem) = match mo {
        Some(a) => duoi.split_at(a),
        None => (&duoi[..], &duoi[..0]),
    };
    let mut moi: Vec<Node> = Vec::new();
    if !chu_ky.is_empty() {
        let mut n = Node::new(Kind::Cuoi, "", "", "");
        n.noi_dung = chu_ky.to_vec();
        moi.push(n);
    }
    for l in kem {
        match mo_phu_luc(l) {
            Some((so, ten)) => moi.push(Node::new(Kind::PhuLuc, &so, &ten, "")),
            None if !moi.last().is_some_and(|n| n.kind == Kind::PhuLuc) => {
                // Văn bản kèm theo không mang chữ "Phụ lục": dòng mở là tên của nó, nếu đọc được.
                let ten = ten_kem_theo(l);
                let mut n = Node::new(Kind::PhuLuc, "", ten.unwrap_or(""), "");
                if ten.is_none() {
                    n.noi_dung.push(l.clone());
                }
                moi.push(n);
            }
            None => {
                let n = moi.last_mut().unwrap();
                // "PHỤ LỤC I" xuống dòng rồi mới tới tên viết hoa.
                match cac_o(l)[..] {
                    [t] if n.tieu_de.is_empty() && n.noi_dung.is_empty() && is_upper_title(t) => {
                        n.tieu_de = t.to_string();
                    }
                    _ => n.noi_dung.push(l.clone()),
                }
            }
        }
    }
    // Phần kèm theo chưa có tên: lấy dòng viết hoa đầu tiên trong mấy dòng đầu làm tên, bỏ qua quốc
    // hiệu và tên cơ quan ở góc biểu mẫu.
    const CO_QUAN: [&str; 8] = [
        "CỘNG HÒA",
        "BỘ ",
        "ỦY BAN",
        "CHÍNH PHỦ",
        "THỦ TƯỚNG",
        "NGÂN HÀNG",
        "TỔNG CỤC",
        "CỤC ",
    ];
    for n in moi
        .iter_mut()
        .filter(|n| n.kind == Kind::PhuLuc && n.tieu_de.is_empty())
    {
        let ten = n.noi_dung.iter().take(8).find_map(|l| match cac_o(l)[..] {
            [t] if is_upper_title(t)
                && (20..=200).contains(&t.chars().count())
                && !CO_QUAN.iter().any(|k| t.starts_with(k))
                && !la_chu_ky(t) =>
            {
                Some(t.to_string())
            }
            _ => None,
        });
        if let Some(t) = ten {
            n.tieu_de = t;
        }
    }
    // Luật đã có "Phần cuối" (câu "... thông qua ngày ...") ngay sau điều cuối: gộp chữ ký vào đó.
    if moi.len() == 1
        && moi[0].kind == Kind::Cuoi
        && nodes.get(i + 1).is_some_and(|n| n.kind == Kind::Cuoi)
    {
        let mut d = std::mem::take(&mut moi[0].noi_dung);
        d.append(&mut nodes[i + 1].noi_dung);
        nodes[i + 1].noi_dung = d;
        return;
    }
    nodes.splice(i + 1..i + 1, moi);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dieu(so: &str, ten: &str, dong: &[&str]) -> Node {
        let mut n = Node::new(Kind::Dieu, so, ten, "");
        n.noi_dung = dong.iter().map(|x| x.to_string()).collect();
        n
    }

    fn nut(kind: Kind, so: &str, ten: &str, dong: &[&str]) -> Node {
        let mut n = Node::new(kind, so, ten, "");
        n.noi_dung = dong.iter().map(|x| x.to_string()).collect();
        n
    }

    #[test]
    fn va_dieu_dinh_lan() {
        let so = |v: &[Node]| -> Vec<String> { v.iter().map(|n| n.so.clone()).collect() };
        // Dấu phẩy thay dấu chấm, rác nhận dạng đầu dòng, chữ "Điểu", tiêu đề ở dòng sau.
        for dong in [
            "Điều 2, Nhiệm vụ",
            "\"¬ Điều 2. Nhiệm vụ",
            "ưĐiều 2. Nhiệm vụ",
            "Điểu 2. Nhiệm vụ",
            "a) Hết ý. ị Điều 2. Nhiệm vụ",
        ] {
            let mut v = vec![
                nut(Kind::Dieu, "1", "Phạm vi", &["1. Một.", dong, "1. Hai."]),
                nut(Kind::Dieu, "3", "Hiệu lực", &["Ba."]),
            ];
            assert!(va_khoang(&mut v), "{dong}");
            assert_eq!(so(&v), ["1", "2", "3"], "{dong}");
            assert_eq!(
                (v[1].tieu_de.as_str(), v[1].noi_dung.len()),
                ("Nhiệm vụ", 1)
            );
            assert!(!va_khoang(&mut v));
        }
        // Dính vào tiêu đề chương.
        let mut v = vec![
            nut(Kind::Dieu, "8", "Tên", &["Chữ."]),
            nut(
                Kind::Chuong,
                "II",
                "TỔ CHỨC Điều 9. Vốn điều lệ",
                &["Vốn là 500 tỷ đồng."],
            ),
            nut(Kind::Dieu, "10", "Tên", &["Chữ."]),
        ];
        assert!(va_khoang(&mut v));
        assert_eq!((v[1].tieu_de.as_str(), v[2].so.as_str()), ("TỔ CHỨC", "9"));
        assert_eq!(v[2].vi_tri, "Chương II");
        // Nguồn quên in "Điều 5." ở đầu chương.
        let mut v = vec![
            nut(Kind::Dieu, "4", "Người nộp thuế", &["Chữ."]),
            nut(
                Kind::Chuong,
                "II",
                "CĂN CỨ TÍNH THUẾ",
                &["Căn cứ và phương pháp tính thuế", "1. Căn cứ:"],
            ),
            nut(Kind::Dieu, "6", "Giá tính thuế", &["Chữ."]),
        ];
        assert!(va_khoang(&mut v));
        assert_eq!(
            (v[2].so.as_str(), v[2].tieu_de.as_str()),
            ("5", "Căn cứ và phương pháp tính thuế")
        );
        // Điều kế tiếp của văn bản sửa đổi, tên ở dòng dưới.
        let mut v = vec![
            nut(
                Kind::Dieu,
                "1",
                "Sửa đổi Thông tư A",
                &[
                    "1. Sửa đổi Điều 5 như sau:",
                    "“Điều 5. Mới”",
                    "Điều 2",
                    "Sửa đổi Thông tư B",
                    "Chữ.",
                ],
            ),
            nut(Kind::Dieu, "3", "Hiệu lực thi hành", &["Ba."]),
        ];
        assert!(va_khoang(&mut v));
        assert_eq!(v[1].tieu_de, "Sửa đổi Thông tư B");
        // Viện dẫn giữa câu, chữ trích trong lệnh sửa đổi: để yên.
        for dong in [
            &["Thực hiện theo Điều 2. Trường hợp khác thì báo cáo."][..],
            &["Sửa đổi Điều 2 như sau:", "Điều 2. Nhiệm vụ"][..],
            &["Việc này được nêu tại Điều 2. Nhiệm vụ khác giữ nguyên."][..],
            &["Điều 2 Luật Đất đai quy định việc này"][..],
        ] {
            let mut v = vec![
                nut(Kind::Dieu, "1", "Tên", dong),
                nut(Kind::Dieu, "3", "Tên", &["Chữ."]),
            ];
            assert!(!va_khoang(&mut v), "{dong:?}");
        }
    }

    #[test]
    fn dieu_trich_khong_thanh_dieu() {
        let mut v = vec![
            nut(Kind::Dieu, "1", "Sửa đổi", &["5. Bổ sung Điều 4b như sau:"]),
            nut(
                Kind::Dieu,
                "4b",
                "Tên mới",
                &["Chữ.", "Điều 2. Hiệu lực thi hành", "Chữ."],
            ),
        ];
        assert!(tach_sot(&mut v));
        assert_eq!(v.len(), 2);
        assert_eq!(v[1].so, "2");
    }

    #[test]
    fn so_dieu_doc_nham_thanh_chu() {
        let dieu = |so: &str, dong: &[&str]| {
            let mut n = Node::new(Kind::Dieu, so, "Tên điều", "");
            n.noi_dung = dong.iter().map(|l| l.to_string()).collect();
            n
        };
        let mut v = vec![
            dieu(
                "4",
                &[
                    "1. Nội dung.",
                    "Điều ã. Tạm ngưng áp dụng",
                    "1. Cơ quan thuế.",
                ],
            ),
            dieu("6", &["1. Nội dung."]),
        ];
        assert!(tach_sot(&mut v));
        let so: Vec<&str> = v.iter().map(|n| n.so.as_str()).collect();
        assert_eq!(so, ["4", "5", "6"]);
        assert_eq!(v[1].tieu_de, "Tạm ngưng áp dụng");
        // Không thiếu số thì giữ nguyên.
        let mut v = vec![
            dieu("4", &["Điều ã. Tạm ngưng áp dụng"]),
            dieu("5", &["1. Nội dung."]),
        ];
        assert!(!tach_sot(&mut v));
        assert_eq!(v[0].noi_dung.len(), 1);
    }

    #[test]
    fn tieu_de_thieu_cham() {
        let f = |s: &str, l| them_cham(s, l);
        assert_eq!(
            f("Điều 47 Trách nhiệm của chính quyền địa phương", Some(46)).as_deref(),
            Some("Điều 47. Trách nhiệm của chính quyền địa phương")
        );
        assert!(f("Điều 1 Phạm vi điều chỉnh", None).is_some());
        assert!(f("Điều 47 Luật Đất đai", Some(46)).is_none());
        assert!(f("Điều 47 Trách nhiệm", Some(30)).is_none());
        assert!(f("Điều 47 Nghị định này thì xử lý như sau:", Some(46)).is_none());
        assert!(f("Điều 47 và Điều 48", Some(46)).is_none());
    }

    #[test]
    fn tach_chu_ky_va_phu_luc_khoi_dieu_cuoi() {
        let mut v = vec![
            dieu("1", "Phạm vi", &["Thông tư này quy định về bệnh nghề nghiệp."]),
            dieu(
                "6",
                "Hiệu lực thi hành",
                &[
                    "1. Thông tư này có hiệu lực kể từ ngày 01 tháng 7 năm 2016.",
                    "Trong quá trình thực hiện nếu có vướng mắc, phản ánh về Bộ Y tế để xem xét giải quyết./.",
                    "KT. BỘ TRƯỞNG THỨ TRƯỞNG",
                    "Nguyễn Thanh Long",
                    "Phụ lục 1 HƯỚNG DẪN CHẨN ĐOÁN BỆNH BỤI PHỔI SILIC (Ban hành kèm theo Thông tư số 15/2016/TT-BYT)",
                    "1. Định nghĩa Bệnh bụi phổi silic nghề nghiệp là bệnh xơ hóa phổi.",
                    "Phụ lục này áp dụng cho người lao động.",
                    "PHỤ LỤC 2",
                    "HƯỚNG DẪN CHẨN ĐOÁN BỆNH BỤI PHỔI AMIĂNG",
                    "| Thời gian | 5 năm |",
                ],
            ),
        ];
        tach_cuoi(&mut v);
        let loai: Vec<Kind> = v.iter().map(|n| n.kind).collect();
        assert_eq!(
            loai,
            [
                Kind::Dieu,
                Kind::Dieu,
                Kind::Cuoi,
                Kind::PhuLuc,
                Kind::PhuLuc
            ]
        );
        assert_eq!(v[1].noi_dung.len(), 2);
        assert!(v[1].noi_dung[1].ends_with("./."));
        assert_eq!(
            v[2].noi_dung,
            ["KT. BỘ TRƯỞNG THỨ TRƯỞNG", "Nguyễn Thanh Long"]
        );
        assert_eq!(v[3].so, "1");
        assert!(v[3]
            .tieu_de
            .starts_with("HƯỚNG DẪN CHẨN ĐOÁN BỆNH BỤI PHỔI SILIC"));
        // Câu "Phụ lục này ..." là nội dung, không mở phụ lục mới.
        assert_eq!(v[3].noi_dung.len(), 2);
        assert_eq!(
            (v[4].so.as_str(), v[4].tieu_de.as_str()),
            ("2", "HƯỚNG DẪN CHẨN ĐOÁN BỆNH BỤI PHỔI AMIĂNG")
        );
        assert_eq!(v[4].noi_dung, ["| Thời gian | 5 năm |"]);
        // Chạy lại không đổi gì.
        let truoc = v.clone();
        tach_cuoi(&mut v);
        assert_eq!(v, truoc);
    }

    #[test]
    fn tach_cuoi_khong_co_cau_ket() {
        // Không có "./.": cắt ở dòng chữ ký; quy chế kèm theo thành nút riêng, không lẫn vào chữ ký.
        let mut v = vec![dieu(
            "3",
            "",
            &[
                "Bộ trưởng Bộ Tài chính chịu trách nhiệm thi hành Quyết định này.",
                "| Nơi nhận: - Ban Bí thư; | THỦ TƯỚNG Nguyễn Tấn Dũng |",
                "QUY CHẾ QUẢN LÝ QUỸ",
                "(Ban hành kèm theo Quyết định số 10/2013/QĐ-TTg)",
                "Điều 1. Phạm vi điều chỉnh",
            ],
        )];
        tach_cuoi(&mut v);
        assert_eq!(v.len(), 3);
        assert_eq!(v[0].noi_dung.len(), 1);
        assert_eq!((v[1].kind, v[1].noi_dung.len()), (Kind::Cuoi, 1));
        assert_eq!(
            (v[2].kind, v[2].tieu_de.as_str()),
            (Kind::PhuLuc, "QUY CHẾ QUẢN LÝ QUỸ")
        );
        assert_eq!(v[2].noi_dung.len(), 2);
        // Điều cuối chỉ có nội dung: giữ nguyên. Câu nhắc chức danh không phải chữ ký.
        let mut v = vec![dieu(
            "5",
            "Trách nhiệm thi hành",
            &["Bộ trưởng, Thủ trưởng cơ quan ngang bộ chịu trách nhiệm thi hành Nghị định này."],
        )];
        let truoc = v.clone();
        tach_cuoi(&mut v);
        assert_eq!(v, truoc);
    }

    #[test]
    fn tach_cuoi_bang_va_bieu_mau() {
        // Tiêu đề phụ lục nằm trong ô bảng; chữ ký cũng nằm trong bảng.
        let mut v = vec![dieu(
            "4",
            "Hiệu lực thi hành",
            &[
                "Thông tư này có hiệu lực từ ngày 15 tháng 01 năm 2019./.",
                "|  | KT. BỘ TRƯỞNG THỨ TRƯỞNG Nguyễn Trường Sơn |",
                "| BỘ Y TẾ |  | Phụ lục I |",
                "| GIÁ DỊCH VỤ KHÁM BỆNH |",
                "| STT | Cơ sở y tế | Giá | Ghi chú |",
                "| 1 | Phụ lục II | 37.000 |  |",
                "| BỘ Y TẾ |  | Phụ lục II |",
                "| GIÁ DỊCH VỤ NGÀY GIƯỜNG BỆNH |",
            ],
        )];
        tach_cuoi(&mut v);
        let ten: Vec<(Kind, &str, &str)> = v
            .iter()
            .map(|n| (n.kind, n.so.as_str(), n.tieu_de.as_str()))
            .collect();
        assert_eq!(
            ten[1..],
            [
                (Kind::Cuoi, "", ""),
                (Kind::PhuLuc, "I", "GIÁ DỊCH VỤ KHÁM BỆNH"),
                (Kind::PhuLuc, "II", "GIÁ DỊCH VỤ NGÀY GIƯỜNG BỆNH"),
            ]
        );
        // Dòng bảng có nhắc "Phụ lục II" ở giữa là nội dung của Phụ lục I.
        assert_eq!(v[2].noi_dung.len(), 2);

        // Không có dòng mở nào: bảng sau chữ ký vẫn tách ra, chữ ký và nơi nhận ở lại phần cuối.
        let hang = "| 0101.21.00 | - - Loại thuần chủng để nhân giống | 0 | 0 | 0 |";
        let mut dong = vec![
            "Nghị định này có hiệu lực từ ngày ký ban hành./.",
            "TM. CHÍNH PHỦ",
            "KT. THỦ TƯỚNG",
            "Lê Minh Khái",
            "Nơi nhận:",
            "- Ban Bí thư Trung ương Đảng;",
            "| BIỂU THUẾ NHẬP KHẨU ƯU ĐÃI ĐẶC BIỆT |",
        ];
        dong.extend([hang; 30]);
        let mut v = vec![dieu("5", "", &dong)];
        tach_cuoi(&mut v);
        assert_eq!((v[1].kind, v[1].noi_dung.len()), (Kind::Cuoi, 5));
        assert_eq!(
            (v[2].kind, v[2].tieu_de.as_str(), v[2].noi_dung.len()),
            (Kind::PhuLuc, "BIỂU THUẾ NHẬP KHẨU ƯU ĐÃI ĐẶC BIỆT", 30)
        );
        let mut v = vec![dieu("5", "", &[&dong[..6], &[hang; 30][..]].concat())];
        tach_cuoi(&mut v);
        assert_eq!((v[1].kind, v[1].noi_dung.len()), (Kind::Cuoi, 5));
        assert_eq!((v[2].kind, v[2].noi_dung.len()), (Kind::PhuLuc, 30));

        // Biểu mẫu mở bằng quốc hiệu: tên lấy từ dòng viết hoa kế đó.
        let mut v = vec![dieu(
            "9",
            "",
            &[
                "Thông tư này có hiệu lực từ ngày 01 tháng 7 năm 2016./.",
                "BỘ TRƯỞNG",
                "Trương Minh Tuấn",
                "CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM",
                "Độc lập - Tự do - Hạnh phúc",
                "VĂN BẢN ĐỀ NGHỊ CHUYỂN NHƯỢNG QUYỀN SỬ DỤNG TÊN MIỀN",
                "1. Tên miền Internet đề nghị chuyển nhượng quyền sử dụng:",
            ],
        )];
        tach_cuoi(&mut v);
        assert_eq!(v[1].noi_dung, ["BỘ TRƯỞNG", "Trương Minh Tuấn"]);
        assert_eq!(
            (v[2].kind, v[2].tieu_de.as_str(), v[2].noi_dung.len()),
            (
                Kind::PhuLuc,
                "VĂN BẢN ĐỀ NGHỊ CHUYỂN NHƯỢNG QUYỀN SỬ DỤNG TÊN MIỀN",
                4
            )
        );
        // Vài dòng chân trang sau chữ ký không thành phụ lục.
        let mut v = vec![dieu(
            "2",
            "",
            &[
                "Quyết định này có hiệu lực từ ngày ký./.",
                "THỦ TƯỚNG",
                "Nguyễn Tấn Dũng",
                "Văn phòng Chính phủ xuất bản, địa chỉ số 1 Hoàng Hoa Thám, Ba Đình, Hà Nội, điện thoại 080.44417.",
            ],
        )];
        tach_cuoi(&mut v);
        assert_eq!(v.len(), 2);
        assert_eq!((v[1].kind, v[1].noi_dung.len()), (Kind::Cuoi, 3));
    }

    #[test]
    fn luat_gop_chu_ky_vao_phan_cuoi_san_co() {
        let mut cuoi = Node::new(Kind::Cuoi, "", "", "");
        cuoi.noi_dung
            .push("Luật này được Quốc hội thông qua ngày 18 tháng 01 năm 2024.".into());
        let mut v = vec![
            dieu(
                "260",
                "Quy định chuyển tiếp",
                &["1. Nội dung./.", "CHỦ TỊCH QUỐC HỘI"],
            ),
            cuoi,
        ];
        tach_cuoi(&mut v);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].noi_dung, ["1. Nội dung./."]);
        assert_eq!(v[1].noi_dung.len(), 2);
        assert_eq!(v[1].noi_dung[0], "CHỦ TỊCH QUỐC HỘI");
    }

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

    fn so_dieu(n: &[Node]) -> Vec<&str> {
        n.iter()
            .filter(|x| x.kind == Kind::Dieu)
            .map(|x| x.so.as_str())
            .collect()
    }

    #[test]
    fn ngoac_khong_dong_khong_nuot_cac_dieu_sau() {
        let v: Vec<Block> = [
            "Điều 3. Giải thích từ ngữ",
            "2. “Buôn bán\" là việc chào hàng, bày bán.",
            "4. “Giấy phép kinh doanh gồm giấy phép, giấy chứng nhận.",
            "Điều 4. Hình thức xử phạt",
            "Phạt tiền.",
            "Điều 5. Sửa đổi khoản 2 như sau:",
            "“2. Điều kiện gồm:",
            "Điều 6. trong đoạn trích",
            "a) Có \"giấy phép\" còn hạn.\"",
            "Điều 6. Bãi bỏ Điều 9",
            "“Điều 9. ngoặc không đóng",
            "Điều 7. Sửa đổi, bổ sung khoản 1 Điều 10 như sau:",
            "Nội dung.",
        ]
        .iter()
        .map(|s| p(s))
        .collect();
        let n = split(&v);
        assert_eq!(so_dieu(&n), ["3", "4", "5", "6", "7"]);
        assert_eq!(n[2].noi_dung.len(), 3);
    }

    #[test]
    fn tach_lai_ban_da_trich_con_dieu_nam_lan() {
        let mut n = vec![
            dieu("1", "Phạm vi", &["Nội dung."]),
            dieu(
                "2",
                "Giải thích từ ngữ",
                &[
                    "1. “Buôn bán\" là chào hàng.",
                    "| a | b |",
                    "Chương II",
                    "XỬ PHẠT",
                    "Điều 3. Hình thức",
                    "Phạt tiền.",
                ],
            ),
            Node::new(Kind::Cuoi, "", "", ""),
        ];
        assert!(tach_sot(&mut n));
        assert_eq!(so_dieu(&n), ["1", "2", "3"]);
        assert_eq!(n[1].noi_dung[1], "| a | b |");
        assert_eq!(n[2].tieu_de, "XỬ PHẠT");
        assert_eq!(n[4].kind, Kind::Cuoi);
        assert!(!tach_sot(&mut n), "đã tách thì không đổi nữa");
    }

    /// Nguồn mất dấu ” đóng: "Điều 2. Sửa tên ..." vẫn là điều kế tiếp của văn bản sửa đổi.
    #[test]
    fn dieu_sua_ten_dong_ngoac() {
        let r = re();
        assert!(closes_quote(
            "Điều 2. Sửa tên gọi của Chương III như sau:",
            Some(1),
            r
        ));
        assert!(!closes_quote(
            "Điều 9. Sửa tên gọi của Chương III như sau:",
            Some(1),
            r
        ));
        assert!(!closes_quote("Điều 2. Hồ sơ đăng ký", Some(1), r));
    }

    #[test]
    fn bo_van_ban_in_chung_dung_truoc() {
        let mut pl = Node::new(Kind::PhuLuc, "II", "", "");
        pl.noi_dung = [
            "Mẫu của thông tư",
            "| CHÍNH PHỦ Số: 155/2020/NĐ-CP | CỘNG HÒA |",
            "NGHỊ ĐỊNH",
            "Điều 1. Phạm vi",
            "Nội dung.",
            "Điều 2. Đối tượng",
        ]
        .map(String::from)
        .to_vec();
        let goc = vec![dieu("1", "Của thông tư", &["Căn cứ."]), pl];
        let mut n = goc.clone();
        assert!(!bo_van_ban_dung_truoc(&mut n, "121/2020/TT-BTC"));
        assert_eq!(n, goc);
        assert!(bo_van_ban_dung_truoc(&mut n, "155/2020/NĐ-CP"));
        assert_eq!(so_dieu(&n), ["1", "2"]);
        assert!(n.iter().all(|x| x.tieu_de != "Của thông tư"));
    }
}
