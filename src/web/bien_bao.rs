//! Tra biển báo và vạch kẻ đường bằng hình: trang `/giao-thong/bien-bao`, trang từng mục và thẻ trên
//! trang kết quả tìm. Hình và lời lấy từ quy chuẩn báo hiệu đường bộ, do `cong-cu bien-bao` tách.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;
use std::path::Path;
use std::sync::OnceLock;

use anyhow::{ensure, Context, Result};
use regex::Regex;
use serde::Deserialize;

use super::giao_thong::{chu_dau, hoa_dau, thuong_dau, tu};
use super::html::{esc, layout, qs, Page};
use super::tu_dien::gap;
use super::App;

pub const FILE: &str = "data/giao-thong/bien-bao.json";
const THU_MUC_HINH: &str = "data/giao-thong/hinh";
pub const DUONG: &str = "/giao-thong/bien-bao";
/// Số hình nhiều nhất của thẻ ở trang kết quả.
const THE_TOI_DA: usize = 6;
const CACH_GOI: &str = include_str!("goi-bien-bao.txt");

#[derive(Deserialize)]
pub struct Hinh {
    /// Mã biển, vd. "P.123a"; trống khi hình không mang mã (vạch kẻ, hình minh họa).
    pub ma: String,
    pub chu: String,
    pub file: String,
    pub rong: u32,
    pub cao: u32,
}

#[derive(Deserialize)]
pub struct Muc {
    pub so: String,
    pub loai: String,
    pub can: String,
    pub tieu_de: String,
    pub noi: Vec<String>,
    pub hinh: Vec<Hinh>,
    /// Mục có bảng số liệu mà trang không chép lại.
    #[serde(default)]
    pub bang: bool,
    #[serde(default)]
    pub ten: BTreeMap<String, String>,
    #[serde(default)]
    pub ta: BTreeMap<String, String>,
    #[serde(default)]
    pub ghi_chu: String,
}

#[derive(Deserialize)]
struct Tep {
    quy_chuan: String,
    id: String,
    so_ky_hieu: String,
    url: String,
    muc: Vec<Muc>,
}

/// Một ô tra được: một mã biển, hoặc một mục không có mã (vạch kẻ).
struct O {
    muc: usize,
    hinh: Option<usize>,
    ma: String,
    ten: String,
    ta: String,
    nhom: &'static str,
    t_ten: Vec<String>,
    t_ta: Vec<String>,
}

pub struct Bo {
    tep: Tep,
    o: Vec<O>,
    /// Từ trong lời giải thích của từng mục.
    t_noi: Vec<HashSet<String>>,
    khoa: HashMap<String, usize>,
    /// Mã viết thường, gập dấu -> mục.
    ma: HashMap<String, usize>,
    file: HashSet<String>,
}

/// Nhóm: khóa, tên, tiền tố mã, lời tả ngắn.
const NHOM: [(&str, &str, &str, &str); 7] = [
    ("cam", "Biển báo cấm", "P, DP", "Điều không được làm"),
    (
        "nguy-hiem",
        "Biển báo nguy hiểm",
        "W",
        "Cảnh báo phía trước",
    ),
    ("hieu-lenh", "Biển hiệu lệnh", "R", "Điều phải làm theo"),
    ("chi-dan", "Biển chỉ dẫn", "I", "Hướng đi, địa điểm"),
    (
        "cao-toc",
        "Biển trên đường cao tốc",
        "IE",
        "Lối vào, lối ra, trạm dừng",
    ),
    ("phu", "Biển phụ", "S", "Ghi thêm dưới biển chính"),
    (
        "vach",
        "Vạch kẻ đường",
        "Vạch",
        "Vạch trên mặt đường, cọc, hàng rào",
    ),
];

/// Mã biển đứng đầu -> nhóm lỗi ở trang mức phạt (`loi-giao-thong.txt`).
const PHAT: [(&str, &str); 24] = [
    ("P.101", "duong-cam"),
    ("P.102", "nguoc-chieu"),
    ("P.103", "duong-cam"),
    ("P.104", "duong-cam"),
    ("P.105", "duong-cam"),
    ("P.106", "duong-cam"),
    ("P.107", "duong-cam"),
    ("P.115", "qua-tai"),
    ("P.116", "qua-tai"),
    ("P.117", "qua-tai"),
    ("P.118", "qua-tai"),
    ("P.119", "qua-tai"),
    ("P.123", "quay-dau"),
    ("P.124", "quay-dau"),
    ("P.125", "vuot-xe"),
    ("P.126", "vuot-xe"),
    ("P.127", "toc-do"),
    ("P.130", "dung-do"),
    ("P.131", "dung-do"),
    ("W.209", "den-do"),
    ("R.411", "lan-duong"),
    ("R.412", "lan-duong"),
    ("R.415", "lan-duong"),
    ("I.407", "nguoc-chieu"),
];

