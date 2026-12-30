//! Trả lời soạn sẵn: công thức, bảng tổng hợp cho các câu hay hỏi ("cách tính lương hưu", "tốc độ
//! tối đa xe máy"). Mỗi thẻ là một file `data/tra-loi/<id>.md`, người soạn viết từ văn bản trong
//! kho và ghi điều làm căn cứ; máy chủ chỉ hiện lại, không tự viết.
//!
//! Thẻ tự ẩn khi căn cứ đổi: điều được dẫn khác chữ (so băm), văn bản hết hiệu lực, hoặc có văn bản
//! sửa đổi, thay thế mà người soạn chưa xem. Dòng `moc` ghi ngày quy định đổi đã biết trước: tới ngày
//! đó mà thẻ chưa soát lại thì cũng ẩn. `luat tra-loi` liệt kê thẻ cần soát lại, nhắc trước mốc.

use anyhow::{bail, Context, Result};
use chrono::{Duration, FixedOffset, NaiveDate, Utc};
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
/// Nhắc trước mốc đổi quy định ngần này ngày.
const NHAC_TRUOC: i64 = 30;
/// Thẻ quá ngần này ngày chưa kiểm thì đưa vào danh sách soát định kỳ (mỗi quý).
const HAN_KIEM: i64 = 92;

/// Hôm nay theo giờ Việt Nam.
pub fn hom_nay() -> NaiveDate {
    let vn = FixedOffset::east_opt(7 * 3600).expect("múi giờ +7 hợp lệ");
    Utc::now().with_timezone(&vn).date_naive()
}

/// Ngày dạng dd/mm/yyyy, như ghi trong file thẻ.
fn ngay(s: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), "%d/%m/%Y")
        .with_context(|| format!("ngày phải có dạng dd/mm/yyyy: {s}"))
}

/// Mốc đổi quy định đã biết trước: `moc: 01/01/2027 | việc phải soát`, thêm `| da-ghi` khi nội dung
/// thẻ đã nêu sẵn quy định sau mốc (chỉ nhắc, không ẩn).
#[derive(Debug, Clone, PartialEq)]
pub struct Moc {
    pub ngay: NaiveDate,
    pub viec: String,
    pub da_ghi: bool,
}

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
    pub moc: Vec<Moc>,
    /// Chỉ hiện từ ngày này (thẻ soạn trước cho quy định sắp có hiệu lực). Trống = hiện ngay.
    tu_ngay: Option<NaiveDate>,
    pub kiem_ngay: String,
    /// true = chủ trang đã duyệt; false = bản nháp, chỉ hiện khi bật `LUAT_TRA_LOI_NHAP`.
    pub duyet: bool,
    /// Phần hiện ngay, và phần gập lại (có thể trống).
    pub than: String,
    pub them: String,
    /// Văn bản sửa đổi, bãi bỏ một phần căn cứ: (mã căn cứ, số hiệu, mã văn bản nếu kho có).
    pub tac_dong: Vec<(String, String, Option<String>)>,
    /// Lý do thẻ bị ẩn (trống = dùng được).
    pub can_soat: Vec<String>,
}

impl The {
    /// Lý do phải soát lại tính tới ngày `nay`: căn cứ đổi (`can_soat`) và mốc đã qua mà ngày kiểm
    /// còn trước mốc. Trống = thẻ dùng được.
    pub fn ly_do_an(&self, nay: NaiveDate) -> Vec<String> {
        let kiem = ngay(&self.kiem_ngay).ok();
        let mut ra = self.can_soat.clone();
        ra.extend(
            self.moc
                .iter()
                .filter(|m| !m.da_ghi && m.ngay <= nay && kiem.is_none_or(|k| k < m.ngay))
                .map(|m| format!("đã qua mốc {}: {}", m.ngay.format("%d/%m/%Y"), m.viec)),
        );
        ra
    }

    /// Thẻ được hiện vào ngày `nay`: đã duyệt (hoặc `nhap`), đã tới `tu_ngay`, không phải soát lại.
    pub fn hien(&self, nay: NaiveDate, nhap: bool) -> bool {
        (self.duyet || nhap)
            && self.tu_ngay.is_none_or(|d| d <= nay)
            && self.ly_do_an(nay).is_empty()
    }

    /// Mốc rơi vào 30 ngày tới.
    fn moc_sap_toi(&self, nay: NaiveDate) -> impl Iterator<Item = &Moc> {
        self.moc
            .iter()
            .filter(move |m| nay < m.ngay && m.ngay <= nay + Duration::days(NHAC_TRUOC))
    }

