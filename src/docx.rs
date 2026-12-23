//! Trích văn bản từ file .docx (WordprocessingML) mà không cần Word/LibreOffice.

use anyhow::{anyhow, Context, Result};
use quick_xml::events::Event;
use quick_xml::Reader;
use std::io::{Cursor, Read};

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Para(String),
    Row(Vec<String>),
}

/// Đọc một phần trong gói docx (chấp nhận cả tên dùng dấu `\` như file của Công báo).
fn read_part(zip: &mut zip::ZipArchive<Cursor<&[u8]>>, part: &str) -> Result<Option<String>> {
    let name = (0..zip.len())
        .filter_map(|i| zip.by_index(i).ok().map(|f| f.name().to_string()))
        .find(|n| n.replace('\\', "/").eq_ignore_ascii_case(part));
    let Some(name) = name else { return Ok(None) };
    let mut f = zip.by_name(&name)?;
    let mut s = String::new();
    f.read_to_string(&mut s)?;
    Ok(Some(s))
}

/// Ký hiệu chèn bằng phông Symbol (`w:sym`), theo hai số cuối của mã. Bỏ qua thì "V ≤ 60" thành "V 60".
fn ky_hieu(ma: &str) -> Option<char> {
    let n = u32::from_str_radix(ma, 16).ok()? & 0xff;
    Some(match n {
        0x20..=0x21 | 0x23 | 0x25..=0x26 | 0x28..=0x29 | 0x2b..=0x2c | 0x2e..=0x3f => {
            char::from_u32(n)?
        }
        0x2d => '−',
        0x44 => 'Δ',
        0x53 => 'Σ',
        0x57 => 'Ω',
        0x61 => 'α',
        0x62 => 'β',
        0x64 => 'δ',
        0x65 => 'ε',
        0x66 => 'φ',
        0x67 => 'γ',
        0x68 => 'η',
        0x6c => 'λ',
        0x6d => 'μ',
        0x70 => 'π',
        0x71 => 'θ',
        0x72 => 'ρ',
        0x73 => 'σ',
        0x74 => 'τ',
        0x77 => 'ω',
        0xa3 => '≤',
        0xa5 => '∞',
        0xae => '→',
        0xb0 => '°',
        0xb1 => '±',
        0xb3 => '≥',
        0xb4 => '×',
        0xb7 => '•',
        0xb8 => '÷',
        0xb9 => '≠',
        0xba => '≡',
        0xbb => '≈',
        0xc6 => 'Ø',
        0xd0 => '∠',
        0xd6 => '√',
        0xd7 => '⋅',
        0xde => '⇒',
        0xe5 => '∑',
        _ => return None,
    })
}

fn clean(s: &str) -> String {
    let s = s.replace(['\u{a0}', '\t'], " ");
    let parts: Vec<String> = s
        .split('\n')
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty())
        .collect();
    parts.join("\n")
}

pub fn extract_blocks(bytes: &[u8]) -> Result<Vec<Block>> {
    let mut zip =
        zip::ZipArchive::new(Cursor::new(bytes)).context("file docx không phải zip hợp lệ")?;
    let xml = read_part(&mut zip, "word/document.xml")?
        .ok_or_else(|| anyhow!("docx không có word/document.xml"))?;
    let mut num = Numbering::default();
    if let Some(n) = read_part(&mut zip, "word/numbering.xml")? {
        num.parse_numbering(&n)?;
    }
    if let Some(st) = read_part(&mut zip, "word/styles.xml")? {
        num.parse_styles(&st)?;
    }
    parse_with_numbering(&xml, num)
}

#[cfg(test)]
pub fn parse_document_xml(xml: &str) -> Result<Vec<Block>> {
    parse_with_numbering(xml, Numbering::default())
}

#[derive(Debug, Clone, Default)]
struct Level {
    start: u32,
    fmt: String,
    text: String,
    /// Mức cha nào làm đặt lại bộ đếm; None = mọi mức cao hơn (mặc định của Word), Some(0) = không đặt lại.
    restart: Option<u32>,
}

