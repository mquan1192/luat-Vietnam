//! Tra lương tối thiểu theo địa bàn: tách Phụ lục địa bàn và bảng mức lương của các nghị định
//! "quy định mức lương tối thiểu" trong kho. Nghị định mới vào kho là tự có, không phải sửa mã.

use std::fmt::Write;
use std::path::Path;
use std::sync::OnceLock;

use chrono::NaiveDate;
use regex::Regex;

use super::bang::o_dong;
use super::html::{esc, layout, Page};
use super::tu_dien::gap;
use super::{App, CatItem};
use crate::build::{vn_date, VanBan};

pub const DUONG: &str = "/tra-bang/luong-toi-thieu";
const VUNG: [&str; 4] = ["Vùng I", "Vùng II", "Vùng III", "Vùng IV"];

pub struct DiaBan {
    /// "phường", "xã" hoặc "đặc khu".
    loai: String,
    ten: String,
    vung: usize,
}

pub struct Tinh {
    /// Tên như trong phụ lục, vd. "Thành phố Hải Phòng".
    ten: String,
    dia_ban: Vec<DiaBan>,
    /// Vùng của "các xã, phường còn lại".
    con_lai: Option<usize>,
}

pub struct Nd {
    id: String,
    so: String,
    tu_ngay: NaiveDate,
    /// (tháng, giờ) theo vùng, giữ nguyên chữ số trong nghị định.
    muc: [(String, String); 4],
    tinh: Vec<Tinh>,
}

fn so_vung(s: &str) -> Option<usize> {
    VUNG.iter().position(|v| *v == s.trim())
}

/// "các phường A, B và các xã C; đặc khu D" thành từng địa bàn.
fn tach_dia_ban(s: &str, vung: usize) -> Vec<DiaBan> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        Regex::new(r"(?:^|[,;]?\s+)(?:và\s+)?(?:các\s+)?(phường|xã|đặc khu)\s+")
            .expect("regex cố định")
    });
    let moc: Vec<_> = r.captures_iter(s).collect();
    let mut ra = vec![];
    for (i, c) in moc.iter().enumerate() {
        let (Some(ca), Some(loai)) = (c.get(0), c.get(1)) else {
            continue;
        };
        let het = moc
            .get(i + 1)
            .and_then(|n| n.get(0))
            .map_or(s.len(), |m| m.start());
        for t in s[ca.end()..het].split([',', ';']) {
            for t in t.split(" và ") {
                let t = t.trim().trim_start_matches("và ").trim_end_matches('.');
                if !t.is_empty() {
                    ra.push(DiaBan {
                        loai: loai.as_str().into(),
                        ten: t.into(),
                        vung,
                    });
                }
            }
        }
    }
    ra
}