fn khoa(so: &str) -> String {
    let s: String = gap(so)
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    if s.starts_with(|c: char| c.is_ascii_digit()) {
        format!("cao-toc-{s}")
    } else {
        s
    }
}

/// Mã gập dấu, bỏ khoảng trắng: "P.111đ" -> "p.111d" trùng với "P.111d" nên giữ nguyên chữ đ.
fn ma_gap(s: &str) -> String {
    s.to_lowercase().replace(' ', "")
}

pub fn nap(root: &Path) -> Result<Bo> {
    let f = root.join(FILE);
    let tep: Tep = serde_json::from_slice(
        &std::fs::read(&f).with_context(|| format!("đọc {}", f.display()))?,
    )?;
    let mut b = Bo {
        o: vec![],
        t_noi: vec![],
        khoa: HashMap::new(),
        ma: HashMap::new(),
        file: HashSet::new(),
        tep,
    };
    for (i, m) in b.tep.muc.iter().enumerate() {
        ensure!(
            b.khoa.insert(khoa(&m.so), i).is_none(),
            "hai mục cùng số {}",
            m.so
        );
        b.t_noi.push(m.noi.iter().flat_map(|n| tu(n)).collect());
        let mut da = HashSet::new();
        for (j, h) in m.hinh.iter().enumerate() {
            ensure!(
                h.file.strip_suffix(".webp").is_some_and(|t| t
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c))),
                "tên hình lạ {}",
                h.file
            );
            b.file.insert(h.file.clone());
            if h.ma.is_empty() || !da.insert(&h.ma) {
                continue;
            }
            b.ma.entry(ma_gap(&h.ma)).or_insert(i);
            let ten = m
                .ten
                .get(&h.ma)
                .cloned()
                .unwrap_or_else(|| m.tieu_de.clone());
            let ta = m.ta.get(&h.ma).cloned().unwrap_or_default();
            b.o.push(O {
                muc: i,
                hinh: Some(j),
                ma: h.ma.clone(),
                nhom: match h.ma.split('.').next().unwrap_or("") {
                    "P" | "DP" => "cam",
                    "W" => "nguy-hiem",
                    "R" => "hieu-lenh",
                    "I" => "chi-dan",
                    "IE" => "cao-toc",
                    _ => "phu",
                },
                t_ten: tu(&ten),
                t_ta: tu(&ta),
                ten,
                ta,
            });
        }
        if m.loai == "vach" {
            if let Some(so) = m.so.strip_prefix("Vạch ") {
                b.ma.insert(format!("vach{so}"), i);
            }
            b.o.push(O {
                muc: i,
                hinh: (!m.hinh.is_empty()).then_some(0),
                ma: m.so.clone(),
                ten: m.tieu_de.clone(),
                ta: String::new(),
                nhom: "vach",
                t_ten: tu(&m.tieu_de),
                t_ta: vec![],
            });
        }
    }
    Ok(b)
}

impl Bo {
    /// Đường dẫn file hình khi tên có trong bộ; tên khác (kể cả "../") thì không.
    pub fn hinh(&self, root: &Path, ten: &str) -> Option<std::path::PathBuf> {
        self.file
            .contains(ten)
            .then(|| root.join(THU_MUC_HINH).join(ten))
    }

    /// Đường dẫn các trang cho sitemap.
    pub fn trang_con(&self) -> impl Iterator<Item = String> + '_ {
        NHOM.iter().map(|n| format!("{DUONG}?nhom={}", n.0)).chain(
            self.tep
                .muc
                .iter()
                .map(|m| format!("{DUONG}/{}", khoa(&m.so))),
        )
    }
}

/// Câu gõ đã hiểu: mã biển nêu trong câu, các từ còn lại để so với tên.
struct Cau {
    ma: Vec<String>,
    tu: Vec<String>,
    /// Câu nói rõ là hỏi biển báo hoặc vạch kẻ.
    ro: bool,
    /// Câu mở đầu bằng chữ "biển": có thể là biển báo, cũng có thể là "biển Đông".
    bien: bool,
}

fn cach_goi() -> &'static [(Vec<String>, Vec<String>)] {
    static C: OnceLock<Vec<(Vec<String>, Vec<String>)>> = OnceLock::new();
    C.get_or_init(|| {
        CACH_GOI
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| l.split_once('='))
            .map(|(a, b)| (tu(a), tu(b)))
            .collect()
    })
}

/// So hai từ: gõ có dấu thì so cả dấu, gõ không dấu thì so không dấu.
fn bang(go: &str, goc: &str, co_dau: bool) -> bool {
    if co_dau {
        chu_dau(go) == chu_dau(goc)
    } else {
        go == gap(goc)
    }
}

fn vi_tri(v: &[String], cum: &[String], co_dau: bool) -> Option<usize> {
    if cum.is_empty() || cum.len() > v.len() {
        return None;
    }
    (0..=v.len() - cum.len()).find(|&i| {
        cum.iter()
            .enumerate()
            .all(|(j, w)| bang(&v[i + j], w, co_dau))
    })
}

