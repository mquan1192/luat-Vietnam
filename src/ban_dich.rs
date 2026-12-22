//! Bản dịch tham khảo tiếng Anh, tiếng Nhật của luật Việt Nam (`data/ban-dich/<mã văn bản>.txt`).
//!
//! Tiếng Việt là bản gốc. Mỗi điều ghi kèm dấu của nguyên văn lúc dịch: nguyên văn trong kho đổi
//! thì dấu lệch và trang báo bản dịch đã cũ. Cách viết và soát: docs/BAN_DICH.md.

use crate::build::VanBan;
use crate::store::sha256_hex;
use crate::structure::{Kind, Node};
use anyhow::{bail, ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub const DIR: &str = "data/ban-dich";

/// Nhóm chủ đề, theo thứ tự hiện trên trang.
pub const NHOM: [(&str, &str); 4] = [
    ("lao-dong", "Lao động, bảo hiểm xã hội"),
    ("cu-tru", "Nhập cảnh, thị thực, cư trú"),
    ("doanh-nghiep", "Doanh nghiệp, đầu tư"),
    ("thue", "Thuế"),
];

/// Bản dịch theo thứ tiếng: `[Anh, Nhật]`.
pub type Hai<T> = [T; 2];

#[derive(Debug, Default, Clone)]
pub struct Dieu {
    pub so: String,
    /// Dấu của nguyên văn lúc dịch; rỗng = chưa ghi.
    pub dau: String,
    pub ten: Hai<String>,
    /// Lưu ý riêng của điều, như khoản được luật sau bổ sung mà nguyên văn ở đây chưa có.
    pub luu_y: Hai<String>,
    /// Số thứ tự dòng trong `noi_dung` (từ 1) và chữ đã dịch.
    pub dong: Hai<BTreeMap<usize, String>>,
}

#[derive(Debug, Default, Clone)]
pub struct Van {
    pub id: String,
    pub nhom: String,
    pub ten: Hai<String>,
    pub dieu: Vec<Dieu>,
}

impl Van {
    pub fn tim(&self, so: &str) -> Option<&Dieu> {
        self.dieu.iter().find(|d| d.so == so)
    }
}

/// Dấu của một điều trong kho: đổi khi tên điều hoặc nội dung đổi.
pub fn dau(n: &Node) -> String {
    let s = format!("{}\n{}", n.tieu_de, n.noi_dung.join("\n"));
    sha256_hex(s.as_bytes())[..12].to_string()
}

fn cap(c: char) -> Option<usize> {
    match c {
        'e' => Some(0),
        'j' => Some(1),
        _ => None,
    }
}

/// Đọc một file bản dịch.
///
/// ```text
/// = nhom lao-dong
/// = e Labour Code
/// = j 労働法典
/// @ 24 1a2b3c4d5e6f
/// #e Probation
/// #j 試用
/// !e lưu ý riêng của điều, tiếng Anh (không bắt buộc)
/// !j lưu ý riêng của điều, tiếng Nhật
/// 1e dòng thứ nhất của điều, tiếng Anh (không ghi "1.", "a)" ở đầu dòng)
/// 1j dòng thứ nhất của điều, tiếng Nhật
/// ```
pub fn doc(id: &str, s: &str) -> Result<Van> {
    let mut v = Van {
        id: id.into(),
        ..Default::default()
    };
    for (i, l) in s.lines().enumerate() {
        let (l, n) = (l.trim(), i + 1);
        if l.is_empty() || l.starts_with("//") {
            continue;
        }
        let (k, chu) = l
            .split_once(' ')
            .map(|(k, c)| (k, c.trim()))
            .with_context(|| format!("dòng {n}: không đọc được"))?;
        match k {
            "=" => {
                let (k, chu) = chu
                    .split_once(' ')
                    .with_context(|| format!("dòng {n}: thiếu nội dung"))?;
                match k {
                    "nhom" => v.nhom = chu.trim().into(),
                    "e" => v.ten[0] = chu.trim().into(),
                    "j" => v.ten[1] = chu.trim().into(),
                    _ => bail!("dòng {n}: không hiểu \"= {k}\""),
                }
            }
            "@" => {
                let mut p = chu.split_whitespace();
                let so = p.next().unwrap_or("").to_string();
                ensure!(v.tim(&so).is_none(), "dòng {n}: dịch hai lần điều {so}");
                v.dieu.push(Dieu {
                    so,
                    dau: p.next().unwrap_or("").into(),
                    ..Default::default()
                });
            }
            _ => {
                let d = v
                    .dieu
                    .last_mut()
                    .with_context(|| format!("dòng {n}: chưa mở điều nào"))?;
                let t = k
                    .chars()
                    .last()
                    .and_then(cap)
                    .with_context(|| format!("dòng {n}: thiếu chữ e hoặc j"))?;
                let so = &k[..k.len() - 1];
                if so == "#" {
                    d.ten[t] = chu.into();
                } else if so == "!" {
                    d.luu_y[t] = chu.into();
                } else {
                    let so: usize = so
                        .parse()
                        .with_context(|| format!("dòng {n}: số dòng sai"))?;
                    if d.dong[t].insert(so, chu.into()).is_some() {
                        bail!("dòng {n}: dịch hai lần dòng {k}");
                    }
                }
            }
        }
    }
    ensure!(
        NHOM.iter().any(|(k, _)| *k == v.nhom),
        "nhóm lạ: \"{}\"",
        v.nhom
    );
    Ok(v)
}

/// Mọi bản dịch trong kho, xếp theo mã văn bản. Không có thư mục thì trả danh sách rỗng.
pub fn doc_het(root: &Path) -> Result<Vec<Van>> {
    let Ok(rd) = std::fs::read_dir(root.join(DIR)) else {
        return Ok(vec![]);
    };
    let mut out = vec![];
    for e in rd {
        let p = e?.path();
        if p.extension().is_none_or(|x| x != "txt") {
            continue;
        }
        let id = p.file_stem().unwrap_or_default().to_string_lossy();
        let s = std::fs::read_to_string(&p)?;
        out.push(doc(&id, &s).with_context(|| format!("đọc {}", p.display()))?);
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}

fn nguyen_van(root: &Path, id: &str) -> Result<VanBan> {
    let p = root.join("data/van-ban").join(format!("{id}.json"));
    let s = std::fs::read_to_string(&p).with_context(|| format!("đọc {}", p.display()))?;
    Ok(serde_json::from_str(&s)?)
}

fn dieu_goc<'a>(d: &'a VanBan, so: &str) -> Option<&'a Node> {
    d.cau_truc
        .iter()
        .find(|n| n.kind == Kind::Dieu && n.so == so)
}