pub fn tach(d: &VanBan) -> Option<Nd> {
    static T: OnceLock<Regex> = OnceLock::new();
    static V: OnceLock<Regex> = OnceLock::new();
    let r_tinh = T.get_or_init(|| {
        Regex::new(r"^\d+\.\s*((?:Thành phố|Tỉnh) .+?)\.?$").expect("regex cố định")
    });
    let r_vung = V.get_or_init(|| {
        Regex::new(r"^-\s*(Vùng (?:IV|I{1,3})), gồm (.+)$").expect("regex cố định")
    });
    let mut muc: [(String, String); 4] = Default::default();
    for v in d
        .cau_truc
        .iter()
        .flat_map(|n| &n.noi_dung)
        .filter_map(|l| o_dong(l))
    {
        if let [a, b, c] = v[..] {
            if let Some(i) = so_vung(a) {
                muc[i] = (b.into(), c.into());
            }
        }
    }
    if muc.iter().any(|m| m.0.is_empty() || m.1.is_empty()) {
        return None;
    }
    let pl = d
        .cau_truc
        .iter()
        .rfind(|n| matches!(n.kind, crate::structure::Kind::PhuLuc))?;
    // Trang in cắt đoạn giữa chừng: dòng không mở đầu bằng số hay gạch là phần tiếp của dòng trước.
    let mut dong: Vec<String> = vec![];
    for l in &pl.noi_dung {
        let l = l.trim();
        if r_tinh.is_match(l) || l.starts_with('-') || dong.is_empty() {
            dong.push(l.into());
        } else if let Some(c) = dong.last_mut() {
            c.push(' ');
            c.push_str(l);
        }
    }
    let mut tinh: Vec<Tinh> = vec![];
    for l in &dong {
        if let Some(c) = r_tinh.captures(l) {
            tinh.push(Tinh {
                ten: c[1].into(),
                dia_ban: vec![],
                con_lai: None,
            });
        } else if let (Some(c), Some(t)) = (r_vung.captures(l), tinh.last_mut()) {
            let v = so_vung(&c[1])?;
            if c[2].contains("còn lại") {
                t.con_lai = Some(v);
            } else {
                t.dia_ban.extend(tach_dia_ban(&c[2], v));
            }
        }
    }
    if tinh.is_empty() {
        return None;
    }
    Some(Nd {
        id: d.id.clone(),
        so: d.so_ky_hieu.clone(),
        tu_ngay: d.ngay_hieu_luc?,
        muc,
        tinh,
    })
}

/// Câu tìm ở ô tìm chung có hỏi lương tối thiểu: kèm địa danh thì hiện luôn mức của nơi đó.
pub fn the_tim(app: &App, q: &str, nay: NaiveDate) -> String {
    let k = khoa(q);
    if !co(app) || !(k.contains("luong toi thieu") || k.contains("luong vung")) {
        return String::new();
    }
    let ds = dang_dung(&app.luong_vung, nay);
    // Địa danh đứng sau "lương tối thiểu (vùng)", bỏ chữ đệm và năm ở hai đầu.
    let tu: Vec<&str> = q.split_whitespace().collect();
    let sau = tu
        .iter()
        .rposition(|w| ["thieu", "vung"].contains(&khoa(w).as_str()))
        .map_or(0, |i| i + 1);
    let dem = |w: &&str| {
        let k = khoa(w);
        k.bytes().all(|c| c.is_ascii_digit() || c == b'?')
            || [
                "o", "tai", "cua", "nam", "la", "bao", "nhieu", "moi", "nhat",
            ]
            .contains(&k.as_str())
    };
    let bo = |v: &[&str]| -> String {
        let i = v.iter().take_while(|w| dem(w)).count();
        let j = v[i..].iter().rev().take_while(|w| dem(w)).count();
        v[i..v.len() - j].join(" ")
    };
    let noi = bo(&tu[sau..]);
    if ds
        .iter()
        .flat_map(|n| &n.tinh)
        .any(|t| khoa(ten_tinh(&t.ten)) == bo_loai(&noi))
    {
        return format!(
            r#"<p class="lv-noi"><a href="{}{DUONG}?tinh={}">Tra lương tối thiểu theo xã, phường ở {}</a></p>"#,
            app.base,
            super::html::qs(&noi),
            esc(&noi)
        );
    }
    let mut v = if noi.is_empty() {
        vec![]
    } else {
        tim(ds, &noi, "")
    };
    // "Vũng Tàu" gõ không dấu cũng là "vung tau".
    if v.is_empty() && !noi.is_empty() && sau > 0 && khoa(tu[sau - 1]) == "vung" {
        v = tim(ds, &bo(&tu[sau - 1..]), "");
    }
    if v.is_empty() || v.len() > 8 {
        return format!(
            r#"<p class="lv-noi"><a href="{}{DUONG}">Tra lương tối thiểu theo xã, phường</a></p>"#,
            app.base
        );
    }
    let mut s = format!(
        r#"<section class="kd soan">{}<div class="kd-n"><h3>Mức theo địa bàn</h3><div class="soan-n">{}"#,
        super::html::dau_muc(super::html::DM_TL, "Lương tối thiểu", ""),
        dau_bang(app, ds, nay, "Địa bàn")
    );
    for x in &v {
        s.push_str(&dong(ds, x, nay));
    }
    let _ = write!(
        s,
        r#"</tbody></table></div></div><p class="soan-ft"><a href="{}{DUONG}">Tra xã, phường khác</a></p></div></section>"#,
        app.base
    );
    s
}