fn hieu(b: &Bo, q: &str) -> Cau {
    static MA: OnceLock<Regex> = OnceLock::new();
    let r = MA.get_or_init(|| {
        Regex::new(
            r"\b(?:(dp|ie|p|w|r|i|s)\s*[.\-]?\s*|bien\s+(?:bao\s+)?(?:so\s+)?)(\d{3})(?:\s*([a-z]))?\b|\bvach\s+(?:so\s+)?(\d\.\d{1,2})\b|\b([sr]\.[ghe],\d{1,2}[a-d]?)\b",
        )
        .expect("regex cố định")
    });
    let g = gap(q);
    let mut ma: Vec<String> = vec![];
    let mut con = g.clone();
    for c in r.captures_iter(&g) {
        let mut ra: Vec<String> = vec![];
        if let Some(v) = c.get(4) {
            ra.push(format!("vach{}", v.as_str()));
        } else if let Some(v) = c.get(5) {
            ra.push(v.as_str().into());
        } else {
            let so = &c[2];
            let chu = c.get(3).map_or("", |m| m.as_str());
            let dau: &[&str] = match c.get(1) {
                Some(m) => &[m.as_str()],
                None => &["p", "dp", "w", "r", "i", "ie", "s"],
            };
            let co = |duoi: &str| -> Vec<String> {
                dau.iter()
                    .map(|d| format!("{d}.{so}{duoi}"))
                    .filter(|m| b.ma.contains_key(m))
                    .collect()
            };
            if !chu.is_empty() {
                ra = co(chu);
            }
            if ra.is_empty() {
                ra = co("");
            }
            if ra.is_empty() {
                // "P.123" không có chữ: mọi biển của bộ.
                ra =
                    b.o.iter()
                        .map(|o| ma_gap(&o.ma))
                        .filter(|m| {
                            dau.iter().any(|d| {
                                m.strip_prefix(&format!("{d}.{so}"))
                                    .is_some_and(|x| x.chars().count() == 1)
                            })
                        })
                        .collect();
            }
        }
        ra.retain(|m| b.ma.contains_key(m));
        if !ra.is_empty() {
            con = con.replacen(&c[0], " ", 1);
        }
        ma.extend(ra);
    }
    if !ma.is_empty() {
        // Đã nêu mã thì mã quyết định, chữ đi kèm chỉ là lời hỏi.
        return Cau {
            ma,
            tu: vec![],
            ro: true,
            bien: false,
        };
    }
    let mut v = tu(q);
    let co_dau = v.iter().any(|w| !w.is_ascii());
    for (a, thay) in cach_goi() {
        if let Some(i) = vi_tri(&v, a, co_dau) {
            v.splice(
                i..i + a.len(),
                thay.iter().map(|w| if co_dau { w.clone() } else { gap(w) }),
            );
        }
    }
    let (mut ro, mut bien) = (false, false);
    let mut bo = |v: &mut Vec<String>, cum: &str, ra_ro: bool| {
        while let Some(i) = vi_tri(v, &tu(cum), co_dau) {
            v.drain(i..i + tu(cum).len());
            ro |= ra_ro;
        }
    };
    bo(&mut v, "biển báo", true);
    bo(&mut v, "biển hiệu", true);
    for c in [
        "là gì",
        "ý nghĩa",
        "có nghĩa",
        "nghĩa là",
        "như thế nào",
        "trông",
        "hình ảnh",
        "hình",
        "của",
        "kẻ đường",
    ] {
        bo(&mut v, c, false);
    }
    // "Biển số" là biển số xe, "biển Đông" là biển: chỉ bỏ chữ "biển" khi đứng trước chữ có trong tên biển báo.
    if v.len() > 1 && bang(&v[0], "biển", co_dau) && !bang(&v[1], "số", co_dau) {
        v.remove(0);
        bien = true;
    }
    if vi_tri(&v, &["vạch".to_string()], co_dau).is_some() {
        ro = true;
    }
    Cau {
        ma,
        tu: v,
        ro,
        bien,
    }
}

struct Trung<'a> {
    o: Vec<&'a O>,
    /// Các từ chỉ gặp trong lời giải thích, không có trong tên.
    trong_loi: bool,
}

