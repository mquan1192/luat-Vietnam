//! Trang "Thay đổi gì?": với luật, nghị định sửa đổi, đặt điều cũ cạnh điều mới.
//!
//! Phần ghép nằm ở `crate::thay_doi`; ở đây chỉ so chữ để đánh dấu và dựng HTML. Máy ghép tự động
//! nên trang luôn nói rõ điều đó, và lệnh nào chưa ghép được thì liệt kê kèm lý do.

use super::html::{esc, fmt_num, layout, loai_so, ten_gon, Page, ICON_VB, ICON_WARN};
use super::{App, CatItem};
use crate::build::{vn_date, VanBan};
use crate::structure::Kind;
use crate::sua_doi::{nhan_dong, Dieu, Nhan, ThayDoi, Viec};
use crate::thay_doi::{KhoSua, LanSua, SoSanh};
use crate::thay_the::{ghep, Doi};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::OnceLock;
use unicode_normalization::UnicodeNormalization;

/// Kho lần sửa, đọc một lần rồi giữ. Đọc mất vài giây nên máy chủ đọc ở luồng nền ngay khi mở.
#[derive(Debug)]
pub struct KhoLuoi {
    root: PathBuf,
    kho: OnceLock<KhoSua>,
}

impl KhoLuoi {
    pub fn moi(root: PathBuf) -> Self {
        KhoLuoi {
            root,
            kho: OnceLock::new(),
        }
    }

    /// Kho đã đọc; chưa đọc xong thì chờ. Chỉ gọi ở luồng được phép chặn.
    pub fn lay(&self) -> &KhoSua {
        self.kho.get_or_init(|| {
            crate::thay_doi::nap(&self.root).unwrap_or_else(|e| {
                eprintln!("Thay đổi gì: không đọc được kho lần sửa ({e:#}).");
                KhoSua::default()
            })
        })
    }

    /// Kho nếu đã đọc xong, không chờ.
    pub fn san(&self) -> Option<&KhoSua> {
        self.kho.get()
    }
}

/* ---------- So chữ ---------- */

/// Một từ hoặc dấu câu: khóa để so và chữ để hiện (kèm khoảng trắng đứng trước).
#[derive(Debug)]
struct Tu {
    khoa: String,
    chu: String,
}

/// Khóa so của một từ: chữ thường, dấu thanh dời về cuối ("hoá" = "hóa"), ngoặc kép và gạch nối
/// các kiểu coi như một. `ocr`: bỏ hết dấu, vì bản nhận dạng chữ hay sai dấu.
fn khoa(w: &str, ocr: bool) -> String {
    if ocr {
        return crate::sua_doi::gap(w);
    }
    let (mut goc, mut thanh) = (String::new(), String::new());
    for c in w.to_lowercase().nfd() {
        match c {
            '\u{300}' | '\u{301}' | '\u{303}' | '\u{309}' | '\u{323}' => thanh.push(c),
            '“' | '”' | '"' => goc.push('"'),
            '–' | '—' | '-' => goc.push('-'),
            _ => goc.push(c),
        }
    }
    goc + &thanh
}

fn tach(s: &str, ocr: bool) -> Vec<Tu> {
    let mut out: Vec<Tu> = Vec::new();
    let mut trang = String::new();
    let mut tu = String::new();
    let mut day = |trang: &mut String, tu: &mut String| {
        if !tu.is_empty() {
            out.push(Tu {
                khoa: khoa(tu, ocr),
                chu: format!("{}{}", std::mem::take(trang), std::mem::take(tu)),
            });
        }
    };
    for c in s.trim().chars() {
        if c.is_whitespace() {
            day(&mut trang, &mut tu);
            trang = " ".into();
        } else if c.is_alphanumeric() || unicode_normalization::char::is_combining_mark(c) {
            tu.push(c);
        } else {
            day(&mut trang, &mut tu);
            tu.push(c);
            day(&mut trang, &mut tu);
        }
    }
    day(&mut trang, &mut tu);
    out
}

fn la_dau(t: &Tu) -> bool {
    !t.khoa.chars().any(char::is_alphanumeric)
}

/// Độ giống của hai dòng theo số từ chung (0 đến 1), không tính dấu câu.
fn giong(a: &[Tu], b: &[Tu]) -> f32 {
    let mut m: HashMap<&str, i32> = HashMap::new();
    let (mut na, mut nb, mut chung) = (0, 0, 0);
    for t in a.iter().filter(|t| !la_dau(t)) {
        *m.entry(&t.khoa).or_default() += 1;
        na += 1;
    }
    for t in b.iter().filter(|t| !la_dau(t)) {
        nb += 1;
        if let Some(n) = m.get_mut(t.khoa.as_str()).filter(|n| **n > 0) {
            *n -= 1;
            chung += 1;
        }
    }
    if na + nb == 0 {
        1.0
    } else {
        2.0 * chung as f32 / (na + nb) as f32
    }
}

/// Hai dòng chỉ khác dấu câu thì coi là không đổi.
fn nhu_nhau(a: &[Tu], b: &[Tu]) -> bool {
    a.iter()
        .filter(|t| !la_dau(t))
        .map(|t| &t.khoa)
        .eq(b.iter().filter(|t| !la_dau(t)).map(|t| &t.khoa))
}

/// Bảng quy hoạch động lớn nhất cho một cặp dòng; dài hơn thì không đánh dấu từng từ.
const O_TOI_DA: usize = 4_000_000;
/// Dưới mức này coi như viết lại cả dòng, đánh dấu từng từ chỉ làm rối.
const GIONG_TOI_THIEU: f32 = 0.45;

