//! Nguồn: Công báo nước CHXHCN Việt Nam (congbao.chinhphu.vn), cơ quan đăng văn bản chính thức.

use crate::http::Fetcher;
use crate::store::{sha256_hex, FileRef, Manifest, RawMeta, Store};
use anyhow::{anyhow, Context, Result};
use regex::Regex;
use scraper::{Html, Selector};
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub const BASE: &str = "https://congbao.chinhphu.vn";
pub const SOURCE: &str = "congbao";

/// Loại văn bản trên Công báo: (slug dùng trong URL, tên hiển thị). Chỉ các loại có giá trị tra cứu pháp luật.
pub const LOAI: &[(&str, &str)] = &[
    ("hien-phap-l26", "Hiến pháp"),
    ("luat-l13", "Luật"),
    ("phap-lenh-l14", "Pháp lệnh"),
    ("lenh-l12", "Lệnh"),
    ("nghi-quyet-l6", "Nghị quyết"),
    ("nghi-quyet-lien-tich-l28", "Nghị quyết liên tịch"),
    ("nghi-dinh-l1", "Nghị định"),
    ("quyet-dinh-l2", "Quyết định"),
    ("chi-thi-l4", "Chỉ thị"),
    ("thong-tu-l3", "Thông tư"),
    ("thong-tu-lien-tich-l5", "Thông tư liên tịch"),
    ("van-ban-hop-nhat-l7", "Văn bản hợp nhất"),
];

pub fn loai_slug(key: &str) -> Result<&'static str> {
    LOAI.iter()
        .find(|(slug, _)| *slug == key || slug.rsplit_once('-').map(|(a, _)| a) == Some(key))
        .map(|(s, _)| *s)
        .ok_or_else(|| {
            let names: Vec<&str> = LOAI
                .iter()
                .map(|(s, _)| s.rsplit_once('-').unwrap().0)
                .collect();
            anyhow!("không biết loại '{key}'. Có: {}", names.join(", "))
        })
}

fn list_url(slug: &str, page: u32) -> String {
    if page <= 1 {
        format!("{BASE}/van-ban-dang-cong-bao/{slug}.htm")
    } else {
        format!("{BASE}/van-ban-dang-cong-bao/{slug}/trang-{page}.htm")
    }
}

fn re_doc_link() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r#"href="(/van-ban/[a-z0-9-]+-(\d+)\.htm)""#).unwrap())
}

/// Trang danh sách: trả về (đường dẫn, mã) theo thứ tự xuất hiện, không trùng.
pub fn parse_list(html: &str) -> Vec<(String, String)> {
    let mut seen = std::collections::HashSet::new();
    re_doc_link()
        .captures_iter(html)
        .filter_map(|c| {
            let id = c[2].to_string();
            seen.insert(id.clone()).then(|| (c[1].to_string(), id))
        })
        .collect()
}

/// Đường dẫn chi tiết có số hiệu dạng "số/năm/ký hiệu" (vd. `...-so-37-2026-qd-ttg-472099.htm`):
/// văn bản quy phạm pháp luật mới có năm trong số hiệu, quyết định cá biệt (1273/QĐ-TTg) thì không.
pub fn slug_la_qppl(path: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| Regex::new(r"(?:^|-)\d{1,4}-(?:19|20)\d{2}-[a-z]").unwrap());
    let stem = path.rsplit('/').next().unwrap_or(path);
    r.is_match(stem)
}

pub fn parse_total_pages(html: &str) -> Option<u32> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| Regex::new(r"totalPageSodo\s*=\s*(\d+)").unwrap());
    r.captures(html).and_then(|c| c[1].parse().ok())
}

#[derive(Debug, Default)]
pub struct Detail {
    pub attrs: BTreeMap<String, String>,
    pub cong_bao_url: Option<String>,
    pub cong_bao_title: Option<String>,
    pub downloads: Vec<(String, String)>, // (tên file, url)
}

