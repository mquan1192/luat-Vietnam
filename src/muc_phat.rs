//! Bảng mức phạt giao thông: tách Nghị định 168/2024/NĐ-CP (đã gộp sửa đổi) thành từng hành vi, kèm
//! mức tiền, trừ điểm, tước giấy phép lái xe và điều khoản làm căn cứ.
//!
//! Mọi con số đọc thẳng từ chữ của nghị định. Khoản nào không đọc được thì `lap` báo lỗi, không ghi
//! ra bảng thiếu. `luat muc-phat` ghi kết quả vào `data/giao-thong/muc-phat.json`.

use crate::build::VanBan;
use crate::hop_nhat::{dan_chieu, gop, Cho, Dieu};
use anyhow::{bail, Context, Result};
use chrono::NaiveDate;
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::OnceLock;

/// Nơi ghi bảng, tính từ thư mục dữ liệu.
pub const FILE: &str = "data/giao-thong/muc-phat.json";
/// Nghị định gốc và các nghị định sửa đổi đã gộp, theo thứ tự ban hành.
const GOC: &str = "congbao-43733";
const SUA: &[&str] = &["congbao-469913"];
/// Các điều quy định hành vi và mức phạt; Điều 53 cho biết điểm nào có hiệu lực muộn hơn.
const HANH_VI: std::ops::RangeInclusive<u32> = 6..=40;
const HIEU_LUC: &str = "53";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Chinh {
    Tien,
    CanhCao,
    TichThu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoaiKem {
    TruDiem,
    TuocGplx,
    TuocKhac,
    TichThu,
    ThuHoi,
    KhacPhuc,
}

/// Hình thức áp dụng thêm: trừ điểm, tước giấy phép, tịch thu, khắc phục hậu quả.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Kem {
    pub loai: LoaiKem,
    /// Số điểm bị trừ, hoặc số tháng ít nhất và nhiều nhất bị tước giấy phép lái xe.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub so: Vec<u32>,
    /// Chỉ áp dụng trong trường hợp nêu ở `chu`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub co_dieu_kien: bool,
    pub chu: String,
    /// Vd. "điểm b khoản 16".
    pub can_cu: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Loi {
    pub dieu: String,
    pub khoan: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub diem: String,
    /// o-to | xe-may | xe-dap | chuyen-dung | nguoi | chu-xe | van-tai | khac
    pub xe: Vec<String>,
    /// Người bị phạt như lời dẫn của khoản (trống = người thực hiện hành vi).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ai: String,
    pub hanh_vi: String,
    pub chinh: Chinh,
    /// Mức tiền với cá nhân (đồng), thấp nhất và cao nhất.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tien: Vec<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tien_to_chuc: Vec<u64>,
    /// Phạt tính trên mỗi người chở quá; số này là tổng mức phạt cao nhất (cá nhân, tổ chức).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub moi_nguoi_toi_da: Vec<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kem: Vec<Kem>,
    /// Số điều của nghị định sửa đổi đã thay hoặc thêm chữ ở điểm, khoản này (trống = bản gốc).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sua: String,
    /// Có hiệu lực muộn hơn nghị định: ngày (nếu nêu rõ) và câu gốc.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tu_ngay: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hieu_luc: String,
}

impl Loi {
    /// Mã dùng làm neo trong trang, vd. "d6-9-b".
    pub fn ma(&self) -> String {
        let d = if self.diem.is_empty() {
            String::new()
        } else {
            format!("-{}", self.diem.replace('đ', "dd"))
        };
        format!("d{}-{}{d}", self.dieu, self.khoan)
    }

    /// Vd. "điểm b khoản 9 Điều 6".
    pub fn can_cu(&self) -> String {
        if self.diem.is_empty() {
            format!("khoản {} Điều {}", self.khoan, self.dieu)
        } else {
            format!("điểm {} khoản {} Điều {}", self.diem, self.khoan, self.dieu)
        }
    }

    pub fn kem_loai(&self, l: LoaiKem) -> impl Iterator<Item = &Kem> {
        self.kem.iter().filter(move |k| k.loai == l)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VanBanNguon {
    pub id: String,
    pub so_ky_hieu: String,
    pub ngay_hieu_luc: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bang {
    pub goc: VanBanNguon,
    pub sua: Vec<VanBanNguon>,
    /// Băm nội dung các văn bản nguồn lúc lập bảng, để biết khi nào phải lập lại.
    pub bam: String,
    pub loi: Vec<Loi>,
}

fn re(o: &'static OnceLock<Regex>, s: &str) -> &'static Regex {
    o.get_or_init(|| Regex::new(s).expect("regex cố định"))
}

fn doc(root: &Path, id: &str) -> Result<VanBan> {
    let p = root.join(format!("data/van-ban/{id}.json"));
    let b = std::fs::read(&p).with_context(|| format!("đọc {}", p.display()))?;
    serde_json::from_slice(&b).with_context(|| format!("đọc {}", p.display()))
}

fn bam(ds: &[&VanBan]) -> String {
    let mut h = Sha256::new();
    for d in ds {
        for n in &d.cau_truc {
            for s in std::iter::once(&n.tieu_de).chain(&n.noi_dung) {
                h.update(s.as_bytes());
                h.update(b"\n");
            }
        }
        h.update(b"\0");
    }
    h.finalize()
        .iter()
        .take(8)
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn hoa(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|a| a.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// Bỏ dấu câu cuối điểm ("...;" hoặc "....").
fn gon(s: &str) -> String {
    s.trim().trim_end_matches([';', '.']).trim_end().to_string()
}

/// Lời dẫn của một khoản có mức phạt.
#[derive(Debug, PartialEq)]
struct LoiDan {
    chinh: Chinh,
    tien: Vec<u64>,
    tien_to_chuc: Vec<u64>,
    moi_nguoi_toi_da: Vec<u64>,
    ai: String,
    /// Hành vi nêu ngay ở lời dẫn (trống khi khoản liệt kê theo điểm).
    hanh_vi: String,
}

fn so(s: &str) -> Result<u64> {
    s.replace('.', "")
        .parse()
        .with_context(|| format!("số tiền {s}"))
}

/// Tách phần sau "đối với" thành người bị phạt và hành vi.
fn ai_va_hanh_vi(s: &str) -> (String, String) {
    static CHIA: OnceLock<Regex> = OnceLock::new();
    static DAU: OnceLock<Regex> = OnceLock::new();
    let s = gon(s);
    let s = s.strip_prefix("là ").unwrap_or(&s);
    if s.contains("một trong các hành vi") {
        let ai = re(
            &CHIA,
            r"\s*(?:khi )?(?:thực hiện |vi phạm )?một trong các hành vi.*$",
        )
        .replace(s, "")
        .trim_end_matches(':')
        .to_string();
        return (ai, String::new());
    }
    // "Quy định tại khoản 12 Điều này mà gây tai nạn" cần giữ chữ "hành vi" đứng trước.
    let hv = |x: &str| {
        if x.starts_with("quy định tại") {
            hoa(&format!("hành vi {x}"))
        } else {
            hoa(x)
        }
    };
    if let Some(m) = re(&DAU, r"^(?:thực hiện )?hành vi(?: vi phạm)?:?\s+").find(s) {
        return (String::new(), hv(&s[m.end()..]));
    }
    let dau = format!(" {s}");
    for (moc, giu) in [
        (" khi giao phương tiện ", "giao phương tiện "),
        (" giao phương tiện hoặc ", "giao phương tiện hoặc "),
        (" tái phạm hành vi ", "tái phạm hành vi "),
        (" thực hiện hành vi vi phạm ", ""),
        (" thực hiện hành vi ", ""),
        (" không thực hiện đúng ", "không thực hiện đúng "),
    ] {
        if let Some((a, b)) = dau.split_once(moc) {
            return (a.trim().to_string(), hv(&format!("{giu}{b}")));
        }
    }
    (String::new(), hoa(s))
}

/// Đọc lời dẫn. None = khoản không đặt mức phạt (hình thức bổ sung, khắc phục, trừ điểm...).
fn loi_dan(chu: &str) -> Result<Option<LoiDan>> {
    static TIEN: OnceLock<Regex> = OnceLock::new();
    static TC: OnceLock<Regex> = OnceLock::new();
    const NGUOI: &str = r"(?: trên mỗi người vượt quá quy định được phép chở của phương tiện nhưng tổng mức phạt tiền tối đa không vượt quá ([\d.]+) đồng)?";
    let mut l = LoiDan {
        chinh: Chinh::Tien,
        tien: vec![],
        tien_to_chuc: vec![],
        moi_nguoi_toi_da: vec![],
        ai: String::new(),
        hanh_vi: String::new(),
    };
    if chu.starts_with("Ngoài việc ") {
        return Ok(None);
    }
    if let Some(r) = chu
        .strip_prefix("Phạt cảnh cáo đối với ")
        .or_else(|| chu.strip_prefix("Phạt cảnh cáo "))
    {
        l.chinh = Chinh::CanhCao;
        (l.ai, l.hanh_vi) = ai_va_hanh_vi(r);
        return Ok(Some(l));
    }
    if let Some(r) = chu.strip_prefix("Tịch thu phương tiện đối với ") {
        l.chinh = Chinh::TichThu;
        (l.ai, l.hanh_vi) = ai_va_hanh_vi(r);
        return Ok(Some(l));
    }
    let r = TIEN.get_or_init(|| {
        Regex::new(&format!(
            r"^Phạt tiền từ ([\d.]+) đồng đến ([\d.]+) đồng{NGUOI} đối với "
        ))
        .expect("regex cố định")
    });
    let Some(c) = r.captures(chu) else {
        bail!("không đọc được mức phạt: {chu}");
    };
    l.tien = vec![so(&c[1])?, so(&c[2])?];
    if let Some(m) = c.get(3) {
        l.moi_nguoi_toi_da.push(so(m.as_str())?);
    }
    let sau = &chu[c.get(0).map_or(0, |m| m.end())..];
    let r = TC.get_or_init(|| {
        Regex::new(&format!(
            r"^(chủ phương tiện là )?cá nhân, từ ([\d.]+)(?: đồng)? đến ([\d.]+) đồng{NGUOI} đối với (?:chủ phương tiện là )?tổ chức "
        ))
        .expect("regex cố định")
    });
    if let Some(c) = r.captures(sau) {
        l.tien_to_chuc = vec![so(&c[2])?, so(&c[3])?];
        if let Some(m) = c.get(4) {
            l.moi_nguoi_toi_da.push(so(m.as_str())?);
        }
        let (ai, hv) = ai_va_hanh_vi(&format!(" {}", &sau[c.get(0).map_or(0, |m| m.end())..]));
        l.ai = match ai.trim() {
            "" if c.get(1).is_some() => "chủ phương tiện là cá nhân, tổ chức".into(),
            "" => "cá nhân, tổ chức".into(),
            a if a.starts_with("chủ ") => a.to_string(),
            a => format!("cá nhân, tổ chức {}", a.trim_start_matches("là ")),
        };
        l.hanh_vi = hv;
    } else {
        if sau.contains("đối với tổ chức") || sau.contains("trên mỗi người") {
            bail!("còn mức phạt chưa đọc: {chu}");
        }
        (l.ai, l.hanh_vi) = ai_va_hanh_vi(sau);
    }
    if l.tien[0] >= l.tien[1] || (l.tien_to_chuc.len() == 2 && l.tien_to_chuc[0] < l.tien[0]) {
        bail!("mức phạt vô lý: {chu}");
    }
    Ok(Some(l))
}

/// Đọc một câu hình thức bổ sung: các hành vi bị áp dụng và nội dung áp dụng.
fn cau_kem(cau: &str, dieu: &str, can_cu: &str) -> Result<(Vec<Cho>, Kem)> {
    static NOI: OnceLock<Regex> = OnceLock::new();
    static NGOAC: OnceLock<Regex> = OnceLock::new();
    static DIEM: OnceLock<Regex> = OnceLock::new();
    static THANG: OnceLock<Regex> = OnceLock::new();
    let c = re(
        &NOI,
        r"quy định tại ((?:(?:điểm|khoản|Điều)\s+[^\s,;]+(?:\s*\([^)]*\))?[,;]?\s*)+)",
    )
    .captures(cau)
    .with_context(|| format!("câu không nêu hành vi: {cau}"))?;
    let noi = &c[1];
    let ngoac: Vec<&str> = re(&NGOAC, r"\(([^)]*)\)")
        .captures_iter(noi)
        .filter_map(|c| c.get(1).map(|m| m.as_str()))
        .collect();
    let sach = NGOAC.get().map_or(noi.into(), |r| r.replace_all(noi, ""));
    let cho = dan_chieu(&sach, dieu, "");
    let sau = gon(&cau[c.get(0).map_or(0, |m| m.end())..]);
    let sau = sau.strip_prefix("của Nghị định này ").unwrap_or(&sau);
    let (loai, so) = if let Some(d) =
        re(&DIEM, r"trừ điểm giấy phép lái xe.*?\b(\d{2}) điểm").captures(sau)
    {
        (LoaiKem::TruDiem, vec![d[1].parse()?])
    } else if let Some(t) = re(
        &THANG,
        r"tước quyền sử dụng giấy phép lái xe từ (\d+) tháng đến (\d+) tháng",
    )
    .captures(sau)
    {
        (LoaiKem::TuocGplx, vec![t[1].parse()?, t[2].parse()?])
    } else if let Some((_, l)) = [
        ("tước quyền sử dụng", LoaiKem::TuocKhac),
        ("đình chỉ", LoaiKem::TuocKhac),
        ("tịch thu", LoaiKem::TichThu),
        ("thu hồi", LoaiKem::ThuHoi),
        ("buộc", LoaiKem::KhacPhuc),
        ("khôi phục", LoaiKem::KhacPhuc),
    ]
    .into_iter()
    .filter_map(|(k, l)| sau.find(k).map(|i| (i, l)))
    .min_by_key(|x| x.0)
    {
        // Câu nêu nhiều hình thức: xếp theo hình thức nêu trước, chữ đầy đủ nằm ở `chu`.
        (l, vec![])
    } else {
        bail!("không rõ hình thức bổ sung: {cau}");
    };
    let chu = ngoac.iter().map(|n| format!("({n}) ")).collect::<String>() + sau;
    Ok((
        cho,
        Kem {
            loai,
            so,
            co_dieu_kien: ["trường hợp", "nếu ", "(khi "]
                .iter()
                .any(|x| chu.contains(x) || cau[..c.get(0).map_or(0, |m| m.start())].contains(x)),
            chu: hoa(&chu),
            can_cu: can_cu.to_string(),
        },
    ))
}

/// Nhóm xe, người theo điều và chữ của khoản, điểm.
fn nhom_xe(dieu: u32, ai: &str, hanh_vi: &str) -> Vec<String> {
    let s = format!("{ai} {hanh_vi}").to_lowercase();
    let co = |k: &str| s.contains(k);
    let mut v: Vec<&str> = Vec::new();
    match dieu {
        6 | 13 | 17 | 20..=25 | 27..=30 | 34 | 37 => v.push("o-to"),
        7 | 14 => v.push("xe-may"),
        8 | 16 | 19 => v.push("chuyen-dung"),
        9 | 15 => v.push("xe-dap"),
        10 | 11 | 33 => v.push("nguoi"),
        26 => v.push("van-tai"),
        31 | 39 | 40 => v.push("khac"),
        _ => {
            if co("xe mô tô") || co("xe gắn máy") || co("ô tô, mô tô") {
                v.push("xe-may");
            }
            if co("xe ô tô") {
                v.push("o-to");
            }
            if co("xe đạp") || co("xe thô sơ") {
                v.push("xe-dap");
            }
            if co("xe máy chuyên dùng") {
                v.push("chuyen-dung");
            }
            if dieu == 32 {
                if v.is_empty() {
                    v.push("o-to");
                }
                v.push("chu-xe");
            }
            if dieu == 36 && v.is_empty() {
                v.extend(["xe-may", "xe-dap"]);
            }
            if dieu == 12 {
                v.push("nguoi");
            }
            if dieu == 38 && v.is_empty() {
                v.extend(["o-to", "xe-may"]);
            }
            if v.is_empty() {
                v.push("nguoi");
            }
        }
    }
    v.into_iter().map(String::from).collect()
}

/// Các chỗ có hiệu lực riêng, ngày (nếu nêu rõ) và câu gốc.
type HieuLuc = (Vec<Cho>, Option<NaiveDate>, String);

/// Các điểm có hiệu lực muộn hơn, đọc từ điều hiệu lực thi hành.
fn hieu_luc_rieng(d: &Dieu) -> Result<Vec<HieuLuc>> {
    static R: OnceLock<Regex> = OnceLock::new();
    static NGAY: OnceLock<Regex> = OnceLock::new();
    let r = re(
        &R,
        r"[Qq]uy định[^;]*? tại ((?:điểm|khoản) .+?) của Nghị định này có hiệu lực thi hành ([^;]+)",
    );
    let mut ra = Vec::new();
    for k in d.khoan.iter().filter(|k| k.so != "1") {
        // Dấu chấm phẩy vừa ngăn các vế vừa nằm trong cụm dẫn chiếu: tách theo chữ "quy định" đứng
        // sau dấu chấm phẩy.
        for ve in k.chu.replace("; quy định", "\n quy định").lines() {
            let ve = gon(ve.trim());
            let ve1 = ve.replace(';', "\u{1}");
            let c = r
                .captures(&ve1)
                .with_context(|| format!("không đọc được hiệu lực riêng: {ve}"))?;
            let ngay = re(&NGAY, r"ngày (\d+) tháng (\d+) năm (\d{4})")
                .captures(&c[2])
                .map(|n| -> Result<NaiveDate> {
                    NaiveDate::from_ymd_opt(n[3].parse()?, n[2].parse()?, n[1].parse()?)
                        .context("ngày hiệu lực sai")
                })
                .transpose()?;
            ra.push((
                dan_chieu(&c[1].replace('\u{1}', ";"), "", ""),
                ngay,
                hoa(&ve),
            ));
        }
    }
    Ok(ra)
}

/// Lập bảng từ các điều đã gộp.
fn lap_loi(ds: &[Dieu]) -> Result<Vec<Loi>> {
    let mut loi: Vec<Loi> = Vec::new();
    let mut kem: Vec<(Vec<Cho>, Kem)> = Vec::new();
    for d in ds.iter().filter(|d| d.so != HIEU_LUC) {
        let n: u32 = d.so.parse().context("số điều")?;
        for k in &d.khoan {
            let o = || format!("khoản {} Điều {}", k.so, d.so);
            // Dẫn chiếu sang Điều 6, không đặt mức phạt riêng.
            if (d.so.as_str(), k.so.as_str()) == ("39", "8") {
                continue;
            }
            let Some(l) = loi_dan(&k.chu).with_context(o)? else {
                let cac: Vec<(String, String)> = if k.diem.is_empty() {
                    vec![(k.chu.clone(), format!("khoản {}", k.so))]
                } else {
                    k.diem
                        .iter()
                        .map(|x| (x.chu.clone(), format!("điểm {} khoản {}", x.so, k.so)))
                        .collect()
                };
                for (chu, cc) in cac {
                    let cc = format!("{cc} Điều {}", d.so);
                    for cau in chu.replace(". Thực hiện", ".\nThực hiện").lines() {
                        kem.push(cau_kem(cau, &d.so, &cc).with_context(o)?);
                    }
                }
                continue;
            };
            let mut them = |diem: &str, hanh_vi: String, sua: &str| {
                loi.push(Loi {
                    dieu: d.so.clone(),
                    khoan: k.so.clone(),
                    diem: diem.into(),
                    xe: nhom_xe(n, &l.ai, &hanh_vi),
                    ai: l.ai.clone(),
                    hanh_vi,
                    chinh: l.chinh,
                    tien: l.tien.clone(),
                    tien_to_chuc: l.tien_to_chuc.clone(),
                    moi_nguoi_toi_da: l.moi_nguoi_toi_da.clone(),
                    kem: vec![],
                    sua: sua.into(),
                    tu_ngay: None,
                    hieu_luc: String::new(),
                });
            };
            if k.diem.is_empty() {
                if l.hanh_vi.is_empty() {
                    bail!("{}: không có hành vi", o());
                }
                them("", l.hanh_vi.clone(), &k.sua);
            } else {
                for x in &k.diem {
                    them(
                        &x.so,
                        gon(&x.chu),
                        if x.sua.is_empty() { &k.sua } else { &x.sua },
                    );
                }
            }
        }
    }
    let trung = |l: &Loi, c: &Cho| {
        l.dieu == c.dieu && l.khoan == c.khoan && (c.diem.is_empty() || c.diem == l.diem)
    };
    for (cho, k) in kem {
        for c in &cho {
            let mut co = false;
            for l in loi.iter_mut().filter(|l| trung(l, c)) {
                co = true;
                if !l.kem.contains(&k) {
                    l.kem.push(k.clone());
                }
            }
            if !co {
                bail!(
                    "{}: dẫn tới điểm {} khoản {} Điều {} không có",
                    k.can_cu,
                    c.diem,
                    c.khoan,
                    c.dieu
                );
            }
        }
    }
    let hl = ds
        .iter()
        .find(|d| d.so == HIEU_LUC)
        .context("thiếu điều hiệu lực")?;
    for (cho, ngay, chu) in hieu_luc_rieng(hl)? {
        for c in &cho {
            let mut co = false;
            for l in loi.iter_mut().filter(|l| trung(l, c)) {
                co = true;
                l.tu_ngay = ngay;
                l.hieu_luc = chu.clone();
            }
            if !co {
                bail!("điều hiệu lực dẫn tới chỗ không có: {chu}");
            }
        }
    }
    Ok(loi)
}

/// Lập bảng mức phạt từ các văn bản trong kho.
pub fn lap(root: &Path) -> Result<Bang> {
    let goc = doc(root, GOC)?;
    let sua: Vec<VanBan> = SUA.iter().map(|id| doc(root, id)).collect::<Result<_>>()?;
    let [s] = sua.as_slice() else {
        bail!("mới hỗ trợ gộp một nghị định sửa đổi");
    };
    let ds = gop(&goc.cau_truc, &s.cau_truc, &|d: &str| {
        d == HIEU_LUC || d.parse().is_ok_and(|n| HANH_VI.contains(&n))
    })
    .with_context(|| format!("gộp {} vào {}", s.so_ky_hieu, goc.so_ky_hieu))?;
    let nguon = |d: &VanBan| VanBanNguon {
        id: d.id.clone(),
        so_ky_hieu: d.so_ky_hieu.clone(),
        ngay_hieu_luc: d.ngay_hieu_luc,
    };
    Ok(Bang {
        goc: nguon(&goc),
        sua: sua.iter().map(nguon).collect(),
        bam: bam(&[&goc, s]),
        loi: lap_loi(&ds)?,
    })
}

/// Lập bảng rồi ghi vào `FILE`. Trả số hành vi.
pub fn ghi(root: &Path) -> Result<usize> {
    let b = lap(root)?;
    let p = root.join(FILE);
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(&p, serde_json::to_string_pretty(&b)? + "\n")?;
    Ok(b.loi.len())
}

/// Đọc bảng cho web, kèm các lý do bảng có thể đã cũ (trống = khớp với kho).
pub fn nap(root: &Path) -> Result<(Bang, Vec<String>)> {
    let p = root.join(FILE);
    let b: Bang = serde_json::from_slice(&std::fs::read(&p)?)
        .with_context(|| format!("đọc {}", p.display()))?;
    let mut cu = Vec::new();
    let goc = doc(root, &b.goc.id)?;
    let sua: Vec<VanBan> = b
        .sua
        .iter()
        .map(|s| doc(root, &s.id))
        .collect::<Result<_>>()?;
    let mut ds = vec![&goc];
    ds.extend(&sua);
    if bam(&ds) != b.bam {
        cu.push("nội dung nghị định trong kho đã đổi sau khi lập bảng".to_string());
    }
    if goc.tinh_trang == "het_hieu_luc" {
        cu.push(format!("Nghị định {} đã hết hiệu lực", goc.so_ky_hieu));
    }
    for q in &goc.bi_tac_dong {
        if q.loai != "huong_dan" && !b.sua.iter().any(|s| s.so_ky_hieu == q.so_ky_hieu) {
            cu.push(format!(
                "Nghị định {} đã bị {} sửa đổi hoặc thay thế, bảng chưa gộp",
                goc.so_ky_hieu, q.so_ky_hieu
            ));
        }
    }
    Ok((b, cu))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_loi_dan() {
        let l = loi_dan("Phạt tiền từ 4.000.000 đồng đến 6.000.000 đồng đối với người điều khiển xe thực hiện một trong các hành vi vi phạm sau đây:")
            .unwrap()
            .unwrap();
        assert_eq!(l.tien, [4_000_000, 6_000_000]);
        assert!(l.hanh_vi.is_empty());
        assert!(loi_dan("Ngoài việc bị phạt tiền").unwrap().is_none());
        assert!(loi_dan("Phạt tiền 5 triệu đồng").is_err());
        // Mức thấp nhất không được lớn hơn mức cao nhất.
        assert!(
            loi_dan("Phạt tiền từ 6.000.000 đồng đến 4.000.000 đồng đối với hành vi x").is_err()
        );
    }

    /// Các mức đã đọc tận mắt trong Nghị định 168/2024/NĐ-CP.
    #[test]
    fn muc_da_doi_chieu() {
        let (b, _) = nap(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
        for (ma, tien, tru) in [
            ("d6-9-b", [18_000_000, 20_000_000], Some(4)),
            ("d7-7-c", [4_000_000, 6_000_000], Some(4)),
            ("d20-8a", [12_000_000, 14_000_000], Some(6)),
        ] {
            let l = b.loi.iter().find(|l| l.ma() == ma).unwrap();
            assert_eq!(l.tien, tien, "{ma}");
            let so = l.kem_loai(LoaiKem::TruDiem).next().map(|k| k.so[0]);
            assert_eq!(so, tru, "{ma}");
        }
    }
}
