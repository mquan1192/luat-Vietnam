//! Trang `/tra-bang`: lối vào các bảng hay tra ngoài giao thông (lương tối thiểu, thuế suất, danh
//! mục hóa chất, phòng cháy). Mỗi nhóm tìm trong văn bản gốc và mọi văn bản sửa đổi còn hiệu lực.

use std::fmt::Write;
use std::sync::OnceLock;

use anyhow::Result;
use regex::Regex;

use super::html::{esc, layout, qs, Page};
use super::tu_dien::gap;
use super::{bang, luong_vung, App, CatItem};
use crate::build::vn_date;

pub const DUONG: &str = "/tra-bang";
/// Số dòng hiện của mỗi văn bản; còn lại xem ở trang bảng của văn bản đó.
const MOI_VB: usize = 20;

pub struct Nhom {
    pub khoa: &'static str,
    ten: &'static str,
    ta: &'static str,
    /// Văn bản gốc chứa bảng; văn bản sửa đổi lấy theo quan hệ trong kho.
    goc: &'static str,
    vi_du: &'static [&'static str],
    luu_y: &'static str,
}

const NHOM: [Nhom; 3] = [
    Nhom {
        khoa: "thue-xuat-nhap-khau",
        ten: "Thuế xuất khẩu, nhập khẩu ưu đãi",
        ta: "Theo mã hàng (HS) hoặc tên hàng",
        goc: "congbao-39522",
        vi_du: &["8703.23", "cà phê rang", "0901"],
        luu_y: "Cùng một mã có ở nhiều văn bản thì đọc văn bản sửa đổi có hiệu lực sau cùng trước. Nhập khẩu theo hiệp định thương mại có biểu thuế riêng, xem cuối trang.",
    },
    Nhom {
        khoa: "hoa-chat",
        ten: "Danh mục hóa chất",
        ta: "Theo tên chất, công thức hoặc mã CAS",
        goc: "congbao-468796",
        vi_du: &["7664-41-7", "Amoniac", "Acetonitrile"],
        luu_y: "Một chất có thể nằm trong nhiều phụ lục, mỗi phụ lục kèm nghĩa vụ khác nhau: đọc tên phụ lục phía trên mỗi bảng.",
    },
    Nhom {
        khoa: "phong-chay",
        ten: "Phòng cháy, chữa cháy",
        ta: "Nhóm nguy hiểm, phí bảo hiểm theo loại cơ sở",
        goc: "congbao-44912",
        vi_du: &["chung cư", "karaoke", "nhà trẻ"],
        luu_y: "Ô này tra các phụ lục dạng bảng: cơ sở có nguy hiểm về cháy, nổ (Phụ lục II) và phí bảo hiểm cháy, nổ bắt buộc (Phụ lục VI). Công trình phải thẩm định thiết kế (Phụ lục III) viết bằng lời, hãy mở văn bản sửa đổi mới nhất để đọc.",
    },
];

fn muc<'a>(app: &'a App, id: &str) -> Option<&'a CatItem> {
    app.by_id.get(id).map(|i| &app.catalog[*i])
}

/// Nhóm theo khóa; None khi không có nhóm hoặc kho không có văn bản gốc của nhóm.
pub fn nhom(app: &App, k: &str) -> Option<&'static Nhom> {
    NHOM.iter()
        .find(|n| n.khoa == k && muc(app, n.goc).is_some())
}

fn cac_nhom(app: &App) -> impl Iterator<Item = &'static Nhom> + '_ {
    NHOM.iter().filter(|n| muc(app, n.goc).is_some())
}

/// Đường dẫn các trang có trong kho này, cho sitemap.
pub fn cac_trang(app: &App) -> Vec<String> {
    let mut v: Vec<String> = cac_nhom(app)
        .map(|n| format!("{DUONG}/{}", n.khoa))
        .collect();
    if luong_vung::co(app) {
        v.insert(0, luong_vung::DUONG.into());
    }
    if !v.is_empty() {
        v.insert(0, DUONG.into());
    }
    v
}

