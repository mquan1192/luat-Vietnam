//! Vẽ PNG và favicon.ico từ các file SVG do lệnh `logo` sinh, góc trong suốt (trừ bản nền tràn), kèm ảnh xem trước.

use anyhow::{Context, Result};
use image::{imageops, ImageFormat, Rgba, RgbaImage};
use resvg::{tiny_skia, usvg};
use std::path::Path;

/// (file nguồn, cạnh px, phóng quanh tâm, file đích)
const VIEC: [(&str, u32, f32, &str); 7] = [
    ("o-nho.svg", 16, 1.0, "favicon-16.png"),
    ("o-nho.svg", 32, 1.0, "favicon-32.png"),
    ("o-nho.svg", 48, 1.0, "favicon-48.png"),
    // iOS tự bo góc và tô đen chỗ trong suốt: dùng nền tràn, huy hiệu to hơn bản maskable.
    ("maskable.svg", 180, 1.2, "apple-touch-icon.png"),
    ("o.svg", 192, 1.0, "icon-192.png"),
    ("o.svg", 512, 1.0, "icon-512.png"),
    ("maskable.svg", 512, 1.0, "icon-maskable-512.png"),
];

fn ve(svg: &[u8], canh: u32, phong: f32) -> Result<Vec<u8>> {
    let cay = usvg::Tree::from_data(svg, &usvg::Options::default(), &usvg::Resolvers::default())?;
    let mut anh = tiny_skia::Pixmap::new(canh, canh).context("cạnh ảnh bằng 0")?;
    let ty_le = canh as f32 / cay.size().width() * phong;
    let le = canh as f32 * (1.0 - phong) / 2.0;
    resvg::render(
        &cay,
        tiny_skia::Transform::from_row(ty_le, 0.0, 0.0, ty_le, le, le),
        &mut anh.as_mut(),
    );
    Ok(anh.encode_png()?)
}

/// ICO chứa thẳng các PNG (Windows Vista trở lên, mọi trình duyệt hiện nay đều đọc được).
fn ico(pngs: &[(u8, &[u8])]) -> Vec<u8> {
    let mut dau: Vec<u8> = [0u16, 1, pngs.len() as u16]
        .iter()
        .flat_map(|x| x.to_le_bytes())
        .collect();
    let mut vi_tri = 6 + 16 * pngs.len();
    for (canh, b) in pngs {
        dau.extend([*canh, *canh, 0, 0]);
        // Số mặt phẳng màu, số bit màu.
        dau.extend([1u16, 32].iter().flat_map(|x| x.to_le_bytes()));
        dau.extend((b.len() as u32).to_le_bytes());
        dau.extend((vi_tri as u32).to_le_bytes());
        vi_tri += b.len();
    }
    pngs.iter().for_each(|(_, b)| dau.extend(*b));
    dau
}

/// Icon ở các cỡ 256, 64, 32, 16 trên nền tối và nền sáng.
fn xem_truoc(lon: &[u8], c32: &[u8], c16: &[u8]) -> Result<RgbaImage> {
    let doc = |b: &[u8]| -> Result<RgbaImage> { Ok(image::load_from_memory(b)?.into_rgba8()) };
    let lon = doc(lon)?;
    let co = |n| imageops::resize(&lon, n, n, imageops::FilterType::Lanczos3);
    let hinh = [co(256), co(64), doc(c32)?, doc(c16)?];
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
    Ok(ra)
}

pub fn chay(root: &Path) -> Result<()> {
    let icons = root.join("src/web/icons");
    let mut ra = Vec::new();
    for (nguon, canh, phong, dich) in VIEC {
        let p = root.join("cong-cu/kho/icon").join(nguon);
        let b = std::fs::read(&p).with_context(|| format!("đọc {}", p.display()))?;
        let png = ve(&b, canh, phong).with_context(|| format!("vẽ {nguon}"))?;
        std::fs::write(icons.join(dich), &png)?;
        println!("{dich} {canh}x{canh} {} B", png.len());
        ra.push(png);
    }
    std::fs::write(
        icons.join("favicon.ico"),
        ico(&[(16, &ra[0]), (32, &ra[1]), (48, &ra[2])]),
    )?;
    let xem = root.join("docs/anh/icon-qlaw-xem-truoc.png");
    xem_truoc(&ra[5], &ra[1], &ra[0])?.save_with_format(&xem, ImageFormat::Png)?;
    println!("favicon.ico 16/32/48, xem trước: {}", xem.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dau_file_ico() {
        let b = ico(&[(16, b"abc"), (32, b"de")]);
        assert_eq!(&b[..6], [0, 0, 1, 0, 2, 0]);
        assert_eq!(
            &b[6..22],
            [16, 16, 0, 0, 1, 0, 32, 0, 3, 0, 0, 0, 38, 0, 0, 0]
        );
        assert_eq!(&b[38..], b"abcde");
    }
}
