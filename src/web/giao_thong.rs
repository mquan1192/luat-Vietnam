//! Tra mức phạt giao thông: trang `/giao-thong/muc-phat` và thẻ mức phạt trên trang kết quả tìm.
//! Số liệu lấy từ `muc_phat::Bang`; ở đây chỉ hiểu câu gõ (nhóm lỗi, loại xe, số km/h) và hiện lại.

use std::collections::BTreeSet;
use std::fmt::Write;
use std::sync::OnceLock;

use chrono::NaiveDate;
use regex::Regex;
use unicode_normalization::UnicodeNormalization;

use super::html::{esc, layout, qs, Page};
use super::tu_dien::gap;
use super::App;
use crate::build::vn_date;
use crate::muc_phat::{Bang, Chinh, Kem, LoaiKem, Loi};

const NHOM_TXT: &str = include_str!("loi-giao-thong.txt");
pub const DUONG: &str = "/giao-thong/muc-phat";
/// Số dòng nhiều nhất của thẻ ở trang kết quả.
const THE_TOI_DA: usize = 6;

/// Loại xe, người: mã trong bảng, nhãn, cách gọi trong câu tìm (đã gập dấu, cụm dài đứng trước).
const XE: [(&str, &str, &[&str]); 8] = [
    (
        "o-to",
        "Ô tô",
        &[
            "xe o to",
            "o to",
            "oto",
            "xe hoi",
            "xe tai",
            "xe khach",
            "ban tai",
            "xe con",
            "container",
        ],
    ),
    (
        "xe-may",
        "Xe máy",
        &[
            "xe may dien",
            "xe may",
            "mo to",
            "moto",
            "xe gan may",
            "xe tay ga",
            "xe so",
        ],
    ),
    (
        "xe-dap",
        "Xe đạp, xe thô sơ",
        &[
            "xe dap may",
            "xe dap dien",
            "xe dap",
            "xich lo",
            "xe tho so",
        ],
    ),
    (
        "chuyen-dung",
        "Xe máy chuyên dùng",
        &["xe may chuyen dung", "may keo", "xe nang", "xe cau"],
    ),
    (
        "nguoi",
        "Người đi bộ, người khác",
        &["nguoi di bo", "di bo"],
    ),
    (
        "chu-xe",
        "Chủ xe",
        &["chu xe", "chu phuong tien", "giao xe"],
    ),
    (
        "van-tai",
        "Đơn vị vận tải",
        &["don vi van tai", "kinh doanh van tai"],
    ),
    ("khac", "Đào tạo, đăng kiểm, sản xuất biển số", &[]),
];

struct CachGoi {
    cum: String,
    /// Còn nghĩa ngoài giao thông.
    mo_ho: bool,
    /// Tự nó là lỗi.
    la_loi: bool,
}

pub struct Nhom {
    pub id: &'static str,
    pub ten: &'static str,
    goi: Vec<CachGoi>,
    /// Hoặc của các nhóm "và".
    co: Vec<Vec<String>>,
    tru: Vec<&'static str>,
    dieu: Vec<&'static str>,
}

fn doc_nhom(src: &'static str) -> Vec<Nhom> {
    let cum = |s: &'static str| s.split(';').map(str::trim).filter(|x| !x.is_empty());
    src.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .filter_map(|l| {
            let f: Vec<&'static str> = l.split('|').map(str::trim).collect();
            let [id, ten, goi, co, tru, dieu] = f[..] else {
                return None;
            };
            Some(Nhom {
                id,
                ten,
                goi: cum(goi)
                    .map(|g| CachGoi {
                        cum: g.trim_start_matches(['*', '!']).to_string(),
                        mo_ho: g.starts_with('*'),
                        la_loi: g.starts_with('!'),
                    })
                    .collect(),
                co: cum(co)
                    .map(|c| c.split('+').map(|x| x.trim().to_string()).collect())
                    .collect(),
                tru: cum(tru).collect(),
                dieu: dieu.split(',').map(str::trim).collect(),
            })
        })
        .collect()
}

pub fn nhom() -> &'static [Nhom] {
    static N: OnceLock<Vec<Nhom>> = OnceLock::new();
    N.get_or_init(|| doc_nhom(NHOM_TXT))
}

/// Chữ của hành vi sau khi bỏ các vế "trừ ...", vì vế đó nhắc hành vi khác.
fn chu_chinh(s: &str) -> String {
    static NGOAC: OnceLock<Regex> = OnceLock::new();
    let r = NGOAC.get_or_init(|| Regex::new(r"\(trừ [^)]*\)").expect("regex cố định"));
    r.replace_all(&s.to_lowercase(), "")
        .split(';')
        .map(|v| {
            [", trừ ", " trừ các ", " trừ hành vi ", " trừ trường hợp "]
                .iter()
                .filter_map(|t| v.find(t))
                .min()
                .map_or(v, |i| &v[..i])
        })
        .collect::<Vec<_>>()
        .join(";")
}

