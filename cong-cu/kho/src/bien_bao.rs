//! Tách biển báo và vạch kẻ đường từ bản Word của QCVN 41:2024/BGTVT (Thông tư 51/2024/TT-BGTVT).
//!
//! Công báo đăng quy chuẩn thành 5 phần, mỗi phần một file .doc. Hình màu và chữ nằm đúng thứ tự trong
//! file Word, nên mỗi hình được ghép với mã biển ghi ngay dưới nó. Bản PDF chỉ có hình đen trắng. Ghi
//! `data/giao-thong/bien-bao.json` và `data/giao-thong/hinh/*.webp`; chỗ nào không ghép được hình với mã
//! thì báo lỗi và không ghi gì.

use crate::anh_bang::webp;
use crate::chung::{chay_lenh, doc_json, ghi_json, sha256_hex, soffice, song_song};
use anyhow::{bail, ensure, Context, Result};
use image::{imageops, Rgb, RgbImage};
use indexmap::IndexMap;
use regex::Regex;
use roxmltree::{Document, Node};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;

/// Đánh dấu chỗ có hình trong chữ: ANH, số thứ tự, ANH.
const ANH: char = '\u{1}';

/// Chữ quy chuẩn in nhầm, đối chiếu với phần lời của chính mục đó.
const SUA_CHU: [(&str, &str); 7] = [
    ("Biển số R.413p", "Biển số R.412p"),
    ("Biển số I.453c", "Biển số IE.453c"),
    ("Biển số 219", "Biển số W.219"),
    ("Biển sốR.302", "Biển số R.302"),
    ("E.42 F Biển số", "E.42 Biển số"),
    ("Biến số I.449", "Biển số I.449"),
    // Phân số trong Word mất dấu gạch khi lấy chữ; bản PDF in V²W trên 155.
    ("V²W155", "L = V²W / 155"),
];
/// Mã biển, vd. P.123a, IE.453c, S.H,3.
const MA: &str = r"(?:DP|IE|S\.H|S\.G|R\.E|[PWRIS])[.,]? ?\d+(?:\.\d+)?[a-zđ]?";

