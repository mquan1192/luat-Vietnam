//! Nhận dạng chữ (OCR) cho PDF scan, trang scan lẫn trong PDF và ảnh scan, bằng pdftoppm + tesseract (gói tiếng Việt `vie`).
//! Kết quả ghi cạnh file gốc: `<file>.pdf.ocr.txt` (bước dựng KB đọc file này) và
//! `<file>.pdf.ocr.json` (độ tin cậy).

use crate::store::Store;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const OCR_SUFFIX: &str = ".ocr.txt";

pub fn ocr_path(pdf: &Path) -> PathBuf {
    PathBuf::from(format!("{}{OCR_SUFFIX}", pdf.display()))
}

fn pages(pdf: &Path) -> Result<usize> {
    let out = Command::new("pdfinfo")
        .arg(pdf)
        .output()
        .context("không chạy được pdfinfo (cài poppler-utils)")?;
    let s = String::from_utf8_lossy(&out.stdout);
    Ok(s.lines()
        .find_map(|l| l.strip_prefix("Pages:"))
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(0))
}

/// PDF gần như không có lớp chữ (dưới 150 ký tự mỗi trang) thì coi là bản scan.
pub fn is_scanned(pdf: &Path) -> Result<bool> {
    let n = pages(pdf)?.max(1);
    let out = Command::new("pdftotext")
        .args(["-enc", "UTF-8", "-nopgbrk"])
        .arg(pdf)
        .arg("-")
        .output()
        .context("không chạy được pdftotext")?;
    let chars = String::from_utf8_lossy(&out.stdout)
        .chars()
        .filter(|c| c.is_alphabetic())
        .count();
    Ok(chars < 150 * n)
}

/// Trang có ít chữ hơn mức này mà chứa ảnh lớn thì coi là trang scan.
const IT_CHU: usize = 80;
/// Dưới mức tin cậy này (0–100) thì nhận dạng lại bằng cách khác, giữ kết quả tốt hơn.
const TIN_CAY_THAP: f32 = 80.0;

pub const DUOI_ANH: &[&str] = &[".tif", ".tiff", ".jpg", ".jpeg", ".png"];

pub fn la_anh(ten: &str) -> bool {
    let l = ten.to_lowercase();
    DUOI_ANH.iter().any(|x| l.ends_with(x))
}

/// Kết quả nhận dạng của một file, ghi cạnh file chữ: `<file>.ocr.json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatLuong {
    pub trang: usize,
    pub trang_ocr: usize,
    /// Độ tin cậy trung bình tesseract báo, 0–100, tính theo số chữ.
    pub tin_cay: f32,
    /// Trang vẫn dưới 60 sau khi đã thử lại: cần người đọc bản gốc.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trang_kho: Vec<usize>,
}

fn chat_luong_path(p: &Path) -> PathBuf {
    PathBuf::from(format!("{}.ocr.json", p.display()))
}

/// Câu ghi chú về chất lượng nhận dạng, vd. " Độ tin cậy 91%; trang khó đọc: 3, 7.".
pub fn cau_chat_luong(files: &[PathBuf]) -> String {
    let v: Vec<ChatLuong> = files
        .iter()
        .filter_map(|p| serde_json::from_slice(&std::fs::read(chat_luong_path(p)).ok()?).ok())
        .collect();
    let n: usize = v.iter().map(|c| c.trang_ocr).sum();
    if n == 0 {
        return String::new();
    }
    let tb = v
        .iter()
        .map(|c| c.tin_cay * c.trang_ocr as f32)
        .sum::<f32>()
        / n as f32;
    let mut s = format!(" Độ tin cậy máy báo: {tb:.0}%");
    // Nhiều file thì số trang của từng file không còn rõ nghĩa: chỉ đếm.
    let kho: Vec<usize> = v.iter().flat_map(|c| c.trang_kho.clone()).collect();
    if v.len() == 1 && !kho.is_empty() && kho.len() <= 10 {
        let k: Vec<String> = kho.iter().map(|x| x.to_string()).collect();
        s.push_str(&format!("; trang khó đọc: {}", k.join(", ")));
    } else if !kho.is_empty() {
        s.push_str(&format!("; {} trang khó đọc", kho.len()));
    }
    s.push('.');
    s
}

