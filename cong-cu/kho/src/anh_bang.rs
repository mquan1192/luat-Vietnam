//! Cắt ảnh các trang có bảng kẻ khung trong bản scan, để hiện cạnh chữ OCR.
//!
//! Máy nhận dạng chữ đọc bảng scan hay sai số và vỡ cột, nên trang văn bản hiện ảnh trang gốc. Đọc
//! danh sách văn bản OCR trong data/van-ban, tải PDF từ nguồn (kiểm SHA-256), tìm trang có khung
//! bảng rồi ghi `data/anh-bang/<mã>/<file>-<trang>.webp` và `data/anh-bang.json`.

use crate::chung::{chay_lenh, doc_json, ghi_json, sha256_hex, so_nhan, song_song};
use anyhow::{anyhow, Context, Result};
use image::{imageops, GrayImage, Rgb, RgbImage};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// Cạnh dài của ảnh, đủ đọc cỡ chữ 9 trên trang A4.
const CANH: u32 = 1500;
/// Trang máy đoán sai chiều chữ (mẫu biểu gần như trống, hình vẽ), đã xem bằng mắt: (ảnh, có xoay).
const CHIEU: [(&str, bool); 6] = [
    ("congbao-22235/1-5", true),
    ("congbao-22235/1-7", true),
    ("congbao-22235/1-8", true),
    ("congbao-22235/1-19", true),
    ("congbao-22235/1-45", true),
    ("vanban-220541/0-41", false),
];

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Trang {
    file: usize,
    tep: String,
    trang: u32,
    rong: u32,
    cao: u32,
}

struct Pdf {
    ma: String,
    k: usize,
    url: String,
    sha256: String,
    tep: PathBuf,
}

/// PDF của các văn bản OCR còn hiệu lực.
fn van_ban(root: &Path, tam: &Path, chon: &[String]) -> Result<Vec<Pdf>> {
    const DAU: &str = "OCR (tesseract)";
    // data/van-ban còn file của bản trùng đã gộp; chỉ lấy văn bản có trong danh mục.
    let danh_muc: Value = doc_json(&root.join("data/catalog.json"))?;
    let mut ids: Vec<&str> = danh_muc["van_ban"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v["id"].as_str())
        .filter(|id| chon.is_empty() || chon.iter().any(|c| c == id))
        .collect();
    ids.sort_unstable();
    let mut ra = Vec::new();
    for id in ids {
        let p = root.join("data/van-ban").join(format!("{id}.json"));
        let s = std::fs::read_to_string(&p).with_context(|| format!("đọc {}", p.display()))?;
        if !s.contains(DAU) {
            continue;
        }
        let d: Value = serde_json::from_str(&s)?;
        if !d["ghi_chu"].as_str().unwrap_or("").contains(DAU) || d["tinh_trang"] == "het_hieu_luc" {
            continue;
        }
        for (k, f) in d["nguon"]["files"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            let chu = |khoa: &str| f[khoa].as_str().unwrap_or("").to_string();
            let url = chu("url");
            if url.to_lowercase().contains(".pdf") || chu("name").to_lowercase().ends_with(".pdf") {
                ra.push(Pdf {
                    ma: id.to_string(),
                    k,
                    url,
                    sha256: chu("sha256"),
                    tep: tam.join(format!("{id}-{k}.pdf")),
                });
            }
        }
    }
    Ok(ra)
}

/// Tải một PDF nếu chưa có; lỗi khi không tải được hoặc khác bản đã ghi trong kho.
fn tai(may: &reqwest::blocking::Client, v: &Pdf) -> Result<()> {
    if !v.tep.exists() {
        let b = may.get(&v.url).send()?.error_for_status()?.bytes()?;
        std::fs::write(&v.tep, &b)?;
    }
    if sha256_hex(&std::fs::read(&v.tep)?) != v.sha256 {
        return Err(anyhow!("khác SHA-256"));
    }
    Ok(())
}

fn so_trang(p: &Path) -> Result<u32> {
    let o = chay_lenh(Command::new("pdfinfo").arg(p))?;
    String::from_utf8_lossy(&o)
        .lines()
        .find_map(|l| l.strip_prefix("Pages:")?.trim().parse().ok())
        .with_context(|| format!("pdfinfo không cho số trang của {}", p.display()))
}

/// Ảnh hai màu, `true` là mực.
#[derive(Clone)]
struct Muc {
    rong: usize,
    cao: usize,
    o: Vec<bool>,
}

impl Muc {
    fn tu_ham(rong: usize, cao: usize, f: impl Fn(usize, usize) -> bool) -> Self {
        let o = (0..cao)
            .flat_map(|y| (0..rong).map(move |x| (x, y)))
            .map(|(x, y)| f(x, y))
            .collect();
        Self { rong, cao, o }
    }

    fn lay(&self, x: usize, y: usize) -> bool {
        self.o[y * self.rong + x]
    }

    fn cat(&self, x: std::ops::Range<usize>, y: std::ops::Range<usize>) -> Self {
        Self::tu_ham(x.len(), y.len(), |i, j| self.lay(x.start + i, y.start + j))
    }