impl Nhom {
    fn gom(&self, l: &Loi) -> bool {
        if !self.dieu.contains(&l.dieu.as_str()) {
            return false;
        }
        let h = chu_chinh(&l.hanh_vi);
        self.co
            .iter()
            .any(|v| v.iter().all(|c| c == "*" || h.contains(c.as_str())))
            && !self.tru.iter().any(|t| h.contains(t))
    }
}

pub(super) fn tu(s: &str) -> Vec<String> {
    s.nfc()
        .collect::<String>()
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(String::from)
        .collect()
}

/// Các chữ và dấu của một từ, không kể thứ tự: "túy" và "tuý" như nhau.
pub(super) fn chu_dau(w: &str) -> Vec<char> {
    let mut v: Vec<char> = w.nfd().collect();
    v.sort_unstable();
    v
}

/// Câu gõ đã tách từ. Gõ có dấu thì so cả dấu ("độ xe" khác "đỗ xe"), gõ không dấu thì so không dấu.
struct Cau {
    tu: Vec<String>,
    kd: Vec<String>,
    co_dau: bool,
}

impl Cau {
    fn new(q: &str) -> Self {
        let tu = tu(q);
        Cau {
            kd: tu.iter().map(|w| gap(w)).collect(),
            co_dau: tu.iter().any(|w| !w.is_ascii()),
            tu,
        }
    }

    /// Có cụm (viết có dấu) đứng liền trong câu.
    fn co(&self, cum: &str) -> bool {
        let c = tu(cum);
        if c.is_empty() || c.len() > self.tu.len() {
            return false;
        }
        (0..=self.tu.len() - c.len()).any(|i| {
            c.iter().enumerate().all(|(j, w)| {
                if self.co_dau {
                    chu_dau(&self.tu[i + j]) == chu_dau(w)
                } else {
                    self.kd[i + j] == gap(w)
                }
            })
        })
    }

    fn co_kd(&self, cum: &str) -> bool {
        format!(" {} ", self.kd.join(" ")).contains(&format!(" {cum} "))
    }
}

/// Điều câu gõ muốn hỏi.
#[derive(Default, Debug, PartialEq)]
struct Hieu {
    nhom: Option<&'static str>,
    xe: Option<&'static str>,
    /// Vượt quá bao nhiêu km/h.
    kmh: Option<u32>,
    /// Câu hỏi về mức phạt giao thông: đủ căn cứ để hiện thẻ ở trang tìm chung.
    hoi_phat: bool,
    /// Hỏi mức phạt khi đi đường nhưng chưa rõ lỗi nào: chỉ đủ để dẫn tới cả bảng.
    phat_chung: bool,
}

fn hieu(q: &str) -> Hieu {
    static KMH: OnceLock<Regex> = OnceLock::new();
    let c = Cau::new(q);
    let xe = XE
        .iter()
        .flat_map(|(id, _, goi)| goi.iter().map(move |g| (*id, *g)))
        .filter(|(_, g)| c.co_kd(g))
        .max_by_key(|(_, g)| g.len())
        .map(|x| x.0);
    let gt = xe.is_some()
        || ["xe", "lái", "giao thông", "csgt", "đi đường", "tài xế"]
            .iter()
            .any(|x| c.co(x));
    let mut hay: Option<(&Nhom, &CachGoi)> = None;
    for n in nhom() {
        for g in n.goi.iter().filter(|g| (gt || !g.mo_ho) && c.co(&g.cum)) {
            if hay.is_none_or(|h| g.cum.chars().count() > h.1.cum.chars().count()) {
                hay = Some((n, g));
            }
        }
    }
    let khac = [
        "đường sắt",
        "đường thủy",
        "hàng hải",
        "hàng không",
        "máy bay",
        "tàu",
        "phạt tù",
        "đi tù",
        "hình sự",
    ]
    .iter()
    .any(|x| c.co(x));
    let phat = [
        "phạt",
        "trừ điểm",
        "tước bằng",
        "giam bằng",
        "bao nhiêu tiền",
        "bị gì",
        "bị sao",
    ]
    .iter()
    .any(|x| c.co(x));
    let kmh = KMH
        .get_or_init(|| Regex::new(r"(\d{1,3}) ?(?:km|kmh|cay)\b").expect("regex cố định"))
        .captures(&c.kd.join(" "))
        .and_then(|m| m[1].parse().ok());
    Hieu {
        phat_chung: !khac && gt && c.co("phạt") && hay.is_none(),
        hoi_phat: !khac && hay.is_some_and(|(_, g)| phat || g.la_loi),
        nhom: hay.map(|h| h.0.id),
        xe,
        kmh,
    }
}

