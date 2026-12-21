//! Thêm dấu cho câu gõ không dấu ("dieu kien ket hon" → "điều kiện kết hôn").
//!
//! Bảng thống kê lấy từ chính kho văn bản: mỗi âm tiết không dấu có tối đa `UNG_VIEN` cách viết
//! có dấu hay gặp nhất, cùng số lần hai âm tiết có dấu đứng liền nhau. Câu gõ không dấu được chọn
//! cách viết có xác suất cao nhất theo cặp âm tiết (Viterbi, lùi về một âm tiết khi cặp chưa gặp).
//! Không cần mô hình, chạy dưới 1 ms. Bảng ghi ở `<chỉ mục>/them-dau.tsv`, dựng lại khi thiếu.

use anyhow::{Context, Result};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use unicode_normalization::UnicodeNormalization;

use super::tu_dien::gap;
use crate::build::VanBan;

/// Tên file bảng trong thư mục chỉ mục.
pub const FILE: &str = "them-dau.tsv";
/// Số cách viết có dấu giữ cho mỗi âm tiết không dấu.
const UNG_VIEN: usize = 8;
/// Âm tiết, cặp âm tiết gặp ít hơn chừng này lần thì bỏ (phần lớn là lỗi OCR).
const TOI_THIEU: u32 = 3;
/// Hệ số lùi khi cặp âm tiết chưa gặp ("stupid backoff").
const LUI: f64 = 0.4;

/// Bảng thêm dấu.
#[derive(Default)]
pub struct ThemDau {
    tu: Vec<String>,
    dem: Vec<u32>,
    /// Âm tiết không dấu → các cách viết có dấu (vị trí trong `tu`), hay gặp trước.
    ung_vien: HashMap<String, Vec<u32>>,
    cap: HashMap<(u32, u32), u32>,
    tong: f64,
}

/// Các đoạn câu (tách ở dấu câu, chữ số) thành âm tiết chữ thường có dấu.
fn cac_cum(s: &str) -> impl Iterator<Item = Vec<String>> + '_ {
    s.split(|c: char| !(c.is_alphabetic() || c.is_whitespace()))
        .map(|cum| {
            cum.split_whitespace()
                .map(|w| w.nfc().collect::<String>().to_lowercase())
                .collect::<Vec<_>>()
        })
        .filter(|v| !v.is_empty())
}

/// Các dòng chữ của một văn bản dùng để đếm: trích yếu, tên và nội dung mọi phần.
pub fn van_cua(d: &VanBan) -> Vec<String> {
    std::iter::once(d.trich_yeu.clone())
        .chain(
            d.cau_truc
                .iter()
                .flat_map(|n| std::iter::once(n.tieu_de.clone()).chain(n.noi_dung.iter().cloned())),
        )
        .collect()
}

impl ThemDau {
    /// Đếm trên các dòng chữ `doc(i)` của từng văn bản (hai lượt: âm tiết rồi cặp âm tiết, để
    /// giữ RAM thấp).
    pub fn dung<F>(so_vb: usize, doc: F) -> Result<Self>
    where
        F: Fn(usize) -> Result<Vec<String>>,
    {
        let mut dem1: HashMap<String, u32> = HashMap::new();
        for i in 0..so_vb {
            for t in doc(i)? {
                for cum in cac_cum(&t) {
                    for w in cum {
                        *dem1.entry(w).or_default() += 1;
                    }
                }
            }
        }
        let mut theo_gap: HashMap<String, Vec<(u32, String)>> = HashMap::new();
        for (w, c) in dem1 {
            if c >= TOI_THIEU {
                theo_gap.entry(gap(&w)).or_default().push((c, w));
            }
        }
        let mut bang = ThemDau::default();
        let mut so: HashMap<String, u32> = HashMap::new();
        let mut khoa: Vec<_> = theo_gap.into_iter().collect();
        khoa.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        for (g, mut ds) in khoa {
            ds.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            ds.truncate(UNG_VIEN);
            let mut v = Vec::with_capacity(ds.len());
            for (c, w) in ds {
                let id = bang.tu.len() as u32;
                bang.tu.push(w.clone());
                bang.dem.push(c);
                bang.tong += c as f64;
                so.insert(w, id);
                v.push(id);
            }
            bang.ung_vien.insert(g, v);
        }
        for i in 0..so_vb {
            for t in doc(i)? {
                for cum in cac_cum(&t) {
                    let ids: Vec<Option<u32>> = cum.iter().map(|w| so.get(w).copied()).collect();
                    for p in ids.windows(2) {
                        if let (Some(a), Some(b)) = (p[0], p[1]) {
                            *bang.cap.entry((a, b)).or_default() += 1;
                        }
                    }
                }
            }
        }
        bang.cap.retain(|_, c| *c >= TOI_THIEU);
        Ok(bang)
    }

