//! Trả lời soạn sẵn: công thức, bảng tổng hợp cho các câu hay hỏi ("cách tính lương hưu", "tốc độ
//! tối đa xe máy"). Mỗi thẻ là một file `data/tra-loi/<id>.md`, người soạn viết từ văn bản trong
//! kho và ghi điều làm căn cứ; máy chủ chỉ hiện lại, không tự viết.
//!
//! Thẻ tự ẩn khi căn cứ đổi: điều được dẫn khác chữ (so băm), văn bản hết hiệu lực, hoặc có văn bản
//! sửa đổi, thay thế mà người soạn chưa xem. `luat tra-loi` liệt kê thẻ cần soát lại.

use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

use super::search::load_doc;
use super::tu_dien::gap;
use crate::structure::Kind;

/// Thư mục thẻ, tính từ thư mục dữ liệu.
pub const THU_MUC: &str = "data/tra-loi";
/// Căn cứ của công cụ tính (`src/tinh.rs`), cùng dạng file; nội dung là ghi chú cho người soạn.
pub const THU_MUC_TINH: &str = "data/tinh";
/// Dòng ngăn phần hiện ngay với phần gập lại ("Xem đủ").
const NGAN: &str = "+++";

/// Một dòng căn cứ: văn bản, các điều, băm nội dung các điều đó lúc soạn.
#[derive(Debug, Clone, PartialEq)]
pub struct CanCu {
    pub id: String,
    pub dieu: Vec<String>,
    pub bam: String,
}

#[derive(Debug, Clone, Default)]
pub struct The {
    pub id: String,
    pub tieu_de: String,
    /// Mỗi luật khớp là các nhóm phải có đủ; mỗi nhóm là các cụm thay nhau được (đã gập dấu).
    khop: Vec<Vec<Vec<String>>>,
    /// Câu có một trong các cụm này thì không hiện thẻ (đã gập dấu).
    tru: Vec<String>,
    pub can_cu: Vec<CanCu>,
    /// Số hiệu các văn bản sửa đổi, thay thế mà người soạn đã xem.
    da_xem: Vec<String>,
    pub kiem_ngay: String,
    /// true = chủ trang đã duyệt; false = bản nháp, chỉ hiện khi bật `LUAT_TRA_LOI_NHAP`.
    pub duyet: bool,
    /// Phần hiện ngay, và phần gập lại (có thể trống).
    pub than: String,
    pub them: String,
    /// Lý do thẻ bị ẩn (trống = dùng được).
    pub can_soat: Vec<String>,
}

fn cac_cum(s: &str) -> Vec<String> {
    s.split('|')
        .map(|x| gap(x).split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|x| !x.is_empty())
        .collect()
}

/// Đọc một file thẻ: phần đầu giữa hai dòng `---` gồm các dòng `khóa: giá trị`, rồi nội dung.
pub fn doc(src: &str) -> Result<The> {
    let src = src.replace("\r\n", "\n");
    let (dau, than) = src
        .strip_prefix("---\n")
        .and_then(|s| s.split_once("\n---\n"))
        .context("thiếu phần đầu giữa hai dòng ---")?;
    let mut t = The::default();
    for l in dau
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        let (k, v) = l
            .split_once(':')
            .with_context(|| format!("dòng sai cú pháp: {l}"))?;
        let v = v.trim();
        match k.trim() {
            "id" => t.id = v.into(),
            "tieu_de" => t.tieu_de = v.into(),
            "kiem_ngay" => t.kiem_ngay = v.into(),
            "trang_thai" => {
                t.duyet = match v {
                    "da-duyet" => true,
                    "ban-nhap" => false,
                    _ => bail!("trang_thai là da-duyet hoặc ban-nhap, không phải {v}"),
                }
            }
            "khop" => t.khop.push(v.split('+').map(cac_cum).collect()),
            "tru" => t.tru.extend(cac_cum(v)),
            "da_xem" => t.da_xem.extend(v.split(',').map(|x| x.trim().to_string())),
            "can_cu" => {
                let (trai, bam) = v.split_once('|').unwrap_or((v, ""));
                let (id, dieu) = trai
                    .trim()
                    .split_once(' ')
                    .with_context(|| format!("can_cu cần mã văn bản và số điều: {v}"))?;
                t.can_cu.push(CanCu {
                    id: id.into(),
                    dieu: dieu.split(',').map(|x| x.trim().to_string()).collect(),
                    bam: bam.trim().into(),
                });
            }
            k => bail!("khóa lạ: {k}"),
        }
    }
    let (than, them) = than
        .split_once(&format!("\n{NGAN}\n"))
        .unwrap_or((than, ""));
    t.than = than.trim().into();
    t.them = them.trim().into();
    if t.id.is_empty() || t.tieu_de.is_empty() || t.than.is_empty() {
        bail!("thiếu id, tieu_de hoặc nội dung");
    }
    if t.can_cu.is_empty() || t.khop.is_empty() || t.khop.iter().flatten().any(Vec::is_empty) {
        bail!("thiếu can_cu hoặc khop");
    }
    Ok(t)
}

