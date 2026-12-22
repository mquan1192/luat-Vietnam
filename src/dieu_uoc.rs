//! Danh mục điều ước quốc tế từ Cơ sở dữ liệu Điều ước quốc tế, Bộ Ngoại giao
//! (treaty.mofa.gov.vn). Kho giữ thuộc tính và liên kết, không tải file. Dữ liệu ở
//! `data/dieu-uoc.json`, trang KB ở `kb/luat/dieu-uoc/`.

use crate::http::Fetcher;
use crate::store::{write_if_changed, Manifest, Store};
use anyhow::{bail, Result};
use regex::Regex;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::LazyLock;

const BASE: &str = "https://treaty.mofa.gov.vn";
pub const FILE: &str = "data/dieu-uoc.json";
pub const KB_DIR: &str = "kb/luat/dieu-uoc";
/// (khóa, đường dẫn trên nguồn, tên hiển thị)
const NHOM: [(&str, &str, &str); 2] = [
    ("da_phuong", "dieu-uoc-da-phuong", "Điều ước đa phương"),
    (
        "song_phuong",
        "dieu-uoc-song-phuong",
        "Điều ước song phương",
    ),
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TepTin {
    pub ten: String,
    pub url: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DieuUoc {
    pub ma: String,
    pub nhom: String,
    pub ten: String,
    /// yyyy-mm-dd, rỗng nếu nguồn không ghi.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ngay_ky: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ngay_hieu_luc: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub danh_nghia: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tinh_trang: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub co_quan: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ben_ky: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<TepTin>,
}

fn gon(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn ngay_iso(s: &str) -> String {
    let p: Vec<&str> = s.trim().split('/').collect();
    match p[..] {
        [d, m, y] if y.len() == 4 => format!("{y}-{m:0>2}-{d:0>2}"),
        _ => String::new(),
    }
}

/// Một trang danh sách; mỗi điều ước mở đầu bằng "Mã hồ sơ: ..." và kết thúc ở đường kẻ `<hr>`.
pub fn parse_list(html: &str, nhom: &str) -> Vec<DieuUoc> {
    static MA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?s)Mã hồ sơ:\s*<a href="([^"]+)"[^>]*>\s*([^<]+?)\s*</a>"#).unwrap()
    });
    let html = crate::build::nfc(html);
    // Nguồn viết chữ có dấu dạng &#xNN; ở vài chỗ: giải mã nhãn trước khi tìm.
    let html = giai_ma(&html);
    let vt: Vec<_> = MA.captures_iter(&html).collect();
    let mut out = Vec::new();
    for (i, c) in vt.iter().enumerate() {
        let tu = c.get(0).unwrap().end();
        let den = vt
            .get(i + 1)
            .map_or(html.len(), |n| n.get(0).unwrap().start());
        let khuc = Html::parse_fragment(&html[tu..den]);
        let sel = |s: &str| Selector::parse(s).unwrap();
        let ten = khuc
            .select(&sel("p.lead"))
            .next()
            .map(|e| gon(&e.text().collect::<String>()))
            .unwrap_or_default();
        if ten.is_empty() {
            continue;
        }
        let mut d = DieuUoc {
            ma: c[2].to_string(),
            nhom: nhom.into(),
            ten,
            url: format!("{BASE}{}", &c[1]),
            ..Default::default()
        };
        let nhan = sel("span.fst-italic");
        let tri = sel("span.fw-bold");
        for o in khuc.select(&sel("div.row > div")) {
            let Some(n) = o.select(&nhan).next() else {
                continue;
            };
            let n = gon(&n.text().collect::<String>());
            let v = o
                .select(&tri)
                .next()
                .map(|e| gon(&e.text().collect::<String>()))
                .unwrap_or_default();
            match n.trim_end_matches(':') {
                "Ngày ký" => d.ngay_ky = ngay_iso(&v),
                "Ngày hiệu lực" => d.ngay_hieu_luc = ngay_iso(&v),
                "Danh nghĩa" => d.danh_nghia = v,
                "Tình trạng hiệu lực" => d.tinh_trang = v,
                "Cơ quan đề xuất" => d.co_quan = v,
                "Bên ký" | "Nước ký" | "Đối tác" | "Bên ký kết" => d.ben_ky = v,
                "Văn bản điều ước" => {
                    d.files = o
                        .select(&sel("a[href]"))
                        .map(|a| TepTin {
                            ten: gon(&a.text().collect::<String>()),
                            url: a.value().attr("href").unwrap_or("").to_string(),
                        })
                        .collect()
                }
                _ => {}
            }
        }
        out.push(d);
    }
    out
}

