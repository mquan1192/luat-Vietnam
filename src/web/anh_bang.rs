//! Ảnh trang gốc của các bảng trong bản scan (`data/anh-bang`, do `tools/anh_bang.py` cắt). Máy nhận
//! dạng chữ đọc bảng scan hay sai số, nên trang văn bản hiện ảnh và không dựng bảng từ chữ OCR.

use std::collections::HashMap;
use std::fmt::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

use super::html::esc;
use super::App;
use crate::build::VanBan;

pub const FILE: &str = "data/anh-bang.json";
/// Ô chữ dài từ chừng này từ là câu văn, không phải ô của bảng.
const TU_CAU_VAN: usize = 5;

#[derive(Deserialize)]
pub struct Trang {
    /// Vị trí file trong `nguon.files` của văn bản.
    file: usize,
    trang: usize,
    tep: String,
    rong: u32,
    cao: u32,
}

pub type Bo = HashMap<String, Vec<Trang>>;

pub fn nap(root: &Path) -> Result<Bo> {
    let p = root.join(FILE);
    let b = std::fs::read(&p).with_context(|| format!("đọc {}", p.display()))?;
    Ok(serde_json::from_slice(&b)?)
}

/// Đường dẫn file ảnh; chỉ nhận tên có trong danh sách nên không đọc được file ngoài thư mục ảnh.
pub fn tep(app: &App, id: &str, ten: &str) -> Option<PathBuf> {
    let t = app.anh_bang.get(id)?.iter().find(|t| t.tep == ten)?;
    Some(app.data_root.join("data/anh-bang").join(id).join(&t.tep))
}

pub fn la_ocr(d: &VanBan) -> bool {
    d.ghi_chu.as_deref().is_some_and(|g| g.contains("OCR"))
}

/// Câu dẫn trong cảnh báo đầu trang; trống khi văn bản không có ảnh bảng.
pub fn dan(app: &App, d: &VanBan) -> String {
    match app.anh_bang.get(&d.id) {
        Some(v) => format!(
            r##" <a href="#anh-bang">Xem ảnh gốc {} trang có bảng</a>."##,
            v.len()
        ),
        None => String::new(),
    }
}

/// Mục cuối văn bản: ảnh các trang có bảng, kèm liên kết mở đúng trang của file gốc.
pub fn muc(app: &App, d: &VanBan) -> String {
    let Some(v) = app.anh_bang.get(&d.id) else {
        return String::new();
    };
    let mut s = format!(
        r#"<section class="ab" id="anh-bang"><h2>Ảnh trang gốc có bảng</h2><p>Bảng trong bản scan bị máy đọc sai số và vỡ cột. {} trang dưới đây là ảnh chụp từ file gốc; bấm vào ảnh để xem to.</p><div class="ab-l">"#,
        v.len()
    );
    let nhieu = v.iter().any(|t| t.file != v[0].file);
    for t in v {
        let u = format!("{}/anh-bang/{}/{}", app.base, esc(&d.id), esc(&t.tep));
        let ten = if nhieu {
            format!("File {}, trang {}", t.file + 1, t.trang)
        } else {
            format!("Trang {}", t.trang)
        };
        let _ = write!(
            s,
            r#"<figure{}><a href="{u}"><img src="{u}" alt="{ten} của bản gốc, có bảng" width="{}" height="{}" loading="lazy" decoding="async"></a><figcaption>{ten}{}</figcaption></figure>"#,
            if t.rong > t.cao {
                r#" class="ab-n""#
            } else {
                ""
            },
            t.rong,
            t.cao,
            match d.nguon.files.get(t.file) {
                Some(f) if f.url.starts_with("https://") => format!(
                    r#", <a href="{}#page={}" rel="noopener" target="_blank">mở file gốc</a>"#,
                    esc(&f.url),
                    t.trang
                ),
                _ => String::new(),
            }
        );
    }
    s.push_str("</div></section>");
    s
}

/// Các ô của một dòng OCR có nét kẻ đọc thành "|"; None khi là dòng chữ thường.
pub fn o_vo(line: &str) -> Option<Vec<&str>> {
    let n = line.matches('|').count();
    (n >= 3 || (n > 0 && line.trim_start().starts_with('|'))).then(|| {
        line.split('|')
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .collect()
    })
}

/// Các dòng "| a | b |" của văn bản OCR. Vệt mép giấy cũng bị đọc thành "|", nên văn bản không có
/// trang bảng, dòng ít ô hoặc ô dài thành câu thì trả về từng đoạn; còn lại là bảng vỡ, để trong khối thu gọn kèm lối tới ảnh gốc.
pub fn doan(app: &App, d: &VanBan, b: &[Vec<&str>]) -> (Vec<String>, String) {
    let o: Vec<&str> = b
        .iter()
        .flatten()
        .copied()
        .filter(|c| c.chars().filter(|x| x.is_alphanumeric()).count() > 1)
        .collect();
    let dai = o
        .iter()
        .filter(|c| c.split_whitespace().count() >= TU_CAU_VAN)
        .map(|c| c.len())
        .sum::<usize>();
    let tong = o.iter().map(|c| c.len()).sum::<usize>();
    let co_anh = app.anh_bang.contains_key(&d.id);
    let nhieu_o = b.iter().any(|v| v.len() >= 3);
    if !co_anh || !nhieu_o || dai * 10 >= tong * 7 {
        return (o.iter().map(|c| c.to_string()).collect(), String::new());
    }
    let mut s = String::from(
        r##"<details class="ab-v"><summary>Chữ máy đọc từ một bảng, có thể sai số; <a href="#anh-bang">xem ảnh gốc</a></summary>"##,
    );
    for v in b {
        let _ = write!(s, "<p>{}</p>", esc(&v.join("  ")));
    }
    s.push_str("</details>");
    (vec![], s)
}