/// Chữ của lớp chữ có sẵn, theo từng trang.
fn chu_tung_trang(pdf: &Path) -> Result<Vec<String>> {
    let out = Command::new("pdftotext")
        .args(["-enc", "UTF-8", "-layout"])
        .arg(pdf)
        .arg("-")
        .output()
        .context("không chạy được pdftotext")?;
    let s = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut v: Vec<String> = s.split('\u{c}').map(String::from).collect();
    if v.last().is_some_and(|x| x.trim().is_empty()) {
        v.pop();
    }
    Ok(v)
}

fn so_chu(s: &str) -> usize {
    s.chars().filter(|c| c.is_alphabetic()).count()
}

/// Lớp chữ chỉ là dấu chìm in chéo trên ảnh chụp (vd. "Vụ Luật pháp và Điều ước quốc tế" trên bản
/// scan của Bộ Ngoại giao): chữ chéo bị trích thành từng mẩu một đến ba chữ cái.
fn chi_co_dau_chim(t: &str) -> bool {
    let (mut tu, mut dai) = (0usize, 0usize);
    for w in t
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
    {
        tu += 1;
        dai += usize::from(w.chars().count() >= 4);
    }
    tu >= 20 && dai * 20 < tu
}

/// Các trang có ảnh rộng từ 800 điểm trở lên (ảnh chụp cả trang, không phải quốc huy, chữ ký).
fn trang_co_anh(pdf: &Path) -> Vec<usize> {
    let Ok(out) = Command::new("pdfimages").arg("-list").arg(pdf).output() else {
        return vec![];
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .skip(2)
        .filter_map(|l| {
            let c: Vec<&str> = l.split_whitespace().collect();
            let rong: usize = c.get(3)?.parse().ok()?;
            let cao: usize = c.get(4)?.parse().ok()?;
            (rong >= 800 && cao >= 800).then(|| c[0].parse().ok())?
        })
        .collect()
}

/// Trang (từ 1) cần nhận dạng. File scan: mọi trang. File có lớp chữ: trang trống chữ mà có ảnh
/// lớn, và trang có lớp chữ chỉ là dấu chìm.
fn trang_can(pdf: &Path) -> Result<Vec<usize>> {
    if is_scanned(pdf)? {
        return Ok((1..=pages(pdf)?).collect());
    }
    let chu = chu_tung_trang(pdf)?;
    let can = |t: &str| so_chu(t) < IT_CHU || chi_co_dau_chim(t);
    if !chu.iter().any(|t| can(t)) {
        return Ok(vec![]);
    }
    let anh = trang_co_anh(pdf);
    Ok(chu
        .iter()
        .enumerate()
        // Bản scan có dấu chìm hay cắt ảnh thành dải hẹp, không tính cỡ ảnh.
        .filter(|(i, t)| chi_co_dau_chim(t) || (can(t) && anh.contains(&(i + 1))))
        .map(|(i, _)| i + 1)
        .collect())
}

/// Độ tin cậy trung bình trong bảng TSV của tesseract, tính theo độ dài chữ.
fn tin_cay_tsv(tsv: &str) -> f32 {
    let (mut tong, mut n) = (0f32, 0usize);
    for l in tsv.lines().skip(1) {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() < 12 {
            continue;
        }
        let dai = c[11].chars().filter(|x| x.is_alphanumeric()).count();
        if let Ok(conf) = c[10].parse::<f32>() {
            if conf >= 0.0 && dai > 0 {
                tong += conf * dai as f32;
                n += dai;
            }
        }
    }
    if n == 0 {
        0.0
    } else {
        tong / n as f32
    }
}

/// Chạy tesseract một ảnh; trả về chữ và độ tin cậy.
fn tesseract(img: &Path, ra: &Path, psm: &str, tieng: &str) -> Result<(String, f32)> {
    let out = Command::new("tesseract")
        .arg(img)
        .arg(ra)
        .args(["-l", tieng, "--psm", psm, "txt", "tsv"])
        .env("OMP_THREAD_LIMIT", "1")
        .output()
        .context("không chạy được tesseract (cài tesseract-ocr, tesseract-ocr-vie)")?;
    if !out.status.success() {
        bail!(
            "tesseract lỗi: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    let doc = |duoi: &str| -> Result<String> {
        let p = PathBuf::from(format!("{}.{duoi}", ra.display()));
        let b = std::fs::read(&p)?;
        let _ = std::fs::remove_file(&p);
        Ok(String::from_utf8_lossy(&b).into_owned())
    };
    let (txt, tsv) = (doc("txt")?, doc("tsv")?);
    Ok((txt, tin_cay_tsv(&tsv)))
}

/// Nhận dạng một trang PDF. Kém tin cậy thì thử thêm 400 dpi (chữ nhỏ), rồi tự dò hướng trang (scan
/// xoay ngang), giữ kết quả tin cậy nhất.
fn ocr_trang(pdf: &Path, trang: usize, dpi: u32, tmp: &Path) -> Result<(String, f32)> {
    let dieu_uoc = pdf
        .components()
        .any(|c| c.as_os_str() == crate::dieu_uoc::SOURCE);
    let thu = |dpi: u32, psm: &str, tieng: &str| -> Result<(String, f32)> {
        let goc = tmp.join(format!("t{trang}-{dpi}-{psm}-{tieng}"));
        let st = Command::new("pdftoppm")
            .args(["-r", &dpi.to_string(), "-gray", "-png", "-singlefile"])
            .args(["-f", &trang.to_string(), "-l", &trang.to_string()])
            .arg(pdf)
            .arg(&goc)
            .stderr(std::process::Stdio::null())
            .status()
            .context("không chạy được pdftoppm")?;
        if !st.success() {
            bail!("pdftoppm lỗi với {} trang {trang}", pdf.display());
        }
        let img = PathBuf::from(format!("{}.png", goc.display()));
        let r = tesseract(&img, &goc, psm, tieng);
        let _ = std::fs::remove_file(&img);
        r
    };
    let mut tot = thu(dpi, "6", "vie")?;
    // Trang tiếng Anh (điều ước, phụ lục song ngữ) đọc lại bằng dữ liệu tiếng Anh; máy không cài thì
    // giữ kết quả đang có. Trang tiếng khác thì hai bộ này đều không đọc được, thử lại vô ích.
    match crate::dieu_uoc::tieng_cua(&tot.0) {
        Some(crate::dieu_uoc::Tieng::Anh) => {
            if let Ok(r) = thu(dpi, "6", "eng") {
                if r.1 > tot.1 {
                    tot = r;
                }
            }
            return Ok(tot);
        }
        Some(crate::dieu_uoc::Tieng::Khac) if dieu_uoc => return Ok(tot),
        _ => {}
    }
    for (d, psm, nguong) in [(400, "4", TIN_CAY_THAP), (300, "1", 60.0)] {
        // Trang gần như trống (bìa, trang trắng) không đáng thử lại.
        if tot.1 >= nguong || so_chu(&tot.0) < 20 {
            break;
        }
        // Cách thử lại lỗi (vd. thiếu dữ liệu dò hướng) thì giữ kết quả đang có.
        if let Ok(r) = thu(d, psm, "vie") {
            // Kết quả bỏ sót quá nửa số chữ thì không lấy, dù phần còn lại tin cậy hơn.
            if r.1 > tot.1 && so_chu(&r.0) * 2 >= so_chu(&tot.0) {
                tot = r;
            }
        }
    }
    Ok(tot)
}

fn so_luong() -> usize {
    // LUAT_OCR_LUONG giới hạn số luồng (mỗi tesseract dùng vài trăm MB RAM).
    std::env::var("LUAT_OCR_LUONG")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|n| *n > 0)
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()))
}