/// Đổi `&#xNN;`, `&#NN;` thành chữ (trừ các ký tự có nghĩa trong HTML).
fn giai_ma(s: &str) -> String {
    static RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"&#(?:x([0-9A-Fa-f]+)|(\d+));").unwrap());
    RE.replace_all(s, |c: &regex::Captures| {
        let n = c
            .get(1)
            .and_then(|h| u32::from_str_radix(h.as_str(), 16).ok())
            .or_else(|| c.get(2).and_then(|d| d.as_str().parse().ok()));
        match n.and_then(char::from_u32) {
            Some(ch) if !matches!(ch, '<' | '>' | '&' | '"' | '\'') => ch.to_string(),
            _ => c[0].to_string(),
        }
    })
    .into_owned()
}

fn trang_cuoi(html: &str) -> u32 {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[?&;]page=(\d+)").unwrap());
    RE.captures_iter(html)
        .filter_map(|c| c[1].parse().ok())
        .max()
        .unwrap_or(0)
}

pub fn doc(root: &std::path::Path) -> Vec<DieuUoc> {
    std::fs::read(root.join(FILE))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub struct Stats {
    pub tong: usize,
    pub moi: usize,
    pub doi: usize,
}

/// Đọc hết danh sách (khoảng 200 trang). Chỉ ghi khi đọc trọn cả hai nhóm.
pub fn thu(f: &mut Fetcher, store: &Store, manifest: &mut Manifest) -> Result<Stats> {
    let cu: BTreeMap<String, DieuUoc> = doc(&store.root)
        .into_iter()
        .map(|d| (d.ma.clone(), d))
        .collect();
    let mut gop: BTreeMap<String, DieuUoc> = BTreeMap::new();
    for (nhom, duong, ten) in NHOM {
        let url = format!("{BASE}/vi-vn/dieu-uoc/{duong}/");
        let mut html = f.get_text(&url)?;
        let cuoi = trang_cuoi(&html);
        eprintln!("{ten}: {} trang", cuoi + 1);
        for trang in 0..=cuoi {
            if trang > 0 {
                html = f.get_text(&format!("{url}?page={trang}"))?;
            }
            let ds = parse_list(&html, nhom);
            if ds.is_empty() {
                bail!("{ten} trang {trang}: không đọc được dòng nào (trang nguồn đổi cấu trúc?)");
            }
            gop.extend(ds.into_iter().map(|d| (d.ma.clone(), d)));
        }
    }
    // Danh sách ngắn đi nhiều là dấu hiệu đọc hụt, không phải nguồn xóa hàng loạt.
    if gop.len() * 10 < cu.len() * 9 {
        bail!(
            "chỉ đọc được {} điều ước, lần trước {}: giữ dữ liệu cũ",
            gop.len(),
            cu.len()
        );
    }
    let st = Stats {
        tong: gop.len(),
        moi: gop.keys().filter(|k| !cu.contains_key(*k)).count(),
        doi: gop
            .iter()
            .filter(|(k, v)| cu.get(*k).is_some_and(|c| c != *v))
            .count(),
    };
    let mut ds: Vec<DieuUoc> = gop.into_values().collect();
    ds.sort_by(|a, b| b.ngay_ky.cmp(&a.ngay_ky).then(a.ma.cmp(&b.ma)));
    let dong: Vec<String> = ds
        .iter()
        .map(serde_json::to_string)
        .collect::<Result<_, _>>()?;
    write_if_changed(
        &store.root.join(FILE),
        format!("[\n{}\n]\n", dong.join(",\n")).as_bytes(),
    )?;
    ghi_kb(store, &ds)?;
    // Đọc lại ngay trước khi ghi: lệnh thu khác có thể vừa ghi manifest.
    *manifest = store.load_manifest()?;
    let e = manifest
        .sources
        .entry("dieu-uoc".into())
        .or_default()
        .entry("danh-muc".into())
        .or_default();
    e.ten = "Điều ước quốc tế".into();
    e.last_run = Some(chrono::Utc::now());
    e.complete = true;
    store.save_manifest(manifest)?;
    Ok(st)
}

fn vn(ngay: &str) -> String {
    match ngay.split('-').collect::<Vec<_>>()[..] {
        [y, m, d] => format!("{d}/{m}/{y}"),
        _ => "không ghi".into(),
    }
}

/// Một trang KB cho mỗi nhóm và thập niên ký, cùng một trang mục lục.
fn ghi_kb(store: &Store, ds: &[DieuUoc]) -> Result<()> {
    let mut nhom: BTreeMap<(&str, String), Vec<&DieuUoc>> = BTreeMap::new();
    for d in ds {
        let tn = d
            .ngay_ky
            .get(..3)
            .map(|x| format!("{x}0"))
            .unwrap_or_else(|| "khong-ro".into());
        nhom.entry((d.nhom.as_str(), tn)).or_default().push(d);
    }
    let mut muc = String::from("# Điều ước quốc tế Việt Nam ký kết, gia nhập\n\n");
    let _ = writeln!(
        muc,
        "Danh mục {} điều ước lấy từ Cơ sở dữ liệu Điều ước quốc tế, Bộ Ngoại giao (<{BASE}>). Kho giữ thuộc tính và liên kết; toàn văn đọc tại nguồn. Sinh bởi `luat dieu-uoc`, không sửa tay.\n\n| Nhóm | Giai đoạn ký | Số điều ước | Trang |\n|---|---|---|---|",
        crate::build::fmt_num(ds.len())
    );
    for ((n, tn), v) in &nhom {
        let ten = NHOM.iter().find(|x| x.0 == *n).map_or(*n, |x| x.2);
        let giai_doan = tn
            .parse::<u32>()
            .map(|y| format!("{y}–{}", y + 9))
            .unwrap_or_else(|_| "không rõ ngày ký".into());
        let file = format!("{}-{tn}.md", n.replace('_', "-"));
        let _ = writeln!(
            muc,
            "| {ten} | {giai_doan} | {} | [{file}]({file}) |",
            v.len()
        );
        let mut s = format!("# {ten} ký {giai_doan}\n\n");
        for d in v {
            let _ = writeln!(s, "## {}\n", d.ten);
            let _ = writeln!(
                s,
                "- Mã hồ sơ [{}]({}); ký {}; hiệu lực {}; tình trạng: {}.",
                d.ma,
                d.url,
                vn(&d.ngay_ky),
                vn(&d.ngay_hieu_luc),
                if d.tinh_trang.is_empty() {
                    "không ghi"
                } else {
                    &d.tinh_trang
                }
            );
            let them: Vec<String> = [
                ("Bên ký", &d.ben_ky),
                ("Danh nghĩa", &d.danh_nghia),
                ("Cơ quan đề xuất", &d.co_quan),
            ]
            .iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(k, v)| format!("{k}: {v}"))
            .collect();
            if !them.is_empty() {
                let _ = writeln!(s, "- {}.", them.join("; "));
            }
            if !d.files.is_empty() {
                let f: Vec<String> = d
                    .files
                    .iter()
                    .map(|f| format!("[{}]({})", f.ten.replace(['[', ']'], ""), f.url))
                    .collect();
                let _ = writeln!(s, "- Văn bản: {}.", f.join(", "));
            }
            s.push('\n');
        }
        write_if_changed(&store.root.join(KB_DIR).join(&file), s.as_bytes())?;
    }
    write_if_changed(&store.root.join(KB_DIR).join("INDEX.md"), muc.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_danh_sach() {
        let h = r##"<p class="fw-bold">M&#xE3; h&#x1ED3; s&#x1A1;: <a href="/vi-vn/dieu-uoc/dieu-uoc-da-phuong/NB1013/x">NB1013</a></p>
<p class="lead"> Hiệp định Cà phê quốc tế năm 2022 (gia nhập) </p><div class="row fs-6"><div class="col-md-4"><span class="fst-italic">Ngày ký:</span><span class="fw-bold">09/04/2025</span></div>
<div class="col-md-4"><span class="fst-italic">Ngày hiệu lực:</span><span class="fw-bold"></span></div>
<div class="col-md-4"><span class="fst-italic">Tình trạng hiệu lực:</span><span class="fw-bold"> Chưa hiệu lực </span></div>
<div class="col-md-8"><span class="fst-italic">Văn bản điều ước:</span><a href="https://treaty.mofa.gov.vn/content/api/files/attachment/1">NB1013</a></div></div><hr/>
<a href="?page=35">36</a>"##;
        let v = parse_list(h, "da_phuong");
        assert_eq!(v.len(), 1);
        let d = &v[0];
        assert_eq!(d.ma, "NB1013");
        assert_eq!(d.ten, "Hiệp định Cà phê quốc tế năm 2022 (gia nhập)");
        assert_eq!(d.ngay_ky, "2025-04-09");
        assert_eq!(d.ngay_hieu_luc, "");
        assert_eq!(d.tinh_trang, "Chưa hiệu lực");
        assert_eq!(d.files.len(), 1);
        assert_eq!(trang_cuoi(h), 35);
    }
}