/// Ghi dấu nguyên văn cho các điều chưa có dấu; trả số điều đã ghi.
pub fn ghi_dau(root: &Path) -> Result<usize> {
    let mut tong = 0;
    for v in doc_het(root)? {
        let g = nguyen_van(root, &v.id)?;
        let p = root.join(DIR).join(format!("{}.txt", v.id));
        let mut out = String::new();
        for l in std::fs::read_to_string(&p)?.lines() {
            let mut p = l.strip_prefix("@ ").unwrap_or("").split_whitespace();
            match (p.next(), p.next()) {
                (Some(so), None) => {
                    let n = dieu_goc(&g, so)
                        .with_context(|| format!("{}: không có Điều {so}", v.id))?;
                    out.push_str(&format!("@ {so} {}\n", dau(n)));
                    tong += 1;
                }
                _ => {
                    out.push_str(l);
                    out.push('\n');
                }
            }
        }
        std::fs::write(&p, out)?;
    }
    Ok(tong)
}

/// Đơn vị đứng ngay sau số, và số nhân của nó.
const DON_VI: [(&str, u64); 7] = [
    ("tỷ", 1_000_000_000),
    ("triệu", 1_000_000),
    ("nghìn", 1_000),
    ("billion", 1_000_000_000),
    ("million", 1_000_000),
    ("億", 100_000_000),
    ("万", 10_000),
];

fn re_so() -> &'static regex::Regex {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"\d+(?:[.,]\d+)*").unwrap())
}

/// Giá trị (tính theo phần trăm) của các số viết bằng chữ số trong câu, để so được "15,5 triệu"
/// với "15.5 million" và "1,550万", "1.200" với "1,200", "02" với "2".
fn cac_so(s: &str) -> BTreeSet<u64> {
    re_so()
        .find_iter(s)
        .map(|m| {
            let t = m.as_str();
            // Dấu cuối cùng có đúng ba chữ số theo sau là dấu ngăn hàng nghìn, không thì là phần lẻ.
            let (nguyen, le) = match t.rfind(['.', ',']) {
                Some(p) if t.len() - p - 1 != 3 => (&t[..p], &t[p + 1..]),
                _ => (t, ""),
            };
            let nguyen: String = nguyen.chars().filter(char::is_ascii_digit).collect();
            let le: u64 = format!("{le:0<2}")[..2].parse().unwrap_or(0);
            let v = nguyen.parse::<u64>().unwrap_or(0) * 100 + le;
            let sau = s[m.end()..].trim_start();
            let nhan = DON_VI
                .iter()
                .find(|(d, _)| sau.starts_with(d))
                .map_or(1, |x| x.1);
            v.saturating_mul(nhan)
        })
        .collect()
}