fn thu_muc_tam(p: &Path) -> Result<PathBuf> {
    let tmp = std::env::temp_dir().join(format!(
        "luat-ocr-{}-{}",
        std::process::id(),
        p.file_name().and_then(|s| s.to_str()).unwrap_or("x")
    ));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp)?;
    Ok(tmp)
}

/// Nhận dạng các trang đã chọn của một PDF; trang khác giữ lớp chữ có sẵn. Các trang chạy song song
/// (mỗi tesseract một luồng), ghép lại đúng thứ tự.
pub fn ocr_pdf(pdf: &Path, dpi: u32, can: &[usize]) -> Result<(String, ChatLuong)> {
    let tmp = thu_muc_tam(pdf)?;
    let tiep = std::sync::atomic::AtomicUsize::new(0);
    let kq = std::sync::Mutex::new(std::collections::BTreeMap::new());
    std::thread::scope(|sc| {
        for _ in 0..so_luong().min(can.len().max(1)) {
            sc.spawn(|| loop {
                let i = tiep.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(&t) = can.get(i) else { break };
                let r = ocr_trang(pdf, t, dpi, &tmp);
                kq.lock().unwrap().insert(t, r);
            });
        }
    });
    let _ = std::fs::remove_dir_all(&tmp);
    let mut kq = kq.into_inner().unwrap();
    let tong = pages(pdf)?;
    let chu = if can.len() < tong {
        chu_tung_trang(pdf)?
    } else {
        vec![]
    };
    let (mut text, mut cl) = (
        String::new(),
        ChatLuong {
            trang: tong,
            ..Default::default()
        },
    );
    let (mut diem, mut nang) = (0f32, 0usize);
    for t in 1..=tong {
        match kq.remove(&t) {
            Some(r) => {
                let (s, c) = r?;
                let n = so_chu(&s);
                cl.trang_ocr += 1;
                diem += c * n as f32;
                nang += n;
                if n >= 20 && c < 60.0 {
                    cl.trang_kho.push(t);
                }
                text.push_str(&s);
            }
            None => text.push_str(chu.get(t - 1).map_or("", |s| s.as_str())),
        }
        text.push_str("\n\n");
    }
    cl.tin_cay = lam_tron(diem, nang);
    Ok((text, cl))
}

