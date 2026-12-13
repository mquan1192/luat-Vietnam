//! Nhập văn bản do người dùng tự tải bằng trình duyệt (vd. từ thuvienphapluat),
//! ghi rõ nguồn để web và KB hiển thị khác với nguồn chính thống.

use crate::build::{self, extract, parse_date};
use crate::store::{sha256_hex, FileRef, RawMeta, Store};
use anyhow::{bail, Context, Result};
use chrono::Utc;
use regex::Regex;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::LazyLock;

pub const SOURCE: &str = "nhap";

pub struct NhapOpts {
    /// Tên nguồn hiển thị, vd. "thuvienphapluat.vn (nhập tay)".
    pub nguon: String,
    pub url: Option<String>,
    pub so: Option<String>,
    pub loai: Option<String>,
    pub ngay: Option<String>,
    pub trich_yeu: Option<String>,
    pub co_quan: Option<String>,
}

/// Thuộc tính đoán được từ phần đầu văn bản.
#[derive(Debug, Default, PartialEq)]
pub struct DoanDuoc {
    pub so: Option<String>,
    pub loai: Option<String>,
    pub ngay: Option<String>,
    pub trich_yeu: Option<String>,
    pub co_quan: Option<String>,
}

static RE_SO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|\s)(?:Luật\s+)?[Ss]ố\s*:?\s*(\d{1,4}/[0-9A-ZĐ/\-]+[0-9A-ZĐ])").unwrap()
});
static RE_NGAY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"ngày\s+(\d{1,2})\s+tháng\s+(\d{1,2})\s+năm\s+(\d{4})").unwrap());

const LOAI_HOA: &[(&str, &str)] = &[
    ("HIẾN PHÁP", "Hiến pháp"),
    ("BỘ LUẬT", "Luật"),
    ("LUẬT", "Luật"),
    ("PHÁP LỆNH", "Pháp lệnh"),
    ("NGHỊ QUYẾT LIÊN TỊCH", "Nghị quyết liên tịch"),
    ("NGHỊ QUYẾT", "Nghị quyết"),
    ("NGHỊ ĐỊNH", "Nghị định"),
    ("QUYẾT ĐỊNH", "Quyết định"),
    ("CHỈ THỊ", "Chỉ thị"),
    ("THÔNG TƯ LIÊN TỊCH", "Thông tư liên tịch"),
    ("THÔNG TƯ", "Thông tư"),
    ("LỆNH", "Lệnh"),
];

const CO_QUAN: &[&str] = &[
    "QUỐC HỘI",
    "ỦY BAN THƯỜNG VỤ QUỐC HỘI",
    "CHỦ TỊCH NƯỚC",
    "CHÍNH PHỦ",
    "THỦ TƯỚNG CHÍNH PHỦ",
    "VĂN PHÒNG QUỐC HỘI",
];

/// Dòng tiêu đề / dòng số hiệu: ngắn, không phải câu dài trong lời dẫn.
fn dong_ngan(l: &str) -> bool {
    l.chars().count() <= 80
}

fn trich_yeu_dep(s: &str) -> String {
    // "ĐẤT ĐAI" -> "Đất đai"; giữ nguyên nếu không phải chữ hoa toàn bộ.
    if s.chars().any(|c| c.is_lowercase()) {
        return s.to_string();
    }
    let low = s.to_lowercase();
    let mut c = low.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => low,
    }
}

/// Đoán số hiệu, loại, ngày, trích yếu, cơ quan từ phần đầu và phần ký cuối văn bản.
pub fn doan(lines: &[String]) -> DoanDuoc {
    let mut d = DoanDuoc::default();
    let all: Vec<&str> = lines
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    let head = &all[..all.len().min(40)];
    let tail = &all[all.len().saturating_sub(30)..];
    for (i, l) in head.iter().enumerate() {
        if d.so.is_none() && (dong_ngan(l) || l.contains("số:") || l.contains("Số:")) {
            if let Some(c) = RE_SO.captures(l) {
                d.so = Some(c[1].replace('Ð', "Đ"));
            }
        }
        if d.ngay.is_none() && (dong_ngan(l) || l.starts_with('|')) {
            if let Some(c) = RE_NGAY.captures(l) {
                d.ngay = Some(format!("{:0>2}/{:0>2}/{}", &c[1], &c[2], &c[3]));
            }
        }
        if d.co_quan.is_none() {
            let bare = l.trim_start_matches(['|', ' ']);
            if let Some(cq) = CO_QUAN.iter().find(|cq| bare.starts_with(**cq)) {
                d.co_quan = Some((*cq).to_string());
            }
        }
        if d.loai.is_none() {
            if let Some((_, ten)) = LOAI_HOA.iter().find(|(hoa, _)| *l == *hoa) {
                d.loai = Some((*ten).to_string());
                // Dòng sau tên loại là trích yếu (vd. "ĐẤT ĐAI").
                if let Some(next) = head.get(i + 1) {
                    if dong_ngan(next) && !next.starts_with("Căn cứ") {
                        d.trich_yeu = Some(trich_yeu_dep(next));
                    }
                }
            }
        }
    }
    // Văn bản hợp nhất ghi số và ngày ở khối ký cuối văn bản.
    for l in tail
        .iter()
        .filter(|l| dong_ngan(l) || l.contains("Số:") || l.contains("thông qua ngày"))
    {
        if d.ngay.is_none() && l.contains("thông qua ngày") {
            if let Some(c) = RE_NGAY.captures(l) {
                d.ngay = Some(format!("{:0>2}/{:0>2}/{}", &c[1], &c[2], &c[3]));
            }
        }
        if let Some(c) = RE_SO.captures(l) {
            if c[1].contains("VBHN") {
                d.so = Some(c[1].replace('Ð', "Đ"));
                let goc = d.loai.replace("Văn bản hợp nhất".into());
                d.co_quan = None;
                d.ngay = None;
                if let Some(t) = d.trich_yeu.take() {
                    d.trich_yeu = Some(match goc.as_deref() {
                        Some(g) if g != "Văn bản hợp nhất" => format!("hợp nhất {g} {t}"),
                        _ => format!("hợp nhất {t}"),
                    });
                }
            }
        }
        if d.loai.as_deref() == Some("Văn bản hợp nhất") && d.ngay.is_none() {
            if let Some(c) = RE_NGAY.captures(l) {
                d.ngay = Some(format!("{:0>2}/{:0>2}/{}", &c[1], &c[2], &c[3]));
            }
        }
    }
    d
}

