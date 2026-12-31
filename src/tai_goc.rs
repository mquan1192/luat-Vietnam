//! Tải lại file gốc cho văn bản đang chờ OCR hoặc chờ chuyển .doc/.rtf.
//!
//! Git không giữ file gốc (chỉ `meta.json` và phần đã trích). Trên máy mới clone, văn bản có
//! ghi chú "chưa nhận dạng chữ" hay "chưa chuyển đổi" không tự hết được vì `luat ocr` và
//! `luat chuyen-doc` chỉ làm trên file có sẵn. Lệnh này tải lại đúng các file đó theo URL trong
//! `meta.json`, đối chiếu sha256, để hai lệnh kia chạy tiếp.

use crate::build::GOI_DIR;
use crate::http::Fetcher;
use crate::store::{sha256_hex, RawMeta, Store};
use anyhow::Result;

#[derive(Debug, Default)]
pub struct Stats {
    /// Số văn bản đã tải đủ file cần.
    pub van_ban: usize,
    pub files: usize,
    /// File ở nguồn khác sha256 đã ghi (nguồn đã thay file).
    pub doi_noi_dung: usize,
    pub errors: Vec<String>,
}

/// Loại file cần tải lại, suy từ ghi chú của bản đã trích.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Can {
    Pdf,
    Word,
    /// Ảnh scan (.tif, .jpg, .png) hoặc trang HTML.
    Khac,
    /// Chưa từng trích được file nào (vd. bản trước đây bị văn bản trùng số che): lấy mọi file.
    MoiFile,
}

/// Ghi chú do `build::extract` viết khi thiếu bước OCR hoặc chuyển đổi.
pub fn can_tai(ghi_chu: &str) -> Option<Can> {
    if ghi_chu.contains("Chưa có file gốc") {
        Some(Can::MoiFile)
    } else if ghi_chu.contains("bản ảnh scan, chưa nhận dạng") {
        Some(Can::Khac)
    } else if ghi_chu.contains("chưa nhận dạng chữ") {
        Some(Can::Pdf)
    } else if ghi_chu.contains("chưa chuyển đổi") {
        Some(Can::Word)
    } else {
        None
    }
}

fn hop_loai(name: &str, can: Can) -> bool {
    let l = name.to_lowercase();
    match can {
        Can::MoiFile => !l.starts_with("noi-dung"),
        Can::Pdf => l.ends_with(".pdf"),
        Can::Word => l.ends_with(".doc") || l.ends_with(".rtf"),
        Can::Khac => {
            crate::ocr::la_anh(&l)
                || ((l.ends_with(".html") || l.ends_with(".htm")) && !l.starts_with("noi-dung"))
        }
    }
}

/// Ghi chú trong bản đã trích (ở gốc repo hoặc trong gói `goi/`).
fn ghi_chu(store: &Store, m: &RawMeta) -> Option<String> {
    let ten = format!("{}-{}.json", m.source, m.id);
    [
        store.root.join("data/van-ban").join(&ten),
        store.root.join(GOI_DIR).join("data/van-ban").join(&ten),
    ]
    .iter()
    .find(|p| p.exists())
    .and_then(|p| std::fs::read(p).ok())
    .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
    .and_then(|v| v["ghi_chu"].as_str().map(String::from))
}

/// Mã văn bản đang có trong danh mục. Bản trùng số hiệu đã bị nguồn ưu tiên hơn thay thế không nằm ở
/// đây, nên không cần tải lại và nhận dạng. None khi chưa có danh mục nào.
fn trong_danh_muc(store: &Store) -> Option<std::collections::HashSet<String>> {
    let mut ids = None;
    for p in ["data/catalog.json", "goi/data/catalog.json"] {
        let Some(v) = std::fs::read(store.root.join(p))
            .ok()
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        else {
            continue;
        };
        ids.get_or_insert_with(std::collections::HashSet::new)
            .extend(
                v["van_ban"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|x| x["id"].as_str().map(String::from)),
            );
    }
    ids
}

