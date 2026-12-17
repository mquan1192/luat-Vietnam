#!/usr/bin/env python3
"""Sinh logo QLaw: chữ Q là kính lúp vàng nét mảnh soi cán cân bạc bên trong, theo nét logo QHome.

Chỉ dùng thư viện chuẩn. Chạy từ gốc repo:

    python3 tools/icon/logo_qlaw.py            # ghi các file SVG vào src/web/
    node tools/icon/chup_icon.js               # chụp PNG, favicon.ico, ảnh xem trước

Đầu ra:
    src/web/logo.svg              logo động (ấn nện, vòng Q, cán cân tự cân bằng); /static/logo.svg, og:image
    src/web/dau-trang.svg         logo nhỏ ở thanh đầu trang (cán cân lắc khi rê chuột, xem style.css .cm)
    src/web/icons/favicon.svg     favicon vector, bản lược chi tiết cho cỡ nhỏ
    tools/icon/nguon/*.svg        nguồn để chụp PNG (ô ứng dụng, maskable, bản 16 px)

Mọi thông số nằm ở khối THÔNG SỐ dưới đây; sửa rồi chạy lại hai lệnh trên.
"""

from __future__ import annotations

import math
import pathlib
import sys

GOC = pathlib.Path(__file__).resolve().parents[2]

# ---------------------------------------------------------------- THÔNG SỐ
# Màu kim loại theo QHome (qn-home.svg).
VANG = [("0", "#FFF1B8"), ("0.35", "#F6C552"), ("0.7", "#D4952A"), ("1", "#8F520C")]
BAC = [("0", "#FFFFFF"), ("0.35", "#E8EDF3"), ("0.7", "#B8C3D0"), ("1", "#7C889A")]
DUOI = [("0", "#FFF1B8"), ("0.45", "#F6C552"), ("1", "#8F520C")]  # đuôi Q: vàng sáng -> vàng sẫm

# Nền ô ứng dụng: đỏ son sẫm, màu chủ của trang (theme_color #7C0B13).
NEN = [("0", "#6E0C15"), ("0.55", "#3E060C"), ("1", "#1E0306")]

# Hình học chữ Q kính lúp, tính theo bán kính ngoài của vành kính R = 1.
R_TRONG = 0.91  # vành kính mảnh (dày 9 % R)
R_TRONG_NHO = 0.86  # bản 16-48 px: vành dày hơn để khỏi mất nét
HO = []  # chỗ hở trên vành: (góc độ, rộng); để trống = vành kín như mắt kính lúp
DUOI_GOC = 50.0  # góc cán kính (đuôi Q) so với phương ngang, chéo xuống phải
CO_TU, CO_DEN, CO_RONG = 0.97, 1.05, 0.13  # cổ cán: nối vành với tay cầm
DUOI_TU, DUOI_DEN = 1.04, 1.36  # tay cầm ngắn như đuôi chữ Q chạy từ bán kính này tới bán kính kia
DUOI_RONG = 0.17

# Ô ứng dụng: góc bo 22,5 % cạnh, viền vàng 1 % cạnh, huy hiệu ~80 %.
BO_GOC = 0.225
VIEN = 0.01

# Cán cân vẽ trong hệ 200 x 200 (giữ tâm xoay .cmb 100,52, .cml 38,52, .cmr 162,52 của style.css).
K = 114.0  # số đơn vị hệ 200 ứng với R = 1 (cán cân to ra như được phóng dưới kính)
K_NHO = 122.0  # bản 16-48 px (vành dày hơn nên cán cân nhỏ lại chút)
# ----------------------------------------------------------------


def f(x: float) -> str:
    s = f"{x:.2f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


def stops(ds) -> str:
    return "".join(f'<stop offset="{o}" stop-color="{c}"/>' for o, c in ds)


