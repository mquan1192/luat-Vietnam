//! Danh sách bản gốc đưa lên Cloudflare R2 (deploy/r2-dong-bo.sh).
//!
//! Để nằm trong gói miễn phí, chỉ lấy bản gốc của luật, bộ luật, hiến pháp, pháp lệnh, văn bản hợp nhất
//! và các văn bản ghi thêm trong `deploy/r2-them.txt`. Văn bản khác dùng liên kết nguồn chính thống.

use anyhow::{Context, Result};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

const CHINH: [&str; 5] = [
    "Luật",
    "Bộ luật",
    "Hiến pháp",
    "Pháp lệnh",
    "Văn bản hợp nhất",
];
const DUOI: [&str; 4] = [".docx", ".doc", ".pdf", ".rtf"];

fn doc_json(p: &Path) -> Result<Value> {
    let b = std::fs::read(p).with_context(|| format!("đọc {}", p.display()))?;
    serde_json::from_slice(&b).with_context(|| format!("đọc {}", p.display()))
}

/// Đường dẫn (tính từ raw/) của các bản gốc có trên máy, và tổng số byte.
pub fn danh_sach(root: &Path) -> Result<(Vec<String>, u64)> {
    let danh_muc = doc_json(&root.join("data/catalog.json"))?;
    let mut ids: BTreeSet<String> = danh_muc["van_ban"]
        .as_array()
        .context("data/catalog.json không có van_ban")?
        .iter()
        .filter(|d| d["loai"].as_str().is_some_and(|l| CHINH.contains(&l)))
        .filter_map(|d| Some(d["id"].as_str()?.replacen('-', "/", 1)))
        .collect();
    let them = root.join("deploy/r2-them.txt");
    if them.exists() {
        ids.extend(
            std::fs::read_to_string(them)?
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .map(str::to_string),
        );
    }
    let (mut ra, mut byte) = (Vec::new(), 0);
    // raw/nhap/ là file tự tải từ trang thương mại, không đưa lên nơi công khai.
    for id in ids.iter().filter(|i| !i.starts_with("nhap/")) {
        let meta = root.join("raw").join(id).join("meta.json");
        if !meta.exists() {
            continue;
        }
        for f in doc_json(&meta)?["files"].as_array().into_iter().flatten() {
            let Some(p) = f["path"].as_str() else {
                continue;
            };
            let thuong = p.to_lowercase();
            let (Some(trong_raw), true) = (
                p.strip_prefix("raw/"),
                DUOI.iter().any(|d| thuong.ends_with(d)),
            ) else {
                continue;
            };
            if let Ok(m) = std::fs::metadata(root.join(p)) {
                byte += m.len();
                ra.push(trong_raw.to_string());
            }
        }
    }
    Ok((ra, byte))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chi_lay_ban_goc_duoc_phep() {
        let d = std::env::temp_dir().join(format!("luat-r2-{}", std::process::id()));
        let ghi = |p: &str, s: &str| {
            let p = d.join(p);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, s).unwrap();
        };
        let meta = |id: &str, ten: &str| {
            ghi(
                &format!("raw/{id}/meta.json"),
                &format!(
                    r#"{{"files":[{{"path":"raw/{id}/{ten}"}},{{"path":"raw/{id}/thieu.pdf"}}]}}"#
                ),
            );
            ghi(&format!("raw/{id}/{ten}"), "1234");
        };
        ghi(
            "data/catalog.json",
            r#"{"van_ban":[{"id":"congbao-1","loai":"Luật"},{"id":"congbao-2","loai":"Thông tư"},
            {"id":"congbao-3","loai":"Thông tư"},{"id":"nhap-4","loai":"Luật"},{"id":"congbao-5","loai":"Luật"}]}"#,
        );
        ghi("deploy/r2-them.txt", "# ghi chú\ncongbao/3\n");
        meta("congbao/1", "a.DOCX");
        meta("congbao/2", "a.docx");
        meta("congbao/3", "a.pdf");
        meta("nhap/4", "a.docx");
        meta("congbao/5", "a.html");
        let (ds, byte) = danh_sach(&d).unwrap();
        std::fs::remove_dir_all(&d).unwrap();
        assert_eq!(ds, ["congbao/1/a.DOCX", "congbao/3/a.pdf"]);
        assert_eq!(byte, 8);
    }
}