/// Các nghị định lương tối thiểu có Phụ lục địa bàn tách được, cũ trước. Giữ cả nghị định đã hết
/// hiệu lực áp dụng từ năm 2026: công cụ tính cần mức của tháng đã qua.
pub fn nap(root: &Path, catalog: &[CatItem]) -> Vec<Nd> {
    let mut v: Vec<Nd> = catalog
        .iter()
        .filter(|c| {
            (c.tinh_trang != "het_hieu_luc"
                || c.ngay_hieu_luc >= NaiveDate::from_ymd_opt(2026, 1, 1))
                && c.so_ky_hieu.ends_with("/NĐ-CP")
                && c.trich_yeu
                    .to_lowercase()
                    .starts_with("quy định mức lương tối thiểu đối với người lao động")
        })
        .filter_map(|c| match super::search::load_doc(root, &c.id) {
            Ok(d) => tach(&d),
            Err(e) => {
                eprintln!("Lương tối thiểu: không đọc được {} ({e:#}).", c.id);
                None
            }
        })
        .collect();
    v.sort_by_key(|n| n.tu_ngay);
    v
}

/// Nghị định đang áp dụng vào `nay` và các nghị định sẽ áp dụng sau đó.
fn dang_dung(ds: &[Nd], nay: NaiveDate) -> &[Nd] {
    let i = ds.iter().rposition(|n| n.tu_ngay <= nay).unwrap_or(0);
    &ds[i..]
}

/// Mức lương tối thiểu tháng bốn vùng của nghị định đang áp dụng vào `nay`, kèm mã và số hiệu.
/// Kho không có nghị định của ngày đó thì không trả mức của nghị định sau.
pub fn muc_thang(ds: &[Nd], nay: NaiveDate) -> Option<(&str, &str, [i64; 4])> {
    let n = dang_dung(ds, nay).first().filter(|n| n.tu_ngay <= nay)?;
    let mut m = [0; 4];
    for (o, (thang, _)) in m.iter_mut().zip(&n.muc) {
        *o = thang.replace('.', "").parse().ok()?;
    }
    Some((&n.id, &n.so, m))
}

pub fn co(app: &App) -> bool {
    !app.luong_vung.is_empty()
}

/// Tên tỉnh bỏ "Tỉnh", "Thành phố": nơi đổi từ tỉnh lên thành phố vẫn khớp giữa hai nghị định.
fn ten_tinh(s: &str) -> &str {
    s.strip_prefix("Thành phố ")
        .or_else(|| s.strip_prefix("Tỉnh "))
        .unwrap_or(s)
}

/// Khóa so khớp: không dấu, "oà" với "òa" như nhau.
fn khoa(s: &str) -> String {
    gap(s).split_whitespace().collect::<Vec<_>>().join(" ")
}

fn bo_loai(q: &str) -> String {
    let k = khoa(q);
    for d in [
        "phuong ",
        "xa ",
        "dac khu ",
        "tinh ",
        "thanh pho ",
        "tp ",
        "tp. ",
    ] {
        if let Some(r) = k.strip_prefix(d) {
            return r.trim().to_string();
        }
    }
    k
}

/// Một nơi tìm được: khóa tỉnh, tên hiện, loại, tên địa bàn.
struct Noi<'a> {
    tinh: &'a str,
    loai: &'a str,
    ten: &'a str,
}