/// Biểu thức chính quy có `{MA}` thay bằng mẫu mã biển.
macro_rules! re {
    ($ten:ident, $mau:expr) => {
        static $ten: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(&$mau.replace("{MA}", MA)).unwrap());
    };
}
re!(TRANG, r"\s+");
re!(MA_BO, r"({MA})(?:\s*\(([a-zđ](?:\s*,\s*[a-zđ])*)\))?");
re!(
    CHU_THICH,
    r"^(?:(?:[a-zđ]\)\s*)?(?:Hình [A-Z]\.\d+[a-z]? - )?Biển số {MA}|[\s.;,])*$"
);
re!(
    TEN_NGOAC,
    r#"({MA}(?:\s*\([a-zđ, ]+\))?(?:\s+và\s+{MA})*)\s*[.:]?\s*(?:báo hiệu đoạn )?["“”]\s*([^"“”]+?)\s*["“”]"#
);
re!(TA, r#"^- Biển số ({MA})\s*:? ([^"“”:]{4,120}?)[;.]$"#);
re!(PHU_LUC, r"^Phụ lục [B-Z]$");
re!(NHOM_VACH, r"^(G[34]|G\d\.\d)\. ");
re!(
    HET_MUC,
    r"^(?:CHƯƠNG \d|Điều 48\.|G\d?\.?\d|g\. Màu sắc|\d\.\d+\.? |G[1-9]\.)"
);
re!(G3, r"^G3\.");
re!(CAO_TOC_CON, r"^47\.\d+\.\d");
re!(MOC_BIEN, r"^([B-F]\.\d+[a-z]?)\.? +(.+)");
re!(MOC_CAO_TOC, r"^(47\.\d+)\. +(.+)");
re!(
    MOC_VACH,
    r"^(?:[a-zđ]\. )?Vạch (?:số )?(\d\.\d+)\.? ?: *(.+)"
);
re!(
    MOC_NHOM_VACH,
    r"^([b-g])\. ((?:Sử dụng|Bố trí|Minh họa|Một số loại) .+)"
);
re!(MOC_G29, r"^(G2\.9)\. (.+)");
re!(HINH_TRONG_DONG, "\u{1}(\\d+)\u{1}");
re!(DONG_HINH, r"^Hình [A-Z0-9]");
re!(
    DONG_HAI,
    r"^(?:và “.+”|có tốc độ xe chạy (?:thấp|cao)|cùng chiều)$"
);
re!(
    BO_QUA,
    r"^(?:Hình [A-Z]\.\d+[a-z]? - Biển số|Đơn vị|Chú dẫn|Biển có |Bảng |có tốc độ khác|kết thúc đường cao tốc$|\(?[Vv]í dụ: Biển)"
);
re!(MA_CAO_TOC, r"^(?:[a-d]\) )?(?:Biển|Hướng)");

/// Khung cắt của hình trong Word (trái, trên, phải, dưới), phần trăm nghìn.
type Khung = [i32; 4];

/// Một phần Công báo: các dòng chữ và hình của file Word.
#[derive(Default)]
struct Phan {
    /// (tên file trong docx, khung cắt)
    hinh: Vec<(String, Khung)>,
    /// (chữ, nằm trong bảng)
    dong: Vec<(String, bool)>,
    /// Nội dung các file hình có dùng.
    tep: HashMap<String, Vec<u8>>,
}

/// Bộ đọc XML của một file docx.
struct DocWord {
    /// Id quan hệ -> file trong docx.
    rel: HashMap<String, String>,
    phan: Phan,
}

/// Thuộc tính có tiền tố, vd. r:embed, w:val.
fn thuoc_tinh<'a>(e: Node<'a, '_>, ten: &str) -> Option<&'a str> {
    e.attributes()
        .find(|a| a.name() == ten && a.namespace().is_some())
        .map(|a| a.value())
}

fn con<'a, 'b>(e: Node<'a, 'b>, ten: &str) -> Option<Node<'a, 'b>> {
    e.children().find(|c| c.tag_name().name() == ten)
}

impl DocWord {
    fn di(&mut self, e: Node, ra: &mut Vec<String>) -> Result<()> {
        match e.tag_name().name() {
            "Fallback" => return Ok(()),
            "r" if con(e, "rPr")
                .and_then(|x| con(x, "vertAlign"))
                .and_then(|v| thuoc_tinh(v, "val"))
                == Some("superscript") =>
            {
                let mut mu = Vec::new();
                for c in e.children().filter(Node::is_element) {
                    self.di(c, &mut mu)?;
                }
                ra.extend(mu.into_iter().map(|x| match x.trim() {
                    "o" => "°".into(),
                    "2" => "²".into(),
                    "3" => "³".into(),
                    _ => x,
                }));
                return Ok(());
            }
            "t" => ra.push(e.text().unwrap_or("").into()),
            "sym" => {
                let ma = thuoc_tinh(e, "char").unwrap_or("").to_lowercase();
                let chu = match ma.get(ma.len().saturating_sub(2)..).unwrap_or("") {
                    "a3" => "≤",
                    "b3" => "≥",
                    "3e" => ">",
                    "c6" => "Ø",
                    k => bail!("chưa biết ký tự Symbol {k}"),
                };
                ra.push(chu.into());
            }
            "br" | "tab" => ra.push(" ".into()),
            "blipFill" => {
                if let Some(id) = con(e, "blip").and_then(|b| thuoc_tinh(b, "embed")) {
                    let cat = con(e, "srcRect");
                    let khung = ["l", "t", "r", "b"]
                        .map(|k| cat.and_then(|c| c.attribute(k)?.parse().ok()).unwrap_or(0));
                    self.them(id, khung, ra)?;
                }
                return Ok(());
            }
            "imagedata" => {
                if let Some(id) = thuoc_tinh(e, "id") {
                    self.them(id, [0; 4], ra)?;
                }
            }
            _ => {}
        }
        for c in e.children().filter(Node::is_element) {
            self.di(c, ra)?;
        }
        Ok(())
    }

    fn them(&mut self, id: &str, khung: Khung, ra: &mut Vec<String>) -> Result<()> {
        let ten = self
            .rel
            .get(id)
            .with_context(|| format!("file Word thiếu quan hệ {id}"))?;
        ra.push(format!("{ANH}{}{ANH}", self.phan.hinh.len()));
        self.phan.hinh.push((ten.clone(), khung));
        Ok(())
    }

    fn khoi(&mut self, e: Node, bang: bool) -> Result<()> {
        for c in e.children().filter(Node::is_element) {
            if c.tag_name().name() != "p" {
                self.khoi(c, bang || c.tag_name().name() == "tbl")?;
                continue;
            }
            let mut o = Vec::new();
            self.di(c, &mut o)?;
            let s: String = o.concat().nfc().collect();
            let mut s = TRANG.replace_all(&s, " ").trim().to_string();
            for (a, b) in SUA_CHU {
                s = s.replace(a, b);
            }
            if !s.is_empty() {
                self.phan.dong.push((s, bang));
            }
        }
        Ok(())
    }
}

fn doc_docx(p: &Path) -> Result<Phan> {
    let mut z = zip::ZipArchive::new(File::open(p)?)?;
    let mut lay = |ten: &str| -> Result<Vec<u8>> {
        let mut b = Vec::new();
        z.by_name(ten)
            .with_context(|| format!("{} thiếu {ten}", p.display()))?
            .read_to_end(&mut b)?;
        Ok(b)
    };
    let rel = String::from_utf8(lay("word/_rels/document.xml.rels")?)?;
    let than = String::from_utf8(lay("word/document.xml")?)?;
    let mut d = DocWord {
        rel: Document::parse(&rel)?
            .root_element()
            .children()
            .filter_map(|x| Some((x.attribute("Id")?.into(), x.attribute("Target")?.into())))
            .collect(),
        phan: Phan::default(),
    };
    let cay = Document::parse(&than)?;
    let body = con(cay.root_element(), "body").context("file Word không có phần thân")?;
    d.khoi(body, false)?;
    let mut phan = d.phan;
    for (ten, _) in &phan.hinh {
        if !phan.tep.contains_key(ten) {
            phan.tep.insert(ten.clone(), lay(&format!("word/{ten}"))?);
        }
    }
    Ok(phan)
}

fn doc_doc(f: &Path, tam: &Path) -> Result<Phan> {
    let ten = f.file_stem().unwrap_or_default();
    let ra = tam.join(ten);
    let ho_so = tam.join(format!("lo-{}", ten.to_string_lossy()));
    soffice(&ho_so, "docx", &ra, &[f.to_path_buf()])?;
    doc_docx(&ra.join(ten).with_extension("docx"))
        .with_context(|| format!("đọc bản docx của {}", f.display()))
}

/// Mọi mã biển trong câu, mở cả dạng rút gọn "W.201 (a,b)".
fn cac_ma(s: &str) -> Vec<String> {
    let mut ra: Vec<String> = Vec::new();
    for m in MA_BO.captures_iter(s) {
        let goc = TRANG.replace_all(&m[1], "").into_owned();
        let ds = match m.get(2) {
            Some(bo) if goc.ends_with(|c: char| c.is_ascii_digit()) => bo
                .as_str()
                .split(',')
                .map(|x| format!("{goc}{}", x.trim()))
                .collect(),
            _ => vec![goc],
        };
        for x in ds {
            if !ra.contains(&x) {
                ra.push(x);
            }
        }
    }
    ra
}

/// Dòng chỉ gồm mã các hình ngay trên: "a) Biển số P.123a b) Biển số P.123b".
fn la_chu_thich(s: &str) -> bool {
    CHU_THICH.is_match(s)
}

fn hoa_dau(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|d| d.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// Mã -> tên trong ngoặc kép đứng ngay sau mã. Tên ghi cho đúng một mã được ưu tiên hơn tên cả bộ.
fn ten_bien<'a>(ds: impl IntoIterator<Item = &'a String>) -> IndexMap<String, String> {
    let (mut ten, mut bo) = (IndexMap::new(), IndexMap::new());
    for s in ds {
        for m in TEN_NGOAC.captures_iter(s) {
            let xs = cac_ma(&m[1]);
            let vao = if xs.len() == 1 { &mut ten } else { &mut bo };
            for x in xs {
                vao.entry(x).or_insert_with(|| hoa_dau(&m[2]));
            }
        }
    }
    bo.extend(ten);
    bo
}

/// Mã -> lời tả riêng ở dòng "- Biển số R.301a: các xe chỉ được đi thẳng;".
fn ta_bien(ds: &[String]) -> IndexMap<String, String> {
    ds.iter()
        .filter_map(|s| TA.captures(s))
        .filter(|m| !m[2].starts_with("hoặc"))
        .map(|m| (TRANG.replace_all(&m[1], "").into(), hoa_dau(&m[2])))
        .collect()
}

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Loai {
    Bien,
    CaoToc,
    Vach,
}

/// Hình trong file Word: (phần, số thứ tự).
type ViTri = (usize, usize);

struct HinhGoc {
    anh: ViTri,
    ma: Vec<String>,
    chu: String,
}

struct MucGoc {
    so: String,
    loai: Loai,
    can: String,
    tieu_de: String,
    noi: Vec<String>,
    hinh: Vec<HinhGoc>,
    bang: bool,
}

impl MucGoc {
    /// Ghép các hình đang chờ với các mã vừa đọc.
    fn gan(&mut self, cho: &mut Vec<ViTri>, ma: &[String], chu: &str) -> Result<()> {
        let n = cho.len();
        if n == 0 {
            return Ok(());
        }
        let theo_hinh = |i: usize| -> Vec<String> {
            if ma.len() == n {
                vec![ma[i].clone()]
            } else if n == 1 || ma.len() <= 1 {
                ma.to_vec()
            } else {
                vec![ma[i / (n / ma.len())].clone()]
            }
        };
        ensure!(
            n == 1 || ma.len() <= 1 || n.is_multiple_of(ma.len()),
            "{}: {n} hình nhưng {} mã ({chu})",
            self.so,
            ma.len()
        );
        self.hinh
            .extend(cho.drain(..).enumerate().map(|(i, anh)| HinhGoc {
                anh,
                ma: theo_hinh(i),
                chu: chu.into(),
            }));
        Ok(())
    }
}

/// Dòng mở một mục mới: (số, loại, tiêu đề). `g` là nhóm vạch đang đọc.
fn mo_muc(s: &str, g: &str) -> Option<(String, Loai, String)> {
    if let Some(m) = MOC_BIEN.captures(s) {
        return Some((m[1].into(), Loai::Bien, m[2].into()));
    }
    if let Some(m) = MOC_CAO_TOC.captures(s).filter(|_| !CAO_TOC_CON.is_match(s)) {
        return Some((m[1].into(), Loai::CaoToc, m[2].into()));
    }
    if g.is_empty() {
        return None;
    }
    let (so, m) = if let Some(m) = MOC_VACH.captures(s) {
        (format!("Vạch {}", &m[1]), m)
    } else if let Some(m) = MOC_NHOM_VACH.captures(s) {
        (format!("{g}{}", &m[1]), m)
    } else {
        let m = MOC_G29.captures(s)?;
        (m[1].to_string(), m)
    };
    Some((so, Loai::Vach, m[2].into()))
}

fn tach(phan: &[Phan]) -> Result<Vec<MucGoc>> {
    let mut muc: Vec<MucGoc> = Vec::new();
    // Có mục đang đọc (mục cuối của `muc`).
    let mut dang_doc = false;
    let mut cho: Vec<ViTri> = Vec::new();
    let (mut bo, mut ngat, mut g) = (true, false, String::new());
    let dong = phan
        .iter()
        .enumerate()
        .flat_map(|(p, x)| x.dong.iter().map(move |(s, bang)| (p, s.as_str(), *bang)));
    for (p, s, bang) in dong {
        // Chân và đầu mỗi số Công báo chen giữa hai phần.
        ngat |= s.starts_with("(Xem tiếp Công báo");
        if ngat {
            ngat = !s.starts_with("(Tiếp theo Công báo");
            continue;
        }
        let dieu_47 = s.starts_with("Điều 47.");
        let het = if PHU_LUC.is_match(s) || dieu_47 {
            bo = !dieu_47 && !s.ends_with(['B', 'C', 'D', 'E', 'F', 'G']);
            true
        } else {
            if let Some(m) = NHOM_VACH.captures(s) {
                g = m[1].into();
            }
            g != "G2.9" && HET_MUC.is_match(s) || G3.is_match(s)
        };
        if het {
            if let Some(m) = muc.last_mut() {
                m.gan(&mut cho, &[], "")?;
            }
            dang_doc = false;
            continue;
        }
        if bo {
            continue;
        }
        if let Some((so, loai, td)) = (!bang).then(|| mo_muc(s, &g)).flatten() {
            if let Some(m) = muc.last_mut() {
                m.gan(&mut cho, &[], "")?;
            }
            muc.push(MucGoc {
                can: if loai == Loai::Vach {
                    g.clone()
                } else {
                    so.clone()
                },
                so,
                loai,
                tieu_de: hoa_dau(td.trim_end_matches('.')),
                noi: vec![],
                hinh: vec![],
                bang: false,
            });
            dang_doc = true;
            continue;
        }
        let Some(cur) = muc.last_mut().filter(|_| dang_doc) else {
            continue;
        };
        let ds: Vec<ViTri> = HINH_TRONG_DONG
            .captures_iter(s)
            .filter_map(|m| Some((p, m[1].parse().ok()?)))
            .collect();
        if !ds.is_empty() {
            if cur.loai == Loai::Vach {
                cur.gan(&mut cho, &[], "")?;
            }
            cho.extend(ds);
            continue;
        }
        doc_dong(cur, &mut cho, s.trim_matches([' ', '.']), bang)?;
    }
    if let Some(m) = muc.last_mut() {
        m.gan(&mut cho, &[], "")?;
    }
    Ok(muc)
}

/// Dòng chữ không có hình, không mở mục mới: chú thích hình, hoặc lời của mục.
fn doc_dong(cur: &mut MucGoc, cho: &mut Vec<ViTri>, chu: &str, bang: bool) -> Result<()> {
    let chu_thich = la_chu_thich(chu);
    if bang && !chu_thich {
        cur.bang = true;
    } else if DONG_HINH.is_match(chu) && !chu_thich {
        for h in cur.hinh.iter_mut().filter(|h| h.chu.is_empty()) {
            h.chu = chu.into();
        }
        let ma = if cur.loai == Loai::Vach {
            vec![]
        } else {
            cac_ma(chu)
        };
        cur.gan(cho, &ma, chu)?;
    } else if !cho.is_empty() && chu_thich {
        cur.gan(cho, &cac_ma(chu), "")?;
    } else if DONG_HAI.is_match(chu) && !cur.hinh.is_empty() {
        // Dòng thứ hai của chú thích hình.
        let cu = cur.hinh[cur.hinh.len() - 1].chu.clone();
        for h in cur.hinh.iter_mut().filter(|h| h.chu == cu) {
            h.chu = format!("{cu} {chu}");
        }
    } else if BO_QUA.is_match(chu) {
    } else if cur.loai == Loai::CaoToc && MA_CAO_TOC.is_match(chu) && !cho.is_empty() {
        let ma = cac_ma(chu);
        if ma.len() == cho.len() || ma.len() == 1 {
            cur.gan(cho, &ma, "")?;
        }
    } else if !chu.is_empty() {
        let cham = if chu.ends_with(['.', ';', ':', '!']) {
            ""
        } else {
            "."
        };
        cur.noi.push(format!("{chu}{cham}"));
    }
    Ok(())
}

/// Độ khác nền trắng của một điểm, 0 đến 255.
fn dam(p: &Rgb<u8>) -> u32 {
    let [r, g, b] = p.0.map(|v| u32::from(255 - v));
    (r * 19595 + g * 38470 + b * 7471 + 0x8000) >> 16
}

fn cat(im: &RgbImage, x0: u32, y0: u32, x1: u32, y1: u32) -> RgbImage {
    imageops::crop_imm(im, x0, y0, x1.saturating_sub(x0), y1.saturating_sub(y0)).to_image()
}

/// Bỏ lề trắng quanh hình.
fn cat_vien(im: &RgbImage) -> RgbImage {
    let mut khung: Option<[u32; 4]> = None;
    for (x, y, _) in im.enumerate_pixels().filter(|(_, _, p)| dam(p) > 24) {
        let k = khung.get_or_insert([x, y, x + 1, y + 1]);
        *k = [k[0].min(x), k[1].min(y), k[2].max(x + 1), k[3].max(y + 1)];
    }
    khung.map_or_else(|| im.clone(), |[a, b, c, d]| cat(im, a, b, c, d))
}

/// Cắt một dải gồm n biển đứng cạnh nhau tại n - 1 khoảng trắng rộng nhất.
fn tach_dai(im: &RgbImage, n: usize) -> Option<Vec<RgbImage>> {
    let (w, h) = im.dimensions();
    let mut khe: Vec<(u32, u32)> = Vec::new();
    for x in (0..w).filter(|x| (0..h).all(|y| dam(im.get_pixel(*x, y)) <= 40)) {
        match khe.last_mut() {
            Some(k) if k.1 == x => k.1 += 1,
            _ => khe.push((x, x + 1)),
        }
    }
    khe.sort_by_key(|(a, b)| std::cmp::Reverse((b - a, *a)));
    khe.truncate(n - 1);
    khe.sort_unstable();
    if khe.len() != n - 1 {
        return None;
    }
    let mut moc = vec![0];
    moc.extend(khe.iter().map(|(a, b)| (a + b) / 2));
    moc.push(w);
    Some(
        moc.windows(2)
            .map(|m| cat_vien(&cat(im, m[0], 0, m[1], h)))
            .collect(),
    )
}

/// Cỡ ảnh thu vào ô vuông cạnh `toi`, giữ tỉ lệ sát nhất.
fn co_thu(w: u32, h: u32, toi: u32) -> (u32, u32) {
    if w <= toi && h <= toi {
        return (w, h);
    }
    let ty_le = f64::from(w) / f64::from(h);
    let t = f64::from(toi);
    let gan = |x: f64, lech: &dyn Fn(f64) -> f64| -> u32 {
        let (a, b) = (x.floor(), x.ceil());
        (if lech(b) < lech(a) { b } else { a }).max(1.0) as u32
    };
    if ty_le <= 1.0 {
        (gan(t * ty_le, &|n| (ty_le - n / t).abs()), toi)
    } else {
        let lech = |n: f64| if n == 0.0 { 0.0 } else { (ty_le - t / n).abs() };
        (toi, gan(t / ty_le, &lech))
    }
}

fn la_vec_to(ten: &str) -> bool {
    ten.ends_with("wmf") || ten.ends_with("emf")
}

/// WMF -> PDF -> PNG 200 dpi. Trả ảnh theo băm nội dung.
fn doi_wmf(phan: &[Phan], tam: &Path) -> Result<HashMap<String, RgbImage>> {
    let mut tep: BTreeMap<String, PathBuf> = BTreeMap::new();
    for (ten, d) in phan.iter().flat_map(|p| &p.tep) {
        if la_vec_to(ten) {
            let bam = sha256_hex(d);
            let f = tam.join(&bam).with_extension(&ten[ten.len() - 3..]);
            std::fs::write(&f, d)?;
            tep.insert(bam, f);
        }
    }
    if tep.is_empty() {
        return Ok(HashMap::new());
    }
    let ds: Vec<PathBuf> = tep.values().cloned().collect();
    soffice(&tam.join("lo-wmf"), "pdf", tam, &ds)?;
    let bams: Vec<String> = tep.into_keys().collect();
    song_song(&bams, crate::chung::so_nhan(), |bam| {
        let goc = tam.join(bam);
        chay_lenh(
            Command::new("pdftoppm")
                .args(["-r", "200", "-png", "-singlefile"])
                .arg(goc.with_extension("pdf"))
                .arg(&goc),
        )?;
        let im = image::open(goc.with_extension("png"))?.into_rgb8();
        Ok((bam.clone(), im))
    })
    .into_iter()
    .collect()
}

fn lay_hinh(phan: &[Phan], (p, i): ViTri, wmf: &HashMap<String, RgbImage>) -> Result<RgbImage> {
    let (ten, khung) = &phan[p].hinh[i];
    let d = &phan[p].tep[ten];
    if la_vec_to(ten) {
        let im = wmf
            .get(&sha256_hex(d))
            .with_context(|| format!("chưa đổi được {ten}"))?;
        return Ok(cat_vien(im));
    }
    let im = image::load_from_memory(d)
        .with_context(|| format!("đọc hình {ten}"))?
        .into_rgba8();
    let (w, h) = im.dimensions();
    // Trải lên nền trắng.
    let im = RgbImage::from_fn(w, h, |x, y| {
        let [r, g, b, a] = im.get_pixel(x, y).0.map(u32::from);
        Rgb([r, g, b].map(|v| ((v * a + 255 * (255 - a) + 127) / 255) as u8))
    });
    let [l, t, r, b] = khung.map(|x| f64::from(x.max(0)) / 100_000.0);
    let (w, h) = (f64::from(w), f64::from(h));
    Ok(cat_vien(&cat(
        &im,
        (w * l) as u32,
        (h * t) as u32,
        (w * (1.0 - r)) as u32,
        (h * (1.0 - b)) as u32,
    )))
}

#[derive(Serialize)]
struct Hinh {
    ma: String,
    chu: String,
    file: String,
    rong: u32,
    cao: u32,
}

#[derive(Serialize)]
struct Muc {
    so: String,
    loai: Loai,
    can: String,
    tieu_de: String,
    noi: Vec<String>,
    hinh: Vec<Hinh>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    bang: bool,
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    ten: IndexMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ghi_chu: Option<&'static str>,
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    ta: IndexMap<String, String>,
}

#[derive(Serialize)]
struct QuyChuan<'a> {
    quy_chuan: &'static str,
    id: &'static str,
    so_ky_hieu: &'a Value,
    url: &'a Value,
    sha256: &'a [&'a str],
    muc: Vec<Muc>,
}