fn norm_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn parse_detail(html: &str) -> Detail {
    let doc = Html::parse_document(html);
    let row = Selector::parse(".popup__detail--thuoctinh .row").unwrap();
    let name = Selector::parse(".name").unwrap();
    let value = Selector::parse(".value").unwrap();
    let a = Selector::parse("a").unwrap();
    // Từ cuối tháng 12/2026 file nằm ở congbaocdn.chinhphu.vn, tên file ở `data-file`; trước đó là
    // g7.cdnchinhphu.vn, tên file ở tham số `file_name`.
    let dl = Selector::parse(
        r#"a[href*="cdnchinhphu.vn/api/download"], a[data-atc="download"][data-file][href^="https://"]"#,
    )
    .unwrap();
    let mut d = Detail::default();
    for r in doc.select(&row) {
        let (Some(n), Some(v)) = (r.select(&name).next(), r.select(&value).next()) else {
            continue;
        };
        let key = norm_ws(&n.text().collect::<String>());
        let val = norm_ws(&v.text().collect::<String>());
        if key == "Công báo" {
            if let Some(link) = v.select(&a).next() {
                d.cong_bao_url = link.value().attr("href").map(|h| format!("{BASE}{h}"));
                d.cong_bao_title = link.value().attr("title").map(norm_ws);
            }
        }
        d.attrs.entry(key).or_insert(val);
    }
    for link in doc.select(&dl) {
        let Some(href) = link.value().attr("href") else {
            continue;
        };
        let fname = link
            .value()
            .attr("data-file")
            .map(norm_ws)
            .filter(|n| !n.is_empty())
            .or_else(|| {
                url::Url::parse(href).ok().and_then(|u| {
                    u.query_pairs()
                        .find(|(k, _)| k == "file_name")
                        .map(|(_, v)| v.into_owned())
                })
            })
            .unwrap_or_else(|| norm_ws(&link.text().collect::<String>()));
        if !d.downloads.iter().any(|(_, u)| u == href) {
            d.downloads.push((fname, href.to_string()));
        }
    }
    d
}

/// Đọc lại trang văn bản để lấy địa chỉ hiện dùng của các file: nguồn có lúc đổi chỗ chứa file, địa chỉ
/// ghi lần trước không còn dùng được. Đọc không được thì giữ địa chỉ cũ. Chỉ sửa `m`, không ghi ra đĩa.
pub fn dia_chi_moi(f: &mut Fetcher, m: &mut RawMeta) {
    match f.get(&m.url) {
        Ok(p) => {
            let d = parse_detail(&String::from_utf8_lossy(&p.body));
            for x in &mut m.files {
                if let Some((_, u)) = d.downloads.iter().find(|(n, _)| *n == x.name) {
                    x.url.clone_from(u);
                }
            }
        }
        Err(e) => eprintln!("  ! {} không đọc lại được trang: {e:#}", m.id),
    }
}

/// Tải bổ sung file gốc còn thiếu: văn bản chưa có file nào trên máy (thu trước khi có quy tắc tải
/// PDF), hoặc văn bản bị chia nhiều số Công báo mà mới có phần đầu. Có bản Word thì bổ sung các
/// phần Word, không thì các phần PDF. `nam`: chỉ văn bản ban hành năm này; `ma`: chỉ đúng mã này.
pub fn backfill_pdf(
    f: &mut Fetcher,
    store: &Store,
    nam: Option<i32>,
    ma: Option<&str>,
) -> Result<usize> {
    let mut n = 0;
    for mut m in store.all_raw()? {
        if m.source != SOURCE || ma.is_some_and(|x| x.trim_start_matches("congbao-") != m.id) {
            continue;
        }
        let nam_bh = m.attrs.get("Ngày ban hành").map_or("", String::as_str);
        if nam.is_some_and(|n| !nam_bh.ends_with(&format!("/{n}"))) {
            continue;
        }
        let is_word = |x: &FileRef| {
            let l = x.name.to_lowercase();
            l.ends_with(".docx") || l.ends_with(".doc")
        };
        let has_word_local = m.files.iter().any(|x| is_word(x) && x.path.is_some());
        let word_missing = m.files.iter().any(|x| is_word(x) && x.path.is_none());
        let want: Vec<usize> = (0..m.files.len())
            .filter(|&i| {
                let x = &m.files[i];
                x.path.is_none()
                    && if has_word_local && !word_missing {
                        is_word(x)
                    } else {
                        // Phần Word hỏng ở nguồn (HTTP 500/404): tải bản PDF của mọi phần để ghép thay.
                        is_word(x) || x.name.to_lowercase().ends_with(".pdf")
                    }
            })
            .collect();
        if want.is_empty() {
            continue;
        }
        dia_chi_moi(f, &mut m);
        for i in want {
            let (name, furl) = (m.files[i].name.clone(), m.files[i].url.clone());
            match f.get(&furl) {
                Ok(r) => {
                    let local = store.write_raw_file(SOURCE, &m.id, &name, &r.body)?;
                    let fr = &mut m.files[i];
                    fr.path = Some(local);
                    fr.sha256 = Some(sha256_hex(&r.body));
                    fr.bytes = Some(r.body.len() as u64);
                    fr.content_type = Some(r.content_type);
                    store.write_raw_meta(&m)?;
                    n += 1;
                    eprintln!(
                        "  + {} ({}) {}",
                        m.attrs.get("Số, ký hiệu").cloned().unwrap_or_default(),
                        m.id,
                        name
                    );
                }
                Err(e) => eprintln!("  x {} {name}: {e:#}", m.id),
            }
        }
    }
    Ok(n)
}

