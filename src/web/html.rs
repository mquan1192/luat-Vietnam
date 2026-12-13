//! Dựng HTML ở máy chủ (không cần JavaScript).

use super::{App, CatItem};
use crate::build::{vn_date, vn_datetime, VanBan};
use crate::structure::Kind;
use std::fmt::Write as _;

pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            c => o.push(c),
        }
    }
    o
}

/// Mã hóa tham số URL.
pub fn qs(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

pub fn layout(app: &App, title: &str, q: &str, body: &str) -> String {
    let b = &app.base;
    let asof = app
        .as_of
        .map(|t| vn_datetime(&t).split(' ').next().unwrap_or("").to_string())
        .unwrap_or_else(|| "chưa xác định".into());
    format!(
        r#"<!doctype html>
<html lang="vi"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title} · Tra cứu luật</title>
<link rel="stylesheet" href="{b}/static/style.css">
</head><body>
<header class="top"><div class="wrap">
<a class="brand" href="{b}/">Tra cứu <span>luật</span></a>
<nav class="main"><a href="{b}/danh-muc">Danh mục</a><a href="{b}/tong-hop">Tổng hợp</a></nav>
<form class="q" action="{b}/tim" method="get" role="search"><input type="search" name="q" value="{qv}" placeholder="Tìm điều luật, số hiệu, từ khóa (gõ có dấu hoặc không dấu)" aria-label="Từ khóa"><button>Tìm</button></form>
</div></header>
<main><div class="wrap">{body}</div></main>
<footer><div class="wrap">Dữ liệu tổng hợp đến ngày {asof} từ Công báo (congbao.chinhphu.vn). Nội dung trích tự động; khi cần căn cứ pháp lý, đối chiếu bản gốc ghi ở mỗi văn bản.</div></footer>
</body></html>"#,
        title = esc(title),
        qv = esc(q),
    )
}

pub fn fmt_num(n: usize) -> String {
    crate::build::fmt_num(n)
}

fn item_link(app: &App, it: &CatItem) -> String {
    let date = it.ngay_ban_hanh.as_ref().map(vn_date).unwrap_or_default();
    format!(
        r#"<a class="item" href="{b}/van-ban/{id}"><div class="t"><span class="tag">{loai}</span>{so}</div><div class="s">{ty}</div><div class="m">{cq} · ban hành {date} · {n} điều</div></a>"#,
        b = app.base,
        id = esc(&it.id),
        loai = esc(&it.loai),
        so = esc(&it.so_ky_hieu),
        ty = esc(&it.trich_yeu),
        cq = esc(&it.co_quan),
        n = it.so_dieu,
    )
}