def vong_q(cx: float, cy: float, r: float, ri: float) -> str:
    """Vành kính: vòng kín (tô evenodd), hoặc các cung có chỗ hở mép song song như QHome."""
    if not HO:
        return (
            f"M{f(cx - r)} {f(cy)}a{f(r)} {f(r)} 0 1 0 {f(2 * r)} 0a{f(r)} {f(r)} 0 1 0 {f(-2 * r)} 0Z"
            f"M{f(cx - ri)} {f(cy)}a{f(ri)} {f(ri)} 0 1 0 {f(2 * ri)} 0a{f(ri)} {f(ri)} 0 1 0 {f(-2 * ri)} 0Z"
        )
    ho = sorted(((g % 360), w * r) for g, w in HO)
    doan = []
    for i, (g, w) in enumerate(ho):
        g2, w2 = ho[(i + 1) % len(ho)]
        if g2 <= g:
            g2 += 360
        doan.append((g, w, g2, w2))
    parts = []
    for g1, w1, g2, w2 in doan:

        def diem(rad: float, goc: float, nua: float, sau: bool) -> tuple[float, float]:
            lech = math.degrees(math.asin(min(1.0, nua / rad)))
            a = math.radians(goc + lech if sau else goc - lech)
            return cx + rad * math.cos(a), cy + rad * math.sin(a)

        a0 = diem(r, g1, w1 / 2, True)
        a1 = diem(r, g2, w2 / 2, False)
        b1 = diem(ri, g2, w2 / 2, False)
        b0 = diem(ri, g1, w1 / 2, True)
        lon = 1 if (g2 - g1) > 180 else 0
        parts.append(
            f"M{f(a0[0])} {f(a0[1])}A{f(r)} {f(r)} 0 {lon} 1 {f(a1[0])} {f(a1[1])}"
            f"L{f(b1[0])} {f(b1[1])}A{f(ri)} {f(ri)} 0 {lon} 0 {f(b0[0])} {f(b0[1])}Z"
        )
    return "".join(parts)


def duoi_q(cx: float, cy: float, r: float) -> str:
    """Cán kính lúp = đuôi Q: cổ mảnh nối vành, tay cầm to dần, đầu bo tròn."""
    a = math.radians(DUOI_GOC)
    ux, uy = math.cos(a), math.sin(a)
    px, py = -uy, ux

    def p(t: float, n: float) -> tuple[float, float]:
        return cx + ux * t * r + px * n * r, cy + uy * t * r + py * n * r

    c, h = CO_RONG / 2, DUOI_RONG / 2
    pts = [p(CO_TU, c), p(CO_DEN, c), p(DUOI_TU + 0.04, h * 0.8), p(DUOI_DEN - h, h)]
    e1 = p(DUOI_DEN - h, -h)
    back = [p(DUOI_TU + 0.04, -h * 0.8), p(CO_DEN, -c), p(CO_TU, -c)]
    d = "M" + "L".join(f"{f(x)} {f(y)}" for x, y in pts)
    d += f"A{f(h * r)} {f(h * r)} 0 0 0 {f(e1[0])} {f(e1[1])}"
    d += "L" + "L".join(f"{f(x)} {f(y)}" for x, y in back) + "Z"
    return d


