//! Chép bộ icon QLaw từ bộ logo chung (`logo/qlaw/` của repo qhome-network) rồi dựng phần chỉ trang này
//! cần. Nét vẽ sửa ở `tools/logo/` của repo đó, không sửa ở đây.
//!
//! Ghi `src/web/logo.svg` (logo động), `src/web/icons/*`, `src/web/dau-trang.svg` (logo nhúng ở thanh đầu
//! trang), ghép lại icon trong `src/web/og.png` và ảnh xem trước.

use anyhow::{ensure, Context, Result};
use image::{imageops, ImageFormat, Rgba, RgbaImage};
use std::path::Path;

/// Chép nguyên từng byte: (tên trong bộ chung, đích trong repo này).
const CHEP: [(&str, &str); 7] = [
    ("logo.svg", "src/web/logo.svg"),
    ("favicon.svg", "src/web/icons/favicon.svg"),
    ("favicon.ico", "src/web/icons/favicon.ico"),
    ("apple-touch-icon.png", "src/web/icons/apple-touch-icon.png"),
    ("icon-192.png", "src/web/icons/icon-192.png"),
    ("icon-512.png", "src/web/icons/icon-512.png"),
    (
        "icon-maskable-512.png",
        "src/web/icons/icon-maskable-512.png",
    ),
];

/// Hai gradient mà ban-do.svg ở trang chủ dùng lại.
const GRADIENT_BAN_DO: &str = concat!(
    r##"<linearGradient id="gv" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fbe7a6"/><stop offset=".5" stop-color="#e9c35a"/><stop offset="1" stop-color="#b98522"/></linearGradient>"##,
    r##"<linearGradient id="gv2" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f7dc8d"/><stop offset="1" stop-color="#a87618"/></linearGradient>"##,
);

/// Các PNG nằm trong file ICO: (cạnh, dữ liệu).
fn tach_ico(b: &[u8]) -> Result<Vec<(u8, &[u8])>> {
    ensure!(b.starts_with(&[0, 0, 1, 0]), "không phải file ICO");
    let so = b.get(4).copied().context("ICO cụt")?;
    (0..usize::from(so))
        .map(|i| {
            let muc = b.get(6 + 16 * i..22 + 16 * i).context("ICO cụt")?;
            let n = |o: usize| u32::from_le_bytes([muc[o], muc[o + 1], muc[o + 2], muc[o + 3]]);
            let (dai, tu) = (n(8) as usize, n(12) as usize);
            let png = tu
                .checked_add(dai)
                .and_then(|den| b.get(tu..den))
                .context("ICO trỏ ra ngoài file")?;
            ensure!(png.starts_with(b"\x89PNG"), "ICO không chứa PNG");
            Ok((muc[0], png))
        })
        .collect()
}