/// Từ nào của mỗi bên đã đổi (dãy con chung dài nhất). None khi dòng quá dài.
fn khac(a: &[Tu], b: &[Tu]) -> Option<(Vec<bool>, Vec<bool>)> {
    let (n, m) = (a.len(), b.len());
    if (n + 1) * (m + 1) > O_TOI_DA {
        return None;
    }
    let w = m + 1;
    let mut l = vec![0u16; (n + 1) * w];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            l[i * w + j] = if a[i].khoa == b[j].khoa {
                l[(i + 1) * w + j + 1] + 1
            } else {
                l[(i + 1) * w + j].max(l[i * w + j + 1])
            };
        }
    }
    let (mut da, mut db) = (vec![true; n], vec![true; m]);
    let (mut i, mut j) = (0, 0);
    let mut cap = Vec::new();
    while i < n && j < m {
        if a[i].khoa == b[j].khoa {
            (da[i], db[j]) = (false, false);
            cap.push((i, j));
            i += 1;
            j += 1;
        } else if l[(i + 1) * w + j] >= l[i * w + j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    // Một từ trùng lẻ loi nằm giữa hai chỗ đổi ("của", dấu phẩy) thì gộp vào chỗ đổi cho dễ đọc.
    let doi_canh =
        |d: &[bool], k: usize| k > 0 && d[k - 1] && d.get(k + 1).copied().unwrap_or(false);
    for (i, j) in cap {
        if doi_canh(&da, i) && doi_canh(&db, j) {
            (da[i], db[j]) = (true, true);
        }
    }
    // Dấu cuối dòng đổi từ "." sang ";" không phải thay đổi nội dung.
    if a.last().is_some_and(la_dau) && b.last().is_some_and(la_dau) {
        (da[n - 1], db[m - 1]) = (false, false);
    }
    Some((da, db))
}

/// Ghép dòng cũ với dòng mới theo thứ tự, ưu tiên cặp giống nhau nhất. Dòng không có cặp đứng một
/// mình.
fn ghep_dong(a: &[Vec<Tu>], b: &[Vec<Tu>]) -> Vec<(Option<usize>, Option<usize>)> {
    let (n, m) = (a.len(), b.len());
    let w = m + 1;
    let g: Vec<f32> = a
        .iter()
        .flat_map(|x| b.iter().map(|y| giong(x, y)))
        .map(|g| if g >= GIONG_TOI_THIEU { g } else { -1.0 })
        .collect();
    let mut l = vec![0f32; (n + 1) * w];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            let cheo = g[i * m + j] + l[(i + 1) * w + j + 1];
            l[i * w + j] = l[(i + 1) * w + j].max(l[i * w + j + 1]).max(cheo);
        }
    }
    let mut out = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < n || j < m {
        if i < n
            && j < m
            && g[i * m + j] >= 0.0
            && l[i * w + j] <= g[i * m + j] + l[(i + 1) * w + j + 1]
        {
            out.push((Some(i), Some(j)));
            i += 1;
            j += 1;
        } else if j >= m || (i < n && l[(i + 1) * w + j] >= l[i * w + j + 1]) {
            out.push((Some(i), None));
            i += 1;
        } else {
            out.push((None, Some(j)));
            j += 1;
        }
    }
    // Một khoản bị viết lại hẳn: dòng cũ và dòng mới cùng nhãn ("2.", "a)") đứng cạnh nhau vẫn là một cặp.
    let mut k = 0;
    while k + 1 < out.len() {
        if let ((Some(i), None), (None, Some(j))) = (out[k], out[k + 1]) {
            let nhan = |t: &[Tu]| t.iter().take(2).map(|x| x.khoa.clone()).collect::<Vec<_>>();
            let na = nhan(&a[i]);
            if na.len() == 2 && matches!(na[1].as_str(), "." | ")") && na == nhan(&b[j]) {
                out[k] = (Some(i), Some(j));
                out.remove(k + 1);
            }
        }
        k += 1;
    }
    out
}

/* ---------- HTML ---------- */

/// Chữ của một dòng, các từ đổi nằm trong `the` (del hoặc ins).
fn to(t: &[Tu], doi: Option<&[bool]>, the: &str) -> String {
    let mut s = String::new();
    let mut mo = false;
    for (i, x) in t.iter().enumerate() {
        let d = doi.is_some_and(|d| d[i]);
        if d != mo {
            // Khoảng trắng đứng ngoài thẻ khi mở, để nền màu ôm sát chữ.
            if d {
                if x.chu.starts_with(' ') {
                    s.push(' ');
                }
                let _ = write!(s, "<{the}>{}", esc(x.chu.trim_start()));
                mo = true;
                continue;
            }
            let _ = write!(s, "</{the}>");
            mo = false;
        }
        s.push_str(&esc(&x.chu));
    }
    if mo {
        let _ = write!(s, "</{the}>");
    }
    s
}

fn cls(l: &str) -> &'static str {
    match nhan_dong(l) {
        Nhan::Khoan(_) => "k",
        Nhan::Diem(_) => "d",
        Nhan::Khong => "t",
    }
}