/// Vùng của địa bàn theo một nghị định; `true` khi thuộc nhóm "còn lại".
fn vung(n: &Nd, tinh: &str, loai: &str, ten: &str) -> Option<(usize, bool)> {
    let t = n
        .tinh
        .iter()
        .find(|t| khoa(ten_tinh(&t.ten)) == khoa(tinh))?;
    let k = khoa(ten);
    let trung: Vec<&DiaBan> = t.dia_ban.iter().filter(|d| khoa(&d.ten) == k).collect();
    trung
        .iter()
        .find(|d| d.loai == loai)
        // Xã lên phường giữa hai nghị định: nơi duy nhất cùng tên trong tỉnh vẫn là nơi đó.
        .or(match trung[..] {
            [_] => trung.first(),
            _ => None,
        })
        .map(|d| (d.vung, false))
        .or(t.con_lai.map(|v| (v, true)))
}

fn tim<'a>(ds: &'a [Nd], q: &str, tinh: &str) -> Vec<Noi<'a>> {
    let k = bo_loai(q);
    let co_dau = !q.is_ascii();
    let ql = q.to_lowercase();
    let mut ra: Vec<(bool, Noi)> = vec![];
    for n in ds {
        for t in &n.tinh {
            let tt = ten_tinh(&t.ten);
            if !tinh.is_empty() && khoa(tt) != khoa(tinh) {
                continue;
            }
            for d in &t.dia_ban {
                let kd = khoa(&d.ten);
                let trung = kd == k;
                // Gõ dở vẫn ra, nhưng chỉ khi hết một từ.
                if !trung && !kd.starts_with(&format!("{k} ")) {
                    continue;
                }
                if ra
                    .iter()
                    .any(|x| x.1.tinh == tt && x.1.loai == d.loai && khoa(x.1.ten) == kd)
                {
                    continue;
                }
                let dung = trung && (!co_dau || ql.ends_with(&d.ten.to_lowercase()));
                ra.push((
                    dung,
                    Noi {
                        tinh: tt,
                        loai: &d.loai,
                        ten: &d.ten,
                    },
                ));
            }
        }
    }
    // Có nơi trùng cả dấu thì bỏ nơi chỉ trùng khi bỏ dấu.
    if co_dau && ra.iter().any(|x| x.0) {
        ra.retain(|x| x.0);
    }
    ra.sort_by_key(|x| !x.0);
    ra.into_iter().map(|x| x.1).collect()
}

