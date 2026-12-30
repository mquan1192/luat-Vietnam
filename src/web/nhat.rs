//! Trang "Luật Nhật": đọc luật Nhật Bản với bản dịch tham khảo đặt cạnh nguyên văn, và ô tìm riêng.
//! Kho nằm gọn trong bộ nhớ (vài MB), không dùng chung chỉ mục với luật Việt Nam. Xem `crate::nhat`.

use super::html::{
    esc, fmt_num, layout, not_found, qs, so_btn, Page, ICON_BUA, ICON_VB, ICON_WARN,
};
use super::tu_dien::gap;
use super::App;
use crate::nhat::{Dich, DichDieu, Dieu, Dong, Luat, MucLuat, Nut, O_BANG};
use anyhow::Result;
use axum::extract::{Path as AxPath, Query, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use serde::Deserialize;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Arc;
use unicode_normalization::UnicodeNormalization;

/// Số kết quả tối đa của một lượt tìm.
const TOI_DA: usize = 40;
const LUU_Y: &str = "Bản tiếng Việt là bản dịch tham khảo do QLaw soạn, không phải bản dịch chính thức. Khi cần căn cứ pháp lý, hãy dùng nguyên văn tiếng Nhật và hỏi cơ quan có thẩm quyền ở Nhật.";
const E_GOV: &str = "https://laws.e-gov.go.jp";

/// Cách nói quen dùng của người Việt ở Nhật → chữ dùng trong bản dịch. Cột trái không dấu, chữ thường.
const DONG_NGHIA: [(&str, &str); 58] = [
    ("nghi viec", "thôi việc"),
    ("phat tien", "tiền phạt vi phạm bồi thường"),
    ("thai san", "trước và sau khi sinh"),
    ("tang ca", "làm thêm giờ"),
    ("zangyo", "làm thêm giờ"),
    ("lam dem", "làm việc ban đêm"),
    ("yukyu", "nghỉ phép hằng năm có lương"),
    ("nghi phep nam", "nghỉ phép hằng năm"),
    ("nghi co luong", "nghỉ phép hằng năm có lương"),
    ("duoi viec", "sa thải"),
    ("bi duoi", "sa thải"),
    ("cho nghi viec", "sa thải"),
    ("no luong", "trả lương"),
    ("cham luong", "trả lương"),
    ("quyt luong", "trả lương"),
    ("tru luong", "khấu trừ lương trả lương"),
    ("giu luong", "tiết kiệm bắt buộc trả lương"),
    ("that nghiep", "trợ cấp cơ bản thất nghiệp"),
    ("tien that nghiep", "trợ cấp cơ bản thất nghiệp"),
    ("koyou hoken", "bảo hiểm việc làm thất nghiệp"),
    ("hello work", "cơ quan ổn định việc làm công"),
    ("ikukyu", "nghỉ chăm con"),
    ("nghi nuoi con", "nghỉ chăm con"),
    ("con om", "nghỉ phép chăm con ốm"),
    ("sekuhara", "quấy rối tình dục"),
    ("saitei chingin", "tiền lương tối thiểu"),
    ("rosai", "tai nạn lao động"),
    ("roudousaigai", "tai nạn lao động"),
    ("nenkin", "lương hưu"),
    ("rut nenkin", "trợ cấp rút một lần"),
    ("lay lai nenkin", "trợ cấp rút một lần"),
    ("dattai", "trợ cấp rút một lần"),
    ("shakai hoken", "bảo hiểm y tế lương hưu"),
    ("hoken", "bảo hiểm"),
    ("juminzei", "thuế cư trú"),
    ("thue thi dan", "thuế cư trú"),
    ("visa", "tư cách lưu trú"),
    ("gia han visa", "gia hạn thời hạn lưu trú"),
    ("doi visa", "thay đổi tư cách lưu trú"),
    ("the ngoai kieu", "thẻ cư trú"),
    ("zairyu", "thẻ cư trú"),
    ("eijuu", "vĩnh trú"),
    ("vinh tru", "vĩnh trú"),
    ("baito", "hoạt động ngoài tư cách lưu trú"),
    ("lam them ngoai gio hoc", "hoạt động ngoài tư cách lưu trú"),
    ("tu nghiep sinh", "thực tập sinh kỹ năng"),
    ("ginou jisshu", "thực tập kỹ năng"),
    ("tokutei", "kỹ năng đặc định"),
    ("ikusei", "đào tạo lao động"),
    ("nghiep doan", "đoàn thể quản lý"),
    ("giu ho chieu", "giữ hộ chiếu thẻ cư trú"),
    ("chuyen cong ty", "đổi nơi tiếp nhận"),
    ("chuyen viec", "đổi nơi tiếp nhận"),
    ("om dau", "trợ cấp ốm đau"),
    ("vien phi", "chi phí điều trị cao"),
    ("nguoi phu thuoc", "khấu trừ người phụ thuộc"),
    ("bi danh", "bạo lực đe dọa"),
    ("nhap tich", "nhập quốc tịch"),
];

pub struct Muc {
    pub m: MucLuat,
    pub luat: Luat,
    pub dich: Dich,
}

impl Muc {
    /// Bản dịch của một điều và việc nó còn khớp nguyên văn hay không.
    fn dich_cua(&self, d: &Dieu) -> Option<(&DichDieu, bool)> {
        self.dich
            .dieu
            .get(&d.khoa)
            .map(|x| (x, x.dau.is_empty() || x.dau == d.dau()))
    }

    fn so_da_dich(&self) -> usize {
        self.luat
            .dieu()
            .filter(|d| self.dich.dieu.contains_key(&d.khoa))
            .count()
    }
}

/// Vị trí một điều: (thứ tự luật, thứ tự nút trong luật).
type ViTri = (u32, u32);

pub struct Kho {
    pub dm: crate::nhat::DanhMuc,
    pub muc: Vec<Muc>,
    vi_tri: Vec<ViTri>,
    /// Từ → các điều chứa nó và trọng số. Chỉ mục có dấu và không dấu tách riêng.
    co_dau: HashMap<String, Vec<(u32, f32)>>,
    khong_dau: HashMap<String, Vec<(u32, f32)>>,
    /// Chữ của điều đã dịch, bỏ dấu, các từ cách nhau một dấu cách, để thưởng cụm liền nhau.
    phang: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Trung {
    pub luat: usize,
    pub nut: usize,
    pub diem: f32,
}

fn tu(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
}

fn la_nhat(c: char) -> bool {
    matches!(c, '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '々' | '〇')
}

impl Kho {
    /// `None` khi thư mục dữ liệu không có kho luật Nhật.
    pub fn nap(root: &Path) -> Result<Option<Kho>> {
        if !root.join(crate::nhat::DIR).join("danh-muc.json").exists() {
            return Ok(None);
        }
        let dm = crate::nhat::doc_danh_muc(root)?;
        let mut muc = Vec::new();
        for m in &dm.luat {
            // Một luật hỏng không được làm mất cả mục.
            match crate::nhat::doc_luat(root, &m.khoa)
                .and_then(|l| Ok((l, crate::nhat::doc_dich_file(root, &m.khoa)?)))
            {
                Ok((luat, dich)) => muc.push(Muc {
                    m: m.clone(),
                    luat,
                    dich,
                }),
                Err(e) => eprintln!("Luật Nhật: bỏ qua {} ({e:#}).", m.khoa),
            }
        }
        let mut k = Kho {
            dm,
            muc,
            vi_tri: Vec::new(),
            co_dau: HashMap::new(),
            khong_dau: HashMap::new(),
            phang: Vec::new(),
        };
        k.lap_chi_muc();
        Ok(Some(k))
    }

    fn lap_chi_muc(&mut self) {
        for (i, m) in self.muc.iter().enumerate() {
            for (j, n) in m.luat.nut.iter().enumerate() {
                let Nut::Dieu(d) = n else { continue };
                let Some((dd, _)) = m.dich_cua(d) else {
                    continue;
                };
                let so = self.vi_tri.len() as u32;
                self.vi_tri.push((i as u32, j as u32));
                let ten = dd.ten.to_lowercase();
                let than = d
                    .dong
                    .iter()
                    .filter_map(|x| dd.dong.get(&x.khoa))
                    .fold(String::new(), |a, b| a + " " + b)
                    .to_lowercase();
                self.phang.push(format!(
                    " {} {} ",
                    tu(&gap(&ten)).collect::<Vec<_>>().join(" "),
                    tu(&gap(&than)).collect::<Vec<_>>().join(" ")
                ));
                let dai = tu(&than).count() as f32;
                let mut dem: HashMap<&str, (f32, f32)> = HashMap::new();
                for w in tu(&than) {
                    dem.entry(w).or_default().0 += 1.0;
                }
                for w in tu(&ten) {
                    dem.entry(w).or_default().1 = 1.0;
                }
                let mut kd: HashMap<String, f32> = HashMap::new();
                for (w, (tf, t)) in dem {
                    // Kiểu BM25: từ lặp nhiều tăng chậm dần, điều dài bị chia nhỏ; tên điều nặng hơn.
                    let ds = tf / (tf + 1.2 * (0.4 + 0.6 * dai / 200.0)) + 2.0 * t;
                    let x = kd.entry(gap(w)).or_default();
                    *x = x.max(ds);
                    self.co_dau.entry(w.to_string()).or_default().push((so, ds));
                }
                for (w, ds) in kd {
                    self.khong_dau.entry(w).or_default().push((so, ds));
                }
            }
        }
    }

    fn cham(&self, cau: &str) -> HashMap<u32, f32> {
        let cau: String = cau.nfc().collect::<String>().to_lowercase();
        let q: Vec<&str> = tu(&cau).collect();
        let mut diem: HashMap<u32, (f32, f32)> = HashMap::new();
        for w in &q {
            // Từ gõ có dấu thì chỉ khớp đúng dấu; gõ không dấu thì khớp mọi dấu.
            let k = gap(w);
            let ds = if k == *w {
                self.khong_dau.get(&k)
            } else {
                self.co_dau.get(*w)
            };
            let Some(ds) = ds else { continue };
            let idf = (1.0 + self.vi_tri.len() as f32 / ds.len() as f32).ln();
            for (i, d) in ds {
                let x = diem.entry(*i).or_default();
                x.0 += idf * d;
                x.1 += 1.0;
            }
        }
        let k: Vec<String> = q.iter().map(|w| gap(w)).collect();
        let n = q.len().max(1) as f32;
        diem.into_iter()
            .filter(|(_, (_, co))| *co * 2.0 >= n)
            .map(|(i, (d, co))| {
                let cap = k
                    .windows(2)
                    .filter(|w| self.phang[i as usize].contains(&format!(" {} {} ", w[0], w[1])))
                    .count() as f32;
                let day = co / n;
                (i, d * day * day * (1.0 + 0.6 * cap / (n - 1.0).max(1.0)))
            })
            .collect()
    }

    /// Tìm trong bản dịch (câu tiếng Việt) hoặc trong nguyên văn (câu có chữ Nhật).
    pub fn tim(&self, q: &str) -> Vec<Trung> {
        let q = q.trim();
        let mut out: Vec<Trung> = if q.chars().any(la_nhat) {
            self.tim_nhat(q)
        } else {
            let mut diem = self.cham(q);
            let k = tu(&gap(q)).collect::<Vec<_>>().join(" ");
            let kk = format!(" {k} ");
            for (go, them) in DONG_NGHIA {
                if kk.contains(&format!(" {go} ")) {
                    let cau = kk.replace(&format!(" {go} "), &format!(" {them} "));
                    for (i, d) in self.cham(&cau) {
                        let x = diem.entry(i).or_default();
                        *x = x.max(d);
                    }
                }
            }
            diem.into_iter()
                .map(|(i, diem)| {
                    let (l, n) = self.vi_tri[i as usize];
                    Trung {
                        luat: l as usize,
                        nut: n as usize,
                        diem,
                    }
                })
                .collect()
        };
        out.sort_by(|a, b| {
            b.diem
                .total_cmp(&a.diem)
                .then((a.luat, a.nut).cmp(&(b.luat, b.nut)))
        });
        // Bỏ phần đuôi khớp yếu, để danh sách không kéo dài vì vài từ chung chung.
        if let Some(dau) = out.first().map(|x| x.diem) {
            out.retain(|x| x.diem >= dau * 0.25);
        }
        out.truncate(TOI_DA);
        out
    }

    fn tim_nhat(&self, q: &str) -> Vec<Trung> {
        let w: Vec<&str> = q.split_whitespace().collect();
        let mut out = Vec::new();
        for (i, m) in self.muc.iter().enumerate() {
            for (j, n) in m.luat.nut.iter().enumerate() {
                let Nut::Dieu(d) = n else { continue };
                let mut diem = 0.0;
                let du = w.iter().all(|w| {
                    let t = d.ten.contains(w) || d.so == *w;
                    let c = d.dong.iter().filter(|x| x.chu.contains(w)).count() as f32;
                    diem += if t { 4.0 } else { 0.0 } + c / (c + 2.0);
                    t || c > 0.0
                });
                if du && !w.is_empty() {
                    if m.dich.dieu.contains_key(&d.khoa) {
                        diem += 1.0;
                    }
                    out.push(Trung {
                        luat: i,
                        nut: j,
                        diem,
                    });
                }
            }
        }
        out
    }
}

// ---- Dựng trang ----

/// Tên điều kiểu Việt từ khóa điều: `36-2` → "Điều 36-2", `f29` → "Phụ tắc Điều 29".
pub fn ten_so(khoa: &str) -> String {
    match (khoa.strip_prefix('f'), khoa.strip_prefix('b')) {
        (Some("0"), _) => "Phụ tắc".into(),
        (Some(n), _) => format!("Phụ tắc Điều {n}"),
        (_, Some(n)) => format!("Bảng phụ lục {n}"),
        _ if khoa == "0" => "Nội dung".into(),
        _ => format!("Điều {khoa}"),
    }
}

/// Số thứ tự kiểu Việt của một dòng: khoản "2.", điểm "(3)", điểm con "(a)".
fn nhan_vi(khoa: &str, nhieu_khoan: bool) -> String {
    let p: Vec<&str> = khoa.split('.').collect();
    let cuoi = p[p.len() - 1];
    if !khoa
        .chars()
        .all(|c| c.is_ascii_digit() || ".-~".contains(c))
    {
        return String::new();
    }
    match p.len() {
        1 if nhieu_khoan => format!("{cuoi}."),
        1 => String::new(),
        2 => format!("({cuoi})"),
        _ => match cuoi.parse::<u8>() {
            Ok(n @ 1..=26) if p.len() == 3 => format!("({})", (b'a' + n - 1) as char),
            _ => format!("({cuoi})"),
        },
    }
}

fn chu_dong(s: &str) -> String {
    match s.split_once(O_BANG) {
        Some((a, b)) => format!(
            "<b>{}</b><br>{}",
            esc(a),
            esc(b).replace(&esc(O_BANG), "<br>")
        ),
        None => esc(s),
    }
}

fn dong_html(s: &mut String, d: &Dieu, dd: Option<&DichDieu>) {
    let nhieu = d
        .dong
        .iter()
        .filter(|x| !x.khoa.contains('.') && x.khoa.starts_with(|c: char| c.is_ascii_digit()))
        .count()
        > 1;
    for x in &d.dong {
        let cap = x.khoa.matches('.').count().min(3);
        let _ = write!(s, r#"<div class="jr c{cap}">"#);
        if let Some(dd) = dd {
            let v = dd.dong.get(&x.khoa).map_or("", String::as_str);
            let n = nhan_vi(&x.khoa, nhieu);
            s.push_str(r#"<p class="jv" lang="vi">"#);
            if !n.is_empty() {
                let _ = write!(s, "<i>{}</i> ", esc(&n));
            }
            let _ = write!(s, "{}</p>", chu_dong(v));
        }
        s.push_str(r#"<p class="jj" lang="ja">"#);
        if !x.nhan.is_empty() {
            let _ = write!(s, "<i>{}</i> ", esc(&x.nhan));
        }
        let _ = write!(s, "{}</p></div>", chu_dong(&x.chu));
    }
}

/// Đoạn trích của một điều: dòng dịch chứa nhiều từ của câu tìm nhất, không có bản dịch thì nguyên văn.
fn trich(d: &Dieu, dd: Option<&DichDieu>, q: &str) -> (String, bool) {
    let cat = |s: &str| {
        if s.chars().count() <= 260 {
            return s.to_string();
        }
        let mut t: String = s.chars().take(260).collect();
        // Chữ Việt thì cắt ở ranh giới từ; chữ Nhật không có dấu cách nên cắt thẳng.
        if let Some(i) = t.rfind(' ').filter(|i| *i > t.len() / 2) {
            t.truncate(i);
        }
        t.push('…');
        t
    };
    if let (Some(dd), false) = (dd, q.chars().any(la_nhat)) {
        let k: Vec<String> = tu(&gap(q)).map(str::to_string).collect();
        let hay = |x: &&Dong| {
            let v = format!(
                " {} ",
                tu(&gap(dd.dong.get(&x.khoa).map_or("", String::as_str)))
                    .collect::<Vec<_>>()
                    .join(" ")
            );
            k.iter().filter(|w| v.contains(&format!(" {w} "))).count()
        };
        // max_by_key lấy phần tử cuối khi bằng nhau, nên duyệt ngược để ưu tiên dòng đầu.
        if let Some(x) = d.dong.iter().rev().max_by_key(hay) {
            return (cat(dd.dong.get(&x.khoa).map_or("", String::as_str)), false);
        }
    }
    let w = q.split_whitespace().next().unwrap_or("");
    let x = d
        .dong
        .iter()
        .find(|x| !w.is_empty() && x.chu.contains(w))
        .or(d.dong.first());
    (x.map(|x| cat(&x.chu)).unwrap_or_default(), true)
}

/// Đường dẫn của một điều đã lưu trong sổ ghi (`neo` dạng `d-36`); None khi luật, điều không còn.
pub(super) fn duong_dan_neo(app: &App, luat: &str, neo: &str) -> Option<String> {
    let m = app.nhat.as_ref()?.muc.iter().find(|x| x.m.khoa == luat)?;
    if neo.is_empty() {
        return Some(format!("{}/luat-nhat/{luat}", app.base));
    }
    let khoa = neo.strip_prefix("d-")?;
    let co = m.luat.dieu().any(|d| d.khoa == khoa);
    co.then(|| duong_dan(app, m, khoa))
}

fn duong_dan(app: &App, m: &Muc, khoa: &str) -> String {
    let xem = if m.dich.dieu.contains_key(khoa) || m.dich.dieu.is_empty() {
        ""
    } else {
        "?xem=het"
    };
    format!("{}/luat-nhat/{}{xem}#d-{khoa}", app.base, m.m.khoa)
}

fn o_tim(app: &App, q: &str) -> String {
    format!(
        r#"<form class="jtim" action="{b}/luat-nhat/tim" method="get" role="search" aria-label="Tìm trong luật Nhật"><input type="search" name="q" value="{q}" required placeholder="Ví dụ: tăng ca, rút nenkin, 解雇" aria-label="Từ khóa tiếng Việt hoặc tiếng Nhật" autocomplete="off"><button>{ICON_BUA}<span>Tìm trong luật Nhật</span></button></form>"#,
        b = app.base,
        q = esc(q)
    )
}

fn luu_y() -> String {
    format!(r#"<p class="warn" role="note">{ICON_WARN}<span>{LUU_Y}</span></p>"#)
}

fn ghi_nguon() -> String {
    format!(
        r#"<p class="legal">Nguyên văn: <a href="{E_GOV}" rel="noopener" target="_blank">e-Gov 法令検索</a> (Cơ quan Số Nhật Bản), theo giấy phép <a href="{E_GOV}/terms/" rel="noopener" target="_blank">PDL1.0</a>. QLaw tách điều khoản và dịch sang tiếng Việt; phần này không do nhà nước Nhật Bản làm. Bản dịch tiếng Anh của Bộ Tư pháp Nhật xem ở <a href="https://www.japaneselawtranslation.go.jp/en/laws" rel="noopener" target="_blank">Japanese Law Translation</a>.</p>"#
    )
}

pub fn trang_chinh(app: &App, kho: &Kho) -> String {
    let da_dich: usize = kho.muc.iter().map(Muc::so_da_dich).sum();
    let tong: usize = kho.muc.iter().map(|m| m.luat.dieu().count()).sum();
    let mut s = format!(
        r#"{tab}<h1>Luật Nhật cho người Việt</h1><p class="lede">{nl} luật Nhật Bản hay cần khi sống và làm việc ở Nhật, nguyên văn tiếng Nhật kèm bản dịch tham khảo. Đã dịch {dd} trên {t} điều. Phần này tách riêng với luật Việt Nam.</p>{tim}{luu_y}"#,
        tab = super::html::tab_quoc_te(app, "luat-nhat"),
        nl = kho.muc.len(),
        dd = fmt_num(da_dich),
        t = fmt_num(tong),
        tim = o_tim(app, ""),
        luu_y = luu_y(),
    );
    for c in &kho.dm.chu_de {
        let _ = write!(
            s,
            r#"<section class="jcd" id="{k}"><h2 class="sec">{t}</h2><p class="lede">{m}</p>"#,
            k = esc(&c.khoa),
            t = esc(&c.ten),
            m = esc(&c.mo_ta)
        );
        let mut th = String::new();
        for t in kho.dm.tinh_huong.iter().filter(|t| t.chu_de == c.khoa) {
            let mut lk = String::new();
            for x in &t.dieu {
                let Some((l, d)) = x.split_once('#') else {
                    continue;
                };
                let Some(m) = kho.muc.iter().find(|m| m.m.khoa == l) else {
                    continue;
                };
                let _ = write!(
                    lk,
                    r#"<a href="{}">{}, {}</a>"#,
                    esc(&duong_dan(app, m, d)),
                    ten_so(d),
                    esc(&m.m.ten_vi)
                );
            }
            if !lk.is_empty() {
                let _ = write!(th, "<li><b>{}</b><span>{lk}</span></li>", esc(&t.hoi));
            }
        }
        if !th.is_empty() {
            let _ = write!(
                s,
                r#"<h3 class="jh">Tình huống hay gặp</h3><ul class="jth">{th}</ul>"#
            );
        }
        s.push_str(r#"<ul class="jluat">"#);
        for m in kho.muc.iter().filter(|m| m.m.chu_de == c.khoa) {
            let n = m.so_da_dich();
            let t = m.luat.dieu().count();
            let dich = if n == 0 {
                format!("Chưa dịch, {t} điều nguyên văn")
            } else if n == t {
                format!("Đã dịch cả {t} điều")
            } else {
                format!("Đã dịch {n}/{t} điều")
            };
            let _ = write!(
                s,
                r#"<li><a href="{b}/luat-nhat/{k}"><strong>{vi}</strong><span lang="ja">{ja}</span><small>{mt}</small><em>{dich}</em></a></li>"#,
                b = app.base,
                k = m.m.khoa,
                vi = esc(&m.m.ten_vi),
                ja = esc(&m.luat.ten),
                mt = esc(&m.m.mo_ta),
            );
        }
        s.push_str("</ul></section>");
    }
    s.push_str(&ghi_nguon());
    layout(
        app,
        Page {
            title: "Luật Nhật cho người Việt",
            q: "",
            cur: "luat-nhat",
            hero: None,
            body: s,
            desc: "Tra cứu luật Nhật Bản bằng tiếng Việt: lao động, cư trú và visa, bảo hiểm, lương hưu, thuế, thực tập sinh, kỹ năng đặc định. Bản dịch tham khảo đặt cạnh nguyên văn.".into(),
            canon: Some("/luat-nhat".into()),
        },
    )
}

pub fn trang_tim(app: &App, kho: &Kho, q: &str) -> String {
    let kq = if q.is_empty() { Vec::new() } else { kho.tim(q) };
    let mut s = format!(
        r#"<p class="kind"><a href="{b}/luat-nhat">Luật Nhật cho người Việt</a></p><h1>Tìm trong luật Nhật</h1>{tim}"#,
        b = app.base,
        tim = o_tim(app, q)
    );
    if q.is_empty() {
        s.push_str(
            r#"<p class="lede">Gõ từ khóa tiếng Việt (có dấu hoặc không dấu) hoặc tiếng Nhật.</p>"#,
        );
    } else if kq.is_empty() {
        let _ = write!(
            s,
            r#"<div class="empty">{ICON_VB}<div><p>Chưa thấy điều nào khớp "{q}". Câu tiếng Việt chỉ tìm trong các điều đã dịch; điều chưa dịch tìm bằng tiếng Nhật.</p><p><a href="{b}/tim?q={qq}">Tìm câu này trong luật Việt Nam</a></p></div></div>"#,
            q = esc(q),
            b = app.base,
            qq = qs(q)
        );
    } else {
        let _ = write!(
            s,
            r#"<p class="lede">{} điều khớp trong luật Nhật Bản. <a href="{b}/tim?q={qq}">Tìm trong luật Việt Nam</a></p><h2 class="vh">Kết quả</h2><ol class="res">"#,
            kq.len(),
            b = app.base,
            qq = qs(q)
        );
        for t in &kq {
            let m = &kho.muc[t.luat];
            let Nut::Dieu(d) = &m.luat.nut[t.nut] else {
                continue;
            };
            let dd = m.dich.dieu.get(&d.khoa);
            let (doan, ja) = trich(d, dd, q);
            let ten = dd.map_or(d.ten.as_str(), |x| x.ten.as_str());
            let ten = if ten.is_empty() { d.so.as_str() } else { ten };
            let url = duong_dan(app, m, &d.khoa);
            let so = ten_so(&d.khoa);
            let vb = format!("{} ({}), Nhật Bản", m.m.ten_vi, m.luat.ten);
            let cot = match d.khoa.starts_with(|c: char| c.is_ascii_digit()) {
                true => format!(
                    r#"Điều<b class="num{}">{}</b>"#,
                    if d.khoa.len() > 3 { " s" } else { "" },
                    esc(&d.khoa)
                ),
                false => esc(&so),
            };
            let _ = write!(
                s,
                r#"<li class="hit"><div class="dieu">{cot}</div><div><h3><a href="{u}"{lt}>{ten}</a></h3><p class="vb"><span class="tag">Nhật Bản</span>{vi} <span lang="ja">{ja_ten}</span></p><p class="snip"{ls}>{doan}</p><div class="hact">{btn}</div></div></li>"#,
                u = esc(&url),
                lt = if dd.is_none() {
                    r#" lang="ja""#
                } else {
                    " data-ten"
                },
                ls = if ja { r#" lang="ja""# } else { r#" lang="vi""# },
                ten = esc(ten),
                vi = esc(&m.m.ten_vi),
                ja_ten = esc(&m.luat.ten),
                doan = esc(&doan).replace(&esc(O_BANG), ": "),
                btn = so_btn("", &so, ten, &vb, &url, &doan, q),
            );
        }
        s.push_str("</ol>");
    }
    s.push_str(&luu_y());
    s.push_str(&ghi_nguon());
    layout(
        app,
        Page {
            title: "Tìm trong luật Nhật",
            q: "",
            cur: "luat-nhat",
            hero: None,
            body: s,
            desc: "Kết quả tìm trong luật Nhật Bản.".into(),
            canon: None,
        },
    )
}

fn ngay_vn(iso: &str) -> String {
    chrono::NaiveDate::parse_from_str(iso, "%Y-%m-%d")
        .map_or_else(|_| iso.to_string(), |d| d.format("%d/%m/%Y").to_string())
}

/// `het`: hiện cả điều chưa dịch. Luật chưa dịch điều nào thì luôn hiện hết.
pub fn trang_luat(app: &App, m: &Muc, het: bool) -> String {
    let (n, t) = (m.so_da_dich(), m.luat.dieu().count());
    let het = het || n == 0;
    let hien = |d: &Dieu| het || m.dich.dieu.contains_key(&d.khoa);
    let (mut toc, mut body) = (String::new(), String::new());
    // Tên chương, mục chờ tới khi có điều được hiện mới ghi ra.
    let mut cho: Vec<(u8, String)> = Vec::new();
    for x in &m.luat.nut {
        match x {
            Nut::Muc { cap, ten } => {
                cho.retain(|(c, _)| c < cap);
                cho.push((*cap, ten.clone()));
            }
            Nut::Dieu(d) if hien(d) => {
                for (cap, ten) in cho.iter_mut().filter(|(_, t)| !t.is_empty()) {
                    let vi = m.dich.muc.get(ten.as_str());
                    let lv = (*cap).min(2);
                    let _ = write!(
                        body,
                        r#"<div class="jm"><h{h}{l1}>{t}</h{h}>{ja}</div>"#,
                        h = lv + 1,
                        l1 = if vi.is_none() {
                            r#" lang="ja""#
                        } else {
                            " data-ten"
                        },
                        t = esc(vi.unwrap_or(ten)),
                        ja = vi.map_or(String::new(), |_| format!(
                            r#"<span lang="ja">{}</span>"#,
                            esc(ten)
                        )),
                    );
                    let _ = write!(
                        toc,
                        r##"<a class="lv{lv}" href="#d-{k}" data-ten>{t}</a>"##,
                        k = esc(&d.khoa),
                        t = esc(vi.unwrap_or(ten))
                    );
                    ten.clear();
                }
                let dd = m.dich_cua(d);
                let so = ten_so(&d.khoa);
                let ten = dd.map_or(d.ten.as_str(), |(x, _)| x.ten.as_str());
                let url = duong_dan(app, m, &d.khoa);
                let (doan, _) = trich(d, dd.map(|x| x.0), "");
                let vb = format!("{} ({}), Nhật Bản", m.m.ten_vi, m.luat.ten);
                let _ = write!(
                    body,
                    r##"<section class="art jart{cls}" id="d-{k}"><h4><span>{so}.</span> <span class="t"{lt}>{ten}</span> <a class="p" href="#d-{k}" title="Liên kết tới điều này" aria-label="Liên kết tới {so}">§</a><span class="hb">{btn}</span></h4><p class="jso" lang="ja">{jso}{jten}</p>"##,
                    cls = if dd.is_none() { " jchua" } else { "" },
                    k = esc(&d.khoa),
                    lt = if dd.is_none() {
                        r#" lang="ja""#
                    } else {
                        " data-ten"
                    },
                    ten = esc(ten),
                    btn = so_btn("ic", &so, ten, &vb, &url, &doan, ""),
                    jso = esc(&d.so),
                    jten = if d.ten.is_empty() {
                        String::new()
                    } else {
                        format!("（{}）", esc(&d.ten))
                    },
                );
                match dd {
                    None => body.push_str(r#"<p class="jnote">Điều này chưa có bản dịch.</p>"#),
                    Some((_, false)) => body.push_str(r#"<p class="jnote cu">Nguyên văn đã được sửa sau khi dịch. Bản tiếng Việt dưới đây có thể đã cũ, hãy đọc nguyên văn.</p>"#),
                    _ => {}
                }
                dong_html(&mut body, d, dd.map(|x| x.0));
                body.push_str("</section>");
                let _ = write!(
                    toc,
                    r##"<a class="lv3" href="#d-{k}"{lt}>{so}. {ten}</a>"##,
                    k = esc(&d.khoa),
                    lt = if dd.is_none() {
                        r#" lang="ja""#
                    } else {
                        " data-ten"
                    },
                    ten = esc(ten)
                );
            }
            Nut::Dieu(_) => {}
        }
    }
    let l = &m.luat;
    let b = &app.base;
    let chon = if n == 0 || n == t {
        String::new()
    } else {
        let cur = |x: bool| if x { r#" aria-current="true""# } else { "" };
        format!(
            r#"<p class="jchon"><a class="pill" href="{b}/luat-nhat/{k}"{c1}>Điều đã dịch ({n})</a> <a class="pill" href="{b}/luat-nhat/{k}?xem=het"{c2}>Cả luật ({t})</a></p>"#,
            k = m.m.khoa,
            c1 = cur(!het),
            c2 = cur(het)
        )
    };
    let mut bao = String::new();
    if let Some(ng) = &m.m.tai_ngay {
        if l.ngay_hieu_luc.as_str() > hom_nay().as_str() {
            let _ = write!(
                bao,
                r#"<p class="warn het" role="note">{ICON_WARN}<span>Luật này chưa có hiệu lực. Ngày thi hành: {}.</span></p>"#,
                ngay_vn(ng)
            );
        }
    }
    if let Some(x) = l.sap_doi.first() {
        let _ = write!(
            bao,
            r#"<p class="warn" role="note">{ICON_WARN}<span>Luật này đã có lần sửa đổi sắp thi hành, gần nhất từ {} theo <span lang="ja">{}</span>. Trang này hiện bản có hiệu lực từ {}.</span></p>"#,
            ngay_vn(&x.ngay),
            esc(&x.luat),
            ngay_vn(&l.ngay_hieu_luc)
        );
    }
    if l.trich {
        let _ = write!(
            bao,
            r#"<p class="warn" role="note">{ICON_WARN}<span>Luật này rất dài, kho chỉ trích {t} điều hay cần. Đọc toàn văn ở <a href="{}" rel="noopener" target="_blank">e-Gov</a>.</span></p>"#,
            esc(&l.nguon)
        );
    }
    let sua = if l.luat_sua.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div><dt>Lần sửa đổi gần nhất</dt><dd lang="ja">{}</dd></div>"#,
            esc(&l.luat_sua)
        )
    };
    let s = format!(
        r##"<div class="doc jdoc"><details class="toc" open><summary>{ICON_VB}Mục lục</summary><nav aria-label="Mục lục">{toc}</nav></details><article><p class="kind"><a href="{b}/luat-nhat">Luật Nhật cho người Việt</a></p><h1>{vi}</h1><p class="jten" lang="ja">{ja}</p>{luu_y}{bao}{chon}<div class="body jbody">{body}</div></article><aside class="side"><div class="box" id="nguon"><h2>Nguồn</h2><dl class="num"><div><dt>Lấy từ</dt><dd><a href="{nguon}" rel="noopener" target="_blank">e-Gov 法令検索</a></dd></div><div><dt>Số hiệu</dt><dd lang="ja">{so}</dd></div><div><dt>Ngày ban hành</dt><dd>{bh}</dd></div><div><dt>Bản có hiệu lực từ</dt><dd>{hl}</dd></div>{sua}<div><dt>Ngày lấy</dt><dd>{lay}</dd></div><div><dt>Phạm vi</dt><dd>Điều khoản chính, bảng phụ lục, phụ tắc gốc. Không gồm phụ tắc của các luật sửa đổi.</dd></div></dl><div class="acts"><a href="{nguon}" rel="noopener" target="_blank">Mở trang nguồn</a></div></div></aside></div>{gn}"##,
        vi = esc(&m.m.ten_vi),
        ja = esc(&l.ten),
        luu_y = luu_y(),
        nguon = esc(&l.nguon),
        so = esc(&l.so_hieu),
        bh = ngay_vn(&l.ngay_ban_hanh),
        hl = ngay_vn(&l.ngay_hieu_luc),
        lay = ngay_vn(&l.ngay_lay),
        gn = ghi_nguon(),
    );
    let title = format!("{} ({})", m.m.ten_vi, l.ten);
    layout(
        app,
        Page {
            title: &title,
            q: "",
            cur: "luat-nhat",
            hero: None,
            body: s,
            desc: format!(
                "{} của Nhật Bản ({}): {} Bản dịch tham khảo đặt cạnh nguyên văn.",
                m.m.ten_vi, l.ten, m.m.mo_ta
            ),
            canon: Some(format!("/luat-nhat/{}", m.m.khoa)),
        },
    )
}

fn hom_nay() -> String {
    chrono::Utc::now().format("%Y-%m-%d").to_string()
}

// ---- Đường dẫn ----

type St = State<Arc<App>>;

#[derive(Deserialize, Default)]
pub struct TimQ {
    #[serde(default)]
    q: String,
    #[serde(default)]
    xem: String,
}

fn khong_co(app: &App) -> Response {
    (StatusCode::NOT_FOUND, Html(not_found(app))).into_response()
}

pub async fn chinh(State(app): St) -> Response {
    match &app.nhat {
        Some(k) => Html(trang_chinh(&app, k)).into_response(),
        None => khong_co(&app),
    }
}

pub async fn tim(State(app): St, Query(q): Query<TimQ>) -> Response {
    let cau: String = q.q.trim().chars().take(200).collect();
    match &app.nhat {
        Some(k) => Html(trang_tim(&app, k, &cau)).into_response(),
        None => khong_co(&app),
    }
}

pub async fn luat(State(app): St, AxPath(khoa): AxPath<String>, Query(q): Query<TimQ>) -> Response {
    let m = app
        .nhat
        .as_ref()
        .and_then(|k| k.muc.iter().find(|m| m.m.khoa == khoa));
    match m {
        Some(m) => Html(trang_luat(&app, m, q.xem == "het")).into_response(),
        None => khong_co(&app),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_va_nhan() {
        assert_eq!(ten_so("36-2"), "Điều 36-2");
        assert_eq!(ten_so("f29"), "Phụ tắc Điều 29");
        assert_eq!(ten_so("b1"), "Bảng phụ lục 1");
        assert_eq!(nhan_vi("2", true), "2.");
        assert_eq!(nhan_vi("1", false), "");
        assert_eq!(nhan_vi("1.3", false), "(3)");
        assert_eq!(nhan_vi("1.3.2", false), "(b)");
        assert_eq!(nhan_vi("1.b1.2", false), "");
    }

    #[test]
    fn dong_nghia_khong_dau() {
        for (go, _) in DONG_NGHIA {
            assert_eq!(gap(go), go);
        }
    }
}