/// Băm nội dung các điều được dẫn (12 ký tự đầu của SHA-256).
fn bam(d: &crate::build::VanBan, dieu: &[String]) -> Result<String> {
    let mut h = Sha256::new();
    for so in dieu {
        let n = d
            .cau_truc
            .iter()
            .find(|n| n.kind == Kind::Dieu && &n.so == so)
            .with_context(|| format!("{} không có Điều {so}", d.so_ky_hieu))?;
        h.update(n.tieu_de.as_bytes());
        for l in &n.noi_dung {
            h.update(b"\n");
            h.update(l.as_bytes());
        }
        h.update(b"\0");
    }
    Ok(h.finalize()
        .iter()
        .take(6)
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// Soát căn cứ của một thẻ với kho; trả các lý do phải soát lại.
fn soat(t: &The, data_root: &Path) -> Vec<String> {
    let mut ra = Vec::new();
    for c in &t.can_cu {
        let d = match load_doc(data_root, &c.id) {
            Ok(d) => d,
            Err(_) => {
                ra.push(format!("kho không có văn bản {}", c.id));
                continue;
            }
        };
        if d.tinh_trang == "het_hieu_luc" {
            ra.push(format!("{} đã hết hiệu lực", d.so_ky_hieu));
        }
        match bam(&d, &c.dieu) {
            Ok(b) if b == c.bam => {}
            Ok(_) => ra.push(format!(
                "{} Điều {} khác lúc soạn",
                d.so_ky_hieu,
                c.dieu.join(", ")
            )),
            Err(e) => ra.push(format!("{e:#}")),
        }
        for q in &d.bi_tac_dong {
            if q.loai != "huong_dan" && !t.da_xem.contains(&q.so_ky_hieu) {
                ra.push(format!(
                    "{} bị {} tác động, chưa xem",
                    d.so_ky_hieu, q.so_ky_hieu
                ));
            }
        }
    }
    ra
}

fn cac_file(data_root: &Path, thu_muc: &str) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(data_root.join(thu_muc))
        .map(|r| {
            r.flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "md"))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// Đọc và soát mọi thẻ của một thư mục ([`THU_MUC`] hoặc [`THU_MUC_TINH`]). File hỏng thì bỏ qua và báo ra log, không làm hỏng trang.
pub fn nap(data_root: &Path, thu_muc: &str) -> Vec<The> {
    let mut ra = Vec::new();
    for p in cac_file(data_root, thu_muc) {
        match fs::read_to_string(&p)
            .map_err(anyhow::Error::from)
            .and_then(|s| doc(&s))
        {
            Ok(mut t) => {
                t.can_soat = soat(&t, data_root);
                ra.push(t);
            }
            Err(e) => eprintln!("{thu_muc}: bỏ qua {}: {e:#}", p.display()),
        }
    }
    ra
}

/// Ghi băm hiện tại của căn cứ vào các file thẻ (chạy sau khi đã đọc lại căn cứ). Trả số file đổi.
pub fn ghi_bam(data_root: &Path, thu_muc: &str) -> Result<usize> {
    let mut so = 0;
    for p in cac_file(data_root, thu_muc) {
        let s = fs::read_to_string(&p)?;
        let t = doc(&s).with_context(|| p.display().to_string())?;
        let mut cc = t.can_cu.iter();
        let mut trong_dau = 0;
        let moi: Vec<String> = s
            .lines()
            .map(|l| -> Result<String> {
                if l == "---" {
                    trong_dau += 1;
                }
                if trong_dau != 1 || !l.starts_with("can_cu:") {
                    return Ok(l.to_string());
                }
                let c = cc.next().context("số dòng can_cu lệch")?;
                let d = load_doc(data_root, &c.id)?;
                Ok(format!(
                    "can_cu: {} {} | {}",
                    c.id,
                    c.dieu.join(","),
                    bam(&d, &c.dieu)?
                ))
            })
            .collect::<Result<_>>()
            .with_context(|| p.display().to_string())?;
        let moi = moi.join("\n") + "\n";
        if moi != s {
            fs::write(&p, moi)?;
            so += 1;
        }
    }
    Ok(so)
}

/// Các thẻ đang được hiện. `nhap` = cho cả bản nháp.
pub fn dang_hien(ds: &[The], nhap: bool) -> impl Iterator<Item = &The> {
    ds.iter()
        .filter(move |t| (t.duyet || nhap) && t.can_soat.is_empty())
}

/// Thẻ hợp câu hỏi: đủ mọi nhóm của một luật khớp, không có cụm loại trừ. Nhiều thẻ cùng khớp thì
/// lấy thẻ có luật nhiều nhóm hơn (cụ thể hơn). `nhap` = cho cả bản nháp.
pub fn tim<'a>(ds: &'a [The], q: &str, nhap: bool) -> Option<&'a The> {
    let cau: String = gap(q)
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let cau = format!(" {} ", cau.split_whitespace().collect::<Vec<_>>().join(" "));
    let co = |c: &String| cau.contains(&format!(" {c} "));
    let mut nhat: Option<(usize, &The)> = None;
    for t in ds {
        if (!t.duyet && !nhap) || !t.can_soat.is_empty() || t.tru.iter().any(co) {
            continue;
        }
        let diem = t
            .khop
            .iter()
            .filter(|l| l.iter().all(|nhom| nhom.iter().any(co)))
            .map(Vec::len)
            .max();
        if let Some(n) = diem {
            if nhat.is_none_or(|(m, _)| n > m) {
                nhat = Some((n, t));
            }
        }
    }
    nhat.map(|x| x.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAU: &str = "---\nid: luong-huu\ntieu_de: Cách tính lương hưu\nkhop: lương hưu + cách tính|công thức|bao nhiêu\ntru: quân nhân\ncan_cu: congbao-1 2 | abc\nda_xem: 1/2026/QH16, 2/2026/QH16\nkiem_ngay: 22/12/2026\ntrang_thai: da-duyet\n---\n\nTỷ lệ × bình quân.\n\n+++\n\nVí dụ.\n";

    #[test]
    fn doc_the() {
        let t = doc(MAU).unwrap();
        assert_eq!(
            (t.id.as_str(), t.than.as_str(), t.them.as_str()),
            ("luong-huu", "Tỷ lệ × bình quân.", "Ví dụ.")
        );
        assert_eq!(t.da_xem, ["1/2026/QH16", "2/2026/QH16"]);
        assert_eq!(t.can_cu[0].bam, "abc");
        assert!(doc("không có phần đầu").is_err());
        assert!(doc(&MAU.replace("can_cu: congbao-1 2 | abc\n", "")).is_err());
        assert!(doc(&MAU.replace("da-duyet", "xong")).is_err());
    }

    #[test]
    fn tim_the() {
        let mut ds = vec![doc(MAU).unwrap()];
        assert!(tim(&ds, "Cách tính lương hưu 2026?", false).is_some());
        assert!(tim(&ds, "luong huu duoc bao nhieu", false).is_some());
        assert!(tim(&ds, "lương hưu", false).is_none());
        assert!(tim(&ds, "cách tính lương hưu quân nhân", false).is_none());
        // Bản nháp chỉ hiện khi bật; thẻ cần soát thì không hiện.
        ds[0].duyet = false;
        assert!(tim(&ds, "cách tính lương hưu", false).is_none());
        assert!(tim(&ds, "cách tính lương hưu", true).is_some());
        ds[0].can_soat.push("đổi".into());
        assert!(tim(&ds, "cách tính lương hưu", true).is_none());
    }

    /// Mọi thẻ trong repo đọc được, đường dẫn trong nội dung nằm trong căn cứ của thẻ.
    #[test]
    fn the_trong_repo_hop_le() {
        let goc = Path::new(env!("CARGO_MANIFEST_DIR"));
        let re = regex::Regex::new(r"\]\(([a-z0-9-]+)#dieu-([0-9a-z]+)\)").unwrap();
        let mut so = 0;
        for p in cac_file(goc, THU_MUC)
            .into_iter()
            .chain(cac_file(goc, THU_MUC_TINH))
        {
            let t = doc(&fs::read_to_string(&p).unwrap())
                .unwrap_or_else(|e| panic!("{}: {e:#}", p.display()));
            assert_eq!(
                p.file_stem().unwrap().to_str().unwrap(),
                t.id,
                "tên file khác id"
            );
            for c in re.captures_iter(&format!("{}\n{}", t.than, t.them)) {
                assert!(
                    t.can_cu
                        .iter()
                        .any(|x| x.id == c[1] && x.dieu.iter().any(|d| d == &c[2])),
                    "{}: dẫn {}#dieu-{} nhưng không có trong can_cu",
                    t.id,
                    &c[1],
                    &c[2]
                );
            }
            so += 1;
        }
        assert!(so > 0);
    }
}
