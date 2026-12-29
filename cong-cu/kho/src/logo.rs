//! Sinh logo QLaw: chữ Q là kính lúp vàng nét mảnh soi cán cân bạc bên trong, theo nét logo QHome.
//!
//! Ghi `src/web/logo.svg` (logo động; /static/logo.svg, og:image), `src/web/dau-trang.svg` (logo nhỏ ở
//! thanh đầu trang), `src/web/icons/favicon.svg` và `cong-cu/kho/icon/*.svg` (nguồn để lệnh `icon` vẽ
//! PNG). Sửa thông số ngay dưới đây rồi chạy lại `cong-cu logo` và `cong-cu icon`.

use anyhow::{Context, Result};
use std::path::Path;

// Màu kim loại theo QHome (qn-home.svg).
const VANG: Mau = &[
    ("0", "#FFF1B8"),
    ("0.35", "#F6C552"),
    ("0.7", "#D4952A"),
    ("1", "#8F520C"),
];
const BAC: Mau = &[
    ("0", "#FFFFFF"),
    ("0.35", "#E8EDF3"),
    ("0.7", "#B8C3D0"),
    ("1", "#7C889A"),
];
/// Đuôi Q: vàng sáng sang vàng sẫm.
const DUOI: Mau = &[("0", "#FFF1B8"), ("0.45", "#F6C552"), ("1", "#8F520C")];
/// Nền ô ứng dụng: đỏ son (dải màu QLaw chốt 29/12/2026, bảng màu chung ở qhome-network `logo/README.md`).
const NEN: Mau = &[("0", "#9C2020"), ("0.55", "#560305"), ("1", "#240102")];

// Hình học chữ Q kính lúp, tính theo bán kính ngoài của vành kính R = 1.
/// Vành kính mảnh (dày 9 % R).
const R_TRONG: f64 = 0.91;
/// Bản 16-48 px: vành dày hơn để khỏi mất nét.
const R_TRONG_NHO: f64 = 0.86;
/// Góc cán kính (đuôi Q) so với phương ngang, chéo xuống phải.
const DUOI_GOC: f64 = 50.0;
/// Cổ cán: nối vành với tay cầm.
const CO_TU: f64 = 0.97;
const CO_DEN: f64 = 1.05;
const CO_RONG: f64 = 0.13;
/// Tay cầm ngắn như đuôi chữ Q chạy từ bán kính này tới bán kính kia.
const DUOI_TU: f64 = 1.04;
const DUOI_DEN: f64 = 1.36;
const DUOI_RONG: f64 = 0.17;

/// Ô ứng dụng: góc bo 22,5 % cạnh, viền vàng 1 % cạnh, huy hiệu ~80 %.
const BO_GOC: f64 = 0.225;
const VIEN: f64 = 0.01;

// Cán cân vẽ trong hệ 200 x 200 (giữ tâm xoay .cmb 100,52, .cml 38,52, .cmr 162,52 của style.css).
/// Số đơn vị hệ 200 ứng với R = 1 (cán cân to ra như được phóng dưới kính).
const K: f64 = 114.0;
/// Bản 16-48 px (vành dày hơn nên cán cân nhỏ lại chút).
const K_NHO: f64 = 122.0;

type Mau = &'static [(&'static str, &'static str)];

/// Tên lớp CSS của các phần cán cân.
#[derive(Default)]
struct Lop {
    svg: &'static str,
    cot: &'static str,
    don: &'static str,
    trai: &'static str,
    phai: &'static str,
}