    /// Đã quá một quý chưa kiểm lại.
    fn qua_han_kiem(&self, nay: NaiveDate) -> bool {
        ngay(&self.kiem_ngay).map_or(true, |k| nay - k > Duration::days(HAN_KIEM))
    }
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
            "kiem_ngay" => {
                ngay(v)?;
                t.kiem_ngay = v.into();
            }
            "tu_ngay" => t.tu_ngay = Some(ngay(v)?),
            "moc" => {
                let mut p = v.split('|').map(str::trim);
                let n = ngay(p.next().unwrap_or_default())?;
                let viec = p.next().filter(|x| !x.is_empty());
                t.moc.push(Moc {
                    ngay: n,
                    viec: viec
                        .with_context(|| format!("moc cần ngày và việc phải soát: {v}"))?
                        .into(),
                    da_ghi: match p.next() {
                        None => false,
                        Some("da-ghi") => true,
                        Some(x) => bail!("moc: phần thứ ba chỉ là da-ghi, không phải {x}"),
                    },
                });
            }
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
fn soat(t: &mut The, data_root: &Path) -> Vec<String> {
    let mut ra = Vec::new();
    let mut tac_dong = Vec::new();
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
        for q in d.bi_tac_dong.iter().filter(|q| q.loai != "huong_dan") {
            tac_dong.push((c.id.clone(), q.so_ky_hieu.clone(), q.id.clone()));
            if !t.da_xem.contains(&q.so_ky_hieu) {
                ra.push(format!(
                    "{} bị {} tác động, chưa xem",
                    d.so_ky_hieu, q.so_ky_hieu
                ));
            }
        }
    }
    t.tac_dong = tac_dong;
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
                t.can_soat = soat(&mut t, data_root);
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
    let nay = hom_nay();
    ds.iter().filter(move |t| t.hien(nay, nhap))
}

/// Thẻ hợp câu hỏi: đủ mọi nhóm của một luật khớp, không có cụm loại trừ. Nhiều thẻ cùng khớp thì
/// lấy thẻ có luật nhiều nhóm hơn (cụ thể hơn). `nhap` = cho cả bản nháp.
pub fn tim<'a>(ds: &'a [The], q: &str, nhap: bool) -> Option<&'a The> {
    tim_ngay(ds, q, nhap, hom_nay())
}

