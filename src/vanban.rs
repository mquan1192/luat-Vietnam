//! Bộ đọc Hệ thống văn bản Chính phủ (vanban.chinhphu.vn), nguồn chính thống bổ sung
//! cho Công báo. Trang dùng ASP.NET: lọc theo cơ quan và năm bằng POST kèm __VIEWSTATE,
//! sang trang bằng __doPostBack. File đính kèm thường là PDF scan (cần `luat ocr`).

use crate::http::Fetcher;
use crate::store::{sha256_hex, FileRef, LoaiState, Manifest, RawMeta, Store};
use anyhow::{Context, Result};
use chrono::{DateTime, Datelike, Utc};
use scraper::{Html, Selector};
use std::collections::{BTreeMap, HashSet};

pub const SOURCE: &str = "vanban";
pub const TEN_NGUON: &str = "Hệ thống văn bản Chính phủ (vanban.chinhphu.vn)";
pub const BASE: &str = "https://vanban.chinhphu.vn";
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

/// Lệnh của Chủ tịch nước công bố luật, pháp lệnh ("31/2026/L-CTN"): chỉ một trang, không có
/// quy định nào để tra, và luật được công bố đã có trong kho. Không thu.
fn la_lenh_cong_bo(so: &str) -> bool {
    so.trim().to_uppercase().ends_with("/L-CTN")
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
    /// Chỉ đọc 500 văn bản mới nhất của mỗi cơ quan, năm (không tìm lại theo từng lĩnh vực khi
    /// danh sách chạm trần). Đủ cho lần cập nhật hằng ngày.
    pub moi_nhat: bool,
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

/// Số kết quả tối đa mà trang trả cho một lần tìm. Ô "số dòng mỗi trang" thực chất là giới hạn
/// tổng số kết quả (lưới luôn hiện 50 dòng một trang, trang báo tổng "1 - 50 | 500"), nên một
/// lần tìm không bao giờ lấy được quá 500 dòng dù năm đó có nhiều hơn.
pub const TRAN_KET_QUA: usize = 500;

/// Một lần tìm trên form: cơ quan, năm, lĩnh vực ("0" = tất cả), từ khóa, giới hạn kết quả.
#[derive(Debug, Clone)]
pub struct Tim<'a> {
    pub org: &'a str,
    pub year: i32,
    pub cat: &'a str,
    pub keyword: &'a str,
    pub gioi_han: usize,
}