/// Đánh số tự động của Word (numbering.xml): nhiều văn bản để "Điều %1." hay "1." là số tự động,
/// không có trong chữ, nên phải tự dựng lại nhãn.
#[derive(Debug, Default)]
pub struct Numbering {
    abstracts: std::collections::HashMap<String, Vec<Level>>,
    /// numId -> (abstractNumId, startOverride theo mức)
    nums: std::collections::HashMap<String, (String, std::collections::HashMap<u32, u32>)>,
    /// styleId -> (numId, ilvl)
    styles: std::collections::HashMap<String, (String, u32)>,
    counters: std::collections::HashMap<String, Vec<Option<u32>>>,
    started: std::collections::HashSet<String>,
}

fn attr(e: &quick_xml::events::BytesStart, name: &str) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| a.key.local_name().as_ref() == name)
        .and_then(|a| {
            a.normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .ok()
                .map(|v| v.into_owned())
        })
}

impl Numbering {
    fn parse_numbering(&mut self, xml: &str) -> Result<()> {
        let mut r = Reader::from_str(xml);
        let (mut cur_abs, mut cur_num): (Option<String>, Option<String>) = (None, None);
        let mut cur_lvl: Option<u32> = None;
        let mut override_lvl: Option<u32> = None;
        loop {
            let ev = r.read_event().context("numbering.xml lỗi")?;
            let (e, is_start) = match &ev {
                Event::Start(e) => (e.clone(), true),
                Event::Empty(e) => (e.clone(), false),
                Event::End(e) => {
                    match e.local_name().as_ref() {
                        "abstractNum" => cur_abs = None,
                        "num" => cur_num = None,
                        "lvl" => cur_lvl = None,
                        "lvlOverride" => override_lvl = None,
                        _ => {}
                    }
                    continue;
                }
                Event::Eof => break,
                _ => continue,
            };
            let v = || attr(&e, "val");
            match e.local_name().as_ref() {
                "abstractNum" if is_start => cur_abs = attr(&e, "abstractNumId"),
                "num" if is_start => {
                    cur_num = attr(&e, "numId");
                }
                "abstractNumId" => {
                    if let (Some(n), Some(a)) = (&cur_num, v()) {
                        self.nums.entry(n.clone()).or_default().0 = a;
                    }
                }
                "lvlOverride" if is_start => {
                    override_lvl = attr(&e, "ilvl").and_then(|x| x.parse().ok())
                }
                "startOverride" => {
                    if let (Some(n), Some(l), Some(x)) =
                        (&cur_num, override_lvl, v().and_then(|x| x.parse().ok()))
                    {
                        self.nums.entry(n.clone()).or_default().1.insert(l, x);
                    }
                }
                "lvl" if is_start && cur_num.is_none() => {
                    if let (Some(a), Some(i)) = (
                        &cur_abs,
                        attr(&e, "ilvl").and_then(|x| x.parse::<u32>().ok()),
                    ) {
                        let levels = self.abstracts.entry(a.clone()).or_default();
                        while levels.len() <= i as usize {
                            levels.push(Level {
                                start: 1,
                                ..Default::default()
                            });
                        }
                        cur_lvl = Some(i);
                    }
                }
                name @ ("start" | "numFmt" | "lvlText" | "lvlRestart") if cur_num.is_none() => {
                    if let (Some(a), Some(i)) = (&cur_abs, cur_lvl) {
                        let l = &mut self.abstracts.get_mut(a).unwrap()[i as usize];
                        let val = v().unwrap_or_default();
                        match name {
                            "start" => l.start = val.parse().unwrap_or(1),
                            "numFmt" => l.fmt = val,
                            "lvlText" => l.text = crate::tcvn3::convert_if_marked(&val),
                            _ => l.restart = val.parse().ok(),
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn parse_styles(&mut self, xml: &str) -> Result<()> {
        let mut r = Reader::from_str(xml);
        let mut cur: Option<String> = None;
        let (mut num, mut lvl): (Option<String>, u32) = (None, 0);
        loop {
            match r.read_event().context("styles.xml lỗi")? {
                Event::Start(e) if e.local_name().as_ref() == "style" => {
                    cur = attr(&e, "styleId");
                    num = None;
                    lvl = 0;
                }
                Event::Empty(e) | Event::Start(e) => match e.local_name().as_ref() {
                    "numId" => num = attr(&e, "val"),
                    "ilvl" => lvl = attr(&e, "val").and_then(|x| x.parse().ok()).unwrap_or(0),
                    _ => {}
                },
                Event::End(e) if e.local_name().as_ref() == "style" => {
                    if let (Some(s), Some(n)) = (cur.take(), num.take()) {
                        self.styles.insert(s, (n, lvl));
                    }
                }
                Event::Eof => break,
                _ => {}
            }
        }
        Ok(())
    }

    /// Tăng bộ đếm và trả về nhãn (vd. "Điều 3.", "2.", "a)").
    fn label(&mut self, num_id: &str, ilvl: u32) -> Option<String> {
        let (abs, overrides) = self.nums.get(num_id)?.clone();
        let levels = self.abstracts.get(&abs)?.clone();
        let lv = levels.get(ilvl as usize)?;
        if lv.fmt == "none" {
            return None;
        }
        let key = abs.clone();
        let counters = self
            .counters
            .entry(key.clone())
            .or_insert_with(|| vec![None; levels.len()]);
        // startOverride: lần đầu gặp numId này thì bắt đầu lại từ giá trị chỉ định.
        if self.started.insert(num_id.to_string()) {
            for (l, st) in &overrides {
                if let Some(c) = counters.get_mut(*l as usize) {
                    *c = Some(st - 1);
                }
            }
        }
        let i = ilvl as usize;
        counters[i] = Some(counters[i].map(|c| c + 1).unwrap_or(lv.start));
        for (j, deeper) in levels.iter().enumerate().skip(i + 1) {
            let reset = match deeper.restart {
                Some(0) => false,
                Some(r) => (i as u32) < r,
                None => true,
            };
            if reset {
                counters[j] = None;
            }
        }
        if lv.fmt == "bullet" {
            return Some("-".into());
        }
        let mut text = lv.text.clone();
        for (j, l) in levels.iter().enumerate().take(i + 1) {
            let n = counters[j].unwrap_or(l.start);
            text = text.replace(&format!("%{}", j + 1), &fmt_num(n, &l.fmt));
        }
        Some(text)
    }
}

fn fmt_num(n: u32, fmt: &str) -> String {
    fn roman(mut n: u32) -> String {
        const T: [(u32, &str); 13] = [
            (1000, "m"),
            (900, "cm"),
            (500, "d"),
            (400, "cd"),
            (100, "c"),
            (90, "xc"),
            (50, "l"),
            (40, "xl"),
            (10, "x"),
            (9, "ix"),
            (5, "v"),
            (4, "iv"),
            (1, "i"),
        ];
        let mut s = String::new();
        for (v, r) in T {
            while n >= v {
                s.push_str(r);
                n -= v;
            }
        }
        s
    }
    fn letter(n: u32) -> String {
        let n = n.max(1) - 1;
        let c = (b'a' + (n % 26) as u8) as char;
        c.to_string().repeat((n / 26 + 1) as usize)
    }
    match fmt {
        "lowerLetter" => letter(n),
        "upperLetter" => letter(n).to_uppercase(),
        "lowerRoman" => roman(n),
        "upperRoman" => roman(n).to_uppercase(),
        _ => n.to_string(),
    }
}

fn parse_with_numbering(xml: &str, mut num: Numbering) -> Result<Vec<Block>> {
    let mut reader = Reader::from_str(xml);
    let mut out = Vec::new();
    let mut para = String::new();
    let mut in_t = false;
    let mut tbl_depth = 0usize;
    let mut cell: Vec<String> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    // Đánh số của đoạn hiện tại: numId/ilvl trực tiếp hoặc qua kiểu đoạn (pStyle).
    let (mut p_num, mut p_lvl, mut p_style): (Option<String>, Option<u32>, Option<String>) =
        (None, None, None);
    let mut in_ppr = false;
    // Công thức Word: phân số in thành "tử/mẫu", nếu không "V²W" và "155" dính liền nhau.
    let mut trong_math = 0u32;

    loop {
        match reader.read_event().context("XML docx lỗi")? {
            Event::Start(e) => match e.local_name().as_ref() {
                "t" => in_t = true,
                "p" => {
                    para.clear();
                    (p_num, p_lvl, p_style) = (None, None, None);
                }
                "pPr" => in_ppr = true,
                "oMath" => trong_math += 1,
                "den" if trong_math > 0 => para.push_str("/("),
                "num" if trong_math > 0 => para.push('('),
                "tbl" => tbl_depth += 1,
                "tr" if tbl_depth == 1 => row.clear(),
                "tc" if tbl_depth == 1 => cell.clear(),
                _ => {}
            },
            Event::Empty(e) => match e.local_name().as_ref() {
                "numId" if in_ppr => p_num = attr(&e, "val"),
                "ilvl" if in_ppr => p_lvl = attr(&e, "val").and_then(|x| x.parse().ok()),
                "pStyle" if in_ppr => p_style = attr(&e, "val"),
                "tab" => para.push(' '),
                // Gạch nối mềm: giữ lại dạng U+00AD; phông TCVN3 dùng mã này cho chữ "ư".
                "softHyphen" => para.push('\u{ad}'),
                "br" | "cr" => para.push('\n'),
                "sym" if attr(&e, "font").is_some_and(|f| f.eq_ignore_ascii_case("symbol")) => {
                    para.extend(attr(&e, "char").and_then(|m| ky_hieu(&m)));
                }
                _ => {}
            },
            Event::Text(t) if in_t => {
                para.push_str(&t);
            }
            // "&amp;", "&#8211;" trong chữ đến thành sự kiện riêng.
            Event::GeneralRef(r) if in_t => match r.resolve_char_ref() {
                Ok(Some(c)) => para.push(c),
                _ => para.push_str(quick_xml::escape::resolve_predefined_entity(&r).unwrap_or("")),
            },
            Event::End(e) => match e.local_name().as_ref() {
                "t" => in_t = false,
                "pPr" => in_ppr = false,
                "oMath" => trong_math = trong_math.saturating_sub(1),
                "num" | "den" if trong_math > 0 => para.push(')'),
                "p" => {
                    let style_num = p_style.as_ref().and_then(|s| num.styles.get(s).cloned());
                    let (nid, lvl) = match (&p_num, style_num) {
                        (Some(n), _) => (Some(n.clone()), p_lvl.unwrap_or(0)),
                        (None, Some((n, l))) => (Some(n), p_lvl.unwrap_or(l)),
                        _ => (None, 0),
                    };
                    // numId 0 = tắt đánh số.
                    if let Some(n) = nid.filter(|n| n != "0") {
                        // Đoạn trống có đánh số vẫn làm tăng bộ đếm (như Word), nhưng không in ra.
                        let label = num.label(&n, lvl);
                        if let (Some(label), false) = (label, para.trim().is_empty()) {
                            para = format!("{label} {}", para.trim_start());
                        }
                    }
                    let c = clean(&para);
                    if !c.is_empty() {
                        if tbl_depth > 0 {
                            cell.push(c.replace('\n', " "));
                        } else {
                            for line in c.split('\n') {
                                out.push(Block::Para(line.to_string()));
                            }
                        }
                    }
                    para.clear();
                }
                "tc" if tbl_depth == 1 => row.push(cell.join(" ")),
                "tr" if tbl_depth == 1 => {
                    if row.iter().any(|c| !c.is_empty()) {
                        out.push(Block::Row(std::mem::take(&mut row)));
                    }
                }
                "tbl" => tbl_depth = tbl_depth.saturating_sub(1),
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_numbering() {
        let numbering = r#"<w:numbering xmlns:w="x">
          <w:abstractNum w:abstractNumId="1">
            <w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="upperRoman"/><w:lvlText w:val="Chương %1"/></w:lvl>
            <w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlRestart w:val="0"/><w:lvlText w:val="Điều %2."/></w:lvl>
            <w:lvl w:ilvl="2"><w:start w:val="1"/><w:numFmt w:val="lowerLetter"/><w:lvlText w:val="%3)"/></w:lvl>
          </w:abstractNum>
          <w:num w:numId="5"><w:abstractNumId w:val="1"/></w:num>
        </w:numbering>"#;
        let mut n = Numbering::default();
        n.parse_numbering(numbering).unwrap();
        let p = |lvl: u32, t: &str| {
            format!(
                r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="{lvl}"/><w:numId w:val="5"/></w:numPr></w:pPr><w:r><w:t>{t}</w:t></w:r></w:p>"#
            )
        };
        let xml = format!(
            "<w:document xmlns:w=\"x\"><w:body>{}{}{}{}{}{}</w:body></w:document>",
            p(0, ""),
            p(1, "Phạm vi"),
            p(2, "điểm"),
            p(2, "điểm"),
            p(0, "X"),
            p(1, "Hiệu lực")
        );
        let b = parse_with_numbering(&xml, n).unwrap();
        assert_eq!(
            b,
            vec![
                Block::Para("Điều 1. Phạm vi".into()),
                Block::Para("a) điểm".into()),
                Block::Para("b) điểm".into()),
                Block::Para("Chương II X".into()),
                Block::Para("Điều 2. Hiệu lực".into()),
            ]
        );
    }

    #[test]
    fn ky_tu_thoat_trong_chu() {
        let xml = r#"<w:document xmlns:w="x"><w:body><w:p><w:r><w:t>A &amp; B &lt; 5 &#8211; &#x111;ất</w:t></w:r></w:p></w:body></w:document>"#;
        assert_eq!(
            parse_document_xml(xml).unwrap(),
            vec![Block::Para("A & B < 5 – đất".into())]
        );
    }

    #[test]
    fn paragraphs_breaks_and_tables() {
        let xml = r#"<w:document xmlns:w="x"><w:body>
          <w:p><w:r><w:t>CỘNG HÒA</w:t><w:br/><w:t xml:space="preserve">Độc lập  -  Tự do</w:t></w:r></w:p>
          <w:p><w:r><w:t>Điều 1.</w:t><w:tab/><w:t>Phạm vi</w:t></w:r></w:p>
          <w:tbl><w:tr><w:tc><w:p><w:r><w:t>1</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>Ngành A</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
          <w:p><w:r><w:delText>xóa</w:delText><w:instrText>PAGE</w:instrText></w:r></w:p>
        </w:body></w:document>"#;
        let b = parse_document_xml(xml).unwrap();
        assert_eq!(
            b,
            vec![
                Block::Para("CỘNG HÒA".into()),
                Block::Para("Độc lập - Tự do".into()),
                Block::Para("Điều 1. Phạm vi".into()),
                Block::Row(vec!["1".into(), "Ngành A".into()]),
            ]
        );
    }

    #[test]
    fn ky_hieu_va_phan_so() {
        let xml = r#"<w:document xmlns:w="x" xmlns:m="y"><w:body>
          <w:p><w:r><w:t xml:space="preserve">V </w:t></w:r><w:r><w:sym w:font="Symbol" w:char="F0A3"/></w:r><w:r><w:t xml:space="preserve"> 60</w:t></w:r></w:p>
          <w:p><m:oMath><m:r><m:t>L=</m:t></m:r><m:f><m:num><m:r><m:t>VW</m:t></m:r></m:num><m:den><m:r><m:t>155</m:t></m:r></m:den></m:f></m:oMath></w:p>
          <w:p><w:r><w:t>a</w:t><w:sym w:font="Wingdings" w:char="F0A8"/></w:r></w:p>
        </w:body></w:document>"#;
        assert_eq!(
            parse_document_xml(xml).unwrap(),
            vec![
                Block::Para("V ≤ 60".into()),
                Block::Para("L=(VW)/(155)".into()),
                Block::Para("a".into()),
            ]
        );
    }
}
