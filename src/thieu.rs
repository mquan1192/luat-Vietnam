//! Tìm văn bản được viện dẫn trong kho nhưng kho chưa có, và lập danh sách
//! link để người dùng tự mở, tự bấm tải (không tự tải từ trang thương mại).

use crate::build::{fmt_num, VanBan};
use crate::congbao::LOAI;
use crate::store::{write_if_changed, Manifest};
use anyhow::{Context, Result};
use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use std::sync::LazyLock;

/// "Nghị định số 43/2014/NĐ-CP", "Luật số 45/2013/QH13", "số 18/VBHN-VPQH"...
static RE_REF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?:(Hiến pháp|Bộ luật|Luật|Pháp lệnh|Lệnh|Nghị quyết liên tịch|Nghị quyết|Nghị định|Quyết định|Chỉ thị|Thông tư liên tịch|Thông tư|Văn bản hợp nhất)\s+(?:[^\s\d]{1,12}\s+){0,6}?)?(?:số\s+)?\b(\d{1,4}/(?:\d{4}/)?[A-ZĐ][A-ZĐ0-9]*(?:-[A-ZĐ0-9]+)+|\d{1,4}/\d{4}/[A-ZĐ]{2,}\d*)\b",
    )
    .unwrap()
});

#[derive(Debug, Clone, Serialize)]
pub struct Thieu {
    pub so_ky_hieu: String,
    /// Loại đoán từ chữ đứng trước hoặc từ ký hiệu.
    pub loai: String,
    /// Số văn bản trong kho có nhắc tới.
    pub so_van_ban_nhac: usize,
    /// Tổng số lần nhắc.
    pub so_lan: usize,
    /// Một chỗ nhắc làm ví dụ: số hiệu văn bản + Điều.
    pub vi_du: String,
    /// Slug loại trên Công báo nếu loại này có trên Công báo mà kho chưa thu thập hết.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cong_bao_loai: Option<String>,
}

pub fn norm(s: &str) -> String {
    crate::build::la_tinh(s.trim())
        .to_uppercase()
        .replace('Ð', "Đ")
}

fn loai_tu_ky_hieu(so: &str) -> &'static str {
    let tail = so.rsplit('/').next().unwrap_or("");
    let head = tail.split('-').next().unwrap_or("");
    if so.contains("VBHN") {
        "Văn bản hợp nhất"
    } else if head.starts_with("QH") {
        "Luật hoặc Nghị quyết Quốc hội"
    } else if head == "NĐ" {
        "Nghị định"
    } else if head.starts_with("TTLT") {
        "Thông tư liên tịch"
    } else if head.starts_with("TT") {
        "Thông tư"
    } else if head.starts_with("QĐ") {
        "Quyết định"
    } else if head.starts_with("NQ") {
        "Nghị quyết"
    } else if head.starts_with("PL") {
        "Pháp lệnh"
    } else if head.starts_with("CT") {
        "Chỉ thị"
    } else {
        "Chưa rõ"
    }
}

fn chuan_loai(w: &str) -> &str {
    match w {
        "Bộ luật" => "Luật",
        x => x,
    }
}