fn o_muc(n: &Nd, v: Option<(usize, bool)>, khi: &str) -> String {
    let Some((i, con_lai)) = v else {
        return format!(r#"<td data-c="{khi}"><span>Phụ lục không nêu tỉnh này</span></td>"#);
    };
    format!(
        "<td data-c=\"{khi}\"><span><b>{} đồng/tháng</b><small>{} đồng/giờ, {}{}</small></span></td>",
        esc(&n.muc[i].0),
        esc(&n.muc[i].1),
        VUNG[i],
        if con_lai {
            " (nhóm xã, phường còn lại)"
        } else {
            ""
        }
    )
}

fn dong(ds: &[Nd], x: &Noi, nay: NaiveDate) -> String {
    let mut s = format!(
        r#"<tr><td><b translate="no">{} {}</b><small translate="no">{}</small></td>"#,
        super::giao_thong::hoa_dau(x.loai),
        esc(x.ten),
        esc(x.tinh)
    );
    for (i, n) in ds.iter().enumerate() {
        s.push_str(&o_muc(n, vung(n, x.tinh, x.loai, x.ten), &khi(ds, i, nay)));
    }
    s.push_str("</tr>");
    s
}

/// Khoảng áp dụng của nghị định thứ `i` trong `ds`.
fn khi(ds: &[Nd], i: usize, nay: NaiveDate) -> String {
    if ds[i].tu_ngay > nay {
        format!("Từ {}", vn_date(&ds[i].tu_ngay))
    } else if let Some(m) = ds.get(i + 1) {
        format!(
            "Đến hết {}",
            vn_date(&m.tu_ngay.pred_opt().unwrap_or(m.tu_ngay))
        )
    } else {
        "Đang áp dụng".into()
    }
}

fn dau_bang(app: &App, ds: &[Nd], nay: NaiveDate, cot: &str) -> String {
    let mut s =
        format!(r#"<div class="tblw"><table class="soan-b lv-b"><thead><tr><th>{cot}</th>"#);
    for (i, n) in ds.iter().enumerate() {
        let _ = write!(
            s,
            r#"<th>{}<small><a href="{}/van-ban/{}">{}</a></small></th>"#,
            khi(ds, i, nay),
            app.base,
            esc(&n.id),
            esc(&n.so)
        );
    }
    s.push_str("</tr></thead><tbody>");
    s
}

fn bang_tinh(app: &App, ds: &[Nd], tinh: &str) -> String {
    let mut s = String::new();
    for n in ds {
        let Some(t) = n.tinh.iter().find(|t| khoa(ten_tinh(&t.ten)) == khoa(tinh)) else {
            continue;
        };
        let _ = write!(
            s,
            r#"<h2 class="sec">{}, theo {}</h2><p class="lede">Áp dụng từ {}. <a href="{}/van-ban/{}">Mở nghị định</a></p><dl class="lv-ds">"#,
            esc(&t.ten),
            esc(&n.so),
            vn_date(&n.tu_ngay),
            app.base,
            esc(&n.id)
        );
        for (i, ten_vung) in VUNG.iter().enumerate() {
            let mut y = vec![];
            for loai in ["phường", "xã", "đặc khu"] {
                let v: Vec<String> = t
                    .dia_ban
                    .iter()
                    .filter(|d| d.vung == i && d.loai == loai)
                    .map(|d| esc(&d.ten))
                    .collect();
                if !v.is_empty() {
                    y.push(format!("{loai} {}", v.join(", ")));
                }
            }
            // Tên địa bàn giữ nguyên ở mọi ngôn ngữ, chỉ dịch nhóm còn lại.
            let ten = format!(
                r#"<span translate="no">{}</span>"#,
                super::giao_thong::hoa_dau(&y.join("; "))
            );
            let ke = match (y.is_empty(), t.con_lai == Some(i)) {
                (true, true) => "Các xã, phường, đặc khu còn lại".to_string(),
                (false, true) => format!("{ten}; các xã, phường, đặc khu còn lại"),
                (false, false) => ten,
                (true, false) => String::new(),
            };
            if !ke.is_empty() {
                let _ = write!(
                    s,
                    "<dt>{ten_vung}: {} đồng/tháng, {} đồng/giờ</dt><dd>{ke}.</dd>",
                    esc(&n.muc[i].0),
                    esc(&n.muc[i].1)
                );
            }
        }
        s.push_str("</dl>");
    }
    s
}

pub fn trang(app: &App, q: &str, tinh: &str, nay: NaiveDate) -> Option<String> {
    let ds = dang_dung(&app.luong_vung, nay);
    let moi = ds.last()?;
    let mut ten: Vec<&str> = moi.tinh.iter().map(|t| ten_tinh(&t.ten)).collect();
    ten.sort_by_key(|t| khoa(t));
    let mut tinh = ten
        .iter()
        .find(|t| !tinh.is_empty() && khoa(t) == bo_loai(tinh))
        .copied()
        .unwrap_or_default();
    let mut q = q;
    let mut thay = if q.is_empty() {
        vec![]
    } else {
        tim(ds, q, tinh)
    };
    // Gõ thẳng tên tỉnh vào ô địa bàn.
    if thay.is_empty() && tinh.is_empty() && !q.is_empty() {
        if let Some(t) = ten.iter().find(|t| khoa(t) == bo_loai(q)) {
            tinh = t;
            q = "";
        }
    }
    thay.truncate(60);

    let mut s = format!(
        r#"{}<h1>Lương tối thiểu theo địa bàn</h1><p class="lede">Gõ tên xã, phường, đặc khu nơi doanh nghiệp hoặc chi nhánh hoạt động để biết thuộc vùng nào và mức lương thấp nhất.</p><form class="gt-f lv-f" action="{}{DUONG}" method="get" role="search" aria-label="Tra lương tối thiểu"><input type="search" name="q" value="{}" placeholder="Ví dụ: Thủ Dầu Một, Gia Lâm" aria-label="Tên xã, phường, đặc khu"><select name="tinh" aria-label="Tỉnh, thành phố"><option value="">Mọi tỉnh, thành phố</option>"#,
        super::tra_bang::duong_dan(app, "Lương tối thiểu"),
        app.base,
        esc(q)
    );
    for t in &ten {
        let _ = write!(
            s,
            r#"<option translate="no"{}>{}</option>"#,
            if *t == tinh { " selected" } else { "" },
            esc(t)
        );
    }
    s.push_str("</select><button>Tra mức lương</button></form>");

    if !thay.is_empty() {
        s.push_str(&dau_bang(app, ds, nay, "Địa bàn"));
        for x in &thay {
            s.push_str(&dong(ds, x, nay));
        }
        s.push_str("</tbody></table></div>");
        if let Some(t) = ten.iter().find(|t| khoa(t) == bo_loai(q)) {
            let _ = write!(
                s,
                r#"<p class="lv-noi"><a href="{}{DUONG}?tinh={}">Xem cả tỉnh, thành phố {}</a></p>"#,
                app.base,
                super::html::qs(t),
                esc(t)
            );
        }
    } else if !q.is_empty() && !tinh.is_empty() {
        let _ = write!(
            s,
            r#"<p class="lv-khong">Phụ lục không nêu tên "{0}" ở {1}. Nếu đây đúng là tên xã, phường hiện nay của {1} thì áp dụng mức của nhóm "các xã, phường còn lại" dưới đây. Tên cũ trước khi sáp nhập không có trong phụ lục.</p>"#,
            esc(q),
            esc(tinh)
        );
        s.push_str(&dau_bang(app, ds, nay, "Địa bàn"));
        let _ = write!(s, "<tr><td>Nhóm còn lại<small>{}</small></td>", esc(tinh));
        for (i, n) in ds.iter().enumerate() {
            let v = n
                .tinh
                .iter()
                .find(|t| khoa(ten_tinh(&t.ten)) == khoa(tinh))
                .and_then(|t| t.con_lai);
            s.push_str(&o_muc(n, v.map(|v| (v, true)), &khi(ds, i, nay)));
        }
        s.push_str("</tr></tbody></table></div>");
    } else if !q.is_empty() {
        let _ = write!(
            s,
            r#"<p class="lv-khong">Phụ lục không nêu tên "{}". Hãy chọn thêm tỉnh, thành phố: nhiều xã không được nêu tên mà nằm trong nhóm "các xã, phường còn lại" của tỉnh. Tên cũ trước khi sáp nhập không có trong phụ lục.</p>"#,
            esc(q)
        );
    }
    if !tinh.is_empty() && q.is_empty() {
        s.push_str(&bang_tinh(app, ds, tinh));
    }
    if thay.is_empty() && (q.is_empty() || tinh.is_empty()) {
        s.push_str(r#"<h2 class="sec">Mức lương theo vùng</h2>"#);
        s.push_str(&dau_bang(app, ds, nay, "Vùng"));
        for (i, v) in VUNG.iter().enumerate() {
            let _ = write!(s, "<tr><td>{v}</td>");
            for (j, n) in ds.iter().enumerate() {
                let _ = write!(
                    s,
                    "<td data-c=\"{}\"><span><b>{} đồng/tháng</b><small>{} đồng/giờ</small></span></td>",
                    khi(ds, j, nay),
                    esc(&n.muc[i].0),
                    esc(&n.muc[i].1)
                );
            }
            s.push_str("</tr>");
        }
        s.push_str("</tbody></table></div>");
    }
    let _ = write!(
        s,
        r#"<p class="soan-ft">Địa bàn tính theo nơi doanh nghiệp hoặc chi nhánh hoạt động. Khu công nghiệp nằm trên nhiều vùng thì áp dụng mức cao nhất; nơi mới đổi tên, chia hoặc nhập có quy định riêng: xem <a href="{}/van-ban/{}#dieu-3">Điều 3, Nghị định {}</a>. Bảng tách tự động từ Phụ lục nghị định.</p>"#,
        app.base,
        esc(&moi.id),
        esc(&moi.so)
    );
    Some(layout(
        app,
        Page {
            title: "Lương tối thiểu theo xã, phường",
            q: "",
            cur: "tra-bang",
            hero: None,
            body: s,
            desc: "Tra vùng lương tối thiểu và mức lương thấp nhất theo xã, phường, đặc khu."
                .into(),
            canon: Some(DUONG.into()),
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(id: &str) -> Nd {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        tach(&super::super::search::load_doc(root, id).unwrap()).unwrap()
    }

    #[test]
    fn tach_phu_luc_dia_ban() {
        for id in ["congbao-46568", "congbao-470908"] {
            let n = doc(id);
            assert_eq!(n.tinh.len(), 34, "{id}");
            for t in &n.tinh {
                assert!(
                    !t.dia_ban.is_empty() && t.con_lai.is_some(),
                    "{id} {}",
                    t.ten
                );
                for d in &t.dia_ban {
                    // Tên riêng: từ nào cũng viết hoa hoặc là số, dấu nối; sai là tách hỏng.
                    let dung = d.ten.split_whitespace().all(|w| {
                        w.chars()
                            .next()
                            .is_some_and(|c| c.is_uppercase() || c.is_ascii_digit() || c == '-')
                    });
                    assert!(
                        dung && d.ten.chars().count() < 30,
                        "{id} {}: {}",
                        t.ten,
                        d.ten
                    );
                }
            }
        }
    }

    #[test]
    fn tra_theo_dia_ban() {
        let ds = [doc("congbao-46568"), doc("congbao-470908")];
        // Đoạn bị ngắt trang giữa chừng vẫn đủ địa bàn ở cả hai phía chỗ ngắt.
        assert_eq!(
            vung(&ds[1], "Hải Phòng", "xã", "Trường Tân"),
            Some((0, false))
        );
        assert_eq!(
            vung(&ds[1], "An Giang", "đặc khu", "Phú Quốc"),
            Some((1, false))
        );
        assert_eq!(
            vung(&ds[1], "Cao Bằng", "xã", "Không Nêu Tên"),
            Some((3, true))
        );
        // Quảng Ninh từ tỉnh lên thành phố: vẫn khớp giữa hai nghị định.
        assert!(vung(&ds[0], "Quảng Ninh", "đặc khu", "Vân Đồn").is_some());
        assert!(vung(&ds[1], "Quảng Ninh", "đặc khu", "Vân Đồn").is_some());
        assert_eq!(tim(&ds, "phường Thủ Dầu Một", "").len(), 1);
        assert_eq!(tim(&ds, "thu dau mot", "").len(), 1);
        assert!(tim(&ds, "xyz", "").is_empty());
        assert!(tim(&ds, "Trần Phú", "Hà Nội")
            .iter()
            .all(|x| x.tinh == "Hà Nội"));
        let d = |y, m, n| NaiveDate::from_ymd_opt(y, m, n).unwrap();
        assert_eq!(dang_dung(&ds, d(2026, 12, 22)).len(), 2);
        assert_eq!(dang_dung(&ds, d(2027, 1, 1)).len(), 1);
    }
}