fn tim<'a>(b: &'a Bo, c: &Cau, nhom: &str) -> Trung<'a> {
    let hop = |o: &&O| nhom.is_empty() || o.nhom == nhom;
    if !c.ma.is_empty() {
        let v: Vec<&O> =
            b.o.iter()
                .filter(hop)
                .filter(|o| c.ma.contains(&gap(&ma_gap(&o.ma))) || c.ma.contains(&ma_gap(&o.ma)))
                .collect();
        return Trung {
            o: v,
            trong_loi: false,
        };
    }
    if c.tu.is_empty() {
        return Trung {
            o: b.o.iter().filter(hop).collect(),
            trong_loi: false,
        };
    }
    let co_dau = c.tu.iter().any(|w| !w.is_ascii());
    let co = |v: &[String], w: &str| v.iter().any(|x| bang(w, x, co_dau));
    let mut d: Vec<(i32, &O)> =
        b.o.iter()
            .filter(hop)
            .filter(|o| c.tu.iter().all(|w| co(&o.t_ten, w) || co(&o.t_ta, w)))
            .map(|o| {
                let ten = c.tu.iter().filter(|w| co(&o.t_ten, w)).count() as i32;
                let lien = i32::from(
                    o.t_ten
                        .windows(c.tu.len())
                        .any(|x| x.iter().zip(&c.tu).all(|(a, w)| bang(w, a, co_dau))),
                );
                // "Hết ...", "Kết thúc ..." đứng sau biển bắt đầu, trừ khi câu hỏi đúng chữ đó.
                let het = i32::from(
                    o.t_ten
                        .first()
                        .is_some_and(|w| ["het", "ket"].contains(&gap(w).as_str()))
                        && !c
                            .tu
                            .iter()
                            .any(|w| ["het", "ket"].contains(&gap(w).as_str())),
                );
                (ten * 10 + lien * 40 - het * 8 - o.t_ten.len() as i32, o)
            })
            .collect();
    if !d.is_empty() {
        d.sort_by_key(|x| -x.0);
        return Trung {
            o: d.into_iter().map(|x| x.1).collect(),
            trong_loi: false,
        };
    }
    let trong: Vec<bool> = b
        .t_noi
        .iter()
        .map(|t| c.tu.iter().all(|w| t.iter().any(|x| bang(w, x, co_dau))))
        .collect();
    Trung {
        o: b.o.iter().filter(hop).filter(|o| trong[o.muc]).collect(),
        trong_loi: true,
    }
}

