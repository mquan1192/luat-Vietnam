//! Trang `/quoc-te`: danh mục điều ước quốc tế Việt Nam ký kết, gia nhập. Điều ước đã có toàn văn
//! trong kho mở trang văn bản như luật trong nước; chưa có thì dẫn về nguồn.

use super::html::{self, esc, fmt_num, qs, Page};
use super::{tu_dien, App};
use crate::dieu_uoc::{self, DieuUoc};
use std::collections::BTreeMap;
use std::fmt::Write as _;

const MOI_TRANG: usize = 50;

/// (tên hiển thị, cách nguồn viết tên bên ký, đã bỏ dấu). Chỉ dùng cho điều ước song phương.
const DOI_TAC: [(&str, &[&str]); 36] = [
    ("Trung Quốc", &["trung hoa", "trung quoc"]),
    ("Nhật Bản", &["nhat ban"]),
    ("Hàn Quốc", &["han quoc", "dai han"]),
    ("Triều Tiên", &["trieu tien"]),
    ("Lào", &[]),
    ("Cam-pu-chia", &["cam pu chia", "campuchia"]),
    ("Thái Lan", &["thai lan"]),
    ("Xinh-ga-po", &["xinh ga po", "singapore", "singapo"]),
    ("Ma-lai-xi-a", &["ma lai xi a", "ma lai xia", "malaysia"]),
    ("In-đô-nê-xi-a", &["in do ne xi a", "indonesia"]),
    ("Phi-líp-pin", &["phi lip pin", "philippines"]),
    ("Mi-an-ma", &["mi an ma", "my an ma", "myanmar"]),
    ("Ấn Độ", &["an do"]),
    ("Mông Cổ", &["mong co"]),
    (
        "Liên bang Nga, Liên Xô",
        &["lien bang nga", "lien xo", "xo viet"],
    ),
    ("Bê-la-rút", &["be la rut", "belarus"]),
    ("U-crai-na", &["u crai na", "ukraine"]),
    ("Pháp", &["cong hoa phap"]),
    ("Đức", &["lien bang duc", "dan chu duc"]),
    ("Anh", &["vuong quoc anh", "lien hiep anh"]),
    ("I-ta-li-a", &["i ta li a", "italia"]),
    ("Tây Ban Nha", &["tay ban nha"]),
    ("Hà Lan", &["ha lan"]),
    ("Bỉ", &["vuong quoc bi"]),
    ("Đan Mạch", &["dan mach"]),
    ("Thụy Điển", &["thuy dien"]),
    ("Phần Lan", &["phan lan"]),
    ("Ba Lan", &["ba lan"]),
    ("Hung-ga-ri", &["hung ga ri", "hungary"]),
    ("Thụy Sĩ", &["thuy si", "thuy sy"]),
    ("Hoa Kỳ", &["hoa ky"]),
    ("Ca-na-đa", &["ca na da", "canada"]),
    ("Cu-ba", &["cu ba"]),
    (
        "Ô-xtrây-li-a",
        &["o xtray li a", "o xto ray li a", "australia"],
    ),
    (
        "Liên minh châu Âu",
        &[
            "lien minh chau au",
            "cong dong chau au",
            "cong dong kinh te chau au",
        ],
    ),
    (
        "Ngân hàng Thế giới, ADB",
        &[
            "ngan hang the gioi",
            "hiep hoi phat trien quoc te",
            "tai thiet va phat trien",
            "phat trien chau a",
        ],
    ),
];

/// Bên ký suy từ tên điều ước (nguồn để trống trường bên ký); "" khi không nhận ra.
/// "Lào" bỏ dấu trùng "lao động" nên xét trên chữ còn dấu.
fn doi_tac(ten: &str, chu: &str) -> &'static str {
    let lao = ten
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| w == "lào");
    if lao {
        return "Lào";
    }
    DOI_TAC
        .iter()
        .find(|(_, v)| v.iter().any(|x| chu.contains(&format!(" {x} "))))
        .map_or("", |x| x.0)
}

/// Chữ thường, bỏ dấu, mỗi từ cách nhau một khoảng trắng, có khoảng trắng ở hai đầu.
fn phang(s: &str) -> String {
    let g = tu_dien::gap(s);
    let mut o = String::from(" ");
    for w in g
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        o.push_str(w);
        o.push(' ');
    }
    o
}

pub struct Muc {
    d: DieuUoc,
    chu_de: &'static str,
    doi_tac: &'static str,
    chu: String,
}

pub struct QuocTe {
    ds: Vec<Muc>,
}

#[derive(Default, Clone, Copy)]
pub struct Loc<'a> {
    pub q: &'a str,
    pub cd: &'a str,
    pub dt: &'a str,
    pub nhom: &'a str,
    pub tv: &'a str,
}

impl QuocTe {
    pub fn doc(root: &std::path::Path) -> anyhow::Result<Self> {
        let ds = dieu_uoc::doc(root)?
            .into_iter()
            .map(|d| {
                let chu = phang(&d.ten);
                Muc {
                    chu_de: dieu_uoc::chu_de(&d.ten),
                    doi_tac: if d.nhom == "song_phuong" {
                        doi_tac(&d.ten, &chu)
                    } else {
                        ""
                    },
                    chu,
                    d,
                }
            })
            .collect();
        Ok(QuocTe { ds })
    }