fn search_form(hidden: &[(String, String)], q: &Tim, page: Option<u32>) -> Vec<(String, String)> {
    let mut f: Vec<(String, String)> = hidden
        .iter()
        .filter(|(k, _)| k != "__EVENTTARGET" && k != "__EVENTARGUMENT")
        .cloned()
        .collect();
    let c = |s: &str| format!("{CTRL}${s}");
    f.push((c("drdDocCategory"), q.cat.into()));
    f.push((c("drdDocOrg"), q.org.into()));
    f.push((c("drdDocYear"), q.year.to_string()));
    f.push((c("txtSearchKeyword"), q.keyword.into()));
    f.push((c("drdRecordPerPage"), q.gioi_han.to_string()));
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

/// Tổng số kết quả trang báo ("1 - 50 | 500"); không có kết quả thì không có số.
pub fn parse_total(html: &str) -> Option<usize> {
    let doc = Html::parse_document(html);
    let t = text(doc.select(&sel("#document_page_info")).next()?);
    t.rsplit('|').next()?.trim().parse().ok()
}

/// Các giá trị (trừ "0" = tất cả) của một ô chọn trong form.
pub fn select_values(html: &str, name: &str) -> Vec<String> {
    let doc = Html::parse_document(html);
    let Some(s) = doc.select(&sel(&format!("#{CTRL}_{name}"))).next() else {
        return vec![];
    };
    s.select(&sel("option"))
        .filter_map(|o| o.value().attr("value"))
        .filter(|v| !v.is_empty() && *v != "0")
        .map(String::from)
        .collect()
}

/// Một lần tìm, đi hết các trang của kết quả. Trả về (các dòng, tổng số trang báo).
fn tim_het_trang(
    f: &mut Fetcher,
    hidden: &[(String, String)],
    q: &Tim,
) -> Result<(Vec<Row>, usize)> {
    tim_het_trang_o(f, LIST, hidden, q)
}

/// Như `tim_het_trang`, trên một trang danh sách khác (vd. nhóm chỉ đạo điều hành).
pub fn tim_het_trang_o(
    f: &mut Fetcher,
    list: &str,
    hidden: &[(String, String)],
    q: &Tim,
) -> Result<(Vec<Row>, usize)> {
    let mut html = String::from_utf8(f.post_form(list, &search_form(hidden, q, None))?.body)
        .context("trang danh sách không phải UTF-8")?;
    let total = parse_total(&html).unwrap_or(0);
    let mut rows = parse_rows(&html);
    let mut page = 2;
    while has_page(&html, page) && page < 100 {
        let form = search_form(&hidden_fields(&html), q, Some(page));
        html = String::from_utf8(f.post_form(list, &form)?.body)?;
        let more = parse_rows(&html);
        if more.is_empty() {
            break;
        }
        rows.extend(more);
        page += 1;
    }
    Ok((rows, total))
}

pub fn bo_trung(rows: &mut Vec<Row>) {
    let mut seen = HashSet::new();
    rows.retain(|r| seen.insert(r.docid.clone()));
}

/// Danh sách văn bản của một cơ quan trong một năm (đi hết các trang). Một lần tìm chỉ trả tối đa
/// 500 dòng; năm nào chạm trần đó thì tìm lại theo từng lĩnh vực rồi gộp, lĩnh vực nào còn chạm
/// trần thì báo để biết danh sách có thể chưa đủ.
///
/// Giá trị thứ hai là true khi danh sách có thể chưa đủ: còn chạm trần sau khi tách lĩnh vực, hoặc
/// chạm trần ở chế độ `moi_nhat` (chỉ có 500 văn bản mới nhất).
fn list_year(f: &mut Fetcher, org: &str, year: i32, moi_nhat: bool) -> Result<(Vec<Row>, bool)> {
    let first = f.get_text(LIST)?;
    let hidden = hidden_fields(&first);
    let q = Tim {
        org,
        year,
        cat: "0",
        keyword: "",
        gioi_han: TRAN_KET_QUA,
    };
    let (mut rows, total) = tim_het_trang(f, &hidden, &q)?;
    let mut cham_tran = total >= TRAN_KET_QUA && moi_nhat;
    if total >= TRAN_KET_QUA && !moi_nhat {
        eprintln!("  năm {year}: chạm trần {TRAN_KET_QUA} kết quả, tìm lại theo từng lĩnh vực");
        for cat in select_values(&first, "drdDocCategory") {
            let (more, t) = tim_het_trang(
                f,
                &hidden,
                &Tim {
                    cat: &cat,
                    ..q.clone()
                },
            )?;
            if t >= TRAN_KET_QUA {
                eprintln!(
                    "  ! năm {year}, lĩnh vực {cat} vẫn chạm trần {TRAN_KET_QUA}, có thể thiếu"
                );
                cham_tran = true;
            }
            rows.extend(more);
        }
    }
    bo_trung(&mut rows);
    Ok((rows, cham_tran))
}

/// Tra một số hiệu bằng ô từ khóa, mọi cơ quan, mọi năm.
pub fn tra_so(f: &mut Fetcher, so: &str) -> Result<Vec<Row>> {
    let first = f.get_text(LIST)?;
    let q = Tim {
        org: "0",
        year: 0,
        cat: "0",
        keyword: so,
        gioi_han: 50,
    };
    let (mut rows, _) = tim_het_trang(f, &hidden_fields(&first), &q)?;
    bo_trung(&mut rows);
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
        // Danh sách của mọi năm đã đọc đều nối được với phần đã có trong kho.
        let mut noi = true;
        'years: for year in (o.tu_nam..=o.den_nam).rev() {
            let (rows, cham_tran) = match list_year(f, org, year, o.moi_nhat) {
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
            let mut gap_da_co = false;
            for row in rows {
                if la_lenh_cong_bo(&row.so) {
                    continue;
                }
                if !o.tat_ca && !la_loai(o.loai, &row.trich_yeu) {
                    continue;
                }
                if *key == MOI_CO_QUAN && la_dia_phuong(&row.so) {
                    continue;
                }
                let so = crate::thieu::norm(&row.so);
                if have.contains(&so) || store.has_raw(SOURCE, &row.docid) {
                    st.skipped += 1;
                    gap_da_co = true;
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
            // Danh sách bị cắt ở 500 dòng mới nhất mà không dòng nào đã có trong kho: giữa lần
            // chạy trước và lần này có thể còn văn bản chưa thấy.
            if cham_tran && !gap_da_co {
                noi = false;
            }
        }
        ghi_moc(
            manifest.sources.entry(SOURCE.into()).or_default(),
            key,
            ten,
            o,
            started,
            ok,
            noi,
        );
        store.save_manifest(manifest)?;
        if stop {
            break;
        }
    }
    Ok(st)
}

/// Ghi kết quả một lần chạy của cơ quan `key` vào manifest.
///
/// Lần chạy đủ dải năm (từ 1992 tới năm nay) không lỗi thì mục của nó "đã thu đủ". Lần chạy tăng
/// dần (từ một năm gần đây, vd. cập nhật hằng ngày) chỉ dời mốc "đã thu đủ tới" của những mục
/// từng thu đủ mà nó phủ được: không lỗi, danh sách nối được với phần đã có (`noi`), tới năm nay,
/// và bắt đầu không muộn hơn năm của mốc cũ. `--tat-ca` phủ mọi loại của cơ quan đó; `--tat-ca`
/// trên "mọi cơ quan" phủ mọi mục của nguồn này.
fn ghi_moc(
    muc: &mut BTreeMap<String, LoaiState>,
    key: &str,
    ten: &str,
    o: &VanbanOpts,
    started: DateTime<Utc>,
    ok: bool,
    noi: bool,
) {
    let nam_nay = started.year();
    let rieng = if o.loai == "luat" || o.tat_ca {
        key.to_string()
    } else {
        format!("{key}#{}", o.loai)
    };
    let entry = muc.entry(rieng.clone()).or_insert_with(|| LoaiState {
        ten: if ten.is_empty() {
            "Mọi cơ quan trung ương".to_string()
        } else {
            ten.to_string()
        },
        ..Default::default()
    });
    entry.last_run = Some(started);
    if !ok || o.den_nam < nam_nay {
        return;
    }
    if o.tu_nam <= 1992 {
        entry.checked_at = Some(started);
        entry.complete = true;
    }
    if !noi {
        return;
    }
    for (k, e) in muc.iter_mut() {
        let phu =
            *k == rieng || (o.tat_ca && (key == MOI_CO_QUAN || k.split('#').next() == Some(key)));
        if phu && e.complete && e.checked_at.is_some_and(|c| o.tu_nam <= c.year()) {
            e.checked_at = Some(started);
        }
    }
}

pub struct BuOpts {
    pub limit: Option<usize>,
    /// Chỉ xét văn bản ban hành năm này.
    pub nam: Option<i32>,
}

#[derive(Debug, Default)]
pub struct BuStats {
    pub xet: usize,
    pub bu_duoc: usize,
    pub da_co: usize,
    pub khong_thay: usize,
    pub errors: Vec<String>,
}

/// Văn bản trong catalog chưa có điều nào, nguồn không phải vanban, file gốc không chứa toàn văn:
/// (số hiệu, cơ quan ban hành).
fn can_bu(store: &Store, nam: Option<i32>) -> Result<Vec<(String, String)>> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let goi = store.root.join(crate::build::GOI_DIR);
    for base in [store.root.clone(), goi] {
        let cat = base.join("data/catalog.json");
        if !cat.exists() {
            continue;
        }
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&cat)?)?;
        for d in v["van_ban"].as_array().into_iter().flatten() {
            let (Some(id), Some(so)) = (d["id"].as_str(), d["so_ky_hieu"].as_str()) else {
                continue;
            };
            if d["so_dieu"].as_u64().unwrap_or(0) > 0 || id.starts_with(&format!("{SOURCE}-")) {
                continue;
            }
            if let Some(n) = nam {
                if !d["ngay_ban_hanh"]
                    .as_str()
                    .is_some_and(|x| x.starts_with(&format!("{n}-")))
                {
                    continue;
                }
            }
            let jp = base.join("data/van-ban").join(format!("{id}.json"));
            let Ok(raw) = std::fs::read(&jp) else {
                continue;
            };
            let j: serde_json::Value = serde_json::from_slice(&raw)?;
            let note = j["ghi_chu"].as_str().unwrap_or("");
            if !(note.starts_with("File của nguồn không chứa toàn văn")
                || note.starts_with("Chưa có file gốc"))
            {
                continue;
            }
            if seen.insert(crate::thieu::norm(so)) {
                out.push((
                    so.to_string(),
                    d["co_quan"].as_str().unwrap_or("").to_string(),
                ));
            }
        }
    }
    Ok(out)
}