/// Logo 40 px ở thanh đầu trang, lấy từ favicon.svg và giữ nguyên nét. Chỉ gom đòn cân và hai đĩa vào các
/// lớp cm / cmb / cml / cmr để style.css lắc cán cân khi rê chuột.
fn dau_trang(favicon: &str) -> Result<String> {
    let than = favicon
        .split_once("<defs>")
        .and_then(|(_, sau)| sau.trim_end().strip_suffix("</svg>"))
        .context("favicon.svg không có <defs>")?;
    let (truoc, sau) = than
        .split_once(r#"<g transform="translate(64 64)">"#)
        .context("favicon.svg không có nhóm cán cân")?;
    let (can, vanh) = sau.split_once("</g>").context("nhóm cán cân không đóng")?;
    let net: Vec<&str> = can.split_inclusive("/>").collect();
    let [don, cot, de, dia_trai, day_trai, dia_phai, day_phai] = net[..] else {
        anyhow::bail!("cán cân có {} nét, cần 7: xem lại hàm này", net.len());
    };
    ensure!(
        dia_trai.contains("M-46") && dia_phai.contains("M12"),
        "thứ tự nét cán cân đã đổi: xem lại hàm này"
    );
    Ok(format!(
        concat!(
            r#"<svg class="logo" viewBox="0 0 128 128" width="40" height="40" fill="none" aria-hidden="true"><defs>"#,
            r#"{ban_do}{truoc}<g class="cm" transform="translate(64 64)">{cot}{de}<g class="cmb">{don}"#,
            r#"<g class="cml">{dia_trai}{day_trai}</g><g class="cmr">{dia_phai}{day_phai}</g></g></g>{vanh}</svg>"#
        ),
        ban_do = GRADIENT_BAN_DO,
        truoc = truoc,
        cot = cot,
        de = de,
        don = don,
        dia_trai = dia_trai,
        day_trai = day_trai,
        dia_phai = dia_phai,
        day_phai = day_phai,
        vanh = vanh,
    )
    // Id trong trang phải riêng.
    .replace("qlaw-f-", "qd-"))
}

/// Thay icon trong ảnh chia sẻ: xóa ô cũ bằng màu nền rồi đặt icon 300 px.
fn ghep_og(og: &mut RgbaImage, lon: &RgbaImage) {
    let nen = RgbaImage::from_pixel(312, 312, Rgba([0x7c, 0x0b, 0x13, 255]));
    imageops::replace(og, &nen, 90, 159);
    let icon = imageops::resize(lon, 300, 300, imageops::FilterType::Lanczos3);
    imageops::overlay(og, &icon, 96, 165);
}

/// Icon ở các cỡ 256, 64, 32, 16 trên nền tối và nền sáng.
fn xem_truoc(lon: &RgbaImage, c32: RgbaImage, c16: RgbaImage) -> RgbaImage {
    let co = |n| imageops::resize(lon, n, n, imageops::FilterType::Lanczos3);
    let hinh = [co(256), co(64), c32, c16];
    const LE: i64 = 24;
    let rong = LE + hinh.iter().map(|h| i64::from(h.width()) + LE).sum::<i64>();
    let cao = 256 + 2 * LE;
    let mut ra = RgbaImage::new(2 * rong as u32, cao as u32);
    for (i, nen) in [[0x17, 0x17, 0x1a, 255], [0xf4, 0xf1, 0xec, 255]]
        .into_iter()
        .enumerate()
    {
        let mut x = i as i64 * rong;
        let mang = RgbaImage::from_pixel(rong as u32, cao as u32, Rgba(nen));
        imageops::replace(&mut ra, &mang, x, 0);
        for h in &hinh {
            x += LE;
            imageops::overlay(&mut ra, h, x, (cao - i64::from(h.height())) / 2);
            x += i64::from(h.width());
        }
    }
    ra
}

/// `bo` là thư mục `logo/qlaw` của bản clone qhome-network.
pub fn chay(root: &Path, bo: &Path) -> Result<()> {
    let doc = |ten: &str| {
        let p = bo.join(ten);
        std::fs::read(&p).with_context(|| format!("đọc {}", p.display()))
    };
    let ghi = |tep: &str, b: &[u8]| -> Result<()> {
        std::fs::write(root.join(tep), b).with_context(|| format!("ghi {tep}"))?;
        println!("đã ghi {tep}");
        Ok(())
    };
    let anh = |b: &[u8]| -> Result<RgbaImage> { Ok(image::load_from_memory(b)?.into_rgba8()) };

    // Dựng xong hết rồi mới ghi, để bộ chung sai thì repo không bị đổi nửa chừng.
    let favicon = String::from_utf8(doc("favicon.svg")?).context("favicon.svg không phải UTF-8")?;
    let dau = dau_trang(&favicon)?;
    let ico = doc("favicon.ico")?;
    let nho = tach_ico(&ico)?;
    let co = |canh: u8| {
        nho.iter()
            .find(|(c, _)| *c == canh)
            .map(|(_, b)| *b)
            .with_context(|| format!("favicon.ico thiếu bản {canh} px"))
    };
    let lon = anh(&doc("icon-512.png")?)?;
    let chep = CHEP
        .iter()
        .map(|(ten, dich)| Ok((*dich, doc(ten)?)))
        .collect::<Result<Vec<_>>>()?;
    let p_og = root.join("src/web/og.png");
    let mut og = image::open(&p_og)
        .with_context(|| format!("đọc {}", p_og.display()))?
        .into_rgba8();
    ghep_og(&mut og, &lon);
    let xem = xem_truoc(&lon, anh(co(32)?)?, anh(co(16)?)?);

    for (dich, b) in &chep {
        ghi(dich, b)?;
    }
    for canh in [16, 32, 48] {
        ghi(&format!("src/web/icons/favicon-{canh}.png"), co(canh)?)?;
    }
    ghi("src/web/dau-trang.svg", dau.as_bytes())?;
    image::DynamicImage::from(og)
        .into_rgb8()
        .save_with_format(&p_og, ImageFormat::Png)?;
    xem.save_with_format(
        root.join("docs/anh/icon-qlaw-xem-truoc.png"),
        ImageFormat::Png,
    )?;
    println!("đã ghép src/web/og.png và docs/anh/icon-qlaw-xem-truoc.png");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAVICON: &str = include_str!("../../../src/web/icons/favicon.svg");

    /// Logo đầu trang và ba PNG nhỏ trong repo đúng là dựng từ bộ icon đang có.
    #[test]
    fn khop_file_trong_repo() {
        assert_eq!(
            dau_trang(FAVICON).unwrap(),
            include_str!("../../../src/web/dau-trang.svg")
        );
        let nho = tach_ico(include_bytes!("../../../src/web/icons/favicon.ico")).unwrap();
        let png: [(u8, &[u8]); 3] = [
            (16, include_bytes!("../../../src/web/icons/favicon-16.png")),
            (32, include_bytes!("../../../src/web/icons/favicon-32.png")),
            (48, include_bytes!("../../../src/web/icons/favicon-48.png")),
        ];
        assert_eq!(nho, png);
    }

    #[test]
    fn tu_choi_dau_vao_sai() {
        assert!(dau_trang("<svg/>").is_err());
        assert!(tach_ico(b"abc").is_err());
        assert!(tach_ico(&[0, 0, 1, 0, 1, 0]).is_err());
        let mut b = vec![0u8, 0, 1, 0, 1, 0];
        b.extend([255; 16]);
        assert!(tach_ico(&b).is_err());
    }
}