fn tim_ngay<'a>(ds: &'a [The], q: &str, nhap: bool, nay: NaiveDate) -> Option<&'a The> {
    let cau: String = gap(q)
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let cau = format!(" {} ", cau.split_whitespace().collect::<Vec<_>>().join(" "));
    let co = |c: &String| cau.contains(&format!(" {c} "));
    let mut nhat: Option<(usize, &The)> = None;
    for t in ds {
        if !t.hien(nay, nhap) || t.tru.iter().any(co) {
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

/// Báo cáo soát định kỳ dạng Markdown (thẻ đang ẩn, mốc trong 30 ngày tới, thẻ quá một quý chưa
/// kiểm). Trống khi không có gì phải làm. `ds` là từng nhóm thẻ kèm thư mục của nhóm.
pub fn bao_cao(ds: &[(&str, Vec<The>)], nay: NaiveDate) -> String {
    let moi = |f: &dyn Fn(&The) -> Option<String>| -> String {
        ds.iter()
            .flat_map(|(tm, v)| v.iter().map(move |t| (*tm, t)))
            .filter_map(|(tm, t)| {
                f(t).map(|x| format!("- **{}** (`{tm}/{}.md`): {x}\n", t.tieu_de, t.id))
            })
            .collect()
    };
    let muc = [
        (
            "Đang tạm ẩn hoặc hiện cảnh báo, cần soát lại",
            moi(&|t| {
                let l = t.ly_do_an(nay);
                (!l.is_empty()).then(|| l.join("; "))
            }),
        ),
        (
            "Sắp tới mốc đổi quy định (trong 30 ngày)",
            moi(&|t| {
                let l: Vec<String> = t
                    .moc_sap_toi(nay)
                    .map(|m| {
                        format!(
                            "{} {}{}",
                            m.ngay.format("%d/%m/%Y"),
                            m.viec,
                            if m.da_ghi {
                                " (thẻ đã ghi sẵn, không ẩn)"
                            } else {
                                " (tới ngày mà chưa soát thì thẻ tự ẩn)"
                            }
                        )
                    })
                    .collect();
                (!l.is_empty()).then(|| l.join("; "))
            }),
        ),
        (
            "Đã quá một quý chưa kiểm lại",
            moi(&|t| {
                t.qua_han_kiem(nay)
                    .then(|| format!("kiểm lần cuối ngày {}", t.kiem_ngay))
            }),
        ),
    ];
    muc.iter()
        .filter(|(_, x)| !x.is_empty())
        .map(|(ten, x)| format!("## {ten}\n\n{x}"))
        .collect::<Vec<_>>()
        .join("\n")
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
        assert_eq!(dang_hien(&ds, true).count(), 1);
        ds[0].can_soat.push("đổi".into());
        assert_eq!(dang_hien(&ds, true).count(), 0);
        assert!(tim(&ds, "cách tính lương hưu", true).is_none());
    }

    #[test]
    fn moc_doi_quy_dinh() {
        let d = |s| ngay(s).unwrap();
        let co_moc =
            |m: &str| doc(&MAU.replace("kiem_ngay", &format!("moc: {m}\nkiem_ngay"))).unwrap();
        let ds = vec![co_moc("01/01/2027 | lương mới")];
        let q = "cách tính lương hưu";
        // Trước mốc: vẫn hiện, có nhắc trước 30 ngày. Từ ngày mốc: ẩn.
        assert!(tim_ngay(&ds, q, false, d("31/12/2026")).is_some());
        assert_eq!(ds[0].moc_sap_toi(d("02/12/2026")).count(), 1);
        assert_eq!(ds[0].moc_sap_toi(d("01/12/2026")).count(), 0);
        assert!(tim_ngay(&ds, q, false, d("01/01/2027")).is_none());
        // Đã soát từ ngày mốc trở đi, hoặc thẻ ghi sẵn quy định mới: không ẩn.
        let mut t = ds[0].clone();
        t.kiem_ngay = "01/01/2027".into();
        assert!(t.ly_do_an(d("05/01/2027")).is_empty());
        let t = co_moc("01/01/2027 | lương mới | da-ghi");
        assert!(t.ly_do_an(d("05/01/2027")).is_empty());
        assert!(doc(&MAU.replace("kiem_ngay", "moc: 01/01/2027\nkiem_ngay")).is_err());
        assert!(doc(&MAU.replace("22/12/2026", "2026-12-22")).is_err());
    }

    #[test]
    fn the_cho_ngay_hieu_luc() {
        let d = |s| ngay(s).unwrap();
        let src = MAU.replace("kiem_ngay", "tu_ngay: 01/03/2027\nkiem_ngay");
        let ds = [doc(&src).unwrap()];
        let q = "cách tính lương hưu";
        assert!(tim_ngay(&ds, q, true, d("28/02/2027")).is_none());
        assert!(tim_ngay(&ds, q, false, d("01/03/2027")).is_some());
        // Chưa tới ngày không phải là lỗi cần soát.
        assert!(ds[0].ly_do_an(d("28/02/2027")).is_empty());
    }

    #[test]
    fn bao_cao_dinh_ky() {
        let d = |s| ngay(s).unwrap();
        let nhom = [("data/tra-loi", vec![doc(MAU).unwrap()])];
        assert_eq!(bao_cao(&nhom, d("23/12/2026")), "");
        let quy = bao_cao(&nhom, d("25/03/2027"));
        assert!(quy.contains("quá một quý") && quy.contains("data/tra-loi/luong-huu.md"));
    }

    /// Câu hỏi thường gặp ra đúng thẻ. Mỗi dòng của `tests/tra-loi-khop.tsv`: mã thẻ (hoặc `-` khi
    /// không thẻ nào được hiện), tab, câu hỏi; thêm tab và ngày nếu hỏi vào ngày khác.
    #[test]
    fn cau_hoi_ra_dung_the() {
        let goc = Path::new(env!("CARGO_MANIFEST_DIR"));
        let ds: Vec<The> = cac_file(goc, THU_MUC)
            .iter()
            .map(|p| doc(&fs::read_to_string(p).unwrap()).unwrap())
            .collect();
        let nay = ngay("23/12/2026").unwrap();
        let mut sai = Vec::new();
        for l in fs::read_to_string(goc.join("tests/tra-loi-khop.tsv"))
            .unwrap()
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
        {
            let (can, q) = l.split_once('\t').expect("dòng cần có tab");
            let (q, nay) = q
                .split_once('\t')
                .map_or((q, nay), |(q, d)| (q, ngay(d).unwrap()));
            let ra = tim_ngay(&ds, q, true, nay).map_or("-", |t| t.id.as_str());
            if ra != can {
                sai.push(format!("{q}: ra {ra}, cần {can}"));
            }
        }
        assert!(sai.is_empty(), "{}", sai.join("\n"));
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