/// Khoảng tốc độ vượt quá của một hành vi có gồm `n` km/h không.
fn khop_kmh(hanh_vi: &str, n: u32) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        Regex::new(r"quá tốc độ quy định (từ|trên) (\d+) km/h(?: đến (dưới )?(\d+) km/h)?")
            .expect("regex cố định")
    });
    let Some(c) = r.captures(hanh_vi) else {
        return false;
    };
    let so = |i: usize| c.get(i).and_then(|m| m.as_str().parse::<u32>().ok());
    let duoi = so(2).is_some_and(|a| if &c[1] == "từ" { n >= a } else { n > a });
    let tren = so(4).is_none_or(|b| if c.get(3).is_some() { n < b } else { n <= b });
    duoi && tren
}

/// Từ trong câu không giúp chọn hành vi.
const BO: &[&str] = &[
    "phat", "muc", "bi", "bao", "nhieu", "tien", "loi", "xe", "khi", "co", "khong", "la", "thi",
    "the", "nao", "gi", "o", "to", "may", "mo", "oto", "moto", "dap", "nam", "2025", "2026", "xu",
    "vi", "pham", "hanh", "chinh", "giao", "thong", "cho", "ma", "va", "hoac", "nguoi", "lai",
    "di",
];

#[derive(Default, Clone, Copy)]
pub struct Loc<'a> {
    pub q: &'a str,
    pub xe: &'a str,
    pub nhom: &'a str,
}

struct KetQua<'a> {
    loi: Vec<&'a Loi>,
    nhom: Option<&'static Nhom>,
    xe: Option<&'static str>,
    kmh: Option<u32>,
}

/// Lọc bảng. Loại xe, nhóm lỗi chọn bằng nút thắng cách hiểu từ câu gõ.
fn loc<'a>(b: &'a Bang, l: Loc) -> KetQua<'a> {
    let h = hieu(l.q);
    let xe = XE.iter().map(|x| x.0).find(|x| *x == l.xe).or(h.xe);
    let n = nhom()
        .iter()
        .find(|n| n.id == l.nhom)
        .or_else(|| nhom().iter().find(|n| Some(n.id) == h.nhom));
    let can: Vec<String> = if n.is_some() {
        vec![]
    } else {
        Cau::new(l.q)
            .kd
            .into_iter()
            .filter(|w| !BO.contains(&w.as_str()))
            .collect()
    };
    let loi = b
        .loi
        .iter()
        .filter(|x| xe.is_none_or(|v| x.xe.iter().any(|y| y == v)))
        .filter(|x| n.is_none_or(|n| n.gom(x)))
        .filter(|x| {
            can.is_empty() || {
                let t = format!(" {} ", tu(&gap(&chu_chinh(&x.hanh_vi))).join(" "));
                can.iter().all(|w| t.contains(&format!(" {w} ")))
            }
        })
        .collect();
    KetQua {
        loi,
        nhom: n,
        xe,
        kmh: h.kmh,
    }
}

/// 4000000 → "4.000.000".
fn dong(n: u64) -> String {
    let s = n.to_string();
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            o.push('.');
        }
        o.push(c);
    }
    o
}

fn khoang(t: &[u64]) -> String {
    match t {
        [a, b] => format!("{} đến {} đồng", dong(*a), dong(*b)),
        _ => String::new(),
    }
}

/// Đường dẫn tới khoản, điểm trong văn bản gốc.
fn lien_ket(app: &App, id: &str, l: &Loi) -> String {
    let diem = if l.diem.is_empty() {
        String::new()
    } else {
        format!("-{}", l.diem)
    };
    if !l.sua.is_empty() {
        // Khoản, điểm mới thêm không có trong bản gốc: mở ở đầu điều.
        return format!("{}/van-ban/{id}#dieu-{}", app.base, l.dieu);
    }
    format!(
        "{}/van-ban/{id}#dieu-{}-k{}{diem}",
        app.base, l.dieu, l.khoan
    )
}

fn o_phat(l: &Loi) -> String {
    let mut s = match l.chinh {
        Chinh::Tien => format!("<b class=\"num\">{}</b>", khoang(&l.tien)),
        Chinh::CanhCao => "<b>Cảnh cáo</b>".into(),
        Chinh::TichThu => "<b>Tịch thu phương tiện</b>".into(),
    };
    if !l.moi_nguoi_toi_da.is_empty() {
        let _ = write!(
            s,
            "<small>trên mỗi người vượt quá, tổng không quá {} đồng</small>",
            dong(l.moi_nguoi_toi_da[0])
        );
    }
    if !l.tien_to_chuc.is_empty() {
        let _ = write!(s, "<small>Tổ chức: {}</small>", khoang(&l.tien_to_chuc));
    }
    s
}

/// Trừ điểm, tước giấy phép lái xe; chỉ áp dụng có điều kiện thì ghi nguyên văn điều kiện.
fn o_diem(l: &Loi) -> String {
    let mut s = String::new();
    let dk = |k: &Kem| {
        if k.co_dieu_kien {
            format!("<small>{} ({})</small>", esc(&k.chu), esc(&k.can_cu))
        } else {
            String::new()
        }
    };
    for k in l.kem_loai(LoaiKem::TruDiem) {
        if let [d] = k.so[..] {
            let _ = write!(s, "<b>Trừ {d} điểm</b>{}", dk(k));
        }
    }
    for k in l.kem_loai(LoaiKem::TuocGplx) {
        if let [a, b] = k.so[..] {
            let _ = write!(s, "<b>Tước bằng lái {a} đến {b} tháng</b>{}", dk(k));
        }
    }
    s
}

