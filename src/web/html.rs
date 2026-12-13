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

/// Đặt chế độ sáng / tối trước khi vẽ để không nháy sai màu. Không có JavaScript thì trang dùng bản sáng.
const HEAD_JS: &str = r#"(function(){var d=document.documentElement,m='auto';try{m=localStorage.getItem('luat-mode')||'auto'}catch(e){}if(!/^(auto|light|dark)$/.test(m))m='auto';var h=new Date().getHours();d.dataset.pref=m;d.dataset.mode=m==='auto'?(h>=6&&h<18?'light':'dark'):m})()"#;

const ICON_MODE: &str = r#"<svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="8" r="6.2" fill="none" stroke="currentColor" stroke-width="1.6"/><path d="M8 1.8a6.2 6.2 0 0 1 0 12.4z" fill="currentColor"/></svg>"#;
const ICON_WARN: &str = r#"<svg viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="M9 2 16.5 15.5h-15z" stroke-linejoin="round"/><path d="M9 7.2v4M9 13.2v.4" stroke-linecap="round"/></svg>"#;
const ICON_COPY: &str = r#"<svg viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true"><path pathLength="1" d="M4.5 4.5v-3h8v8h-3M1.5 4.5h8v8h-8z"/></svg>"#;
/// Biểu tượng nét mảnh 24 x 24, dùng màu chữ hiện tại.
macro_rules! ic {
    ($cls:literal, $body:literal) => {
        concat!(
            r#"<svg class="ic "#,
            $cls,
            r#"" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">"#,
            $body,
            "</svg>"
        )
    };
}
/// Cán cân: đòn cân và hai đĩa là nhóm riêng để nghiêng rồi tự cân bằng lại.
const ICON_CAN: &str = ic!(
    "can",
    r#"<path d="M12 5v15M8 20h8"/><circle cx="12" cy="4" r="1"/><g class="beam"><path d="M5 7h14"/><g class="pan l"><path d="M5 7 2.5 13h5zM2.5 13a2.5 2.5 0 0 0 5 0"/></g><g class="pan r"><path d="M19 7l-2.5 6h5zM16.5 13a2.5 2.5 0 0 0 5 0"/></g></g>"#
);
const ICON_BUA: &str = ic!(
    "bua",
    r#"<g class="head"><path d="m13.5 3.5 7 7M9.5 7.5l7 7M15.2 5.2l-4 4 3.6 3.6 4-4zM11.5 10.5l-8 8 2 2 8-8"/></g><path d="M13 21h8"/>"#
);
const ICON_TIM: &str = ic!(
    "",
    r#"<circle cx="11" cy="11" r="6.5"/><path d="m16 16 5 5"/>"#
);
const ICON_COT: &str = ic!(
    "",
    r#"<path d="M3 9l9-5 9 5M5 9v9M9.5 9v9M14.5 9v9M19 9v9M3 20h18"/>"#
);
const ICON_SO: &str = ic!("", r#"<path d="M4 20V10M10 20V4M16 20v-7M22 20H2"/>"#);
const ICON_VB: &str = ic!(
    "",
    r#"<path d="M7 3h8l4 4v14H7zM15 3v4h4M10 12h6M10 16h6"/>"#
);
const ICON_LICH: &str = ic!(
    "",
    r#"<rect x="4" y="5" width="16" height="15" rx="2"/><path d="M4 10h16M9 3v4M15 3v4"/>"#
);
const ICON_KHIEN: &str = ic!(
    "khien",
    r#"<path d="M12 3 5 6v5c0 4.5 3 8 7 10 4-2 7-5.5 7-10V6z"/><path class="tick" pathLength="1" d="m9 12 2.2 2.2L15.5 10"/>"#
);
const ICON_LEN: &str = ic!("", r#"<path d="M12 19V5M6 11l6-6 6 6"/>"#);

/// Ngôi sao viền vàng, giữa là cán cân đung đưa rồi đứng cân bằng khi mở trang.
const STAR: &str = r#"<svg class="star" viewBox="0 0 200 190" aria-hidden="true"><path pathLength="1" d="M100 10 120.2 72.2H185.6L132.7 110.6 152.9 172.8 100 134.4 47.1 172.8 67.3 110.6 14.4 72.2H79.8Z"/><path pathLength="1" d="M100 30.5 115.6 78.5H166L125.2 108.2 140.8 156.2 100 126.5 59.2 156.2 74.8 108.2 34 78.5H84.4Z"/><g class="can" transform="rotate(8 100 100)"><path d="M100 82v32M91 114h18"/><circle cx="100" cy="80.5" r="1.6"/><g class="beam"><path d="M82 86h36"/><g class="pan l"><path d="M82 86l-6 13h12zM76 99a6 6 0 0 0 12 0"/></g><g class="pan r"><path d="M118 86l-6 13h12zM112 99a6 6 0 0 0 12 0"/></g></g></g></svg>"#;
/// Ấn vuông "Đã đối chiếu nguồn". Cố ý không dùng dấu tròn để không giống con dấu cơ quan nhà nước.
const STAMP: &str = r#"<svg class="stamp" viewBox="0 0 100 100" role="img" aria-label="Đã đối chiếu nguồn: nội dung trích thẳng từ bản gốc có mã SHA-256"><defs><filter id="muc" x="-5%" y="-5%" width="110%" height="110%"><feTurbulence type="fractalNoise" baseFrequency=".9" numOctaves="2" seed="7"/><feDisplacementMap in="SourceGraphic" scale="1.6"/></filter></defs><g filter="url(#muc)" fill="currentColor" font-family="Source Serif 4,Georgia,serif" font-weight="800" text-anchor="middle"><rect x="4" y="4" width="92" height="92" rx="7" fill="none" stroke="currentColor" stroke-width="5"/><rect x="12" y="12" width="76" height="76" rx="3" fill="none" stroke="currentColor" stroke-width="1.2"/><text x="50" y="36" font-size="16">ĐÃ</text><text x="50" y="57" font-size="16">ĐỐI CHIẾU</text><text x="50" y="78" font-size="16">NGUỒN</text></g></svg>"#;

/// Mã phiên bản của CSS và JS nhúng, gắn vào URL để trình duyệt lấy bản mới sau mỗi lần triển khai.
pub fn asset_v() -> &'static str {
    static V: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    V.get_or_init(|| {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in super::STYLE_CSS.bytes().chain(super::APP_JS.bytes()) {
            h = (h ^ b as u64).wrapping_mul(0x100000001b3);
        }
        format!("{:08x}", h as u32)
    })
}

/// Một trang: `cur` là mục đang mở trên thanh điều hướng, `hero` là mảng tràn ngang phía trên nội dung.
pub struct Page<'a> {
    pub title: &'a str,
    pub q: &'a str,
    pub cur: &'a str,
    pub hero: Option<String>,
    pub body: String,
}