/// Bù theo số hiệu: tra từng số hiệu còn thiếu toàn văn trên vanban.chinhphu.vn bằng ô từ khóa,
/// thấy đúng số hiệu thì tải về (không dựng KB).
pub fn bu_theo_so(f: &mut Fetcher, store: &Store, o: &BuOpts) -> Result<BuStats> {
    let mut st = BuStats::default();
    let ds = can_bu(store, o.nam)?;
    eprintln!(
        "{} số hiệu cần tra (nguồn khác vanban, file gốc không có toàn văn).",
        ds.len()
    );
    for (so, co_quan) in ds {
        if o.limit.is_some_and(|l| st.xet >= l) {
            break;
        }
        st.xet += 1;
        let want = crate::thieu::norm(&so);
        let rows = match tra_so(f, &so) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("  x {so}: lỗi tra cứu: {e:#}");
                st.errors.push(format!("{so}: {e:#}"));
                continue;
            }
        };
        let Some(row) = rows.iter().find(|r| crate::thieu::norm(&r.so) == want) else {
            eprintln!("  - {so}: không thấy trên vanban.chinhphu.vn");
            st.khong_thay += 1;
            continue;
        };
        if store.has_raw(SOURCE, &row.docid) {
            eprintln!("  = {so}: đã có raw/vanban/{}", row.docid);
            st.da_co += 1;
            continue;
        }
        match fetch_doc(f, store, row, &co_quan) {
            Ok(()) => {
                eprintln!("  + {so}: đã tải docid {}", row.docid);
                st.bu_duoc += 1;
            }
            Err(e) => {
                eprintln!("  x {so} (docid {}): {e:#}", row.docid);
                st.errors.push(format!("{so} (docid {}): {e:#}", row.docid));
            }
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
</table><a href="javascript:__doPostBack(&#39;ctrl_191017_163$grvDocument&#39;,&#39;Page$2&#39;)">2</a>
<div class="document-page-info" id="document_page_info">
            1 - 50 | 500
        </div>
<select name="ctrl_191017_163$drdDocCategory" id="ctrl_191017_163_drdDocCategory"><option value="0">Tất cả</option><option value="2">An ninh</option><option value="851">Báo chí</option></select>
</form>"#;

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
        assert!(la_lenh_cong_bo("31/2026/L-CTN"));
        assert!(!la_lenh_cong_bo("40/2026/QH16"));
        assert_eq!(rows[0].files.len(), 1);
        assert!(has_page(LIST_HTML, 2));
        assert!(!has_page(LIST_HTML, 3));
        assert_eq!(hidden_fields(LIST_HTML)[0].1, "abc");
        // Trang báo tổng theo giới hạn đã chọn: 500 nghĩa là chạm trần, phải tách theo lĩnh vực.
        assert_eq!(parse_total(LIST_HTML), Some(500));
        assert_eq!(parse_total("<html></html>"), None);
        assert_eq!(select_values(LIST_HTML, "drdDocCategory"), ["2", "851"]);
        let q = Tim {
            org: "0",
            year: 2026,
            cat: "851",
            keyword: "12/2026/NĐ-CP",
            gioi_han: 500,
        };
        let f = search_form(&hidden_fields(LIST_HTML), &q, None);
        let get = |k: &str| {
            f.iter()
                .find(|(n, _)| n.ends_with(k))
                .map(|(_, v)| v.as_str())
        };
        assert_eq!(get("drdDocCategory"), Some("851"));
        assert_eq!(get("txtSearchKeyword"), Some("12/2026/NĐ-CP"));
        assert_eq!(get("drdRecordPerPage"), Some("500"));
        let f2 = search_form(&hidden_fields(LIST_HTML), &q, Some(3));
        assert!(f2
            .iter()
            .any(|(k, v)| k == "__EVENTARGUMENT" && v == "Page$3"));
        let d = parse_detail(DETAIL_HTML);
        assert_eq!(d.attrs["Ngày ban hành"], "20/11/2018");
        assert_eq!(d.attrs["Ngày hiệu lực"], "01/01/2019");
        assert_eq!(d.attrs["Số, ký hiệu"], "35/2018/QH14");
        assert_eq!(d.files.len(), 1);
        assert_eq!(file_name(&d.files[0]), "35.2018.qh14.pdf");
    }

    #[test]
    fn moc_cua_lan_chay_tang_dan() {
        use chrono::TimeZone;
        let cu = Utc.with_ymd_and_hms(2026, 12, 13, 0, 0, 0).unwrap();
        let nay = Utc.with_ymd_and_hms(2026, 12, 19, 0, 0, 0).unwrap();
        let du = |c| LoaiState {
            checked_at: Some(c),
            complete: true,
            ..Default::default()
        };
        let moi = || {
            let mut m: BTreeMap<String, LoaiState> = BTreeMap::new();
            m.insert("quoc-hoi".into(), du(cu));
            m.insert("chinh-phu#nghi-dinh".into(), du(cu));
            m.insert("hoi-dong-chinh-phu#nghi-dinh".into(), du(cu));
            m
        };
        let o = |tu_nam, tat_ca| VanbanOpts {
            co_quan: vec![],
            tu_nam,
            den_nam: 2026,
            tat_ca,
            loai: "luat",
            limit: None,
            moi_nhat: true,
        };
        // Cập nhật hằng ngày của Chính phủ: dời mốc mục nghị định, mục riêng vẫn "chưa đủ".
        let mut m = moi();
        ghi_moc(
            &mut m,
            "chinh-phu",
            "Chính phủ",
            &o(2026, true),
            nay,
            true,
            true,
        );
        assert_eq!(m["chinh-phu#nghi-dinh"].checked_at, Some(nay));
        assert_eq!(m["chinh-phu"].checked_at, None);
        assert!(!m["chinh-phu"].complete);
        assert_eq!(m["quoc-hoi"].checked_at, Some(cu));
        // Mọi cơ quan: phủ cả cơ quan không còn ban hành văn bản.
        ghi_moc(&mut m, MOI_CO_QUAN, "", &o(2026, true), nay, true, true);
        assert_eq!(m["quoc-hoi"].checked_at, Some(nay));
        assert_eq!(m["hoi-dong-chinh-phu#nghi-dinh"].checked_at, Some(nay));
        // Có lỗi, danh sách không nối được, hoặc bắt đầu sau năm của mốc cũ: giữ mốc cũ.
        for (tu_nam, ok, noi) in [(2026, false, true), (2026, true, false), (2027, true, true)] {
            let mut m = moi();
            ghi_moc(
                &mut m,
                "quoc-hoi",
                "Quốc hội",
                &o(tu_nam, true),
                nay,
                ok,
                noi,
            );
            assert_eq!(m["quoc-hoi"].checked_at, Some(cu));
            assert_eq!(m["quoc-hoi"].last_run, Some(nay));
        }
        // Không --tat-ca: chỉ mục của chính loại đó.
        let mut m = moi();
        ghi_moc(
            &mut m,
            "chinh-phu",
            "Chính phủ",
            &o(2026, false),
            nay,
            true,
            true,
        );
        assert_eq!(m["chinh-phu#nghi-dinh"].checked_at, Some(cu));
        // Đủ dải năm: mục riêng thành "đã thu đủ".
        ghi_moc(
            &mut m,
            "chinh-phu",
            "Chính phủ",
            &o(1992, true),
            nay,
            true,
            false,
        );
        assert_eq!(m["chinh-phu"].checked_at, Some(nay));
        assert!(m["chinh-phu"].complete);
    }
}