fn hang(app: &App, b: &Bang, l: &Loi, neo: bool, noi: bool, nay: NaiveDate) -> String {
    let mut hv = format!("<span data-ten>{}</span>", esc(&l.hanh_vi));
    if l.hanh_vi.chars().count() > 500 {
        let dau: String = l.hanh_vi.chars().take(400).collect();
        let dau = dau.rsplit_once(' ').map_or(dau.as_str(), |x| x.0);
        hv = format!(
            "<details><summary data-ten>{}…</summary><span data-ten>{}</span></details>",
            esc(dau),
            esc(&l.hanh_vi)
        );
    }
    let khac: Vec<&Kem> = l
        .kem
        .iter()
        .filter(|k| !matches!(k.loai, LoaiKem::TruDiem | LoaiKem::TuocGplx))
        .collect();
    if !khac.is_empty() {
        hv.push_str("<details><summary>Bị áp dụng thêm</summary><ul>");
        for k in khac {
            let _ = write!(hv, "<li data-ten>{} ({})</li>", esc(&k.chu), esc(&k.can_cu));
        }
        hv.push_str("</ul></details>");
    }
    if !l.hieu_luc.is_empty() && l.tu_ngay.is_none_or(|d| d > nay) {
        let _ = write!(
            hv,
            r#"<small class="gt-luu">Chưa áp dụng: {}</small>"#,
            esc(&l.hieu_luc)
        );
    }
    let mut cc = format!(
        r#"<a href="{}">{}</a>"#,
        esc(&lien_ket(app, &b.goc.id, l)),
        hoa_dau(&l.can_cu())
    );
    if !l.sua.is_empty() {
        if let Some(s) = b.sua.last() {
            let _ = write!(
                cc,
                r#"<small>Theo sửa đổi tại <a href="{}/van-ban/{}#dieu-{}">Điều {} Nghị định {}</a></small>"#,
                app.base,
                esc(&s.id),
                esc(&l.sua),
                esc(&l.sua),
                esc(&s.so_ky_hieu)
            );
        }
    }
    let id = if neo {
        format!(r#" id="{}""#, esc(&l.ma()))
    } else {
        String::new()
    };
    let cls = if noi { r#" class="gt-noi""# } else { "" };
    let ai = if l.ai.is_empty() || l.ai == "người điều khiển xe" {
        String::new()
    } else {
        format!("<small>Phạt {}</small>", esc(&l.ai))
    };
    format!(
        r#"<tr{id}{cls}><td>{hv}{ai}</td><td data-c="Mức phạt"><span>{}</span></td><td data-c="Bằng lái"><span>{}</span></td><td data-c="Căn cứ"><span>{cc}</span></td></tr>"#,
        o_phat(l),
        o_diem(l)
    )
}

pub(super) fn hoa_dau(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|a| a.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

const DAU_BANG: &str = r#"<div class="tblw"><table class="soan-b gt-b"><thead><tr><th>Hành vi</th><th>Mức phạt tiền</th><th>Điểm, bằng lái</th><th>Căn cứ</th></tr></thead><tbody>"#;

fn url(app: &App, l: Loc) -> String {
    let p: Vec<String> = [("q", l.q), ("xe", l.xe), ("nhom", l.nhom)]
        .iter()
        .filter(|x| !x.1.is_empty())
        .map(|(k, v)| format!("{k}={}", qs(v)))
        .collect();
    let d = if p.is_empty() { "" } else { "?" };
    format!("{}{DUONG}{d}{}", app.base, p.join("&amp;"))
}

/// Dòng nêu bảng lập từ nghị định nào, áp dụng từ ngày nào.
fn nguon(app: &App, b: &Bang) -> String {
    let lk = |id: &str, so: &str| {
        format!(
            r#"<a href="{}/van-ban/{}">Nghị định {}</a>"#,
            app.base,
            esc(id),
            esc(so)
        )
    };
    let ngay = |d: Option<NaiveDate>| {
        d.map(|d| format!(" (hiệu lực {})", vn_date(&d)))
            .unwrap_or_default()
    };
    let mut s = format!(
        "{}{}",
        lk(&b.goc.id, &b.goc.so_ky_hieu),
        ngay(b.goc.ngay_hieu_luc)
    );
    for x in &b.sua {
        let _ = write!(
            s,
            ", đã gộp sửa đổi của {}{}",
            lk(&x.id, &x.so_ky_hieu),
            ngay(x.ngay_hieu_luc)
        );
    }
    s
}

/// Địa chỉ trang mức phạt, chưa đổi ký tự HTML.
fn dia_chi(app: &App, l: Loc) -> String {
    url(app, l).replace("&amp;", "&")
}

/// Trang mức phạt của nhóm lỗi mà câu hỏi nói tới (trang kết quả hiện nhóm này thành thẻ).
pub fn dan(app: &App, q: &str) -> Option<super::y_dinh::Dich> {
    let h = hieu(q);
    let (_, cu) = app.muc_phat.as_ref()?;
    let n = nhom().iter().find(|n| Some(n.id) == h.nhom)?;
    (cu.is_empty() && h.hoi_phat).then(|| super::y_dinh::Dich {
        ten: match XE.iter().find(|x| Some(x.0) == h.xe) {
            Some(x) => format!("Mức phạt {}, {}", thuong_dau(n.ten), x.1.to_lowercase()),
            None => format!("Mức phạt {}", thuong_dau(n.ten)),
        },
        loai: "Mức phạt giao thông",
        url: dia_chi(
            app,
            Loc {
                q: "",
                xe: h.xe.unwrap_or(""),
                nhom: n.id,
            },
        ),
    })
}

/// Hỏi mức phạt khi đi đường mà không nhận ra nhóm lỗi: dẫn tới cả bảng, tìm sẵn theo câu gõ nếu
/// có hành vi khớp.
pub fn dan_ca_bang(app: &App, q: &str) -> Option<super::y_dinh::Dich> {
    let h = hieu(q);
    let (b, cu) = app.muc_phat.as_ref()?;
    if !cu.is_empty() || !h.phat_chung {
        return None;
    }
    let l = Loc {
        q,
        ..Loc::default()
    };
    let co = !loc(b, l).loi.is_empty();
    Some(super::y_dinh::Dich {
        ten: "Tra mức phạt giao thông".into(),
        loai: "Mức phạt giao thông",
        url: dia_chi(
            app,
            Loc {
                q: if co { q } else { "" },
                xe: if co { "" } else { h.xe.unwrap_or("") },
                nhom: "",
            },
        ),
    })
}

/// Thẻ mức phạt trên trang kết quả tìm. `co_the` = đã có thẻ soạn sẵn, khi đó chỉ thêm liên kết.
pub fn the_tim(app: &App, q: &str, co_the: bool, nay: NaiveDate) -> String {
    let Some((b, cu)) = &app.muc_phat else {
        return String::new();
    };
    let h = hieu(q);
    if !cu.is_empty() || !h.hoi_phat {
        return String::new();
    }
    let k = loc(
        b,
        Loc {
            q,
            ..Loc::default()
        },
    );
    let (Some(n), false) = (k.nhom, k.loi.is_empty()) else {
        return String::new();
    };
    let du = url(
        app,
        Loc {
            q: "",
            xe: k.xe.unwrap_or(""),
            nhom: n.id,
        },
    );
    let ten = match XE.iter().find(|x| Some(x.0) == k.xe) {
        Some(x) => format!("{}: {}", n.ten, x.1.to_lowercase()),
        None => n.ten.to_string(),
    };
    if co_the {
        return format!(
            r#"<p class="gt-them"><a href="{du}">Xem đủ {} mức phạt nhóm "{}"</a></p>"#,
            k.loi.len(),
            esc(&ten)
        );
    }
    let chon = chon_the(&k);
    let mut s = format!(
        r#"<section class="kd soan">{}<div class="kd-n"><h3>{}</h3><div class="soan-n">{DAU_BANG}"#,
        super::html::dau_muc(super::html::DM_TL, "Mức phạt giao thông", ""),
        esc(&ten)
    );
    for l in &chon {
        s.push_str(&hang(app, b, l, false, sang(&k, l), nay));
    }
    let _ = write!(
        s,
        r#"</tbody></table></div><p><a href="{du}">{}</a></p></div><p class="soan-ft">Tách từ {}. Hãy đối chiếu điều khoản gốc trước khi dùng làm căn cứ.</p></div></section>"#,
        if k.loi.len() > chon.len() {
            format!("Xem đủ {} hành vi", k.loi.len())
        } else {
            "Mở trang tra mức phạt".into()
        },
        nguon(app, b)
    );
    s
}

/// Dòng khớp đúng số km/h trong câu hỏi.
fn sang(k: &KetQua, l: &Loi) -> bool {
    k.kmh.is_some_and(|n| khop_kmh(&l.hanh_vi, n))
}

/// Chọn các dòng cho thẻ: dòng khớp số km/h trước; không nêu loại xe thì chia cho ô tô và xe máy.
fn chon_the<'a>(k: &KetQua<'a>) -> Vec<&'a Loi> {
    let mut v: Vec<&Loi> = k.loi.iter().copied().filter(|l| sang(k, l)).collect();
    let them = |v: &mut Vec<&'a Loi>, xe: Option<&str>, toi: usize| {
        for l in &k.loi {
            if v.len() >= toi {
                break;
            }
            if xe.is_none_or(|x| l.xe.iter().any(|y| y == x))
                && !v.iter().any(|x| std::ptr::eq(*x, *l))
            {
                v.push(l);
            }
        }
    };
    if k.xe.is_none() && k.kmh.is_none() {
        them(&mut v, Some("o-to"), THE_TOI_DA / 2);
        them(&mut v, Some("xe-may"), THE_TOI_DA);
    }
    if v.is_empty() || k.xe.is_some() || k.kmh.is_none() {
        them(&mut v, None, THE_TOI_DA);
    }
    // Trả về thứ tự của bảng để mức tăng dần dễ đọc.
    k.loi
        .iter()
        .copied()
        .filter(|l| v.iter().any(|x| std::ptr::eq(*x, *l)))
        .collect()
}