def can_can(nho: bool, lop: dict[str, str]) -> str:
    """Cán cân trong hệ 200 x 200; lop đặt tên lớp cho phần đòn, đĩa trái, đĩa phải, cột."""
    s = "url(#ql-bac)"
    if nho:
        # Bản 16-32 px: khối to, không dây treo, không viền tối để khỏi nhòe.
        return (
            f'<g fill="{s}"><path d="M89 184h22l-3-130h-16z"/><path d="M52 198h96l-8-16H60z"/>'
            f'<g class="{lop["don"]}"><path d="M26 44h148v16H26z"/>'
            f'<g class="{lop["trai"]}"><path d="M30 52h16l4 46h-24z"/><path d="M4 96h68c-2 22-16 32-34 32S6 118 4 96z"/></g>'
            f'<g class="{lop["phai"]}"><path d="M154 52h16l4 46h-24z"/><path d="M128 96h68c-2 22-16 32-34 32s-32-10-34-32z"/></g>'
            '<circle cx="100" cy="52" r="15"/></g></g>'
        )
    vien = 'stroke="#2a0509" stroke-opacity=".45" stroke-width="1.6" stroke-linejoin="round"'
    cot = (
        f'<g class="{lop["cot"]}">'
        f'<path d="M93 175h14l-2-121h-10z" fill="{s}" {vien}/>'
        f'<path d="M66 186h68l-6-11H72z" fill="{s}" {vien}/>'
        f'<path d="M58 196h84l-4-10H62z" fill="{s}" {vien}/>'
        "</g>"
    )
    dinh = (
        ""
        if nho
        else f'<path d="M100 22c6 6 8 10 8 14a8 8 0 0 1-16 0c0-4 2-8 8-14z" fill="{s}" {vien}/>'
    )

    def dia(x: int, ten: str) -> str:
        day = (
            ""
            if nho
            else f'<path d="M{x} 54 {x - 22} 104M{x} 54l22 50M{x} 54v50" fill="none" stroke="url(#ql-bac)" stroke-width="2.2"/>'
        )
        bat = f'<path d="M{x - 27} 104h54c-2 16-13 24-27 24s-25-8-27-24z" fill="{s}" {vien}/>'
        bong = (
            ""
            if nho
            else f'<path d="M{x - 18} 112c5 6 11 8 18 8" fill="none" stroke="#fff" stroke-opacity=".7" stroke-width="1.6" stroke-linecap="round"/>'
        )
        moc = f'<circle cx="{x}" cy="54" r="4" fill="{s}" {vien}/>'
        return f'<g class="{ten}">{day}{bat}{bong}{moc}</g>'

    don = (
        f'<g class="{lop["don"]}">'
        f'<path d="M34 49c20-9 44-10 66-3 22-7 46-6 66 3l-1 7c-20-8-43-9-65-2-22-7-45-6-65 2z" fill="{s}" {vien}/>'
        f'{dia(38, lop["trai"])}{dia(162, lop["phai"])}'
        f'<circle cx="100" cy="52" r="{7 if not nho else 9}" fill="{s}" {vien}/>'
        "</g>"
    )
    return cot + dinh + don


def defs_chung(cx: float, cy: float, r: float, bong_dy: float, bong_mo: float) -> str:
    """Gradient userSpaceOnUse theo hệ toạ độ ngoài (vòng, đuôi) và hệ 200 (cán cân)."""
    x0, y0, x1, y1 = cx - r, cy - r, cx + r, cy + r
    a = math.radians(DUOI_GOC)
    t0 = (cx + math.cos(a) * CO_TU * r, cy + math.sin(a) * CO_TU * r)
    t1 = (cx + math.cos(a) * DUOI_DEN * r, cy + math.sin(a) * DUOI_DEN * r)
    return (
        f'<linearGradient id="ql-vang" gradientUnits="userSpaceOnUse" x1="{f(x0)}" y1="{f(y0)}" x2="{f(x1)}" y2="{f(y1)}">{stops(VANG)}</linearGradient>'
        f'<linearGradient id="ql-duoi" gradientUnits="userSpaceOnUse" x1="{f(t0[0])}" y1="{f(t0[1])}" x2="{f(t1[0])}" y2="{f(t1[1])}">{stops(DUOI)}</linearGradient>'
        f'<linearGradient id="ql-bac" gradientUnits="userSpaceOnUse" x1="30" y1="20" x2="170" y2="196">{stops(BAC)}</linearGradient>'
        f'<linearGradient id="ql-sang" gradientUnits="userSpaceOnUse" x1="{f(x0)}" y1="{f(y0)}" x2="{f(cx + r / 2)}" y2="{f(cy + r / 2)}"><stop offset="0" stop-color="#fff"/><stop offset=".5" stop-color="#fff" stop-opacity=".4"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>'
        f'<linearGradient id="ql-toi" gradientUnits="userSpaceOnUse" x1="{f(cx - r / 5)}" y1="{f(cy - r / 5)}" x2="{f(x1)}" y2="{f(y1)}"><stop offset="0" stop-opacity="0"/><stop offset="1" stop-opacity=".3"/></linearGradient>'
        f'<linearGradient id="ql-bong" gradientUnits="userSpaceOnUse" x1="0" y1="{f(y0)}" x2="0" y2="{f(cy + r * 0.1)}"><stop offset="0" stop-color="#fff" stop-opacity=".5"/><stop offset=".5" stop-color="#fff" stop-opacity=".1"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>'
        f'<radialGradient id="ql-kinh" gradientUnits="userSpaceOnUse" cx="{f(cx - r * 0.3)}" cy="{f(cy - r * 0.35)}" r="{f(r * 1.2)}"><stop offset="0" stop-color="#fff" stop-opacity=".16"/><stop offset=".6" stop-color="#fff" stop-opacity=".05"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>'
        f'<filter id="ql-do" x="-20%" y="-20%" width="140%" height="140%"><feDropShadow dx="0" dy="{f(bong_dy)}" stdDeviation="{f(bong_dy * 1.1)}" flood-color="#000" flood-opacity="{bong_mo}"/></filter>'
    )


