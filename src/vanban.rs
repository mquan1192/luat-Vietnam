//! Bộ đọc Hệ thống văn bản Chính phủ (vanban.chinhphu.vn), nguồn chính thống bổ sung
//! cho Công báo. Trang dùng ASP.NET: lọc theo cơ quan và năm bằng POST kèm __VIEWSTATE,
//! sang trang bằng __doPostBack. File đính kèm thường là PDF scan (cần `luat ocr`).

use crate::http::Fetcher;
use crate::store::{sha256_hex, FileRef, LoaiState, Manifest, RawMeta, Store};
use anyhow::{Context, Result};
use chrono::{Datelike, Utc};
use scraper::{Html, Selector};
use std::collections::{BTreeMap, HashSet};

pub const SOURCE: &str = "vanban";
pub const TEN_NGUON: &str = "Hệ thống văn bản Chính phủ (vanban.chinhphu.vn)";
const BASE: &str = "https://vanban.chinhphu.vn";
const LIST: &str = "https://vanban.chinhphu.vn/he-thong-van-ban?classid=1&mode=1";
const CTRL: &str = "ctrl_191017_163";

/// Cơ quan ban hành: (khóa dòng lệnh, mã trên trang, tên).
pub const CO_QUAN: &[(&str, &str, &str)] = &[
    ("quoc-hoi", "1", "Quốc hội"),
    ("ubtvqh", "163", "Ủy ban Thường vụ Quốc hội"),
    ("chu-tich-nuoc", "169", "Chủ tịch nước"),
    ("chinh-phu", "2", "Chính phủ"),
    ("hoi-dong-chinh-phu", "168", "Hội đồng Chính phủ"),
    ("thu-tuong", "3", "Thủ tướng Chính phủ"),
    // Mọi cơ quan trung ương (bộ, ngành): tên cơ quan lấy ở trang chi tiết.
    (MOI_CO_QUAN, "0", ""),
];

/// Khóa `--co-quan` để đọc danh sách của mọi cơ quan trong năm.
pub const MOI_CO_QUAN: &str = "moi-co-quan";

/// Văn bản của địa phương (UBND, HĐND): kho chỉ thu văn bản trung ương.
fn la_dia_phuong(so: &str) -> bool {
    let s = so.to_uppercase();
    s.contains("UBND") || s.contains("HĐND")
}

/// Loại văn bản lọc theo đầu trích yếu: (khóa dòng lệnh, các tiền tố viết thường).
pub const LOAI: &[(&str, &[&str])] = &[
    ("luat", &["luật", "bộ luật", "hiến pháp"]),
    ("nghi-dinh", &["nghị định"]),
    ("nghi-quyet", &["nghị quyết"]),
    ("quyet-dinh", &["quyết định"]),
    ("chi-thi", &["chỉ thị"]),
];

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub so: String,
    pub docid: String,
    pub ngay: String,
    pub trich_yeu: String,
    pub files: Vec<String>,
}

fn sel(s: &str) -> Selector {
    Selector::parse(s).unwrap()
}