pub fn layout(app: &App, p: Page) -> String {
    let b = &app.base;
    let asof = app
        .as_of
        .map(|t| vn_datetime(&t).split(' ').next().unwrap_or("").to_string())
        .unwrap_or_else(|| "chưa xác định".into());
    let cur = |k: &str| {
        if p.cur == k {
            r#" aria-current="page""#
        } else {
            ""
        }
    };
    // Trang chủ đã có ô tìm lớn nên thanh đầu trang không lặp lại ô tìm.
    let search = if p.hero.is_some() {
        r#"<span class="gap"></span>"#.to_string()
    } else {
        format!(
            r#"<form class="hq" action="{b}/tim" method="get" role="search"><input type="search" name="q" value="{qv}" placeholder="Từ khóa, số hiệu (gõ có dấu hoặc không dấu)" aria-label="Từ khóa, số hiệu hoặc tên văn bản"><button aria-label="Tìm">{ICON_BUA}</button></form>"#,
            qv = esc(p.q)
        )
    };
    format!(
        r#"<!doctype html>
<html lang="vi"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title} | Tra cứu luật</title>
<script>{HEAD_JS}</script>
<link rel="preload" href="{b}/static/fonts/be-vietnam-pro-vietnamese-400-normal.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="{b}/static/style.css?v={v}">
<script src="{b}/static/app.js?v={v}" defer></script>
</head><body>
<div class="bar" aria-hidden="true"></div>
<header class="top"><div class="wrap">
<a class="brand" href="{b}/"><span class="an" aria-hidden="true">{ICON_CAN}</span>Tra cứu luật</a>
<nav aria-label="Chính"><a href="{b}/"{c0}>{ICON_TIM}Tìm kiếm</a><a href="{b}/danh-muc"{c1}>{ICON_COT}Danh mục</a><a href="{b}/tong-hop"{c2}>{ICON_SO}Tổng hợp</a></nav>
{search}
<button class="modebtn" id="modeBtn" type="button" hidden>{ICON_MODE}<span id="modeTxt">Theo giờ</span></button>
</div></header>
<main>{hero}<div class="wrap page">{body}</div></main>
<footer><div class="wrap"><span class="fmark">{ICON_CAN}</span><div><p>Dữ liệu tổng hợp đến ngày {asof}. Nguồn và bản gốc của từng văn bản ghi ở Phiếu nguồn trên trang văn bản đó.</p><p>Trang tra cứu cá nhân, không phải cổng thông tin nhà nước. Nội dung trích tự động; khi cần căn cứ pháp lý, hãy đối chiếu bản gốc.</p></div></div></footer>
<button class="totop" type="button" aria-label="Lên đầu trang" hidden>{ICON_LEN}</button>
</body></html>"#,
        title = esc(p.title),
        v = asset_v(),
        c0 = cur("tim"),
        c1 = cur("danh-muc"),
        c2 = cur("tong-hop"),
        hero = p.hero.as_deref().unwrap_or(""),
        body = p.body,
    )
}