pub struct CrawlOpts {
    pub loai: Vec<&'static str>,
    pub max_pages: Option<u32>,
    pub full: bool,
    pub with_pdf: bool,
    pub limit: Option<usize>,
    /// Chỉ lấy văn bản có đường dẫn chứa chuỗi này (vd. "vbhn-vpqh" = luật hợp nhất của Văn phòng Quốc hội).
    pub url_filter: Option<String>,
    /// Chỉ lấy văn bản có số hiệu mang năm (quy phạm pháp luật), bỏ quyết định cá biệt.
    pub chi_qppl: bool,
    /// Bắt đầu đọc danh sách từ trang này (để chạy bù theo từng đoạn). 1 = từ đầu.
    pub tu_trang: u32,
}

#[derive(Default, Debug)]
pub struct CrawlStats {
    pub new_docs: usize,
    pub skipped: usize,
    pub errors: Vec<String>,
}

/// Thu thập: đi từng trang danh sách (mới nhất trước). Chế độ tăng dần (mặc định) dừng một loại
/// khi gặp cả trang toàn văn bản đã có. Loại nào đi tới chỗ "đã có" (hoặc hết trang) mà không lỗi
/// thì ghi `checked_at` vào manifest: đó là mốc "tổng hợp đến ngày" trung thực.
pub fn crawl(
    f: &mut Fetcher,
    store: &Store,
    manifest: &mut Manifest,
    opts: &CrawlOpts,
) -> Result<CrawlStats> {
    let mut st = CrawlStats::default();
    for slug in &opts.loai {
        let started = chrono::Utc::now();
        let errors_before = st.errors.len();
        // Chỉ được dừng sớm khi loại này từng thu đủ một lần; nếu chưa, phải đi hết để không sót trang cũ.
        let key = match &opts.url_filter {
            Some(flt) => format!("{slug}#{flt}"),
            None => slug.to_string(),
        };
        let prev_complete = manifest
            .sources
            .get(SOURCE)
            .and_then(|m| m.get(&key))
            .is_some_and(|e| e.complete);
        let complete = crawl_loai(f, store, opts, slug, !opts.full && prev_complete, &mut st)?;
        // Chạy giữa chừng (--tu-trang) hoặc chỉ lấy quy phạm (--chi-qppl) không đủ để nói loại này
        // đã thu đủ, nên không ghi gì vào manifest.
        if opts.chi_qppl || opts.tu_trang > 1 {
            if opts.limit.is_some_and(|l| st.new_docs >= l) {
                break;
            }
            continue;
        }
        let ten = LOAI
            .iter()
            .find(|(s, _)| s == slug)
            .map(|(_, t)| t.to_string())
            .unwrap_or_default();
        let entry = manifest
            .sources
            .entry(SOURCE.to_string())
            .or_default()
            .entry(key)
            .or_default();
        entry.ten = ten;
        entry.filter = opts.url_filter.clone();
        entry.last_run = Some(started);
        let ok = complete && st.errors.len() == errors_before;
        if ok {
            entry.checked_at = Some(started);
        }
        entry.complete = entry.complete || ok;
        store.save_manifest(manifest)?;
        if opts.limit.is_some_and(|l| st.new_docs >= l) {
            break;
        }
    }
    Ok(st)
}