def kim_loai(d: str, nen: str, net: float) -> str:
    """Một mảng kim loại: màu nền, bóng trắng nửa trên, viền sáng trên trái, viền tối dưới phải."""
    return (
        f'<path d="{d}" fill="{nen}" fill-rule="evenodd"/>'
        f'<path d="{d}" fill="url(#ql-bong)" fill-rule="evenodd"/>'
        f'<path d="{d}" fill="none" stroke="url(#ql-sang)" stroke-width="{f(net)}"/>'
        f'<path d="{d}" fill="none" stroke="url(#ql-toi)" stroke-width="{f(net)}"/>'
    )


def huy_hieu(cx: float, cy: float, r: float, nho: bool, lop: dict[str, str], lop_q: str = "", lop_duoi: str = "") -> str:
    """Kính lúp chữ Q: mặt kính, cán cân bên trong, vệt sáng trên kính, vành, cán kính."""
    net = max(0.5, r * 0.02)
    ri = r * (R_TRONG_NHO if nho else R_TRONG)
    w = 200 * r / (K_NHO if nho else K)
    can = f'<svg class="{lop["svg"]}" x="{f(cx - w / 2)}" y="{f(cy - w / 2 - r * 0.06)}" width="{f(w)}" height="{f(w)}" viewBox="0 0 200 200" overflow="visible">{can_can(nho, lop)}</svg>'
    dq = vong_q(cx, cy, r, ri)
    dd = duoi_q(cx, cy, r)
    # mặt kính: lớp sáng rất nhẹ, rồi vệt lóa cong ở góc trên trái (vẽ đè lên cán cân)
    mat = f'<circle cx="{f(cx)}" cy="{f(cy)}" r="{f(ri)}" fill="url(#ql-kinh)"/>'
    ro = ri * 0.84
    g0, g1 = math.radians(196), math.radians(248)
    loa = (
        ""
        if nho
        else f'<path d="M{f(cx + ro * math.cos(g0))} {f(cy + ro * math.sin(g0))}A{f(ro)} {f(ro)} 0 0 1 {f(cx + ro * math.cos(g1))} {f(cy + ro * math.sin(g1))}" fill="none" stroke="#fff" stroke-opacity=".55" stroke-width="{f(r * 0.045)}" stroke-linecap="round"/>'
    )
    return (
        f'<g filter="url(#ql-do)">'
        f"{mat}{can}{loa}"
        f'<g class="{lop_duoi}">{kim_loai(dd, "url(#ql-duoi)", net)}</g>'
        f'<g class="{lop_q}">{kim_loai(dq, "url(#ql-vang)", net)}</g>'
        "</g>"
    )