const THANG: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Số có ở nguyên văn mà bản dịch thiếu.
fn thieu_so(goc: &str, dich: &str) -> Vec<String> {
    let mut co = cac_so(dich);
    for (i, t) in THANG.iter().enumerate() {
        if dich.contains(t) {
            co.insert((i as u64 + 1) * 100);
        }
    }
    cac_so(goc)
        .difference(&co)
        .map(|v| match v % 100 {
            0 => (v / 100).to_string(),
            le => format!("{},{le:02}", v / 100),
        })
        .collect()
}

#[derive(Debug, Default)]
pub struct KetQua {
    pub loi: Vec<String>,
    pub cu: Vec<String>,
    pub van_ban: usize,
    pub dieu: usize,
}

/// Soát mọi bản dịch với nguyên văn: đủ dòng ở cả hai thứ tiếng, đủ số, dấu còn khớp.
pub fn soat(root: &Path) -> Result<KetQua> {
    let mut k = KetQua::default();
    for v in doc_het(root)? {
        k.van_ban += 1;
        let g = nguyen_van(root, &v.id)?;
        if v.ten.iter().any(String::is_empty) {
            k.loi.push(format!("{}: thiếu tên văn bản", v.id));
        }
        for d in &v.dieu {
            k.dieu += 1;
            let o = format!("{} Điều {}", v.id, d.so);
            let Some(n) = dieu_goc(&g, &d.so) else {
                k.loi.push(format!("{o}: không có trong nguyên văn"));
                continue;
            };
            if d.dau.is_empty() {
                k.loi.push(format!("{o}: chưa ghi dấu nguyên văn"));
            } else if d.dau != dau(n) {
                k.cu.push(o.clone());
                continue;
            }
            for (t, nn) in ["Anh", "Nhật"].iter().enumerate() {
                if d.ten[t].is_empty() && !n.tieu_de.is_empty() {
                    k.loi.push(format!("{o}: thiếu tên điều tiếng {nn}"));
                }
                for (i, goc) in n.noi_dung.iter().enumerate() {
                    let Some(x) = d.dong[t].get(&(i + 1)) else {
                        k.loi.push(format!("{o}: thiếu dòng {} tiếng {nn}", i + 1));
                        continue;
                    };
                    if goc.matches('|').count() != x.matches('|').count() {
                        k.loi
                            .push(format!("{o}: dòng {} tiếng {nn} lệch số ô", i + 1));
                    }
                    let goc = match crate::web::html::dong_loai(goc) {
                        crate::web::html::Dong::Khoan(_, r) => r,
                        _ => goc,
                    };
                    let thieu = thieu_so(goc, x);
                    if !thieu.is_empty() {
                        k.loi.push(format!(
                            "{o}: dòng {} tiếng {nn} thiếu số {}",
                            i + 1,
                            thieu.join(", ")
                        ));
                    }
                }
                if let Some(x) = d.dong[t].keys().find(|x| **x > n.noi_dung.len()) {
                    k.loi.push(format!("{o}: thừa dòng {x} tiếng {nn}"));
                }
            }
        }
    }
    Ok(k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_file() {
        let v = doc(
            "x-1",
            "= nhom thue\n= e Tax Law\n= j 税法\n@ 9 abc\n#e Rates\n#j 税率\n1e One\n1j 一\n",
        )
        .unwrap();
        assert_eq!(v.ten[1], "税法");
        assert_eq!(v.tim("9").unwrap().dong[0][&1], "One");
        assert!(doc("x", "= nhom la\n").is_err());
        assert!(doc("x", "= nhom thue\n@ 1\n1e a\n1e b\n").is_err());
        assert!(doc("x", "= nhom thue\n1e a\n").is_err());
    }

    #[test]
    fn so_sanh_so() {
        assert!(thieu_so("15.500.000 đồng, 02 năm", "VND 15,500,000 for 2 years").is_empty());
        assert!(thieu_so("ngày 01 tháng 7 năm 2026", "July 1, 2026").is_empty());
        assert!(thieu_so("15,5 triệu đồng/tháng", "VND 15.5 million").is_empty());
        assert!(thieu_so("15,5 triệu đồng/tháng", "1,550万ドン").is_empty());
        assert!(thieu_so("từ 03 tỷ đồng", "30億ドン").is_empty());
        assert_eq!(thieu_so("từ 03 tỷ đồng", "3億ドン"), ["3000000000"]);
        assert_eq!(thieu_so("60 ngày", "sixty days"), ["60"]);
    }

    /// Bản dịch trong repo đủ dòng, đủ số và khớp nguyên văn trong kho.
    #[test]
    fn ban_dich_trong_kho() {
        let k = soat(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
        assert!(k.loi.is_empty(), "{}", k.loi.join("\n"));
    }
}