/// Trả về true nếu đã đi tới phần dữ liệu cũ (hoặc hết danh sách).
fn crawl_loai(
    f: &mut Fetcher,
    store: &Store,
    opts: &CrawlOpts,
    slug: &str,
    stop_early: bool,
    st: &mut CrawlStats,
) -> Result<bool> {
    let first = f
        .get_text(&list_url(slug, 1))
        .with_context(|| format!("tải danh sách {slug}"))?;
    let total = parse_total_pages(&first).unwrap_or(1);
    let start = opts.tu_trang.max(1);
    let last = opts
        .max_pages
        .map(|m| (start + m.max(1) - 1).min(total))
        .unwrap_or(total);
    eprintln!("== {slug}: {total} trang danh sách, đọc trang {start} tới {last}");
    let mut html = first;
    for page in start..=last {
        if page > 1 {
            html = match f.get_text(&list_url(slug, page)) {
                Ok(h) => h,
                Err(e) => {
                    st.errors.push(format!("{slug} trang {page}: {e:#}"));
                    continue;
                }
            };
        }
        let all = parse_list(&html);
        if all.is_empty() {
            return Ok(true);
        }
        let items: Vec<_> = all
            .into_iter()
            .filter(|(p, _)| {
                opts.url_filter
                    .as_ref()
                    .is_none_or(|f| p.contains(f.as_str()))
            })
            .filter(|(p, _)| !opts.chi_qppl || slug_la_qppl(p))
            .collect();
        let mut new_on_page = 0;
        let items_empty = items.is_empty();
        for (path, id) in items {
            if store.has_raw(SOURCE, &id) {
                st.skipped += 1;
                continue;
            }
            if opts.limit.is_some_and(|l| st.new_docs >= l) {
                return Ok(false);
            }
            match fetch_doc(f, store, &path, &id, opts.with_pdf) {
                Ok(label) => {
                    st.new_docs += 1;
                    new_on_page += 1;
                    eprintln!("  + [{}] {label}", st.new_docs);
                }
                Err(e) => {
                    eprintln!("  x {path}: {e:#}");
                    st.errors.push(format!("{path}: {e:#}"));
                }
            }
        }
        if stop_early && new_on_page == 0 && !items_empty {
            eprintln!("  (trang {page} không có văn bản mới, dừng {slug})");
            return Ok(true);
        }
    }
    Ok(last == total && start == 1)
}