def o_ung_dung(canh: float, nho: bool, lop=None, tran=False, them="") -> str:
    """Ô vuông bo góc nền đỏ son sẫm, viền vàng mảnh, huy hiệu ở giữa. tran=True: nền tràn (maskable)."""
    lop = lop or {"svg": "", "cot": "", "don": "", "trai": "", "phai": ""}
    s = canh
    vien = s * VIEN
    if tran:
        r = s * 0.28  # vùng an toàn 80 %: cả huy hiệu nằm trong vòng tròn 40 % cạnh
        nen = f'<rect width="{f(s)}" height="{f(s)}" fill="url(#ql-nen)"/>'
    else:
        r = s * 0.385
        rx = s * BO_GOC
        nen = (
            f'<rect width="{f(s)}" height="{f(s)}" rx="{f(rx)}" fill="url(#ql-nen)"/>'
            f'<rect width="{f(s)}" height="{f(s)}" rx="{f(rx)}" fill="url(#ql-quang)"/>'
            f'<rect x="{f(vien / 2)}" y="{f(vien / 2)}" width="{f(s - vien)}" height="{f(s - vien)}" rx="{f(rx - vien / 2)}" fill="none" stroke="url(#ql-vang-o)" stroke-width="{f(vien if not nho else max(vien, s / 40))}"/>'
        )
    # dời tâm kính lên trái để cả kính + cán cân giữa ô
    cx, cy = s * 0.51, s * 0.48
    if nho and not tran:
        r = s * 0.40
    d = (
        f'<linearGradient id="ql-nen" x1="0" y1="0" x2="1" y2="1">{stops(NEN)}</linearGradient>'
        f'<radialGradient id="ql-quang" cx=".35" cy=".3" r=".75"><stop offset="0" stop-color="#C2161F" stop-opacity=".45"/><stop offset="1" stop-color="#C2161F" stop-opacity="0"/></radialGradient>'
        f'<linearGradient id="ql-vang-o" x1="0" y1="0" x2="1" y2="1">{stops(VANG)}</linearGradient>'
        + defs_chung(cx, cy, r, s * 0.012, 0.45)
    )
    return d, nen + huy_hieu(cx, cy, r, nho, lop) + them


def svg(view: float, defs: str, body: str, dau: str = "", style: str = "") -> str:
    st = f"<style>{style}</style>" if style else ""
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {f(view)} {f(view)}"{dau}>'
        f"<defs>{defs}{st}</defs>{body}</svg>\n"
    )


def logo_dong() -> str:
    """/static/logo.svg: giữ các hiệu ứng của logo cũ (ấn nện, cán cân lắc rồi tự cân bằng, vệt sáng, tia)."""
    lop = {"svg": "cm", "cot": "cot", "don": "don", "trai": "dia t", "phai": "dia p"}
    s = 128.0
    defs, body = o_ung_dung(s, False, lop)
    tia = (
        '<path id="ql-tia" d="M0-5 1.2-1.2 5 0 1.2 1.2 0 5-1.2 1.2-5 0-1.2-1.2z"/>'
        f'<clipPath id="ql-khung"><rect width="128" height="128" rx="{f(128 * BO_GOC)}"/></clipPath>'
    )
    style = (
        ".an{transform-origin:64px 64px;animation:nen .55s cubic-bezier(.7,0,.9,.4) both}"
        ".cm .cot,.cm .don,.cm .dia{transform-box:view-box}"
        ".cm .cot{transform-origin:100px 196px;animation:moc .5s cubic-bezier(.2,.9,.1,1) .35s both}"
        ".cm .don{transform-origin:100px 52px;animation:can 1.9s cubic-bezier(.2,.9,.1,1) .5s both,dua 9s ease-in-out 2.6s infinite}"
        ".cm .dia.t{transform-origin:38px 54px;animation:can-n 1.9s cubic-bezier(.2,.9,.1,1) .5s both,dua-n 9s ease-in-out 2.6s infinite}"
        ".cm .dia.p{transform-origin:162px 54px;animation:can-n 1.9s cubic-bezier(.2,.9,.1,1) .5s both,dua-n 9s ease-in-out 2.6s infinite}"
        ".loe{animation:luot 9s cubic-bezier(.2,.9,.1,1) 2.2s infinite both}"
        ".tia{opacity:0;animation:nhay 4.5s ease-in-out infinite}"
        ".tia.b{animation-delay:1.3s}.tia.c{animation-delay:2.4s}.tia.d{animation-delay:3.3s}"
        "@keyframes nen{0%{transform:scale(1.5) rotate(-7deg);opacity:0}65%{transform:scale(.95);opacity:1}100%{transform:none}}"
        "@keyframes moc{from{transform:scaleY(0)}}"
        "@keyframes can{0%{transform:rotate(-14deg)}30%{transform:rotate(9deg)}55%{transform:rotate(-5deg)}78%{transform:rotate(2deg)}100%{transform:none}}"
        "@keyframes can-n{0%{transform:rotate(14deg)}30%{transform:rotate(-9deg)}55%{transform:rotate(5deg)}78%{transform:rotate(-2deg)}100%{transform:none}}"
        "@keyframes dua{0%,70%,100%{transform:none}78%{transform:rotate(-5deg)}87%{transform:rotate(3deg)}94%{transform:rotate(-1deg)}}"
        "@keyframes dua-n{0%,70%,100%{transform:none}78%{transform:rotate(5deg)}87%{transform:rotate(-3deg)}94%{transform:rotate(1deg)}}"
        "@keyframes luot{0%,72%{transform:translateX(-150px)}86%,100%{transform:translateX(170px)}}"
        "@keyframes nhay{0%,100%{opacity:0;transform:scale(.4)}12%{opacity:1;transform:scale(1)}26%{opacity:0;transform:scale(.4)}}"
        "@media (prefers-reduced-motion:reduce){*{animation:none!important}.tia{opacity:.8}}"
    )
    body = (
        f'<g class="an">{body}'
        '<g clip-path="url(#ql-khung)"><path class="loe" d="M30 0h22L22 128H0z" fill="#fff" fill-opacity=".16"/></g></g>'
        '<g fill="#ffe9a8">'
        '<g transform="translate(112 16)"><use class="tia" href="#ql-tia"/></g>'
        '<g transform="translate(14 30) scale(.7)"><use class="tia b" href="#ql-tia"/></g>'
        '<g transform="translate(118 112) scale(.6)"><use class="tia c" href="#ql-tia"/></g>'
        '<g transform="translate(16 112) scale(.8)"><use class="tia d" href="#ql-tia"/></g>'
        "</g>"
    )
    chu_thich = (
        "<!-- Logo động QLaw (sinh bởi tools/icon/logo_qlaw.py): ấn nện xuống, cán cân lắc rồi tự cân bằng, "
        "vệt sáng lướt qua. Chạy được khi nhúng bằng <img>; máy bật giảm chuyển động thì đứng yên. -->"
    )
    out = svg(s, defs + tia, body, ' role="img" aria-label="QLaw"', style)
    return out.replace("<defs>", chu_thich + "<defs>", 1)