/// `chi`: chỉ tải một loại (PDF chờ OCR, hoặc .doc/.rtf chờ chuyển); None = cả hai.
/// `ma`: khác rỗng thì tải mọi file của đúng các văn bản này, không xét ghi chú.
pub fn run(
    f: &mut Fetcher,
    store: &Store,
    chi: Option<Can>,
    ma: &[String],
    limit: Option<usize>,
) -> Result<Stats> {
    let mut st = Stats::default();
    let dang_dung = trong_danh_muc(store);
    for mut m in store.all_raw()? {
        // Điều ước tải lại bằng `luat dieu-uoc --tai`: file có thể nằm trong zip của nguồn.
        if m.source == crate::dieu_uoc::SOURCE {
            continue;
        }
        let id = format!("{}-{}", m.source, m.id);
        let can = if ma.is_empty() {
            if dang_dung.as_ref().is_some_and(|s| !s.contains(&id)) {
                continue;
            }
            ghi_chu(store, &m).as_deref().and_then(can_tai)
        } else {
            ma.contains(&id).then_some(Can::MoiFile)
        };
        let Some(can) = can else {
            continue;
        };
        let nhom = if can == Can::MoiFile { Can::Khac } else { can };
        if chi.is_some_and(|c| c != nhom) {
            continue;
        }
        let want: Vec<usize> = (0..m.files.len())
            .filter(|&i| {
                let x = &m.files[i];
                hop_loai(&x.name, can)
                    && !x.path.as_ref().is_some_and(|p| store.root.join(p).exists())
            })
            .collect();
        if want.is_empty() {
            continue;
        }
        let so = m.attrs.get("Số, ký hiệu").cloned().unwrap_or_default();
        let (mut ok, mut doi_meta) = (true, false);
        if m.source == crate::congbao::SOURCE {
            crate::congbao::dia_chi_moi(f, &mut m);
        }
        for i in want {
            let (name, url) = (m.files[i].name.clone(), m.files[i].url.clone());
            let r = match f.get(&url) {
                Ok(r) => r,
                Err(e) => {
                    ok = false;
                    st.errors
                        .push(format!("{so} ({}-{}) {name}: {e:#}", m.source, m.id));
                    continue;
                }
            };
            let sha = sha256_hex(&r.body);
            let fr = &mut m.files[i];
            if fr.sha256.as_ref().is_some_and(|s| *s != sha) {
                st.doi_noi_dung += 1;
                eprintln!("  ! {so} {name}: file ở nguồn khác bản đã ghi (sha256 đổi)");
            }
            match &fr.path {
                Some(p) => {
                    let dst = store.root.join(p);
                    if let Some(d) = dst.parent() {
                        std::fs::create_dir_all(d)?;
                    }
                    std::fs::write(&dst, &r.body)?;
                }
                None => {
                    fr.path = Some(store.write_raw_file(&m.source, &m.id, &name, &r.body)?);
                    doi_meta = true;
                }
            }
            if fr.sha256.as_deref() != Some(sha.as_str()) {
                fr.sha256 = Some(sha);
                fr.bytes = Some(r.body.len() as u64);
                fr.content_type = Some(r.content_type);
                doi_meta = true;
            }
            st.files += 1;
        }
        if doi_meta {
            store.write_raw_meta(&m)?;
        }
        if ok {
            st.van_ban += 1;
            eprintln!("  + {so} ({}-{})", m.source, m.id);
        }
        if limit.is_some_and(|l| st.van_ban >= l) {
            break;
        }
    }
    Ok(st)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nhan_ghi_chu_can_tai() {
        assert_eq!(
            can_tai("Nguồn chỉ có bản PDF scan, chưa nhận dạng chữ; chạy `luat ocr`."),
            Some(Can::Pdf)
        );
        assert_eq!(
            can_tai("Nguồn chỉ có bản .doc/.rtf, chưa chuyển đổi được; chạy `luat chuyen-doc`."),
            Some(Can::Word)
        );
        assert_eq!(
            can_tai("Nguồn chỉ có bản .doc (Word 97), chưa tải hoặc chưa chuyển đổi."),
            Some(Can::Word)
        );
        assert_eq!(
            can_tai("Nguồn chỉ có bản PDF scan; nội dung nhận dạng chữ bằng OCR."),
            None
        );
        assert_eq!(
            can_tai("Chưa có file gốc để trích toàn văn"),
            Some(Can::MoiFile)
        );
        assert!(hop_loai("a.pdf", Can::MoiFile) && !hop_loai("a.pdf", Can::Khac));
        assert!(hop_loai("a.PDF", Can::Pdf));
        assert!(hop_loai("a.rtf", Can::Word));
        assert!(!hop_loai("a.docx", Can::Word));
    }
}