fn fetch_doc(
    f: &mut Fetcher,
    store: &Store,
    path: &str,
    id: &str,
    with_pdf: bool,
) -> Result<String> {
    let url = format!("{BASE}{path}");
    let page = f.get(&url)?;
    let fetched_at = chrono::Utc::now();
    let html = String::from_utf8_lossy(&page.body).into_owned();
    let d = parse_detail(&html);
    if d.attrs.is_empty() {
        return Err(anyhow!(
            "không đọc được thuộc tính văn bản (trang đổi cấu trúc?)"
        ));
    }
    let mut files = Vec::new();
    let is_word = |n: &str| {
        let l = n.to_lowercase();
        l.ends_with(".docx") || l.ends_with(".doc")
    };
    // Không có bản Word thì tải mọi PDF để còn trích toàn văn: văn bản dài bị chia qua nhiều số
    // Công báo, mỗi số một file ("Xem tiếp Công báo số ...").
    let pdf_needed = !d.downloads.iter().any(|(n, _)| is_word(n));
    for (name, furl) in &d.downloads {
        let lower = name.to_lowercase();
        let want_pdf = lower.ends_with(".pdf") && (with_pdf || pdf_needed);
        let keep = is_word(name) || want_pdf;
        if !keep {
            files.push(FileRef {
                name: name.clone(),
                url: furl.clone(),
                ..Default::default()
            });
            continue;
        }
        // File hỏng ở nguồn (vd. 404) không làm mất cả văn bản: ghi URL, để trống đường dẫn.
        let r = match f.get(furl) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("  ! không tải được {name}: {e:#}");
                files.push(FileRef {
                    name: name.clone(),
                    url: furl.clone(),
                    ..Default::default()
                });
                continue;
            }
        };
        let local = store.write_raw_file(SOURCE, id, name, &r.body)?;
        files.push(FileRef {
            name: name.clone(),
            url: furl.clone(),
            path: Some(local),
            sha256: Some(sha256_hex(&r.body)),
            bytes: Some(r.body.len() as u64),
            content_type: Some(r.content_type),
        });
    }
    let label = format!(
        "{} {}",
        d.attrs.get("Loại văn bản").cloned().unwrap_or_default(),
        d.attrs.get("Số, ký hiệu").cloned().unwrap_or_default()
    );
    let meta = RawMeta {
        source: SOURCE.into(),
        id: id.into(),
        url,
        fetched_at,
        page_sha256: sha256_hex(&page.body),
        attrs: d.attrs,
        cong_bao_url: d.cong_bao_url,
        cong_bao_title: d.cong_bao_title,
        files,
    };
    store.write_raw_meta(&meta)?;
    Ok(label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_and_detail() {
        let list = r#"<a href="/van-ban/luat-so-24-2026-qh16-470458.htm">x</a>
            <a href="/van-ban/luat-so-24-2026-qh16-470458.htm#print">p</a>
            <a href="/van-ban/luat-so-23-2026-qh16-470457.htm">y</a> var totalPageSodo = 35;"#;
        assert_eq!(parse_list(list).len(), 2);
        assert_eq!(parse_total_pages(list), Some(35));

        let html = r#"<div class="popup__detail--thuoctinh"><div class="row"><span class="name"> Số, ký hiệu </span>
            <div class="value"><span class="child-value"> 24/2026/QH16 </span></div></div>
            <div class="row"><span class="name">Cơ quan ban hành</span><div class="value">QU&#x1ED0;C H&#x1ED8;I </div></div>
            <div class="row"><span class="name">Công báo</span><div class="value"><a href="/cong-bao/519-47470.htm" title="Công báo số 519 ngày 2026-09-22">519</a></div></div></div>
            <a href="https://g7.cdnchinhphu.vn/api/download/stream?Url=abc~~&amp;file_name=2026_519_24%2f2026%2fQH16.docx">t</a>"#;
        let d = parse_detail(html);
        assert_eq!(d.attrs["Số, ký hiệu"], "24/2026/QH16");
        assert_eq!(d.attrs["Cơ quan ban hành"], "QUỐC HỘI");
        assert_eq!(
            d.cong_bao_url.as_deref(),
            Some("https://congbao.chinhphu.vn/cong-bao/519-47470.htm")
        );
        assert_eq!(d.downloads[0].0, "2026_519_24/2026/QH16.docx");

        // Trang từ cuối tháng 12/2026: tên file ở data-file, ảnh cùng máy chủ không tính.
        let moi = r##"<a href="https://congbaocdn.chinhphu.vn/1/2026/12/28/472153_signed.docx?download=1" data-atc="download" data-file="2026_663_59/2026/QH16.docx" target="_blank">2026_663_59/2026/QH16.docx</a>
            <a data-tepid="1" data-href="https://congbaocdn.chinhphu.vn/1/472153_signed.pdf">663</a><a data-atc="download" href="#">Tải về</a><img src="https://congbaocdn.chinhphu.vn/2/a.png">"##;
        let d = parse_detail(moi);
        assert_eq!(
            d.downloads,
            [(
                "2026_663_59/2026/QH16.docx".to_string(),
                "https://congbaocdn.chinhphu.vn/1/2026/12/28/472153_signed.docx?download=1"
                    .to_string()
            )]
        );
        assert_eq!(loai_slug("luat").unwrap(), "luat-l13");
    }

    #[test]
    fn loc_quy_pham() {
        assert!(slug_la_qppl(
            "/van-ban/quyet-dinh-so-53-2026-qd-ttg-471989.htm"
        ));
        assert!(slug_la_qppl("/van-ban/luat-so-24-2026-qh16-470458.htm"));
        assert!(slug_la_qppl("/van-ban/nghi-dinh-so-12-1999-nd-cp-100.htm"));
        assert!(!slug_la_qppl(
            "/van-ban/quyet-dinh-so-2220-qd-ttg-470965.htm"
        ));
        assert!(!slug_la_qppl("/van-ban/nghi-quyet-so-418-nq-cp-472099.htm"));
        assert!(!slug_la_qppl(
            "/van-ban/quyet-dinh-so-1999-qd-ttg-472000.htm"
        ));
        assert!(!slug_la_qppl(
            "/van-ban/van-ban-hop-nhat-so-18-vbhn-vpqh-5.htm"
        ));
    }
}