fn anh(app: &App, h: &Hinh, mo_ta: &str, lazy: bool) -> String {
    format!(
        r#"<img src="{}/giao-thong/hinh/{}" width="{}" height="{}" alt="{}"{} decoding="async">"#,
        app.base,
        h.file,
        h.rong,
        h.cao,
        esc(mo_ta),
        if lazy { r#" loading="lazy""# } else { "" }
    )
}

/// Tên hiện trên thẻ; hai biển cùng tên (trái, phải) thì kèm lời tả riêng.
fn the_o(app: &App, b: &Bo, o: &O) -> String {
    let m = &b.tep.muc[o.muc];
    let neo = match o.hinh {
        Some(j) if !m.hinh[j].ma.is_empty() && m.hinh.len() > 1 => format!("#{}", khoa_ma(&o.ma)),
        _ => String::new(),
    };
    format!(
        r#"<li><a href="{}{DUONG}/{}{neo}"><span class="bb-h">{}</span><b class="num">{}</b><span class="bb-t" data-ten>{}</span>{}</a></li>"#,
        app.base,
        khoa(&m.so),
        o.hinh
            .map(|j| anh(app, &m.hinh[j], "", true))
            .unwrap_or_default(),
        esc(&o.ma),
        esc(&o.ten),
        if o.ta.is_empty() {
            String::new()
        } else {
            format!("<small data-ten>{}</small>", esc(&o.ta))
        }
    )
}

fn khoa_ma(ma: &str) -> String {
    ma.to_lowercase()
        .replace('đ', "dd")
        .replace(['.', ',', ' '], "-")
}

fn nguon(app: &App, b: &Bo) -> String {
    let t = &b.tep;
    if app.ids.contains(&t.id) {
        format!(
            r#"<a href="{}/van-ban/{}">{}</a> (Thông tư {})"#,
            app.base,
            esc(&t.id),
            esc(&t.quy_chuan),
            esc(&t.so_ky_hieu)
        )
    } else {
        format!(
            r#"<a href="{}" rel="noopener">{}</a> (Thông tư {})"#,
            esc(&t.url),
            esc(&t.quy_chuan),
            esc(&t.so_ky_hieu)
        )
    }
}

fn het(app: &App, b: &Bo) -> bool {
    app.by_id
        .get(&b.tep.id)
        .is_some_and(|&i| app.catalog[i].tinh_trang == "het_hieu_luc")
}

fn canh_bao(app: &App, b: &Bo) -> String {
    if !het(app, b) {
        return String::new();
    }
    format!(
        r#"<div class="warn het"><div><b>Quy chuẩn này đã hết hiệu lực.</b> Hình và ý nghĩa bên dưới theo {}, có thể khác quy chuẩn đang áp dụng.</div></div>"#,
        esc(&b.tep.quy_chuan)
    )
}

/// Thẻ nối hai trang tra cứu giao thông.
pub fn chuyen(app: &App, dang: &str) -> String {
    if app.muc_phat.is_none() || app.bien_bao.is_none() {
        return String::new();
    }
    let mut s = String::from(r#"<nav class="gt-tab" aria-label="Tra cứu giao thông">"#);
    for (d, t) in [
        (super::giao_thong::DUONG, "Mức phạt"),
        (DUONG, "Biển báo, vạch kẻ"),
    ] {
        let _ = write!(
            s,
            r#"<a href="{}{d}"{}>{t}</a>"#,
            app.base,
            if d == dang {
                r#" aria-current="page""#
            } else {
                ""
            }
        );
    }
    s.push_str("</nav>");
    s
}

/// Thẻ biển báo ở trang kết quả tìm: khi câu nêu mã, nói rõ "biển báo", hoặc trùng cả tên biển.
pub fn the_tim(app: &App, q: &str) -> String {
    let Some(b) = &app.bien_bao else {
        return String::new();
    };
    if het(app, b) {
        return String::new();
    }
    let c = hieu(b, q);
    if c.ma.is_empty() && c.tu.is_empty() {
        return String::new();
    }
    let t = tim(b, &c, "");
    let mut v = t.o;
    if t.trong_loi || v.is_empty() {
        return String::new();
    }
    if !c.ro {
        let co_dau = c.tu.iter().any(|w| !w.is_ascii());
        v.retain(|o| {
            let dau = o.t_ten.len() >= c.tu.len()
                && c.tu.iter().zip(&o.t_ten).all(|(w, a)| bang(w, a, co_dau));
            dau && (c.bien
                || (["cam", "hieu-lenh"].contains(&o.nhom)
                    && c.tu.len() >= 3
                    && o.t_ten.len() == c.tu.len()))
        });
        if v.is_empty() {
            return String::new();
        }
    }
    let mut s = format!(
        r#"<section class="kd soan">{}<div class="kd-n">"#,
        super::html::dau_muc(super::html::DM_TL, "Biển báo, vạch kẻ đường", "")
    );
    let _ = write!(
        s,
        r#"<h3 data-ten>{}</h3><div class="soan-n"><ul class="bb">"#,
        if v.len() == 1 {
            esc(&format!("{}: {}", v[0].ma, thuong_dau(&v[0].ten)))
        } else {
            format!("{} biển, vạch khớp câu tìm", v.len())
        }
    );
    for o in v.iter().take(THE_TOI_DA) {
        s.push_str(&the_o(app, b, o));
    }
    s.push_str("</ul>");
    if v.len() > THE_TOI_DA {
        let _ = write!(
            s,
            r#"<p><a href="{}{DUONG}?q={}">Xem đủ {} kết quả</a></p>"#,
            app.base,
            qs(q),
            v.len()
        );
    }
    let _ = write!(
        s,
        r#"</div><p class="soan-ft">Hình và tên theo {}.</p></div></section>"#,
        nguon(app, b)
    );
    s
}

fn o_tim(app: &App, q: &str, nhom: &str) -> String {
    let mut s = format!(
        r#"<form class="gt-f" action="{}{DUONG}" method="get" role="search" aria-label="Tra biển báo, vạch kẻ"><input type="search" name="q" value="{}" placeholder="Ví dụ: cấm rẽ trái, P.123" aria-label="Tên hoặc mã biển báo, vạch kẻ">{}<button>Tra biển báo</button></form><nav class="gt-loc" aria-label="Nhóm biển báo">"#,
        app.base,
        esc(q),
        if nhom.is_empty() {
            String::new()
        } else {
            format!(r#"<input type="hidden" name="nhom" value="{nhom}">"#)
        }
    );
    let cau = if q.is_empty() {
        String::new()
    } else {
        format!("q={}", qs(q))
    };
    let cur = |c: bool| if c { r#" aria-current="true""# } else { "" };
    let _ = write!(
        s,
        r#"<a class="pill" href="{}{DUONG}{}{cau}"{}>Tất cả</a>"#,
        app.base,
        if cau.is_empty() { "" } else { "?" },
        cur(nhom.is_empty())
    );
    for (k, ten, ..) in NHOM {
        let _ = write!(
            s,
            r#"<a class="pill" href="{}{DUONG}?{cau}{}nhom={k}"{}>{ten}</a>"#,
            app.base,
            if cau.is_empty() { "" } else { "&amp;" },
            cur(nhom == k)
        );
    }
    s.push_str("</nav>");
    s
}

/// Trang danh sách: chưa chọn gì thì hiện các nhóm, có câu tìm hoặc nhóm thì hiện lưới hình.
pub fn trang(app: &App, q: &str, nhom: &str) -> Option<String> {
    let b = app.bien_bao.as_ref()?;
    let n = NHOM.iter().find(|n| n.0 == nhom);
    let nhom = n.map_or("", |n| n.0);
    let bien = b.o.iter().filter(|o| o.nhom != "vach").count();
    let vach = b.o.len() - bien;
    let mut s = format!(
        r#"{}<h1>Biển báo và vạch kẻ đường</h1><p class="lede">Tra {bien} biển báo và {vach} mục về vạch kẻ bằng hình, theo tên hoặc mã. Hình và ý nghĩa lấy từ {}.</p>{}{}"#,
        chuyen(app, DUONG),
        nguon(app, b),
        canh_bao(app, b),
        o_tim(app, q, nhom)
    );
    if q.is_empty() && nhom.is_empty() {
        s.push_str(r#"<h2 class="sec">Chọn nhóm</h2><ul class="bb-nhom">"#);
        for (k, ten, dau, ta) in NHOM {
            let v: Vec<&O> = b.o.iter().filter(|o| o.nhom == k).collect();
            let _ = write!(
                s,
                r#"<li><a href="{}{DUONG}?nhom={k}"><span class="bb-m">"#,
                app.base
            );
            // Bốn hình rải đều trong nhóm.
            for o in v.iter().step_by((v.len() / 4).max(1)).take(4) {
                if let Some(j) = o.hinh {
                    let _ = write!(
                        s,
                        "<span>{}</span>",
                        anh(app, &b.tep.muc[o.muc].hinh[j], "", true)
                    );
                }
            }
            let _ = write!(
                s,
                r#"</span><b>{ten}</b><small>{ta}. {}<span class="num">{}</span> {}</small></a></li>"#,
                if dau == "Vạch" {
                    String::new()
                } else {
                    format!("Mã {dau}, ")
                },
                v.len(),
                if k == "vach" { "mục" } else { "biển" }
            );
        }
        s.push_str("</ul>");
    } else {
        let c = hieu(b, q);
        let t = tim(b, &c, nhom);
        if t.o.is_empty() {
            let _ = write!(
                s,
                r#"<p class="empty">Không có biển báo hay vạch kẻ nào khớp. Thử bỏ bớt từ, xem theo nhóm ở trên hoặc <a href="{}/tim?q={}">tìm "{}" trong toàn bộ văn bản</a>.</p>"#,
                app.base,
                qs(q),
                esc(q)
            );
        } else {
            let _ = write!(
                s,
                r#"<p class="gt-dem" role="status"><b class="num">{}</b> {}{}</p><ul class="bb">"#,
                t.o.len(),
                if t.trong_loi {
                    "biển, vạch có nhắc các từ này trong phần giải thích, không có trong tên"
                } else if nhom.is_empty() {
                    "biển, vạch"
                } else if nhom == "vach" {
                    "mục"
                } else {
                    "biển"
                },
                n.map(|n| format!(" trong nhóm \"{}\"", n.1))
                    .unwrap_or_default()
            );
            for o in &t.o {
                s.push_str(&the_o(app, b, o));
            }
            s.push_str("</ul>");
        }
    }
    let tieu = match n {
        Some(n) => format!("{}: hình và ý nghĩa", n.1),
        None => "Biển báo và vạch kẻ đường".into(),
    };
    Some(layout(
        app,
        Page {
            title: &tieu,
            q: "",
            cur: "giao-thong",
            hero: None,
            body: s,
            desc: format!(
                "{tieu} theo {}: hình, mã, ý nghĩa và mục quy định.",
                b.tep.quy_chuan
            ),
            canon: q.is_empty().then(|| {
                if nhom.is_empty() {
                    DUONG.to_string()
                } else {
                    format!("{DUONG}?nhom={nhom}")
                }
            }),
        },
    ))
}

/// Tiêu đề mục, bỏ chữ "Biển số P.101" khi mục chỉ có một biển vì mã đã hiện cạnh hình.
fn tieu_muc(m: &Muc) -> String {
    let mut ds: Vec<(&str, &str)> = vec![];
    for h in &m.hinh {
        if let Some(t) = m.ten.get(&h.ma) {
            if !ds.iter().any(|d| d.1 == t) {
                ds.push((&h.ma, t));
            }
        }
    }
    match ds.as_slice() {
        [(_, t)] => (*t).to_string(),
        [(_, a), (_, c)] => format!("{a}; {}", thuong_dau(c)),
        _ if m.loai == "vach" && m.so.starts_with("Vạch") => {
            format!("{}: {}", m.so, thuong_dau(&m.tieu_de))
        }
        [] => m.tieu_de.clone(),
        _ => {
            let bo = m
                .hinh
                .iter()
                .find(|h| !h.ma.is_empty())
                .map_or("", |h| h.ma.as_str());
            format!(
                "Bộ biển {}",
                bo.trim_end_matches(|c: char| c.is_lowercase())
            )
        }
    }
}

/// Nối các mã biển nhắc trong lời giải thích tới mục của biển đó.
fn noi_ma(app: &App, b: &Bo, s: &str, dang: usize) -> String {
    static MA: OnceLock<Regex> = OnceLock::new();
    let r = MA.get_or_init(|| {
        Regex::new(r"\b(?:DP|IE|P|W|R|I|S)\.\d{3}[a-zđ]?\b|\b[Vv]ạch \d\.\d{1,2}\b")
            .expect("regex cố định")
    });
    r.replace_all(&esc(s), |c: &regex::Captures| {
        let m = ma_gap(&c[0]).replace("vạch", "vach");
        let i = b.ma.get(&m).or_else(|| b.ma.get(&format!("{m}a")));
        match i {
            Some(&i) if i != dang => format!(
                r#"<a href="{}{DUONG}/{}">{}</a>"#,
                app.base,
                khoa(&b.tep.muc[i].so),
                &c[0]
            ),
            _ => c[0].to_string(),
        }
    })
    .into_owned()
}

/// Trang một mục của quy chuẩn: mọi hình, ý nghĩa đầy đủ, nơi quy định.
pub fn mot_muc(app: &App, k: &str) -> Option<String> {
    let b = app.bien_bao.as_ref()?;
    let &i = b.khoa.get(k)?;
    let m = &b.tep.muc[i];
    let nhom = b.o.iter().find(|o| o.muc == i).map_or("phu", |o| o.nhom);
    let n = NHOM.iter().find(|n| n.0 == nhom)?;
    let tieu = tieu_muc(m);
    let can = match m.loai.as_str() {
        "cao-toc" => format!("Khoản {} Điều 47", m.can),
        "vach" => format!("Mục {} Phụ lục G", m.can),
        _ => format!("Mục {} Phụ lục {}", m.can, &m.can[..1]),
    };
    let mut s = format!(
        r#"{}<p class="bb-ve"><a href="{}{DUONG}?nhom={nhom}">{}</a></p><h1 data-ten>{}</h1>{}"#,
        chuyen(app, DUONG),
        app.base,
        n.1,
        esc(&tieu),
        canh_bao(app, b)
    );
    if !m.hinh.is_empty() {
        let _ = write!(
            s,
            r#"<div class="bb-to{}">"#,
            if m.loai == "vach" { " bb-vach" } else { "" }
        );
        let mut da = HashSet::new();
        for (j, h) in m.hinh.iter().enumerate() {
            let ten = m.ten.get(&h.ma).map_or("", |t| t.as_str());
            let mo_ta = match (h.ma.is_empty(), ten.is_empty()) {
                (false, false) => format!("Biển {}: {}", h.ma, thuong_dau(ten)),
                (false, true) => format!("Biển {}: {}", h.ma, thuong_dau(&m.tieu_de)),
                _ if !h.chu.is_empty() => h.chu.clone(),
                _ => m.tieu_de.clone(),
            };
            let id = if !h.ma.is_empty() && da.insert(&h.ma) {
                format!(r#" id="{}""#, khoa_ma(&h.ma))
            } else {
                String::new()
            };
            let cap = if h.ma.is_empty() {
                format!("<span data-ten>{}</span>", esc(&h.chu))
            } else {
                format!(
                    r#"<b class="num">{}</b>{}{}"#,
                    esc(&h.ma),
                    if ten.is_empty() || ten == tieu {
                        String::new()
                    } else {
                        format!("<span data-ten>{}</span>", esc(ten))
                    },
                    m.ta.get(&h.ma)
                        .map(|t| format!("<small data-ten>{}</small>", esc(t)))
                        .unwrap_or_default()
                )
            };
            let _ = write!(
                s,
                r#"<figure{id}><a class="bb-h" href="{}/giao-thong/hinh/{}">{}</a><figcaption>{cap}</figcaption></figure>"#,
                app.base,
                h.file,
                anh(app, h, &mo_ta, j > 3)
            );
        }
        s.push_str("</div>");
    }
    s.push_str(r#"<h2 class="sec">Quy định trong quy chuẩn</h2><div class="bb-noi" lang="vi">"#);
    if m.loai == "vach" && !m.so.starts_with("Vạch") {
        // Mục hướng dẫn bố trí: tiêu đề đã nằm ở đầu trang.
    } else if m.loai == "vach" {
        let _ = write!(
            s,
            "<p><b>{}</b></p>",
            esc(&format!("{}: {}.", m.so, thuong_dau(&m.tieu_de)))
        );
    } else {
        let _ = write!(s, "<p><b>{}</b></p>", esc(&m.tieu_de));
    }
    for x in &m.noi {
        let _ = write!(
            s,
            "<p{}>{}</p>",
            if x.starts_with(['-', '+']) {
                r#" class="bb-g""#
            } else {
                ""
            },
            noi_ma(app, b, x, i)
        );
    }
    s.push_str("</div>");
    if m.bang {
        s.push_str("<p>Mục này còn có bảng số liệu trong bản gốc, trang chưa chép lại.</p>");
    }
    if !m.ghi_chu.is_empty() {
        let _ = write!(s, "<p>{}</p>", esc(&m.ghi_chu));
    }
    let _ = write!(
        s,
        r#"<p class="soan-ft">Căn cứ: {}, {}. Chữ và hình tách tự động từ bản Công báo; khi cần căn cứ pháp lý, hãy đối chiếu bản gốc.</p>"#,
        esc(&can),
        nguon(app, b)
    );
    let phat = m
        .hinh
        .iter()
        .find_map(|h| PHAT.iter().find(|p| h.ma.starts_with(p.0)))
        .and_then(|p| super::giao_thong::nhom().iter().find(|x| x.id == p.1))
        .filter(|_| app.muc_phat.is_some());
    if let Some(p) = phat {
        let _ = write!(
            s,
            r#"<p class="bb-phat"><a class="pill" href="{}{}?nhom={}">Mức phạt nhóm "{}"</a></p>"#,
            app.base,
            super::giao_thong::DUONG,
            p.id,
            esc(p.ten)
        );
    }
    let mut ma: Vec<&str> = m
        .hinh
        .iter()
        .map(|h| h.ma.as_str())
        .filter(|x| !x.is_empty())
        .collect();
    ma.dedup();
    let dau = match ma.as_slice() {
        [] => hoa_dau(&tieu),
        [a] => format!("Biển {a}: {}", thuong_dau(&tieu)),
        [a, .., z] => format!("Biển {a} đến {z}: {}", thuong_dau(&tieu)),
    };
    Some(layout(
        app,
        Page {
            title: &dau,
            q: "",
            cur: "giao-thong",
            hero: None,
            body: s,
            desc: format!(
                "{dau}. Hình, ý nghĩa và nơi quy định: {can}, {}.",
                b.tep.quy_chuan
            ),
            canon: Some(format!("{DUONG}/{k}")),
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bo() -> Bo {
        nap(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    /// Mọi hình ghi trong dữ liệu có file, và không có file thừa.
    #[test]
    fn hinh_du_va_khong_thua() {
        let b = bo();
        let d = Path::new(env!("CARGO_MANIFEST_DIR")).join(THU_MUC_HINH);
        let co: HashSet<String> = std::fs::read_dir(d)
            .unwrap()
            .map(|f| f.unwrap().file_name().into_string().unwrap())
            .collect();
        assert_eq!(co, b.file);
        assert!(b.hinh(Path::new("/x"), "../bien-bao.json").is_none());
    }

    /// Câu gõ thật ra đúng biển đứng đầu.
    #[test]
    fn go_ten_hoac_ma_ra_dung_bien() {
        let b = bo();
        let mut sai = vec![];
        for (q, ma) in [
            ("cấm rẽ trái", "P.123a"),
            ("cam re trai", "P.123a"),
            ("cấm quẹo phải", "P.123b"),
            ("P.123a", "P.123a"),
            ("p123b", "P.123b"),
            ("biển báo P.123", "P.123a"),
            ("biển 102 là gì", "P.102"),
            ("biển báo cấm đậu xe", "P.131a"),
            ("cấm dừng xe và đỗ xe", "P.130"),
            ("biển stop", "R.122"),
            ("biển báo trường học", "W.225"),
            ("biển giới hạn tốc độ", "P.127"),
            ("bùng binh", "W.206"),
            ("gờ giảm tốc", "W.221b"),
            ("khu đông dân cư", "R.420"),
            ("vạch 1.1", "Vạch 1.1"),
            ("vạch mắt võng", "Vạch 4.4"),
            ("vạch ngựa vằn", "Vạch 7.3"),
            ("cây xăng", "I.428a"),
            ("chỉ được đi thẳng và rẽ phải", "R.301f"),
        ] {
            let t = tim(&b, &hieu(&b, q), "");
            let co = t.o.first().map_or("", |o| o.ma.as_str());
            if co != ma || t.trong_loi {
                sai.push(format!("{q}: ra {co}, cần {ma}"));
            }
        }
        assert!(sai.is_empty(), "{sai:#?}");
    }

    /// Chữ "biển" không phải lúc nào cũng là biển báo.
    #[test]
    fn bien_khong_phai_bien_bao() {
        let b = bo();
        for (q, ro, bien) in [
            ("biển đông", false, true),
            ("luật biển việt nam", false, false),
            ("biển số xe máy", false, false),
            ("biển báo cấm đỗ xe", true, false),
        ] {
            let c = hieu(&b, q);
            assert_eq!((c.ro, c.bien), (ro, bien), "{q}");
        }
    }

    /// Mã nhóm lỗi nối sang trang mức phạt phải có thật.
    #[test]
    fn nhom_phat_co_that() {
        for (ma, id) in PHAT {
            assert!(
                super::super::giao_thong::nhom().iter().any(|n| n.id == id),
                "{ma}"
            );
        }
    }
}