fn lam_tron(diem: f32, nang: usize) -> f32 {
    if nang == 0 {
        0.0
    } else {
        (diem / nang as f32 * 10.0).round() / 10.0
    }
}

/// Nhận dạng một file ảnh (tesseract tự đọc .tif nhiều trang).
fn ocr_anh(img: &Path) -> Result<(String, ChatLuong)> {
    let tmp = thu_muc_tam(img)?;
    let r = tesseract(img, &tmp.join("a"), "6", "vie");
    let _ = std::fs::remove_dir_all(&tmp);
    let (s, c) = r?;
    let n = s.matches('\u{c}').count().max(1);
    Ok((
        s.replace('\u{c}', "\n\n"),
        ChatLuong {
            trang: n,
            trang_ocr: n,
            tin_cay: lam_tron(c, 1),
            trang_kho: vec![],
        },
    ))
}

/// OCR mọi PDF scan, trang scan lẫn trong PDF và ảnh scan trong raw/ chưa có file `.ocr.txt`.
/// `nguon`: chỉ một thư mục nguồn trong raw/. Trả về số file đã làm.
pub fn run(store: &Store, dpi: u32, limit: Option<usize>, nguon: Option<&str>) -> Result<usize> {
    // File ít trang làm trước: dừng giữa chừng thì được nhiều văn bản nhất.
    let mut cho: Vec<(usize, std::path::PathBuf, bool, bool)> = Vec::new();
    for m in store.all_raw()? {
        if nguon.is_some_and(|x| x != m.source) {
            continue;
        }
        // Văn bản đã có bản Word thì không cần OCR.
        if m.files.iter().any(|f| {
            let l = f.name.to_lowercase();
            (l.ends_with(".docx") || l.ends_with(".doc") || l.ends_with(".rtf"))
                && f.path.as_ref().is_some_and(|p| store.root.join(p).exists())
        }) {
            continue;
        }
        let ca_file = m.attrs.contains_key(crate::dieu_uoc::NHAN_DANG_LAI);
        for f in &m.files {
            let (pdf, anh) = (f.name.to_lowercase().ends_with(".pdf"), la_anh(&f.name));
            if !pdf && !anh {
                continue;
            }
            let Some(p) = f.path.as_ref().map(|p| store.root.join(p)) else {
                continue;
            };
            if !p.exists() || ocr_path(&p).exists() {
                continue;
            }
            let trang = if anh { 1 } else { pages(&p)? };
            cho.push((trang, p, anh, ca_file));
        }
    }
    cho.sort_by_key(|x| x.0);
    let mut n = 0;
    for (trang, p, anh, ca_file) in cho {
        let t0 = std::time::Instant::now();
        let r = if anh {
            ocr_anh(&p)
        } else {
            let can = if ca_file {
                (1..=trang).collect()
            } else {
                trang_can(&p)?
            };
            if can.is_empty() {
                continue;
            }
            ocr_pdf(&p, dpi, &can)
        };
        match r {
            Ok((t, cl)) => {
                std::fs::write(chat_luong_path(&p), serde_json::to_vec(&cl)?)?;
                std::fs::write(ocr_path(&p), t)?;
                n += 1;
                eprintln!(
                    "  OCR {} ({}/{} trang, tin cậy {:.0}%, {:.0}s)",
                    store.rel(&p),
                    cl.trang_ocr,
                    cl.trang,
                    cl.tin_cay,
                    t0.elapsed().as_secs_f64()
                );
            }
            Err(e) => eprintln!("  ! OCR {}: {e:#}", store.rel(&p)),
        }
        if limit.is_some_and(|l| n >= l) {
            break;
        }
    }
    Ok(n)
}