    /// Ghi bảng: dòng `t<TAB>âm tiết<TAB>số lần`, rồi `c<TAB>vị trí 1<TAB>vị trí 2<TAB>số lần`.
    pub fn ghi(&self, path: &Path) -> Result<()> {
        let tam = path.with_extension("tam");
        let mut f = std::io::BufWriter::new(
            fs::File::create(&tam).with_context(|| format!("tạo {}", tam.display()))?,
        );
        for (w, c) in self.tu.iter().zip(&self.dem) {
            writeln!(f, "t\t{w}\t{c}")?;
        }
        let mut cap: Vec<_> = self.cap.iter().collect();
        cap.sort_unstable();
        for ((a, b), c) in cap {
            writeln!(f, "c\t{a}\t{b}\t{c}")?;
        }
        f.into_inner()?.sync_all()?;
        fs::rename(&tam, path).with_context(|| format!("ghi {}", path.display()))
    }

    /// Đọc bảng đã ghi; file hỏng thì báo lỗi.
    pub fn doc(path: &Path) -> Result<Self> {
        let s = fs::read_to_string(path).with_context(|| format!("đọc {}", path.display()))?;
        let mut bang = ThemDau::default();
        for l in s.lines() {
            let p: Vec<&str> = l.split('\t').collect();
            match p.as_slice() {
                ["t", w, c] => {
                    let c: u32 = c.parse().context("số lần trong bảng thêm dấu")?;
                    let id = bang.tu.len() as u32;
                    bang.tu.push(w.to_string());
                    bang.dem.push(c);
                    bang.tong += c as f64;
                    bang.ung_vien.entry(gap(w)).or_default().push(id);
                }
                ["c", a, b, c] => {
                    bang.cap.insert((a.parse()?, b.parse()?), c.parse()?);
                }
                _ => anyhow::bail!("dòng hỏng trong {}: {l}", path.display()),
            }
        }
        let n = bang.tu.len() as u32;
        anyhow::ensure!(
            bang.cap.keys().all(|&(a, b)| a < n && b < n),
            "cặp âm tiết trỏ ra ngoài bảng"
        );
        Ok(bang)
    }

    /// Đọc bảng ở thư mục chỉ mục; thiếu thì dựng từ dữ liệu rồi ghi lại.
    pub fn mo_hoac_dung<F>(index_dir: &Path, so_vb: usize, doc: F) -> Result<Self>
    where
        F: Fn(usize) -> Result<Vec<String>>,
    {
        let path = index_dir.join(FILE);
        if let Ok(b) = Self::doc(&path) {
            return Ok(b);
        }
        let t = std::time::Instant::now();
        let b = Self::dung(so_vb, doc)?;
        b.ghi(&path)?;
        eprintln!(
            "Bảng thêm dấu: {} âm tiết, {} cặp, dựng trong {:.0} giây.",
            b.tu.len(),
            b.cap.len(),
            t.elapsed().as_secs_f32()
        );
        Ok(b)
    }

    pub fn is_empty(&self) -> bool {
        self.tu.is_empty()
    }

    fn diem(&self, truoc: Option<u32>, w: u32) -> f64 {
        if let Some(p) = truoc {
            if let Some(&c) = self.cap.get(&(p, w)) {
                return (c as f64 / self.dem[p as usize] as f64).ln();
            }
        }
        (LUI * self.dem[w as usize] as f64 / self.tong).ln()
    }