    pub fn len(&self) -> usize {
        self.ds.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ds.is_empty()
    }

    fn loc<'a>(&'a self, app: &App, l: Loc) -> Vec<&'a Muc> {
        let q = phang(l.q);
        let tu: Vec<String> = q.split_whitespace().map(|w| format!(" {w} ")).collect();
        self.ds
            .iter()
            .filter(|m| l.cd.is_empty() || m.chu_de == l.cd)
            .filter(|m| l.dt.is_empty() || m.doi_tac == l.dt)
            .filter(|m| l.nhom.is_empty() || m.d.nhom == l.nhom)
            .filter(|m| l.tv.is_empty() || van_ban(app, m).is_some())
            .filter(|m| tu.iter().all(|w| m.chu.contains(w.as_str())))
            .collect()
    }
}

/// Mã văn bản trong kho, khi đã có toàn văn.
fn van_ban(app: &App, m: &Muc) -> Option<String> {
    let id = format!("{}-{}", dieu_uoc::SOURCE, m.d.ma);
    app.ids.contains(&id).then_some(id)
}

/// Bỏ ghi chú trong ngoặc vuông của nguồn; trả về tên và "có phải bản dịch không chính thức".
fn ten_gon(ten: &str) -> (String, bool) {
    let dich = ten.to_lowercase().contains("dịch không chính thức");
    let mut t = ten.to_string();
    if dich {
        if let (Some(a), Some(b)) = (t.rfind('['), t.rfind(']')) {
            if a < b {
                t.replace_range(a..=b, "");
            }
        }
    }
    (t.trim().to_string(), dich)
}