pub fn fmt_num(n: usize) -> String {
    crate::build::fmt_num(n)
}

/// Tên nguồn để hiện cạnh mỗi dòng: lấy tên ghi trong danh mục, không có thì lấy tên miền của URL nguồn.
fn nguon_label(it: &CatItem) -> String {
    if let Some(t) = it.nguon_ten.as_deref().filter(|t| !t.is_empty()) {
        return t.to_string();
    }
    url::Url::parse(&it.nguon)
        .ok()
        .and_then(|u| {
            u.host_str()
                .map(|h| h.trim_start_matches("www.").to_string())
        })
        .unwrap_or_else(|| "không nêu".into())
}

/// Dòng nguồn dưới mỗi kết quả: tên nguồn, số hiệu, liên kết về trang nguồn.
fn src_line(it: &CatItem) -> String {
    let mut s = format!(
        r#"<ul class="src num"><li>{ICON_KHIEN}<b>Nguồn</b> {}</li>"#,
        esc(&nguon_label(it))
    );
    if !it.so_ky_hieu.is_empty() {
        let _ = write!(s, "<li>Số {}</li>", esc(&it.so_ky_hieu));
    }
    if it.nguon.starts_with("https://") || it.nguon.starts_with("http://") {
        let _ = write!(
            s,
            r#"<li><a href="{}" rel="noopener" target="_blank">Trang nguồn</a></li>"#,
            esc(&it.nguon)
        );
    }
    s.push_str("</ul>");
    s
}

fn item_link(app: &App, it: &CatItem) -> String {
    let date = it
        .ngay_ban_hanh
        .as_ref()
        .map(vn_date)
        .unwrap_or_else(|| "không nêu".into());
    let nam = it.nam();
    let ty = if it.trich_yeu.is_empty() {
        &it.so_ky_hieu
    } else {
        &it.trich_yeu
    };
    format!(
        r#"<li class="hit"><div class="dieu">{loai}<b class="num y">{nam}</b></div><div><h3><a href="{b}/van-ban/{id}">{ty}</a></h3><p class="vb num">{cq}, ban hành {date}, {n} điều</p>{src}</div></li>"#,
        b = app.base,
        id = esc(&it.id),
        loai = esc(&it.loai),
        ty = esc(ty),
        cq = esc(&it.co_quan),
        n = it.so_dieu,
        src = src_line(it),
    )
}

