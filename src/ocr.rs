//! Nhận dạng chữ (OCR) cho PDF scan bằng pdftoppm + tesseract (gói tiếng Việt `vie`).
//! Kết quả ghi cạnh file gốc: `<file>.pdf.ocr.txt`; bước dựng KB đọc file này.

use crate::store::Store;
use anyhow::{bail, Context, Result};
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

/// OCR một PDF, trả về toàn văn (các trang cách nhau dòng trống).
pub fn ocr_pdf(pdf: &Path, dpi: u32) -> Result<String> {
    let tmp = std::env::temp_dir().join(format!(
        "luat-ocr-{}-{}",
        std::process::id(),
        pdf.file_name().and_then(|s| s.to_str()).unwrap_or("x")
    ));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp)?;
    let st = Command::new("pdftoppm")
        .args(["-r", &dpi.to_string(), "-gray", "-png"])
        .arg(pdf)
        .arg(tmp.join("p"))
        .status()
        .context("không chạy được pdftoppm")?;
    if !st.success() {
        bail!("pdftoppm lỗi với {}", pdf.display());
    }
    let mut imgs: Vec<PathBuf> = std::fs::read_dir(&tmp)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "png"))
        .collect();
    imgs.sort();
    // Nhận dạng song song theo số nhân CPU (mỗi tesseract một luồng); ghép lại đúng thứ tự trang.
    // LUAT_OCR_LUONG giới hạn số luồng (mỗi tesseract dùng vài trăm MB RAM).
    let workers = std::env::var("LUAT_OCR_LUONG")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|n| *n > 0)
        .unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1)
        })
        .min(imgs.len().max(1));
    let one = |img: &PathBuf| -> Result<String> {
        let out = Command::new("tesseract")
            .arg(img)
            .arg("stdout")
            .args(["-l", "vie", "--psm", "6"])
            .env("OMP_THREAD_LIMIT", "1")
            .output()
            .context("không chạy được tesseract (cài tesseract-ocr, tesseract-ocr-vie)")?;
        if !out.status.success() {
            bail!(
                "tesseract lỗi: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    };
    let mut pages_text: Vec<Option<Result<String>>> = (0..imgs.len()).map(|_| None).collect();
    std::thread::scope(|sc| {
        let handles: Vec<_> = (0..workers)
            .map(|w| {
                let imgs = &imgs;
                let one = &one;
                sc.spawn(move || {
                    (w..imgs.len())
                        .step_by(workers)
                        .map(|i| (i, one(&imgs[i])))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for h in handles {
            for (i, r) in h.join().expect("luồng OCR lỗi") {
                pages_text[i] = Some(r);
            }
        }
    });
    let mut text = String::new();
    for r in pages_text.into_iter().flatten() {
        text.push_str(&r?);
        text.push_str("\n\n");
    }
    let _ = std::fs::remove_dir_all(&tmp);
    Ok(text)
}

/// OCR mọi PDF scan trong raw/ chưa có file `.ocr.txt`. Trả về số file đã làm.
pub fn run(store: &Store, dpi: u32, limit: Option<usize>) -> Result<usize> {
    let mut n = 0;
    for m in store.all_raw()? {
        // Văn bản đã có bản Word thì không cần OCR.
        if m.files.iter().any(|f| {
            let l = f.name.to_lowercase();
            (l.ends_with(".docx") || l.ends_with(".doc") || l.ends_with(".rtf"))
                && f.path.as_ref().is_some_and(|p| store.root.join(p).exists())
        }) {
            continue;
        }
        for f in &m.files {
            if !f.name.to_lowercase().ends_with(".pdf") {
                continue;
            }
            let Some(p) = f.path.as_ref().map(|p| store.root.join(p)) else {
                continue;
            };
            if !p.exists() || ocr_path(&p).exists() || !is_scanned(&p)? {
                continue;
            }
            let t0 = std::time::Instant::now();
            match ocr_pdf(&p, dpi) {
                Ok(t) => {
                    std::fs::write(ocr_path(&p), t)?;
                    n += 1;
                    eprintln!(
                        "  OCR {} ({} trang, {:.0}s)",
                        store.rel(&p),
                        pages(&p).unwrap_or(0),
                        t0.elapsed().as_secs_f64()
                    );
                }
                Err(e) => eprintln!("  ! OCR {}: {e:#}", store.rel(&p)),
            }
            if limit.is_some_and(|l| n >= l) {
                return Ok(n);
            }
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