/// Bộ ảnh webp sẽ ghi, đặt tên theo mã biển.
#[derive(Default)]
struct BoAnh {
    dem: HashMap<String, usize>,
    tep: Vec<(String, Vec<u8>)>,
}

impl BoAnh {
    fn them(&mut self, goc: &str, im: &RgbImage, toi: u32) -> Result<(String, u32, u32)> {
        let (w, h) = co_thu(im.width(), im.height(), toi);
        let im = if (w, h) == im.dimensions() {
            im.clone()
        } else {
            imageops::resize(im, w, h, imageops::FilterType::Lanczos3)
        };
        let goc = goc.replace([',', '.'], "-");
        let k = self.dem.entry(goc.clone()).or_default();
        *k += 1;
        let ten = if *k == 1 {
            format!("{goc}.webp")
        } else {
            format!("{goc}_{k}.webp")
        };
        self.tep
            .push((ten.clone(), webp(&im, |c| c.quality = 84.0)?));
        Ok((ten, w, h))
    }
}

fn lam_muc(
    m: MucGoc,
    phan: &[Phan],
    wmf: &HashMap<String, RgbImage>,
    bo: &mut BoAnh,
) -> Result<Muc> {
    let mut ten = ten_bien(std::iter::once(&m.tieu_de).chain(&m.noi));
    let ten_chung = ten_bien([&m.tieu_de]).into_values().next();
    let mut ghi_chu = None;
    if m.so == "D.15" {
        // Lời của mục ghi R.413i đến R.413p, tiêu đề và hình ghi R.412i đến R.412p.
        for x in 'i'..='p' {
            let t = ten
                .get(&format!("R.413{x}"))
                .cloned()
                .with_context(|| format!("D.15 thiếu tên biển R.413{x}"))?;
            ten.insert(format!("R.412{x}"), t);
        }
        ghi_chu = Some("Công báo in mã không thống nhất: tiêu đề và hình ghi R.412i đến R.412p, phần lời ghi R.413i đến R.413p.");
    }
    let toi = if m.loai == Loai::Vach { 900 } else { 420 };
    let mut hinh = Vec::new();
    for h in m.hinh {
        let im = lay_hinh(phan, h.anh, wmf)?;
        let manh = if h.ma.len() > 1 {
            tach_dai(&im, h.ma.len())
                .with_context(|| format!("{}: không cắt được dải hình {:?}", m.so, h.ma))?
        } else {
            vec![im]
        };
        for (i, im) in manh.iter().enumerate() {
            let ma = h.ma.get(i).cloned().unwrap_or_default();
            let goc = if ma.is_empty() {
                m.so.replace("Vạch ", "vach-")
            } else {
                ma.clone()
            };
            let (file, rong, cao) = bo.them(&goc, im, toi)?;
            // Biển trong bộ (a, b, c) không có tên riêng thì dùng tên chung của bộ.
            if m.loai == Loai::Bien && !ma.is_empty() && !ten.contains_key(&ma) {
                let bo = ma.trim_end_matches(|c| matches!(c, 'a'..='t' | 'đ'));
                if let Some(t) = ten.get(bo).or(ten_chung.as_ref()).cloned() {
                    ten.insert(ma.clone(), t);
                }
            }
            hinh.push(Hinh {
                ma,
                chu: h.chu.clone(),
                file,
                rong,
                cao,
            });
        }
    }
    let co_hinh: HashSet<&str> = hinh.iter().map(|h| h.ma.as_str()).collect();
    let mut ta = ta_bien(&m.noi);
    ten.retain(|k, _| co_hinh.contains(k.as_str()));
    ta.retain(|k, _| co_hinh.contains(k.as_str()));
    Ok(Muc {
        so: m.so,
        loai: m.loai,
        can: m.can,
        tieu_de: m.tieu_de,
        noi: m.noi,
        hinh,
        bang: m.bang,
        ten,
        ghi_chu,
        ta,
    })
}