/// Quét các file data/van-ban/*.json.
pub fn quet(data_root: &Path, manifest: &Manifest) -> Result<Vec<Thieu>> {
    let dir = data_root.join("van-ban");
    let mut docs: Vec<VanBan> = Vec::new();
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .with_context(|| format!("đọc {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    names.sort();
    for p in names {
        let vb: VanBan = serde_json::from_slice(&std::fs::read(&p)?)
            .with_context(|| format!("đọc {}", p.display()))?;
        docs.push(vb);
    }
    let mut have: HashSet<String> = docs.iter().map(|d| norm(&d.so_ky_hieu)).collect();
    // Thông tư, Quyết định trong gói goi/ (nếu máy có) cũng tính là đã có.
    if let Some(root) = data_root.parent() {
        let g = root.join(crate::build::GOI_DIR).join("data/catalog.json");
        if let Ok(b) = std::fs::read(&g) {
            let v: serde_json::Value = serde_json::from_slice(&b)?;
            if let Some(a) = v["van_ban"].as_array() {
                have.extend(a.iter().filter_map(|d| d["so_ky_hieu"].as_str().map(norm)));
            }
        }
    }

    struct Acc {
        loai: BTreeMap<String, usize>,
        docs: BTreeSet<String>,
        lan: usize,
        vi_du: String,
    }
    let mut acc: BTreeMap<String, Acc> = BTreeMap::new();
    for d in &docs {
        let me = norm(&d.so_ky_hieu);
        for n in &d.cau_truc {
            let where_ = if n.so.is_empty() {
                d.so_ky_hieu.clone()
            } else {
                format!("{}, {}", d.so_ky_hieu, n.heading())
            };
            for line in std::iter::once(&n.tieu_de).chain(n.noi_dung.iter()) {
                for c in RE_REF.captures_iter(line) {
                    let so = norm(&c[2]);
                    if so == me || have.contains(&so) {
                        continue;
                    }
                    let a = acc.entry(so).or_insert_with(|| Acc {
                        loai: BTreeMap::new(),
                        docs: BTreeSet::new(),
                        lan: 0,
                        vi_du: where_.clone(),
                    });
                    if let Some(w) = c.get(1) {
                        *a.loai
                            .entry(chuan_loai(w.as_str()).to_string())
                            .or_default() += 1;
                    }
                    a.docs.insert(me.clone());
                    a.lan += 1;
                }
            }
        }
    }

    // Loại nào trên Công báo đã thu thập trọn (không lọc).
    let mut xong: HashSet<&str> = HashSet::new();
    for (k, st) in manifest.sources.get("congbao").into_iter().flatten() {
        if st.complete && !k.contains('#') {
            xong.insert(k.as_str());
        }
    }

    let mut out: Vec<Thieu> = acc
        .into_iter()
        .map(|(so, a)| {
            let loai = a
                .loai
                .iter()
                .max_by_key(|(_, n)| **n)
                .map(|(l, _)| l.clone())
                .unwrap_or_else(|| loai_tu_ky_hieu(&so).to_string());
            let cong_bao_loai = LOAI
                .iter()
                .find(|(_, ten)| *ten == loai)
                .filter(|(slug, _)| !xong.contains(slug))
                .map(|(slug, _)| slug.rsplit_once('-').unwrap().0.to_string());
            Thieu {
                so_ky_hieu: so,
                loai,
                so_van_ban_nhac: a.docs.len(),
                so_lan: a.lan,
                vi_du: a.vi_du,
                cong_bao_loai,
            }
        })
        .collect();
    out.sort_by(|a, b| {
        b.so_van_ban_nhac
            .cmp(&a.so_van_ban_nhac)
            .then(b.so_lan.cmp(&a.so_lan))
            .then(a.so_ky_hieu.cmp(&b.so_ky_hieu))
    });
    Ok(out)
}

fn enc(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

/// Link tìm có giới hạn trang (người dùng tự mở trong trình duyệt của mình).
pub fn links(so: &str) -> [(&'static str, String); 3] {
    let g = |site: &str| {
        format!(
            "https://www.google.com/search?q={}",
            enc(&format!("site:{site} \"{so}\""))
        )
    };
    [
        ("Công báo", g("congbao.chinhphu.vn")),
        ("vbpl.vn", g("vbpl.vn")),
        ("thuvienphapluat", g("thuvienphapluat.vn")),
    ]
}

/// Ghi docs/CAN_BO_SUNG.md (bảng có link) và data/can-bo-sung.json.
pub fn ghi(root: &Path, list: &[Thieu], as_of: &str, top: usize) -> Result<()> {
    write_if_changed(
        &root.join("data/can-bo-sung.json"),
        &serde_json::to_vec_pretty(list)?,
    )?;
    let cb: Vec<&Thieu> = list.iter().filter(|t| t.cong_bao_loai.is_some()).collect();
    let mut md = String::new();
    md.push_str("# Văn bản cần bổ sung\n\n");
    md.push_str(&format!(
        "Sinh bởi `luat thieu` từ dữ liệu tổng hợp đến {as_of}. Đây là các số hiệu được văn bản trong kho viện dẫn nhưng kho chưa có: {} số hiệu, trong đó {} thuộc loại có trên Công báo mà kho chưa thu thập (lấy được bằng `luat crawl --loai <loại>`, không cần tải tay).\n\n",
        fmt_num(list.len()),
        fmt_num(cb.len())
    ));
    md.push_str("Cách bổ sung phần còn lại: bấm link theo thứ tự Công báo, vbpl.vn, rồi thuvienphapluat; tải file Word hoặc PDF bằng trình duyệt của anh, lưu vào thư mục `nhap/`, rồi chạy `luat nhap nhap/`. Máy chủ không tự tải từ thuvienphapluat. Link là trang tìm kiếm Google giới hạn theo trang, kết quả có thể trống nếu trang nguồn chưa có văn bản.\n\n");
    md.push_str("Số hiệu do máy nhận dạng từ chữ trong văn bản, có thể lẫn số hiệu sai chính tả trong nguồn.\n\n");
    let mut by_loai: BTreeMap<&str, usize> = BTreeMap::new();
    for t in list {
        *by_loai.entry(t.loai.as_str()).or_default() += 1;
    }
    md.push_str("| Loại | Số hiệu thiếu |\n| --- | ---: |\n");
    let mut v: Vec<_> = by_loai.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    for (l, n) in v {
        md.push_str(&format!("| {l} | {} |\n", fmt_num(n)));
    }
    md.push_str(&format!(
        "\n## {} số hiệu được nhắc nhiều nhất\n\n| Số hiệu | Loại | Văn bản nhắc | Ví dụ chỗ nhắc | Tìm |\n| --- | --- | ---: | --- | --- |\n",
        top.min(list.len())
    ));
    for t in list.iter().take(top) {
        let l = links(&t.so_ky_hieu)
            .iter()
            .map(|(n, u)| format!("[{n}]({u})"))
            .collect::<Vec<_>>()
            .join(", ");
        let tim = match &t.cong_bao_loai {
            Some(s) => format!("`luat crawl --loai {s}`; {l}"),
            None => l,
        };
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            t.so_ky_hieu,
            t.loai,
            t.so_van_ban_nhac,
            t.vi_du.replace('|', "/"),
            tim
        ));
    }
    md.push_str("\nDanh sách đầy đủ: `data/can-bo-sung.json`.\n");
    write_if_changed(&root.join("docs/CAN_BO_SUNG.md"), md.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nhan_dang_so_hieu() {
        let s = "theo Nghị định số 43/2014/NĐ-CP và Luật Đất đai số 45/2013/QH13; Văn bản hợp nhất số 18/VBHN-VPQH";
        let got: Vec<(Option<String>, String)> = RE_REF
            .captures_iter(s)
            .map(|c| (c.get(1).map(|m| m.as_str().to_string()), c[2].to_string()))
            .collect();
        assert_eq!(got[0], (Some("Nghị định".into()), "43/2014/NĐ-CP".into()));
        assert_eq!(got[1], (Some("Luật".into()), "45/2013/QH13".into()));
        assert_eq!(got[2].1, "18/VBHN-VPQH");
        assert_eq!(loai_tu_ky_hieu("1/2020/TT-BTC"), "Thông tư");
        assert!(links("43/2014/NĐ-CP")[2].1.contains("thuvienphapluat.vn"));
    }
}