/// Số với tối đa hai chữ số thập phân.
fn f(x: f64) -> String {
    let s = format!("{x:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if matches!(s, "-0" | "") { "0" } else { s }.to_string()
}

fn stops(ds: Mau) -> String {
    ds.iter()
        .map(|(o, c)| format!(r#"<stop offset="{o}" stop-color="{c}"/>"#))
        .collect()
}

/// Vành kính: vòng kín, tô evenodd.
fn vong_q(cx: f64, cy: f64, r: f64, ri: f64) -> String {
    let vong = |r: f64| {
        format!(
            "M{} {}a{r_} {r_} 0 1 0 {} 0a{r_} {r_} 0 1 0 {} 0Z",
            f(cx - r),
            f(cy),
            f(2.0 * r),
            f(-2.0 * r),
            r_ = f(r)
        )
    };
    vong(r) + &vong(ri)
}

/// Cán kính lúp = đuôi Q: cổ mảnh nối vành, tay cầm to dần, đầu bo tròn.
fn duoi_q(cx: f64, cy: f64, r: f64) -> String {
    let (uy, ux) = DUOI_GOC.to_radians().sin_cos();
    let (px, py) = (-uy, ux);
    let p = |t: f64, n: f64| {
        format!(
            "{} {}",
            f(cx + ux * t * r + px * n * r),
            f(cy + uy * t * r + py * n * r)
        )
    };
    let (c, h) = (CO_RONG / 2.0, DUOI_RONG / 2.0);
    let di = [
        p(CO_TU, c),
        p(CO_DEN, c),
        p(DUOI_TU + 0.04, h * 0.8),
        p(DUOI_DEN - h, h),
    ];
    let ve = [p(DUOI_TU + 0.04, -h * 0.8), p(CO_DEN, -c), p(CO_TU, -c)];
    format!(
        "M{}A{hr} {hr} 0 0 0 {}L{}Z",
        di.join("L"),
        p(DUOI_DEN - h, -h),
        ve.join("L"),
        hr = f(h * r)
    )
}

/// Cán cân trong hệ 200 x 200. Bản nhỏ (16-32 px): khối to, không dây treo, không viền tối để khỏi nhòe.
fn can_can(nho: bool, lop: &Lop) -> String {
    let Lop {
        cot,
        don,
        trai,
        phai,
        ..
    } = lop;
    const S: &str = "url(#ql-bac)";
    if nho {
        return format!(
            concat!(
                r#"<g fill="{S}"><path d="M89 184h22l-3-130h-16z"/><path d="M52 198h96l-8-16H60z"/>"#,
                r#"<g class="{don}"><path d="M26 44h148v16H26z"/>"#,
                r#"<g class="{trai}"><path d="M30 52h16l4 46h-24z"/><path d="M4 96h68c-2 22-16 32-34 32S6 118 4 96z"/></g>"#,
                r#"<g class="{phai}"><path d="M154 52h16l4 46h-24z"/><path d="M128 96h68c-2 22-16 32-34 32s-32-10-34-32z"/></g>"#,
                r#"<circle cx="100" cy="52" r="15"/></g></g>"#
            ),
            S = S,
            don = don,
            trai = trai,
            phai = phai
        );
    }
    const VIEN: &str =
        r##"stroke="#2a0509" stroke-opacity=".45" stroke-width="1.6" stroke-linejoin="round""##;
    let dia = |x: i32, ten: &str| {
        format!(
            concat!(
                r#"<g class="{ten}">"#,
                r#"<path d="M{x} 54 {trai} 104M{x} 54l22 50M{x} 54v50" fill="none" stroke="url(#ql-bac)" stroke-width="2.2"/>"#,
                r#"<path d="M{mep} 104h54c-2 16-13 24-27 24s-25-8-27-24z" fill="{S}" {VIEN}/>"#,
                r##"<path d="M{bong} 112c5 6 11 8 18 8" fill="none" stroke="#fff" stroke-opacity=".7" stroke-width="1.6" stroke-linecap="round"/>"##,
                r#"<circle cx="{x}" cy="54" r="4" fill="{S}" {VIEN}/></g>"#
            ),
            ten = ten,
            x = x,
            trai = x - 22,
            mep = x - 27,
            bong = x - 18,
            S = S,
            VIEN = VIEN
        )
    };
    format!(
        concat!(
            r#"<g class="{cot}">"#,
            r#"<path d="M93 175h14l-2-121h-10z" fill="{S}" {VIEN}/>"#,
            r#"<path d="M66 186h68l-6-11H72z" fill="{S}" {VIEN}/>"#,
            r#"<path d="M58 196h84l-4-10H62z" fill="{S}" {VIEN}/>"#,
            "</g>",
            r#"<path d="M100 22c6 6 8 10 8 14a8 8 0 0 1-16 0c0-4 2-8 8-14z" fill="{S}" {VIEN}/>"#,
            r#"<g class="{don}">"#,
            r#"<path d="M34 49c20-9 44-10 66-3 22-7 46-6 66 3l-1 7c-20-8-43-9-65-2-22-7-45-6-65 2z" fill="{S}" {VIEN}/>"#,
            r#"{dia_trai}{dia_phai}"#,
            r#"<circle cx="100" cy="52" r="7" fill="{S}" {VIEN}/>"#,
            "</g>"
        ),
        cot = cot,
        don = don,
        dia_trai = dia(38, trai),
        dia_phai = dia(162, phai),
        S = S,
        VIEN = VIEN
    )
}

/// Gradient userSpaceOnUse theo hệ tọa độ ngoài (vòng, đuôi) và hệ 200 (cán cân).
fn defs_chung(cx: f64, cy: f64, r: f64, bong_dy: f64) -> String {
    let (sin, cos) = DUOI_GOC.to_radians().sin_cos();
    let thang = |id: &str, x1: f64, y1: f64, x2: f64, y2: f64, trong: &str| {
        format!(
            r#"<linearGradient id="{id}" gradientUnits="userSpaceOnUse" x1="{}" y1="{}" x2="{}" y2="{}">{trong}</linearGradient>"#,
            f(x1),
            f(y1),
            f(x2),
            f(y2)
        )
    };
    let (x0, y0, x1, y1) = (cx - r, cy - r, cx + r, cy + r);
    [
        thang("ql-vang", x0, y0, x1, y1, &stops(VANG)),
        thang(
            "ql-duoi",
            cx + cos * CO_TU * r,
            cy + sin * CO_TU * r,
            cx + cos * DUOI_DEN * r,
            cy + sin * DUOI_DEN * r,
            &stops(DUOI),
        ),
        thang("ql-bac", 30.0, 20.0, 170.0, 196.0, &stops(BAC)),
        thang(
            "ql-sang",
            x0,
            y0,
            cx + r / 2.0,
            cy + r / 2.0,
            r##"<stop offset="0" stop-color="#fff"/><stop offset=".5" stop-color="#fff" stop-opacity=".4"/><stop offset="1" stop-color="#fff" stop-opacity="0"/>"##,
        ),
        thang(
            "ql-toi",
            cx - r / 5.0,
            cy - r / 5.0,
            x1,
            y1,
            r#"<stop offset="0" stop-opacity="0"/><stop offset="1" stop-opacity=".3"/>"#,
        ),
        thang(
            "ql-bong",
            0.0,
            y0,
            0.0,
            cy + r * 0.1,
            r##"<stop offset="0" stop-color="#fff" stop-opacity=".5"/><stop offset=".5" stop-color="#fff" stop-opacity=".1"/><stop offset="1" stop-color="#fff" stop-opacity="0"/>"##,
        ),
        format!(
            r##"<radialGradient id="ql-kinh" gradientUnits="userSpaceOnUse" cx="{}" cy="{}" r="{}"><stop offset="0" stop-color="#fff" stop-opacity=".16"/><stop offset=".6" stop-color="#fff" stop-opacity=".05"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>"##,
            f(cx - r * 0.3),
            f(cy - r * 0.35),
            f(r * 1.2)
        ),
        format!(
            r##"<filter id="ql-do" x="-20%" y="-20%" width="140%" height="140%"><feDropShadow dx="0" dy="{}" stdDeviation="{}" flood-color="#000" flood-opacity="0.45"/></filter>"##,
            f(bong_dy),
            f(bong_dy * 1.1)
        ),
    ]
    .concat()
}

/// Một mảng kim loại: màu nền, bóng trắng nửa trên, viền sáng trên trái, viền tối dưới phải.
fn kim_loai(d: &str, nen: &str, net: f64) -> String {
    let net = f(net);
    format!(
        concat!(
            r#"<path d="{d}" fill="{nen}" fill-rule="evenodd"/>"#,
            r#"<path d="{d}" fill="url(#ql-bong)" fill-rule="evenodd"/>"#,
            r#"<path d="{d}" fill="none" stroke="url(#ql-sang)" stroke-width="{net}"/>"#,
            r#"<path d="{d}" fill="none" stroke="url(#ql-toi)" stroke-width="{net}"/>"#
        ),
        d = d,
        nen = nen,
        net = net
    )
}

/// Kính lúp chữ Q: mặt kính, cán cân bên trong, vệt sáng trên kính, vành, cán kính.
fn huy_hieu(cx: f64, cy: f64, r: f64, nho: bool, lop: &Lop) -> String {
    let net = f64::max(0.5, r * 0.02);
    let ri = r * if nho { R_TRONG_NHO } else { R_TRONG };
    let w = 200.0 * r / if nho { K_NHO } else { K };
    // Vệt lóa cong ở góc trên trái, vẽ đè lên cán cân.
    let loa = if nho {
        String::new()
    } else {
        let ro = ri * 0.84;
        let diem = |goc: f64| {
            let (s, c) = goc.to_radians().sin_cos();
            format!("{} {}", f(cx + ro * c), f(cy + ro * s))
        };
        format!(
            r##"<path d="M{}A{ro} {ro} 0 0 1 {}" fill="none" stroke="#fff" stroke-opacity=".55" stroke-width="{}" stroke-linecap="round"/>"##,
            diem(196.0),
            diem(248.0),
            f(r * 0.045),
            ro = f(ro)
        )
    };
    format!(
        concat!(
            r#"<g filter="url(#ql-do)">"#,
            r#"<circle cx="{cx}" cy="{cy}" r="{ri}" fill="url(#ql-kinh)"/>"#,
            r#"<svg class="{lop}" x="{x}" y="{y}" width="{w}" height="{w}" viewBox="0 0 200 200" overflow="visible">{can}</svg>"#,
            r#"{loa}<g class="">{duoi}</g><g class="">{vanh}</g></g>"#
        ),
        cx = f(cx),
        cy = f(cy),
        ri = f(ri),
        lop = lop.svg,
        x = f(cx - w / 2.0),
        y = f(cy - w / 2.0 - r * 0.06),
        w = f(w),
        can = can_can(nho, lop),
        loa = loa,
        duoi = kim_loai(&duoi_q(cx, cy, r), "url(#ql-duoi)", net),
        vanh = kim_loai(&vong_q(cx, cy, r, ri), "url(#ql-vang)", net),
    )
}

#[derive(Clone, Copy, PartialEq)]
enum Kieu {
    Thuong,
    /// Bản 16-48 px, lược chi tiết.
    Nho,
    /// Nền tràn hết ô, huy hiệu nằm trong vùng an toàn 80 % (maskable).
    Tran,
}

/// Ô vuông bo góc nền đỏ son, viền vàng mảnh, huy hiệu ở giữa. Trả (defs, thân).
fn o_ung_dung(s: f64, kieu: Kieu, lop: &Lop) -> (String, String) {
    let nho = kieu == Kieu::Nho;
    let canh = f(s);
    let (r, nen) = if kieu == Kieu::Tran {
        (
            s * 0.28,
            format!(r#"<rect width="{canh}" height="{canh}" fill="url(#ql-nen)"/>"#),
        )
    } else {
        let (vien, rx) = (s * VIEN, s * BO_GOC);
        (
            s * if nho { 0.40 } else { 0.385 },
            format!(
                concat!(
                    r#"<rect width="{canh}" height="{canh}" rx="{rx}" fill="url(#ql-nen)"/>"#,
                    r#"<rect width="{canh}" height="{canh}" rx="{rx}" fill="url(#ql-quang)"/>"#,
                    r#"<rect x="{x}" y="{x}" width="{w}" height="{w}" rx="{rxt}" fill="none" stroke="url(#ql-vang-o)" stroke-width="{net}"/>"#
                ),
                canh = canh,
                rx = f(rx),
                x = f(vien / 2.0),
                w = f(s - vien),
                rxt = f(rx - vien / 2.0),
                net = f(if nho { vien.max(s / 40.0) } else { vien }),
            ),
        )
    };
    // Dời tâm kính lên trái để cả kính và cán cân nằm giữa ô.
    let (cx, cy) = (s * 0.51, s * 0.48);
    let defs = format!(
        concat!(
            r#"<linearGradient id="ql-nen" x1="0" y1="0" x2="1" y2="1">{nen}</linearGradient>"#,
            r##"<radialGradient id="ql-quang" cx=".35" cy=".3" r=".75"><stop offset="0" stop-color="#C2161F" stop-opacity=".45"/><stop offset="1" stop-color="#C2161F" stop-opacity="0"/></radialGradient>"##,
            r#"<linearGradient id="ql-vang-o" x1="0" y1="0" x2="1" y2="1">{vang}</linearGradient>{chung}"#
        ),
        nen = stops(NEN),
        vang = stops(VANG),
        chung = defs_chung(cx, cy, r, s * 0.012)
    );
    (defs, nen + &huy_hieu(cx, cy, r, nho, lop))
}

fn svg(canh: f64, kieu: Kieu) -> String {
    let (defs, than) = o_ung_dung(canh, kieu, &Lop::default());
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {c} {c}\"><defs>{defs}</defs>{than}</svg>\n",
        c = f(canh)
    )
}

const CSS_LOGO_DONG: &str = concat!(
    ".an{transform-origin:64px 64px;animation:nen .55s cubic-bezier(.7,0,.9,.4) both}",
    ".cm .cot,.cm .don,.cm .dia{transform-box:view-box}",
    ".cm .cot{transform-origin:100px 196px;animation:moc .5s cubic-bezier(.2,.9,.1,1) .35s both}",
    ".cm .don{transform-origin:100px 52px;animation:can 1.9s cubic-bezier(.2,.9,.1,1) .5s both,dua 9s ease-in-out 2.6s infinite}",
    ".cm .dia.t{transform-origin:38px 54px;animation:can-n 1.9s cubic-bezier(.2,.9,.1,1) .5s both,dua-n 9s ease-in-out 2.6s infinite}",
    ".cm .dia.p{transform-origin:162px 54px;animation:can-n 1.9s cubic-bezier(.2,.9,.1,1) .5s both,dua-n 9s ease-in-out 2.6s infinite}",
    ".loe{animation:luot 9s cubic-bezier(.2,.9,.1,1) 2.2s infinite both}",
    ".tia{opacity:0;animation:nhay 4.5s ease-in-out infinite}",
    ".tia.b{animation-delay:1.3s}.tia.c{animation-delay:2.4s}.tia.d{animation-delay:3.3s}",
    "@keyframes nen{0%{transform:scale(1.5) rotate(-7deg);opacity:0}65%{transform:scale(.95);opacity:1}100%{transform:none}}",
    "@keyframes moc{from{transform:scaleY(0)}}",
    "@keyframes can{0%{transform:rotate(-14deg)}30%{transform:rotate(9deg)}55%{transform:rotate(-5deg)}78%{transform:rotate(2deg)}100%{transform:none}}",
    "@keyframes can-n{0%{transform:rotate(14deg)}30%{transform:rotate(-9deg)}55%{transform:rotate(5deg)}78%{transform:rotate(-2deg)}100%{transform:none}}",
    "@keyframes dua{0%,70%,100%{transform:none}78%{transform:rotate(-5deg)}87%{transform:rotate(3deg)}94%{transform:rotate(-1deg)}}",
    "@keyframes dua-n{0%,70%,100%{transform:none}78%{transform:rotate(5deg)}87%{transform:rotate(-3deg)}94%{transform:rotate(1deg)}}",
    "@keyframes luot{0%,72%{transform:translateX(-150px)}86%,100%{transform:translateX(170px)}}",
    "@keyframes nhay{0%,100%{opacity:0;transform:scale(.4)}12%{opacity:1;transform:scale(1)}26%{opacity:0;transform:scale(.4)}}",
    "@media (prefers-reduced-motion:reduce){*{animation:none!important}.tia{opacity:.8}}",
);

/// /static/logo.svg: ấn nện, cán cân lắc rồi tự cân bằng, vệt sáng, tia.
fn logo_dong() -> String {
    let lop = Lop {
        svg: "cm",
        cot: "cot",
        don: "don",
        trai: "dia t",
        phai: "dia p",
    };
    let (defs, than) = o_ung_dung(128.0, Kieu::Thuong, &lop);
    format!(
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" role="img" aria-label="QLaw">"#,
            "<!-- Logo động QLaw (sinh bởi cong-cu/kho/src/logo.rs): ấn nện xuống, cán cân lắc rồi tự cân bằng, ",
            "vệt sáng lướt qua. Chạy được khi nhúng bằng <img>; máy bật giảm chuyển động thì đứng yên. -->",
            r#"<defs>{defs}<path id="ql-tia" d="M0-5 1.2-1.2 5 0 1.2 1.2 0 5-1.2 1.2-5 0-1.2-1.2z"/>"#,
            r#"<clipPath id="ql-khung"><rect width="128" height="128" rx="{rx}"/></clipPath>"#,
            r#"<style>{css}</style></defs><g class="an">{than}"#,
            r##"<g clip-path="url(#ql-khung)"><path class="loe" d="M30 0h22L22 128H0z" fill="#fff" fill-opacity=".16"/></g></g>"##,
            r##"<g fill="#ffe9a8">"##,
            r##"<g transform="translate(112 16)"><use class="tia" href="#ql-tia"/></g>"##,
            r##"<g transform="translate(14 30) scale(.7)"><use class="tia b" href="#ql-tia"/></g>"##,
            r##"<g transform="translate(118 112) scale(.6)"><use class="tia c" href="#ql-tia"/></g>"##,
            r##"<g transform="translate(16 112) scale(.8)"><use class="tia d" href="#ql-tia"/></g>"##,
            "</g></svg>\n"
        ),
        defs = defs,
        rx = f(128.0 * BO_GOC),
        css = CSS_LOGO_DONG,
        than = than
    )
}

/// Logo 40 px ở thanh đầu trang; nhúng thẳng vào HTML.
///
/// Giữ lớp cm / cmb / cml / cmr để style.css lắc cán cân khi rê chuột, và giữ gradient #gv, #gv2 vì
/// ban-do.svg ở trang chủ dùng lại hai gradient này.
fn dau_trang() -> String {
    let lop = Lop {
        svg: "cm",
        cot: "",
        don: "cmb",
        trai: "cml",
        phai: "cmr",
    };
    let (defs, than) = o_ung_dung(128.0, Kieu::Thuong, &lop);
    format!(
        concat!(
            r#"<svg class="logo" viewBox="0 0 128 128" width="40" height="40" aria-hidden="true"><defs>"#,
            r##"<linearGradient id="gv" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fbe7a6"/><stop offset=".5" stop-color="#e9c35a"/><stop offset="1" stop-color="#b98522"/></linearGradient>"##,
            r##"<linearGradient id="gv2" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f7dc8d"/><stop offset="1" stop-color="#a87618"/></linearGradient>"##,
            "{defs}</defs>{than}</svg>"
        ),
        defs = defs,
        than = than
    )
    // Id trong trang phải riêng.
    .replace("ql-", "qd-")
}

pub fn chay(root: &Path) -> Result<()> {
    for (tep, noi_dung) in [
        ("src/web/logo.svg", logo_dong()),
        ("src/web/dau-trang.svg", dau_trang()),
        ("src/web/icons/favicon.svg", svg(128.0, Kieu::Nho)),
        ("cong-cu/kho/icon/o.svg", svg(512.0, Kieu::Thuong)),
        ("cong-cu/kho/icon/o-nho.svg", svg(512.0, Kieu::Nho)),
        ("cong-cu/kho/icon/maskable.svg", svg(512.0, Kieu::Tran)),
    ] {
        std::fs::write(root.join(tep), noi_dung).with_context(|| format!("ghi {tep}"))?;
        println!("đã ghi {tep}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_gon() {
        assert_eq!(f(1.50), "1.5");
        assert_eq!(f(100.0), "100");
        assert_eq!(f(-0.001), "0");
    }

    /// File trong repo đúng là file lệnh này sinh ra.
    #[test]
    fn khop_file_trong_repo() {
        assert_eq!(logo_dong(), include_str!("../../../src/web/logo.svg"));
        assert_eq!(dau_trang(), include_str!("../../../src/web/dau-trang.svg"));
        assert_eq!(
            svg(128.0, Kieu::Nho),
            include_str!("../../../src/web/icons/favicon.svg")
        );
        assert_eq!(svg(512.0, Kieu::Thuong), include_str!("../icon/o.svg"));
        assert_eq!(svg(512.0, Kieu::Nho), include_str!("../icon/o-nho.svg"));
        assert_eq!(svg(512.0, Kieu::Tran), include_str!("../icon/maskable.svg"));
    }
}