    /// Câu có dấu cho câu gõ toàn không dấu; `None` nếu câu đã có dấu, không có chữ, hoặc không đổi.
    /// Âm tiết lạ (viết tắt, số, từ nước ngoài) giữ nguyên và cắt chuỗi cặp ở đó.
    pub fn them(&self, q: &str) -> Option<String> {
        if self.is_empty() || !q.chars().any(|c| c.is_ascii_alphabetic()) || !q.is_ascii() {
            return None;
        }
        let mut ra: Vec<String> = Vec::new();
        // Đường tốt nhất kết thúc ở từng ứng viên của âm tiết trước: (ứng viên, điểm, đường).
        let mut dang: Vec<(u32, f64, Vec<u32>)> = Vec::new();
        let xa = |dang: &mut Vec<(u32, f64, Vec<u32>)>, ra: &mut Vec<String>, tu: &[String]| {
            if let Some(best) = dang.iter().max_by(|a, b| a.1.total_cmp(&b.1)) {
                ra.extend(best.2.iter().map(|&i| tu[i as usize].clone()));
            }
            dang.clear();
        };
        for w in q.split_whitespace() {
            let thuong = w.to_lowercase();
            let Some(uv) = self
                .ung_vien
                .get(&thuong)
                .filter(|_| thuong.chars().all(|c| c.is_ascii_alphabetic()))
            else {
                xa(&mut dang, &mut ra, &self.tu);
                ra.push(w.to_string());
                continue;
            };
            let moi: Vec<(u32, f64, Vec<u32>)> = uv
                .iter()
                .map(|&u| {
                    let (diem, mut duong) = if dang.is_empty() {
                        (self.diem(None, u), Vec::new())
                    } else {
                        dang.iter()
                            .map(|(p, d, duong)| (d + self.diem(Some(*p), u), duong))
                            .max_by(|a, b| a.0.total_cmp(&b.0))
                            .map(|(d, duong)| (d, duong.clone()))
                            .unwrap_or_default()
                    };
                    duong.push(u);
                    (u, diem, duong)
                })
                .collect();
            dang = moi;
        }
        xa(&mut dang, &mut ra, &self.tu);
        let kq = ra.join(" ");
        (kq != q.split_whitespace().collect::<Vec<_>>().join(" ")).then_some(kq)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vb(dong: &[&str]) -> Vec<String> {
        dong.iter().map(|s| s.to_string()).collect()
    }

    fn bang() -> ThemDau {
        let mau = vb(&[
            "Điều kiện kết hôn. Điều kiện kết hôn. Điều kiện kết hôn.",
            "hơn nữa, hơn nữa, hơn nữa, lớn hơn, lớn hơn, lớn hơn, nhiều hơn, nhiều hơn",
            "Mức phạt tiền. Mức phạt tiền. Mức phạt tiền.",
        ]);
        ThemDau::dung(1, |_| Ok(mau.clone())).unwrap()
    }

    #[test]
    fn them_dau_theo_cap_am_tiet() {
        let b = bang();
        assert_eq!(
            b.them("dieu kien ket hon").as_deref(),
            Some("điều kiện kết hôn")
        );
        assert_eq!(b.them("Muc phat tien").as_deref(), Some("mức phạt tiền"));
        // Đã có dấu, hoặc không có chữ: không đụng tới.
        assert_eq!(b.them("điều kiện"), None);
        assert_eq!(b.them("168/2024"), None);
        // Âm tiết lạ giữ nguyên, phần còn lại vẫn thêm dấu.
        assert_eq!(
            b.them("bhxh ket hon 2024").as_deref(),
            Some("bhxh kết hôn 2024")
        );
    }

    #[test]
    fn ghi_roi_doc_lai() {
        let b = bang();
        let dir = std::env::temp_dir().join(format!("luat-them-dau-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let p = dir.join(FILE);
        b.ghi(&p).unwrap();
        let lai = ThemDau::doc(&p).unwrap();
        assert_eq!(lai.them("dieu kien ket hon"), b.them("dieu kien ket hon"));
        assert_eq!(lai.cap.len(), b.cap.len());
        let _ = fs::remove_dir_all(&dir);
    }
}