    /// Đổi hàng thành cột.
    fn chuyen_vi(&self) -> Self {
        Self::tu_ham(self.cao, self.rong, |x, y| self.lay(y, x))
    }

    fn hang(&self) -> std::slice::ChunksExact<'_, bool> {
        self.o.chunks_exact(self.rong)
    }

    /// Các hàng có một đoạn tối gần như liền mạch dài ít nhất `dai`.
    fn doan_dai(&self, dai: usize) -> Vec<bool> {
        let can = 0.93 * dai as f64;
        self.hang()
            .map(|h| {
                let mut trong = h[..dai].iter().filter(|b| **b).count();
                let mut nhieu = trong;
                for x in dai..h.len() {
                    trong = trong + usize::from(h[x]) - usize::from(h[x - dai]);
                    nhieu = nhieu.max(trong);
                }
                nhieu as f64 >= can
            })
            .collect()
    }

    /// Số đoạn mực theo hàng khi coi khe trắng tới 4 điểm là liền: chữ chạy dọc theo hàng thì ít đoạn.
    fn so_doan(&self) -> usize {
        const KHE: usize = 4;
        self.hang()
            .map(|h| {
                // Bốn điểm bên phải một điểm mực cũng tính là mực.
                let day = |x: usize| h[x.saturating_sub(KHE)..=x].contains(&true);
                (1..h.len()).filter(|x| day(*x) && !day(x - 1)).count()
            })
            .sum()
    }
}

/// Số nhóm đường kẻ: hai hàng cách nhau quá 6 điểm là hai đường.
fn so_nhom(m: &[bool]) -> usize {
    let d: Vec<usize> = (0..m.len()).filter(|i| m[*i]).collect();
    usize::from(!d.is_empty()) + d.windows(2).filter(|w| w[1] - w[0] > 6).count()
}

/// Bảng in xoay (chữ chạy dọc trang): bỏ đường kẻ và dòng đầu trang rồi so số đoạn theo hai chiều.
fn nam_ngang(a: &Muc, ngang: &[bool], doc: &[bool]) -> bool {
    let gan = |m: &[bool], i: usize| m[i.saturating_sub(1)..(i + 2).min(m.len())].contains(&true);
    let b = Muc::tu_ham(a.rong, a.cao, |x, y| {
        a.lay(x, y) && !gan(ngang, y) && !gan(doc, x)
    });
    let (dau, cuoi) = (phan(a.cao, 0.09), phan(a.cao, 0.95));
    let b = b.cat(0..a.rong, dau..cuoi);
    (b.chuyen_vi().so_doan() as f64) < 0.9 * b.so_doan() as f64
}

fn phan(n: usize, ty_le: f64) -> usize {
    (n as f64 * ty_le) as usize
}

fn ve_trang(p: &Path, n: u32, co: [&str; 2]) -> Result<GrayImage> {
    let n = n.to_string();
    let o = chay_lenh(
        Command::new("pdftoppm")
            .args(co)
            .args(["-gray", "-f", &n, "-l", &n])
            .arg(p),
    )?;
    Ok(
        image::load_from_memory_with_format(&o, image::ImageFormat::Pnm)
            .with_context(|| format!("đọc ảnh trang {n} của {}", p.display()))?
            .into_luma8(),
    )
}

/// Trang có bảng kẻ khung không; có thì trang có in xoay không (theo máy đoán).
fn tim_bang(im: &GrayImage) -> Option<bool> {
    let (w, h) = (im.width() as usize, im.height() as usize);
    let goc = Muc::tu_ham(w, h, |x, y| im.get_pixel(x as u32, y as u32)[0] < 150);
    // Đường kẻ scan hơi nghiêng: tô đậm thêm một điểm sang phải và xuống dưới.
    let day = Muc::tu_ham(w, h, |x, y| {
        goc.lay(x, y) || goc.lay(x, (y + h - 1) % h) || goc.lay((x + w - 1) % w, y)
    });
    let (gx, gy) = (phan(w, 0.03)..phan(w, 0.97), phan(h, 0.03)..phan(h, 0.97));
    let (day, goc) = (day.cat(gx.clone(), gy.clone()), goc.cat(gx, gy));
    let ngang = day.doan_dai(phan(w, 0.35));
    let doc = day.chuyen_vi().doan_dai(phan(h, 0.08));
    if so_nhom(&ngang) < 3 || so_nhom(&doc) < 3 {
        return None;
    }
    Some(nam_ngang(&goc, &ngang, &doc))
}

/// Bốn mức xám, nền giấy về trắng: nét chữ vẫn mịn mà ảnh nhẹ bằng một nửa ảnh nén mất dữ liệu.
fn bon_muc(im: &GrayImage) -> RgbImage {
    RgbImage::from_fn(im.width(), im.height(), |x, y| {
        let v = match im.get_pixel(x, y)[0] {
            191.. => 255,
            136..=190 => 170,
            81..=135 => 85,
            _ => 0,
        };
        Rgb([v; 3])
    })
}