/// Trang tra mức phạt.
pub fn trang(app: &App, l: Loc, nay: NaiveDate) -> Option<String> {
    let (b, cu) = app.muc_phat.as_ref()?;
    let k = loc(b, l);
    let xe = k.xe.unwrap_or("");
    let nh = k.nhom.map_or("", |n| n.id);
    let co_loc = !l.q.trim().is_empty() || !xe.is_empty() || !nh.is_empty();
    let mut s = format!(
        r#"{}<h1>Mức phạt giao thông</h1><p class="lede">Tra {} hành vi vi phạm giao thông đường bộ theo lỗi và loại xe, kèm trừ điểm bằng lái và điều khoản làm căn cứ. Bảng tách từ {}.</p>"#,
        super::bien_bao::chuyen(app, DUONG),
        b.loi.len(),
        nguon(app, b)
    );
    if !cu.is_empty() {
        let _ = write!(
            s,
            r#"<div class="warn het"><div><b>Bảng này có thể đã cũ.</b> {}. Hãy đọc văn bản mới nhất trước khi dùng số liệu bên dưới.</div></div>"#,
            esc(&hoa_dau(&cu.join("; ")))
        );
    }
    let _ = write!(
        s,
        r#"<form class="gt-f" action="{}{DUONG}" method="get" role="search" aria-label="Tra mức phạt"><input type="search" name="q" value="{}" placeholder="Ví dụ: vượt đèn đỏ xe máy" aria-label="Lỗi vi phạm, loại xe">{}<button>Tra mức phạt</button></form>"#,
        app.base,
        esc(l.q),
        if l.xe.is_empty() {
            String::new()
        } else {
            format!(r#"<input type="hidden" name="xe" value="{}">"#, esc(xe))
        }
    );
    // Loại xe: giữ nhóm lỗi đang xem. Bỏ câu gõ khi đã hiểu thành nhóm lỗi, để nút không bị câu gõ lấn.
    let q = if k.nhom.is_some() { "" } else { l.q };
    s.push_str(r#"<nav class="gt-loc" aria-label="Loại xe">"#);
    let cur = |c: bool| if c { r#" aria-current="true""# } else { "" };
    let _ = write!(
        s,
        r#"<a class="pill" href="{}"{}>Mọi loại xe</a>"#,
        url(
            app,
            Loc {
                q: if k.nhom.is_none() && l.xe.is_empty() && k.xe.is_some() {
                    ""
                } else {
                    q
                },
                xe: "",
                nhom: nh
            }
        ),
        cur(xe.is_empty())
    );
    for (id, ten, _) in XE {
        let _ = write!(
            s,
            r#"<a class="pill" href="{}"{}>{ten}</a>"#,
            url(
                app,
                Loc {
                    q,
                    xe: id,
                    nhom: nh
                }
            ),
            cur(xe == id)
        );
    }
    s.push_str("</nav>");

    let mut ds = String::from(r#"<nav class="gt-nhom" aria-label="Nhóm lỗi">"#);
    for n in nhom() {
        let so = b
            .loi
            .iter()
            .filter(|x| xe.is_empty() || x.xe.iter().any(|y| y == xe))
            .filter(|x| n.gom(x))
            .count();
        if so > 0 {
            let _ = write!(
                ds,
                r#"<a href="{}"{}><span>{}</span><small class="num">{so}</small></a>"#,
                url(
                    app,
                    Loc {
                        q: "",
                        xe,
                        nhom: n.id
                    }
                ),
                cur(n.id == nh),
                esc(n.ten)
            );
        }
    }
    ds.push_str("</nav>");
    if co_loc {
        let _ = write!(
            s,
            r#"<details class="gt-ds"><summary>Chọn nhóm lỗi khác</summary>{ds}</details>"#
        );
    } else {
        let _ = write!(s, r#"<h2 class="sec">Chọn nhóm lỗi</h2>{ds}"#);
    }
    if co_loc {
        bang_ket_qua(app, b, l, &k, nay, &mut s);
    }
    s.push_str(r#"<h2 class="sec">Cách đọc bảng</h2><ul class="gt-cd"><li>Mức tiền ghi cho cá nhân; nghị định đặt mức riêng cho tổ chức thì ghi thêm dòng "Tổ chức".</li><li>Hành vi kết thúc trước ngày nghị định sửa đổi có hiệu lực áp dụng quy định tại thời điểm vi phạm, nên số tiền có thể khác bảng này.</li><li>"Bị áp dụng thêm" gồm tịch thu, tước phù hiệu, buộc khắc phục hậu quả.</li><li>Nhóm lỗi do trang tự xếp để dễ tìm. Khi cần căn cứ pháp lý, hãy mở điều khoản ở cột "Căn cứ".</li></ul>"#);
    let ten = k.nhom.map(|n| n.ten);
    let tieu = match (ten, XE.iter().find(|x| x.0 == xe)) {
        (Some(n), Some(x)) => format!("Mức phạt {}, {}", thuong_dau(n), x.1.to_lowercase()),
        (Some(n), None) => format!("Mức phạt {}", thuong_dau(n)),
        (None, Some(x)) => format!("Mức phạt giao thông, {}", x.1.to_lowercase()),
        _ => "Mức phạt giao thông".into(),
    };
    let canon = if !l.q.is_empty() {
        None
    } else {
        Some(match (nh, xe) {
            ("", "") => DUONG.to_string(),
            ("", x) => format!("{DUONG}?xe={x}"),
            (n, "") => format!("{DUONG}?nhom={n}"),
            (n, x) => format!("{DUONG}?xe={x}&nhom={n}"),
        })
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
                "{tieu}: số tiền, trừ điểm bằng lái và điều khoản theo Nghị định {}.",
                b.goc.so_ky_hieu
            ),
            canon,
        },
    ))
}

pub(super) fn thuong_dau(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|a| a.to_lowercase().chain(c).collect())
        .unwrap_or_default()
}

fn bang_ket_qua(app: &App, b: &Bang, l: Loc, k: &KetQua, nay: NaiveDate, s: &mut String) {
    if k.loi.is_empty() {
        let tim = if l.q.is_empty() {
            String::new()
        } else {
            format!(
                r#" hoặc <a href="{}/tim?q={}">tìm "{}" trong toàn bộ văn bản</a>"#,
                app.base,
                qs(l.q),
                esc(l.q)
            )
        };
        let _ = write!(
            s,
            r#"<p class="empty">Không có hành vi nào khớp. Thử bỏ bớt từ, chọn nhóm lỗi ở trên{tim}.</p>"#
        );
        return;
    }
    let _ = write!(
        s,
        r#"<p class="gt-dem" role="status"><b class="num">{}</b> hành vi{}</p>"#,
        k.loi.len(),
        k.nhom
            .map(|n| format!(" nhóm \"{}\"", esc(n.ten)))
            .unwrap_or_default()
    );
    if let Some(n) = k.kmh.filter(|_| k.loi.iter().any(|x| sang(k, x))) {
        let _ = write!(
            s,
            "<p>Dòng tô vàng là mức áp dụng khi chạy vượt quá tốc độ quy định {n} km/h.</p>"
        );
    }
    let mut da: BTreeSet<String> = BTreeSet::new();
    for (id, ten, _) in XE {
        // Đã chọn loại xe: một bảng. Chưa chọn: mỗi loại xe một bảng, hành vi chung hiện ở từng bảng.
        // Dòng của chủ xe luôn có loại xe đi kèm nên không lập bảng riêng.
        if k.xe.is_some_and(|x| x != id) || (k.xe.is_none() && id == "chu-xe") {
            continue;
        }
        let ds: Vec<&&Loi> = k
            .loi
            .iter()
            .filter(|x| x.xe.iter().any(|y| y == id))
            .collect();
        if ds.is_empty() {
            continue;
        }
        let _ = write!(s, r#"<h2 class="sec">{ten}</h2>{DAU_BANG}"#);
        for x in ds {
            let moi = da.insert(x.ma());
            s.push_str(&hang(app, b, x, moi, sang(k, x), nay));
        }
        s.push_str("</tbody></table></div>");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bang() -> Bang {
        let r = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        crate::muc_phat::nap(r).unwrap().0
    }

    /// Câu hỏi thật: phải hiện thẻ và có đúng điểm, khoản làm căn cứ.
    #[test]
    fn cau_hoi_muc_phat_ra_dung_can_cu() {
        let b = bang();
        for (q, xe, can) in [
            ("phạt không đội mũ bảo hiểm bao nhiêu tiền", "", "d7-2-h"),
            ("mức phạt ô tô chạy quá tốc độ", "o-to", "d6-7-a"),
            (
                "uống rượu bia lái xe máy bị phạt bao nhiêu",
                "xe-may",
                "d7-6-a",
            ),
            ("vượt đèn đỏ xe máy phạt bao nhiêu", "xe-may", "d7-7-c"),
            ("muc phat nong do con o to", "o-to", "d6-11-a"),
            (
                "xe máy chạy quá tốc độ 10 km/h bị phạt bao nhiêu",
                "xe-may",
                "d7-4-a",
            ),
            ("mức phạt nồng độ cồn xe máy", "xe-may", "d7-9-d"),
            ("xe không chính chủ phạt bao nhiêu", "", "d32-3-a"),
            (
                "dùng điện thoại khi đi xe máy bị phạt bao nhiêu",
                "xe-may",
                "d7-4-dd",
            ),
            (
                "không có bằng lái xe máy phạt bao nhiêu",
                "xe-may",
                "d18-5-a",
            ),
            ("lỗi đậu xe sai quy định ô tô", "o-to", "d6-2-d"),
            ("xe đạp vượt đèn đỏ", "xe-dap", "d9-2-dd"),
        ] {
            let h = hieu(q);
            assert!(h.hoi_phat, "{q}: không hiện thẻ");
            assert_eq!(h.xe.unwrap_or(""), xe, "{q}");
            let k = loc(
                &b,
                Loc {
                    q,
                    ..Loc::default()
                },
            );
            let ma: Vec<String> = chon_the(&k).iter().map(|l| l.ma()).collect();
            assert!(ma.iter().any(|m| m == can), "{q}: {ma:?}");
        }
    }

    #[test]
    fn cau_khac_khong_hien_the() {
        for q in [
            "đăng ký xe ô tô",
            "mức phạt bạo hành trẻ em",
            "phạt quảng cáo rượu bia",
            "phạt lấn chiếm vỉa hè",
            "phạt chậm sang tên sổ đỏ",
            "phạt chậm đóng bảo hiểm bắt buộc",
            "vượt đèn đỏ đường sắt phạt bao nhiêu",
            "mức phạt tàng trữ ma túy",
            "phạt vi phạm hợp đồng",
            "luật giao thông đường bộ",
            "đi xe máy gây tai nạn bị phạt tù bao nhiêu năm",
        ] {
            let h = hieu(q);
            assert!(!h.hoi_phat && !h.phat_chung, "{q}: {h:?}");
        }
        // Hỏi phạt khi đi đường mà không rõ lỗi: không hiện thẻ, chỉ dẫn tới cả bảng.
        for q in [
            "xe tải không có phù hiệu bị phạt bao nhiêu tiền",
            "đi ô tô ra đường hay bị phạt những gì",
        ] {
            let h = hieu(q);
            assert!(!h.hoi_phat && h.phat_chung, "{q}: {h:?}");
        }
    }

    #[test]
    fn phan_biet_dau_va_khong_dau() {
        assert_eq!(hieu("phạt độ xe máy").nhom, Some("do-xe-che"));
        assert_eq!(hieu("phạt đỗ xe máy").nhom, Some("dung-do"));
        assert_eq!(hieu("phạt ma tuý lái xe").nhom, Some("ma-tuy"));
        assert_eq!(hieu("xe đạp máy không đội mũ").xe, Some("xe-dap"));
        assert_eq!(
            hieu("phạt xe máy chuyên dùng quá tốc độ").xe,
            Some("chuyen-dung")
        );
    }

    #[test]
    fn khoang_toc_do() {
        let k = |s: &str, n| khop_kmh(&format!("Điều khiển xe chạy quá tốc độ quy định {s}"), n);
        assert!(k("từ 05 km/h đến dưới 10 km/h", 5) && !k("từ 05 km/h đến dưới 10 km/h", 10));
        assert!(k("từ 10 km/h đến 20 km/h", 10) && k("từ 10 km/h đến 20 km/h", 20));
        assert!(!k("trên 20 km/h đến 35 km/h", 20) && k("trên 35 km/h", 60));
    }

    /// Mọi nhóm lỗi phải gom được hành vi, và không cách gọi nào bị viết sai cú pháp.
    #[test]
    fn nhom_loi_day_du() {
        let b = bang();
        let dong = NHOM_TXT
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty());
        assert_eq!(nhom().len(), dong.count());
        let mut thua = Vec::new();
        for n in nhom() {
            assert!(!n.goi.is_empty(), "{}", n.id);
            for co in &n.co {
                let gom = b.loi.iter().any(|l| {
                    let h = chu_chinh(&l.hanh_vi);
                    n.gom(l) && co.iter().all(|c| c == "*" || h.contains(c.as_str()))
                });
                if !gom {
                    thua.push(format!("{}: {co:?}", n.id));
                }
            }
        }
        assert!(thua.is_empty(), "cụm không gom được hành vi nào: {thua:#?}");
    }

    /// Bảng trong repo phải đúng bằng bảng lập lại từ văn bản trong kho. Kho vừa nhận nghị định mới
    /// thì `nap` đã báo cũ (web cảnh báo, ẩn thẻ): không chặn lượt cập nhật dữ liệu tự động.
    #[test]
    fn bang_khop_voi_nghi_dinh() {
        let r = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let (b, cu) = crate::muc_phat::nap(r).unwrap();
        if !cu.is_empty() {
            eprintln!("Bảng mức phạt cần lập lại: {cu:?}");
            return;
        }
        assert_eq!(
            crate::muc_phat::lap(r).unwrap(),
            b,
            "chạy lại `luat muc-phat`"
        );
    }
}