pub fn home(app: &App) -> String {
    let b = &app.base;
    let asof = app
        .as_of
        .map(|t| vn_datetime(&t).split(' ').next().unwrap_or("").to_string())
        .unwrap_or_else(|| "chưa xác định".into());
    let total_dieu: usize = app.catalog.iter().map(|c| c.so_dieu).sum();
    let mut scope = String::from(
        r#"<input class="vh" type="radio" name="loai" id="s0" value="" checked><label for="s0">Tất cả</label>"#,
    );
    for (i, (l, _)) in app.loai_counts.iter().take(3).enumerate() {
        let _ = write!(
            scope,
            r#"<input class="vh" type="radio" name="loai" id="s{n}" value="{v}"><label for="s{n}">{v}</label>"#,
            n = i + 1,
            v = esc(l)
        );
    }
    let mut tries = String::new();
    for q in [
        "thời hạn sử dụng đất",
        "hành vi bị nghiêm cấm",
        "bảo hiểm thất nghiệp",
    ] {
        let _ = write!(tries, r#"<a href="{b}/tim?q={}">{}</a>"#, qs(q), esc(q));
    }
    let hero = format!(
        r#"<section class="hero">{STAR}<div class="wrap">
<h1><span>Tra đúng điều luật.</span><span>Thấy rõ nguồn gốc.</span></h1>
<p class="lede">Tìm tới từng điều. Mỗi văn bản ghi rõ lấy từ đâu, tải ngày nào và mã đối chiếu với bản gốc.</p>
<form class="q" action="{b}/tim" method="get" role="search">
<div class="scope" role="radiogroup" aria-label="Phạm vi tìm">{scope}</div>
<div class="row"><div class="field"><input type="search" name="q" required placeholder="Từ khóa, số hiệu hoặc tên văn bản" aria-label="Từ khóa, số hiệu hoặc tên văn bản"></div><button class="btn">{ICON_BUA}<span>Tìm điều luật</span></button></div>
</form>
<p class="try">Thử nhanh {tries}</p>
<ul class="asof num"><li>{ICON_LICH}<b>{asof}</b>dữ liệu tổng hợp đến ngày</li><li>{ICON_VB}<b>{nvb}</b>văn bản</li><li>{ICON_CAN}<b>{nd}</b>điều đã tách</li><li>{ICON_COT}<b>{nl}</b>loại văn bản</li></ul>
</div></section>"#,
        nvb = fmt_num(app.catalog.len()),
        nd = fmt_num(total_dieu),
        nl = app.loai_counts.len(),
    );
    let mut s = String::new();
    let _ = write!(
        s,
        r#"<h2 class="sec" style="margin-top:0">{ICON_COT}Theo loại văn bản</h2><div class="chips">"#
    );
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
    let _ = write!(
        s,
        r#"<h2 class="sec">{ICON_VB}Mới ban hành</h2><ol class="res">"#
    );
    for it in app.catalog.iter().take(12) {
        s.push_str(&item_link(app, it));
    }
    s.push_str("</ol>");
    layout(
        app,
        Page {
            title: "Trang chủ",
            q: "",
            cur: "tim",
            hero: Some(hero),
            body: s,
        },
    )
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
        "<h1>{}</h1><p class=\"lede num\">{} văn bản, mới ban hành trước.</p>",
        esc(&title),
        fmt_num(items.len())
    );
    s.push_str(&filter_form(app, "danh-muc", "", p.loai, p.nam));
    if items.is_empty() {
        s.push_str(
            concat!(
                r#"<p class="empty">"#,
                ic!(
                    "lech",
                    r#"<path d="M12 5v15M8 20h8M5 9l14-4M5 9l-2.5 6h5zM2.5 15a2.5 2.5 0 0 0 5 0M19 5l-2.5 6h5zM16.5 11a2.5 2.5 0 0 0 5 0"/>"#
                ),
                "<span>Không có văn bản nào khớp bộ lọc. Hãy chọn loại hoặc năm khác.</span></p>"
            ),
        );
    } else {
        s.push_str(r#"<ol class="res">"#);
        for it in items.iter().skip(p.page * PER).take(PER) {
            s.push_str(&item_link(app, it));
        }
        s.push_str("</ol>");
        let extra = format!("loai={}&nam={}", qs(p.loai), qs(p.nam));
        s.push_str(&pager(app, "danh-muc", &extra, p.page, items.len(), PER));
    }
    layout(
        app,
        Page {
            title: &title,
            q: "",
            cur: "danh-muc",
            hero: None,
            body: s,
        },
    )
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
    s.push_str(r#"</select><button>Lọc</button></form>"#);
    s
}

fn pager(app: &App, path: &str, extra: &str, page: usize, total: usize, per: usize) -> String {
    let pages = total.div_ceil(per);
    if pages <= 1 {
        return String::new();
    }
    let mut s = String::from(r#"<nav class="pager num" aria-label="Phân trang">"#);
    if page > 0 {
        let _ = write!(
            s,
            r#"<a href="{}/{path}?{extra}&trang={}" rel="prev">Trang trước</a>"#,
            app.base, page
        );
    }
    let _ = write!(s, "<span>Trang {} / {}</span>", page + 1, pages);
    if page + 1 < pages {
        let _ = write!(
            s,
            r#"<a href="{}/{path}?{extra}&trang={}" rel="next">Trang sau</a>"#,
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
        "<h1>Kết quả cho “{}”</h1><p class=\"lede num\">{} kết quả, mỗi điều là một kết quả.</p>",
        esc(q),
        fmt_num(r.total)
    );
    s.push_str(&filter_form(app, "tim", q, loai, nam));
    if r.hits.is_empty() {
        s.push_str(concat!(
            r#"<p class="empty">"#,
            ic!(
                "lech",
                r#"<path d="M12 5v15M8 20h8M5 9l14-4M5 9l-2.5 6h5zM2.5 15a2.5 2.5 0 0 0 5 0M19 5l-2.5 6h5zM16.5 11a2.5 2.5 0 0 0 5 0"/>"#
            ),
            "<span>Không tìm thấy điều nào khớp. Hãy thử từ khóa ngắn hơn, bỏ bộ lọc, hoặc đặt cụm từ trong ngoặc kép để tìm đúng cụm.</span></p>"
        ));
    } else {
        s.push_str(r#"<ol class="res">"#);
        for h in &r.hits {
            let href = if h.anchor.is_empty() {
                format!("{}/van-ban/{}", app.base, esc(&h.id))
            } else {
                format!("{}/van-ban/{}#{}", app.base, esc(&h.id), esc(&h.anchor))
            };
            let cat = app.by_id.get(&h.id).map(|&i| &app.catalog[i]);
            let src = cat.map(src_line).unwrap_or_default();
            let ty = cat.map(|c| c.trich_yeu.as_str()).unwrap_or("");
            // Cột trái: số Điều thật lớn. Kết quả là cả văn bản thì ghi "Văn bản".
            let dieu = h.heading.strip_prefix("Điều ").filter(|_| h.kind == "dieu");
            let (left, t, m) = match dieu {
                Some(rest) => {
                    let (so, ten) = rest.split_once(". ").unwrap_or((rest, ""));
                    let cls = if so.chars().count() > 3 {
                        "num s"
                    } else {
                        "num"
                    };
                    let t = if ten.is_empty() {
                        format!("Điều {so}")
                    } else {
                        ten.to_string()
                    };
                    (
                        format!(r#"Điều<b class="{cls}">{}</b>"#, esc(so)),
                        t,
                        h.title.clone(),
                    )
                }
                None => {
                    let t = if ty.is_empty() { h.title.as_str() } else { ty };
                    ("Văn bản".to_string(), t.to_string(), h.title.clone())
                }
            };
            let _ = write!(
                s,
                r#"<li class="hit"><div class="dieu">{left}</div><div><h3><a href="{href}">{t}</a></h3><p class="vb num">{m}</p><p class="snip">{snip}</p>{src}</div></li>"#,
                t = esc(&t),
                m = esc(&m),
                snip = h.snippet_html,
            );
        }
        s.push_str("</ol>");
        let extra = format!("q={}&loai={}&nam={}", qs(q), qs(loai), qs(nam));
        s.push_str(&pager(app, "tim", &extra, page, r.total.min(1000), per));
    }
    layout(
        app,
        Page {
            title: &format!("Tìm: {q}"),
            q,
            cur: "tim",
            hero: None,
            body: s,
        },
    )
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
    let mut toc = String::new();
    let mut body = String::new();
    let mut in_table = false;
    let mut in_art = false;
    for (i, n) in d.cau_truc.iter().enumerate() {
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
        if in_art {
            body.push_str("</section>");
            in_art = false;
        }
        if n.kind == Kind::Dieu {
            let a = super::search::anchor_of(&n.so);
            let _ = write!(
                body,
                r##"<section class="art" id="{a}"><h4><span>Điều {so}.</span> <span class="t">{ten}</span> <a class="p" href="#{a}" title="Liên kết tới điều này" aria-label="Liên kết tới Điều {so}">§</a><button class="copy" type="button" hidden>{ICON_COPY}<span>Chép trích dẫn</span></button></h4>"##,
                a = esc(&a),
                so = esc(&n.so),
                ten = esc(&n.tieu_de),
            );
            in_art = true;
            let _ = write!(
                toc,
                r##"<a class="lv3" href="#{}">{}</a>"##,
                esc(&a),
                esc(&n.heading())
            );
        } else if lv > 0 {
            let id = format!("m{i}");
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
    if in_art {
        body.push_str("</section>");
    }
    let opt = |x: &Option<chrono::NaiveDate>| {
        x.as_ref()
            .map(vn_date)
            .unwrap_or_else(|| "không nêu".into())
    };
    let or_none = |x: &str| {
        if x.is_empty() {
            "không nêu".to_string()
        } else {
            x.to_string()
        }
    };
    let mut facts = String::from(r#"<dl class="facts num">"#);
    for (k, v) in [
        ("Số, ký hiệu", or_none(&d.so_ky_hieu)),
        ("Cơ quan ban hành", or_none(&d.co_quan)),
        ("Ngày ban hành", opt(&d.ngay_ban_hanh)),
        ("Ngày hiệu lực", opt(&d.ngay_hieu_luc)),
        ("Người ký", or_none(&d.nguoi_ky)),
        ("Số điều", fmt_num(d.so_dieu)),
    ] {
        let _ = write!(facts, "<div><dt>{k}</dt><dd>{}</dd></div>", esc(&v));
    }
    facts.push_str("</dl>");

    // Phiếu nguồn: tên nguồn lấy từ dữ liệu của từng văn bản (Công báo, vanban.chinhphu.vn, nhập tay...).
    let ten_nguon = or_none(&d.nguon.ten);
    let has_url = d.nguon.url.starts_with("https://") || d.nguon.url.starts_with("http://");
    let ngay_tai = vn_datetime(&d.nguon.fetched_at);
    let mut src = String::from(r#"<dl class="num"><div><dt>Lấy từ</dt><dd>"#);
    if has_url {
        let _ = write!(
            src,
            r#"<a href="{}" rel="noopener" target="_blank">{}</a>"#,
            esc(&d.nguon.url),
            esc(&ten_nguon)
        );
    } else {
        src.push_str(&esc(&ten_nguon));
    }
    src.push_str("</dd></div>");
    if let (Some(t), Some(u)) = (&d.nguon.cong_bao, &d.nguon.cong_bao_url) {
        let _ = write!(
            src,
            r#"<div><dt>Đăng trên</dt><dd><a href="{}" rel="noopener" target="_blank">{}</a></dd></div>"#,
            esc(u),
            esc(t)
        );
    }
    let mut co_ma = false;
    if !d.nguon.files.is_empty() {
        src.push_str("<div><dt>Bản gốc</dt>");
        for f in &d.nguon.files {
            // Có kho bản gốc (R2) thì trỏ về đó; không thì về URL của nguồn.
            let href = match (&app.goc_base, &f.path) {
                (Some(base), Some(p)) => format!("{}/{}", base.trim_end_matches('/'), p),
                _ => f.url.clone(),
            };
            let sha = match f.sha256.as_deref() {
                Some(h) => {
                    co_ma = true;
                    format!(
                        r#"<br><code title="Mã SHA-256 của file gốc: {}">SHA-256 {}…</code>"#,
                        esc(h),
                        esc(&h[..16.min(h.len())])
                    )
                }
                None => String::new(),
            };
            let _ = write!(
                src,
                r#"<dd><a href="{}" rel="noopener">{}</a>{sha}</dd>"#,
                esc(&href),
                esc(&f.name)
            );
        }
        src.push_str("</div>");
    }
    let _ = write!(
        src,
        "<div><dt>Ngày tải</dt><dd>{}</dd></div></dl>",
        esc(&ngay_tai)
    );
    if has_url {
        let _ = write!(
            src,
            r#"<div class="acts"><a href="{}" rel="noopener" target="_blank">Mở trang nguồn</a></div>"#,
            esc(&d.nguon.url)
        );
    }
    // Ghi chú về cách trích. Bản nhận dạng chữ (OCR) có thể sai chữ nên cảnh báo nổi bật ngay đầu trang.
    let ocr = d.ghi_chu.as_deref().is_some_and(|g| g.contains("OCR"));
    let note = match d.ghi_chu.as_deref() {
        Some(g) if ocr => format!(
            r#"<p class="warn ocr" role="note">{ICON_WARN}<span><b>Nội dung nhận dạng từ bản scan, có thể sai chữ</b>{}</span></p>"#,
            esc(g)
        ),
        Some(g) => format!(
            r#"<p class="warn" role="note">{ICON_WARN}<span>{}</span></p>"#,
            esc(g)
        ),
        None => String::new(),
    };
    // Chỉ đóng ấn khi nội dung trích thẳng từ bản gốc có mã SHA-256, không qua chuyển đổi hay nhận dạng chữ.
    let stamp = if co_ma && d.ghi_chu.is_none() {
        STAMP
    } else {
        ""
    };
    let cite = format!(
        "{title}. Nguồn: {ten_nguon}{}, tải ngày {}.",
        if has_url {
            format!(", {}", d.nguon.url)
        } else {
            String::new()
        },
        ngay_tai.split(' ').next().unwrap_or(""),
    );
    let (toc_html, cls) = if d.so_dieu > 0 {
        (
            format!(
                r#"<details class="toc" open><summary>{ICON_VB}Mục lục</summary><nav aria-label="Mục lục">{toc}</nav></details>"#
            ),
            "doc",
        )
    } else {
        (String::new(), "doc notoc")
    };
    let s = format!(
        r#"<div class="{cls}">{toc_html}<article data-cite="{cite}"><p class="kind">{loai}, {cq}</p><h1 class="title">{t}</h1><p class="sub">{ty}</p>{facts}{note}<div class="body">{body}</div></article><aside class="side" aria-label="Nguồn của văn bản"><div class="box">{stamp}<h2>{ICON_KHIEN}Phiếu nguồn</h2>{src}</div><p class="legal">Trang tra cứu cá nhân, không phải cổng thông tin nhà nước. Khi cần căn cứ pháp lý, hãy dùng bản gốc ở nguồn ghi trên.</p></aside></div>"#,
        cite = esc(&cite),
        loai = esc(&d.loai),
        cq = esc(&or_none(&d.co_quan)),
        t = esc(&title),
        ty = esc(&d.trich_yeu),
    );
    layout(
        app,
        Page {
            title: &title,
            q: "",
            cur: "",
            hero: None,
            body: s,
        },
    )
}

pub fn tong_hop(app: &App) -> String {
    let mut s = String::from("<h1>Tổng hợp kho dữ liệu</h1>");
    let asof = app
        .as_of
        .map(|t| vn_datetime(&t))
        .unwrap_or_else(|| "chưa xác định".into());
    let _ = write!(
        s,
        r#"<p class="lede num">Dữ liệu tổng hợp đến {asof}. Các loại văn bản dưới đây đã được đối chiếu với nguồn tại thời điểm trên; văn bản đăng sau thời điểm này chưa có trong kho.</p>"#
    );
    let _ = write!(
        s,
        r#"<h2 class="sec" style="margin-top:0">{ICON_COT}Số văn bản theo loại</h2><div class="chips">"#
    );
    for (l, n) in &app.loai_counts {
        let _ = write!(
            s,
            r#"<a class="chip" href="{}/danh-muc?loai={}">{}<small>{} văn bản</small></a>"#,
            app.base,
            qs(l),
            esc(l),
            fmt_num(*n)
        );
    }
    s.push_str("</div>");
    let _ = write!(
        s,
        r#"<h2 class="sec">{ICON_LICH}Số văn bản theo năm ban hành</h2><div class="chips">"#
    );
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
    layout(
        app,
        Page {
            title: "Tổng hợp",
            q: "",
            cur: "tong-hop",
            hero: None,
            body: s,
        },
    )
}

pub fn not_found(app: &App) -> String {
    let body = format!(
        r#"<h1>Không có trang này</h1><p class="empty">{ICON_CAN}<span>Đường dẫn không khớp trang nào. Hãy về <a href="{b}/">trang tìm kiếm</a> hoặc mở <a href="{b}/danh-muc">danh mục văn bản</a>.</span></p>"#,
        b = app.base
    );
    layout(
        app,
        Page {
            title: "Không tìm thấy",
            q: "",
            cur: "",
            hero: None,
            body,
        },
    )
}