/// Mã văn bản trong data/catalog.json có cùng số hiệu (so không phân biệt hoa thường).
fn da_co(store: &Store, so: &str) -> Result<Option<String>> {
    let p = store.root.join("data/catalog.json");
    if !p.exists() {
        return Ok(None);
    }
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&p)?)?;
    let key = crate::thieu::norm(so);
    Ok(v["van_ban"].as_array().and_then(|a| {
        a.iter()
            .find(|d| d["so_ky_hieu"].as_str().map(crate::thieu::norm) == Some(key.clone()))
            .and_then(|d| d["id"].as_str().map(String::from))
    }))
}

/// Nhập một file .docx / .doc / .pdf vào raw/nhap/<mã>/ và trả về mã văn bản.
pub fn nhap_file(store: &Store, path: &Path, o: &NhapOpts) -> Result<String> {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .context("tên file không hợp lệ")?
        .to_string();
    let lower = name.to_lowercase();
    if ![".docx", ".doc", ".pdf"].iter().any(|e| lower.ends_with(e)) {
        bail!("{name}: chỉ nhận .docx, .doc, .pdf");
    }
    let body = std::fs::read(path).with_context(|| format!("đọc {}", path.display()))?;
    let sha = sha256_hex(&body);
    let id = sha[..12].to_string();
    let rel = store.write_raw_file(SOURCE, &id, &name, &body)?;
    let mut m = RawMeta {
        source: SOURCE.into(),
        id: id.clone(),
        url: o.url.clone().unwrap_or_default(),
        fetched_at: Utc::now(),
        page_sha256: String::new(),
        attrs: BTreeMap::new(),
        cong_bao_url: None,
        cong_bao_title: None,
        files: vec![FileRef {
            name: name.clone(),
            url: o.url.clone().unwrap_or_default(),
            path: Some(rel),
            sha256: Some(sha),
            bytes: Some(body.len() as u64),
            content_type: None,
        }],
    };
    if lower.ends_with(".doc") {
        build::convert_docs(store).context("chuyển .doc cần LibreOffice (soffice)")?;
    }
    let (nodes, _) = extract(store, &m)?;
    let lines: Vec<String> = nodes
        .iter()
        .flat_map(|n| std::iter::once(n.tieu_de.clone()).chain(n.noi_dung.iter().cloned()))
        .collect();
    let d = doan(&lines);
    let pick = |flag: &Option<String>, guess: Option<String>| flag.clone().or(guess);
    let so = pick(&o.so, d.so);
    let Some(so) = so else {
        let dir = store.raw_dir(SOURCE, &id);
        let _ = std::fs::remove_dir_all(&dir);
        bail!("{name}: không nhận ra số hiệu. Chạy lại với --so \"<số hiệu>\"");
    };
    // Đã có từ nguồn chính thống (hoặc đã nhập) thì không nhập trùng.
    if let Some(cu) = da_co(store, &so)? {
        let dir = store.raw_dir(SOURCE, &id);
        let _ = std::fs::remove_dir_all(&dir);
        bail!("{name}: {so} đã có trong kho ({cu}), bỏ qua");
    }
    let ngay = pick(&o.ngay, d.ngay);
    if let Some(n) = &ngay {
        if parse_date(n).is_none() {
            bail!("{name}: ngày '{n}' phải có dạng dd/mm/yyyy");
        }
    }
    let mut put = |k: &str, v: Option<String>| {
        if let Some(v) = v.filter(|v| !v.trim().is_empty()) {
            m.attrs.insert(k.into(), v);
        }
    };
    put("Số, ký hiệu", Some(so));
    put("Loại văn bản", pick(&o.loai, d.loai));
    put("Ngày ban hành", ngay);
    put("Trích yếu", pick(&o.trich_yeu, d.trich_yeu));
    put("Cơ quan ban hành", pick(&o.co_quan, d.co_quan));
    put("Nguồn", Some(o.nguon.clone()));
    store.write_raw_meta(&m)?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doan_phan_dau() {
        let l: Vec<String> = [
            "QUỐC HỘI",
            "CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM",
            "Luật số: 35/2018/QH14",
            "Hà Nội, ngày 20 tháng 11 năm 2018",
            "LUẬT",
            "SỬA ĐỔI, BỔ SUNG MỘT SỐ ĐIỀU CỦA 37 LUẬT CÓ LIÊN QUAN ĐẾN QUY HOẠCH",
            "Căn cứ Hiến pháp nước Cộng hòa xã hội chủ nghĩa Việt Nam;",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let d = doan(&l);
        assert_eq!(d.so.as_deref(), Some("35/2018/QH14"));
        assert_eq!(d.ngay.as_deref(), Some("20/11/2018"));
        assert_eq!(d.loai.as_deref(), Some("Luật"));
        assert_eq!(d.co_quan.as_deref(), Some("QUỐC HỘI"));
        assert!(d.trich_yeu.unwrap().starts_with("Sửa đổi"));
    }
}