pub fn home(app: &App) -> String {
    let mut s = String::new();
    let asof = app
        .as_of
        .map(|t| vn_datetime(&t))
        .unwrap_or_else(|| "chưa xác định".into());
    let total_dieu: usize = app.catalog.iter().map(|c| c.so_dieu).sum();
    let _ = write!(
        s,
        r#"<section class="hero"><h1>Tra cứu văn bản pháp luật Việt Nam</h1>
<p class="lede">Tìm tới từng điều trong Luật và Văn bản hợp nhất đăng trên Công báo. <span class="asof">Tổng hợp đến {asof}</span></p>
<form class="q" action="{b}/tim" method="get"><input type="search" name="q" autofocus placeholder="Ví dụ: thời hạn sử dụng đất, 45/2013/QH13, bao hiem that nghiep"><button>Tìm</button></form>
<div class="stats"><div class="stat"><b>{nvb}</b><span>văn bản</span></div><div class="stat"><b>{nd}</b><span>điều đã tách</span></div><div class="stat"><b>{nl}</b><span>loại văn bản</span></div></div>
</section>"#,
        b = app.base,
        nvb = fmt_num(app.catalog.len()),
        nd = fmt_num(total_dieu),
        nl = app.loai_counts.len(),
    );
    s.push_str(r#"<h2 class="sec">Theo loại văn bản</h2><div class="chips">"#);
    for (l, n) in &app.loai_counts {
        let _ = write!(
            s,
            r#"<a class="chip" href="{}/danh-muc?loai={}">{}<small>{}</small></a>"#,
            app.base,
            qs(l),
            esc(l),
            fmt_num(*n)
        );
    }
    s.push_str("</div>");
    s.push_str(r#"<h2 class="sec">Mới ban hành</h2><div class="list">"#);
    for it in app.catalog.iter().take(12) {
        s.push_str(&item_link(app, it));
    }
    s.push_str("</div>");
    layout(app, "Trang chủ", "", &s)
}

pub struct ListParams<'a> {
    pub loai: &'a str,
    pub nam: &'a str,
    pub page: usize,
}

pub fn danh_muc(app: &App, p: &ListParams) -> String {
    const PER: usize = 50;
    let items: Vec<&CatItem> = app
        .catalog
        .iter()
        .filter(|c| p.loai.is_empty() || c.loai == p.loai)
        .filter(|c| p.nam.is_empty() || c.nam() == p.nam)
        .collect();
    let mut s = String::new();
    let title = if p.loai.is_empty() {
        "Danh mục văn bản".to_string()
    } else {
        p.loai.to_string()
    };
    let _ = write!(
        s,
        "<h1>{}</h1><p class=\"lede\">{} văn bản, mới ban hành trước.</p>",
        esc(&title),
        fmt_num(items.len())
    );
    s.push_str(&filter_form(app, "danh-muc", "", p.loai, p.nam));
    if items.is_empty() {
        s.push_str(
            r#"<div class="list"><div class="empty">Không có văn bản phù hợp bộ lọc.</div></div>"#,
        );
    } else {
        s.push_str(r#"<div class="list">"#);
        for it in items.iter().skip(p.page * PER).take(PER) {
            s.push_str(&item_link(app, it));
        }
        s.push_str("</div>");
        let extra = format!("loai={}&nam={}", qs(p.loai), qs(p.nam));
        s.push_str(&pager(app, "danh-muc", &extra, p.page, items.len(), PER));
    }
    layout(app, &title, "", &s)
}

fn filter_form(app: &App, path: &str, q: &str, loai: &str, nam: &str) -> String {
    let mut s = format!(
        r#"<form class="filters" action="{}/{path}" method="get">"#,
        app.base
    );
    if !q.is_empty() {
        let _ = write!(s, r#"<input type="hidden" name="q" value="{}">"#, esc(q));
    }
    s.push_str(
        r#"<select name="loai" aria-label="Loại văn bản"><option value="">Mọi loại</option>"#,
    );
    for (l, n) in &app.loai_counts {
        let sel = if l == loai { " selected" } else { "" };
        let _ = write!(
            s,
            r#"<option value="{v}"{sel}>{v} ({n})</option>"#,
            v = esc(l),
            n = fmt_num(*n)
        );
    }
    s.push_str(r#"</select><select name="nam" aria-label="Năm ban hành"><option value="">Mọi năm</option>"#);
    for y in &app.years {
        let sel = if y == nam { " selected" } else { "" };
        let _ = write!(s, r#"<option{sel}>{y}</option>"#);
    }
    s.push_str(r#"</select><button class="chip on" style="cursor:pointer">Lọc</button></form>"#);
    s
}

fn pager(app: &App, path: &str, extra: &str, page: usize, total: usize, per: usize) -> String {
    let pages = total.div_ceil(per);
    if pages <= 1 {
        return String::new();
    }
    let mut s = String::from(r#"<nav class="pager">"#);
    if page > 0 {
        let _ = write!(
            s,
            r#"<a href="{}/{path}?{extra}&trang={}">← Trước</a>"#,
            app.base, page
        );
    }
    let _ = write!(s, "<span>Trang {} / {}</span>", page + 1, pages);
    if page + 1 < pages {
        let _ = write!(
            s,
            r#"<a href="{}/{path}?{extra}&trang={}">Sau →</a>"#,
            app.base,
            page + 2
        );
    }
    s.push_str("</nav>");
    s
}

pub fn results(
    app: &App,
    q: &str,
    loai: &str,
    nam: &str,
    page: usize,
    r: &super::search::Results,
    per: usize,
) -> String {
    let mut s = String::new();
    let _ = write!(
        s,
        "<h1>Kết quả cho “{}”</h1><p class=\"lede\">{} kết quả (mỗi điều là một kết quả).</p>",
        esc(q),
        fmt_num(r.total)
    );
    s.push_str(&filter_form(app, "tim", q, loai, nam));
    if r.hits.is_empty() {
        s.push_str(r#"<div class="list"><div class="empty">Không tìm thấy. Thử từ khóa ngắn hơn, bỏ bộ lọc, hoặc đặt cụm từ trong ngoặc kép để tìm đúng cụm.</div></div>"#);
    } else {
        s.push_str(r#"<div class="list">"#);
        for h in &r.hits {
            let href = if h.anchor.is_empty() {
                format!("{}/van-ban/{}", app.base, esc(&h.id))
            } else {
                format!("{}/van-ban/{}#{}", app.base, esc(&h.id), esc(&h.anchor))
            };
            let (t, m) = if h.kind == "dieu" {
                (esc(&h.heading), esc(&h.title))
            } else {
                (
                    format!("<span class=\"tag\">Văn bản</span>{}", esc(&h.title)),
                    String::new(),
                )
            };
            let _ = write!(
                s,
                r#"<a class="item" href="{href}"><div class="t">{t}</div><div class="m">{m}</div><div class="s">{}</div></a>"#,
                h.snippet_html
            );
        }
        s.push_str("</div>");
        let extra = format!("q={}&loai={}&nam={}", qs(q), qs(loai), qs(nam));
        s.push_str(&pager(app, "tim", &extra, page, r.total.min(1000), per));
    }
    layout(app, &format!("Tìm: {q}"), q, &s)
}

fn render_line(s: &mut String, line: &str, in_table: &mut bool) {
    if let Some(inner) = line.strip_prefix("| ").and_then(|l| l.strip_suffix(" |")) {
        if !*in_table {
            s.push_str("<table>");
            *in_table = true;
        }
        s.push_str("<tr>");
        for c in inner.split(" | ") {
            let _ = write!(s, "<td>{}</td>", esc(c));
        }
        s.push_str("</tr>");
        return;
    }
    if *in_table {
        s.push_str("</table>");
        *in_table = false;
    }
    let _ = write!(s, "<p>{}</p>", esc(line));
}

pub fn van_ban(app: &App, d: &VanBan) -> String {
    let title = if d.so_ky_hieu.is_empty() {
        d.loai.clone()
    } else {
        format!("{} {}", d.loai, d.so_ky_hieu)
    };
    let mut toc = String::from("<b>Mục lục</b>");
    let mut body = String::new();
    let mut in_table = false;
    for n in &d.cau_truc {
        let (tag, lv) = match n.kind {
            Kind::MoDau | Kind::Cuoi => ("h3", 0),
            Kind::Phan | Kind::Chuong | Kind::PhuLuc => ("h2", 1),
            Kind::Muc => ("h3", 2),
            Kind::Dieu => ("h4", 3),
        };
        if in_table {
            body.push_str("</table>");
            in_table = false;
        }
        if n.kind == Kind::Dieu {
            let a = super::search::anchor_of(&n.so);
            let _ = write!(
                body,
                r##"<h4 id="{a}">{h}<a class="p" href="#{a}" title="Liên kết tới điều này">#</a></h4>"##,
                h = esc(&n.heading())
            );
            let _ = write!(
                toc,
                r##"<a class="lv3" href="#{a}">{}</a>"##,
                esc(&n.heading())
            );
        } else if lv > 0 {
            let id = format!("m{}", toc.len());
            let _ = write!(body, r#"<{tag} id="{id}">{}</{tag}>"#, esc(&n.heading()));
            let _ = write!(
                toc,
                r##"<a class="lv{lv}" href="#{id}">{}</a>"##,
                esc(&n.heading())
            );
        } else {
            let _ = write!(body, "<{tag}>{}</{tag}>", esc(&n.heading()));
        }
        for line in &n.noi_dung {
            render_line(&mut body, line, &mut in_table);
        }
    }
    if in_table {
        body.push_str("</table>");
    }
    let opt = |x: &Option<chrono::NaiveDate>| {
        x.as_ref()
            .map(vn_date)
            .unwrap_or_else(|| "không nêu".into())
    };
    let mut meta = String::from(r#"<table class="meta">"#);
    for (k, v) in [
        ("Loại văn bản", d.loai.clone()),
        ("Số, ký hiệu", d.so_ky_hieu.clone()),
        ("Cơ quan ban hành", d.co_quan.clone()),
        ("Ngày ban hành", opt(&d.ngay_ban_hanh)),
        ("Ngày hiệu lực", opt(&d.ngay_hieu_luc)),
        (
            "Người ký",
            if d.nguoi_ky.is_empty() {
                "không nêu".into()
            } else {
                d.nguoi_ky.clone()
            },
        ),
    ] {
        let _ = write!(meta, "<tr><th>{k}</th><td>{}</td></tr>", esc(&v));
    }
    meta.push_str("</table>");
    let mut src = format!(
        r#"<div class="src"><b>Nguồn</b><ul><li><a href="{u}" rel="noopener" target="_blank">Trang văn bản trên Công báo</a> (tải lúc {t})</li>"#,
        u = esc(&d.nguon.url),
        t = esc(&vn_datetime(&d.nguon.fetched_at)),
    );
    if let (Some(t), Some(u)) = (&d.nguon.cong_bao, &d.nguon.cong_bao_url) {
        let _ = write!(
            src,
            r#"<li>Đăng trên <a href="{}" rel="noopener" target="_blank">{}</a></li>"#,
            esc(u),
            esc(t)
        );
    }
    for f in &d.nguon.files {
        // Có kho bản gốc (R2) thì trỏ về đó; không thì về URL của nguồn.
        let href = match (&app.goc_base, &f.path) {
            (Some(base), Some(p)) => format!("{}/{}", base.trim_end_matches('/'), p),
            _ => f.url.clone(),
        };
        let sha = f
            .sha256
            .as_deref()
            .map(|h| format!(" · sha256 <code>{}…</code>", &h[..12.min(h.len())]))
            .unwrap_or_default();
        let _ = write!(
            src,
            r#"<li>Bản gốc <a href="{}" rel="noopener">{}</a>{sha}</li>"#,
            esc(&href),
            esc(&f.name)
        );
    }
    src.push_str("</ul></div>");
    let note = d
        .ghi_chu
        .as_ref()
        .map(|g| format!(r#"<div class="note">{}</div>"#, esc(g)))
        .unwrap_or_default();
    let toc_html = if d.so_dieu > 0 {
        format!(r#"<aside class="toc">{toc}</aside>"#)
    } else {
        String::from("<div></div>")
    };
    let s = format!(
        r#"<div class="doc">{toc_html}<article class="paper"><h1>{t}</h1><p class="lede">{ty}</p>{meta}{src}{note}<div class="body">{body}</div></article></div>"#,
        t = esc(&title),
        ty = esc(&d.trich_yeu),
    );
    layout(app, &title, "", &s)
}

pub fn tong_hop(app: &App) -> String {
    let mut s = String::from("<h1>Tổng hợp kho dữ liệu</h1>");
    let asof = app
        .as_of
        .map(|t| vn_datetime(&t))
        .unwrap_or_else(|| "chưa xác định".into());
    let _ = write!(
        s,
        r#"<p class="lede"><span class="asof">Dữ liệu tổng hợp đến {asof}</span></p><p>Các loại văn bản dưới đây đã được đối chiếu với Công báo tại thời điểm trên; văn bản đăng sau thời điểm này chưa có trong kho.</p>"#
    );
    s.push_str(r#"<h2 class="sec">Số văn bản theo loại</h2><div class="list">"#);
    for (l, n) in &app.loai_counts {
        let _ = write!(
            s,
            r#"<a class="item" href="{}/danh-muc?loai={}"><div class="t">{}</div><div class="m">{} văn bản</div></a>"#,
            app.base,
            qs(l),
            esc(l),
            fmt_num(*n)
        );
    }
    s.push_str("</div>");
    s.push_str(r#"<h2 class="sec">Số văn bản theo năm ban hành</h2><div class="chips">"#);
    for y in &app.years {
        let n = app.catalog.iter().filter(|c| &c.nam() == y).count();
        let _ = write!(
            s,
            r#"<a class="chip" href="{}/danh-muc?nam={y}">{y}<small>{}</small></a>"#,
            app.base,
            fmt_num(n)
        );
    }
    s.push_str("</div>");
    layout(app, "Tổng hợp", "", &s)
}

pub fn not_found(app: &App) -> String {
    layout(
        app,
        "Không tìm thấy",
        "",
        r#"<div class="list"><div class="empty">Không có trang này.</div></div>"#,
    )
}