fn doan(l: &[String]) -> String {
    l.iter().fold(String::new(), |mut s, x| {
        let _ = write!(s, r#"<p class="{}">{}</p>"#, cls(x), esc(x.trim()));
        s
    })
}

/// Từ chừng này dòng không đổi liền nhau thì gập lại.
const GAP_TU: usize = 4;

/// Hai cột cũ, mới. `chi_doi`: chỉ hiện dòng có đổi (thay cụm từ). Trả (HTML, có dòng nào đổi không).
fn hai_cot(cu: &[String], moi: &[String], ocr: bool, chi_doi: bool) -> (String, bool) {
    let a: Vec<Vec<Tu>> = cu.iter().map(|l| tach(l, ocr)).collect();
    let b: Vec<Vec<Tu>> = moi.iter().map(|l| tach(l, ocr)).collect();
    let mut hang: Vec<(bool, String)> = Vec::new();
    for (i, j) in ghep_dong(&a, &b) {
        // Dòng viết lại hẳn: tô cả dòng, không đánh dấu từng từ.
        let mut viet_lai = false;
        let (doi, x, y) = match (i, j) {
            (Some(i), Some(j)) if nhu_nhau(&a[i], &b[j]) => {
                (false, to(&a[i], None, ""), to(&b[j], None, ""))
            }
            (Some(i), Some(j)) => {
                let k = (giong(&a[i], &b[j]) >= GIONG_TOI_THIEU)
                    .then(|| khac(&a[i], &b[j]))
                    .flatten();
                viet_lai = k.is_none();
                let (ka, kb) = k.map_or((None, None), |(x, y)| (Some(x), Some(y)));
                (
                    true,
                    to(&a[i], ka.as_deref(), "del"),
                    to(&b[j], kb.as_deref(), "ins"),
                )
            }
            (Some(i), None) => (
                true,
                format!("<del>{}</del>", to(&a[i], None, "")),
                String::new(),
            ),
            (None, Some(j)) => (
                true,
                String::new(),
                format!("<ins>{}</ins>", to(&b[j], None, "")),
            ),
            (None, None) => continue,
        };
        let c = |k: Option<usize>, v: &[String]| k.map_or("t", |k| cls(&v[k]));
        let o = |ten: &str, k: &str, h: &str| {
            if h.is_empty() {
                format!(r#"<p class="{ten} trong" aria-hidden="true"></p>"#)
            } else {
                format!(r#"<p class="{ten} {k}">{h}</p>"#)
            }
        };
        hang.push((
            doi,
            format!(
                r#"<div class="hg{}">{}{}</div>"#,
                match (doi, viet_lai) {
                    (false, _) => " giu",
                    (_, true) => " vl",
                    _ => "",
                },
                o("cu", c(i, cu), &x),
                o("mo", c(j, moi), &y)
            ),
        ));
    }
    let co_doi = hang.iter().any(|h| h.0);
    let mut s = String::new();
    let mut i = 0;
    while i < hang.len() {
        let n = hang[i..].iter().take_while(|h| !h.0).count();
        if n == 0 {
            s.push_str(&hang[i].1);
            i += 1;
            continue;
        }
        let gop: String = hang[i..i + n].iter().map(|h| h.1.as_str()).collect();
        if n >= GAP_TU && co_doi && !chi_doi {
            let _ = write!(
                s,
                r#"<details class="hg-gap"><summary data-dich>{n} đoạn không đổi</summary>{gop}</details>"#
            );
        } else if !(chi_doi && co_doi) {
            s.push_str(&gop);
        }
        i += n;
    }
    (s, co_doi)
}

fn viet_hoa(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|x| x.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

fn tra<'a>(app: &'a App, id: &str) -> Option<&'a CatItem> {
    app.by_id.get(id).map(|&i| &app.catalog[i])
}

/// "Luật 41/2024/QH15" theo mã văn bản, kèm liên kết.
fn lk(app: &App, id: &str, duoi: &str) -> String {
    match tra(app, id) {
        Some(c) => format!(
            r#"<a href="{}{duoi}">{}</a>"#,
            format_args!("{}/van-ban/{}", app.base, esc(id)),
            esc(&loai_so(c))
        ),
        None => esc(id),
    }
}

fn ds_luat<'a>(app: &App, ids: impl IntoIterator<Item = &'a String>, ngan: &str) -> String {
    ids.into_iter()
        .map(|i| lk(app, i, ""))
        .collect::<Vec<_>>()
        .join(ngan)
}

/// Thẻ của một lệnh đã ghép được.
fn mot_lenh(t: &ThayDoi, ocr: bool) -> String {
    let nhan = viet_hoa(&t.lenh.vi_tri.nhan());
    let rong = Vec::new();
    let (cu, moi) = (
        t.cu.as_ref().unwrap_or(&rong),
        t.moi.as_ref().unwrap_or(&rong),
    );
    let cum = matches!(
        t.lenh.viec,
        Viec::ThayCum { .. } | Viec::BoCum { .. } | Viec::ThemCum { .. } | Viec::ThemCuoi { .. }
    );
    let (loai, ten, than) = match (cu.is_empty(), moi.is_empty()) {
        (true, _) => (
            "them",
            "Thêm mới",
            format!(r#"<div class="mot" lang="vi">{}</div>"#, doan(moi)),
        ),
        (_, true) => (
            "bo",
            "Bãi bỏ",
            format!(r#"<div class="mot" lang="vi">{}</div>"#, doan(cu)),
        ),
        _ => {
            let (h, co_doi) = hai_cot(cu, moi, ocr, cum);
            let ghi = if co_doi {
                ""
            } else {
                r#"<p class="fnote">Máy không thấy chữ nào khác nhau. Có thể bản trong kho đã là bản sau khi sửa, hoặc chỉ khác dấu câu.</p>"#
            };
            (
                "sua",
                if cum { "Đổi cụm từ" } else { "Sửa" },
                format!(
                    r#"{ghi}<div class="hai" lang="vi"><div class="hg dau" data-dich><p class="cu">Trước khi sửa</p><p class="mo">Sau khi sửa</p></div>{h}</div>"#
                ),
            )
        }
    };
    format!(
        r#"<div class="lenh {loai}"><h4><b>{ten}</b> {}</h4>{than}</div>"#,
        esc(&nhan)
    )
}

/// Thứ tự của số điều: "9" < "9a" < "10".
fn thu_tu(so: &str) -> (u32, String) {
    let n: String = so.chars().take_while(char::is_ascii_digit).collect();
    (n.parse().unwrap_or(u32::MAX), so[n.len()..].to_string())
}

fn la_ocr(d: Option<&VanBan>) -> bool {
    d.and_then(|d| d.ghi_chu.as_deref())
        .is_some_and(|g| g.contains("OCR"))
}

/// Các câu lệnh không đặt cạnh nhau được, gập sẵn, mỗi câu dẫn về điều chứa nó ở văn bản sửa đổi.
fn ds_lenh(app: &App, d: &VanBan, ds: &[&ThayDoi], ten: &str, ghi: &str, mo: bool) -> String {
    let mut h = format!(
        r#"<details class="hong"{}><summary>{ten}</summary><p class="fnote">{ghi}</p><ul>"#,
        if mo { " open" } else { "" },
    );
    for t in ds {
        let _ = write!(
            h,
            r#"<li><a href="{}/van-ban/{}#{}" lang="vi">{}</a>"#,
            app.base,
            esc(&d.id),
            esc(&super::search::anchor_of(&t.lenh.o_dieu)),
            esc(&t.lenh.cau),
        );
        if !t.la_phu_luc() {
            let _ = write!(
                h,
                "<small>{}</small>",
                esc(&viet_hoa(t.loi.unwrap_or_default()))
            );
        }
        h.push_str("</li>");
    }
    h.push_str("</ul></details>");
    h
}

/// Phần của một văn bản được sửa. Trả (HTML, mục lục, số điều ghép được, số lệnh chưa ghép được).
fn mot_luat(
    app: &App,
    d: &VanBan,
    s: &SoSanh,
    goc: Option<&VanBan>,
    k: usize,
) -> (String, String, usize, usize) {
    let ocr = la_ocr(Some(d)) || la_ocr(goc);
    let mut dieu: BTreeMap<(u32, String), Vec<&ThayDoi>> = BTreeMap::new();
    let mut hong: Vec<&ThayDoi> = Vec::new();
    let mut phu_luc: Vec<&ThayDoi> = Vec::new();
    for t in &s.muc {
        if t.la_phu_luc() {
            if !phu_luc.iter().any(|h| h.lenh.cau == t.lenh.cau) {
                phu_luc.push(t);
            }
        } else if t.loi.is_none() {
            dieu.entry(thu_tu(&t.lenh.vi_tri.dieu)).or_default().push(t);
        } else if !hong.iter().any(|h| h.lenh.cau == t.lenh.cau) {
            hong.push(t);
        }
    }
    let ten = tra(app, &s.goc).map_or_else(|| s.goc.clone(), ten_gon);
    let mut h = format!(
        r#"<section class="luat"><h2 id="l{k}" data-ten>{}</h2><p class="sub">{}, {} điều có thay đổi</p>"#,
        esc(&ten),
        lk(app, &s.goc, ""),
        fmt_num(dieu.len())
    );
    if !s.thieu_lan.is_empty() {
        let _ = write!(
            h,
            r#"<p class="warn" role="note">{ICON_WARN}<span>Trước lần này, văn bản còn được sửa bởi {} mà máy chưa gộp được. Chữ ở cột "Trước khi sửa" có thể chưa phải bản ngay trước đó.</span></p>"#,
            esc(&s.thieu_lan.join(", "))
        );
    }
    // Mỗi văn bản sửa trước chỉ nói một lần, kèm mọi văn bản đã sửa tiếp nó.
    let mut tiep: Vec<(&str, Vec<&String>)> = Vec::new();
    for (a, c) in &s.sua_tiep {
        match tiep.iter_mut().find(|x| x.0 == a) {
            Some(x) => x.1.push(c),
            None => tiep.push((a, vec![c])),
        }
    }
    for (a, c) in tiep {
        let _ = write!(
            h,
            r#"<p class="fnote can">{ICON_WARN}<span>{} đã sửa văn bản này rồi lại được sửa bởi {}. Máy chưa tính lần sửa tiếp đó, nên chữ cũ có thể chưa đúng.</span></p>"#,
            lk(app, a, ""),
            ds_luat(app, c, ", ")
        );
    }
    let mut toc = format!(
        r##"<a class="lv1" href="#l{k}" data-ten>{}</a>"##,
        esc(&ten)
    );
    for ((_, _), ts) in &dieu {
        let t0 = ts[0];
        let so = &t0.lenh.vi_tri.dieu;
        // Điều mới thêm chưa có tên trước khi sửa: lấy từ dòng đầu của chữ mới.
        let ten = if t0.ten_dieu.is_empty() {
            t0.moi
                .iter()
                .flatten()
                .next()
                .and_then(|l| l.strip_prefix(&format!("Điều {so}. ")))
                .unwrap_or("")
        } else {
            &t0.ten_dieu
        };
        let neo = format!("l{k}-{}", super::search::anchor_of(so));
        let _ = write!(
            toc,
            r##"<a class="lv3" href="#{neo}" data-ten>Điều {}. {}</a>"##,
            esc(so),
            esc(ten)
        );
        let _ = write!(
            h,
            r#"<article class="dd" id="{neo}"><h3><span>Điều {}.</span> <span data-ten>{}</span></h3>"#,
            esc(so),
            esc(ten)
        );
        let mut truoc: Vec<&String> = Vec::new();
        let mut thieu: Vec<&String> = Vec::new();
        for t in ts {
            for (v, x) in [(&mut truoc, &t.da_sua), (&mut thieu, &t.thieu)] {
                for i in x {
                    if !v.contains(&i) {
                        v.push(i);
                    }
                }
            }
        }
        if !truoc.is_empty() {
            let _ = write!(
                h,
                r#"<p class="fnote">Chữ cũ đã gồm các lần sửa trước: {}.</p>"#,
                ds_luat(app, truoc, ", ")
            );
        }
        if !thieu.is_empty() {
            let _ = write!(
                h,
                r#"<p class="fnote can">{ICON_WARN}<span>Có phần sửa của {} máy chưa gộp được vào điều này, nên chữ cũ có thể chưa đủ.</span></p>"#,
                ds_luat(app, thieu, ", ")
            );
        }
        for t in ts {
            h.push_str(&mot_lenh(t, ocr));
        }
        h.push_str("</article>");
    }
    if !hong.is_empty() {
        h.push_str(&ds_lenh(
            app,
            d,
            &hong,
            &format!("Chưa ghép được {} câu lệnh", hong.len()),
            "Máy không tìm được chỗ cần sửa cho các câu dưới đây. Hãy đọc ở văn bản sửa đổi.",
            dieu.is_empty(),
        ));
    }
    if !phu_luc.is_empty() {
        h.push_str(&ds_lenh(
            app,
            d,
            &phu_luc,
            &format!("Sửa phụ lục, biểu mẫu: {} câu lệnh", phu_luc.len()),
            "Phụ lục và biểu mẫu không chia theo điều nên trang này không đặt cũ cạnh mới. Hãy đọc ở văn bản sửa đổi.",
            dieu.is_empty() && hong.is_empty(),
        ));
    }
    h.push_str("</section>");
    (h, toc, dieu.len(), hong.len())
}

/// Trang so sánh của một luật sửa đổi. None khi văn bản không sửa luật nào.
pub fn trang(app: &App, d: &VanBan) -> Option<String> {
    let kho = app.thay_doi.lay();
    let mo = |id: &str| super::search::load_doc(&app.data_root, id).ok();
    let ss = kho.so_sanh(&d.id, mo);
    if ss.is_empty() {
        return None;
    }
    let (mut than, mut toc) = (String::new(), String::new());
    let (mut so_dieu, mut so_hong) = (0, 0);
    let mut co_ocr = la_ocr(Some(d));
    for (k, s) in ss.iter().enumerate() {
        let goc = mo(&s.goc);
        co_ocr |= la_ocr(goc.as_ref());
        let (h, t, n, x) = mot_luat(app, d, s, goc.as_ref(), k + 1);
        than.push_str(&h);
        toc.push_str(&t);
        so_dieu += n;
        so_hong += x;
    }
    let ten = format!("{} {}", d.loai, d.so_ky_hieu);
    let hl = d
        .ngay_hieu_luc
        .as_ref()
        .map(|n| format!(", hiệu lực từ {}", vn_date(n)))
        .unwrap_or_default();
    let ocr = if co_ocr {
        " Có văn bản đọc từ bản scan nên chữ có thể sai; máy bỏ qua chỗ chỉ khác dấu tiếng Việt."
    } else {
        ""
    };
    let hong = if so_hong > 0 {
        format!(
            " Còn {} câu lệnh máy chưa ghép được, liệt kê ở cuối mỗi văn bản.",
            fmt_num(so_hong)
        )
    } else {
        String::new()
    };
    let body = format!(
        r##"<div class="td"><details class="toc" open><summary>{ICON_VB}Văn bản và điều có thay đổi</summary><nav aria-label="Văn bản và điều có thay đổi">{toc}</nav></details><div class="td-n"><p class="kind"><a href="{b}/thay-doi">Thay đổi gì?</a></p><h1 class="title">{t} thay đổi gì?</h1><p class="sub"><span data-ten>{ty}</span>{hl}. <a href="{b}/van-ban/{id}">Đọc toàn văn</a></p><p class="warn" role="note">{ICON_WARN}<span><b>Máy tự ghép {n} điều của {l} văn bản.</b> Khi cần căn cứ pháp lý, hãy đối chiếu văn bản gốc.{hong}{ocr}</span></p>{than}</div></div>"##,
        b = app.base,
        t = esc(&ten),
        ty = esc(&viet_hoa(d.trich_yeu.trim().trim_end_matches('.'))),
        id = esc(&d.id),
        n = fmt_num(so_dieu),
        l = ss.len(),
    );
    let title = format!("{ten} thay đổi gì?");
    Some(layout(
        app,
        Page {
            title: &title,
            q: "",
            cur: "",
            hero: None,
            body,
            desc: format!(
                "So sánh điều cũ và điều mới: {}",
                d.trich_yeu.trim().trim_end_matches('.')
            ),
            canon: Some(format!("/thay-doi/{}", d.id)),
        },
    ))
}

/* ---------- Luật mới thay cả luật cũ ---------- */

/// Một điều trên trang so luật mới với luật cũ, gập sẵn; dòng đầu cho biết điều cũ và mức thay đổi.
fn mot_dieu(lop: &str, neo: &str, nhan: &str, ten: &str, kia: &str, than: &str) -> String {
    format!(
        r#"<details class="dt {lop}" id="{neo}"><summary><span class="dt-t" data-ten>{ten}</span><b class="dt-n">{nhan}</b><small>{kia}</small></summary><div class="dt-c">{than}</div></details>"#
    )
}

fn ten_dieu(d: &Dieu) -> String {
    let t = d.ten.trim().trim_end_matches('.');
    if t.is_empty() {
        format!("Điều {}", esc(&d.so))
    } else {
        format!("Điều {}. {}", esc(&d.so), esc(t))
    }
}

/// Tên điều kèm các dòng, để đổi tên điều cũng hiện là thay đổi.
fn ca_ten(d: &Dieu, kem: bool) -> Vec<String> {
    let mut v = Vec::with_capacity(d.dong.len() + 1);
    if kem {
        v.push(d.ten.trim().trim_end_matches('.').to_string());
    }
    v.extend(d.dong.iter().cloned());
    v
}

/// Trang so luật mới `d` với luật cũ mà nó thay. None khi hai văn bản không phải một cặp như vậy.
pub fn trang_thay(app: &App, d: &VanBan, id_cu: &str) -> Option<String> {
    let kho = app.thay_doi.lay();
    if !kho.co_cap_thay(&d.id, id_cu) {
        return None;
    }
    let goc = super::search::load_doc(&app.data_root, id_cu).ok()?;
    let (cu, moi) = kho.hai_ban(d, &goc);
    let g = ghep(&cu.dieu, &moi.dieu);
    let ocr = la_ocr(Some(d)) || la_ocr(Some(&goc));
    let (so_moi, so_cu) = (
        format!("{} {}", d.loai, d.so_ky_hieu),
        format!("{} {}", goc.loai, goc.so_ky_hieu),
    );

    // Tên chương đứng trước điều nào của luật mới.
    let mut chuong: Vec<(usize, String)> = Vec::new();
    let mut n = 0;
    for x in &d.cau_truc {
        match x.kind {
            Kind::Dieu => n += 1,
            Kind::Chuong => chuong.push((
                n,
                format!("Chương {}. {}", x.so, x.tieu_de.trim())
                    .trim_end_matches([' ', '.'])
                    .to_string(),
            )),
            _ => {}
        }
    }

    let (mut than, mut toc) = (String::new(), String::new());
    let (mut giu, mut sua, mut sua_it, mut rieng) = (0, 0, 0, 0);
    let gan = |x: &Dieu, luat: &str, dau: &str| {
        format!(
            r##"<p class="fnote">Gần giống nhất: <a href="#{dau}{}"><span data-ten>{}</span></a> của {luat}, nhưng điều đó đã ghép với điều khác. Có thể một điều được tách ra hoặc nhiều điều được gộp lại.</p>"##,
            super::search::anchor_of(&x.so),
            ten_dieu(x),
        )
    };
    let mut ch = chuong.iter().enumerate().peekable();
    for (j, m) in moi.dieu.iter().enumerate() {
        while let Some((k, (_, t))) = ch.next_if(|(_, c)| c.0 <= j) {
            let _ = write!(
                than,
                r#"<h2 class="dt-ch" id="ch{k}" data-ten>{}</h2>"#,
                esc(t)
            );
            let _ = write!(
                toc,
                r##"<a class="lv1" href="#ch{k}" data-ten>{}</a>"##,
                esc(t)
            );
        }
        let neo = format!("m-{}", super::search::anchor_of(&m.so));
        let Doi::Cap(i) = g.moi[j] else {
            rieng += 1;
            let mut c = String::new();
            if let Doi::Gan(i) = g.moi[j] {
                c.push_str(&gan(&cu.dieu[i], "văn bản cũ", "c-"));
            }
            let _ = write!(
                c,
                r#"<div class="lenh them"><div class="mot" lang="vi">{}</div></div>"#,
                doan(&m.dong)
            );
            than.push_str(&mot_dieu(
                "moi",
                &neo,
                "Chưa thấy ở văn bản cũ",
                &ten_dieu(m),
                "",
                &c,
            ));
            continue;
        };
        let x = &cu.dieu[i];
        let doi_ten = !nhu_nhau(&tach(&x.ten, ocr), &tach(&m.ten, ocr));
        let (h, co_doi) = hai_cot(&ca_ten(x, doi_ten), &ca_ten(m, doi_ten), ocr, false);
        let mut c = format!(
            r#"<span id="c-{}"></span>"#,
            super::search::anchor_of(&x.so)
        );
        if g.yeu[j] {
            c.push_str(r#"<p class="fnote">Hai điều chỉ giống nhau một phần, máy ghép kém chắc hơn các điều khác.</p>"#);
        }
        if !x.da_sua.is_empty() {
            let _ = write!(
                c,
                r#"<p class="fnote">Chữ cũ đã gồm các lần sửa trước: {}.</p>"#,
                ds_luat(app, &x.da_sua, ", ")
            );
        }
        if !x.thieu.is_empty() {
            let _ = write!(
                c,
                r#"<p class="fnote can">{ICON_WARN}<span>Có phần sửa của {} máy chưa gộp được vào điều cũ, nên chữ cũ có thể chưa đủ.</span></p>"#,
                ds_luat(app, &x.thieu, ", ")
            );
        }
        let _ = write!(
            c,
            r#"<div class="hai" lang="vi"><div class="hg dau" data-dich><p class="cu">{so_cu}, Điều {}</p><p class="mo">{so_moi}, Điều {}</p></div>{h}</div>"#,
            esc(&x.so),
            esc(&m.so),
            so_cu = esc(&so_cu),
            so_moi = esc(&so_moi),
        );
        let (lop, nhan) = if co_doi {
            sua += 1;
            let ca = |d: &Dieu| tach(&d.dong.join(" "), ocr);
            if giong(&ca(x), &ca(m)) >= SUA_IT {
                sua_it += 1;
                ("sua", "Sửa ít")
            } else {
                ("sua nhieu", "Sửa nhiều")
            }
        } else {
            giu += 1;
            ("giu", "Giữ nguyên chữ")
        };
        let kia = format!("Văn bản cũ: <span data-ten>{}</span>", ten_dieu(x));
        than.push_str(&mot_dieu(lop, &neo, nhan, &ten_dieu(m), &kia, &c));
    }
    let bo: Vec<(usize, &Dieu)> = cu
        .dieu
        .iter()
        .enumerate()
        .filter(|(i, _)| !matches!(g.cu[*i], Doi::Cap(_)))
        .collect();
    if !bo.is_empty() {
        let _ = write!(
            than,
            r#"<h2 class="dt-ch" id="bo">Điều của văn bản cũ chưa thấy ở văn bản mới</h2><p class="fnote">Có thể đã bỏ, gộp vào điều khác, hoặc chuyển sang luật hay nghị định khác.</p>"#
        );
        toc.push_str(
            r##"<a class="lv1" href="#bo">Điều của văn bản cũ chưa thấy ở văn bản mới</a>"##,
        );
        for &(i, x) in &bo {
            let mut c = String::new();
            if let Doi::Gan(j) = g.cu[i] {
                c.push_str(&gan(&moi.dieu[j], "văn bản mới", "m-"));
            }
            let _ = write!(
                c,
                r#"<div class="lenh bo"><div class="mot" lang="vi">{}</div></div>"#,
                doan(&x.dong)
            );
            than.push_str(&mot_dieu(
                "bo",
                &format!("c-{}", super::search::anchor_of(&x.so)),
                "Chưa thấy ở văn bản mới",
                &ten_dieu(x),
                "",
                &c,
            ));
        }
    }
    let ghi_ocr = if ocr {
        " Có văn bản đọc từ bản scan nên chữ có thể sai; máy bỏ qua chỗ chỉ khác dấu tiếng Việt."
    } else {
        ""
    };
    let hl = d
        .ngay_hieu_luc
        .as_ref()
        .map(|n| format!(", hiệu lực từ {}", vn_date(n)))
        .unwrap_or_default();
    let b = &app.base;
    let body = format!(
        r##"<div class="td"><details class="toc" open><summary>{ICON_VB}Các chương của văn bản mới</summary><nav aria-label="Các chương của văn bản mới">{toc}</nav></details><div class="td-n"><p class="kind"><a href="{b}/thay-doi">Thay đổi gì?</a></p><h1 class="title"><span data-ten>{ty}</span>: văn bản mới khác văn bản cũ thế nào?</h1><p class="sub">{lm}{hl}, thay {lc}. Chữ cũ là bản ngay trước khi văn bản mới ban hành, đã gồm các lần sửa máy gộp được.</p><ul class="dt-so"><li class="sua"><b class="num">{nhieu}</b> điều sửa nhiều</li><li class="sua"><b class="num">{sua_it}</b> điều sửa ít</li><li class="giu"><b class="num">{giu}</b> điều giữ nguyên chữ</li><li class="moi"><b class="num">{rieng}</b> điều chưa thấy ở văn bản cũ</li><li class="bo"><b class="num">{nbo}</b> điều cũ chưa thấy ở văn bản mới</li></ul><p class="warn" role="note">{ICON_WARN}<span><b>Máy tự ghép điều theo tên và nội dung, có thể ghép nhầm hoặc sót.</b> "Chưa thấy" không có nghĩa chắc chắn là quy định mới hay đã bỏ. Khi cần căn cứ pháp lý, hãy đối chiếu văn bản gốc.{ghi_ocr}</span></p>{than}</div></div>"##,
        ty = esc(&viet_hoa(d.trich_yeu.trim().trim_end_matches('.'))),
        lm = lk(app, &d.id, ""),
        lc = lk(app, id_cu, ""),
        nbo = bo.len(),
        nhieu = sua - sua_it,
    );
    let title = format!("{so_moi} khác {so_cu} thế nào?");
    Some(layout(
        app,
        Page {
            title: &title,
            q: "",
            cur: "",
            hero: None,
            body,
            desc: format!("So sánh từng điều của {so_moi} với {so_cu}."),
            canon: Some(format!("/thay-doi/{}/{id_cu}", d.id)),
        },
    ))
}

/// Từ mức này trở lên, phần lớn chữ của điều cũ còn nguyên.
const SUA_IT: f32 = 0.8;

/// Số cặp luật hiện sẵn ở danh sách; còn lại gập.
const CAP_HIEN: usize = 12;

/// Hai danh sách của trang "Thay đổi gì?".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nhom {
    Luat,
    NghiDinh,
}

impl Nhom {
    /// Từ tham số `loai` trên địa chỉ.
    pub fn tu(s: &str) -> Self {
        if s == "nghi-dinh" {
            Nhom::NghiDinh
        } else {
            Nhom::Luat
        }
    }

    fn cua(self, c: &CatItem) -> bool {
        (c.loai == "Nghị định") == (self == Nhom::NghiDinh)
    }
}

fn ds_cap(app: &App, nhom: Nhom) -> String {
    let muc: Vec<String> = app
        .thay_doi
        .lay()
        .cap_thay()
        .iter()
        .filter_map(|c| {
            let (m, k) = (tra(app, &c.moi)?, tra(app, &c.cu)?);
            nhom.cua(m).then(|| format!(
                r#"<li><a href="{}/thay-doi/{}/{}"><b class="num">{}</b><span data-ten>{}</span></a><small>Thay {}. {} trên {} điều có điều cũ tương ứng</small></li>"#,
                app.base,
                esc(&m.id),
                esc(&k.id),
                esc(&loai_so(m)),
                esc(&ten_gon(m)),
                esc(&loai_so(k)),
                fmt_num(c.ghep),
                fmt_num(c.tong)
            ))
        })
        .collect();
    if muc.is_empty() {
        return String::new();
    }
    let (dau, sau) = muc.split_at(muc.len().min(CAP_HIEN));
    let mut s = format!(
        r#"<h2 class="sec" id="thay-the">{}</h2><ul class="td-ds">{}</ul>"#,
        match nhom {
            Nhom::Luat => "Luật mới thay luật cũ",
            Nhom::NghiDinh => "Nghị định mới thay nghị định cũ",
        },
        dau.concat()
    );
    if !sau.is_empty() {
        let _ = write!(
            s,
            r#"<details class="td-nam"><summary>Các cặp trước đó <small class="num">{} cặp</small></summary><ul class="td-ds">{}</ul></details>"#,
            fmt_num(sau.len()),
            sau.concat()
        );
    }
    s
}

/// Số điều khác nhau mà một văn bản sửa ở mọi luật, và số luật.
fn dem(l: &LanSua) -> (usize, usize) {
    let dieu: HashSet<(&str, &str)> = l
        .nhom
        .iter()
        .flat_map(|n| {
            n.lenh
                .iter()
                .filter(|x| !x.vi_tri.dieu.is_empty())
                .map(|x| (n.dich.as_str(), x.vi_tri.dieu.as_str()))
        })
        .collect();
    (dieu.len(), l.nhom.len())
}

/// Danh sách mọi văn bản sửa đổi có trang so sánh, mới trước, gom theo năm.
pub fn danh_sach(app: &App, nhom: Nhom) -> String {
    let kho = app.thay_doi.lay();
    let mut nam: BTreeMap<std::cmp::Reverse<String>, Vec<(&CatItem, &LanSua)>> = BTreeMap::new();
    for l in kho.lan_sua().iter().rev() {
        // Văn bản chỉ sửa phụ lục thì không có điều nào để đặt cạnh nhau.
        if let Some(c) = tra(app, &l.id).filter(|c| nhom.cua(c) && dem(l).0 > 0) {
            nam.entry(std::cmp::Reverse(c.nam()))
                .or_default()
                .push((c, l));
        }
    }
    let tong: usize = nam.values().map(Vec::len).sum();
    let mut s = String::from(
        r#"<h1>Thay đổi gì?</h1><p class="lede">Chọn một văn bản để xem điều cũ đặt cạnh điều mới, chỗ khác nhau được đánh dấu. Máy tự ghép; khi cần căn cứ pháp lý hãy đối chiếu văn bản gốc.</p><nav class="chips facet" aria-label="Loại văn bản">"#,
    );
    for (n, duoi, ten) in [
        (Nhom::Luat, "", "Luật, bộ luật, pháp lệnh"),
        (Nhom::NghiDinh, "?loai=nghi-dinh", "Nghị định"),
    ] {
        let _ = write!(
            s,
            r#"<a class="chip" href="{}/thay-doi{duoi}"{}>{ten}</a>"#,
            app.base,
            if n == nhom {
                r#" aria-current="true""#
            } else {
                ""
            }
        );
    }
    let _ = write!(
        s,
        r#"</nav>{}<h2 class="sec" id="sua-doi">{} <small class="num">{} văn bản</small></h2>"#,
        ds_cap(app, nhom),
        match nhom {
            Nhom::Luat => "Luật sửa đổi, bổ sung",
            Nhom::NghiDinh => "Nghị định sửa đổi, bổ sung",
        },
        fmt_num(tong)
    );
    if tong == 0 {
        s.push_str(r#"<p class="empty">Kho chưa có văn bản sửa đổi nào ghép được.</p>"#);
    }
    // Ba năm gần nhất mở sẵn, các năm trước gập lại.
    for (i, (n, ds)) in nam.iter().enumerate() {
        let _ = write!(
            s,
            r#"<details class="td-nam"{}><summary>{} <small class="num">{} văn bản</small></summary><ul class="td-ds">"#,
            if i < 3 { " open" } else { "" },
            if n.0.is_empty() {
                "Chưa rõ năm"
            } else {
                &n.0
            },
            ds.len()
        );
        for (c, l) in ds {
            let (d, k) = dem(l);
            let mut ten: Vec<String> = l
                .nhom
                .iter()
                .filter_map(|n| tra(app, &n.dich))
                .take(4)
                .map(ten_gon)
                .collect();
            if k > ten.len() {
                ten.push(format!("và {} văn bản khác", k - ten.len()));
            }
            let _ = write!(
                s,
                r#"<li><a href="{}/thay-doi/{}"><b class="num">{}</b><span data-ten>{}</span></a><small>Sửa {} điều: <span data-ten>{}</span></small></li>"#,
                app.base,
                esc(&c.id),
                esc(&loai_so(c)),
                esc(&ten_gon(c)),
                fmt_num(d),
                esc(&ten.join("; "))
            );
        }
        s.push_str("</ul></details>");
    }
    layout(
        app,
        Page {
            title: "Thay đổi gì?",
            q: "",
            cur: "",
            hero: None,
            body: s,
            desc: match nhom {
                Nhom::Luat => "So sánh điều cũ và điều mới của các luật sửa đổi, bổ sung.",
                Nhom::NghiDinh => "So sánh điều cũ và điều mới của các nghị định sửa đổi, bổ sung.",
            }
            .into(),
            canon: Some(match nhom {
                Nhom::Luat => "/thay-doi".into(),
                Nhom::NghiDinh => "/thay-doi?loai=nghi-dinh".into(),
            }),
        },
    )
}

/// Dấu trên trang văn bản: lối vào trang so sánh và các điều đã bị sửa.
#[derive(Debug, Default)]
pub struct Dau {
    /// Khối đầu trang (rỗng khi không có gì để nói).
    pub dau_trang: String,
    /// Neo của điều → dòng "Đã được sửa bởi ...".
    pub dieu: HashMap<String, String>,
}

/// Dấu cho trang của `d`; rỗng khi kho lần sửa chưa đọc xong.
pub fn dau(app: &App, d: &VanBan) -> Dau {
    let mut out = Dau::default();
    let Some(kho) = app.thay_doi.san() else {
        return out;
    };
    if let Some(l) = kho.theo_id(&d.id).filter(|l| dem(l).0 > 0) {
        let (n, k) = dem(l);
        let _ = write!(
            out.dau_trang,
            r#"<p class="td-vao"><a class="pbtn" href="{}/thay-doi/{}">Xem điều cũ cạnh điều mới</a><span>Văn bản này sửa {} điều của {k} văn bản.</span></p>"#,
            app.base,
            esc(&d.id),
            fmt_num(n)
        );
    }
    for c in kho
        .cap_thay()
        .iter()
        .filter(|c| c.moi == d.id || c.cu == d.id)
    {
        let la_moi = c.moi == d.id;
        let Some(kia) = tra(app, if la_moi { &c.cu } else { &c.moi }) else {
            continue;
        };
        let _ = write!(
            out.dau_trang,
            r#"<p class="td-vao"><a class="pbtn" href="{}/thay-doi/{}/{}">{}</a><span>{} {}.</span></p>"#,
            app.base,
            esc(&c.moi),
            esc(&c.cu),
            if la_moi {
                "So với văn bản cũ"
            } else {
                "So với văn bản mới"
            },
            if la_moi {
                "Văn bản này thay"
            } else if kia.tinh_trang == "chua_co_hieu_luc" {
                "Văn bản này sẽ được thay bằng"
            } else {
                "Văn bản này đã được thay bằng"
            },
            esc(&loai_so(kia))
        );
    }
    let mut lan: Vec<&str> = Vec::new();
    for l in kho.sua_van_ban(&d.id) {
        let Some(c) = tra(app, &l.id) else { continue };
        // Neo theo thứ tự luật trên trang so sánh.
        let Some(k) = l.nhom.iter().position(|n| n.dich == d.id) else {
            continue;
        };
        lan.push(&l.id);
        let mut da: HashSet<&str> = HashSet::new();
        for x in &l.nhom[k].lenh {
            let so = x.vi_tri.dieu.as_str();
            if so.is_empty() || x.loi.is_some() || !da.insert(so) {
                continue;
            }
            let neo = super::search::anchor_of(so);
            let e = out.dieu.entry(neo.clone()).or_default();
            if !e.is_empty() {
                e.push_str(", ");
            }
            let _ = write!(
                e,
                r#"<a href="{}/thay-doi/{}#l{}-{neo}">{}</a>"#,
                app.base,
                esc(&l.id),
                k + 1,
                esc(&loai_so(c))
            );
        }
    }
    if !lan.is_empty() {
        let ds: Vec<String> = lan
            .iter()
            .rev()
            .filter_map(|i| tra(app, i))
            .map(|c| {
                format!(
                    r#"<a href="{}/thay-doi/{}">{}</a>"#,
                    app.base,
                    esc(&c.id),
                    esc(&loai_so(c))
                )
            })
            .collect();
        let _ = write!(
            out.dau_trang,
            r#"<p class="warn sua" role="note">{ICON_WARN}<span><b>Đây là bản ban hành ban đầu, đã có {} văn bản sửa.</b> Điều nào máy nhận ra đã sửa thì có ghi chú ngay dưới tên điều; có thể còn sót. Xem thay đổi: {}.</span></p>"#,
            lan.len(),
            ds.join(", ")
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn danh_dau_tu_doi() {
        let (h, doi) = hai_cot(
            &d(&["1. Tòa án nhân dân cấp huyện có thẩm quyền xét xử."]),
            &d(&["1. Tòa án nhân dân khu vực có thẩm quyền xét xử."]),
            false,
            false,
        );
        assert!(doi);
        assert!(h.contains("nhân dân <del>cấp huyện</del> có"), "{h}");
        assert!(h.contains("nhân dân <ins>khu vực</ins> có"), "{h}");
    }

    /// Kiểu bỏ dấu, dấu câu, hoa thường không phải thay đổi nội dung.
    #[test]
    fn khac_kieu_go_khong_phai_thay_doi() {
        let (_, doi) = hai_cot(
            &d(&["a) Văn hoá, thuỷ lợi;"]),
            &d(&["a) Văn hóa, thủy lợi."]),
            false,
            false,
        );
        assert!(!doi);
        // Khác dấu thật thì phải thấy, trừ khi một bên là bản OCR.
        let (cu, moi) = (
            d(&["1. Thẩm quyền của toà."]),
            d(&["1. Thâm quyên của tòa."]),
        );
        assert!(hai_cot(&cu, &moi, false, false).1);
        assert!(!hai_cot(&cu, &moi, true, false).1);
    }

    #[test]
    fn dong_them_dung_mot_minh() {
        let (h, _) = hai_cot(
            &d(&["1. Nhà nước hỗ trợ.", "2. Khen thưởng người có công."]),
            &d(&[
                "1. Nhà nước hỗ trợ.",
                "2. Doanh nghiệp phải báo cáo hằng năm.",
                "3. Khen thưởng người có công.",
            ]),
            false,
            false,
        );
        assert!(
            h.contains(
                r#"<p class="cu trong" aria-hidden="true"></p><p class="mo k"><ins>2. Doanh nghiệp"#
            ),
            "{h}"
        );
        assert!(h.contains("<del>2</del>. Khen thưởng"), "{h}");
    }

    /// "." thành ";" ở cuối dòng không được tô; chữ đổi trong dòng thì có.
    #[test]
    fn dau_cuoi_dong_khong_to() {
        let (h, _) = hai_cot(
            &d(&["2. Xây dựng căn cứ quân sự."]),
            &d(&["2. Làm căn cứ quân sự;"]),
            false,
            false,
        );
        assert!(h.contains("<del>Xây dựng</del> căn cứ quân sự.</p>"), "{h}");
        assert!(h.contains("<ins>Làm</ins> căn cứ quân sự;</p>"), "{h}");
    }

    #[test]
    fn chu_duoc_thoat() {
        let (h, _) = hai_cot(&d(&["1. <b> cũ"]), &d(&["1. <b> mới"]), false, false);
        assert!(!h.contains("<b>") && h.contains("&lt;"));
    }
}