pub fn webp(im: &RgbImage, chinh: impl FnOnce(&mut webp::WebPConfig)) -> Result<Vec<u8>> {
    let mut c = webp::WebPConfig::new().map_err(|()| anyhow!("không khởi tạo được libwebp"))?;
    c.method = 6;
    chinh(&mut c);
    let m = webp::Encoder::from_rgb(im, im.width(), im.height())
        .encode_advanced(&c)
        .map_err(|e| anyhow!("nén webp lỗi: {e:?}"))?;
    Ok(m.to_vec())
}

fn mot_trang(root: &Path, v: &Pdf, n: u32) -> Result<Option<Trang>> {
    let Some(doan) = tim_bang(&ve_trang(&v.tep, n, ["-r", "90"])?) else {
        return Ok(None);
    };
    let ten = format!("{}-{n}", v.k);
    let khoa = format!("{}/{ten}", v.ma);
    let xoay = CHIEU
        .iter()
        .find(|(k, _)| *k == khoa)
        .map_or(doan, |(_, x)| *x);
    let mut im = ve_trang(&v.tep, n, ["-scale-to", &CANH.to_string()])?;
    if xoay {
        im = imageops::rotate90(&im);
    }
    let thu_muc = root.join("data/anh-bang").join(&v.ma);
    std::fs::create_dir_all(&thu_muc)?;
    let tep = format!("{ten}.webp");
    let nen = webp(&bon_muc(&im), |c| {
        c.lossless = 1;
        c.quality = 80.0;
    })?;
    std::fs::write(thu_muc.join(&tep), nen)?;
    Ok(Some(Trang {
        file: v.k,
        tep,
        trang: n,
        rong: im.width(),
        cao: im.height(),
    }))
}

pub fn chay(root: &Path, tam: &Path, ma: &[String]) -> Result<()> {
    std::fs::create_dir_all(tam)?;
    let viec = van_ban(root, tam, ma)?;
    let may = reqwest::blocking::Client::builder()
        .user_agent("luat-kb-crawler/0.1")
        .https_only(true)
        .timeout(Duration::from_secs(180))
        .build()?;
    let tai_xong = song_song(&viec, 6, |v| tai(&may, v));
    let mut trang = Vec::new();
    for (v, r) in viec.iter().zip(tai_xong) {
        match r {
            Ok(()) => trang.extend((1..=so_trang(&v.tep)?).map(|n| (v, n))),
            Err(e) => eprintln!("BỎ QUA {} file {}: {e:#}", v.ma, v.k),
        }
    }
    let f = root.join("data/anh-bang.json");
    let mut ket: BTreeMap<String, Vec<Trang>> = if !ma.is_empty() && f.exists() {
        doc_json(&f)?
    } else {
        BTreeMap::new()
    };
    let bo: HashSet<&String> = ma.iter().collect();
    ket.retain(|k, _| !bo.contains(k));
    let kq = song_song(&trang, so_nhan(), |(v, n)| mot_trang(root, v, *n));
    for ((v, _), r) in trang.iter().zip(kq) {
        if let Some(t) = r? {
            ket.entry(v.ma.clone()).or_default().push(t);
        }
    }
    ghi_json(&f, &ket, 1)?;
    println!(
        "{} văn bản, {} trang có bảng",
        ket.len(),
        ket.values().map(Vec::len).sum::<usize>()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Luma;

    /// Khung 4 đường ngang, 4 đường dọc, trong mỗi ô có dòng chữ giả (đoạn mực ngắn cách nhau 6 điểm).
    fn trang(xoay: bool, khung: bool) -> GrayImage {
        let mut im = GrayImage::from_pixel(600, 800, Luma([255]));
        for y in 100..700u32 {
            for x in 60..540u32 {
                let ke = khung && ((y - 100) % 199 < 2 || (x - 60) % 159 < 2);
                let (doc, ngang) = if xoay { (x, y) } else { (y, x) };
                let chu = doc % 14 < 6 && ngang % 90 < 60 && ngang % 12 < 7;
                if ke || chu {
                    im.put_pixel(x, y, Luma([0]));
                }
            }
        }
        im
    }

    #[test]
    fn nhan_khung_bang() {
        assert_eq!(tim_bang(&trang(false, false)), None);
        assert!(tim_bang(&trang(false, true)).is_some());
    }

    #[test]
    fn dem_doan_va_nhom() {
        let m = Muc::tu_ham(20, 1, |x, _| matches!(x, 2 | 6 | 15));
        // 2 và 6 cách nhau 3 khe trắng nên là một đoạn.
        assert_eq!(m.so_doan(), 2);
        let h = |v: &[usize]| (0..30).map(|i| v.contains(&i)).collect::<Vec<_>>();
        assert_eq!(so_nhom(&h(&[])), 0);
        assert_eq!(so_nhom(&h(&[1, 2, 8, 15])), 2);
    }

    #[test]
    fn bon_muc_xam() {
        let im = GrayImage::from_raw(4, 1, vec![80, 81, 136, 191]).unwrap();
        let r: Vec<u8> = bon_muc(&im).pixels().map(|p| p[0]).collect();
        assert_eq!(r, [0, 85, 170, 255]);
    }
}