pub fn trang(app: &App, l: Loc, page: usize) -> String {
    let b = &app.base;
    let kho = &app.quoc_te;
    let mut s = html::tab_quoc_te(app, "quoc-te");
    s.push_str("<h1>Điều ước quốc tế</h1>");
    let co = kho.ds.iter().filter(|m| van_ban(app, m).is_some()).count();
    let _ = write!(
        s,
        r#"<p class="lede num">{} điều ước Việt Nam đã ký hoặc gia nhập, theo Cơ sở dữ liệu Điều ước quốc tế của Bộ Ngoại giao và danh sách bổ sung. {}</p>"#,
        fmt_num(kho.len()),
        if co > 0 {
            format!(
                "{} điều ước có toàn văn trong kho và tìm được ở ô tìm kiếm; phần còn lại dẫn về nguồn.",
                fmt_num(co)
            )
        } else {
            "Toàn văn đọc tại nguồn.".into()
        }
    );
    let url = |l: Loc| {
        let mut u = format!("{b}/quoc-te");
        let mut dau = '?';
        for (k, v) in cap(l) {
            if !v.is_empty() {
                let _ = write!(u, "{dau}{k}={}", qs(v));
                dau = '&';
            }
        }
        esc(&u)
    };
    let _ = write!(
        s,
        r#"<form class="filters dm" action="{b}/quoc-te" method="get"><label class="fq"><span class="vh">Tìm theo tên điều ước</span>{}<input type="search" name="q" value="{}" placeholder="Tên điều ước, ví dụ: thuế hai lần Nhật Bản, CPTPP"></label>"#,
        html::ICON_TIM,
        esc(l.q)
    );
    for (k, v) in &cap(l)[1..] {
        if !v.is_empty() {
            let _ = write!(s, r#"<input type="hidden" name="{k}" value="{}">"#, esc(v));
        }
    }
    s.push_str("<button>Lọc</button></form>");

    let chip = |nhan: &str, n: usize, href: String, on: bool| {
        format!(
            r#"<a class="chip" href="{href}"{}>{}<small>{}</small></a>"#,
            if on { r#" aria-current="true""# } else { "" },
            esc(nhan),
            fmt_num(n)
        )
    };
    // Mỗi hàng đếm theo các bộ lọc còn lại, để bấm vào không ra danh sách trống.
    s.push_str(r#"<div class="chips facet" aria-label="Nhóm">"#);
    for (k, ten) in [("da_phuong", "Đa phương"), ("song_phuong", "Song phương")] {
        let n = kho.loc(app, Loc { nhom: k, ..l }).len();
        let on = l.nhom == k;
        s.push_str(&chip(
            ten,
            n,
            url(Loc {
                nhom: if on { "" } else { k },
                ..l
            }),
            on,
        ));
    }
    let n = kho.loc(app, Loc { tv: "1", ..l }).len();
    if co > 0 {
        let on = !l.tv.is_empty();
        s.push_str(&chip(
            "Có toàn văn",
            n,
            url(Loc {
                tv: if on { "" } else { "1" },
                ..l
            }),
            on,
        ));
    }
    s.push_str(r#"</div><div class="chips facet" aria-label="Chủ đề">"#);
    let dem = |ds: Vec<&Muc>, khoa: fn(&Muc) -> &'static str| {
        let mut m: BTreeMap<&'static str, usize> = BTreeMap::new();
        for d in ds {
            *m.entry(khoa(d)).or_default() += 1;
        }
        m
    };
    let theo = dem(kho.loc(app, Loc { cd: "", ..l }), |m| m.chu_de);
    for cd in dieu_uoc::ten_chu_de() {
        if let Some(n) = theo.get(cd) {
            let on = l.cd == cd;
            s.push_str(&chip(
                cd,
                *n,
                url(Loc {
                    cd: if on { "" } else { cd },
                    ..l
                }),
                on,
            ));
        }
    }
    s.push_str("</div>");
    if l.nhom != "da_phuong" {
        let theo = dem(kho.loc(app, Loc { dt: "", ..l }), |m| m.doi_tac);
        let mut v: Vec<_> = theo.into_iter().filter(|x| !x.0.is_empty()).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        if !v.is_empty() {
            let _ = write!(
                s,
                r#"<details class="dtac"{}><summary>Theo nước, tổ chức ký với Việt Nam</summary><div class="chips facet" aria-label="Bên ký">"#,
                if l.dt.is_empty() { "" } else { " open" }
            );
            for (dt, n) in v {
                let on = l.dt == dt;
                s.push_str(&chip(
                    dt,
                    n,
                    url(Loc {
                        dt: if on { "" } else { dt },
                        ..l
                    }),
                    on,
                ));
            }
            s.push_str("</div></details>");
        }
    }

    let ds = kho.loc(app, l);
    let co_loc = cap(l).iter().any(|x| !x.1.is_empty());
    let _ = write!(
        s,
        r#"<p class="lede num" style="margin:0 0 8px">{} điều ước{}.</p>"#,
        fmt_num(ds.len()),
        if co_loc { " khớp bộ lọc" } else { "" }
    );
    if !ds.is_empty() {
        s.push_str(r#"<div class="tblw"><table class="tbl dh"><thead><tr><th>Ngày ký</th><th>Điều ước</th><th>Hiệu lực với Việt Nam</th><th>Toàn văn</th></tr></thead><tbody>"#);
        for m in ds.iter().skip(page * MOI_TRANG).take(MOI_TRANG) {
            let (ten, dich) = ten_gon(&m.d.ten);
            let vb = van_ban(app, m);
            let ngay = |x: &str| {
                if x.is_empty() {
                    "Không ghi".to_string()
                } else {
                    html::ngay_dh(x)
                }
            };
            let _ = write!(
                s,
                r#"<tr><td class="num">{}</td><td>{}<br><small><span>{}</span>{}</small></td><td class="num">{}{}</td><td>{}<a href="{}" rel="noopener nofollow">Trang nguồn</a></td></tr>"#,
                ngay(&m.d.ngay_ky),
                match &vb {
                    Some(id) => {
                        format!(r#"<a href="{b}/van-ban/{id}" data-ten>{}</a>"#, esc(&ten))
                    }
                    None => format!("<span data-ten>{}</span>", esc(&ten)),
                },
                esc(m.chu_de),
                if dich {
                    "<br><span>bản dịch không chính thức</span>"
                } else {
                    ""
                },
                esc(&m.d.tinh_trang),
                if m.d.ngay_hieu_luc.is_empty() {
                    String::new()
                } else {
                    format!("<br>từ {}", ngay(&m.d.ngay_hieu_luc))
                },
                match &vb {
                    Some(id) => format!(r#"<a href="{b}/van-ban/{id}">Đọc</a> · "#),
                    None => String::new(),
                },
                esc(&m.d.url)
            );
        }
        s.push_str("</tbody></table></div>");
        s.push_str(&html::pager(
            app,
            "quoc-te",
            &cap(l),
            page,
            ds.len(),
            MOI_TRANG,
        ));
    }
    html::layout(
        app,
        Page {
            title: "Điều ước quốc tế",
            q: "",
            cur: "quoc-te",
            hero: None,
            body: s,
            desc: "Điều ước quốc tế Việt Nam ký kết, gia nhập: thương mại tự do, thuế, lao động, sở hữu trí tuệ, tương trợ tư pháp; ngày ký, hiệu lực và toàn văn.".into(),
            canon: (!co_loc && page == 0).then(|| "/quoc-te".into()),
        },
    )
}

fn cap(l: Loc<'_>) -> [(&'static str, &'_ str); 5] {
    [
        ("q", l.q),
        ("cd", l.cd),
        ("dt", l.dt),
        ("nhom", l.nhom),
        ("tv", l.tv),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_va_ben_ky() {
        assert_eq!(
            ten_gon("Công ước A [gia nhập] [dịch không chính thức]"),
            ("Công ước A [gia nhập]".into(), true)
        );
        assert_eq!(ten_gon("Hiệp định B"), ("Hiệp định B".into(), false));
        let bk = |t: &str| doi_tac(t, &phang(t));
        assert_eq!(bk("Hiệp định về lao động với Nhật Bản"), "Nhật Bản");
        assert_eq!(bk("Hiệp định với CHDCND Lào về lao động"), "Lào");
        assert_eq!(bk("Hiệp định về lao động"), "");
    }
}
