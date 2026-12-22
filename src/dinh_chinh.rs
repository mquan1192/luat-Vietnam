//! Đính chính thuộc tính nguồn ghi sai (`data/dinh-chinh.tsv`).
//!
//! `raw/**/meta.json` giữ đúng những gì nguồn ghi. Chỗ nguồn gõ nhầm số hiệu hoặc gắn nhầm file thì sửa
//! ở bảng này và áp lúc dựng kho, để lần thu sau không ghi đè mất.

use crate::store::RawMeta;
use anyhow::{bail, Context, Result};
use std::collections::HashMap;
use std::path::Path;

const FILE: &str = "data/dinh-chinh.tsv";

#[derive(Debug, Clone, PartialEq)]
enum Sua {
    /// Số hiệu đúng.
    So(String),
    /// Không đưa văn bản vào kho (nội dung là của văn bản khác đã có).
    Bo,
    /// Bỏ các file có tên chứa chuỗi này.
    BoFile(String),
}

#[derive(Debug, Default)]
pub struct Bang(HashMap<String, Vec<Sua>>);

impl Bang {
    pub fn doc(root: &Path) -> Result<Self> {
        let p = root.join(FILE);
        if !p.exists() {
            return Ok(Self::default());
        }
        let s = std::fs::read_to_string(&p).with_context(|| format!("đọc {}", p.display()))?;
        Self::tu_tsv(&s)
    }

    fn tu_tsv(s: &str) -> Result<Self> {
        let mut b: HashMap<String, Vec<Sua>> = HashMap::new();
        for (i, l) in s.lines().enumerate() {
            if l.trim().is_empty() || l.starts_with('#') {
                continue;
            }
            let c: Vec<&str> = l.split('\t').map(str::trim).collect();
            let sua = match c.as_slice() {
                [_, "so", gt, ly_do] if !gt.is_empty() && !ly_do.is_empty() => {
                    Sua::So((*gt).into())
                }
                [_, "bo", _, ly_do] if !ly_do.is_empty() => Sua::Bo,
                [_, "bo-file", gt, ly_do] if !gt.is_empty() && !ly_do.is_empty() => {
                    Sua::BoFile((*gt).into())
                }
                _ => bail!(
                    "{FILE} dòng {}: cần 4 cột mã, việc (so, bo, bo-file), giá trị, lý do",
                    i + 1
                ),
            };
            b.entry(c[0].to_string()).or_default().push(sua);
        }
        Ok(Self(b))
    }

    /// Sửa danh sách bản gốc trước khi dựng.
    pub fn ap_dung(&self, metas: Vec<RawMeta>) -> Vec<RawMeta> {
        metas
            .into_iter()
            .filter_map(|mut m| {
                for s in self
                    .0
                    .get(&format!("{}-{}", m.source, m.id))
                    .into_iter()
                    .flatten()
                {
                    match s {
                        Sua::Bo => return None,
                        Sua::So(so) => {
                            m.attrs.insert("Số, ký hiệu".into(), so.clone());
                        }
                        Sua::BoFile(t) => m.files.retain(|f| !f.name.contains(t.as_str())),
                    }
                }
                Some(m)
            })
            .collect()
    }

    /// Số hiệu đã đính chính của một văn bản, để sửa cả bản trích sẵn.
    pub fn so(&self, id: &str) -> Option<&str> {
        self.0.get(id)?.iter().find_map(|s| match s {
            Sua::So(so) => Some(so.as_str()),
            _ => None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_bang() {
        let b = Bang::tu_tsv(
            "# ghi chú\nvanban-1\tso\t26/2009/NĐ-CP\tnguồn gõ nhầm năm\ncongbao-2\tbo\t\ttrùng\n",
        )
        .unwrap();
        assert_eq!(b.so("vanban-1"), Some("26/2009/NĐ-CP"));
        assert_eq!(b.so("congbao-2"), None);
        assert!(Bang::tu_tsv("vanban-1\tso\t26/2009/NĐ-CP\n").is_err());
        assert!(Bang::tu_tsv("vanban-1\tla\tx\ty\n").is_err());
    }

    #[test]
    fn bang_that_doc_duoc() {
        assert!(!Bang::doc(Path::new(env!("CARGO_MANIFEST_DIR")))
            .unwrap()
            .0
            .is_empty());
    }
}