pub fn chay(root: &Path, thu_muc: &Path) -> Result<()> {
    let meta: Value = doc_json(&root.join("raw/congbao/43387/meta.json"))?;
    let can: Vec<&str> = meta["files"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f["name"].as_str().is_some_and(|n| n.ends_with(".doc")))
        .filter_map(|f| f["sha256"].as_str())
        .collect();
    let mut co = HashMap::new();
    for e in std::fs::read_dir(thu_muc).with_context(|| format!("đọc {}", thu_muc.display()))? {
        let p = e?.path();
        if p.extension().is_some_and(|x| x == "doc") {
            co.insert(sha256_hex(&std::fs::read(&p)?), p.canonicalize()?);
        }
    }
    ensure!(
        can.len() >= 3 && can.iter().all(|x| co.contains_key(*x)),
        "{} thiếu file .doc đúng băm ghi ở meta.json",
        thu_muc.display()
    );
    let tam = tempfile::Builder::new().prefix("bien-bao-").tempdir()?;
    // Biển báo và vạch kẻ đường nằm trong ba phần đầu.
    let can = &can[..3];
    let phan = song_song(can, 3, |x| doc_doc(&co[*x], tam.path()))
        .into_iter()
        .collect::<Result<Vec<_>>>()?;
    let mut muc = tach(&phan)?;
    let wmf = doi_wmf(&phan, tam.path())?;

    // Hình 13 đến 15 (trạm dừng nghỉ) in sau tiêu đề mục 47.8 nhưng thuộc mục 47.7.
    let vi_tri = |so: &str| {
        muc.iter()
            .rposition(|m| m.so == so)
            .with_context(|| format!("không thấy mục {so}"))
    };
    let (m7, m8) = (vi_tri("47.7")?, vi_tri("47.8")?);
    let (dung, con) = std::mem::take(&mut muc[m8].hinh)
        .into_iter()
        .partition(|h| h.ma.iter().any(|x| x.starts_with("IE.456")));
    muc[m8].hinh = con;
    let dung: Vec<HinhGoc> = dung;
    muc[m7].hinh.extend(dung);

    let mut bo = BoAnh::default();
    let muc = muc
        .into_iter()
        .map(|m| lam_muc(m, &phan, &wmf, &mut bo))
        .collect::<Result<Vec<_>>>()?;

    let ra = root.join("data/giao-thong");
    let hinh = ra.join("hinh");
    if hinh.exists() {
        std::fs::remove_dir_all(&hinh)?;
    }
    std::fs::create_dir_all(&hinh)?;
    for (ten, b) in &bo.tep {
        std::fs::write(hinh.join(ten), b)?;
    }
    let so_muc = muc.len();
    ghi_json(
        &ra.join("bien-bao.json"),
        &QuyChuan {
            quy_chuan: "QCVN 41:2024/BGTVT",
            id: "congbao-43387",
            so_ky_hieu: &meta["attrs"]["Số, ký hiệu"],
            url: &meta["url"],
            sha256: can,
            muc,
        },
        1,
    )?;
    println!(
        "{so_muc} mục, {} hình, {} KB",
        bo.tep.len(),
        bo.tep.iter().map(|(_, b)| b.len()).sum::<usize>() / 1024
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ma_bien() {
        assert_eq!(
            cac_ma("Biển số W.201 (a, b) và P. 123a"),
            ["W.201a", "W.201b", "P.123a"]
        );
        assert!(la_chu_thich("a) Biển số P.123a b) Biển số P.123b"));
        assert!(!la_chu_thich("Biển số P.123a đặt ở ngã tư"));
    }

    #[test]
    fn ten_rieng_hon_ten_bo() {
        let ds = [
            "Biển số W.201 (a,b) \"Chỗ ngoặt nguy hiểm\"".to_string(),
            "biển số W.201a “chỗ ngoặt vòng bên trái”".to_string(),
        ];
        let t = ten_bien(&ds);
        assert_eq!(t["W.201a"], "Chỗ ngoặt vòng bên trái");
        assert_eq!(t["W.201b"], "Chỗ ngoặt nguy hiểm");
        let ta = ta_bien(&["- Biển số R.301a: các xe chỉ được đi thẳng;".to_string()]);
        assert_eq!(ta["R.301a"], "Các xe chỉ được đi thẳng");
    }

    #[test]
    fn ghep_hinh_voi_ma() {
        let phan = Phan {
            dong: [
                "Phụ lục B",
                "B.1 Biển số P.101 \"Đường cấm\".",
                "\u{1}0\u{1} \u{1}1\u{1}",
                "a) Biển số P.101a b) Biển số P.101b",
                "Cấm mọi loại xe",
            ]
            .map(|s| (s.to_string(), false))
            .to_vec(),
            ..Phan::default()
        };
        let m = tach(&[phan]).unwrap();
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].so, "B.1");
        assert_eq!(m[0].noi, ["Cấm mọi loại xe."]);
        let ma: Vec<_> = m[0].hinh.iter().map(|h| h.ma[0].as_str()).collect();
        assert_eq!(ma, ["P.101a", "P.101b"]);
    }

    #[test]
    fn cat_dai_bien() {
        // Hai khối đen cách nhau 6 điểm, khối đầu có khe 1 điểm.
        let im = RgbImage::from_fn(20, 4, |x, _| {
            Rgb([if matches!(x, 0..=2 | 4..=6 | 13..=19) {
                0
            } else {
                255
            }; 3])
        });
        let r = tach_dai(&im, 2).unwrap();
        assert_eq!((r[0].width(), r[1].width()), (7, 7));
        assert!(tach_dai(&im, 4).is_none());
    }

    #[test]
    fn co_anh_thu_nho() {
        assert_eq!(co_thu(300, 200, 420), (300, 200));
        assert_eq!(co_thu(1000, 500, 420), (420, 210));
        assert_eq!(co_thu(333, 1000, 420), (140, 420));
    }
}
