//! Bố cục lưu trữ trong repo:
//! - `raw/<nguồn>/<mã>/`     bản gốc tải về (docx/pdf) + `meta.json` (url, fetched_at, sha256)
//! - `data/van-ban/*.json`   dữ liệu đã tách cấu trúc (máy đọc, dùng cho web sau này)
//! - `data/manifest.json`    ngày tổng hợp, trạng thái từng nguồn / loại
//! - `kb/`                   trang Markdown cho bộ KB

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn sha256_hex(b: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(b);
    h.finalize().iter().map(|x| format!("{x:02x}")).collect()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FileRef {
    pub name: String,
    pub url: String,
    /// Đường dẫn trong repo (tương đối). Không có = chưa tải (vd. PDF khi không bật --pdf).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawMeta {
    pub source: String,
    pub id: String,
    pub url: String,
    pub fetched_at: DateTime<Utc>,
    pub page_sha256: String,
    pub attrs: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cong_bao_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cong_bao_title: Option<String>,
    pub files: Vec<FileRef>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LoaiState {
    pub ten: String,
    /// Lần gần nhất đã đi hết phần văn bản mới của loại này (dữ liệu đầy đủ tới thời điểm đó).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked_at: Option<DateTime<Utc>>,
    /// Lần chạy gần nhất (có thể dừng sớm vì --limit / --max-pages / lỗi).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_run: Option<DateTime<Utc>>,
    #[serde(default)]
    pub complete: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Manifest {
    #[serde(default)]
    pub sources: BTreeMap<String, BTreeMap<String, LoaiState>>,
}

pub struct Store {
    pub root: PathBuf,
}

/// Tên file an toàn: bỏ ký tự đường dẫn.
pub fn safe_name(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}

impl Store {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Store { root: root.into() }
    }
    pub fn raw_dir(&self, source: &str, id: &str) -> PathBuf {
        self.root.join("raw").join(source).join(safe_name(id))
    }
    pub fn has_raw(&self, source: &str, id: &str) -> bool {
        self.raw_dir(source, id).join("meta.json").exists()
    }
    /// Ghi file gốc, trả về đường dẫn tương đối trong repo.
    pub fn write_raw_file(
        &self,
        source: &str,
        id: &str,
        name: &str,
        body: &[u8],
    ) -> Result<String> {
        let dir = self.raw_dir(source, id);
        fs::create_dir_all(&dir)?;
        let p = dir.join(safe_name(name));
        fs::write(&p, body).with_context(|| format!("ghi {}", p.display()))?;
        Ok(self.rel(&p))
    }
    /// meta.json ghi sau cùng: có meta.json nghĩa là văn bản đã tải trọn.
    pub fn write_raw_meta(&self, m: &RawMeta) -> Result<()> {
        let dir = self.raw_dir(&m.source, &m.id);
        fs::create_dir_all(&dir)?;
        write_json(&dir.join("meta.json"), m)
    }
    pub fn rel(&self, p: &Path) -> String {
        p.strip_prefix(&self.root)
            .unwrap_or(p)
            .to_string_lossy()
            .replace('\\', "/")
    }
    pub fn all_raw(&self) -> Result<Vec<RawMeta>> {
        let mut out = Vec::new();
        let raw = self.root.join("raw");
        if !raw.exists() {
            return Ok(out);
        }
        for src in sorted_dirs(&raw)? {
            for doc in sorted_dirs(&src)? {
                let mp = doc.join("meta.json");
                if mp.exists() {
                    let m: RawMeta = serde_json::from_slice(&fs::read(&mp)?)
                        .with_context(|| format!("đọc {}", mp.display()))?;
                    out.push(m);
                }
            }
        }
        Ok(out)
    }
    pub fn manifest_path(&self) -> PathBuf {
        self.root.join("data").join("manifest.json")
    }
    pub fn load_manifest(&self) -> Result<Manifest> {
        let p = self.manifest_path();
        if !p.exists() {
            return Ok(Manifest::default());
        }
        Ok(serde_json::from_slice(&fs::read(&p)?)?)
    }
    pub fn save_manifest(&self, m: &Manifest) -> Result<()> {
        write_json(&self.manifest_path(), m)
    }
}

fn sorted_dirs(p: &Path) -> Result<Vec<PathBuf>> {
    let mut v: Vec<PathBuf> = fs::read_dir(p)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    v.sort();
    Ok(v)
}

pub fn write_json<T: Serialize>(p: &Path, v: &T) -> Result<()> {
    if let Some(d) = p.parent() {
        fs::create_dir_all(d)?;
    }
    let mut s = serde_json::to_string_pretty(v)?;
    s.push('\n');
    write_if_changed(p, s.as_bytes())
}

/// Chỉ ghi khi nội dung đổi, để git diff gọn và lần build lại không làm đổi gì.
pub fn write_if_changed(p: &Path, body: &[u8]) -> Result<()> {
    if fs::read(p).map(|old| old == body).unwrap_or(false) {
        return Ok(());
    }
    if let Some(d) = p.parent() {
        fs::create_dir_all(d)?;
    }
    fs::write(p, body).with_context(|| format!("ghi {}", p.display()))
}