pub fn duong_dan(app: &App, ten: &str) -> String {
    format!(
        r#"<p class="bb-ve"><a href="{}{DUONG}">Tra bảng</a> › {}</p>"#,
        app.base,
        esc(ten)
    )
}

pub fn chinh(app: &App) -> Option<String> {
    if cac_trang(app).is_empty() {
        return None;
    }
    let mut o: Vec<(String, &str, &str)> = vec![];
    if luong_vung::co(app) {
        o.push((
            luong_vung::DUONG.into(),
            "Lương tối thiểu",
            "Theo xã, phường nơi làm việc",
        ));
    }
    o.extend(cac_nhom(app).map(|n| (format!("{DUONG}/{}", n.khoa), n.ten, n.ta)));
    if app.muc_phat.is_some() {
        o.push((
            super::giao_thong::DUONG.into(),
            "Mức phạt giao thông",
            "Theo lỗi và loại xe",
        ));
    }
    if app.bien_bao.is_some() {
        o.push((
            super::bien_bao::DUONG.into(),
            "Biển báo, vạch kẻ đường",
            "Theo hình, tên hoặc mã",
        ));
    }
    let mut s = String::from(
        r#"<h1>Tra bảng</h1><p class="lede">Các bảng hay tra trong văn bản pháp luật: gõ tên hoặc mã là tới đúng dòng, kèm văn bản gốc để đối chiếu.</p><div class="gt-nhom tb-nhom">"#,
    );
    for (d, ten, ta) in o {
        let _ = write!(
            s,
            r#"<a href="{}{d}"><span><b>{ten}</b><small>{ta}</small></span></a>"#,
            app.base
        );
    }
    s.push_str(r#"</div><h2 class="sec">Công cụ tính</h2>"#);
    s.push_str(&super::tinh::cac_o(app));
    s.push_str(r#"<p class="soan-ft">Văn bản khác có bảng dài cũng có ô "Tra trong bảng" ở đầu trang văn bản.</p>"#);
    Some(layout(
        app,
        Page {
            title: "Tra bảng",
            q: "",
            cur: "tra-bang",
            hero: None,
            body: s,
            desc: "Tra lương tối thiểu theo xã phường, thuế suất theo mã hàng, danh mục hóa chất, phòng cháy chữa cháy.".into(),
            canon: Some(DUONG.into()),
        },
    ))
}

pub fn trang(app: &App, n: &Nhom, q: &str) -> Result<String> {
    let goc = super::search::load_doc(&app.data_root, n.goc)?;
    let mut s = format!(
        r#"{}<h1>{}</h1><p class="lede">Tra trong <a href="{b}/van-ban/{}">{} {}</a> và các văn bản sửa đổi còn hiệu lực trong kho.</p>"#,
        duong_dan(app, n.ten),
        n.ten,
        esc(&goc.id),
        esc(&goc.loai),
        esc(&goc.so_ky_hieu),
        b = app.base,
    );
    if goc.tinh_trang == "het_hieu_luc" {
        s.push_str(r#"<div class="warn het"><div><b>Văn bản gốc của bảng này đã hết hiệu lực.</b> Hãy tìm văn bản thay thế trước khi dùng số liệu.</div></div>"#);
    }
    let _ = write!(
        s,
        r#"<form class="gt-f" action="{}{DUONG}/{}" method="get" role="search" aria-label="{}"><input type="search" name="q" value="{}" placeholder="Ví dụ: {}" aria-label="{}"><button>Tìm trong bảng</button></form><p class="tb-luu">{}</p>"#,
        app.base,
        n.khoa,
        n.ten,
        esc(q),
        n.vi_du.join(", "),
        n.ta,
        n.luu_y
    );
    // Văn bản sửa đổi trước (mới nhất đầu tiên), văn bản gốc sau cùng.
    let mut sua: Vec<&CatItem> = goc
        .bi_tac_dong
        .iter()
        .filter(|x| x.loai == "sua_doi")
        .filter_map(|x| muc(app, x.id.as_deref()?))
        .filter(|c| c.tinh_trang != "het_hieu_luc")
        .collect();
    sua.sort_by_key(|c| std::cmp::Reverse(c.ngay_hieu_luc));
    sua.dedup_by(|a, b| a.id == b.id);
    if q.is_empty() {
        s.push_str(r#"<nav class="gt-loc" aria-label="Ví dụ">"#);
        for v in n.vi_du {
            let _ = write!(
                s,
                r#"<a class="pill" lang="vi" href="{}{DUONG}/{}?q={}">{v}</a>"#,
                app.base,
                n.khoa,
                qs(v)
            );
        }
        s.push_str("</nav>");
        if !sua.is_empty() {
            s.push_str(r#"<h2 class="sec">Văn bản sửa đổi được tra cùng</h2><ul class="gt-cd">"#);
            for c in &sua {
                let _ = write!(
                    s,
                    r#"<li><a href="{}/van-ban/{}">{}</a>{}: <span data-ten>{}</span></li>"#,
                    app.base,
                    esc(&c.id),
                    esc(&c.so_ky_hieu),
                    c.ngay_hieu_luc
                        .map(|d| format!(", hiệu lực từ {}", vn_date(&d)))
                        .unwrap_or_default(),
                    esc(&super::html::ten_gon(c))
                );
            }
            s.push_str("</ul>");
        }
    } else {
        let (mut tong, mut khong_dong) = (0, vec![]);
        let mut kq = String::new();
        let mut xem = |d: &crate::build::VanBan, la_goc: bool| {
            let (so, h) = bang::khop(app, d, q, MOI_VB).unwrap_or_default();
            if so == 0 {
                if !la_goc {
                    khong_dong.push((d.id.clone(), d.so_ky_hieu.clone()));
                }
                return;
            }
            tong += so;
            let _ = write!(
                kq,
                r#"<h2 class="sec">{} <small class="tb-n">{}{}, {} dòng khớp</small></h2><div class="body">{h}</div>"#,
                esc(&d.so_ky_hieu),
                if la_goc {
                    "văn bản gốc"
                } else {
                    "văn bản sửa đổi"
                },
                d.ngay_hieu_luc
                    .map(|x| format!(", hiệu lực từ {}", vn_date(&x)))
                    .unwrap_or_default(),
                crate::build::fmt_num(so)
            );
            if so > MOI_VB {
                let _ = write!(
                    kq,
                    r#"<p><a class="pill" href="{}/van-ban/{}/bang?q={}">Xem đủ {} dòng</a></p>"#,
                    app.base,
                    esc(&d.id),
                    qs(q),
                    crate::build::fmt_num(so)
                );
            }
        };
        for c in &sua {
            xem(&super::search::load_doc(&app.data_root, &c.id)?, false);
        }
        xem(&goc, true);
        if tong == 0 {
            let _ = write!(
                s,
                r#"<p class="empty">Không có dòng nào chứa đủ các từ này. Thử bỏ bớt từ, gõ mã ngắn hơn hoặc <a href="{}/tim?q={}">tìm "{}" trong toàn bộ văn bản</a>.</p>"#,
                app.base,
                qs(q),
                esc(q)
            );
        }
        s.push_str(&kq);
        if !khong_dong.is_empty() {
            let v: Vec<String> = khong_dong
                .iter()
                .map(|(id, so)| {
                    format!(
                        r#"<a href="{}/van-ban/{}">{}</a>"#,
                        app.base,
                        esc(id),
                        esc(so)
                    )
                })
                .collect();
            let _ = write!(
                s,
                r#"<p class="tb-luu">Không có dòng khớp trong bảng của các văn bản sửa đổi: <span translate="no">{}</span>. Các văn bản này có thể sửa bằng lời ở phần điều khoản.</p>"#,
                v.join(", ")
            );
        }
    }
    if n.khoa == "thue-xuat-nhap-khau" {
        s.push_str(&hiep_dinh(app, q));
    }
    s.push_str(r#"<p class="soan-ft">Bảng tách tự động từ file gốc, có thể lệch cột ở ô gộp. Khi cần căn cứ pháp lý, hãy mở văn bản và đối chiếu bản gốc.</p>"#);
    Ok(layout(
        app,
        Page {
            title: n.ten,
            q: "",
            cur: "tra-bang",
            hero: None,
            body: s,
            desc: format!("{}: {}.", n.ten, n.ta),
            canon: Some(format!("{DUONG}/{}", n.khoa)),
        },
    ))
}

/// Biểu thuế riêng của từng hiệp định: mở thẳng ô tra của nghị định đó.
fn hiep_dinh(app: &App, q: &str) -> String {
    let mut v: Vec<(&str, &CatItem)> = app
        .catalog
        .iter()
        .filter(|c| c.tinh_trang != "het_hieu_luc" && c.so_ky_hieu.ends_with("/NĐ-CP"))
        .filter_map(|c| {
            let t = c.trich_yeu.trim_end_matches('.');
            let dau = t.to_lowercase();
            (dau.starts_with("biểu thuế") && dau.contains("ưu đãi đặc biệt"))
                .then(|| t.split_once("để thực hiện "))
                .flatten()
                .map(|x| (x.1, c))
        })
        .collect();
    if v.is_empty() {
        return String::new();
    }
    v.sort_by_key(|x| gap(x.0));
    let mut s = format!(
        r#"<details class="gt-ds"{}><summary>Biểu thuế theo hiệp định thương mại ({})</summary><ul class="gt-cd">"#,
        if q.is_empty() { "" } else { " open" },
        v.len()
    );
    for (t, c) in v {
        let _ = write!(
            s,
            r#"<li><a data-ten href="{}/van-ban/{}/bang{}">{}</a> ({})</li>"#,
            app.base,
            esc(&c.id),
            if q.is_empty() {
                String::new()
            } else {
                format!("?q={}", qs(q))
            },
            esc(t),
            esc(&c.so_ky_hieu)
        );
    }
    s.push_str("</ul></details>");
    s
}

/// Dòng dẫn ở trang kết quả tìm: câu có mã CAS, mã hàng hoặc hỏi thuế xuất nhập khẩu.
pub fn the_tim(app: &App, q: &str) -> String {
    static CAS: OnceLock<Regex> = OnceLock::new();
    static HS: OnceLock<Regex> = OnceLock::new();
    let cas = CAS
        .get_or_init(|| Regex::new(r"(?:^|\s)(\d{2,7}-\d{2}-\d)(?:\s|$)").expect("regex cố định"));
    let hs = HS.get_or_init(|| {
        Regex::new(r"(?:^|\s)(\d{4}\.\d{2}(?:\.\d{2}){0,2}|\d{2}\.\d{2})(?:\s|$)")
            .expect("regex cố định")
    });
    let g = gap(q);
    let (k, tim) = if let Some(c) = cas.captures(q) {
        ("hoa-chat", c[1].to_string())
    } else if g.contains("ma hs")
        || g.contains("thue nhap khau")
        || g.contains("thue xuat khau")
        || (g.contains("thue") && hs.is_match(q))
        || q.split_whitespace().count() == 1 && hs.is_match(q) && q.len() >= 7
    {
        let t = hs.captures(q).map(|c| c[1].to_string());
        ("thue-xuat-nhap-khau", t.unwrap_or_default())
    } else {
        return String::new();
    };
    let Some(n) = nhom(app, k) else {
        return String::new();
    };
    format!(
        r#"<p class="lv-noi"><a href="{}{DUONG}/{k}{}">{}</a></p>"#,
        app.base,
        if tim.is_empty() {
            String::new()
        } else {
            format!("?q={}", qs(&tim))
        },
        if tim.is_empty() {
            format!("Tra bảng: {}", super::giao_thong::thuong_dau(n.ten))
        } else {
            format!(
                "Tra {} trong bảng: {}",
                esc(&tim),
                super::giao_thong::thuong_dau(n.ten)
            )
        }
    )
}