fn text(e: scraper::ElementRef) -> String {
    e.text()
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Các ô <input type="hidden"> của form (viewstate...).
pub fn hidden_fields(html: &str) -> Vec<(String, String)> {
    let doc = Html::parse_document(html);
    doc.select(&sel(r#"input[type="hidden"]"#))
        .filter_map(|e| {
            let n = e.value().attr("name")?;
            Some((
                n.to_string(),
                e.value().attr("value").unwrap_or("").to_string(),
            ))
        })
        .collect()
}

pub fn parse_rows(html: &str) -> Vec<Row> {
    let doc = Html::parse_document(html);
    let mut out = Vec::new();
    for tr in doc.select(&sel(&format!("#{CTRL}_grvDocument tr"))) {
        let Some(code) = tr.select(&sel("span.code")).next() else {
            continue;
        };
        let Some(href) = tr
            .select(&sel("a[href]"))
            .filter_map(|a| a.value().attr("href"))
            .find(|h| h.contains("docid="))
        else {
            continue;
        };
        let docid = href
            .split("docid=")
            .nth(1)
            .unwrap_or("")
            .split('&')
            .next()
            .unwrap_or("")
            .to_string();
        if docid.is_empty() || !docid.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        out.push(Row {
            so: text(code),
            docid,
            ngay: tr
                .select(&sel("span.issued-date"))
                .next()
                .map(text)
                .unwrap_or_default(),
            trich_yeu: tr
                .select(&sel("span.substract"))
                .next()
                .map(text)
                .unwrap_or_default(),
            files: tr
                .select(&sel(".bl-doc-file a[href]"))
                .filter_map(|a| a.value().attr("href").map(String::from))
                .collect(),
        });
    }
    out
}

/// Trang có nút sang trang `n` không.
pub fn has_page(html: &str, n: u32) -> bool {
    html.contains(&format!("Page${n}&#39;")) || html.contains(&format!("Page${n}'"))
}

pub struct Detail {
    pub attrs: BTreeMap<String, String>,
    pub files: Vec<String>,
}

/// Thuộc tính ở bảng `.Content` (Số ký hiệu, Ngày ban hành, Loại văn bản...), đổi tên khóa
/// cho giống Công báo để phần dựng KB dùng chung.
pub fn parse_detail(html: &str) -> Detail {
    let doc = Html::parse_document(html);
    let mut attrs = BTreeMap::new();
    for tr in doc.select(&sel("div.Content table tr")) {
        let tds: Vec<_> = tr.select(&sel("td")).collect();
        if tds.len() < 2 {
            continue;
        }
        let k = text(tds[0]);
        let v = text(tds[1]);
        let key = match k.as_str() {
            "Số ký hiệu" => "Số, ký hiệu",
            "Ngày ban hành" => "Ngày ban hành",
            "Ngày có hiệu lực" => "Ngày hiệu lực",
            "Loại văn bản" => "Loại văn bản",
            "Cơ quan ban hành" => "Cơ quan ban hành",
            "Người ký" => "Người ký",
            "Trích yếu" => "Trích yếu",
            _ => continue,
        };
        // Trang ghi ngày dạng 20-11-2018; KB dùng 20/11/2018.
        let v = if key.starts_with("Ngày") {
            v.replace('-', "/")
        } else {
            v
        };
        if !v.is_empty() {
            attrs.insert(key.to_string(), v);
        }
    }
    let files = doc
        .select(&sel(".rp-file a.view-file[href]"))
        .filter_map(|a| a.value().attr("href").map(String::from))
        .collect();
    Detail { attrs, files }
}

pub struct VanbanOpts {
    pub co_quan: Vec<&'static str>,
    pub tu_nam: i32,
    pub den_nam: i32,
    /// Lấy mọi văn bản, bỏ qua `loai`.
    pub tat_ca: bool,
    /// Khóa trong `LOAI` (mặc định "luat").
    pub loai: &'static str,
    pub limit: Option<usize>,
}

pub struct Stats {
    pub new_docs: usize,
    pub skipped: usize,
    pub errors: Vec<String>,
}

fn la_loai(loai: &str, trich_yeu: &str) -> bool {
    let t = trich_yeu.trim_start().to_lowercase();
    LOAI.iter()
        .find(|(k, _)| *k == loai)
        .is_some_and(|(_, ps)| ps.iter().any(|p| t.starts_with(p)))
}

#[cfg(test)]
fn la_luat(trich_yeu: &str) -> bool {
    la_loai("luat", trich_yeu)
}

fn search_form(
    hidden: &[(String, String)],
    org: &str,
    year: i32,
    page: Option<u32>,
) -> Vec<(String, String)> {
    let mut f: Vec<(String, String)> = hidden
        .iter()
        .filter(|(k, _)| k != "__EVENTTARGET" && k != "__EVENTARGUMENT")
        .cloned()
        .collect();
    let c = |s: &str| format!("{CTRL}${s}");
    f.push((c("drdDocCategory"), "0".into()));
    f.push((c("drdDocOrg"), org.into()));
    f.push((c("drdDocYear"), year.to_string()));
    f.push((c("txtSearchKeyword"), String::new()));
    f.push((c("drdRecordPerPage"), "500".into()));
    match page {
        None => {
            f.push(("__EVENTTARGET".into(), String::new()));
            f.push(("__EVENTARGUMENT".into(), String::new()));
            f.push((c("btnSearch"), "Tìm kiếm".into()));
        }
        Some(n) => {
            f.push(("__EVENTTARGET".into(), c("grvDocument")));
            f.push(("__EVENTARGUMENT".into(), format!("Page${n}")));
        }
    }
    f
}

/// Danh sách văn bản của một cơ quan trong một năm (đi hết các trang).
fn list_year(f: &mut Fetcher, org: &str, year: i32) -> Result<Vec<Row>> {
    let first = f.get_text(LIST)?;
    let mut html = String::from_utf8(
        f.post_form(LIST, &search_form(&hidden_fields(&first), org, year, None))?
            .body,
    )
    .context("trang danh sách không phải UTF-8")?;
    let mut rows = parse_rows(&html);
    let mut page = 2;
    while has_page(&html, page) && page < 100 {
        let form = search_form(&hidden_fields(&html), org, year, Some(page));
        html = String::from_utf8(f.post_form(LIST, &form)?.body)?;
        let more = parse_rows(&html);
        if more.is_empty() {
            break;
        }
        rows.extend(more);
        page += 1;
    }
    let mut seen = HashSet::new();
    rows.retain(|r| seen.insert(r.docid.clone()));
    Ok(rows)
}

fn file_name(url: &str) -> String {
    let last = url.rsplit('/').next().unwrap_or("file.pdf");
    let dec: String = url::form_urlencoded::parse(format!("x={last}").as_bytes())
        .next()
        .map(|(_, v)| v.into_owned())
        .unwrap_or_else(|| last.to_string());
    if dec.is_empty() {
        "file.pdf".into()
    } else {
        dec
    }
}

fn fetch_doc(f: &mut Fetcher, store: &Store, row: &Row, co_quan: &str) -> Result<()> {
    let url = format!("{BASE}/?pageid=27160&docid={}&classid=1", row.docid);
    let r = f.get(&url)?;
    let page_sha = sha256_hex(&r.body);
    let html = String::from_utf8_lossy(&r.body).into_owned();
    let d = parse_detail(&html);
    let mut attrs = d.attrs;
    attrs
        .entry("Số, ký hiệu".into())
        .or_insert_with(|| row.so.clone());
    attrs
        .entry("Trích yếu".into())
        .or_insert_with(|| row.trich_yeu.clone());
    attrs
        .entry("Ngày ban hành".into())
        .or_insert_with(|| row.ngay.clone());
    if !co_quan.is_empty() {
        attrs
            .entry("Cơ quan ban hành".into())
            .or_insert_with(|| co_quan.to_string());
    }
    attrs.insert("Nguồn".into(), TEN_NGUON.into());
    // Loại: trang ghi "Luật"; "Bộ luật" gộp vào "Luật" như Công báo.
    if let Some(l) = attrs.get_mut("Loại văn bản") {
        if l == "Bộ luật" {
            *l = "Luật".into();
        }
    }
    let urls = if d.files.is_empty() {
        row.files.clone()
    } else {
        d.files
    };
    let mut files = Vec::new();
    for u in urls {
        let name = file_name(&u);
        match f.get(&u) {
            Ok(fr) => {
                let path = store.write_raw_file(SOURCE, &row.docid, &name, &fr.body)?;
                files.push(FileRef {
                    name,
                    url: u,
                    path: Some(path),
                    sha256: Some(sha256_hex(&fr.body)),
                    bytes: Some(fr.body.len() as u64),
                    content_type: Some(fr.content_type),
                });
            }
            Err(e) => {
                eprintln!("  ! không tải được {u}: {e:#}");
                files.push(FileRef {
                    name,
                    url: u,
                    ..Default::default()
                });
            }
        }
    }
    store.write_raw_meta(&RawMeta {
        source: SOURCE.into(),
        id: row.docid.clone(),
        url,
        fetched_at: Utc::now(),
        page_sha256: page_sha,
        attrs,
        cong_bao_url: None,
        cong_bao_title: None,
        files,
    })
}

/// Số hiệu đã có trong data/catalog.json (thường từ Công báo, bản Word tốt hơn PDF scan).
fn so_da_co(store: &Store) -> Result<HashSet<String>> {
    let mut out = HashSet::new();
    // Cả danh mục trong git lẫn gói goi/ (Thông tư, Quyết định).
    for p in [
        store.root.join("data/catalog.json"),
        store
            .root
            .join(crate::build::GOI_DIR)
            .join("data/catalog.json"),
    ] {
        if !p.exists() {
            continue;
        }
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&p)?)?;
        if let Some(a) = v["van_ban"].as_array() {
            out.extend(
                a.iter()
                    // Văn bản chưa có điều nào (file nguồn chỉ có trang bìa) vẫn lấy thêm từ đây.
                    .filter(|d| d["so_dieu"].as_u64().unwrap_or(0) > 0)
                    .filter_map(|d| d["so_ky_hieu"].as_str().map(crate::thieu::norm)),
            );
        }
    }
    Ok(out)
}

pub fn crawl(
    f: &mut Fetcher,
    store: &Store,
    manifest: &mut Manifest,
    o: &VanbanOpts,
) -> Result<Stats> {
    let mut st = Stats {
        new_docs: 0,
        skipped: 0,
        errors: vec![],
    };
    let mut have = so_da_co(store)?;
    let mut stop = false;
    for key in &o.co_quan {
        let (_, org, ten) = CO_QUAN
            .iter()
            .find(|(k, _, _)| k == key)
            .copied()
            .context("cơ quan không hỗ trợ")?;
        let started = Utc::now();
        let mut ok = true;
        'years: for year in (o.tu_nam..=o.den_nam).rev() {
            let rows = match list_year(f, org, year) {
                Ok(r) => r,
                Err(e) => {
                    ok = false;
                    st.errors.push(format!("{key} {year}: {e:#}"));
                    continue;
                }
            };
            let nhan = if ten.is_empty() {
                "Mọi cơ quan"
            } else {
                ten
            };
            eprintln!("{nhan} {year}: {} văn bản trong danh sách", rows.len());
            for row in rows {
                if !o.tat_ca && !la_loai(o.loai, &row.trich_yeu) {
                    continue;
                }
                if *key == MOI_CO_QUAN && la_dia_phuong(&row.so) {
                    continue;
                }
                let so = crate::thieu::norm(&row.so);
                if have.contains(&so) || store.has_raw(SOURCE, &row.docid) {
                    st.skipped += 1;
                    continue;
                }
                match fetch_doc(f, store, &row, ten) {
                    Ok(()) => {
                        eprintln!("  + {} {}", row.so, row.trich_yeu);
                        st.new_docs += 1;
                        have.insert(so);
                    }
                    Err(e) => {
                        ok = false;
                        st.errors
                            .push(format!("{} (docid {}): {e:#}", row.so, row.docid));
                    }
                }
                if o.limit.is_some_and(|l| st.new_docs >= l) {
                    ok = false;
                    stop = true;
                    break 'years;
                }
            }
        }
        let full_range = o.tu_nam <= 1992 && o.den_nam >= Utc::now().year();
        let entry = manifest
            .sources
            .entry(SOURCE.into())
            .or_default()
            .entry(if o.loai == "luat" || o.tat_ca {
                (*key).to_string()
            } else {
                format!("{key}#{}", o.loai)
            })
            .or_insert_with(|| LoaiState {
                ten: if ten.is_empty() {
                    "Mọi cơ quan trung ương".to_string()
                } else {
                    ten.to_string()
                },
                ..Default::default()
            });
        entry.last_run = Some(started);
        if ok && full_range {
            entry.checked_at = Some(started);
            entry.complete = true;
        }
        store.save_manifest(manifest)?;
        if stop {
            break;
        }
    }
    Ok(st)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST_HTML: &str = r#"<form><input type="hidden" name="__VIEWSTATE" value="abc" />
<table id="ctrl_191017_163_grvDocument"><tr><th>Số ký hiệu</th></tr>
<tr><td><a href='/?pageid=27160&docid=206103&classid=1'><span class="code">35/2018/QH14</span></a></td>
<td><span class="issued-date">20/11/2018</span></td>
<td><a href='/?pageid=27160&docid=206103&classid=1'><span class="substract">Luật sửa đổi, bổ sung một số điều của 37 Luật có liên quan đến quy hoạch</span></a>
<div class="bl-doc-files"><div class="bl-doc-file"><a href="https://datafiles.chinhphu.vn/cpp/files/vbpq/2022/07/35.2018.qh14.pdf">Tài liệu đính kèm</a></div></div></td></tr>
</table><a href="javascript:__doPostBack(&#39;ctrl_191017_163$grvDocument&#39;,&#39;Page$2&#39;)">2</a></form>"#;

    const DETAIL_HTML: &str = r#"<div id="ctrl_190596_91_Content" class="Content"><table>
<tr><td class="col1">Số ký hiệu</td><td> 35/2018/QH14</td></tr>
<tr><td class="col1">Ngày ban hành</td><td> 20-11-2018</td></tr>
<tr><td class="col1">Ngày có hiệu lực</td><td> 01-01-2019</td></tr>
<tr><td class="col1">Loại văn bản</td><td> Luật</td></tr>
<tr><td class="col1">Cơ quan ban hành</td><td> Quốc hội</td></tr>
<tr><td class="col1">Người ký</td><td> Nguyễn Thị Kim Ngân</td></tr>
<tr class="doc-list"><td class="col1">Tài liệu đính kèm</td><td><div class="rp-file"><a href="https://datafiles.chinhphu.vn/cpp/files/vbpq/2022/07/35.2018.qh14.pdf" class="view-file">35.2018.qh14.pdf</a></div></td></tr>
</table></div>"#;

    #[test]
    fn danh_sach_va_chi_tiet() {
        let rows = parse_rows(LIST_HTML);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].so, "35/2018/QH14");
        assert_eq!(rows[0].docid, "206103");
        assert!(la_luat(&rows[0].trich_yeu));
        assert!(la_luat("Bộ Luật Lao động"));
        assert!(la_loai("nghi-dinh", "Nghị định quy định chi tiết"));
        assert!(!la_loai("nghi-dinh", "Luật Đất đai"));
        assert!(la_dia_phuong("12/2026/QĐ-UBND"));
        assert!(la_dia_phuong("05/2026/NQ-HĐND"));
        assert!(!la_dia_phuong("70/2026/TT-BNNMT"));
        assert_eq!(rows[0].files.len(), 1);
        assert!(has_page(LIST_HTML, 2));
        assert!(!has_page(LIST_HTML, 3));
        assert_eq!(hidden_fields(LIST_HTML)[0].1, "abc");
        let d = parse_detail(DETAIL_HTML);
        assert_eq!(d.attrs["Ngày ban hành"], "20/11/2018");
        assert_eq!(d.attrs["Ngày hiệu lực"], "01/01/2019");
        assert_eq!(d.attrs["Số, ký hiệu"], "35/2018/QH14");
        assert_eq!(d.files.len(), 1);
        assert_eq!(file_name(&d.files[0]), "35.2018.qh14.pdf");
    }
}
