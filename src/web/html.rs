//! Dựng HTML ở máy chủ (không cần JavaScript).

use super::search::Filt;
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

/// Đổi ngày dạng 2025-09-17 trong chuỗi của nguồn sang 17/09/2025 cho thống nhất cách ghi ngày.
fn vn_dates_in(s: &str) -> String {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"\b(\d{4})-(\d{2})-(\d{2})\b").unwrap())
        .replace_all(s, "$3/$2/$1")
        .into_owned()
}

/// Mã hóa tham số URL.
pub fn qs(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

/// Đặt chế độ sáng / tối trước khi vẽ để không nháy sai màu. Không có JavaScript thì trang dùng bản sáng.
/// Ở chế độ tự động, trang sáng từ lúc mặt trời mọc tới lúc lặn ở TP.HCM (`qlawTroi`), không theo cài đặt
/// sáng tối của máy: cùng công thức, tọa độ và cách làm với Khảo Huyền Kinh (web/giao-dien/boot.js).
/// Trình duyệt hoặc Dark Reader ép nền tối cũng không đổi được kết quả: ban ngày trang vẫn sáng.
/// Đứng trước là `qhomeUi` chép nguyên từ hợp đồng header chung: cookie `qhome_ui` giữ sáng tối và chữ to cho mọi
/// trang QHome, chưa có thì dùng lựa chọn cũ của riêng trang này. `data-tk` chỉ để giữ đúng chỗ cho nút tài khoản.
/// `chan()` tắt tấm phủ của Dark Reader ở kiểu Filter và Static, hai kiểu này không đọc `darkreader-lock`.
pub(crate) const HEAD_JS: &str = concat!(
    include_str!("qhome/qhome-ui.js"),
    r#"(function(){var d=document.documentElement,u=qhomeUi.read(),m='auto';try{m=localStorage.getItem('luat-mode')||'auto'}catch(e){}if(u)m=u.theme;if(!/^(auto|light|dark)$/.test(m))m='auto';window.qlawTroi=function(t){var R=Math.PI/180,P=2*Math.PI,s=Math.sin,lw=-106.7009*R,phi=10.7769*R,n=Math.round(t/864e5-10957.5-9e-4-lw/P);for(var k=n-1;k<n+2;k++){var j=9e-4+lw/P+k,m=R*(357.5291+.98560028*j),l=m+R*(1.9148*s(m)+.02*s(2*m)+3e-4*s(3*m)+102.9372)+Math.PI,D=Math.asin(s(l)*s(R*23.4397)),w=Math.acos((s(-.833*R)-s(phi)*s(D))/(Math.cos(phi)*Math.cos(D)))/P,g=(j+.0053*s(m)-.0069*s(2*l)+10957.5)*864e5;if(t>=g-w*864e5&&t<g+w*864e5)return true}return false};function dat(){d.dataset.mode=m==='auto'?(qlawTroi(Date.now())?'light':'dark'):m}d.dataset.pref=m;dat();if(u&&u.big)d.dataset.chuTo=1;function chan(){var s=document.getElementById('dark-reader-style');if(s&&s.media!=='not all')s.media='not all'}chan();new MutationObserver(chan).observe(document.head,{childList:true});try{var c=localStorage.getItem('luat-co');if(/^[1-5]$/.test(c))d.dataset.co=c;if(!u&&localStorage.getItem('luat-chu-to')==='1')d.dataset.chuTo=1;if(localStorage.getItem('luat-tk'))d.dataset.tk='';if(localStorage.getItem('luat-kinh')==='dac')d.setAttribute('data-lg-solid','')}catch(e){}d.classList.add('cho-js');addEventListener('load',function(){if(!d.classList.contains('js'))d.classList.remove('cho-js')})})()"#
);

/// Công tắc ba nấc: tự đổi theo mặt trời, luôn sáng, luôn tối; cùng thứ tự và cùng ba hình ở mọi trang QHome.
/// Là nhóm ô chọn nên phím mũi tên và trình đọc màn hình dùng được ngay; app.js đánh dấu nấc đang chọn.
/// Có hai bản trên trang (bày sẵn và trong Cài đặt) nên `ten` phải khác nhau.
fn cong_tac_mau(ten: &str, lop: &str) -> String {
    let nac = |v: &str, nhan: &str, hinh: &str| {
        format!(
            r#"<label title="{nhan}"><input type="radio" name="{ten}" value="{v}" aria-label="{nhan}">{hinh}</label>"#
        )
    };
    format!(
        r#"<div class="modebtn can-js{lop}" role="radiogroup" aria-label="Giao diện sáng, tối">{}{}{}</div>"#,
        nac(
            "auto",
            "Tự đổi theo mặt trời mọc, lặn",
            r#"<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="8" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 4a8 8 0 0 1 0 16z" fill="currentColor"/></svg>"#
        ),
        nac(
            "light",
            "Luôn sáng",
            r#"<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4.6" fill="currentColor"/><path d="M12 2.2v2.6M12 19.2v2.6M2.2 12h2.6M19.2 12h2.6M5.1 5.1l1.8 1.8M17.1 17.1l1.8 1.8M18.9 5.1l-1.8 1.8M6.9 17.1l-1.8 1.8" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"/></svg>"#
        ),
        nac(
            "dark",
            "Luôn tối",
            r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20.6 14.6A9 9 0 0 1 9.4 3.4a9 9 0 1 0 11.2 11.2z" fill="currentColor"/></svg>"#
        ),
    )
}

/// Nút bật tắt chữ to, cũng có hai bản trên trang.
fn nut_chu_to(lop: &str) -> String {
    format!(
        r#"<button class="chuto can-js{lop}" type="button" data-chu-to aria-pressed="false" aria-label="A+, Chữ to" title="Chữ to">A+</button>"#
    )
}

/// Nút tài khoản, luôn đứng ngoài cùng. HTML giống nhau cho mọi người: app.js hỏi `/api/me` rồi hiện đúng một trong
/// hai, khách thấy "Đăng nhập", người đã đăng nhập thấy chữ cái đầu của tên.
fn nut_tai_khoan(app: &App) -> String {
    let Some(tk) = &app.tai_khoan else {
        return String::new();
    };
    let khach = if tk.nut_dang_nhap {
        format!(
            r#"<a class="dnbtn" id="dnBtn" href="/auth/login" rel="nofollow" aria-label="Đăng nhập" hidden><span>Đăng nhập</span>{ICON_NGUOI}</a>"#
        )
    } else {
        String::new()
    };
    format!(
        r#"{khach}<div class="qh-m tk" id="tkM" hidden><button type="button" class="tkbtn" aria-expanded="false" aria-controls="m-tk" aria-label="Tài khoản"></button><div class="qh-bang" id="m-tk"><p translate="no"><b></b><small></small></p><button type="button" id="tkSo">Sổ của tôi</button><form method="post" action="/auth/logout"><button>Đăng xuất</button></form></div></div>"#
    )
}
pub(crate) const ICON_WARN: &str = r#"<svg viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="M9 2 16.5 15.5h-15z" stroke-linejoin="round"/><path d="M9 7.2v4M9 13.2v.4" stroke-linecap="round"/></svg>"#;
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
const ICON_NGUOI: &str = ic!(
    "nguoi",
    r#"<circle cx="12" cy="8" r="4"/><path d="M4 20c1-4 4-6 8-6s7 2 8 6"/>"#
);
const ICON_CAI: &str = ic!(
    "caidat",
    r#"<path d="M4 7h10M18 7h2M4 17h2M10 17h10"/><circle cx="16" cy="7" r="2"/><circle cx="8" cy="17" r="2"/>"#
);
pub(crate) const ICON_CAN: &str = ic!(
    "can",
    r#"<path d="M12 5v15M8 20h8"/><circle cx="12" cy="4" r="1"/><g class="beam"><path d="M5 7h14"/><g class="pan l"><path d="M5 7 2.5 13h5zM2.5 13a2.5 2.5 0 0 0 5 0"/></g><g class="pan r"><path d="M19 7l-2.5 6h5zM16.5 13a2.5 2.5 0 0 0 5 0"/></g></g>"#
);
pub(crate) const ICON_BUA: &str = ic!(
    "bua",
    r#"<g class="head"><path d="m13.5 3.5 7 7M9.5 7.5l7 7M15.2 5.2l-4 4 3.6 3.6 4-4zM11.5 10.5l-8 8 2 2 8-8"/></g><path d="M13 21h8"/>"#
);
pub(super) const ICON_TIM: &str = ic!(
    "",
    r#"<circle cx="11" cy="11" r="6.5"/><path d="m16 16 5 5"/>"#
);
const ICON_COT: &str = ic!(
    "",
    r#"<path d="M3 9l9-5 9 5M5 9v9M9.5 9v9M14.5 9v9M19 9v9M3 20h18"/>"#
);
const ICON_SO: &str = ic!("", r#"<path d="M4 20V10M10 20V4M16 20v-7M22 20H2"/>"#);
const ICON_XE: &str = ic!(
    "",
    r#"<path d="M4 16v-4l2-5h12l2 5v4zM4 12h16"/><path d="M7 16v2.5M17 16v2.5"/>"#
);
pub(crate) const ICON_VB: &str = ic!(
    "",
    r#"<path d="M7 3h8l4 4v14H7zM15 3v4h4M10 12h6M10 16h6"/>"#
);
pub(crate) const ICON_DIA_CAU: &str = ic!(
    "",
    r#"<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18"/>"#
);
pub(crate) const ICON_LICH: &str = ic!(
    "",
    r#"<rect x="4" y="5" width="16" height="15" rx="2"/><path d="M4 10h16M9 3v4M15 3v4"/>"#
);
pub(crate) const ICON_KHIEN: &str = ic!(
    "khien",
    r#"<path d="M12 3 5 6v5c0 4.5 3 8 7 10 4-2 7-5.5 7-10V6z"/><path class="tick" pathLength="1" d="m9 12 2.2 2.2L15.5 10"/>"#
);
const ICON_SOGHI: &str = ic!(
    "",
    r#"<path d="M6 3h12v18l-6-4-6 4z"/><path d="M9.5 8h5"/>"#
);
const ICON_IN: &str = ic!(
    "",
    r#"<path d="M7 9V3h10v6M7 18H4v-7h16v7h-3"/><path d="M7 14h10v7H7z"/>"#
);
const ICON_GH: &str = r#"<svg viewBox="0 0 16 16" aria-hidden="true"><path fill="currentColor" d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82a7.6 7.6 0 0 1 4 0c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8z"/></svg>"#;
pub(crate) const REPO: &str = "https://github.com/mquan1192/luat-Vietnam";
/// Tên thương hiệu hiển thị (tên cũ: Tra cứu luật / Luật Việt Nam). Repo, đường dẫn, biến môi trường giữ tên cũ.
pub const SITE: &str = "QLaw";
/// Phần sau tên trang trong thẻ title.
pub(crate) const DUOI_TIEU_DE: &str = " | QLaw";
const ICON_LEN: &str = ic!("", r#"<path d="M12 19V5M6 11l6-6 6 6"/>"#);
// Biểu tượng đầu mục của các khung ở trang kết quả tìm.
pub(super) const DM_TL: &str = ic!(
    "",
    r#"<path d="M5 4h14v12H11l-4 4v-4H5z"/><path d="M9 9h6M9 12h4"/>"#
);
pub(super) const DM_DIEU: &str = ic!(
    "",
    r#"<path d="M6 3h9l4 4v14H6z"/><path d="M9.5 12h6M9.5 16h6M14 3v5h5"/>"#
);
pub(super) const DM_AI: &str = ic!(
    "",
    r#"<rect x="5" y="8" width="14" height="11"/><path d="M12 8V4M9 12.5v2M15 12.5v2"/>"#
);
pub(super) const DM_KQ: &str = ic!("", r#"<path d="M4 6h16M4 12h16M4 18h10"/>"#);
/// Máy tính cầm tay: lối vào các công cụ tính.
pub(super) const ICON_TINH: &str = ic!(
    "",
    r#"<rect x="5" y="3" width="14" height="18" rx="2"/><path d="M8.5 7h7M8.5 12h.01M12 12h.01M15.5 12h.01M8.5 16.5h.01M12 16.5h.01M15.5 16.5h.01"/>"#
);
pub(super) const DM_I: &str = ic!(
    "",
    r#"<circle cx="12" cy="12" r="9"/><path d="M12 11v6M12 7v.5"/>"#
);
const ICON_LOC: &str = ic!("", r#"<path d="M4 6h16M7 12h10M10 18h4"/>"#);

/// Phác họa bản đồ Việt Nam (có Hoàng Sa, Trường Sa) với cán cân nằm trong khúc cong chữ S.
/// Đường bờ: Natural Earth 1:50m (phạm vi công cộng); các chấm đảo là vị trí gần đúng.
const BAN_DO: &str = include_str!("ban-do.svg");
/// Ấn son đầu trang: đứng yên, rê vào mới lắc một nhịp. Kèm ba dải màu dùng chung cho cán cân.
const DAU_TRANG: &str = include_str!("dau-trang.svg");
/// Ấn vuông "Đã đối chiếu nguồn". Cố ý không dùng dấu tròn để không giống con dấu cơ quan nhà nước.
const STAMP: &str = r#"<svg class="stamp" viewBox="0 0 100 100" role="img" aria-label="Đã đối chiếu nguồn: nội dung trích thẳng từ bản gốc có mã SHA-256"><defs><filter id="muc" x="-5%" y="-5%" width="110%" height="110%"><feTurbulence type="fractalNoise" baseFrequency=".9" numOctaves="2" seed="7"/><feDisplacementMap in="SourceGraphic" scale="1.6"/></filter></defs><g filter="url(#muc)" fill="currentColor" font-family="Source Serif 4,Georgia,serif" font-weight="800" text-anchor="middle"><rect x="4" y="4" width="92" height="92" rx="7" fill="none" stroke="currentColor" stroke-width="5"/><rect x="12" y="12" width="76" height="76" rx="3" fill="none" stroke="currentColor" stroke-width="1.2"/><text x="50" y="36" font-size="16">ĐÃ</text><text x="50" y="57" font-size="16">ĐỐI CHIẾU</text><text x="50" y="78" font-size="16">NGUỒN</text></g></svg>"#;

/// Mã phiên bản của CSS, JS và icon nhúng, gắn vào URL để trình duyệt lấy bản mới sau mỗi lần triển khai.
pub fn asset_v() -> &'static str {
    static V: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    V.get_or_init(|| {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in super::STYLE_CSS
            .bytes()
            .chain(super::APP_JS.bytes())
            .chain(super::LOGO_SVG.bytes())
            .chain(super::ICONS.iter().flat_map(|(_, _, b)| b.iter().copied()))
            .chain(super::da_ngu::moi_file())
        {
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
    /// Mô tả ngắn cho máy tìm kiếm và thẻ chia sẻ (thẻ meta description, og:description).
    pub desc: String,
    /// Đường dẫn chuẩn (sau `base`) của trang được lập chỉ mục. `None` = trang phụ
    /// (kết quả tìm, danh mục có lọc, 404): `noindex, follow` để máy tìm kiếm vẫn đi theo liên kết.
    pub canon: Option<String>,
}

/// Cắt mô tả về khoảng 160 ký tự, không cắt giữa từ.
fn short_desc(s: &str) -> String {
    cat_tu(s, 160)
}

/// Cắt chuỗi về tối đa `tran` ký tự ở ranh giới từ, thêm dấu ba chấm khi có cắt.
fn cat_tu(s: &str, tran: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= tran {
        return s;
    }
    let mut out = String::new();
    for w in s.split(' ') {
        if out.chars().count() + w.chars().count() + 1 > tran.saturating_sub(3) {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(w);
    }
    out.push('…');
    out
}

/// Thẻ meta cho máy tìm kiếm: description, canonical hoặc noindex, Open Graph.
fn seo_head(app: &App, p: &Page) -> String {
    let desc = esc(&short_desc(&p.desc));
    let mut h = format!(r#"<meta name="description" content="{desc}">"#);
    match &p.canon {
        Some(path) => {
            let url = format!("{}{}", app.site_origin(), path);
            let _ = write!(
                h,
                r#"
<link rel="canonical" href="{u}">
<meta property="og:url" content="{u}">"#,
                u = esc(&url)
            );
        }
        None => h.push_str("\n<meta name=\"robots\" content=\"noindex, follow\">"),
    }
    let _ = write!(
        h,
        r#"
<meta property="og:type" content="website">
<meta property="og:site_name" content="{SITE}">
<meta property="og:locale" content="vi_VN">
<meta property="og:title" content="{t}{DUOI_TIEU_DE}">
<meta property="og:description" content="{desc}">
<meta property="og:image" content="{img}">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta name="twitter:card" content="summary_large_image">"#,
        t = esc(p.title),
        img = esc(&format!(
            "{}/static/og.png?v={}",
            app.site_origin(),
            asset_v()
        ))
    );
    h
}

/// Hai menu thả trên thanh đầu trang: các lối xem văn bản và các công cụ tính.
/// Rê chuột là mở, chạm và bàn phím cũng mở được: `qhome/menu.js`, chép nguyên từ hợp đồng header chung
/// (`contracts/header.md` của repo qhome-network). Tắt JavaScript thì CSS `:focus-within` mở.
fn menu(app: &App, cur: &str) -> String {
    let b = &app.base;
    let today = today_vn();
    let n_moi = super::moi::trong_khung(app, today).len();
    let n_sap = app
        .catalog
        .iter()
        .filter(|c| c.ngay_hieu_luc.is_some_and(|d| d > today))
        .count();
    let on = |co: bool| if co { r#" aria-current="true""# } else { "" };
    let mut s = format!(
        r#"<div class="qh-m mnu"><button type="button" aria-expanded="false" aria-controls="m-vb"{}>{ICON_COT}Văn bản</button><div class="qh-bang mnu-p" id="m-vb">"#,
        on(matches!(cur, "danh-muc" | "tong-hop" | "dieu-hanh"))
    );
    let dem = |n: usize| {
        if n > 0 {
            format!(r#"<small class="num">{} văn bản</small>"#, fmt_num(n))
        } else {
            String::new()
        }
    };
    for (duong, ten, phu) in [
        ("/tong-hop", "Tổng hợp", String::new()),
        ("/tong-hop#vb-moi", "Mới 3 tháng qua", dem(n_moi)),
        ("/tong-hop#sap", "Sắp có hiệu lực", dem(n_sap)),
        ("/tong-hop#linh-vuc", "Theo lĩnh vực", String::new()),
        ("/tong-hop#thang", "Theo loại và thứ bậc", String::new()),
        ("/tong-hop#nam", "Theo năm ban hành", String::new()),
        ("/thay-doi", "Luật cũ và luật mới khác gì", String::new()),
        ("/tong-hop#nguon", "Nguồn dữ liệu", String::new()),
    ] {
        let _ = write!(s, r#"<a href="{b}{duong}"><span>{ten}</span>{phu}</a>"#);
    }
    let _ = write!(
        s,
        r#"<a class="het" href="{b}/danh-muc"{}><span>Toàn bộ danh mục</span>{}</a></div></div>"#,
        if cur == "danh-muc" {
            r#" aria-current="page""#
        } else {
            ""
        },
        dem(app.catalog.len())
    );
    let _ = write!(
        s,
        r#"<div class="qh-m mnu"><button type="button" aria-expanded="false" aria-controls="m-tt"{}>{}Tính toán</button><div class="qh-bang mnu-p doi" id="m-tt"><a href="{b}{}">Mọi công cụ tính</a>"#,
        on(matches!(cur, "tinh" | "tra-bang")),
        ICON_TINH,
        super::tinh::DUONG
    );
    for (duong, ten) in super::tinh::loi_vao() {
        let _ = write!(s, r#"<a href="{b}{duong}">{ten}</a>"#);
    }
    if !super::tra_bang::cac_trang(app).is_empty() {
        let _ = write!(
            s,
            r#"<a href="{b}{}">Tra bảng lương, thuế suất</a>"#,
            super::tra_bang::DUONG
        );
    }
    s.push_str("</div></div>");
    s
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
    // Trang "Về QLaw" cũng có hero nhưng không có ô tìm lớn ở đầu, nên vẫn giữ ô tìm trên thanh.
    let search = if p.hero.is_some() && p.cur != "ve-qlaw" {
        r#"<span class="gap"></span>"#.to_string()
    } else if p.cur == "luat-nhat" {
        // Trong phần luật Nhật, ô tìm đầu trang tìm luật Nhật để không lẫn với luật Việt Nam.
        format!(
            r#"<form class="hq" action="{b}/luat-nhat/tim" method="get" role="search" aria-label="Ô tìm luật Nhật ở đầu trang"><input type="search" name="q" value="{qv}" placeholder="Tìm trong luật Nhật" aria-label="Từ khóa tiếng Việt hoặc tiếng Nhật" autocomplete="off"><button aria-label="Tìm">{ICON_BUA}</button></form>"#,
            qv = esc(p.q)
        )
    } else {
        format!(
            r#"<form class="hq" action="{b}/tim" method="get" role="search" aria-label="Tìm trong kho văn bản"><input type="search" name="q" value="{qv}" placeholder="Từ khóa hoặc số hiệu" aria-label="Từ khóa, số hiệu hoặc tên văn bản" data-gy autocomplete="off"><button aria-label="Tìm">{ICON_BUA}</button></form>"#,
            qv = esc(p.q)
        )
    };
    // Lấy từ Cargo.toml để chân trang luôn khớp với bản đang chạy.
    let ban = env!("CARGO_PKG_VERSION");
    format!(
        r##"<!doctype html>
<html lang="vi"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title}{DUOI_TIEU_DE}</title>
<meta name="application-name" content="{SITE}">
<meta name="apple-mobile-web-app-title" content="{SITE}">
{seo}
<meta name="darkreader-lock">
<meta name="color-scheme" content="light dark">
<script>{HEAD_JS}</script>
<link rel="preload" href="{b}/static/fonts/be-vietnam-pro-vietnamese-400-normal.woff2" as="font" type="font/woff2" crossorigin>
<link rel="preload" href="{b}/static/fonts/be-vietnam-pro-latin-400-normal.woff2" as="font" type="font/woff2" crossorigin>
<link rel="preload" href="{b}/static/fonts/source-serif-4-vietnamese-wght-normal.woff2" as="font" type="font/woff2" crossorigin>
<link rel="preload" href="{b}/static/fonts/source-serif-4-latin-wght-normal.woff2" as="font" type="font/woff2" crossorigin>
<link rel="icon" href="{b}/static/icons/favicon.ico?v={v}" sizes="48x48">
<link rel="icon" type="image/svg+xml" href="{b}/static/icons/favicon.svg?v={v}">
<link rel="apple-touch-icon" href="{b}/static/icons/apple-touch-icon.png?v={v}">
<link rel="manifest" href="{b}/manifest.webmanifest">
<meta name="theme-color" content="{mau}">
<link rel="stylesheet" href="{b}/static/style.css?v={v}">
{cho_dau}
<link rel="preload" href="{b}/static/app.js?v={v}" as="script">
</head><body>
<a class="toi-nd" href="#noi-dung">Tới nội dung</a>
<div class="bar" aria-hidden="true"></div>
<header class="top"><div class="wrap">
<a class="brand" href="{b}/">{DAU_TRANG}{SITE}</a>
<nav aria-label="Chính"><a href="{b}/"{c0}>{ICON_TIM}Tìm kiếm</a>{menu}{gt}<a href="{b}/quoc-te"{qt}>{ICON_DIA_CAU}Quốc tế</a></nav>
{search}
<div class="qh-cum"><button class="sobtn" id="soBtn" type="button" hidden aria-haspopup="dialog" aria-controls="soDrawer">{ICON_SOGHI}<span>Sổ ghi</span><b class="num" id="soN">0</b></button>
<a class="helpbtn" id="helpBtn" href="{b}/huong-dan" aria-label="Hướng dẫn sử dụng" title="Hướng dẫn sử dụng">?</a>
{to_rong}{mau_rong}{cho_nut}
<div class="qh-m qh-hep cai"><button type="button" aria-expanded="false" aria-controls="m-cd" aria-label="Cài đặt">{ICON_CAI}</button><div class="qh-bang" id="m-cd"><div class="cai-d can-js"><span>Chữ to</span>{to_hep}</div><div class="cai-d can-js"><span>Sáng, tối</span>{mau_hep}</div>{cho_nn}</div></div>
{tk_nut}</div>
</div></header>
<main id="noi-dung" tabindex="-1">{hero}<div class="wrap page">{body}</div></main>
<footer><div class="wrap"><span class="fmark">{ICON_CAN}</span><div><p>Dữ liệu tổng hợp đến ngày {asof}. Nguồn và bản gốc của từng văn bản ghi ở Phiếu nguồn trên trang văn bản đó.</p><p>Trang tra cứu cá nhân, không phải cổng thông tin nhà nước. Nội dung trích tự động; khi cần căn cứ pháp lý, hãy đối chiếu bản gốc. <a href="{b}{ve}">Về QLaw</a> <a href="{b}/huong-dan">Hướng dẫn sử dụng</a><a class="gh" href="{REPO}" rel="noopener" title="Mã nguồn trên GitHub">{ICON_GH}<span>Mã nguồn</span></a><span class="ver">Phiên bản {ban}</span></p></div></div></footer>
<button class="totop lg" type="button" aria-label="Lên đầu trang" hidden><span class="lg__lens" aria-hidden="true"></span>{ICON_LEN}</button>
<dialog id="helpDlg" aria-labelledby="helpT"><header><h2 id="helpT">Hướng dẫn nhanh</h2><button class="tbtn" type="button" id="helpClose">Đóng</button></header>
<ol class="steps"><li><div><strong>Tìm</strong><span>Gõ từ khóa, số hiệu (ví dụ 31/2024/QH15) hoặc tên văn bản, có dấu hay không dấu. Gõ đúng số hiệu sẽ mở thẳng văn bản; khi đang gõ, ô tìm gợi ý câu hỏi có sẵn đáp án, công cụ tính, số hiệu và tên luật, bấm là mở luôn.</span></div></li>
<li><div><strong>Thu hẹp</strong><span>Kết quả nhiều thì chọn loại văn bản, năm ở bộ lọc, hoặc đổi cách xem: gom theo văn bản, từng điều.</span></div></li>
<li><div><strong>Đọc và kiểm nguồn</strong><span>Dùng mục lục, thẻ Đọc nhanh và ô tìm trong văn bản để tới đúng điều. Phiếu nguồn cho biết văn bản lấy từ đâu, ngày tải và mã SHA-256 của bản gốc.</span></div></li>
<li><div><strong>Ghi vào sổ</strong><span>Bấm "Thêm vào sổ" ở điều cần giữ. {so_o_dau}</span></div></li>
<li><div><strong>Xuất ra</strong><span>Trong Sổ ghi, chọn Markdown hoặc Prompt cho AI rồi chép.</span></div></li></ol>
<p class="kinh" hidden><label><input type="checkbox" id="kinhDac"> Tắt hiệu ứng kính (nền đặc, dễ đọc hơn)</label></p>
<p class="more"><a href="{b}/huong-dan">Xem hướng dẫn đầy đủ</a></p></dialog>
<aside class="drawer" id="soDrawer" role="dialog" aria-label="Sổ ghi" aria-hidden="true"{tk_dau} hidden><header><h2>Sổ ghi</h2><span class="num" id="soCount"></span><button class="tbtn" type="button" id="soClose" aria-label="Đóng sổ ghi">Đóng</button></header>
<div class="list" id="soList"></div>
<footer><div class="row"><button class="pill" type="button" id="soMd" aria-pressed="true">Markdown</button><button class="pill" type="button" id="soPr" aria-pressed="false">Prompt cho AI</button><button class="pill clr" type="button" id="soClear">Xóa hết</button></div><pre id="soOut" tabindex="0" aria-label="Bản xem trước"></pre><button class="pbtn" type="button" id="soCopy">Chép vào bộ nhớ tạm</button></footer></aside>
{tk_js}{cho_js}<script src="{b}/static/app.js?v={v}"></script>
</body></html>"##,
        mau = "#7C0B13",
        // Script đứng cuối trang, không dùng defer: Safari chạy script defer khi CSS chưa nạp xong nên app.js đo
        // sai chiều cao đầu trang, mở thẳng một điều thì rơi sai chỗ. Script thường luôn chờ CSS đứng trước nó.
        cho_js = super::da_ngu::CHO_JS,
        // Trang giống nhau cho mọi người; ai đang đăng nhập thì qid.js mới biết.
        tk_js = if app.tai_khoan.is_some() {
            "<script src=\"/auth/qid.js\"></script>\n"
        } else {
            ""
        },
        tk_nut = nut_tai_khoan(app),
        to_rong = nut_chu_to(" qh-rong"),
        to_hep = nut_chu_to(""),
        mau_rong = cong_tac_mau("giao-dien", " qh-rong"),
        mau_hep = cong_tac_mau("giao-dien-2", ""),
        tk_dau = if app.tai_khoan.is_some() {
            " data-tk"
        } else {
            ""
        },
        so_o_dau = if app.tai_khoan.is_some() {
            "Khi chưa đăng nhập, sổ nằm trong trình duyệt này; đăng nhập thì sổ theo tài khoản, mở máy nào cũng thấy."
        } else {
            "Sổ nằm trong trình duyệt này, đổi máy sẽ không thấy."
        },
        ve = super::ve::DUONG,
        cho_dau = super::da_ngu::CHO_DAU,
        cho_nut = super::da_ngu::CHO_NUT,
        cho_nn = super::da_ngu::CHO_NN,
        title = esc(p.title),
        seo = seo_head(app, &p),
        v = asset_v(),
        c0 = cur("tim"),
        menu = menu(app, p.cur),
        gt = if app.muc_phat.is_some() {
            format!(
                r#"<a href="{b}{}"{}>{ICON_XE}Giao thông</a>"#,
                super::giao_thong::DUONG,
                cur("giao-thong")
            )
        } else {
            String::new()
        },
        qt = if p.cur == "luat-nhat" {
            cur("luat-nhat")
        } else {
            cur("quoc-te")
        },
        hero = p.hero.as_deref().unwrap_or(""),
        body = p.body,
    )
}

/// Hai phần của mục "Quốc tế": điều ước Việt Nam tham gia và luật Nhật cho người Việt.
pub(super) fn tab_quoc_te(app: &App, cur: &str) -> String {
    if app.nhat.is_none() {
        return String::new();
    }
    let b = &app.base;
    let on = |k: &str| {
        if cur == k {
            r#" aria-current="true""#
        } else {
            ""
        }
    };
    format!(
        r#"<nav class="chips facet" aria-label="Mục Quốc tế"><a class="chip" href="{b}/quoc-te"{}>Điều ước quốc tế</a><a class="chip" href="{b}/luat-nhat"{}>Luật Nhật cho người Việt</a></nav>"#,
        on("quoc-te"),
        on("luat-nhat")
    )
}

pub fn fmt_num(n: usize) -> String {
    crate::build::fmt_num(n)
}

/// Ghi chú ngắn dưới mỗi nhóm lĩnh vực hoặc tình trạng: hai trường này do máy phân loại.
pub const LV_NOTE: &str = "Máy tự phân loại, anh chị nên đối chiếu văn bản gốc.";

/// Huy hiệu tình trạng hiệu lực; không có gì khi chưa rõ.
fn tt_badge(t: &str) -> String {
    let k = match t {
        "con_hieu_luc" => "con",
        "het_hieu_luc" => "het",
        "chua_co_hieu_luc" => "chua",
        _ => return String::new(),
    };
    format!(
        r#"<span class="stt stt-{k}">{}</span>"#,
        crate::quan_he::nhan_tinh_trang(t)
    )
}

/// Huy hiệu tình trạng kèm ngày bị thay, khi văn bản đang áp dụng đã có văn bản mới sẽ thay nó.
fn tt_nhan(c: &CatItem) -> String {
    let mut s = tt_badge(&c.tinh_trang);
    if let Some((_, ngay)) = &c.thay_boi {
        let _ = write!(
            s,
            r#"<span class="stt stt-sap">Bị thay từ {}</span>"#,
            vn_date(ngay)
        );
    }
    s
}

/// Liên kết tới một văn bản trong kho, chữ là loại và số hiệu.
fn lk_vb(app: &App, id: &str) -> Option<String> {
    let c = &app.catalog[*app.by_id.get(id)?];
    Some(format!(
        r#"<a href="{}/van-ban/{}">{}</a>"#,
        app.base,
        esc(id),
        esc(&loai_so(c))
    ))
}

/// Câu nói văn bản này sẽ bị thay, hoặc sẽ thay văn bản nào và khi nào: để người đọc biết hiện áp
/// dụng bản nào. Rỗng khi không có quan hệ thay thế sắp tới.
fn sap_thay(app: &App, c: &CatItem) -> String {
    if let Some((id, ngay)) = &c.thay_boi {
        return lk_vb(app, id)
            .map(|a| format!("Đang áp dụng. {a} sẽ thay từ ngày {}.", vn_date(ngay)))
            .unwrap_or_default();
    }
    let (Some(ngay), "chua_co_hieu_luc") = (&c.ngay_hieu_luc, c.tinh_trang.as_str()) else {
        return String::new();
    };
    let cu: Vec<String> = c
        .thay_cho
        .iter()
        .take(2)
        .filter_map(|id| lk_vb(app, id))
        .collect();
    if cu.is_empty() {
        format!("Có hiệu lực từ ngày {}.", vn_date(ngay))
    } else {
        format!(
            "Có hiệu lực từ ngày {}. Trước ngày đó vẫn áp dụng {}.",
            vn_date(ngay),
            cu.join(", ")
        )
    }
}

/// Class thêm cho dòng của văn bản đã hết hiệu lực (làm mờ nhẹ tiêu đề trong danh sách).
fn het_cls(t: &str) -> &'static str {
    if t == "het_hieu_luc" {
        " het"
    } else {
        ""
    }
}

/// Số văn bản theo từng nhóm lĩnh vực (theo thứ tự khung), và số văn bản chưa xếp loại.
/// Văn bản có hai nhóm được tính ở cả hai.
fn lv_stats(app: &App) -> (Vec<(&'static str, usize)>, usize) {
    let v = crate::quan_he::LINH_VUC
        .iter()
        .map(|(ten, _)| {
            (
                *ten,
                app.catalog
                    .iter()
                    .filter(|c| c.linh_vuc.iter().any(|x| x == ten))
                    .count(),
            )
        })
        .collect();
    let none = app.catalog.iter().filter(|c| c.linh_vuc.is_empty()).count();
    (v, none)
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
        // Nguồn có khi ghi sẵn "Số: 273/2025/NĐ-CP" hoặc "Không số".
        let so = it.so_ky_hieu.trim_start_matches("Số:").trim();
        let nhan = if so == "Không số" { "" } else { "Số " };
        let _ = write!(s, "<li>{nhan}{}</li>", esc(so));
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
    let ty = ten_gon(it);
    let cq = super::co_quan::hien(&it.co_quan);
    let cq = if cq.is_empty() {
        "Ban hành".to_string()
    } else {
        format!("{}, ban hành", esc(&cq))
    };
    format!(
        r#"<li class="hit{het}"><div class="dieu">{loai}<b class="num y">{nam}</b></div><div><h3><a href="{b}/van-ban/{id}" data-ten>{ty}</a>{tt}</h3><p class="vb num">{cq} {date}, {n} điều</p>{src}</div></li>"#,
        b = app.base,
        id = esc(&it.id),
        loai = esc(&it.loai),
        ty = esc(&ty),
        n = it.so_dieu,
        src = src_line(it),
        het = het_cls(&it.tinh_trang),
        tt = tt_nhan(it),
    )
}

/// Một loại văn bản trong một bậc: (loại trong danh mục, cơ quan ban hành đã chuẩn hóa hoặc "" = mọi
/// cơ quan, chữ đứng sau số đếm).
type LoaiBac = (&'static str, &'static str, &'static str);

const ICON_THANG: &str = ic!(
    "",
    r#"<path d="M12 3 21 8l-9 5-9-5zM3 13l9 5 9-5M3 17.5l9 5 9-5"/>"#
);

/// Thang văn bản quy phạm pháp luật ở trung ương, theo Điều 4 Luật Ban hành văn bản quy phạm
/// pháp luật (bản hợp nhất 54/VBHN-VPQH). "Nghị quyết", "Quyết định" có ở nhiều bậc nên phải kèm cơ quan.
const THANG: [(&str, &str, &[LoaiBac]); 9] = [
    ("Hiến pháp", "Quốc hội", &[("Hiến pháp", "", "văn bản")]),
    (
        "Bộ luật, luật, nghị quyết của Quốc hội",
        "Quốc hội",
        &[
            ("Luật", "", "luật"),
            ("Nghị quyết", "Quốc hội", "nghị quyết"),
        ],
    ),
    (
        "Pháp lệnh, nghị quyết của Ủy ban Thường vụ Quốc hội",
        "Ủy ban Thường vụ Quốc hội",
        &[
            ("Pháp lệnh", "", "pháp lệnh"),
            ("Nghị quyết", "Ủy ban Thường vụ Quốc hội", "nghị quyết"),
        ],
    ),
    (
        "Lệnh, quyết định của Chủ tịch nước",
        "Chủ tịch nước",
        &[
            ("Lệnh", "", "lệnh"),
            ("Quyết định", "Chủ tịch nước", "quyết định"),
        ],
    ),
    (
        "Nghị định, nghị quyết của Chính phủ",
        "Chính phủ",
        &[
            ("Nghị định", "", "nghị định"),
            ("Nghị quyết", "Chính phủ", "nghị quyết"),
        ],
    ),
    (
        "Quyết định của Thủ tướng Chính phủ",
        "Thủ tướng Chính phủ",
        &[("Quyết định", "Thủ tướng Chính phủ", "quyết định")],
    ),
    (
        "Nghị quyết của Hội đồng Thẩm phán Tòa án nhân dân tối cao",
        "Tòa án nhân dân tối cao",
        &[("Nghị quyết", "Tòa án nhân dân tối cao", "nghị quyết")],
    ),
    (
        "Thông tư",
        "Bộ trưởng, Chánh án, Viện trưởng, Tổng Kiểm toán nhà nước",
        &[("Thông tư", "", "văn bản")],
    ),
    (
        "Thông tư liên tịch",
        "Liên ngành ở trung ương",
        &[("Thông tư liên tịch", "", "văn bản")],
    ),
];

/// Hàm kiểm một văn bản có phải do cơ quan `cq` ban hành ("" = mọi cơ quan). Nhớ kết quả theo tên
/// ghi trong nguồn: kho có hàng chục nghìn văn bản nhưng chỉ vài trăm cách ghi tên.
fn loc_co_quan<'a>(cq: &'a str) -> impl FnMut(&'a CatItem) -> bool {
    let mut nho: std::collections::HashMap<&'a str, bool> = std::collections::HashMap::new();
    move |c| {
        cq.is_empty()
            || *nho
                .entry(c.co_quan.as_str())
                .or_insert_with(|| super::co_quan::chuan(&c.co_quan).contains(&cq))
    }
}

/// Ngày hôm nay theo giờ Việt Nam, để tính số ngày còn lại tới mốc hiệu lực.
pub fn today_vn() -> chrono::NaiveDate {
    (chrono::Utc::now() + chrono::TimeDelta::hours(7)).date_naive()
}

/// Tên văn bản để hiện trong danh sách ngắn: viết hoa chữ đầu, bỏ dấu chấm cuối.
pub(super) fn ten_gon(it: &CatItem) -> String {
    let t = if it.trich_yeu.is_empty() {
        it.so_ky_hieu.trim()
    } else {
        it.trich_yeu.trim().trim_end_matches('.')
    };
    hoa_dau(t)
}

/// Viết hoa chữ đầu câu.
pub(super) fn hoa_dau(t: &str) -> String {
    let mut cs = t.chars();
    match cs.next() {
        Some(c) => c.to_uppercase().chain(cs).collect(),
        None => String::new(),
    }
}

/// Lối vào theo tình huống thường gặp (kế toán, nhân sự, người dân): nhãn đời thường, truy vấn đã thử.
const TINH_HUONG: [(&str, &str); 10] = [
    ("Đăng kiểm ô tô", "đăng kiểm ô tô"),
    ("Phạt lỗi giao thông", "xử phạt vi phạm giao thông đường bộ"),
    ("Bảo hiểm xã hội", "bảo hiểm xã hội bắt buộc"),
    ("Hợp đồng lao động", "hợp đồng lao động"),
    ("Nghỉ việc, trợ cấp thôi việc", "trợ cấp thôi việc"),
    ("Chế độ thai sản", "chế độ thai sản"),
    ("Thuế thu nhập cá nhân", "giảm trừ gia cảnh"),
    ("Hóa đơn điện tử", "hóa đơn điện tử"),
    ("Thành lập doanh nghiệp", "đăng ký thành lập doanh nghiệp"),
    (
        "Sổ đỏ, giấy chứng nhận đất",
        "cấp giấy chứng nhận quyền sử dụng đất",
    ),
];

/// Bốn thẻ dưới ô tìm ở trang chủ. Không có JavaScript thì cả bốn khối hiện nối tiếp nhau.
fn bon_the(app: &App, today: chrono::NaiveDate) -> String {
    let b = &app.base;
    let nut = |ds: &[(String, &str)]| {
        let mut s = String::from(r#"<div class="nh-nut">"#);
        for (duong, ten) in ds {
            let _ = write!(s, r#"<a href="{b}{duong}">{ten}</a>"#);
        }
        s.push_str("</div>");
        s
    };
    let tinh: Vec<(String, &str)> = super::tinh::loi_vao().collect();

    let mut viec: Vec<(String, &str)> = TINH_HUONG
        .iter()
        .map(|&(nhan, q)| {
            if app.muc_phat.is_some() && nhan == "Phạt lỗi giao thông" {
                (super::giao_thong::DUONG.to_string(), nhan)
            } else {
                (format!("/tim?q={}", qs(q)), nhan)
            }
        })
        .collect();
    if !super::tra_bang::cac_trang(app).is_empty() {
        viec.push((super::tra_bang::DUONG.to_string(), "Tra bảng"));
    }
    viec.push(("/thay-doi".to_string(), "Luật cũ và luật mới khác gì"));

    let dong = |ds: &[(Option<chrono::NaiveDate>, &CatItem)]| {
        let mut s = String::from(r#"<ul class="nh-ds">"#);
        for (ngay, c) in ds {
            let _ = write!(
                s,
                r#"<li><a href="{b}/van-ban/{}"><b class="num">{}</b><span><span data-ten>{}</span><small class="num">{}</small></span></a></li>"#,
                esc(&c.id),
                ngay.as_ref().map(vn_date).unwrap_or_default(),
                esc(&ten_gon(c)),
                esc(&c.so_ky_hieu)
            );
        }
        s.push_str("</ul>");
        s
    };
    const SO_DONG: usize = 6;
    let mut sap: Vec<_> = app
        .catalog
        .iter()
        .filter(|c| c.ngay_hieu_luc.is_some_and(|d| d > today))
        .map(|c| (c.ngay_hieu_luc, c))
        .collect();
    sap.sort_by(|x, y| (x.0, &x.1.so_ky_hieu).cmp(&(y.0, &y.1.so_ky_hieu)));
    sap.truncate(SO_DONG);
    let moi: Vec<_> = app
        .catalog
        .iter()
        .take(SO_DONG)
        .map(|c| (c.ngay_ban_hanh, c))
        .collect();
    let khoi_sap = if sap.is_empty() {
        r#"<p class="note">Hiện kho không có văn bản nào đang chờ ngày có hiệu lực.</p>"#
            .to_string()
    } else {
        format!(
            r#"{}<p class="nh-het"><a href="{b}/tong-hop#sap">Xem các mốc hiệu lực sắp tới</a></p>"#,
            dong(&sap)
        )
    };
    let khoi_moi = format!(
        r#"{}<p class="nh-het"><a href="{b}/tong-hop#vb-moi">Xem văn bản mới 3 tháng qua</a></p>"#,
        dong(&moi)
    );
    let the = [
        ("tinh", "Tính nhanh", nut(&tinh)),
        ("viec", "Việc hay tra", nut(&viec)),
        ("sap", "Sắp có hiệu lực", khoi_sap),
        ("moi", "Mới ban hành", khoi_moi),
    ];
    let mut s = String::from(
        r#"<div class="nh"><div class="nh-tab" role="tablist" aria-label="Lối vào nhanh">"#,
    );
    for (i, (k, ten, _)) in the.iter().enumerate() {
        let _ = write!(
            s,
            r#"<button type="button" role="tab" id="nh-t-{k}" aria-controls="nh-{k}" aria-selected="{}"{}>{ten}</button>"#,
            i == 0,
            if i == 0 { "" } else { r#" tabindex="-1""# }
        );
    }
    s.push_str("</div>");
    for (i, (k, ten, noi)) in the.iter().enumerate() {
        let _ = write!(
            s,
            r#"<section class="nh-k{}" id="nh-{k}" role="tabpanel" aria-labelledby="nh-t-{k}"><h2>{ten}</h2>{noi}</section>"#,
            if i == 0 { " mo" } else { "" }
        );
    }
    s.push_str("</div>");
    s
}

/// Trang không có kết quả: nói rõ, rồi đưa lối đi tiếp (bỏ lọc, bỏ ngoặc kép, cách gõ gần giống).
fn khong_co(app: &App, q: &str, f: Filt, xem: &str) -> String {
    let mut s = String::from(concat!(
        r#"<div class="empty khong">"#,
        ic!(
            "lech",
            r#"<path d="M12 5v15M8 20h8M5 9l14-4M5 9l-2.5 6h5zM2.5 15a2.5 2.5 0 0 0 5 0M19 5l-2.5 6h5zM16.5 11a2.5 2.5 0 0 0 5 0"/>"#
        ),
        "<div><p><b>Không tìm thấy điều nào khớp.</b> Anh chị có thể thử:</p><ul>"
    ));
    let co_loc = [f.loai, f.nam, f.lv, f.tt, f.cq]
        .iter()
        .any(|v| !v.is_empty())
        || f.td;
    if co_loc {
        let bo = Filt {
            dung: f.dung,
            sx: f.sx,
            ..Filt::default()
        };
        let _ = write!(
            s,
            r#"<li><a href="{}">Xóa hết bộ lọc</a> và tìm lại trong toàn kho.</li>"#,
            tim_url(app, q, bo, xem, 0)
        );
    }
    let tron = q.replace('"', "");
    let tron = tron.trim();
    let gan = super::tu_dien::gan_giong(tron, 4);
    if q.contains('"') && !tron.is_empty() {
        let _ = write!(
            s,
            r#"<li>Bỏ ngoặc kép: <a href="{}">{}</a>.</li>"#,
            tim_url(app, tron, f, xem, 0),
            esc(tron)
        );
    } else {
        let w: Vec<&str> = tron.split_whitespace().collect();
        // Có cách gõ gần giống thì đó là gợi ý tốt hơn; chỉ khuyên bớt từ khi không có.
        if w.len() > 3 && gan.is_empty() {
            let gon = w[..2].join(" ");
            let _ = write!(
                s,
                r#"<li>Gõ ít từ hơn, chỉ giữ từ chính, ví dụ <a href="{}">{}</a>.</li>"#,
                tim_url(app, &gon, f, xem, 0),
                esc(&gon)
            );
        }
    }
    if !gan.is_empty() {
        s.push_str("<li>Cách gõ gần giống: ");
        let v: Vec<String> = gan
            .iter()
            .map(|g| format!(r#"<a href="{}">{}</a>"#, tim_url(app, g, f, xem, 0), esc(g)))
            .collect();
        s.push_str(&v.join(", "));
        s.push_str(".</li>");
    }
    let _ = write!(
        s,
        r#"<li>Gõ số hiệu nếu đã biết (ví dụ 45/2019/QH14), hoặc <a href="{}/danh-muc?q={}">tìm trong tên văn bản ở Danh mục</a>.</li></ul></div></div>"#,
        app.base,
        qs(tron)
    );
    s
}

/// Phần tổng quan ở trang Tổng hợp, số liệu lấy từ danh mục. Mỗi mục có `id` để menu nhảy tới.
fn overview(app: &App, today: chrono::NaiveDate) -> String {
    let b = &app.base;
    let loai_n = |l: &str| {
        app.loai_counts
            .iter()
            .find(|(x, _)| x == l)
            .map_or(0, |(_, n)| *n)
    };
    let mut s = String::from(r#"<div class="ov">"#);

    // 1. Sắp có hiệu lực: gom theo ngày, mốc gần nhất đứng đầu.
    let mut sap: Vec<&CatItem> = app
        .catalog
        .iter()
        .filter(|c| c.ngay_hieu_luc.is_some_and(|d| d > today))
        .collect();
    sap.sort_by(|x, y| {
        x.ngay_hieu_luc
            .cmp(&y.ngay_hieu_luc)
            .then_with(|| x.so_ky_hieu.cmp(&y.so_ky_hieu))
    });
    let _ = write!(
        s,
        r##"<section id="sap" class="blk"><h2 class="sec" style="margin-top:0">{ICON_LICH}Sắp có hiệu lực<span class="tag">Chú ý</span></h2>"##
    );
    if sap.is_empty() {
        s.push_str(
            r#"<p class="note">Hiện kho không có văn bản nào đang chờ ngày có hiệu lực.</p>"#,
        );
    } else {
        s.push_str(r#"<div class="mocs">"#);
        for (k, g) in sap
            .chunk_by(|x, y| x.ngay_hieu_luc == y.ngay_hieu_luc)
            .take(3)
            .enumerate()
        {
            let Some(d) = g[0].ngay_hieu_luc else {
                continue;
            };
            let days = (d - today).num_days();
            let _ = write!(
                s,
                r#"<article class="moc g{first}"><div class="dem"><b class="num" data-count="{days}">{days}</b><span>ngày nữa</span></div><div><h3><span class="num">{date}</span>: {n} văn bản bắt đầu có hiệu lực</h3><ul>"#,
                first = if k == 0 { " first" } else { "" },
                date = vn_date(&d),
                n = g.len(),
            );
            for it in g.iter().take(4) {
                let _ = write!(
                    s,
                    r#"<li><a href="{b}/van-ban/{id}"><b class="num">{so}</b><span data-ten>{ten}</span></a></li>"#,
                    id = esc(&it.id),
                    so = esc(&it.so_ky_hieu),
                    ten = esc(&ten_gon(it)),
                );
            }
            if g.len() > 4 {
                let _ = write!(
                    s,
                    r#"<li class="more">và {} văn bản khác</li>"#,
                    g.len() - 4
                );
            }
            s.push_str("</ul></div></article>");
        }
        let _ = write!(
            s,
            r#"</div><p class="all"><a class="btn2" href="{b}/danh-muc?tt=chua_co_hieu_luc">Xem mọi văn bản chưa có hiệu lực</a></p>"#
        );
    }
    s.push_str("</section>");

    // 1b. Văn bản mới 3 tháng gần đây, theo tám nhóm.
    s.push_str(&super::moi::khoi(app, today, ICON_VB));

    // 2. Theo lĩnh vực: số văn bản theo từng nhóm; văn bản có hai nhóm được tính ở cả hai.
    let (lvs, lv_none) = lv_stats(app);
    let lv_max = lvs
        .iter()
        .map(|x| x.1)
        .max()
        .unwrap_or(0)
        .max(lv_none)
        .max(1);
    let _ = write!(
        s,
        r#"<section id="linh-vuc" class="blk"><h2 class="sec">{ICON_COT}Theo lĩnh vực</h2><p class="note">Mười hai nhóm, xếp tự động theo từ khóa trong trích yếu. Một văn bản có thể thuộc hai nhóm. {LV_NOTE}</p><nav class="lvt" aria-label="Lĩnh vực">"#
    );
    for (k, (t, n)) in lvs.iter().enumerate() {
        let _ = write!(
            s,
            r#"<a class="g lvc" style="--i:{k};--w:{w:.1}%" href="{b}/danh-muc?lv={q}"><strong>{t}</strong><b class="num">{n}</b><i aria-hidden="true"></i></a>"#,
            q = qs(t),
            t = esc(t),
            n = fmt_num(*n),
            w = (*n as f64 / lv_max as f64 * 100.0).max(2.0)
        );
    }
    if lv_none > 0 {
        let _ = write!(
            s,
            r#"<a class="g lvc none" style="--i:{k};--w:{w:.1}%" href="{b}/danh-muc?lv=-"><strong>Chưa xếp loại</strong><b class="num">{n}</b><i aria-hidden="true"></i></a>"#,
            k = lvs.len(),
            n = fmt_num(lv_none),
            w = (lv_none as f64 / lv_max as f64 * 100.0).max(2.0)
        );
    }
    s.push_str("</nav></section>");

    // 3. Thang văn bản.
    let _ = write!(
        s,
        r##"<section id="thang" class="blk"><h2 class="sec">{ICON_THANG}Thang văn bản pháp luật</h2><p class="note">Văn bản ở bậc trên có hiệu lực cao hơn bậc dưới. Thứ tự theo Điều 4 Luật Ban hành văn bản quy phạm pháp luật (bản hợp nhất 54/VBHN-VPQH); từ bậc 10 trở xuống là văn bản của địa phương, kho chưa thu thập.</p><ol class="thang">"##
    );
    for (k, (ten, cq, loai)) in THANG.iter().enumerate() {
        // Loại nào kho chưa có văn bản thì không nêu.
        let co: Vec<(String, usize, &str)> = loai
            .iter()
            .filter_map(|&(l, cq_loc, chu)| {
                let n = if cq_loc.is_empty() {
                    loai_n(l)
                } else {
                    let mut dung = loc_co_quan(cq_loc);
                    app.catalog
                        .iter()
                        .filter(|c| c.loai == l && dung(c))
                        .count()
                };
                let mut url = format!("{b}/danh-muc?loai={}", qs(l));
                if !cq_loc.is_empty() {
                    let _ = write!(url, "&amp;cq={}", qs(cq_loc));
                }
                (n > 0).then_some((url, n, chu))
            })
            .collect();
        let inner = format!(
            r#"<b class="num">{}</b><span><strong>{ten}</strong><small>{cq}</small></span>"#,
            k + 1
        );
        match co.as_slice() {
            [(url, n, chu)] => {
                let _ = write!(
                    s,
                    r#"<li style="--i:{k}"><a class="g" href="{url}">{inner}<em class="num">{} {chu}</em></a></li>"#,
                    fmt_num(*n)
                );
            }
            [_, _, ..] => {
                let _ = write!(
                    s,
                    r#"<li style="--i:{k}"><div class="g">{inner}<em class="num">"#
                );
                for (url, n, chu) in &co {
                    let _ = write!(s, r#"<a href="{url}">{} {chu}</a>"#, fmt_num(*n));
                }
                s.push_str("</em></div></li>");
            }
            [] => {
                let _ = write!(
                    s,
                    r#"<li style="--i:{k}"><div class="g">{inner}<em class="none">chưa có trong kho</em></div></li>"#
                );
            }
        }
    }
    s.push_str("</ol>");
    let hn = loai_n("Văn bản hợp nhất");
    if hn > 0 {
        let _ = write!(
            s,
            r#"<p class="note sm">Ngoài ra kho có <a href="{b}/danh-muc?loai={}"><b class="num">{}</b> văn bản hợp nhất</a>: bản gộp luật gốc với các lần sửa đổi để tiện tra cứu, không phải một bậc riêng.</p>"#,
            qs("Văn bản hợp nhất"),
            fmt_num(hn)
        );
    }
    s.push_str("</section>");

    // 4. Dòng thời gian: mỗi năm một cột, cao theo số văn bản ban hành năm đó.
    let mut by_year = std::collections::BTreeMap::<i32, usize>::new();
    for c in &app.catalog {
        if let Ok(y) = c.nam().parse::<i32>() {
            *by_year.entry(y).or_default() += 1;
        }
    }
    if let (Some((&y0, _)), Some((&y1, _))) = (by_year.first_key_value(), by_year.last_key_value())
    {
        let max = by_year.values().copied().max().unwrap_or(1).max(1);
        // Năm hiện tại (giờ Việt Nam) luôn được đánh dấu và mở sẵn trong khung; kho chưa có văn bản
        // năm nay thì đánh dấu năm mới nhất có văn bản.
        let nay = chrono::Datelike::year(&today).clamp(y0, y1);
        let n_nay = by_year.get(&nay).copied().unwrap_or(0);
        let _ = write!(
            s,
            r##"<section id="nam" class="blk"><h2 class="sec">{ICON_SO}Dòng thời gian ban hành</h2><div class="namw g"><div class="namh"><p class="namt" aria-live="polite"><b class="num" id="nam-y">{y0} – {y1}</b><span id="nam-n">{} văn bản trong kho, bấm vào một cột để xem văn bản của năm đó</span></p><a class="nayl" href="{b}/danh-muc?nam={nay}"><span>Năm {nay}</span><b class="num">{}</b><small>văn bản</small></a></div><div class="namc"><button class="namb" type="button" data-d="-1" aria-label="Xem các năm trước" hidden>‹</button><div class="nam" style="--n:{}">"##,
            fmt_num(app.catalog.len()),
            fmt_num(n_nay),
            y1 - y0 + 1
        );
        for (k, y) in (y0..=y1).enumerate() {
            let n = by_year.get(&y).copied().unwrap_or(0);
            // Hai số cuối để nhãn vừa cột hẹp (năm đủ nằm ở aria-label và ô "Năm nay");
            // đầu thập kỷ đậm hơn, năm nay tô vàng.
            let label = format!("{:02}", y % 100);
            let cls = match (y == nay, y % 10 == 0) {
                (true, _) => r#" class="nay" aria-current="date""#,
                (false, true) => r#" class="tk""#,
                _ => "",
            };
            let _ = write!(
                s,
                r#"<a href="{b}/danh-muc?nam={y}"{cls} style="--h:{h:.1}%;--i:{k}" data-y="{y}" data-n="{n}" aria-label="Năm {y}: {} văn bản"><i></i><span class="num" data-l="{label}"></span></a>"#,
                fmt_num(n),
                h = n as f64 / max as f64 * 100.0
            );
        }
        s.push_str(r#"</div><button class="namb" type="button" data-d="1" aria-label="Xem các năm sau" hidden>›</button></div></div></section>"#);
    }

    // 5. Nguồn của kho.
    let mut ng = std::collections::BTreeMap::<String, usize>::new();
    for c in &app.catalog {
        *ng.entry(nguon_label(c)).or_default() += 1;
    }
    let mut ng: Vec<(String, usize)> = ng.into_iter().collect();
    ng.sort_by(|x, y| y.1.cmp(&x.1).then_with(|| x.0.cmp(&y.0)));
    let asof = app
        .as_of
        .map(|t| vn_datetime(&t).split(' ').next().unwrap_or("").to_string())
        .unwrap_or_else(|| "chưa xác định".into());
    let _ = write!(
        s,
        r#"<section id="nguon" class="blk"><h2 class="sec">{ICON_KHIEN}Nguồn của kho</h2><p class="note">Mỗi văn bản giữ đường dẫn trang nguồn, ngày tải và mã đối chiếu với bản gốc. Dữ liệu tổng hợp đến ngày <b class="num">{asof}</b>.</p><div class="ngus">"#
    );
    let total = app.catalog.len().max(1);
    for (name, n) in &ng {
        let (ten, mien) = match name.split_once(" (") {
            Some((t, m)) => (t, m.trim_end_matches(')')),
            None => (name.as_str(), ""),
        };
        let _ = write!(
            s,
            r#"<div class="ngu g" style="--w:{w:.1}%"><div><strong>{}</strong><small>{}</small></div><b class="num" data-count="{n}">{}</b><i></i></div>"#,
            esc(ten),
            esc(mien),
            fmt_num(*n),
            w = *n as f64 / total as f64 * 100.0
        );
    }
    s.push_str("</div></section></div>");
    s
}

pub fn home(app: &App) -> String {
    home_at(app, today_vn())
}

/// Trang chủ tính theo một ngày cho trước (kiểm thử dùng ngày cố định).
pub fn home_at(app: &App, today: chrono::NaiveDate) -> String {
    let b = &app.base;
    let asof = app
        .as_of
        .map(|t| vn_datetime(&t).split(' ').next().unwrap_or("").to_string())
        .unwrap_or_else(|| "chưa xác định".into());
    let total_dieu: usize = app.catalog.iter().map(|c| c.so_dieu).sum();
    let mut tries = String::new();
    for q in [
        "tiền làm thêm giờ ngày lễ",
        "thời hạn sử dụng đất",
        "bảo hiểm thất nghiệp",
    ] {
        let _ = write!(tries, r#"<a href="{b}/tim?q={}">{}</a>"#, qs(q), esc(q));
    }
    let hero = format!(
        r#"<section class="hero nha"><div class="wrap"><div class="ht">
<h1><span>Tra đúng điều luật.</span><span>Thấy rõ nguồn gốc.</span></h1>
<form class="q" action="{b}/tim" method="get" role="search" aria-label="Tìm trong kho văn bản">
<div class="field">{ICON_TIM}<input id="tim" type="search" name="q" required placeholder="Gõ câu hỏi hoặc số hiệu" aria-label="Câu hỏi, từ khóa, số hiệu hoặc tên văn bản" data-gy autocomplete="off"><button class="btn">{ICON_BUA}<span>Tìm</span></button></div>
</form>
<p class="try">Thử nhanh {tries}</p>
<p class="nha-so num"><b>{nvb}</b> văn bản, <b>{nd}</b> điều, cập nhật đến <b>{asof}</b></p>
</div><div class="vis">{BAN_DO}</div></div></section>"#,
        nvb = fmt_num(app.catalog.len()),
        nd = fmt_num(total_dieu),
    );
    // Lối vào các luật có bản dịch; CSS chỉ hiện ở bản tiếng Anh, tiếng Nhật.
    let ban_dich = if app.ban_dich.is_empty() {
        String::new()
    } else {
        format!(
            r#"<p class="bdd"><a class="pill" href="{b}{}">Luật Việt Nam bằng tiếng Anh, tiếng Nhật</a></p>"#,
            super::ban_dich::DUONG
        )
    };
    let s = format!("{ban_dich}{}", bon_the(app, today));
    layout(
        app,
        Page {
            title: "Trang chủ",
            q: "",
            cur: "tim",
            hero: Some(hero),
            body: s,
            desc: format!(
                "Tra cứu {} văn bản pháp luật Việt Nam tới từng điều, gõ có dấu hoặc không dấu. Mỗi văn bản ghi nguồn, ngày tải và mã đối chiếu với bản gốc.",
                fmt_num(app.catalog.len())
            ),
            canon: Some("/".into()),
        },
    )
}

pub struct ListParams<'a> {
    pub loai: &'a str,
    pub nam: &'a str,
    /// Lĩnh vực: tên nhóm, hoặc "-" = chưa xếp loại.
    pub lv: &'a str,
    /// Tình trạng hiệu lực: het_hieu_luc | chua_co_hieu_luc | con_hieu_luc.
    pub tt: &'a str,
    /// Nhóm ở trang tổng quan: khóa trong `moi::NHOM`, hoặc "-" = chưa xếp nhóm.
    pub nhom: &'a str,
    /// Cơ quan ban hành (tên đã chuẩn hóa ở `co_quan`).
    pub cq: &'a str,
    /// Chỉ văn bản ban hành từ ngày này (khung 3 tháng gần đây).
    pub tu: Option<chrono::NaiveDate>,
    /// Lọc nhanh theo tên hoặc số hiệu (không phân biệt hoa thường, dấu).
    pub q: &'a str,
    /// Thứ tự: "" = mới ban hành trước, "cu" = cũ trước, "ten" = theo tên.
    pub sx: &'a str,
    /// Kiểu hiển thị: "" = thẻ, "bang" = bảng.
    pub kieu: &'a str,
    /// Số văn bản mỗi trang (20, 50 hoặc 100).
    pub per: usize,
    pub page: usize,
}

/// Bỏ dấu và hạ chữ thường để so khớp "dat dai" với "Đất đai".
pub fn fold(s: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    s.nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .map(|c| if c == 'đ' { 'd' } else { c })
        .collect()
}

pub const PER_DEFAULT: usize = 50;

impl ListParams<'_> {
    /// Các tham số khác mặc định, để dựng liên kết và ô ẩn của biểu mẫu.
    fn pairs(&self) -> Vec<(&'static str, String)> {
        let mut v = Vec::new();
        for (k, val) in [
            ("q", self.q),
            ("loai", self.loai),
            ("nam", self.nam),
            ("lv", self.lv),
            ("tt", self.tt),
            ("nhom", self.nhom),
            ("cq", self.cq),
            ("gan", if self.tu.is_some() { "3t" } else { "" }),
            ("sx", self.sx),
            ("kieu", self.kieu),
        ] {
            if !val.is_empty() {
                v.push((k, val.to_string()));
            }
        }
        if self.per != PER_DEFAULT {
            v.push(("moi", self.per.to_string()));
        }
        v
    }
}

/// Liên kết tới danh mục với một tham số được đổi (giá trị rỗng = bỏ tham số đó).
fn dm_url(app: &App, pairs: &[(&'static str, String)], set: &[(&'static str, &str)]) -> String {
    let mut out: Vec<(&str, &str)> = pairs
        .iter()
        .filter(|(k, _)| !set.iter().any(|(sk, _)| sk == k))
        .map(|(k, v)| (*k, v.as_str()))
        .collect();
    out.extend(set.iter().filter(|(_, v)| !v.is_empty()).copied());
    let query: Vec<String> = out.iter().map(|(k, v)| format!("{k}={}", qs(v))).collect();
    if query.is_empty() {
        format!("{}/danh-muc", app.base)
    } else {
        format!("{}/danh-muc?{}", app.base, query.join("&amp;"))
    }
}

fn hidden(pairs: &[(&'static str, String)], skip: &[&str]) -> String {
    let mut s = String::new();
    for (k, v) in pairs.iter().filter(|(k, _)| !skip.contains(k)) {
        let _ = write!(s, r#"<input type="hidden" name="{k}" value="{}">"#, esc(v));
    }
    s
}

fn table_row(app: &App, it: &CatItem) -> String {
    let d = |x: &Option<chrono::NaiveDate>| {
        x.as_ref()
            .map(vn_date)
            .unwrap_or_else(|| "không nêu".into())
    };
    let ty = ten_gon(it);
    format!(
        r#"<tr{het}><td class="num"><b>{so}</b></td><td><a href="{b}/van-ban/{id}" data-ten>{ty}</a>{tt}</td><td>{loai}</td><td class="num">{bh}</td><td class="num">{n}</td><td>{ng}</td></tr>"#,
        so = esc(&it.so_ky_hieu),
        b = app.base,
        id = esc(&it.id),
        ty = esc(&ty),
        loai = esc(&it.loai),
        bh = d(&it.ngay_ban_hanh),
        n = if it.so_dieu == 0 {
            "–".to_string()
        } else {
            it.so_dieu.to_string()
        },
        ng = esc(&nguon_label(it)),
        het = if it.tinh_trang == "het_hieu_luc" {
            r#" class="het""#
        } else {
            ""
        },
        tt = tt_nhan(it),
    )
}

pub fn danh_muc(app: &App, p: &ListParams) -> String {
    let per = p.per;
    let needle = fold(p.q.trim());
    let hit_q = |c: &CatItem| {
        needle.is_empty()
            || fold(&c.so_ky_hieu).contains(&needle)
            || fold(&c.trich_yeu).contains(&needle)
    };
    // Lọc theo ô tìm và năm trước; mỗi nhóm chip đếm theo các bộ lọc còn lại.
    let lv_ok = |c: &CatItem| match p.lv {
        "" => true,
        "-" => c.linh_vuc.is_empty(),
        l => c.linh_vuc.iter().any(|x| x == l),
    };
    let tt_ok = |c: &CatItem| p.tt.is_empty() || c.tinh_trang == p.tt;
    let loai_ok = |c: &CatItem| p.loai.is_empty() || c.loai == p.loai;
    let mut cq_ok = loc_co_quan(p.cq);
    let base: Vec<&CatItem> = app
        .catalog
        .iter()
        .filter(|c| cq_ok(c))
        .filter(|c| p.nam.is_empty() || c.nam() == p.nam)
        .filter(|c| p.nhom.is_empty() || super::moi::thuoc_nhom(c, p.nhom))
        .filter(|c| p.tu.is_none_or(|t| c.ngay_ban_hanh.is_some_and(|d| d >= t)))
        .filter(|c| hit_q(c))
        .collect();
    let mut items: Vec<&CatItem> = base
        .iter()
        .copied()
        .filter(|c| loai_ok(c) && lv_ok(c) && tt_ok(c))
        .collect();
    match p.sx {
        "cu" => items.reverse(),
        "ten" => items.sort_by_cached_key(|c| fold(&c.trich_yeu)),
        _ => {}
    }
    let total = items.len();
    let pages = total.div_ceil(per).max(1);
    let page = p.page.min(pages - 1);
    let pairs = p.pairs();
    let filtered = !(p.loai.is_empty()
        && p.nam.is_empty()
        && p.lv.is_empty()
        && p.tt.is_empty()
        && p.nhom.is_empty()
        && p.cq.is_empty()
        && p.tu.is_none()
        && needle.is_empty());

    let mut s = String::new();
    let title = if p.loai.is_empty() {
        "Danh mục văn bản".to_string()
    } else {
        p.loai.to_string()
    };
    let _ = write!(s, "<h1>{}</h1>", esc(&title));
    // Con số lớn: đang có bao nhiêu văn bản, trong tổng số bao nhiêu.
    let _ = write!(
        s,
        r#"<p class="tally num"><b>{}</b><span>văn bản{}</span>"#,
        fmt_num(total),
        if filtered {
            format!(
                " khớp bộ lọc, trên {} văn bản trong kho",
                fmt_num(app.catalog.len())
            )
        } else {
            " trong kho".to_string()
        }
    );
    if let Some(t) = app.as_of.as_ref() {
        let _ = write!(
            s,
            r#"<span class="asd">Tổng hợp đến {}</span>"#,
            vn_datetime(t).split(' ').next().unwrap_or("")
        );
    }
    s.push_str("</p>");

    // Ô tìm trong danh mục + năm + thứ tự.
    let _ = write!(
        s,
        r#"<form class="filters dm" action="{}/danh-muc" method="get">{}<label class="fq"><span class="vh">Tìm theo tên hoặc số hiệu</span>{ICON_TIM}<input type="search" name="q" value="{}" placeholder="Tên hoặc số hiệu, ví dụ: đất đai, 45/2013"></label>"#,
        app.base,
        hidden(&pairs, &["q", "nam", "sx"]),
        esc(p.q)
    );
    s.push_str(r#"<select name="nam" aria-label="Năm ban hành"><option value="">Mọi năm</option>"#);
    for y in &app.years {
        let sel = if y == p.nam { " selected" } else { "" };
        let _ = write!(s, r#"<option{sel}>{y}</option>"#);
    }
    s.push_str(r#"</select><select name="sx" aria-label="Thứ tự">"#);
    for (v, l) in [("", "Mới nhất"), ("cu", "Cũ nhất"), ("ten", "Theo tên A–Z")] {
        let sel = if v == p.sx { " selected" } else { "" };
        let _ = write!(s, r#"<option value="{v}"{sel}>{l}</option>"#);
    }
    s.push_str("</select><button>Lọc</button></form>");

    // Loại văn bản: mỗi loại kèm số văn bản trong phạm vi đang lọc.
    s.push_str(r#"<nav class="chips facet" aria-label="Loại văn bản">"#);
    let cur = |on: bool| if on { r#" aria-current="true""# } else { "" };
    let _ = write!(
        s,
        r#"<a class="chip" href="{}"{}>Tất cả<small>{}</small></a>"#,
        dm_url(app, &pairs, &[("loai", "")]),
        cur(p.loai.is_empty()),
        fmt_num(base.iter().filter(|c| lv_ok(c) && tt_ok(c)).count())
    );
    // Bảy loại nhiều văn bản nhất hiện sẵn; các loại còn lại gom vào "Thêm N loại" (tự mở khi đang chọn một loại trong đó).
    const LOAI_HIEN: usize = 7;
    let mut them = String::new();
    let mut them_n = 0;
    let mut them_mo = false;
    let mut hien = 0;
    for (l, _) in &app.loai_counts {
        let n = base
            .iter()
            .filter(|c| &c.loai == l && lv_ok(c) && tt_ok(c))
            .count();
        if (n == 0 && l != p.loai) || l.is_empty() {
            continue;
        }
        let chip = format!(
            r#"<a class="chip" href="{}"{}>{}<small>{}</small></a>"#,
            dm_url(app, &pairs, &[("loai", l)]),
            cur(l == p.loai),
            esc(l),
            fmt_num(n)
        );
        if hien < LOAI_HIEN {
            s.push_str(&chip);
            hien += 1;
        } else {
            them.push_str(&chip);
            them_n += 1;
            them_mo |= l == p.loai;
        }
    }
    if them_n > 0 {
        let _ = write!(
            s,
            r#"<details class="chmore"{}><summary>Thêm {them_n} loại</summary><div class="chips">{them}</div></details>"#,
            if them_mo { " open" } else { "" }
        );
    }
    s.push_str("</nav>");

    // Lĩnh vực và tình trạng: gom vào một hàng thu gọn, tự mở khi đang lọc theo một trong hai.
    let _ = write!(
        s,
        r#"<details class="dmmore"{}><summary>Lọc theo lĩnh vực, tình trạng hiệu lực</summary>"#,
        if p.lv.is_empty() && p.tt.is_empty() {
            ""
        } else {
            " open"
        }
    );

    // Lĩnh vực: chip theo từng nhóm, kèm số văn bản trong phạm vi đang lọc.
    let _ = write!(
        s,
        r#"<nav class="chips facet" aria-label="Lĩnh vực"><span class="fh">Lĩnh vực<small>{LV_NOTE}</small></span>"#
    );
    let lv_n = |l: &str| {
        base.iter()
            .filter(|c| {
                loai_ok(c)
                    && tt_ok(c)
                    && if l == "-" {
                        c.linh_vuc.is_empty()
                    } else {
                        c.linh_vuc.iter().any(|x| x == l)
                    }
            })
            .count()
    };
    let _ = write!(
        s,
        r#"<a class="chip" href="{}"{}>Tất cả<small>{}</small></a>"#,
        dm_url(app, &pairs, &[("lv", "")]),
        cur(p.lv.is_empty()),
        fmt_num(base.iter().filter(|c| loai_ok(c) && tt_ok(c)).count())
    );
    let lvs = crate::quan_he::LINH_VUC
        .iter()
        .map(|(t, _)| *t)
        .chain(std::iter::once("-"));
    for l in lvs {
        let n = lv_n(l);
        if n == 0 && l != p.lv {
            continue;
        }
        let _ = write!(
            s,
            r#"<a class="chip" href="{}"{}>{}<small>{}</small></a>"#,
            dm_url(app, &pairs, &[("lv", l)]),
            cur(l == p.lv),
            esc(lv_ten(l)),
            fmt_num(n)
        );
    }
    s.push_str("</nav>");

    // Tình trạng hiệu lực.
    let _ = write!(
        s,
        r#"<nav class="chips facet" aria-label="Tình trạng hiệu lực"><span class="fh">Tình trạng<small>{LV_NOTE}</small></span>"#
    );
    let _ = write!(
        s,
        r#"<a class="chip" href="{}"{}>Tất cả<small>{}</small></a>"#,
        dm_url(app, &pairs, &[("tt", "")]),
        cur(p.tt.is_empty()),
        fmt_num(base.iter().filter(|c| loai_ok(c) && lv_ok(c)).count())
    );
    for t in super::search::TINH_TRANG {
        let n = base
            .iter()
            .filter(|c| c.tinh_trang == t && loai_ok(c) && lv_ok(c))
            .count();
        if n == 0 && t != p.tt {
            continue;
        }
        let _ = write!(
            s,
            r#"<a class="chip" href="{}"{}>{}<small>{}</small></a>"#,
            dm_url(app, &pairs, &[("tt", t)]),
            cur(t == p.tt),
            crate::quan_he::nhan_tinh_trang(t),
            fmt_num(n)
        );
    }
    s.push_str("</nav></details>");

    // Bộ lọc đang bật: bấm để gỡ từng cái.
    if filtered {
        s.push_str(r#"<p class="active"><span>Đang lọc</span>"#);
        for (k, label) in [
            ("q", format!("“{}”", p.q.trim())),
            ("loai", p.loai.to_string()),
            ("nam", format!("Năm {}", p.nam)),
            ("lv", lv_ten(p.lv).to_string()),
            ("tt", crate::quan_he::nhan_tinh_trang(p.tt).to_string()),
            (
                "gan",
                p.tu.map(|t| format!("3 tháng gần đây (từ {})", vn_date(&t)))
                    .unwrap_or_default(),
            ),
            ("nhom", super::moi::ten_nhom(p.nhom).to_string()),
            ("cq", p.cq.to_string()),
        ] {
            let on = match k {
                "q" => !needle.is_empty(),
                "loai" => !p.loai.is_empty(),
                "lv" => !p.lv.is_empty(),
                "tt" => !p.tt.is_empty(),
                "gan" => p.tu.is_some(),
                "nhom" => !p.nhom.is_empty(),
                "cq" => !p.cq.is_empty(),
                _ => !p.nam.is_empty(),
            };
            if on {
                let _ = write!(
                    s,
                    r#"<a href="{}" title="Bỏ điều kiện này">{}<i aria-hidden="true">×</i></a>"#,
                    dm_url(app, &pairs, &[(k, "")]),
                    esc(&label)
                );
            }
        }
        let _ = write!(
            s,
            r#"<a class="clr" href="{}">Xóa hết bộ lọc</a></p>"#,
            dm_url(
                app,
                &pairs,
                &[
                    ("q", ""),
                    ("loai", ""),
                    ("nam", ""),
                    ("lv", ""),
                    ("tt", ""),
                    ("nhom", ""),
                    ("cq", ""),
                    ("gan", ""),
                ],
            )
        );
    }

    if items.is_empty() {
        s.push_str(
            concat!(
                r#"<p class="empty">"#,
                ic!(
                    "lech",
                    r#"<path d="M12 5v15M8 20h8M5 9l14-4M5 9l-2.5 6h5zM2.5 15a2.5 2.5 0 0 0 5 0M19 5l-2.5 6h5zM16.5 11a2.5 2.5 0 0 0 5 0"/>"#
                ),
                "<span>Không có văn bản nào khớp bộ lọc. Hãy thử từ khác, hoặc chọn loại, năm khác.</span></p>"
            ),
        );
    } else {
        let from = page * per + 1;
        let to = (from + per - 1).min(total);
        // Thanh trạng thái: đang xem từ đâu tới đâu, kiểu hiển thị, số dòng mỗi trang.
        let _ = write!(
            s,
            r#"<div class="lbar num"><p>Đang xem <b>{}–{}</b> trên <b>{}</b></p><div class="seg" role="group" aria-label="Kiểu hiển thị"><a href="{}"{}>Thẻ</a><a href="{}"{}>Bảng</a></div><div class="seg" role="group" aria-label="Số văn bản mỗi trang"><span>Mỗi trang</span>"#,
            fmt_num(from),
            fmt_num(to),
            fmt_num(total),
            dm_url(app, &pairs, &[("kieu", "")]),
            cur(p.kieu != "bang"),
            dm_url(app, &pairs, &[("kieu", "bang")]),
            cur(p.kieu == "bang"),
        );
        for n in [20usize, 50, 100] {
            let v = if n == PER_DEFAULT {
                String::new()
            } else {
                n.to_string()
            };
            let _ = write!(
                s,
                r#"<a href="{}"{}>{n}</a>"#,
                dm_url(app, &pairs, &[("moi", &v)]),
                cur(n == per)
            );
        }
        s.push_str("</div></div>");
        // Tiêu đề ẩn để thẻ h3 của từng văn bản không nhảy cấp ngay dưới h1.
        s.push_str(r#"<h2 class="vh">Danh sách văn bản</h2>"#);
        let shown = items.iter().skip(page * per).take(per);
        if p.kieu == "bang" {
            s.push_str(r#"<div class="tblw"><table class="tbl"><thead><tr><th>Số hiệu</th><th>Tên văn bản</th><th>Loại</th><th>Ban hành</th><th>Số điều</th><th>Nguồn</th></tr></thead><tbody>"#);
            for it in shown {
                s.push_str(&table_row(app, it));
            }
            s.push_str("</tbody></table></div>");
        } else {
            s.push_str(r#"<ol class="res">"#);
            for it in shown {
                s.push_str(&item_link(app, it));
            }
            s.push_str("</ol>");
        }
        let pp: Vec<(&str, &str)> = pairs.iter().map(|(k, v)| (*k, v.as_str())).collect();
        s.push_str(&pager(app, "danh-muc", &pp, page, total, per));
    }
    layout(
        app,
        Page {
            title: &title,
            q: "",
            cur: "danh-muc",
            hero: None,
            body: s,
            desc: format!(
                "Danh mục {} văn bản pháp luật Việt Nam: lọc theo loại và năm ban hành, tìm theo tên hoặc số hiệu.",
                fmt_num(app.catalog.len())
            ),
            // Chỉ trang danh mục gốc được lập chỉ mục; trang có lọc hoặc phân trang là bản phụ.
            canon: (p.loai.is_empty()
                && p.nam.is_empty()
                && p.lv.is_empty()
                && p.tt.is_empty()
                && p.nhom.is_empty()
                && p.tu.is_none()
                && p.q.trim().is_empty()
                && p.sx.is_empty()
                && p.kieu.is_empty()
                && p.page == 0)
                .then(|| "/danh-muc".into()),
        },
    )
}

/// Phân trang đánh số: trang đầu, trang cuối, hai trang kề mỗi bên, và ô nhảy tới trang khi có nhiều trang.
pub(super) fn pager(
    app: &App,
    path: &str,
    pairs: &[(&str, &str)],
    page: usize,
    total: usize,
    per: usize,
) -> String {
    let pages = total.div_ceil(per);
    if pages <= 1 {
        return String::new();
    }
    let extra: String = pairs
        .iter()
        .map(|(k, v)| format!("{k}={}&amp;", qs(v)))
        .collect();
    let href = |n: usize| format!("{}/{path}?{extra}trang={n}", app.base);
    let cur = page + 1;
    let mut s = String::from(r#"<nav class="pager num" aria-label="Phân trang">"#);
    if cur > 1 {
        let _ = write!(
            s,
            r#"<a class="pn" href="{}" rel="prev">Trang trước</a>"#,
            href(cur - 1)
        );
    }
    s.push_str("<ol>");
    let mut last = 0;
    for n in 1..=pages {
        if !(n == 1 || n == pages || n.abs_diff(cur) <= 2) {
            continue;
        }
        if n > last + 1 {
            s.push_str(r#"<li class="gap" aria-hidden="true">…</li>"#);
        }
        if n == cur {
            let _ = write!(
                s,
                r#"<li><a href="{}" aria-current="page"><span class="vh">Trang </span>{n}</a></li>"#,
                href(n)
            );
        } else {
            let _ = write!(
                s,
                r#"<li><a href="{}"><span class="vh">Trang </span>{n}</a></li>"#,
                href(n)
            );
        }
        last = n;
    }
    s.push_str("</ol>");
    if cur < pages {
        let _ = write!(
            s,
            r#"<a class="pn" href="{}" rel="next">Trang sau</a>"#,
            href(cur + 1)
        );
    }
    if pages > 7 {
        let _ = write!(
            s,
            r#"<form class="goto" action="{}/{path}" method="get">"#,
            app.base
        );
        for (k, v) in pairs {
            let _ = write!(s, r#"<input type="hidden" name="{k}" value="{}">"#, esc(v));
        }
        let _ = write!(
            s,
            r#"<label>Tới trang <input type="number" name="trang" min="1" max="{pages}" required inputmode="numeric" aria-label="Số trang, từ 1 đến {pages}"></label><span>/ {pages}</span><button>Đi</button></form>"#
        );
    }
    s.push_str("</nav>");
    s
}

/// Địa chỉ trang tìm với các tham số không rỗng; `page` 0 thì bỏ `trang`.
fn tim_url(app: &App, q: &str, f: Filt, xem: &str, page: usize) -> String {
    let mut u = format!("{}/tim?q={}", app.base, qs(q));
    for (k, v) in [
        ("loai", f.loai),
        ("nam", f.nam),
        ("lv", f.lv),
        ("tt", f.tt),
        ("cq", f.cq),
        ("sx", f.sx),
        ("xem", xem),
    ] {
        if !v.is_empty() {
            let _ = write!(u, "&amp;{k}={}", qs(v));
        }
    }
    if f.td {
        u.push_str("&amp;td=1");
    }
    if f.dung {
        u.push_str("&amp;dung=1");
    }
    if page > 0 {
        let _ = write!(u, "&amp;trang={}", page + 1);
    }
    u
}

/// Tên hiển thị của một giá trị lĩnh vực ("-" là chưa xếp loại).
fn lv_ten(v: &str) -> &str {
    if v == "-" {
        "Chưa xếp loại"
    } else {
        v
    }
}

/// Cột lọc bên trái: mỗi dòng là một liên kết thường (không cần JavaScript), bấm lần nữa để bỏ lọc.
fn facets(app: &App, q: &str, f: Filt, xem: &str, r: &super::search::Results) -> String {
    let mut s = String::from(r#"<aside class="fac" id="loc" aria-label="Lọc kết quả">"#);
    // `kind`: loai | nam | lv | tt | cq. Bấm một dòng đang bật thì bỏ lọc đó.
    let block = |s: &mut String, h: &str, note: &str, rows: &[(String, usize)], kind: &str| {
        let rows: Vec<&(String, usize)> =
            rows.iter().filter(|(l, _)| !l.trim().is_empty()).collect();
        if rows.is_empty() {
            return;
        }
        let cur = match kind {
            "loai" => f.loai,
            "nam" => f.nam,
            "lv" => f.lv,
            "cq" => f.cq,
            _ => f.tt,
        };
        let max = rows.iter().map(|r| r.1).max().unwrap_or(1).max(1);
        let _ = write!(s, r#"<div><h2>{h}</h2>"#);
        if !note.is_empty() {
            let _ = write!(s, r#"<p class="fnote">{note}</p>"#);
        }
        s.push_str("<ul>");
        for (l, n) in rows {
            let on = l == cur;
            let v = if on { "" } else { l.as_str() };
            let g = match kind {
                "loai" => Filt { loai: v, ..f },
                "nam" => Filt { nam: v, ..f },
                "lv" => Filt { lv: v, ..f },
                "cq" => Filt { cq: v, ..f },
                _ => Filt { tt: v, ..f },
            };
            let label = match kind {
                "lv" => lv_ten(l).to_string(),
                "cq" if l == "-" => "Cơ quan khác".to_string(),
                "tt" => crate::quan_he::nhan_tinh_trang(l).to_string(),
                _ => l.clone(),
            };
            let _ = write!(
                s,
                r#"<li><a href="{}" style="--w:{}%"{}><span>{}</span><small class="num">{}</small></a></li>"#,
                tim_url(app, q, g, xem, 0),
                (n * 100 / max).max(2),
                if on { r#" aria-current="true""# } else { "" },
                esc(&label),
                fmt_num(*n)
            );
        }
        s.push_str("</ul></div>");
    };
    // Tình trạng: lối tắt "chỉ còn hiệu lực" đứng đầu cột.
    {
        let on = f.tt == "con_hieu_luc";
        let n =
            r.tt.iter()
                .find(|(l, _)| l == "con_hieu_luc")
                .map_or(0, |x| x.1);
        let g = Filt {
            tt: if on { "" } else { "con_hieu_luc" },
            ..f
        };
        if n > 0 || on {
            let _ = write!(
                s,
                r#"<a class="fonly" href="{}"{}><span>Chỉ văn bản còn hiệu lực</span><small class="num">{}</small></a>"#,
                tim_url(app, q, g, xem, 0),
                if on { r#" aria-current="true""# } else { "" },
                fmt_num(n)
            );
        }
    }
    block(&mut s, "Loại văn bản", "", &r.loai, "loai");
    block(&mut s, "Năm ban hành", "", &r.nam, "nam");
    let lv_rows: Vec<(String, usize)> = r.lv.clone();
    block(&mut s, "Lĩnh vực", LV_NOTE, &lv_rows, "lv");
    let tt_rows: Vec<(String, usize)> = r.tt.clone();
    block(&mut s, "Tình trạng", LV_NOTE, &tt_rows, "tt");
    // Cơ quan ban hành: 12 cơ quan có nhiều kết quả nhất, và cơ quan đang chọn nếu nằm ngoài số đó.
    let cq_rows: Vec<(String, usize)> =
        r.cq.iter()
            .enumerate()
            .filter(|(i, (l, _))| *i < 12 || l == f.cq)
            .map(|(_, x)| x.clone())
            .collect();
    block(&mut s, "Cơ quan ban hành", "", &cq_rows, "cq");
    if [f.loai, f.nam, f.lv, f.tt, f.cq]
        .iter()
        .any(|v| !v.is_empty())
    {
        let bo = Filt {
            loai: "",
            nam: "",
            lv: "",
            tt: "",
            cq: "",
            ..f
        };
        let _ = write!(
            s,
            r#"<a class="fclr" href="{}">Xóa hết bộ lọc</a>"#,
            tim_url(app, q, bo, xem, 0)
        );
    }
    s.push_str("</aside>");
    s
}

/// Chữ thường từ đoạn trích có <b>: bỏ thẻ, trả ký tự đã thoát.
fn plain(snip_html: &str) -> String {
    snip_html
        .replace("<b>", "")
        .replace("</b>", "")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

/// Nút "Thêm vào sổ": ẩn cho tới khi JavaScript chạy; mọi dữ liệu nằm trong thuộc tính data-*.
pub(crate) fn so_btn(
    cls: &str,
    dieu: &str,
    title: &str,
    vb: &str,
    url: &str,
    snip: &str,
    q: &str,
) -> String {
    let mut s = format!(
        r#"<button class="so-add {cls}" type="button" hidden aria-pressed="false" data-dieu="{}" data-title="{}" data-vb="{}" data-url="{}" data-snip="{}""#,
        esc(dieu),
        esc(title),
        esc(vb),
        esc(url),
        esc(snip)
    );
    if !q.is_empty() {
        let _ = write!(s, r#" data-q="{}""#, esc(q));
    }
    if cls == "ic" {
        let _ = write!(s, r#" title="Thêm vào sổ">{ICON_SOGHI}"#);
    } else {
        s.push('>');
    }
    s.push_str(r#"<span>Thêm vào sổ</span></button>"#);
    s
}

/// Đường dẫn tới văn bản kèm `?hl=` (trang văn bản tô từ khóa đã tìm), giữ neo điều ở cuối.
fn voi_hl(app: &App, id: &str, anchor: &str, q: &str) -> String {
    let mut u = format!("{}/van-ban/{id}", app.base);
    if !q.trim().is_empty() {
        let _ = write!(u, "?hl={}", qs(q.trim()));
    }
    if !anchor.is_empty() {
        let _ = write!(u, "#{anchor}");
    }
    u
}

fn hit_li(app: &App, h: &super::search::Hit, q: &str, in_group: bool) -> String {
    let href = if h.anchor.is_empty() {
        format!("{}/van-ban/{}", app.base, h.id)
    } else {
        format!("{}/van-ban/{}#{}", app.base, h.id, h.anchor)
    };
    let link = voi_hl(app, &h.id, &h.anchor, q);
    let cat = app.by_id.get(&h.id).map(|&i| &app.catalog[i]);
    let src = if in_group {
        String::new()
    } else {
        cat.map(src_line).unwrap_or_default()
    };
    let ty = cat
        .map(|c| c.trich_yeu.trim().trim_end_matches('.'))
        .unwrap_or("");
    // Cột trái: số Điều thật lớn. Kết quả là cả văn bản thì ghi "Văn bản".
    let dieu = h.heading.strip_prefix("Điều ").filter(|_| h.kind == "dieu");
    let (left, t, so) = match dieu {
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
                so.to_string(),
            )
        }
        // Đoạn ngoài điều: phụ lục, phần mở đầu, nội dung dưới chương, mục.
        None if h.kind == "doan" => {
            let nhan = ["Phụ lục", "Chương", "Mục", "Phần mở đầu", "Phần"]
                .into_iter()
                .find(|p| h.heading.starts_with(p))
                .map_or("Nội dung", |p| {
                    if p == "Phần mở đầu" {
                        "Mở đầu"
                    } else {
                        p
                    }
                });
            (nhan.to_string(), h.heading.clone(), String::new())
        }
        None => {
            let t = if ty.is_empty() { h.title.as_str() } else { ty };
            ("Văn bản".to_string(), t.to_string(), String::new())
        }
    };
    let vb_line = if in_group {
        String::new()
    } else {
        format!(r#"<p class="vb num" data-ten>{}</p>"#, esc(&h.title))
    };
    let btn = so_btn("", &so, &t, &h.title, &href, &plain(&h.snippet_html), q);
    // Điều không có tên: cột trái đã ghi "Điều 31", chữ liên kết nói rõ mở gì thay vì lặp lại.
    let t = if !so.is_empty() && t == format!("Điều {so}") {
        format!("Toàn văn {t}")
    } else {
        t
    };
    format!(
        r#"<li class="hit{het}"><div class="dieu">{left}</div><div><h3><a href="{link}" data-ten>{t}</a>{tt}</h3>{vb_line}<p class="snip" lang="vi">{snip}</p>{src}<div class="hact">{btn}</div></div></li>"#,
        link = esc(&link),
        t = esc(&t),
        snip = h.snippet_html,
        het = cat.map_or("", |c| het_cls(&c.tinh_trang)),
        tt = cat.filter(|_| !in_group).map_or(String::new(), tt_nhan),
    )
}

/// "Nghị định 47/2017/NĐ-CP" (bỏ phần trống).
pub(super) fn loai_so(c: &CatItem) -> String {
    [c.loai.as_str(), c.so_ky_hieu.as_str()]
        .iter()
        .filter(|x| !x.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Kết quả gom: mỗi thẻ là một văn bản (bản đang áp dụng mới nhất trong họ văn bản cùng tên), tối
/// đa ba điều khớp nhất, liên kết tới các điều khác, và dòng "bản khác cùng chủ đề" thay cho việc lặp
/// lại cùng một nội dung qua từng năm (vd. nghị định lương cơ sở).
fn grouped(app: &App, q: &str, nhom: &[super::search::Nhom]) -> String {
    let mut s = String::from(r#"<div class="grps">"#);
    for (n, g) in nhom.iter().enumerate() {
        let d = &g.dau;
        let cat = app.by_id.get(&d.id).map(|&i| &app.catalog[i]);
        // Tiêu đề là loại + số hiệu (ngắn, dễ nhận ra), trích yếu là dòng phụ cắt ở hai dòng.
        let (mut name, mut ty) = match cat {
            Some(c) => (loai_so(c), ten_gon(c)),
            None => (
                d.hits.first().map(|h| h.title.clone()).unwrap_or_default(),
                String::new(),
            ),
        };
        if name.is_empty() {
            name = std::mem::take(&mut ty);
        }
        if let Some(y) = cat
            .map(|c| c.nam())
            .filter(|y| !y.is_empty() && !name.contains(y.as_str()))
        {
            let _ = write!(name, " ({y})");
        }
        let dem = match (d.so_dieu, d.so_doan) {
            _ if d.nghia => "gần nghĩa câu hỏi, không chứa đủ từ đã gõ".to_string(),
            (0, 0) => "khớp tên văn bản".to_string(),
            (0, n) => format!("{} đoạn khớp ngoài các điều", fmt_num(n)),
            (n, 0) => format!("{} điều khớp", fmt_num(n)),
            (n, m) => format!("{} điều khớp, {} đoạn ngoài điều", fmt_num(n), fmt_num(m)),
        };
        let _ = write!(
            s,
            r#"<details class="grp"{open}><summary><i class="num">{k}</i><span><strong class="num" data-ten>{name}</strong>{tt}{ai}<em class="ty" title="{ty}" data-ten>{ty}</em><small class="num">{dem}</small></span></summary><ol class="gli">"#,
            open = if n < 3 { " open" } else { "" },
            k = if d.nghia {
                "≈".to_string()
            } else if d.so_dieu == 0 {
                "VB".to_string()
            } else {
                fmt_num(d.so_dieu)
            },
            name = esc(&name),
            ty = esc(&ty),
            dem = esc(&dem),
            tt = cat.map_or(String::new(), tt_nhan),
            ai = if d.nghia {
                r#"<span class="stt stt-ai" title="Văn bản có mặt nhờ AI so nghĩa câu hỏi">AI</span>"#
            } else if d.dieu_nghia {
                r#"<span class="stt stt-ai" title="Điều đứng đầu được AI chọn theo nghĩa câu hỏi">AI</span>"#
            } else {
                ""
            },
        );
        for h in &d.hits {
            s.push_str(&hit_li(app, h, q, true));
        }
        s.push_str("</ol>");
        let shown = d.hits.iter().filter(|h| h.kind == "dieu").count();
        if d.so_dieu > shown {
            let _ = write!(
                s,
                r#"<p class="gmore"><a href="{}/van-ban/{}">Mở văn bản, còn {} điều khớp khác</a></p>"#,
                app.base,
                esc(&d.id),
                fmt_num(d.so_dieu - shown)
            );
        }
        if !g.ban_khac.is_empty() {
            let _ = write!(
                s,
                r#"<div class="bkhac"><span>Bản khác cùng chủ đề ({}):</span><ul>"#,
                g.ban_khac.len()
            );
            for b in &g.ban_khac {
                let c = app.by_id.get(&b.id).map(|&i| &app.catalog[i]);
                let label = c
                    .map(|c| {
                        let so = if c.so_ky_hieu.is_empty() {
                            c.id.as_str()
                        } else {
                            c.so_ky_hieu.as_str()
                        };
                        let y = c.nam();
                        if y.is_empty() || so.contains(y.as_str()) {
                            so.to_string()
                        } else {
                            format!("{so} ({y})")
                        }
                    })
                    .unwrap_or_else(|| b.id.clone());
                let href = if b.anchor.is_empty() {
                    format!("{}/van-ban/{}", app.base, b.id)
                } else {
                    format!("{}/van-ban/{}#{}", app.base, b.id, b.anchor)
                };
                let _ = write!(
                    s,
                    r#"<li><a class="num" href="{}">{}{}</a></li>"#,
                    esc(&href),
                    esc(&label),
                    match c.map_or("", |c| c.tinh_trang.as_str()) {
                        "chua_co_hieu_luc" => "<small>Chưa có hiệu lực</small>",
                        "het_hieu_luc" => "<small>Hết hiệu lực</small>",
                        _ => "",
                    }
                );
            }
            s.push_str("</ul></div>");
        }
        if let Some(t) = cat.map(|c| sap_thay(app, c)).filter(|t| !t.is_empty()) {
            let _ = write!(s, r#"<p class="gsap num">{t}</p>"#);
        }
        if let Some(c) = cat {
            let _ = write!(s, r#"<div class="gsrc">{}</div>"#, src_line(c));
        }
        s.push_str("</details>");
    }
    s.push_str("</div>");
    s
}

/// Đầu mục chung cho mọi khung của trang kết quả: biểu tượng, tên phần, ghi chú ngắn bên phải. Dải
/// kính dính ở đầu màn khi cuộn trong khung. `phu` trống thì không có ghi chú; `ten`, `phu` là HTML.
pub(super) fn dau_muc(hinh: &str, ten: &str, phu: &str) -> String {
    format!(
        r#"<header class="kd-h lg"><i class="lg__lens" aria-hidden="true"></i>{hinh}<h2>{ten}</h2>{}</header>"#,
        if phu.is_empty() {
            String::new()
        } else {
            format!(r#"<span class="kd-p">{phu}</span>"#)
        }
    )
}

/// Robot 8-bit soi từng tờ rồi quăng vào hai khay, hiện lúc "AI chọn" chưa có kết quả. Chỉ là hình
/// minh họa (CSS trong style.css), không phải tiến độ thật.
const ROBOT: &str = r#"<div class="rb" aria-hidden="true"><i class="rb-r"><i class="rb-than"></i><i class="rb-mat"></i><i class="rb-tay t"></i><i class="rb-tay p"></i></i><i class="rb-bo"></i><i class="rb-nhan"></i><i class="rb-chong"></i><s class="rb-x"><i class="rb-to"></i></s><s class="rb-x"><i class="rb-to"></i></s><i class="rb-sai"></i><i class="rb-dung"></i><span>Bỏ qua</span><span>Liên quan</span></div>"#;

/// Dòng "Đã tìm thêm": cho người dùng thấy máy đã hiểu câu hỏi thế nào (cụm đời thường thành cụm
/// nào trong văn bản, từ hỏi nào đã bỏ, có nới điều kiện không), kèm lối tắt tìm đúng từ đã gõ.
/// Khi đang tìm đúng từ, đưa lối quay lại tìm mở rộng. Nằm trong ô mở từ chữ i (`cach_tim_line`).
fn mo_rong_line(app: &App, q: &str, f: Filt, xem: &str, r: &super::search::Results) -> String {
    if f.dung {
        let pt = super::tu_dien::phan_tich(q);
        // Có tìm theo nghĩa thì câu nhiều từ nào cũng có lối quay lại tìm rộng.
        let co_nghia = app.search.so_dieu_nghia().is_some() && q.split_whitespace().count() >= 2;
        if pt.mo_rong.is_empty() && pt.da_bo.is_empty() && !co_nghia {
            return String::new();
        }
        return format!(
            r#"<p>Đang tìm đúng từ đã gõ. <a href="{}">Tìm cả cách viết trong văn bản</a></p>"#,
            tim_url(app, q, Filt { dung: false, ..f }, xem, 0)
        );
    }
    let mut cau: Vec<String> = Vec::new();
    if let Some(t) = &r.them_dau {
        cau.push(format!("Đã thêm dấu: <b translate=\"no\">{}</b>.", esc(t)));
    }
    if !r.mo_rong.is_empty() {
        let ds: Vec<String> = r
            .mo_rong
            .iter()
            .map(|x| {
                format!(
                    "<span translate=\"no\"><b>{}</b> → {}</span>",
                    esc(&x.go),
                    x.them.iter().map(|t| esc(t)).collect::<Vec<_>>().join(", ")
                )
            })
            .collect();
        cau.push(format!(
            "Đã tìm thêm theo cách viết trong văn bản: {}.",
            ds.join("; ")
        ));
    }
    if !r.da_bo.is_empty() {
        let ds: Vec<String> = r
            .da_bo
            .iter()
            .map(|x| format!("<b translate=\"no\">{}</b>", esc(x)))
            .collect();
        cau.push(format!(
            "Không bắt buộc từ hỏi: {} (văn bản pháp luật không viết các từ này).",
            ds.join(", ")
        ));
    }
    if r.noi {
        cau.push(
            "Ít điều khớp đủ mọi từ, nên kết quả gồm cả điều thiếu một từ của câu hỏi.".into(),
        );
    }
    if r.gan_nghia > 0 {
        cau.push("Kết quả gồm cả văn bản gần nghĩa câu hỏi dù không chứa đủ từ đã gõ.".into());
    }
    if cau.is_empty() {
        return String::new();
    }
    format!(
        r#"<p>{} <a href="{}">Tìm đúng từ đã gõ</a></p>"#,
        cau.join(" "),
        tim_url(app, q, Filt { dung: true, ..f }, xem, 0)
    )
}

/// Một dòng mờ đầu trang kết quả: lượt tìm này có dùng AI so nghĩa không. Chữ i mở ô ghi đủ: mô
/// hình hiểu câu hỏi chạy ở đâu (dịch vụ AI dùng chung, mô hình trên máy chủ này, hay chỉ tìm theo
/// từ) và các từ đã tìm thêm. Không có gì để nói thì không có dòng này.
fn cach_tim_line(app: &App, q: &str, f: Filt, xem: &str, r: &super::search::Results) -> String {
    use super::search::{CachTim, NguonNhung};
    let dv = app.search.co_dich_vu();
    let so = fmt_num(app.search.so_dieu_nghia().unwrap_or(0));
    let ten_mh = crate::nghia::MO_HINH.trim_end_matches("-q8");
    let them = mo_rong_line(app, q, f, xem, r);
    let (mut ngan, cau) = match r.cach {
        CachTim::Tu if them.is_empty() => return String::new(),
        CachTim::Tu => ("Đã tìm thêm từ liên quan".to_string(), String::new()),
        CachTim::KhongAp => (
            "Tìm theo từ".to_string(),
            "Lượt này chỉ tìm theo từ đã gõ. AI so nghĩa dùng cho câu từ hai từ trở lên, khi xem gom theo văn bản và xếp theo độ khớp.".to_string(),
        ),
        CachTim::Lui => (
            "Chỉ tìm theo từ".to_string(),
            if dv {
                "Dịch vụ AI dùng chung không trả lời, nên lượt này chỉ tìm theo từ đã gõ.".to_string()
            } else {
                "Mô hình so nghĩa gặp lỗi, nên lượt này chỉ tìm theo từ đã gõ.".to_string()
            },
        ),
        CachTim::Nghia { nguon, ms, nho } => {
            // Số mili giây chỉ tính bước hiểu câu hỏi (đổi thành vectơ), chưa tính so nghĩa, xếp hạng.
            let (luc, luc_ngan) = if nho {
                (" (dùng lại lần tìm trước)".to_string(), String::new())
            } else {
                let t = format!(
                    r#" trong <span class="num">{} ms</span>"#,
                    fmt_num(ms as usize)
                );
                (t.clone(), t)
            };
            let sau = format!(
                r#"So nghĩa với <span class="num">{so}</span> điều trong bộ dữ liệu."#
            );
            match (nguon, dv) {
                (NguonNhung::DichVu, _) => (
                    format!("AI hiểu câu hỏi{luc_ngan}"),
                    format!("Sử dụng mô hình {ten_mh} để hiểu câu hỏi{luc}. {sau}"),
                ),
                (NguonNhung::TaiCho, true) => (
                    format!("AI dự phòng hiểu câu hỏi{luc_ngan}"),
                    format!(
                        "Dịch vụ AI dùng chung không trả lời. Sử dụng mô hình {ten_mh} dự phòng trên máy chủ này để hiểu câu hỏi{luc}. {sau}"
                    ),
                ),
                (NguonNhung::TaiCho, false) => (
                    format!("AI hiểu câu hỏi{luc_ngan}"),
                    format!(
                        "Sử dụng mô hình {ten_mh} trên máy chủ này để hiểu câu hỏi{luc}. {sau}"
                    ),
                ),
            }
        }
    };
    if f.dung && !them.is_empty() {
        ngan = "Đang tìm đúng từ đã gõ".into();
    }
    let cau = if cau.is_empty() {
        cau
    } else {
        format!("<p>{cau}</p>")
    };
    format!(
        r#"<div class="ctim"><span class="ctim-c">{ngan}</span><button type="button" aria-label="Xem cách tìm" aria-expanded="false" aria-controls="ctim">{DM_I}</button><div class="ctim-n" id="ctim">{cau}{them}</div></div>"#
    )
}

/// Chữ trong thẻ soạn sẵn: **đậm** và [chữ](mã văn bản#dieu-N) (chỉ dẫn tới văn bản trong kho).
fn md_dong(app: &App, t: &str) -> String {
    static LK: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    static DAM: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let lk = LK.get_or_init(|| {
        regex::Regex::new(r"\[([^\]]+)\]\(([a-z0-9-]+)(#dieu-[0-9a-z]+)\)").unwrap()
    });
    let dam = DAM.get_or_init(|| regex::Regex::new(r"\*\*([^*]+)\*\*").unwrap());
    let t = esc(t);
    let t = lk.replace_all(&t, |c: &regex::Captures| {
        format!(
            r#"<a href="{}/van-ban/{}{}">{}</a>"#,
            app.base, &c[2], &c[3], &c[1]
        )
    });
    dam.replace_all(&t, "<b>$1</b>").into_owned()
}

/// Ghi chú cách trích (ghi lúc dựng kho, có tên công cụ và câu lệnh cho người vận hành) viết lại cho
/// người đọc. Câu không có trong bảng thì giữ nguyên.
fn ghi_chu_hien(g: &str) -> String {
    const XEM_GOC: &str = "chưa có chữ để đọc trên trang này; xem bản gốc ở Phiếu nguồn.";
    const DOI: [(&str, &str); 9] = [
        (
            "Nguồn chỉ có bản .doc (Word 97); nội dung trích từ bản chuyển sang .docx bằng LibreOffice.",
            "Nguồn chỉ có file Word đời cũ (.doc); chữ trên trang lấy từ bản đã chuyển định dạng.",
        ),
        (
            "Nguồn chỉ có bản .rtf; nội dung trích từ bản chuyển sang .docx bằng LibreOffice.",
            "Nguồn chỉ có file .rtf; chữ trên trang lấy từ bản đã chuyển định dạng.",
        ),
        (
            "nội dung trích bằng pdftotext, có thể lệch xuống dòng hoặc bảng.",
            "chữ trên trang do máy trích ra, chỗ xuống dòng và bảng có thể lệch.",
        ),
        (
            "nội dung nhận dạng chữ bằng OCR (tesseract), có thể sai chữ, số.",
            "chữ trên trang do máy đọc từ ảnh, có thể sai chữ, số.",
        ),
        (
            "File gốc gõ bằng phông TCVN3 (.VnTime), đã chuyển sang Unicode.",
            "File gốc dùng phông chữ cũ (TCVN3), chữ trên trang đã được chuyển mã.",
        ),
        (
            "LibreOffice không mở được file nên phần này lấy chữ bằng antiword: mất số thứ tự tự động và khung bảng, cần đối chiếu bản gốc.",
            "File gốc khó đọc nên trang thiếu số thứ tự tự động và khung bảng, cần đối chiếu bản gốc.",
        ),
        (" (chạy `luat bo-sung-pdf` để tải PDF).", "."),
        ("chưa nhận dạng chữ; chạy `luat ocr`", XEM_GOC),
        ("chưa chuyển đổi được; chạy `luat chuyen-doc`", XEM_GOC),
    ];
    let mut t = g.to_string();
    for (cu, moi) in DOI {
        t = t.replace(cu, moi);
    }
    t = t.replace(
        "Nguồn chỉ có bản .doc (Word 97), chưa tải hoặc chưa chuyển đổi; chạy `luat chuyen-doc`",
        &format!("Nguồn chỉ có file Word đời cũ (.doc), {XEM_GOC}"),
    );
    // Phần còn lại của câu lệnh: "(cần ...)." hoặc dấu chấm.
    for duoi in [" (cần tesseract-ocr-vie).", " (cần LibreOffice).", "."] {
        t = t.replace(&format!("{XEM_GOC}{duoi}"), XEM_GOC);
    }
    t
}

/// Nội dung thẻ soạn sẵn: đoạn văn, gạch đầu dòng, bảng (dòng đầu là tiêu đề cột).
fn md(app: &App, src: &str) -> String {
    let o = |l: &str| -> Vec<String> {
        l.trim()
            .trim_start_matches('|')
            .trim_end_matches('|')
            .split('|')
            .map(|c| md_dong(app, c.trim()))
            .collect()
    };
    let mut s = String::new();
    for khoi in src.split("\n\n").map(str::trim).filter(|k| !k.is_empty()) {
        let dong: Vec<&str> = khoi.lines().collect();
        if dong.len() >= 2 && dong[0].starts_with('|') && dong[1].starts_with("|--") {
            let dau = o(dong[0]);
            s.push_str(r#"<div class="tblw"><table class="soan-b"><thead><tr>"#);
            for c in &dau {
                // Ô góc để trống không phải tiêu đề cột.
                if c.is_empty() {
                    s.push_str("<td></td>");
                } else {
                    let _ = write!(s, r#"<th scope="col">{c}</th>"#);
                }
            }
            s.push_str("</tr></thead><tbody>");
            for l in &dong[2..] {
                s.push_str("<tr>");
                for (i, c) in o(l).iter().enumerate() {
                    // Màn hẹp: mỗi ô mang tên cột của nó (CSS dùng data-c).
                    let _ = write!(
                        s,
                        r#"<td data-c="{}"><span>{c}</span></td>"#,
                        dau.get(i).map(|x| bo_the(x)).unwrap_or_default()
                    );
                }
                s.push_str("</tr>");
            }
            s.push_str("</tbody></table></div>");
        } else if dong.iter().all(|l| l.starts_with("- ")) {
            s.push_str("<ul>");
            for l in &dong {
                let _ = write!(s, "<li>{}</li>", md_dong(app, &l[2..]));
            }
            s.push_str("</ul>");
        } else if dong
            .iter()
            .enumerate()
            .all(|(i, l)| l.starts_with(&format!("{}. ", i + 1)))
        {
            s.push_str("<ol>");
            for l in &dong {
                let _ = write!(
                    s,
                    "<li>{}</li>",
                    md_dong(app, l.split_once(". ").map_or("", |x| x.1))
                );
            }
            s.push_str("</ol>");
        } else {
            let _ = write!(s, "<p>{}</p>", md_dong(app, &dong.join(" ")));
        }
    }
    s
}

/// Bỏ thẻ HTML, giữ chữ (đã thoát sẵn).
fn bo_the(s: &str) -> String {
    let mut trong = false;
    s.chars()
        .filter(|&c| match c {
            '<' => {
                trong = true;
                false
            }
            '>' if trong => {
                trong = false;
                false
            }
            _ => !trong,
        })
        .collect()
}

/// Một thẻ soạn sẵn. `mo` = trang liệt kê mọi thẻ: cả thẻ gập lại, đầu mục là tên thẻ, không lặp lại
/// chữ "Trả lời nhanh", và phần ví dụ mở sẵn bên trong.
fn soan_the(app: &App, t: &super::tra_loi::The, mo: bool) -> String {
    let phu = if t.duyet {
        format!("Đối chiếu ngày {}", esc(&t.kiem_ngay))
    } else {
        "Bản nháp, chưa duyệt".into()
    };
    let ten = esc(&t.tieu_de);
    let the = if mo { "details" } else { "section" };
    let mut s = format!(
        r#"<{the} class="kd{} soan" id="{}">{}<div class="kd-n">{}<p class="soan-ly">Phần này do AI tổng hợp. Hãy kiểm tra lại bằng các điều luật dẫn ở bên dưới trước khi dùng.</p><div class="soan-n" lang="vi">{}</div>"#,
        if mo { " kd-dai" } else { "" },
        esc(&t.id),
        if mo {
            dau_muc(DM_TL, &format!("<span data-ten>{ten}</span>"), &phu)
                .replacen("<header", "<summary", 1)
                .replacen("</header>", "</summary>", 1)
        } else {
            dau_muc(DM_TL, "Trả lời nhanh", &phu)
        },
        if mo {
            String::new()
        } else {
            format!("<h3 data-ten>{ten}</h3>")
        } + &super::tinh::nut_cho_the(app, &t.id),
        md(app, &t.than)
    );
    if !t.them.is_empty() {
        let _ = write!(
            s,
            r#"<details{}><summary>Xem ví dụ và trường hợp khác</summary><div class="soan-n" lang="vi">{}</div></details>"#,
            if mo { " open" } else { "" },
            md(app, &t.them)
        );
    }
    let _ = write!(
        s,
        r#"<p class="soan-ft">QLaw soạn từ các điều dẫn ở trên, đối chiếu ngày {}.</p></div></{the}>"#,
        esc(&t.kiem_ngay)
    );
    s
}

/// Thẻ trả lời soạn sẵn hợp câu hỏi (trống nếu không có).
fn soan_san(app: &App, q: &str) -> String {
    super::tra_loi::tim(&app.tra_loi, q, app.tra_loi_nhap)
        .map(|t| soan_the(app, t, false))
        .unwrap_or_default()
}

/// Trang liệt kê các thẻ trả lời soạn sẵn đang dùng.
pub fn tra_loi(app: &App) -> String {
    let nay = super::tra_loi::hom_nay();
    let ds: Vec<_> = app
        .tra_loi
        .iter()
        .filter(|t| t.hien(nay, app.tra_loi_nhap))
        .collect();
    let mut s = String::from("<h1>Trả lời nhanh</h1>");
    if ds.is_empty() {
        s.push_str(r#"<p class="lede">Chưa có câu trả lời soạn sẵn nào.</p>"#);
    } else {
        s.push_str(r#"<p class="lede">Công thức và bảng tổng hợp cho các câu hay hỏi, soạn từ văn bản trong kho và dẫn tới từng điều.</p><ul class="soan-ml">"#);
        // Xếp theo lĩnh vực của văn bản làm căn cứ chính, lĩnh vực nhiều thẻ đứng trước.
        let mut nhom: Vec<(&str, Vec<&super::tra_loi::The>)> = Vec::new();
        for t in &ds {
            let lv = t
                .can_cu
                .iter()
                .filter_map(|c| app.by_id.get(&c.id))
                .find_map(|&i| app.catalog[i].linh_vuc.first())
                .map_or("Lĩnh vực khác", String::as_str);
            match nhom.iter_mut().find(|n| n.0 == lv) {
                Some(n) => n.1.push(t),
                None => nhom.push((lv, vec![t])),
            }
        }
        nhom.sort_by_key(|n| std::cmp::Reverse(n.1.len()));
        for (k, (lv, ds)) in nhom.iter().enumerate() {
            let _ = write!(
                s,
                r##"<li><a href="#cd-{k}">{}</a> <span class="num">({})</span></li>"##,
                esc(lv),
                ds.len()
            );
        }
        s.push_str("</ul>");
        for (k, (lv, ds)) in nhom.iter().enumerate() {
            let _ = write!(s, r#"<h2 class="soan-cd" id="cd-{k}">{}</h2>"#, esc(lv));
            for t in ds {
                s.push_str(&soan_the(app, t, true));
            }
        }
    }
    layout(
        app,
        Page {
            title: "Trả lời nhanh",
            q: "",
            cur: "",
            hero: None,
            body: s,
            desc:
                "Công thức và bảng tổng hợp cho các câu hỏi pháp luật hay gặp, dẫn tới từng điều."
                    .into(),
            canon: (!app.tra_loi_nhap).then(|| "/tra-loi".into()),
        },
    )
}

/// Dòng báo cho người hỏi bằng tiếng Anh, tiếng Nhật, viết bằng tiếng của họ.
fn tieng_line(r: &super::search::Results) -> &'static str {
    use super::ngon_ngu::Tieng;
    match r.tieng {
        Some(Tieng::Anh) => {
            r#"<p class="tieng" lang="en">Your question was matched by meaning against Vietnamese legal texts. The articles below are in Vietnamese.</p>"#
        }
        Some(Tieng::Nhat) => {
            r#"<p class="tieng" lang="ja">ご質問の意味に近いベトナム法の条文を表示しています。条文はベトナム語です。</p>"#
        }
        None => "",
    }
}

/// Khối "AI chọn" có áp dụng cho lượt tìm này không: câu từ hai từ (hoặc bốn chữ Nhật), không tìm trong tên văn bản,
/// xếp theo độ khớp, không có ngoặc kép (người dùng muốn đúng cụm đã gõ).
pub fn ai_chon_ap_dung(q: &str, td: bool, sx: &str) -> bool {
    !td && sx.is_empty() && !q.contains('"') && super::ngon_ngu::du_dai(q)
}

/// Khung giữ chỗ của khối "AI chọn" (trang đầu): chiều cao cố định để khi kết quả AI về, phần
/// bên dưới không bị đẩy đi. Trình duyệt tắt JavaScript thì khung ẩn (`<noscript>`).
fn ai_chon_khung(
    app: &App,
    q: &str,
    f: Filt,
    xem: &str,
    page: usize,
    r: &super::search::Results,
) -> String {
    let Some(ky) = app.ai_chon.as_ref().map(|a| a.doc_ky()) else {
        return String::new();
    };
    if page > 0 || r.so_muc == 0 || !ai_chon_ap_dung(q, f.td, f.sx) {
        return String::new();
    }
    let url = tim_url(app, q, f, xem, 0).replacen("/tim?", "/tim/ai?", 1);
    // Câu này đã có kết quả nhớ sẵn: hiện luôn, trình duyệt khỏi hỏi lại.
    if let Some(kq) = &r.ai {
        return format!(
            r#"<section class="kd aichon aichon-san" data-ai="{url}" data-xong aria-label="AI chọn">{}</section>"#,
            ai_chon_khoi(app, q, kq)
        );
    }
    format!(
        r#"<section class="kd aichon" data-ai="{url}" aria-label="AI chọn" aria-busy="true">{}<div class="kd-n"><p class="aichon-k"><span class="aichon-cho" role="status">{}</span></p><ol class="aichon-buoc" aria-hidden="true"><li class="xong"><span>Đã lấy các điều gần câu hỏi</span></li><li class="dang"><span>Đọc kỹ từng điều</span></li><li><span>Chọn điều hợp nhất</span></li></ol>{ROBOT}<div class="aichon-sk" aria-hidden="true"><i></i><i></i></div></div></section><noscript><style>.aichon{{display:none}}</style></noscript>"#,
        dau_muc(DM_AI, "AI chọn", "Đang đọc"),
        ai_chon_dang_cho(0, ky)
    )
}

/// Câu trạng thái trong khung chờ; `truoc` = số câu hỏi phải xong trước câu này; `ky` = có
/// mô hình lớn (đọc nhiều điều hơn, lâu hơn).
pub fn ai_chon_dang_cho(truoc: usize, ky: bool) -> String {
    if truoc == 0 && ky {
        "AI đang đọc kỹ khoảng 30 điều để chọn điều hợp câu hỏi nhất, mất vài giây…".into()
    } else if truoc == 0 {
        "AI đang đọc các điều đầu để chọn điều hợp câu hỏi nhất…".into()
    } else {
        format!("Đang chờ tới lượt, phía trước còn {truoc} câu hỏi. Kết quả bên dưới đã đủ để đọc trước.")
    }
}

/// Nội dung khối "AI chọn" (mảnh HTML trả cho `/tim/ai`).
pub fn ai_chon_khoi(app: &App, q: &str, kq: &super::ai_chon::KetQua) -> String {
    use super::ai_chon::{Cach, Chac};
    if kq.chon.is_empty() {
        return format!(
            r#"{}<div class="kd-n"><p class="aichon-k"><span>AI chưa thấy điều nào hợp câu hỏi trong các kết quả đầu.</span></p></div>"#,
            dau_muc(DM_AI, "AI chọn", "")
        );
    }
    let mut s = String::new();
    let _ = write!(
        s,
        r#"{}<div class="kd-n"><p class="aichon-k"><span>AI đã đọc {} điều gần với câu hỏi trong <span class="num">{}</span> giây và chọn {} điều phù hợp nhất.{}</span></p><ol class="aichon-ds" data-diem="{:.2}">"#,
        dau_muc(
            DM_AI,
            "AI chọn",
            match kq.chac {
                Chac::Cao => "Khớp cao",
                Chac::Kem => "AI chưa chắc",
                Chac::Thuong => "",
            }
        ),
        kq.so_cham,
        format!("{:.1}", kq.ms as f32 / 1000.0).replace('.', ","),
        kq.chon.len(),
        if kq.cach == Cach::DuPhong {
            " Mô hình đọc kỹ đang bận nên lượt này dùng mô hình nhỏ hơn."
        } else {
            ""
        },
        kq.diem_cao
    );
    for c in &kq.chon {
        let h = &c.hit;
        let link = esc(&voi_hl(app, &h.id, &h.anchor, q));
        let cat = app.by_id.get(&h.id).map(|&i| &app.catalog[i]);
        let vb = cat
            .map(|c| {
                let mut t = loai_so(c);
                let g = ten_gon(c);
                if !g.is_empty() {
                    let _ = write!(t, ": {g}");
                }
                t
            })
            .unwrap_or_default();
        let _ = write!(
            s,
            r#"<li><h3><a href="{link}" data-ten>{}</a></h3><p class="aichon-vb num">{}<span data-ten>{}</span></p><p class="snip" lang="vi">{}</p></li>"#,
            esc(&h.heading),
            // Huy hiệu đứng trước tên: tên dài bị cắt thì tình trạng vẫn còn.
            cat.map(tt_nhan).unwrap_or_default(),
            esc(&vb),
            h.snippet_html
        );
    }
    let _ = write!(
        s,
        r#"</ol><p class="aichon-ft"><span>{}AI chỉ sắp xếp lại điều có sẵn trong kho, không tự viết câu trả lời. Cần đọc cả điều và đối chiếu hiệu lực.</span><button type="button" class="aichon-sai" data-q="{}">Kết quả này sai?</button></p></div>"#,
        if kq.chac == Chac::Kem {
            "Có thể kho chưa có điều trả lời câu hỏi này, nên xem thêm các kết quả bên dưới. "
        } else {
            ""
        },
        esc(q)
    );
    s
}

/// Thẻ "Điều khớp nhất": trích nguyên văn phần đầu của điều đứng đầu kết quả, cho câu hỏi. Không
/// hiện khi văn bản đã hết hiệu lực (đọc nhầm quy định cũ tệ hơn là không có thẻ).
fn dieu_dau_card(app: &App, q: &str, r: &super::search::Results) -> String {
    let Some(d) = &r.dieu_dau else {
        return String::new();
    };
    let Some(c) = app.by_id.get(&d.id).map(|&i| &app.catalog[i]) else {
        return String::new();
    };
    if c.tinh_trang == "het_hieu_luc" {
        return String::new();
    }
    let link = esc(&voi_hl(app, &d.id, &d.anchor, q));
    let mut ten = loai_so(c);
    let ty = ten_gon(c);
    if !ty.is_empty() {
        let _ = write!(ten, ": {ty}");
    }
    let mut s = format!(
        r#"<section class="kd ddau">{}<div class="kd-n"><h3><a href="{link}" data-ten>{}</a></h3><p class="ddau-vb num"><span data-ten>{}</span>{}</p><blockquote lang="vi">"#,
        dau_muc(
            DM_DIEU,
            if d.nghia {
                "Điều gần nghĩa nhất"
            } else {
                "Điều khớp nhất"
            },
            "Trích nguyên văn"
        ),
        esc(&d.heading),
        esc(&ten),
        tt_nhan(c)
    );
    for l in &d.dong {
        let _ = write!(s, "<p>{}</p>", esc(l));
    }
    let _ = write!(
        s,
        r#"</blockquote><p class="ddau-ft"><a href="{link}">{}</a><span>Trích nguyên văn. Máy chọn điều theo {} của câu hỏi, cần đọc cả điều và đối chiếu hiệu lực trước khi áp dụng.</span></p></div></section>"#,
        if d.con_nua {
            "Đọc tiếp cả điều"
        } else {
            "Mở điều này trong văn bản"
        },
        if d.nghia { "nghĩa" } else { "từ khóa" }
    );
    s
}

#[allow(clippy::too_many_arguments)]
pub fn results(
    app: &App,
    q: &str,
    loai: &str,
    nam: &str,
    xem: &str,
    page: usize,
    r: &super::search::Results,
    per: usize,
) -> String {
    let f = Filt {
        loai,
        nam,
        ..Filt::default()
    };
    results_ex(app, q, f, xem, page, r, per)
}

pub fn results_ex(
    app: &App,
    q: &str,
    f: Filt,
    xem: &str,
    page: usize,
    r: &super::search::Results,
    per: usize,
) -> String {
    let xem = match xem {
        x @ ("dieu" | "luat") => x,
        _ => "",
    };
    let mut s = String::new();
    let _ = write!(
        s,
        "<h1>Kết quả cho <span translate=\"no\">“{}”</span></h1>{}",
        esc(q),
        if r.total == 0 {
            String::new()
        } else {
            // Cách xem gom theo văn bản: các văn bản cùng họ gộp lại, nên số kết quả nhỏ hơn số văn bản.
            let gop = if r.bo_yeu > 0 {
                // Sắp theo ngày: chỉ xếp các mục khớp tốt, nói rõ để người dùng không tưởng mất kết quả.
                format!(
                    "; đang sắp theo ngày trong {} {} khớp nhất, {} mục khớp yếu hơn không hiện (chọn “Khớp nhất” để xem đủ)",
                    fmt_num(r.so_muc),
                    if xem == "dieu" { "điều" } else { "kết quả" },
                    fmt_num(r.bo_yeu)
                )
            } else if xem != "dieu" && r.so_muc < r.total {
                format!(
                    "; gộp văn bản cùng chủ đề còn {} kết quả",
                    fmt_num(r.so_muc)
                )
            } else {
                String::new()
            };
            if f.td {
                format!(
                    r#"<p class="lede num">{} văn bản có tên khớp{gop}.</p>"#,
                    fmt_num(r.total)
                )
            } else if r.gan_nghia == r.total {
                format!(
                    r#"<p class="lede num">Không văn bản nào chứa đủ các từ đã gõ. Dưới đây là {} văn bản có điều gần nghĩa câu hỏi{gop}.</p>"#,
                    fmt_num(r.total)
                )
            } else if r.gan_nghia > 0 {
                format!(
                    r#"<p class="lede num">{} văn bản, {} điều khớp; thêm {} văn bản gần nghĩa câu hỏi{gop}.</p>"#,
                    fmt_num(r.total - r.gan_nghia),
                    fmt_num(r.total_dieu),
                    fmt_num(r.gan_nghia)
                )
            } else {
                format!(
                    r#"<p class="lede num">{} văn bản, {} điều khớp{gop}.</p>"#,
                    fmt_num(r.total),
                    fmt_num(r.total_dieu)
                )
            }
        }
    );
    // Không có kết quả và không bật bộ lọc nào: không còn gì để lọc hay sắp xếp, bỏ cả hai khối.
    let trong = r.so_muc == 0
        && [f.loai, f.nam, f.lv, f.tt, f.cq]
            .iter()
            .all(|v| v.is_empty());
    if trong {
        s.push_str(r#"<div class="srch trong">"#);
    } else {
        s.push_str(r#"<div class="srch">"#);
        s.push_str(&facets(app, q, f, xem, r));
    }
    s.push_str(r#"<div class="srr">"#);
    // Màn hẹp: cột lọc nằm sau kết quả, nút này nhảy tới đó (không cần JavaScript).
    let bat = [f.loai, f.nam, f.lv, f.tt, f.cq]
        .iter()
        .filter(|v| !v.is_empty())
        .count();
    let nut_loc = format!(
        r##"<a class="tolo" href="#loc">{ICON_LOC}Bộ lọc{}</a>"##,
        if bat > 0 {
            format!(r#" <b class="num">{bat} đang bật</b>"#)
        } else {
            String::new()
        }
    );
    // Thứ tự trên trang: dòng cách tìm, trả lời nhanh, AI chọn, điều gần nghĩa, kết quả.
    if let Some(d) = r.so_do.as_ref().filter(|_| page == 0) {
        s.push_str(&mo_van_ban(app, d));
    }
    s.push_str(&cach_tim_line(app, q, f, xem, r));
    s.push_str(tieng_line(r));
    if page == 0 && !f.td && f.sx.is_empty() {
        let cau = r.them_dau.as_deref().unwrap_or(q);
        s.push_str(&super::luong_vung::the_tim(app, cau, today_vn()));
        s.push_str(&super::tinh::dai_tim(app, cau));
        let the = soan_san(app, cau);
        s.push_str(&the);
        s.push_str(&super::giao_thong::the_tim(
            app,
            cau,
            !the.is_empty(),
            today_vn(),
        ));
    }
    if page == 0 && !f.td && f.sx.is_empty() {
        s.push_str(&super::bien_bao::the_tim(
            app,
            r.them_dau.as_deref().unwrap_or(q),
        ));
        s.push_str(&super::y_dinh::hang(
            app,
            r.them_dau.as_deref().unwrap_or(q),
        ));
    }
    s.push_str(&ai_chon_khung(app, q, f, xem, page, r));
    s.push_str(&dieu_dau_card(app, q, r));
    if let Some(d) = &r.so_do {
        s.push_str(&so_do(app, d, true));
    }
    // Khung "Kết quả" ôm cả nút lọc, cách xem và phân trang.
    if r.so_muc > 0 {
        let don_vi = if xem == "dieu" {
            "điều khớp"
        } else {
            "kết quả"
        };
        let _ = write!(
            s,
            r#"<section class="kd kq">{}<div class="kd-n">"#,
            dau_muc(
                DM_KQ,
                "Danh sách kết quả",
                &if r.so_muc > 200 {
                    // Ô "thu hẹp bằng bộ lọc" ngay dưới đã ghi số này.
                    String::new()
                } else {
                    format!("{} {don_vi}", fmt_num(r.so_muc))
                }
            )
        );
    }
    if r.so_muc > 200 {
        let mut cach = vec![r##"thu hẹp bằng <a href="#loc">bộ lọc</a>"##.to_string()];
        // Nhiều từ mà chưa có ngoặc kép: gợi ý tìm đúng cụm (khớp liền nhau, ít kết quả lạc hơn).
        let cum = q.trim();
        if cum.split_whitespace().count() > 1 && !cum.contains('"') && r.mo_rong.is_empty() {
            cach.push(format!(
                r#"<a href="{}">tìm đúng cụm <span translate="no">“{}”</span></a>"#,
                tim_url(app, &format!("\"{cum}\""), f, xem, 0),
                esc(cum)
            ));
        }
        if xem == "dieu" {
            cach.push(format!(
                r#"<a href="{}">xem gom theo văn bản</a>"#,
                tim_url(app, q, f, "", 0)
            ));
        }
        let cach = match cach.len() {
            1 => cach[0].clone(),
            n => format!("{}, hoặc {}", cach[..n - 1].join(", "), cach[n - 1]),
        };
        let mut cach_hoa = cach.clone();
        cach_hoa.replace_range(..1, "T");
        let _ = write!(
            s,
            r#"<p class="many"><b class="num">{}</b><span>{}. {cach_hoa}.</span></p>"#,
            fmt_num(r.so_muc),
            if xem == "dieu" {
                "điều khớp"
            } else {
                "kết quả"
            }
        );
    }
    let pill = |v: &str, label: &str| {
        format!(
            r#"<a class="pill" href="{}"{}>{label}</a>"#,
            tim_url(app, q, f, v, 0),
            if v == xem {
                r#" aria-current="true""#
            } else {
                ""
            }
        )
    };
    if !trong {
        // Màn hẹp: nút lọc và nút mở "Cách xem, sắp xếp" chung một hàng (app.js thu phần này lại).
        let _ = write!(
            s,
            r#"<div class="hxem">{nut_loc}<details class="cxem"{} open><summary>Cách xem, sắp xếp</summary><nav class="views" aria-label="Cách xem kết quả">{}{}{}</nav>"#,
            if xem.is_empty() && f.sx.is_empty() && !f.td {
                ""
            } else {
                " data-mo"
            },
            pill("", "Gom theo văn bản"),
            pill("dieu", "Từng điều"),
            pill("luat", "Ưu tiên luật trước")
        );
        // Hàng thứ hai: thứ tự và phạm vi tìm. Liên kết thường, không cần JavaScript.
        let chon = |g: Filt, on: bool, label: &str| {
            format!(
                r#"<a class="pill" href="{}"{}>{label}</a>"#,
                tim_url(app, q, g, xem, 0),
                if on { r#" aria-current="true""# } else { "" }
            )
        };
        let _ = write!(
            s,
            r#"<nav class="views sxep" aria-label="Thứ tự và phạm vi tìm"><span>Sắp theo</span>{}{}{}<span>Tìm trong</span>{}{}</nav></details></div>"#,
            chon(Filt { sx: "", ..f }, f.sx.is_empty(), "Khớp nhất"),
            chon(Filt { sx: "moi", ..f }, f.sx == "moi", "Mới nhất"),
            chon(Filt { sx: "cu", ..f }, f.sx == "cu", "Cũ nhất"),
            chon(Filt { td: false, ..f }, !f.td, "Toàn văn"),
            chon(Filt { td: true, ..f }, f.td, "Tên văn bản"),
        );
    }
    if r.so_muc == 0 {
        s.push_str(&khong_co(app, q, f, xem));
    } else {
        if xem == "dieu" {
            s.push_str(r#"<ol class="res">"#);
            for h in &r.hits {
                s.push_str(&hit_li(app, h, q, false));
            }
            s.push_str("</ol>");
        } else {
            s.push_str(&grouped(app, q, &r.nhom));
        }
        let pp: Vec<(&str, &str)> = [
            ("q", q),
            ("loai", f.loai),
            ("nam", f.nam),
            ("lv", f.lv),
            ("tt", f.tt),
            ("cq", f.cq),
            ("sx", f.sx),
            ("td", if f.td { "1" } else { "" }),
            ("xem", xem),
            ("dung", if f.dung { "1" } else { "" }),
        ]
        .into_iter()
        .filter(|(k, v)| *k == "q" || !v.is_empty())
        .collect();
        s.push_str(&pager(app, "tim", &pp, page, r.so_muc.min(1000), per));
        s.push_str("</div></section>");
    }
    // Nhóm chỉ đạo điều hành nằm ngoài kho văn bản quy phạm: chỉ báo số văn bản có tên khớp.
    if page == 0 && !q.contains('"') {
        let n = app.loc_dieu_hanh(q, "", "").len();
        if n > 0 {
            let _ = write!(
                s,
                r#"<p class="dhl num">Ngoài văn bản quy phạm, nhóm chỉ đạo điều hành (công điện, thông báo, quyết định cá biệt) có <a href="{}/dieu-hanh?q={}">{} văn bản có số hiệu hoặc trích yếu khớp</a>.</p>"#,
                app.base,
                qs(q),
                fmt_num(n)
            );
        }
    }
    s.push_str("</div></div>");
    layout(
        app,
        Page {
            title: &format!("Tìm: {q}"),
            q,
            cur: "tim",
            hero: None,
            body: s,
            desc: format!("Kết quả tìm “{q}” trong kho văn bản pháp luật Việt Nam."),
            canon: None,
        },
    )
}

/// Dòng nội dung trong một điều: khoản ("2. ..."), điểm ("a) ..."), gạch đầu dòng, hay đoạn thường.
#[derive(Debug, PartialEq, Eq)]
pub enum Dong<'a> {
    Khoan(&'a str, &'a str),
    Diem(&'a str, &'a str),
    Gach,
    Thuong,
}

/// Nhận dạng dòng theo cách viết văn bản quy phạm (Nghị định 30/2020/NĐ-CP): khoản đánh số
/// Ả Rập kèm dấu chấm, điểm là chữ cái thường kèm ngoặc đơn. Trả (số/chữ, phần còn lại).
pub fn dong_loai(line: &str) -> Dong<'_> {
    let t = line.trim_start();
    let so: usize = t.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=3).contains(&so) {
        let rest = &t[so..];
        if let Some(r) = rest.strip_prefix(". ") {
            if !r.trim().is_empty() {
                return Dong::Khoan(&t[..so], r);
            }
        }
    }
    let mut it = t.char_indices();
    if let (Some((_, c)), Some((i, ')'))) = (it.next(), it.next()) {
        if (c.is_ascii_lowercase() || c == 'đ') && t[i + 1..].starts_with(' ') {
            return Dong::Diem(&t[..i], t[i + 1..].trim_start());
        }
    }
    if ["- ", "– ", "+ ", "• "].iter().any(|p| t.starts_with(p)) {
        return Dong::Gach;
    }
    Dong::Thuong
}

/// Trạng thái khi dựng nội dung một văn bản: điều, khoản đang mở và các neo có trong trang.
struct Ngu<'a> {
    app: &'a App,
    id: &'a str,
    /// Neo của điều đang dựng (rỗng ngoài điều).
    art: String,
    trong_khoan: bool,
    trong_diem: bool,
    neo: std::collections::HashSet<String>,
}

fn re_so_hieu() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"\b\d{1,4}/\d{4}/[A-ZĐÐ][A-ZĐÐ0-9\-]*[A-ZĐÐ0-9]").unwrap())
}

fn re_dieu() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| {
        regex::Regex::new(r"(?:điểm ([a-zđ]) )?(?:khoản (\d{1,3}) )?Điều (\d{1,4}[a-zđ]?\b|này)")
            .unwrap()
    })
}

const LOAI_VB: [&str; 11] = [
    "Luật",
    "Bộ luật",
    "Hiến pháp",
    "Pháp lệnh",
    "Nghị định",
    "Nghị quyết",
    "Thông tư",
    "Quyết định",
    "Chỉ thị",
    "Lệnh",
    "Văn bản",
];

impl Ngu<'_> {
    /// Neo cụ thể nhất có trong trang: điểm, rồi khoản, rồi điều.
    fn neo_toi(&self, dieu: &str, khoan: Option<&str>, diem: Option<&str>) -> Option<String> {
        let a = super::search::anchor_of(dieu);
        let mut cands = Vec::new();
        match (khoan, diem) {
            (Some(k), Some(x)) => cands.push(format!("{a}-k{k}-{x}")),
            (None, Some(x)) => cands.push(format!("{a}-{x}")),
            _ => {}
        }
        if let Some(k) = khoan {
            cands.push(format!("{a}-k{k}"));
        }
        cands.push(a);
        cands.into_iter().find(|c| self.neo.contains(c))
    }

    /// Nối liên kết vào đoạn đã thoát ký tự: số hiệu văn bản có trong kho, và "khoản 2 Điều 5",
    /// "Điều này" trỏ trong cùng văn bản. "Điều 5 của Luật X" (văn bản khác) giữ nguyên.
    fn lien_ket(&self, t: &str) -> String {
        let mut out = String::with_capacity(t.len() + 32);
        let mut last = 0;
        for m in re_so_hieu().find_iter(t) {
            let Some(id) = self.app.so_map.get(&crate::thieu::norm(m.as_str())) else {
                continue;
            };
            if id == self.id {
                continue;
            }
            out.push_str(&t[last..m.start()]);
            let _ = write!(
                out,
                r#"<a class="xr" href="{}/van-ban/{}">{}</a>"#,
                self.app.base,
                id,
                m.as_str()
            );
            last = m.end();
        }
        out.push_str(&t[last..]);
        let t = out;
        let mut out = String::with_capacity(t.len() + 32);
        let mut last = 0;
        for c in re_dieu().captures_iter(&t) {
            let m = c.get(0).unwrap();
            let rest = &t[m.end()..];
            let sau = rest.strip_prefix(" của ").unwrap_or(rest).trim_start();
            let khac = rest.starts_with(" của ")
                || LOAI_VB
                    .iter()
                    .any(|l| sau.starts_with(l) && !sau[l.len()..].starts_with(" này"));
            let noi_bo = LOAI_VB
                .iter()
                .any(|l| sau.starts_with(l) && sau[l.len()..].starts_with(" này"));
            if khac && !noi_bo {
                continue;
            }
            let dieu = &c[3];
            let dieu = if dieu == "này" {
                match self.art.strip_prefix("dieu-") {
                    Some(d) => d.to_string(),
                    None => continue,
                }
            } else {
                dieu.to_string()
            };
            let Some(neo) = self.neo_toi(
                &dieu,
                c.get(2).map(|x| x.as_str()),
                c.get(1).map(|x| x.as_str()),
            ) else {
                continue;
            };
            if neo == self.art && c.get(2).is_none() {
                // "Điều này" trỏ về chính điều đang đọc: không cần liên kết.
                continue;
            }
            out.push_str(&t[last..m.start()]);
            let _ = write!(out, r##"<a class="xr" href="#{neo}">{}</a>"##, m.as_str());
            last = m.end();
        }
        out.push_str(&t[last..]);
        out
    }

    /// Một dòng nội dung ngoài bảng; trong điều thì tách khoản, điểm, gạch đầu dòng. `ma` là mã neo
    /// của dòng, lấy từ `neo_dong`.
    fn dong(&mut self, s: &mut String, line: &str, ma: Option<&str>) {
        if self.art.is_empty() {
            let _ = write!(s, "<p>{}</p>", self.lien_ket(&esc(line)));
            return;
        }
        match dong_loai(line) {
            Dong::Khoan(k, rest) => {
                let id = ma.unwrap_or_default();
                let _ = write!(
                    s,
                    r##"<p class="k" id="{id}"><a class="kn" href="#{id}" title="Liên kết tới khoản {k}">{k}.</a> {}</p>"##,
                    self.lien_ket(&esc(rest))
                );
                self.trong_khoan = true;
                self.trong_diem = false;
            }
            Dong::Diem(x, rest) => {
                let id = ma.unwrap_or_default();
                let _ = write!(
                    s,
                    r##"<p class="d" id="{id}"><a class="kn" href="#{id}" title="Liên kết tới điểm {x}">{x})</a> {}</p>"##,
                    self.lien_ket(&esc(rest))
                );
                self.trong_diem = true;
            }
            Dong::Gach => {
                let _ = write!(
                    s,
                    r#"<p class="g{}">{}</p>"#,
                    if self.trong_diem {
                        " gd"
                    } else if self.trong_khoan {
                        " gk"
                    } else {
                        ""
                    },
                    self.lien_ket(&esc(line.trim_start()))
                );
            }
            Dong::Thuong => {
                let _ = write!(s, "<p>{}</p>", self.lien_ket(&esc(line)));
            }
        }
    }
}

/// Dòng viết hoa toàn bộ, đủ ngắn để là tên cơ quan, loại văn bản, chức danh.
fn viet_hoa(l: &str) -> bool {
    l.chars().filter(|c| c.is_alphabetic()).count() >= 3
        && !l.chars().any(char::is_lowercase)
        && !l.starts_with(|c: char| c.is_ascii_digit())
        && l.chars().count() <= 160
}

/// Dòng chỉ gồm nét kẻ ("_______", "-----", "****") ở bản gốc.
fn net_ke(l: &str) -> bool {
    l.chars().count() >= 3 && l.chars().all(|c| "_-*–— ".contains(c))
}

/// Class trình bày cho từng dòng của phần mở đầu và phần ký: tên văn bản ở giữa, các dòng căn cứ sát
/// nhau, chữ ký về nửa phải như bản giấy. Chữ giữ nguyên; dòng không rõ vai trò thì không có class.
fn trinh_bay(kind: Kind, dong: &[String]) -> Vec<&'static str> {
    let la_bang = |l: &str| super::bang::o_dong(l).is_some();
    let can_cu = |l: &str| {
        l.trim_start_matches(['-', '–', ' '])
            .to_lowercase()
            .starts_with("căn cứ ")
    };
    let mut out = vec![""; dong.len()];
    match kind {
        Kind::MoDau => {
            let cc = dong.iter().position(|l| can_cu(l));
            // Dòng tên nằm giữa chữ "NGHỊ ĐỊNH" và dòng căn cứ đầu tiên; dài hoặc quá xa thì là nội dung.
            let mut ten = false;
            for (i, l) in dong.iter().enumerate() {
                if la_bang(l) {
                    ten = false;
                } else if can_cu(l) {
                    out[i] = "vb-cc";
                } else if viet_hoa(l) {
                    out[i] = "vb-ten";
                    ten = cc.is_some_and(|c| c > i && c - i <= 8);
                } else if ten && cc.is_some_and(|c| i < c) && l.chars().count() <= 220 {
                    out[i] = "vb-vv";
                } else {
                    ten = false;
                }
            }
        }
        Kind::Cuoi => {
            let mut ky = false;
            for (i, l) in dong.iter().enumerate() {
                let ten_nguoi = ky
                    && l.chars().count() <= 40
                    && !l.ends_with([':', ';', '.'])
                    && !l.starts_with('-');
                ky = !la_bang(l) && (viet_hoa(l) || ten_nguoi);
                if ky {
                    out[i] = "vb-ky";
                }
            }
        }
        _ => {}
    }
    out
}

/// Bảng hai cột ở đầu và cuối văn bản (cơ quan và quốc hiệu, nơi nhận và người ký) chỉ để dàn trang.
/// Bản trích gộp các dòng trong ô, nên ngắt lại ở chỗ chắc chắn là hết dòng.
fn bang_dan_trang(b: &[Vec<&str>], id: &str) -> String {
    static R: std::sync::OnceLock<[regex::Regex; 4]> = std::sync::OnceLock::new();
    let [ke, hoa, truoc, gach] = R.get_or_init(|| {
        [
            r"\s*(?:[_*]{3,}|-{4,})\s*",
            r"(\p{Lu}{2,}) (\p{Lu}\p{Ll}|\()",
            r"([^\s>]) (KT\. |PHÓ |TL\. |Độc lập|Hà Nội, ngày|Số ?:)",
            r"([;:,.]) ?(- ?\p{Lu})",
        ]
        .map(|r| regex::Regex::new(r).expect("regex cố định"))
    });
    let mut s = format!(r#"<table id="{id}" class="vb-dt" role="presentation">"#);
    let trong = |c: &str| c.is_empty() || net_ke(c);
    // Cột đệm ở giữa không có chữ thì bỏ; cột đầu giữ lại để chữ ký vẫn nằm bên phải.
    let cot = b.iter().map(Vec::len).max().unwrap_or(0);
    let co_chu: Vec<bool> = (0..cot)
        .map(|k| k == 0 || b.iter().any(|v| v.get(k).is_some_and(|c| !trong(c))))
        .collect();
    for v in b.iter().filter(|v| !v.iter().all(|c| trong(c))) {
        s.push_str("<tr>");
        for (_, c) in v.iter().enumerate().filter(|(k, _)| co_chu[*k]) {
            let c = esc(c);
            let c = ke.replace_all(&c, "<br>");
            let c = hoa.replace_all(&c, "$1<br>$2");
            let c = truoc.replace_all(&c, "$1<br>$2");
            let c = gach.replace_all(&c, "$1<br>$2");
            let c = c.trim_start_matches("<br>").trim_end_matches("<br>");
            let nn = if c.to_lowercase().starts_with("nơi nhận") {
                r#" class="vb-nn""#
            } else {
                ""
            };
            let _ = write!(s, "<td{nn}>{c}</td>");
        }
        s.push_str("</tr>");
    }
    s.push_str("</table>");
    s
}

/// Dòng nào nằm trong đoạn trích “...” của điều sửa đổi luật khác. Dấu mở không có dấu đóng (hay gặp ở
/// bản scan) thì không tính, để phần sau của điều không bị coi nhầm là đoạn trích.
fn trong_trich(dong: &[String]) -> Vec<bool> {
    let mut out = vec![false; dong.len()];
    let mut mo: Option<usize> = None;
    for (i, l) in dong.iter().enumerate() {
        for c in l.chars() {
            match c {
                '“' if mo.is_none() => mo = Some(i),
                '”' => {
                    if let Some(tu) = mo.take() {
                        // Dòng có dấu mở vẫn là của điều; các dòng sau nó mới nằm trong đoạn trích.
                        out[tu + 1..=i.max(tu)].fill(true);
                    }
                }
                _ => {}
            }
        }
    }
    out
}

/// Mã neo của từng dòng khoản, điểm trong điều `a`, mỗi mã một lần. Khoản, điểm của chính điều được
/// giữ mã gọn (`dieu-5-k2-a`); dòng trong đoạn trích mà trùng thì thêm số thứ tự (`dieu-5-k2-a-2`).
fn neo_dong(a: &str, dong: &[String]) -> Vec<Option<String>> {
    let trich = trong_trich(dong);
    let mut out = vec![None; dong.len()];
    let mut da = std::collections::HashSet::new();
    for luot_trich in [false, true] {
        let mut khoan: Option<&str> = None;
        for (i, l) in dong.iter().enumerate() {
            if trich[i] && !luot_trich {
                continue;
            }
            let goc = match dong_loai(l) {
                Dong::Khoan(k, _) => {
                    khoan = Some(k);
                    format!("{a}-k{k}")
                }
                Dong::Diem(x, _) => match khoan {
                    Some(k) => format!("{a}-k{k}-{x}"),
                    None => format!("{a}-{x}"),
                },
                _ => continue,
            };
            if trich[i] != luot_trich {
                continue;
            }
            let mut ma = goc.clone();
            let mut lan = 2;
            while !da.insert(ma.clone()) {
                ma = format!("{goc}-{lan}");
                lan += 1;
            }
            out[i] = Some(ma);
        }
    }
    out
}

/// Mọi neo điều, khoản, điểm của văn bản (để chỉ nối liên kết tới chỗ có thật).
fn neo_van_ban(d: &VanBan) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    for n in d.cau_truc.iter().filter(|n| n.kind == Kind::Dieu) {
        let a = super::search::anchor_of(&n.so);
        out.extend(neo_dong(&a, &n.noi_dung).into_iter().flatten());
        out.insert(a);
    }
    out
}

/// Thẻ "Đọc nhanh": lối tắt tới các điều người đọc thường tìm trước (phạm vi, đối tượng, giải thích
/// từ ngữ, hiệu lực, chuyển tiếp), nhận theo tên điều. Không có điều nào như vậy thì không hiện.
fn doc_nhanh(d: &VanBan) -> String {
    const NHOM: [(&str, &[&str]); 5] = [
        ("Phạm vi điều chỉnh", &["phạm vi điều chỉnh"]),
        ("Đối tượng áp dụng", &["đối tượng áp dụng"]),
        ("Giải thích từ ngữ", &["giải thích từ ngữ"]),
        ("Hiệu lực thi hành", &["hiệu lực thi hành", "hiệu lực"]),
        ("Chuyển tiếp", &["chuyển tiếp"]),
    ];
    let mut out = Vec::new();
    for (nhan, kws) in NHOM {
        let hit = d.cau_truc.iter().find(|n| {
            n.kind == Kind::Dieu && {
                let t = n.tieu_de.to_lowercase();
                kws.iter().any(|k| t.contains(k))
            }
        });
        if let Some(n) = hit {
            let a = super::search::anchor_of(&n.so);
            if !out.iter().any(|(x, _, _): &(String, &str, String)| *x == a) {
                out.push((a, nhan, n.so.clone()));
            }
        }
    }
    if out.is_empty() {
        return String::new();
    }
    let mut s = String::from(r#"<nav class="dnhanh" aria-label="Đọc nhanh"><b>Đọc nhanh</b>"#);
    for (a, nhan, so) in out {
        let _ = write!(
            s,
            r##"<a href="#{}">{}<small class="num">Điều {}</small></a>"##,
            esc(&a),
            nhan,
            esc(&so)
        );
    }
    s.push_str("</nav>");
    s
}

/// Ô "Tìm trong văn bản này" (chỉ hiện khi có JavaScript): lọc mục lục và nhảy giữa các điều khớp.
fn tim_trong(d: &VanBan) -> String {
    if d.so_dieu < 5 {
        return String::new();
    }
    String::from(
        r#"<div class="tvb lg" role="search" aria-label="Tìm trong văn bản này" hidden><span class="lg__lens" aria-hidden="true"></span><label for="tvbQ">Tìm trong văn bản này</label><div class="tvb-r"><input id="tvbQ" type="search" autocomplete="off" placeholder="Gõ từ cần tìm, phím / để mở nhanh" aria-describedby="tvbN"><button type="button" id="tvbP" aria-label="Điều khớp trước">↑</button><button type="button" id="tvbX" aria-label="Điều khớp sau">↓</button></div><p id="tvbN" class="num" aria-live="polite"></p></div>"#,
    )
}

/// Thứ tự và nhãn ngắn của các loại quan hệ.
const KIND_ORDER: [(&str, &str); 4] = [
    ("thay_the", "Thay thế"),
    ("sua_doi", "Sửa đổi"),
    ("bai_bo_mot_phan", "Bãi bỏ"),
    ("huong_dan", "Hướng dẫn"),
];

/// Một danh sách quan hệ một chiều, gom theo loại; quá 12 mục thì phần còn lại nằm trong "Xem thêm".
fn rel_list(app: &App, list: &[crate::quan_he::QuanHe], ve: bool) -> String {
    const CAP: usize = 12;
    let mut flat: Vec<(&str, &crate::quan_he::QuanHe)> = Vec::new();
    let mut keys: Vec<&str> = KIND_ORDER.iter().map(|x| x.0).collect();
    for q in list {
        if !keys.contains(&q.loai.as_str()) {
            keys.push(&q.loai);
        }
    }
    for k in &keys {
        flat.extend(list.iter().filter(|q| q.loai == *k).map(|q| (*k, q)));
    }
    let render = |part: &[(&str, &crate::quan_he::QuanHe)]| {
        let mut o = String::new();
        let mut cur = "";
        for (k, q) in part {
            if *k != cur {
                if !cur.is_empty() {
                    o.push_str("</ul>");
                }
                let nh = crate::quan_he::nhan(k);
                let _ = write!(o, r#"<h4>{}</h4><ul>"#, if ve { nh.1 } else { nh.0 });
                cur = k;
            }
            let so = if q.so_ky_hieu.is_empty() {
                "chưa rõ số hiệu"
            } else {
                q.so_ky_hieu.as_str()
            };
            match q.id.as_deref().filter(|i| app.ids.contains(*i)) {
                Some(id) => {
                    let _ = write!(
                        o,
                        r#"<li><a class="num" href="{}/van-ban/{}">{}</a></li>"#,
                        app.base,
                        esc(id),
                        esc(so)
                    );
                }
                None => {
                    let _ = write!(o, r#"<li><span class="num">{}</span></li>"#, esc(so));
                }
            }
        }
        if !cur.is_empty() {
            o.push_str("</ul>");
        }
        o
    };
    let (head, rest) = flat.split_at(flat.len().min(CAP));
    let mut s = render(head);
    if !rest.is_empty() {
        let _ = write!(
            s,
            r#"<details class="more"><summary>Xem thêm {} văn bản</summary>{}</details>"#,
            rest.len(),
            render(rest)
        );
    }
    s
}

/// Số quan hệ ít nhất để vẽ sơ đồ; ít hơn thì danh sách ở cột bên đã đủ.
const SO_DO_IT_NHAT: usize = 2;

/// Sơ đồ quan hệ của một văn bản: văn bản có trước ở bên trái, văn bản đang xem ở giữa, văn bản ra
/// sau tác động tới nó ở bên phải; màn hẹp thì xếp dọc. Vẽ bằng danh sách HTML và đường kẻ CSS nên
/// chữ tự xuống dòng, bấm được, máy đọc màn hình đọc được và không cần JavaScript. `trang_tim`:
/// sơ đồ nằm ở trang tìm (có tên văn bản, dẫn sang trang văn bản). Rỗng khi có quá ít quan hệ.
pub fn so_do(app: &App, d: &VanBan, trang_tim: bool) -> String {
    // Mỗi loại quan hệ hiện tối đa chừng này văn bản.
    let cap = if trang_tim { 3 } else { 6 };
    // Trang tìm có h2 ở tên khối; trang văn bản thì nhóm quan hệ nằm ngay dưới h1.
    let h = if trang_tim { "h3" } else { "h2" };
    let tong = d.quan_he.len() + d.bi_tac_dong.len();
    if tong < SO_DO_IT_NHAT {
        return String::new();
    }
    let url = format!("{}/van-ban/{}", app.base, esc(&d.id));
    let het_ds = format!("{}#lien-quan", if trang_tim { url.as_str() } else { "" });
    let o_vb = |q: &crate::quan_he::QuanHe| {
        let cat =
            q.id.as_deref()
                .and_then(|id| app.by_id.get(id))
                .map(|&i| &app.catalog[i]);
        match cat {
            Some(c) => format!(
                r#"<li><a href="{}/van-ban/{}"{}><b class="num">{}</b><span data-ten>{}</span>{}</a></li>"#,
                app.base,
                esc(&c.id),
                if c.tinh_trang == "het_hieu_luc" {
                    r#" class="het""#
                } else {
                    ""
                },
                esc(&loai_so(c)),
                esc(&ten_gon(c)),
                match c.tinh_trang.as_str() {
                    "het_hieu_luc" => "<i>Hết hiệu lực</i>",
                    "chua_co_hieu_luc" => "<i>Chưa có hiệu lực</i>",
                    _ => "",
                },
            ),
            None => format!(
                r#"<li><p><b class="num">{}</b><span>Chưa có trong kho</span></p></li>"#,
                esc(if q.so_ky_hieu.is_empty() {
                    "Chưa rõ số hiệu"
                } else {
                    &q.so_ky_hieu
                })
            ),
        }
    };
    let cot = |ds: &[crate::quan_he::QuanHe], ve: bool| {
        let mut loai: Vec<&str> = KIND_ORDER.iter().map(|x| x.0).collect();
        for q in ds {
            if !loai.contains(&q.loai.as_str()) {
                loai.push(&q.loai);
            }
        }
        let mut o = String::new();
        for l in loai {
            let nhom: Vec<_> = ds.iter().filter(|q| q.loai == l).collect();
            if nhom.is_empty() {
                continue;
            }
            let nh = crate::quan_he::nhan(l);
            let _ = write!(
                o,
                r#"<div class="sodo-n"><{h}>{} <span class="num">({})</span></{h}><ul>"#,
                if ve { nh.1 } else { nh.0 },
                nhom.len()
            );
            nhom.iter().take(cap).for_each(|q| o.push_str(&o_vb(q)));
            if nhom.len() > cap {
                let _ = write!(
                    o,
                    r#"<li class="them"><a href="{het_ds}">và {} văn bản khác</a></li>"#,
                    nhom.len() - cap
                );
            }
            o.push_str("</ul></div>");
        }
        o
    };
    let (truoc, sau) = (cot(&d.quan_he, false), cot(&d.bi_tac_dong, true));
    let ten = [d.loai.as_str(), d.so_ky_hieu.as_str()]
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    // Trang văn bản: thu gọn, để không đẩy nội dung văn bản xuống.
    let mut s = if trang_tim {
        format!(
            r#"<details class="sodo sodo-tim"><summary><h2>Sơ đồ quan hệ: {}</h2></summary>"#,
            esc(&ten)
        )
    } else {
        format!(
            r#"<details class="sodo"><summary>Sơ đồ quan hệ <span class="num">({tong} văn bản)</span></summary>"#
        )
    };
    s.push_str(r#"<div class="sodo-l">"#);
    if !truoc.is_empty() {
        let _ = write!(s, r#"<div class="sodo-c truoc">{truoc}</div>"#);
    }
    let giua = format!(
        r#"<b class="num">{}</b><span data-ten>{}</span>"#,
        esc(&ten),
        esc(d.trich_yeu.trim().trim_end_matches('.'))
    );
    let _ = if trang_tim {
        write!(s, r#"<p class="sodo-g"><a href="{url}">{giua}</a></p>"#)
    } else {
        write!(s, r#"<p class="sodo-g"><span>{giua}</span></p>"#)
    };
    if !sau.is_empty() {
        let _ = write!(s, r#"<div class="sodo-c sau">{sau}</div>"#);
    }
    let _ = write!(s, r#"</div><p class="fnote">{LV_NOTE}</p></details>"#);
    s
}

/// Lối mở thẳng văn bản khi câu tìm trùng tên hoặc số hiệu của nó.
fn mo_van_ban(app: &App, d: &VanBan) -> String {
    let Some(&i) = app.by_id.get(&d.id) else {
        return String::new();
    };
    let c = &app.catalog[i];
    format!(
        r#"<a class="mo-vb" href="{}/van-ban/{}">{ICON_VB}<span><b data-ten>{}</b><small class="num">{}</small></span>{}<i>Mở văn bản</i></a>"#,
        app.base,
        esc(&d.id),
        esc(&hoa_dau(d.trich_yeu.trim().trim_end_matches('.'))),
        esc(&loai_so(c)),
        tt_nhan(c)
    )
}

/// Khối "Văn bản liên quan" ở cột bên; rỗng khi văn bản không có quan hệ nào.
fn rel_block(app: &App, d: &VanBan) -> String {
    if d.quan_he.is_empty() && d.bi_tac_dong.is_empty() {
        return String::new();
    }
    let mut s = format!(
        r#"<section class="box rel" id="lien-quan"><h2>{ICON_VB}Văn bản liên quan</h2><p class="fnote">{LV_NOTE}</p>"#
    );
    if !d.quan_he.is_empty() {
        let _ = write!(
            s,
            r#"<h3>Văn bản này tác động tới</h3>{}"#,
            rel_list(app, &d.quan_he, false)
        );
    }
    if !d.bi_tac_dong.is_empty() {
        let _ = write!(
            s,
            r#"<h3>Bị tác động bởi</h3>{}"#,
            rel_list(app, &d.bi_tac_dong, true)
        );
    }
    s.push_str("</section>");
    s
}

pub fn van_ban(app: &App, d: &VanBan) -> String {
    van_ban_nn(app, d, super::da_ngu::Nn::Vi)
}

/// Trang văn bản; ở bản tiếng Anh, tiếng Nhật thì các điều đã dịch có bản dịch cạnh nguyên văn.
pub fn van_ban_nn(app: &App, d: &VanBan, nn: super::da_ngu::Nn) -> String {
    let ban_dich = super::ban_dich::Dang::moi(app, d, nn);
    // Điều ước không có số hiệu, cơ quan ban hành: gọi bằng tên.
    let dieu_uoc = d.loai == crate::dieu_uoc::LOAI;
    let title = if dieu_uoc {
        d.trich_yeu.trim().to_string()
    } else if d.so_ky_hieu.is_empty() {
        d.loai.clone()
    } else {
        format!("{} {}", d.loai, d.so_ky_hieu)
    };
    let mut toc = String::new();
    let mut body = String::new();
    let mut so_bang = 0;
    let la_ocr = super::anh_bang::la_ocr(d);
    let xa_bang = |body: &mut String,
                   ngu: &mut Ngu,
                   bang: &mut Vec<Vec<&str>>,
                   so: &mut usize,
                   kind: Kind| {
        if bang.is_empty() {
            return;
        }
        if la_ocr {
            let (doan, vo) = super::anh_bang::doan(app, d, bang);
            for l in &doan {
                ngu.dong(body, l, None);
            }
            body.push_str(&vo);
        } else {
            *so += 1;
            let id = format!("b{so}");
            // Bảng số liệu lẫn trong phần mở đầu, phần ký thì vẫn kẻ ô như bảng thường.
            let dan_trang = bang.len() <= 6
                && bang.iter().all(|v| v.len() <= 4)
                && match kind {
                    Kind::MoDau => bang[0]
                        .iter()
                        .any(|c| c.to_lowercase().contains("xã hội chủ nghĩa")),
                    Kind::Cuoi => true,
                    _ => false,
                };
            body.push_str(&if dan_trang {
                bang_dan_trang(bang, &id)
            } else {
                super::bang::html(bang, &id)
            });
        }
        bang.clear();
    };
    let xa_bang_dich = |body: &mut String,
                        dich: &Option<super::ban_dich::DieuDich>,
                        bang: &mut Vec<Vec<&str>>,
                        so: usize| {
        if let (Some(x), false) = (dich, bang.is_empty()) {
            let _ = write!(
                body,
                r#"<div class="bdb" lang="{}">{}</div>"#,
                x.ma(),
                super::bang::html(bang, &format!("bd{so}"))
            );
        }
        bang.clear();
    };
    let mut in_art = false;
    let mut ngu = Ngu {
        app,
        id: &d.id,
        art: String::new(),
        trong_khoan: false,
        trong_diem: false,
        neo: neo_van_ban(d),
    };
    // Cấp tiêu đề cho trình đọc màn hình: h1 là tên văn bản; Phần / Chương cấp 2, Mục cấp 3,
    // Điều nằm ngay dưới cấp đang mở (không nhảy cấp khi chương không có mục).
    let (mut sec_open, mut muc_open) = (false, false);
    let dau = super::doi::dau(app, d);
    for (i, n) in d.cau_truc.iter().enumerate() {
        let (tag, lv) = match n.kind {
            Kind::MoDau | Kind::Cuoi => ("h3", 0),
            Kind::Phan | Kind::Chuong | Kind::PhuLuc => ("h2", 1),
            Kind::Muc => ("h3", 2),
            Kind::Dieu => ("h4", 3),
        };
        if in_art {
            body.push_str("</section>");
            in_art = false;
        }
        match n.kind {
            Kind::Phan | Kind::Chuong | Kind::PhuLuc => (sec_open, muc_open) = (true, false),
            Kind::Muc => muc_open = true,
            Kind::MoDau | Kind::Cuoi => (sec_open, muc_open) = (false, false),
            Kind::Dieu => {}
        }
        let level = match n.kind {
            Kind::Dieu => 2 + sec_open as u8 + muc_open as u8,
            Kind::Muc => 2 + sec_open as u8,
            _ => 2,
        };
        // Thẻ giữ nguyên để không đổi giao diện; aria-level chỉ khi cấp khác thẻ.
        let lvl = if tag.as_bytes()[1] - b'0' == level {
            String::new()
        } else {
            format!(r#" aria-level="{level}""#)
        };
        if n.kind == Kind::Dieu {
            let a = super::search::anchor_of(&n.so);
            let snip: String = n
                .noi_dung
                .iter()
                .filter(|l| !l.trim_start().starts_with('|'))
                .map(|l| l.trim())
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(300)
                .collect();
            let sobtn = so_btn(
                "ic",
                &n.so,
                &n.tieu_de,
                &if dieu_uoc {
                    title.clone()
                } else {
                    format!("{title}: {}", d.trich_yeu)
                },
                &format!("{}/van-ban/{}#{a}", app.base, d.id),
                &snip,
                "",
            );
            let _ = write!(
                body,
                r##"<section class="art" id="{a}"><h4{lvl}><span>Điều {so}.</span> <span class="t">{ten}</span> <a class="p" href="#{a}" title="Liên kết tới điều này" aria-label="Liên kết tới Điều {so}">§</a><span class="hb">{sobtn}<button class="copy" type="button" hidden title="Chép trích dẫn">{ICON_COPY}<span>Chép trích dẫn</span></button><button class="inb" type="button" hidden title="In điều này">{ICON_IN}<span>In điều này</span></button></span></h4>"##,
                a = esc(&a),
                so = esc(&n.so),
                ten = esc(&n.tieu_de),
            );
            in_art = true;
            if let Some(x) = dau.dieu.get(&a) {
                let _ = write!(
                    body,
                    r#"<p class="dasua" data-dich>Đã được sửa, xem thay đổi: {x}</p>"#
                );
            }
            if let Some(x) = ban_dich.as_ref().and_then(|b| b.dieu(&n.so)) {
                body.push_str(&x.dau(n));
            }
            let _ = write!(
                toc,
                r##"<a class="lv3" href="#{}">{}</a>"##,
                esc(&a),
                esc(&n.heading())
            );
        } else if lv > 0 {
            let id = format!("m{i}");
            let _ = write!(
                body,
                r#"<{tag} id="{id}"{lvl}>{}</{tag}>"#,
                esc(&n.heading())
            );
            let _ = write!(
                toc,
                r##"<a class="lv{lv}" href="#{id}">{}</a>"##,
                esc(&n.heading())
            );
        } else {
            // Có id để kết quả tìm ở phần mở đầu dẫn tới đúng chỗ.
            let _ = write!(
                body,
                r#"<{tag} id="m{i}"{lvl}>{}</{tag}>"#,
                esc(&n.heading())
            );
        }
        ngu.art = if n.kind == Kind::Dieu {
            super::search::anchor_of(&n.so)
        } else {
            String::new()
        };
        ngu.trong_khoan = false;
        ngu.trong_diem = false;
        let mut bang: Vec<Vec<&str>> = vec![];
        let dich = (n.kind == Kind::Dieu)
            .then(|| ban_dich.as_ref().and_then(|b| b.dieu(&n.so)))
            .flatten();
        // Bảng đã dịch đặt ngay trên bảng nguyên văn.
        let mut bang_dich: Vec<Vec<&str>> = vec![];
        let lop = trinh_bay(n.kind, &n.noi_dung);
        let ma = if ngu.art.is_empty() {
            Vec::new()
        } else {
            neo_dong(&ngu.art, &n.noi_dung)
        };
        for (i, line) in n.noi_dung.iter().enumerate() {
            let o = if la_ocr {
                super::anh_bang::o_vo(line)
            } else {
                super::bang::o_dong(line)
            };
            if let Some(o) = o {
                bang.push(o);
                if let Some(t) = dich.as_ref().and_then(|x| x.dong(i)) {
                    bang_dich.extend(super::bang::o_dong(t));
                }
                continue;
            }
            xa_bang_dich(&mut body, &dich, &mut bang_dich, so_bang);
            xa_bang(&mut body, &mut ngu, &mut bang, &mut so_bang, n.kind);
            match dich.as_ref().map(|x| x.doan(i, line)) {
                Some(t) if !t.is_empty() => {
                    let _ = write!(body, r#"<div class="bd">{t}<div class="bdo">"#);
                    ngu.dong(&mut body, line, ma.get(i).and_then(Option::as_deref));
                    body.push_str("</div></div>");
                }
                _ if lv == 0 && n.kind != Kind::Dieu && net_ke(line) => {
                    body.push_str(r#"<hr class="vb-ke">"#)
                }
                _ if !lop[i].is_empty() => {
                    let _ = write!(
                        body,
                        r#"<p class="{}">{}</p>"#,
                        lop[i],
                        ngu.lien_ket(&esc(line))
                    );
                }
                _ => ngu.dong(&mut body, line, ma.get(i).and_then(Option::as_deref)),
            }
        }
        xa_bang_dich(&mut body, &dich, &mut bang_dich, so_bang);
        xa_bang(&mut body, &mut ngu, &mut bang, &mut so_bang, n.kind);
    }
    if in_art {
        body.push_str("</section>");
    }
    body.push_str(&super::anh_bang::muc(app, d));
    // Nguồn ghi 01/01/1900 khi không có ngày: coi như không nêu.
    let opt = |x: &Option<chrono::NaiveDate>| {
        x.as_ref()
            .filter(|d| chrono::Datelike::year(*d) > 1900)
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
        (
            "Cơ quan ban hành",
            or_none(&super::co_quan::hien(&d.co_quan)),
        ),
        ("Ngày ban hành", opt(&d.ngay_ban_hanh)),
        ("Ngày hiệu lực", opt(&d.ngay_hieu_luc)),
        ("Người ký", or_none(&d.nguoi_ky)),
        ("Số điều", fmt_num(d.so_dieu)),
    ] {
        let k = match k {
            "Số, ký hiệu" | "Cơ quan ban hành" | "Người ký" if dieu_uoc && v == "không nêu" => {
                continue
            }
            "Ngày ban hành" if dieu_uoc => "Ngày ký, thông qua",
            _ => k,
        };
        // Tên người ký giữ nguyên chữ Việt.
        let nn = if k == "Người ký" && !d.nguoi_ky.is_empty() {
            r#" lang="vi""#
        } else {
            ""
        };
        let _ = write!(facts, "<div><dt>{k}</dt><dd{nn}>{}</dd></div>", esc(&v));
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
            esc(&vn_dates_in(t))
        );
    }
    let mut co_ma = false;
    if !d.nguon.files.is_empty() {
        src.push_str("<div><dt>Bản gốc</dt>");
        for f in &d.nguon.files {
            // Kho bản gốc (R2) chỉ giữ luật, bộ luật, hiến pháp, pháp lệnh, văn bản hợp nhất (để nằm
            // trong gói free, xem deploy/r2-dong-bo.sh); văn bản dưới luật trỏ về URL của nguồn.
            let tren_r2 = matches!(
                d.loai.as_str(),
                "Luật" | "Bộ luật" | "Hiến pháp" | "Pháp lệnh" | "Văn bản hợp nhất"
            ) && !d.id.starts_with("nhap-");
            let href = match (&app.goc_base, &f.path) {
                (Some(base), Some(p)) if tren_r2 => {
                    format!("{}/{}", base.trim_end_matches('/'), p)
                }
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
                r#"<dd><a href="{}" rel="noopener" translate="no">{}</a>{sha}</dd>"#,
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
    let note = match d.ghi_chu.as_deref() {
        Some(g) if la_ocr => format!(
            r#"<p class="warn ocr" role="note">{ICON_WARN}<span><b>Nội dung nhận dạng từ bản scan, có thể sai chữ</b>{}{}</span></p>"#,
            esc(&ghi_chu_hien(g)),
            super::anh_bang::dan(app, d)
        ),
        Some(g) => format!(
            r#"<p class="warn{}" role="note">{ICON_WARN}<span>{}</span></p>"#,
            // Có đủ chữ, chỉ khác định dạng nguồn: ghi chú thường, không dùng màu cảnh báo.
            if g.to_lowercase().contains("chưa") || g.contains("không chứa toàn văn") {
                ""
            } else {
                " nhe"
            },
            esc(&ghi_chu_hien(g))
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
    let nhanh = format!(
        "{}{}{}",
        doc_nhanh(d),
        tim_trong(d),
        super::bang::o_tim(app, d)
    );
    // Văn bản hết hiệu lực: cảnh báo đầu phần nội dung.
    let het = if d.tinh_trang == "het_hieu_luc" {
        let goi = if d.quan_he.is_empty() && d.bi_tac_dong.is_empty() {
            ""
        } else {
            r##" Hãy kiểm tra văn bản thay thế ở mục <a href="#lien-quan">Văn bản liên quan</a>."##
        };
        format!(
            r#"<p class="warn het" role="note">{ICON_WARN}<span>Văn bản này được ghi nhận đã hết hiệu lực (tự phân loại).{goi}</span></p>"#
        )
    } else {
        app.by_id
            .get(&d.id)
            .map(|&i| sap_thay(app, &app.catalog[i]))
            .filter(|t| !t.is_empty())
            .map(|t| format!(r#"<p class="warn het" role="note">{ICON_WARN}<span>{t}</span></p>"#))
            .unwrap_or_default()
    };
    // Lĩnh vực: chip nhỏ, mỗi chip dẫn tới danh mục lọc theo nhóm đó.
    let lvs = if d.linh_vuc.is_empty() {
        String::new()
    } else {
        let mut o = String::from(r#"<div class="chips lvs"><span class="fh">Lĩnh vực</span>"#);
        for l in &d.linh_vuc {
            let _ = write!(
                o,
                r#"<a class="chip" href="{}/danh-muc?lv={}">{}</a>"#,
                app.base,
                qs(l),
                esc(l)
            );
        }
        let _ = write!(o, "<small>{LV_NOTE}</small></div>");
        o
    };
    let rel = rel_block(app, d);
    let (toc_html, cls) = if d.so_dieu > 0 {
        (
            format!(
                r#"<details class="toc" open><summary>{ICON_VB}Mục lục</summary><nav aria-label="Mục lục" lang="vi">{toc}</nav></details>"#
            ),
            "doc",
        )
    } else {
        (String::new(), "doc notoc")
    };
    let s = format!(
        r##"<div class="{cls}">{toc_html}<article data-cite="{cite}"><div class="khead"><p class="kind">{loai}{cq}</p><div class="vbt"><a class="tonguon" href="#nguon">{ICON_KHIEN}Phiếu nguồn</a><span class="cochu" role="group" aria-label="Cỡ chữ" hidden><button type="button" data-c="-1" aria-label="A−, chữ nhỏ hơn" title="Chữ nhỏ hơn">A−</button><button type="button" data-c="1" aria-label="A+, chữ lớn hơn" title="Chữ lớn hơn">A+</button></span>{so_vb}<button class="inb inall" type="button" hidden title="In văn bản kèm nguồn">{ICON_IN}<span>In</span></button></div></div><h1 class="title">{t}{tt}</h1><p class="sub" {ten_la}>{ty}</p>{bd}{facts}{lvs}{het}{note}{doi}{sodo}{nhanh}<div class="body" lang="vi">{body}</div></article><aside class="side{hasrel}" aria-label="Nguồn của văn bản"><div class="box" id="nguon">{stamp}<h2>{ICON_KHIEN}Phiếu nguồn</h2>{src}</div>{rel}<p class="legal">Trang tra cứu cá nhân, không phải cổng thông tin nhà nước. Khi cần căn cứ pháp lý, hãy dùng bản gốc ở nguồn ghi trên.</p></aside></div>"##,
        cite = esc(&cite),
        so_vb = if app.tai_khoan.is_some() {
            let vb = if dieu_uoc { "" } else { d.trich_yeu.trim() };
            let url = format!("{}/van-ban/{}", app.base, d.id);
            so_btn(
                "",
                "",
                &title,
                if vb.is_empty() { &title } else { vb },
                &url,
                "",
                "",
            )
        } else {
            String::new()
        },
        loai = esc(&d.loai),
        cq = if dieu_uoc {
            String::new()
        } else {
            format!(", {}", esc(&or_none(&super::co_quan::hien(&d.co_quan))))
        },
        t = if dieu_uoc {
            format!("<span data-ten>{}</span>", esc(&title))
        } else {
            esc(&title)
        },
        ty = if dieu_uoc {
            String::new()
        } else {
            esc(&hoa_dau(d.trich_yeu.trim().trim_end_matches('.')))
        },
        tt = match app.by_id.get(&d.id) {
            Some(&i) => tt_nhan(&app.catalog[i]),
            None => tt_badge(&d.tinh_trang),
        },
        hasrel = if rel.is_empty() { "" } else { " hasrel" },
        doi = dau.dau_trang,
        bd = ban_dich
            .as_ref()
            .map(|b| b.dau_trang(d))
            .unwrap_or_default(),
        // Có tên dịch riêng ngay bên dưới thì dòng này giữ tên tiếng Việt.
        ten_la = if ban_dich.is_some() {
            r#"lang="vi""#
        } else {
            "data-ten"
        },
        sodo = so_do(app, d, false),
    );
    // Thẻ title có cả tên văn bản: người đọc và máy tìm kiếm nhận ra mà không phải nhớ số hiệu.
    let ten_trang = if dieu_uoc || d.trich_yeu.trim().is_empty() {
        title.clone()
    } else if d.so_ky_hieu.is_empty() && d.trich_yeu.trim().starts_with(&title) {
        // "Hiến pháp năm 2013", không phải "Hiến pháp: Hiến pháp năm 2013".
        hoa_dau(d.trich_yeu.trim().trim_end_matches('.'))
    } else {
        format!(
            "{title}: {}",
            cat_tu(&hoa_dau(d.trich_yeu.trim().trim_end_matches('.')), 80)
        )
    };
    layout(
        app,
        Page {
            title: &ten_trang,
            q: "",
            cur: "",
            hero: None,
            body: s,
            desc: if dieu_uoc {
                format!("{title}. Toàn văn điều ước quốc tế Việt Nam tham gia, kèm nguồn.")
            } else {
                format!("{title}: {}", d.trich_yeu.trim().trim_end_matches('.'))
            },
            canon: Some(format!("/van-ban/{}", d.id)),
        },
    )
}

/// Trang hướng dẫn đầy đủ: chỉ mô tả những gì trang tra cứu đang có.
pub fn huong_dan(app: &App) -> String {
    let b = &app.base;
    let mut s = String::from(
        r#"<h1>Hướng dẫn sử dụng</h1><p class="lede">QLaw là tên mới của Luật Việt Nam (trước đây là trang Tra cứu luật). Trang này giới thiệu sáu việc chính khi tra cứu: tìm, thu hẹp, đọc, kiểm nguồn, ghi lại và xem tổng quan kho.</p><div class="hd">"#,
    );
    let sec = |s: &mut String, n: u8, h: &str, p: &str, demo: &str| {
        let _ = write!(
            s,
            r#"<section class="hd-s"><h2><b class="num">{n}</b>{h}</h2><div><p>{p}</p>{demo}</div></section>"#
        );
    };
    sec(
        &mut s,
        1,
        "Tìm điều luật",
        "Gõ từ khóa, số hiệu hoặc tên văn bản vào ô tìm, có dấu hay không dấu đều được. Gõ đúng số hiệu (ví dụ 31/2024/QH15) sẽ mở thẳng văn bản.</p><p>Mặc định mỗi văn bản là một kết quả, kèm tối đa ba điều khớp nhất; từ khóa khớp được tô sáng trong đoạn trích. Văn bản cùng chủ đề ban hành lại qua nhiều năm (ví dụ nghị định lương cơ sở, các lần hợp nhất một luật) gộp vào bản đang áp dụng, các bản khác ghi gọn bên dưới.</p><p>Các từ đứng liền nhau đúng thứ tự được xếp trên; đặt cụm từ trong ngoặc kép để chỉ tìm đúng cụm. Cách nói đời thường và viết tắt được tìm thêm theo cách viết trong văn bản (ví dụ \"đăng kiểm bán tải\" tìm cả \"kiểm định\", \"ô tô tải\", \"pickup\"; \"tncn\" là \"thu nhập cá nhân\"), dòng \"Đã tìm thêm\" cho biết đã hiểu thế nào và có lối tìm đúng từ đã gõ.</p><p>Gõ \"Điều 100 Luật Đất đai\" hay \"điều 5 nghị định 168/2024\" để mở thẳng điều đó; thêm \"còn hiệu lực\" vào câu để chỉ lấy văn bản còn hiệu lực. Văn bản đã hết hiệu lực hoặc chưa có hiệu lực xếp sau văn bản đang áp dụng; văn bản sắp bị thay có nhãn ghi ngày bị thay.</p><p>Hỏi cả câu cũng được (ví dụ \"cách tính lương hưu\", \"nghỉ thai sản được bao nhiêu tháng\"): các từ để hỏi như \"cách\", \"bao nhiêu\", \"như thế nào\" không bắt buộc phải có trong điều luật, và luật, nghị định gốc của vấn đề xếp trên văn bản hướng dẫn riêng cho một ngành.</p><p>Phụ lục, phần mở đầu và văn bản không chia điều (kế hoạch, danh mục kèm theo quyết định) cũng tìm được: kết quả loại này ghi \"đoạn khớp ngoài các điều\" và xếp dưới điều khớp ngang nhau.",
        r#"<div class="hd-demo"><span class="hd-q">thoi han su dung dat</span><span>tìm ra cả <mark>thời hạn sử dụng đất</mark></span></div>"#,
    );
    sec(
        &mut s,
        2,
        "Thu hẹp kết quả",
        "Cột bên trái liệt kê loại văn bản, năm ban hành, lĩnh vực, tình trạng hiệu lực và cơ quan ban hành kèm số văn bản khớp với chính truy vấn đang xem; dòng \"Chỉ văn bản còn hiệu lực\" ở đầu cột lọc nhanh theo tình trạng. Bấm một dòng để lọc, bấm lại để bỏ lọc. Lĩnh vực và tình trạng do máy tự phân loại, nên đối chiếu văn bản gốc.</p><p>Phía trên danh sách có ba cách xem: gom theo văn bản, từng điều, và ưu tiên luật trước (Luật, Bộ luật, Hiến pháp, Văn bản hợp nhất được đẩy lên đầu khi mức khớp ngang nhau). Dòng \"Sắp theo\" đổi thứ tự: khớp nhất, mới nhất hoặc cũ nhất theo ngày ban hành; khi sắp theo ngày, trang chỉ xếp các kết quả khớp tốt và ghi rõ số mục khớp yếu hơn không hiện. Dòng \"Tìm trong\" chọn tìm toàn văn hoặc chỉ trong tên văn bản.",
        r#"<div class="hd-demo"><span class="pill on">Gom theo văn bản</span><span class="pill">Từng điều</span><span class="pill">Ưu tiên luật trước</span></div>"#,
    );
    sec(
        &mut s,
        3,
        "Đọc văn bản",
        "Trang văn bản có mục lục để nhảy tới từng chương, mục, điều. Thẻ \"Đọc nhanh\" dẫn thẳng tới phạm vi điều chỉnh, đối tượng áp dụng, giải thích từ ngữ, hiệu lực thi hành; ô \"Tìm trong văn bản này\" (phím /) lọc mục lục và nhảy giữa các điều khớp.</p><p>Khoản, điểm được tách dòng; bấm số khoản hoặc điểm để lấy liên kết và chép đúng khoản, điểm đó kèm nguồn. Câu như \"khoản 2 Điều 5\", \"Điều này\" và số hiệu văn bản có trong kho đều bấm được. Ba nút nhỏ cạnh tên mỗi điều: thêm vào sổ, chép trích dẫn kèm dòng nguồn, in riêng điều đó. Nút A−/A+ ở đầu văn bản đổi cỡ chữ (trình duyệt nhớ lựa chọn); nút In in cả văn bản kèm Phiếu nguồn.</p><p>Đầu trang văn bản có huy hiệu tình trạng hiệu lực (còn hiệu lực, hết hiệu lực, chưa có hiệu lực) và các chip lĩnh vực; văn bản được ghi nhận là hết hiệu lực có thêm thanh cảnh báo. Khi kho nhận ra văn bản sửa đổi, hướng dẫn, thay thế hoặc bãi bỏ một phần, cột bên phải có khối \"Văn bản liên quan\" (văn bản này tác động tới, và bị tác động bởi), mỗi số hiệu có trong kho đều bấm mở được. Lĩnh vực, tình trạng và quan hệ đều do máy tự phân loại, nên đối chiếu văn bản gốc.",
        r#"<div class="hd-demo"><span class="so-add hd-fake"><span>Chép trích dẫn</span></span><span>bấm số khoản, điểm để chép đúng chỗ</span></div>"#,
    );
    sec(
        &mut s,
        4,
        "Kiểm nguồn",
        "Mỗi văn bản có Phiếu nguồn ở cột bên phải: lấy từ đâu, ngày tải, liên kết về trang nguồn và về các bản gốc đã lưu, kèm mã SHA-256 của từng bản gốc để đối chiếu. Ấn \"Đã đối chiếu nguồn\" xuất hiện khi nội dung được trích thẳng từ bản gốc có mã SHA-256. Văn bản chuyển đổi từ bản scan hoặc nhập tay có cảnh báo riêng, hãy đối chiếu kỹ hơn với bản gốc.",
        "",
    );
    let so = "Bấm \"Thêm vào sổ\" ở kết quả tìm hoặc ở từng điều trong trang văn bản. Nút \"Sổ ghi\" trên đầu trang mở ngăn bên phải: anh chị viết ghi chú cho từng mục, bỏ mục không cần, rồi chọn Markdown hoặc Prompt cho AI và chép vào bộ nhớ tạm. ";
    let o_dau = if app.tai_khoan.is_some() {
        "Khi chưa đăng nhập, sổ chỉ lưu trong trình duyệt này; đổi máy hoặc xóa dữ liệu trình duyệt thì sẽ không còn. Khi đăng nhập, sổ lưu theo tài khoản trên máy chủ của trang, gắn được cờ, và ghi chú hiện ngay cạnh điều luật đang đọc."
    } else {
        "Sổ chỉ lưu trong trình duyệt này, không cần tài khoản; đổi máy hoặc xóa dữ liệu trình duyệt thì sẽ không còn."
    };
    sec(
        &mut s,
        5,
        "Sổ ghi",
        &format!("{so}{o_dau}"),
        r#"<div class="hd-demo"><span class="so-add hd-fake"><span>Thêm vào sổ</span></span><span class="so-add hd-fake" aria-hidden="true"><span>Đã có trong sổ</span></span></div>"#,
    );
    sec(
        &mut s,
        6,
        "Danh mục và Tổng hợp",
        &format!(
            "<a href=\"{b}/danh-muc\">Danh mục</a> liệt kê toàn bộ văn bản trong kho, lọc theo loại, năm, lĩnh vực và tình trạng hiệu lực (hai mục sau do máy tự phân loại, nên đối chiếu văn bản gốc), tìm theo tên hoặc số hiệu, xem dạng thẻ hoặc bảng.</p><p>Trang <a href=\"{b}/tong-hop\">Tổng hợp</a>, mở từ menu \"Văn bản\", có mục \"Theo lĩnh vực\" để vào thẳng từng nhóm, và mục \"Văn bản mới 3 tháng gần đây\". Từ lần ghé thứ hai, mục này đánh dấu văn bản mới có thêm từ lần xem trước; danh sách đã xem chỉ lưu trong trình duyệt này. Trang này cũng cho biết kho có bao nhiêu văn bản theo loại và theo năm, dữ liệu tổng hợp đến ngày nào.</p><p>Công điện, thông báo, quyết định cá biệt của Chính phủ, Thủ tướng Chính phủ và Văn phòng Chính phủ nằm ở trang riêng <a href=\"{b}/dieu-hanh\">Văn bản chỉ đạo điều hành</a>: kho chỉ giữ số hiệu, ngày và trích yếu, nội dung đọc tại nguồn."
        ),
        "",
    );
    // Các tính năng thêm đứng sau sáu việc chính.
    if app.search.so_dieu_nghia().is_some() {
        s.push_str(r#"<section class="hd-s"><h2><b class="num">+</b>Hỏi bằng lời thường</h2><div><p>Câu hỏi từ hai từ trở lên còn được so theo nghĩa với từng điều của các văn bản trong kho. Nhờ vậy câu nói đời thường (ví dụ "bị công ty đuổi việc vô cớ", "hàng xóm lấn đất") vẫn ra điều luật viết bằng chữ khác. Văn bản có mặt nhờ cách này ghi "gần nghĩa câu hỏi, không chứa đủ từ đã gõ"; khung trích điều ghi "Điều gần nghĩa nhất" khi điều được chọn theo nghĩa. Máy so nghĩa có thể chọn nhầm điều nói về việc gần giống, nên hãy đọc cả điều. Bấm "Tìm đúng từ đã gõ", đặt cụm từ trong ngoặc kép, xem từng điều hoặc sắp theo ngày thì chỉ còn kết quả khớp từ. Đầu trang kết quả có một dòng mờ cho biết lượt tìm có dùng AI không: "AI hiểu câu hỏi" khi câu hỏi được so nghĩa, "AI dự phòng hiểu câu hỏi" khi dịch vụ AI dùng chung không trả lời và mô hình trên máy chủ này làm thay, "Chỉ tìm theo từ" khi không so nghĩa được, "Tìm theo từ" khi kiểu tìm đó không dùng AI. Rê chuột hoặc chạm vào chữ i để xem tên mô hình, các từ đã tìm thêm và nút "Tìm đúng từ đã gõ". Văn bản hoặc điều do AI đưa lên có nhãn "AI" cạnh tên.</p></div></section>"#);
    }
    if let Some(ai) = &app.ai_chon {
        s.push_str(r#"<section class="hd-s"><h2><b class="num">+</b>AI chọn</h2><div><p>Trang kết quả hiện ngay danh sách tìm nhanh. Trong lúc đó "#);
        s.push_str(if ai.doc_ky() {
            r#"một mô hình AI chuyên tiếng Việt đọc 20 điều đầu cùng các điều gần nghĩa nhất trong cả kho, rồi điền ba điều hợp câu hỏi nhất vào khung "AI chọn" ở gần đầu trang sau vài giây. Nhãn "Khớp cao" nghĩa là mô hình rất chắc (khi đo thử, khoảng 8 trên 10 câu có nhãn này được chọn đúng điều); nhãn "AI chưa chắc" nghĩa là chưa thấy điều nào hợp hẳn. Khi mô hình này bận, một mô hình nhỏ hơn làm thay và khối có ghi rõ"#
        } else {
            r#"một mô hình AI đọc 20 điều đầu, rồi điền ba điều hợp câu hỏi nhất vào khung "AI chọn" ở gần đầu trang sau khoảng một đến hai giây"#
        });
        s.push_str(r#"; cần gấp thì kéo xuống đọc danh sách bên dưới, thứ tự ở đó không đổi. Khi nhiều người cùng hỏi, khối này ghi còn bao nhiêu câu phía trước và tự điền khi tới lượt; tải lại trang vẫn giữ chỗ. Các câu hay hỏi được tính sẵn nên khối này có thể hiện ngay. AI chỉ chọn trong các điều có sẵn, không tự viết câu trả lời. Mô hình đang dùng: "#);
        s.push_str(if ai.doc_ky() {
            crate::nghia::DOC_KY_TEN
        } else {
            crate::nghia::XEP_LAI_TEN
        });
        s.push_str(r#". Khi khối này chọn sai, bấm "Kết quả này sai?": trang mở hộp để anh chị viết góp ý, kéo thanh sang phải mới gửi. Trang chỉ ghi lại câu tìm, góp ý và ngày, không ghi địa chỉ IP hay trình duyệt. Lượt bấm không tự đổi kết quả: câu được nhiều lượt báo thì có người đọc lại điều luật rồi mới sửa.</p></div></section>"#);
    }
    if app.muc_phat.is_some() {
        let _ = write!(
            s,
            r#"<section class="hd-s"><h2><b class="num">+</b>Mức phạt giao thông</h2><div><p>Trang <a href="{b}{}">Mức phạt giao thông</a> liệt kê từng hành vi với số tiền, số điểm bằng lái bị trừ, thời gian tước bằng và điều khoản. Gõ lỗi và loại xe (ví dụ "vượt đèn đỏ xe máy", "quá tốc độ 15 km/h ô tô"), hoặc chọn nhóm lỗi. Hỏi mức phạt ở ô tìm chung cũng hiện bảng này. Bảng tách tự động từ nghị định trong kho; khi nghị định đổi mà bảng chưa lập lại, trang sẽ cảnh báo và ô tìm chung ngừng hiện bảng.</p></div></section>"#,
            super::giao_thong::DUONG
        );
    }
    if app.bien_bao.is_some() {
        let _ = write!(
            s,
            r#"<section class="hd-s"><h2><b class="num">+</b>Biển báo và vạch kẻ đường</h2><div><p>Trang <a href="{b}{}">Biển báo và vạch kẻ đường</a> hiện hình, mã, ý nghĩa và mục quy định của từng biển. Gõ tên (ví dụ "cấm rẽ trái"), mã (ví dụ "P.123") hoặc chọn nhóm. Ở ô tìm chung, gõ mã biển hoặc thêm chữ "biển báo" cũng ra hình. Hình và lời tách từ bản Công báo của quy chuẩn.</p></div></section>"#,
            super::bien_bao::DUONG
        );
    }
    if !super::tra_bang::cac_trang(app).is_empty() {
        let _ = write!(
            s,
            r#"<section class="hd-s"><h2><b class="num">+</b>Tra bảng</h2><div><p>Trang <a href="{b}{}">Tra bảng</a> gom các bảng hay tra: lương tối thiểu theo xã, phường; thuế xuất khẩu, nhập khẩu theo mã hàng; danh mục hóa chất; phòng cháy, chữa cháy. Mỗi bảng tìm cả trong văn bản gốc và văn bản sửa đổi còn hiệu lực, dòng tìm được kèm hàng tiêu đề và các dòng cấp trên. Văn bản khác có bảng dài cũng có ô "Tra trong bảng" ở đầu trang.</p></div></section>"#,
            super::tra_bang::DUONG
        );
    }
    let _ = write!(
        s,
        r#"<section class="hd-s"><h2><b class="num">+</b>Công cụ tính</h2><div><p>Trang <a href="{b}{}">Công cụ tính</a> tính lương hưu, thuế, tiền làm thêm giờ, trợ cấp thất nghiệp, thôi việc, thai sản, thuế phí nhà đất và án phí từ số anh chị nhập. Mỗi bước ghi kết quả, cách tính và điều luật để mở ra đối chiếu. Số tiền ghi như 15.000.000 hoặc 15,5 triệu đều được. Khi điều luật làm căn cứ thay đổi mà công thức chưa được soát lại, trang hiện cảnh báo.</p></div></section>"#,
        super::tinh::DUONG
    );
    s.push_str(r#"<section class="hd-s"><h2><b class="num">+</b>Giao diện sáng, tối</h2><div><p>Công tắc ở đầu trang có ba nấc. Hình tròn nửa sáng nửa tối: trang tự sáng khi mặt trời mọc và tối khi mặt trời lặn, tính theo TP.HCM. Hình mặt trời: luôn sáng. Hình mặt trăng: luôn tối. Nút A+ cho chữ to hơn. Cửa sổ hẹp thì các nút này nằm trong Cài đặt.</p></div></section>"#);
    s.push_str(r#"<section class="hd-s"><h2><b class="num">+</b>Sơ đồ quan hệ</h2><div><p>Tìm đúng tên một văn bản (ví dụ "luật bảo hiểm xã hội") thì trang kết quả có thêm sơ đồ: bên trái là văn bản mà nó thay thế, sửa đổi hoặc hướng dẫn, bên phải là văn bản ra sau tác động tới nó. Viền nét đứt là văn bản đã hết hiệu lực; bấm vào ô để mở văn bản. Ở trang văn bản, sơ đồ nằm trong mục "Sơ đồ quan hệ" thu gọn đầu trang. Quan hệ do máy tự nhận từ điều khoản thi hành, nên có thể thiếu.</p></div></section>"#);
    let _ = write!(
        s,
        r#"<section class="hd-s"><h2><b class="num">+</b>Thay đổi gì?</h2><div><p>Với luật, nghị định sửa đổi, trang <a href="{b}/thay-doi">Thay đổi gì?</a> đặt chữ trước khi sửa cạnh chữ sau khi sửa: chữ bỏ đi gạch ngang, chữ thêm vào gạch chân. Cột bên trái là chữ ngay trước lần sửa đó, đã gồm các lần sửa trước. Ở trang của văn bản gốc, điều nào đã bị sửa có ghi chú ngay dưới tên điều. Máy tự ghép nên có thể sót hoặc nhầm; câu lệnh chưa ghép được liệt kê ở cuối mỗi văn bản kèm lý do. Với văn bản mới thay cả văn bản cũ, trang ghép từng điều mới với điều cũ gần giống nhất theo tên và nội dung; "chưa thấy" chỉ có nghĩa là máy không tìm được điều tương ứng. Phụ lục, biểu mẫu và thông tư chưa so sánh được.</p></div></section>"#
    );
    s.push_str(r#"</div><p class="legal">Đây là trang tra cứu cá nhân, không phải cổng thông tin nhà nước. Nội dung được trích tự động; khi cần căn cứ pháp lý, hãy dùng bản gốc ở nguồn ghi trong Phiếu nguồn.</p>"#);
    if app.nhat_ky.duong().is_some() {
        s.push_str(r#"<p class="legal">Trang không cần tài khoản và không theo dõi người dùng. Câu tìm không có kết quả được ghi lại để bổ sung từ điển và văn bản còn thiếu: chỉ ghi ngày và câu tìm, không ghi địa chỉ IP hay thông tin về người gõ; câu có thư điện tử, liên kết hoặc dãy số dài thì không ghi.</p>"#);
    }
    layout(
        app,
        Page {
            title: "Hướng dẫn sử dụng",
            q: "",
            cur: "huong-dan",
            hero: None,
            body: s,
            desc: "Cách tìm điều luật, thu hẹp kết quả, đọc văn bản, kiểm nguồn và ghi điều cần giữ vào Sổ ghi.".into(),
            canon: Some("/huong-dan".into()),
        },
    )
}

/// Số dòng mỗi trang của danh sách chỉ đạo điều hành.
const DH_PER: usize = 50;

/// Trang văn bản chỉ đạo điều hành: danh sách có lọc theo từ khóa, năm, loại. Mỗi dòng trỏ về
/// trang của văn bản trên vanban.chinhphu.vn; kho không giữ nội dung các văn bản này.
pub fn dieu_hanh(app: &App, q: &str, nam: &str, loai: &str, page: usize) -> String {
    let b = &app.base;
    let mut s = String::from("<h1>Văn bản chỉ đạo điều hành</h1>");
    if app.dieu_hanh.is_empty() {
        s.push_str(r#"<p class="lede">Kho chưa thu nhóm văn bản này.</p>"#);
    } else {
        let _ = write!(
            s,
            r#"<p class="lede num">{} quyết định cá biệt, thông báo, công điện, công văn của Chính phủ, Thủ tướng Chính phủ, Văn phòng Chính phủ, ban hành đến {}. Đây không phải văn bản quy phạm pháp luật: kho chỉ giữ số hiệu, ngày và trích yếu, nội dung đọc tại nguồn vanban.chinhphu.vn.</p>"#,
            fmt_num(app.dieu_hanh.len()),
            app.dieu_hanh
                .first()
                .map(|d| ngay_dh(&d.m.ngay))
                .unwrap_or_default()
        );
    }
    let url = |q: &str, nam: &str, loai: &str| {
        let mut u = format!("{b}/dieu-hanh");
        let mut dau = '?';
        for (k, v) in [("q", q), ("nam", nam), ("loai", loai)] {
            if !v.is_empty() {
                let _ = write!(u, "{dau}{k}={}", qs(v));
                dau = '&';
            }
        }
        esc(&u)
    };
    let _ = write!(
        s,
        r#"<form class="filters dm" action="{b}/dieu-hanh" method="get"><label class="fq"><span class="vh">Tìm theo số hiệu hoặc trích yếu</span>{ICON_TIM}<input type="search" name="q" value="{}" placeholder="Số hiệu hoặc trích yếu, ví dụ: công điện bão, 2488/QĐ-TTg"></label>"#,
        esc(q)
    );
    for (k, v) in [("nam", nam), ("loai", loai)] {
        if !v.is_empty() {
            let _ = write!(s, r#"<input type="hidden" name="{k}" value="{}">"#, esc(v));
        }
    }
    s.push_str("<button>Lọc</button></form>");
    // Năm và loại: số đếm theo từ khóa đang gõ và bộ lọc còn lại.
    let dem = |ds: &[&super::DhMuc], khoa: &dyn Fn(&super::DhMuc) -> String| {
        let mut m: std::collections::BTreeMap<String, usize> = Default::default();
        for d in ds {
            *m.entry(khoa(d)).or_default() += 1;
        }
        m
    };
    let theo_nam = dem(&app.loc_dieu_hanh(q, "", loai), &|d| {
        d.m.ngay.get(..4).unwrap_or("").to_string()
    });
    let theo_loai = dem(&app.loc_dieu_hanh(q, nam, ""), &|d| d.m.loai().to_string());
    let chip = |nhan: &str, n: usize, href: String, on: bool| {
        format!(
            r#"<a class="chip" href="{href}"{}>{}<small>{}</small></a>"#,
            if on { r#" aria-current="true""# } else { "" },
            esc(nhan),
            fmt_num(n)
        )
    };
    s.push_str(r#"<div class="chips facet" aria-label="Năm ban hành">"#);
    for (y, n) in theo_nam.iter().rev().filter(|(y, _)| !y.is_empty()) {
        let on = nam == y;
        s.push_str(&chip(y, *n, url(q, if on { "" } else { y }, loai), on));
    }
    s.push_str(r#"</div><div class="chips facet" aria-label="Loại văn bản">"#);
    for l in crate::dieu_hanh::LOAI {
        if let Some(n) = theo_loai.get(l) {
            let on = loai == l;
            s.push_str(&chip(l, *n, url(q, nam, if on { "" } else { l }), on));
        }
    }
    s.push_str("</div>");
    let ds = app.loc_dieu_hanh(q, nam, loai);
    let _ = write!(
        s,
        r#"<p class="lede num" style="margin:0 0 8px">{} văn bản{}.</p>"#,
        fmt_num(ds.len()),
        if q.is_empty() && nam.is_empty() && loai.is_empty() {
            ""
        } else {
            " khớp bộ lọc"
        }
    );
    if !ds.is_empty() {
        s.push_str(r#"<div class="tblw"><table class="tbl dh"><thead><tr><th>Ban hành</th><th>Số hiệu</th><th>Trích yếu</th><th>Nguồn</th></tr></thead><tbody>"#);
        for d in ds.iter().skip(page * DH_PER).take(DH_PER) {
            let m = &d.m;
            let _ = write!(
                s,
                r#"<tr><td class="num">{}</td><td><b>{}</b></td><td lang="vi">{}</td><td><a href="{}" rel="noopener nofollow">Trang nguồn</a>{}</td></tr>"#,
                ngay_dh(&m.ngay),
                esc(&m.so),
                esc(&m.trich_yeu),
                esc(&m.url()),
                if m.file.starts_with("https://") {
                    format!(
                        r#" · <a href="{}" rel="noopener nofollow">PDF</a>"#,
                        esc(&m.file)
                    )
                } else {
                    String::new()
                }
            );
        }
        s.push_str("</tbody></table></div>");
        s.push_str(&pager(
            app,
            "dieu-hanh",
            &[("q", q), ("nam", nam), ("loai", loai)],
            page,
            ds.len(),
            DH_PER,
        ));
    }
    layout(
        app,
        Page {
            title: "Văn bản chỉ đạo điều hành",
            q: "",
            cur: "dieu-hanh",
            hero: None,
            body: s,
            desc: "Quyết định cá biệt, thông báo, công điện, công văn của Chính phủ, Thủ tướng Chính phủ, Văn phòng Chính phủ: số hiệu, ngày, trích yếu và liên kết về nguồn.".into(),
            canon: (q.is_empty() && nam.is_empty() && loai.is_empty() && page == 0)
                .then(|| "/dieu-hanh".into()),
        },
    )
}

/// "2026-12-18" → "18/12/2026"; chuỗi khác giữ nguyên.
pub(super) fn ngay_dh(iso: &str) -> String {
    let p: Vec<&str> = iso.split('-').collect();
    match p[..] {
        [y, m, d] => format!("{d}/{m}/{y}"),
        _ => iso.to_string(),
    }
}

pub fn tong_hop(app: &App) -> String {
    tong_hop_at(app, today_vn())
}

/// Trang Tổng hợp tính theo một ngày cho trước (kiểm thử dùng ngày cố định).
pub fn tong_hop_at(app: &App, today: chrono::NaiveDate) -> String {
    let mut s = String::from("<h1>Tổng hợp kho dữ liệu</h1>");
    let asof = app
        .as_of
        .map(|t| vn_datetime(&t))
        .unwrap_or_else(|| "chưa xác định".into());
    let _ = write!(
        s,
        r#"<p class="lede num">Dữ liệu tổng hợp đến {asof}. Các loại văn bản dưới đây đã được đối chiếu với nguồn tại thời điểm trên; văn bản đăng sau thời điểm này chưa có trong kho.</p>"#
    );
    s.push_str(&overview(app, today));
    let _ = write!(
        s,
        r#"<h2 class="sec">{ICON_COT}Số văn bản theo loại</h2><div class="chips">"#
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
        r#"<h2 class="sec">{ICON_VB}Thay đổi gì?</h2><p class="lede"><a href="{}/thay-doi">Xem điều cũ cạnh điều mới</a> của từng luật, nghị định sửa đổi, và văn bản mới so với văn bản cũ mà nó thay.</p>"#,
        app.base
    );
    if !app.dieu_hanh.is_empty() {
        let _ = write!(
            s,
            r#"<h2 class="sec">{ICON_SO}Văn bản chỉ đạo điều hành</h2><p class="lede num">Ngoài văn bản quy phạm, kho có danh sách <a href="{}/dieu-hanh">{} văn bản chỉ đạo điều hành</a> (quyết định cá biệt, thông báo, công điện, công văn) với số hiệu, ngày, trích yếu và liên kết về nguồn.</p>"#,
            app.base,
            fmt_num(app.dieu_hanh.len())
        );
    }
    layout(
        app,
        Page {
            title: "Tổng hợp",
            q: "",
            cur: "tong-hop",
            hero: None,
            body: s,
            desc:
                "Văn bản mới, sắp có hiệu lực, theo lĩnh vực, thứ bậc, năm ban hành và nguồn, kèm mốc dữ liệu tổng hợp đến ngày."
                    .into(),
            canon: Some("/tong-hop".into()),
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
            desc: "Đường dẫn không khớp trang nào.".into(),
            canon: None,
        },
    )
}

/// Trang lỗi máy chủ: không lộ chi tiết nội bộ (chi tiết ghi ra log).
/// Trang báo quá nhiều người dùng cùng lúc.
pub fn dang_dong(app: &App) -> String {
    let body = format!(
        r#"<h1>Đang có nhiều người tìm cùng lúc</h1><p class="empty">{ICON_CAN}<span>Hãy tải lại trang này sau vài giây. Câu tìm nằm trong địa chỉ trang nên không bị mất.</span></p>"#
    );
    layout(
        app,
        Page {
            title: "Đang đông",
            q: "",
            cur: "",
            hero: None,
            body,
            desc: "Máy chủ đang có nhiều lượt tìm cùng lúc.".into(),
            canon: None,
        },
    )
}

pub fn server_error(app: &App) -> String {
    let b = &app.base;
    let body = format!(
        r#"<h1>Chưa mở được trang này</h1><p class="empty">{ICON_CAN}<span>Máy chủ gặp lỗi khi xử lý yêu cầu. Hãy thử lại sau ít phút, hoặc về <a href="{b}/">trang tìm kiếm</a>.</span></p>"#
    );
    layout(
        app,
        Page {
            title: "Lỗi máy chủ",
            q: "",
            cur: "",
            hero: None,
            body,
            desc: "Máy chủ gặp lỗi khi xử lý yêu cầu.".into(),
            canon: None,
        },
    )
}

#[cfg(test)]
mod kiem_trinh_bay {
    use super::*;

    #[test]
    fn neo_doan_trich_khong_trung() {
        let d: Vec<String> = [
            "2. Sửa đổi một số khoản của Điều 25 như sau:",
            "a) Sửa đổi đoạn mở đầu khoản 4 như sau:",
            "“4. Quy hoạch sử dụng tài nguyên quốc gia.”.",
            "b) Bổ sung khoản 4a như sau:",
            "“4a. Quy hoạch gồm:",
            "a) Định hướng sử dụng đất;",
            "b) Xác định nhu cầu.”.",
            "c) Bãi bỏ khoản 7.",
            "3. Mở ngoặc “mà không đóng",
            "a) Điểm này vẫn của khoản 3.",
        ]
        .map(String::from)
        .to_vec();
        let ma: Vec<String> = neo_dong("dieu-243", &d).into_iter().flatten().collect();
        assert_eq!(
            ma,
            [
                "dieu-243-k2",
                "dieu-243-k2-a",
                "dieu-243-k2-b",
                "dieu-243-k2-a-2",
                "dieu-243-k2-b-2",
                "dieu-243-k2-c",
                "dieu-243-k3",
                "dieu-243-k3-a",
            ]
        );
    }

    #[test]
    fn ngat_dong_bang_dan_trang() {
        let h = bang_dan_trang(
            &[
                vec![
                    "CHÍNH PHỦ _______",
                    "",
                    "CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM Độc lập - Tự do - Hạnh phúc",
                ],
                vec!["Số: 35/2006/NĐ-CP", "", "-------------"],
                vec!["", "", "Hà Nội, ngày 31 tháng 3 năm 2006"],
            ],
            "b1",
        );
        assert!(h.contains(
            "<td>CHÍNH PHỦ</td><td>CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM<br>Độc lập - Tự do - Hạnh phúc</td>"
        ), "{h}");
        assert!(!h.contains("---") && h.matches("<td>").count() == 6, "{h}");
        let h = bang_dan_trang(
            &[vec![
                "Nơi nhận: - Thủ tướng; - Lưu: VT.",
                "TM. CHÍNH PHỦ KT. THỦ TƯỚNG PHÓ THỦ TƯỚNG Lê Minh Khái",
            ]],
            "b2",
        );
        assert!(
            h.contains(r#"<td class="vb-nn">Nơi nhận:<br>- Thủ tướng;<br>- Lưu: VT.</td>"#),
            "{h}"
        );
        assert!(
            h.contains("TM. CHÍNH PHỦ<br>KT. THỦ TƯỚNG<br>PHÓ THỦ TƯỚNG<br>Lê Minh Khái"),
            "{h}"
        );
    }

    #[test]
    fn vai_tro_dong_mo_dau_va_ky() {
        let v = |x: &[&str]| x.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let md = v(&[
            "NGHỊ ĐỊNH",
            "Quy định chi tiết Luật Thương mại",
            "Căn cứ Luật Thương mại;",
            "Chính phủ ban hành Nghị định.",
        ]);
        assert_eq!(
            trinh_bay(Kind::MoDau, &md),
            ["vb-ten", "vb-vv", "vb-cc", ""]
        );
        // Không có dòng căn cứ: câu sau tên là nội dung, không canh giữa.
        let ct = v(&["CHỈ THỊ", "Thời gian qua, các bộ đã triển khai."]);
        assert_eq!(trinh_bay(Kind::MoDau, &ct), ["vb-ten", ""]);
        let ky = v(&["TM. CHÍNH PHỦ", "Phan Văn Khải", "Nơi nhận:", "- Lưu: VT."]);
        assert_eq!(trinh_bay(Kind::Cuoi, &ky), ["vb-ky", "vb-ky", "", ""]);
        assert!(net_ke("_______") && !net_ke("- a"));
    }
}