/// Làm sạch chữ OCR trước khi tách cấu trúc: bỏ ký tự rác đầu / cuối dòng, sửa vài lỗi
/// nhận dạng chữ "Điều" hay gặp, và đổi ngoặc kép cong thành thẳng (OCR hay bỏ sót một
/// nửa cặp ngoặc, làm bộ tách tưởng cả phần sau là đoạn trích dẫn).
pub fn clean(text: &str) -> String {
    static LEAD: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r#"^[^\p{L}\p{N}"]+((?:Điều|Điêu|Điểu|Điễu|Diều|Ðiều|Điếu)\s+[\dIl])"#)
            .unwrap()
    });
    static DIEU: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"^(?:Điêu|Điểu|Điễu|Diều|Ðiều|Điếu)(\s+\d+[a-zđ]?\.)").unwrap()
    });
    // OCR đọc nhầm chữ số trong số điều: "Điều 4I." → "Điều 41.".
    static SO: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"^Điều ([\dIlO|]*\d[\dIlO|]*|[\dIl|]*[Il|][\dIl|]*)\.").unwrap()
    });
    static TAIL: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"[\s_|—–`~¬]+$").unwrap());
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let l = line.replace(['“', '”'], "\"");
        let l = LEAD.replace(&l, "$1");
        let l = DIEU.replace(&l, "Điều$1");
        let l = SO.replace(&l, |c: &regex::Captures| {
            let so: String = c[1]
                .chars()
                .map(|ch| match ch {
                    'I' | 'l' | '|' => '1',
                    'O' => '0',
                    x => x,
                })
                .collect();
            format!("Điều {so}.")
        });
        let l = TAIL.replace(&l, "");
        out.push_str(&l);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn dau_chim() {
        let chim = "Vụ Lu ậ tp há Bộ p và Ng Điề oạ u ư ig iao ớc q uố ct ế ".repeat(3);
        assert!(super::chi_co_dau_chim(&chim));
        let that = "Hiệp định này có hiệu lực kể từ ngày hai Bên thông báo cho nhau bằng văn bản \
                    về việc hoàn thành các thủ tục pháp lý trong nước.";
        assert!(!super::chi_co_dau_chim(that));
        assert!(!super::chi_co_dau_chim("Số: 12"));
    }

    #[test]
    fn tin_cay() {
        let t = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n\
                 1\t1\t0\t0\t0\t0\t0\t0\t9\t9\t-1\t\n\
                 5\t1\t1\t1\t1\t1\t0\t0\t9\t9\t90\tLuật\n\
                 5\t1\t1\t1\t1\t2\t0\t0\t9\t9\t50\tđất\n5\t1\t1\t1\t1\t3\t0\t0\t9\t9\t10\t|\n";
        let c = super::tin_cay_tsv(t);
        assert!((c - (90.0 * 4.0 + 50.0 * 3.0) / 7.0).abs() < 0.01, "{c}");
        assert_eq!(super::tin_cay_tsv(""), 0.0);
        assert!(super::la_anh("Trang 1.TIF") && !super::la_anh("a.pdf"));
    }

    #[test]
    fn lam_sach() {
        let t = super::clean("_ Điều 7. Xây dựng quan hệ lao động |\nĐiêu 8. Hành vi bị nghiêm cấm\n“Điều 6. Quy hoạch”\nĐiều 4I. Nghĩa vụ\n„_ Điều 194. Thời hiệu");
        let l: Vec<&str> = t.lines().collect();
        assert_eq!(l[0], "Điều 7. Xây dựng quan hệ lao động");
        assert_eq!(l[1], "Điều 8. Hành vi bị nghiêm cấm");
        assert_eq!(l[2], "\"Điều 6. Quy hoạch\"");
        assert_eq!(l[3], "Điều 41. Nghĩa vụ");
        assert_eq!(l[4], "Điều 194. Thời hiệu");
    }
}