def dau_trang() -> str:
    """Logo 40 px ở thanh đầu trang; nhúng thẳng vào HTML.

    Giữ lớp cm / cmb / cml / cmr để style.css lắc cán cân khi rê chuột, và giữ gradient #gv, #gv2
    vì ban-do.svg ở trang chủ dùng lại hai gradient này.
    """
    lop = {"svg": "cm", "cot": "", "don": "cmb", "trai": "cml", "phai": "cmr"}
    defs, body = o_ung_dung(128.0, False, lop)
    cu = (
        '<linearGradient id="gv" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fbe7a6"/><stop offset=".5" stop-color="#e9c35a"/><stop offset="1" stop-color="#b98522"/></linearGradient>'
        '<linearGradient id="gv2" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f7dc8d"/><stop offset="1" stop-color="#a87618"/></linearGradient>'
    )
    out = f'<svg class="logo" viewBox="0 0 128 128" width="40" height="40" aria-hidden="true"><defs>{cu}{defs}</defs>{body}</svg>'
    # các id trong trang phải riêng: đổi tiền tố ql- thành qd- cho bản nhúng
    return out.replace("ql-", "qd-")


def main() -> int:
    web = GOC / "src" / "web"
    nguon = GOC / "tools" / "icon" / "nguon"
    nguon.mkdir(parents=True, exist_ok=True)
    (web / "logo.svg").write_text(logo_dong(), encoding="utf-8")
    (web / "dau-trang.svg").write_text(dau_trang(), encoding="utf-8")
    d, b = o_ung_dung(128.0, True)
    (web / "icons" / "favicon.svg").write_text(svg(128, d, b), encoding="utf-8")
    d, b = o_ung_dung(512.0, False)
    (nguon / "o.svg").write_text(svg(512, d, b), encoding="utf-8")
    d, b = o_ung_dung(512.0, True)
    (nguon / "o-nho.svg").write_text(svg(512, d, b), encoding="utf-8")
    d, b = o_ung_dung(512.0, False, tran=True)
    (nguon / "maskable.svg").write_text(svg(512, d, b), encoding="utf-8")
    print("đã ghi: src/web/logo.svg, src/web/dau-trang.svg, src/web/icons/favicon.svg, tools/icon/nguon/*.svg")
    return 0


if __name__ == "__main__":
    sys.exit(main())
