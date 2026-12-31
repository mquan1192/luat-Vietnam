//! Đính chính thuộc tính nguồn ghi sai (`data/dinh-chinh.tsv`).
//!
//! `raw/**/meta.json` giữ đúng những gì nguồn ghi. Chỗ nguồn gõ nhầm số hiệu hoặc gắn nhầm file thì sửa
//! ở bảng này và áp lúc dựng kho, để lần thu sau không ghi đè mất.

use crate::build::VanBan;
use crate::quan_he::QuanHe;
use crate::store::RawMeta;
use anyhow::{bail, Context, Result};
use chrono::NaiveDate;
use std::collections::HashMap;
use std::path::Path;

const NHAM: &str = "File của nguồn chứa nhầm nội dung của văn bản khác nên không hiện ở đây; đối chiếu bản gốc tại nguồn.";
const FILE: &str = "data/dinh-chinh.tsv";

#[derive(Debug, Clone, PartialEq)]
enum Sua {
    /// Số hiệu đúng.
    So(String),
    /// Loại văn bản đúng (nguồn xếp nhầm mục).
    Loai(String),
    /// Không đưa văn bản vào kho (nội dung là của văn bản khác đã có).
    Bo,
    /// Bỏ các file có tên chứa chuỗi này.
    BoFile(String),
    NgayBanHanh(NaiveDate),
    NguoiKy(String),
    /// Tình trạng hiệu lực (mã như `VanBan::tinh_trang`) khi kho không tự suy ra được.
    TinhTrang(String),
    /// Trích yếu đúng.
    TrichYeu(String),
    /// File của nguồn chứa chữ của văn bản khác: giữ thuộc tính, bỏ nội dung.
    NhamNoiDung,
    /// Văn bản hợp nhất này hợp nhất từ văn bản có mã ghi ở đây.
    HopNhatTu(String),
}

#[derive(Debug, Default)]
pub struct Bang(HashMap<String, Vec<Sua>>);

impl Bang {
    pub fn doc(root: &Path) -> Result<Self> {
        let p = root.join(FILE);
        if !p.exists() {
            return Ok(Self::default());
        }
        let s = std::fs::read_to_string(&p).with_context(|| format!("đọc {}", p.display()))?;
        Self::tu_tsv(&s)
    }

    fn tu_tsv(s: &str) -> Result<Self> {
        let mut b: HashMap<String, Vec<Sua>> = HashMap::new();
        for (i, l) in s.lines().enumerate() {
            if l.trim().is_empty() || l.starts_with('#') {
                continue;
            }
            let c: Vec<&str> = l.split('\t').map(str::trim).collect();
            let sua = match c.as_slice() {
                [_, "so", gt, ly_do] if !gt.is_empty() && !ly_do.is_empty() => {
                    // "-": văn bản không có số ký hiệu.
                    Sua::So(if *gt == "-" { "" } else { gt }.into())
                }
                [_, "loai", gt @ ("Luật" | "Pháp lệnh" | "Nghị quyết" | "Nghị định" | "Thông tư"), ly_do]
                    if !ly_do.is_empty() =>
                {
                    Sua::Loai((*gt).into())
                }
                [_, "bo", _, ly_do] if !ly_do.is_empty() => Sua::Bo,
                [_, "bo-file", gt, ly_do] if !gt.is_empty() && !ly_do.is_empty() => {
                    Sua::BoFile((*gt).into())
                }
                [_, "ngay-ban-hanh", gt, ly_do] if !ly_do.is_empty() => Sua::NgayBanHanh(
                    NaiveDate::parse_from_str(gt, "%d/%m/%Y")
                        .with_context(|| format!("{FILE} dòng {}: ngày {gt}", i + 1))?,
                ),
                [_, "nguoi-ky", gt, ly_do] if !gt.is_empty() && !ly_do.is_empty() => {
                    Sua::NguoiKy((*gt).into())
                }
                [_, "trich-yeu", gt, ly_do] if !gt.is_empty() && !ly_do.is_empty() => {
                    Sua::TrichYeu((*gt).into())
                }
                [_, "nham-noi-dung", _, ly_do] if !ly_do.is_empty() => Sua::NhamNoiDung,
                [_, "hop-nhat-tu", gt, ly_do] if !gt.is_empty() && !ly_do.is_empty() => {
                    Sua::HopNhatTu((*gt).into())
                }
                [_, "tinh-trang", gt @ ("con_hieu_luc" | "het_hieu_luc" | "chua_co_hieu_luc"), ly_do]
                    if !ly_do.is_empty() =>
                {
                    Sua::TinhTrang((*gt).into())
                }
                _ => bail!(
                    "{FILE} dòng {}: cần 4 cột mã, việc (so, loai, bo, bo-file, ngay-ban-hanh, nguoi-ky, tinh-trang, trich-yeu, nham-noi-dung, hop-nhat-tu), giá trị, lý do",
                    i + 1
                ),
            };
            b.entry(c[0].to_string()).or_default().push(sua);
        }
        Ok(Self(b))
    }

    /// Sửa danh sách bản gốc trước khi dựng.
    pub fn ap_dung(&self, metas: Vec<RawMeta>) -> Vec<RawMeta> {
        metas
            .into_iter()
            .filter_map(|mut m| {
                for s in self
                    .0
                    .get(&format!("{}-{}", m.source, m.id))
                    .into_iter()
                    .flatten()
                {
                    match s {
                        Sua::Bo => return None,
                        Sua::So(so) => {
                            m.attrs.insert("Số, ký hiệu".into(), so.clone());
                        }
                        Sua::Loai(t) => {
                            m.attrs.insert("Loại văn bản".into(), t.clone());
                        }
                        Sua::BoFile(t) => m.files.retain(|f| !f.name.contains(t.as_str())),
                        Sua::NgayBanHanh(n) => {
                            m.attrs
                                .insert("Ngày ban hành".into(), n.format("%d/%m/%Y").to_string());
                        }
                        Sua::NguoiKy(t) => {
                            m.attrs.insert("Người ký".into(), t.clone());
                        }
                        Sua::TrichYeu(t) => {
                            m.attrs.insert("Trích yếu".into(), t.clone());
                        }
                        Sua::TinhTrang(_) | Sua::HopNhatTu(_) | Sua::NhamNoiDung => {}
                    }
                }
                Some(m)
            })
            .collect()
    }

    /// Số hiệu đã đính chính của một văn bản, để sửa cả bản trích sẵn.
    pub fn so(&self, id: &str) -> Option<&str> {
        self.0.get(id)?.iter().find_map(|s| match s {
            Sua::So(so) => Some(so.as_str()),
            _ => None,
        })
    }

    /// Loại văn bản đã đính chính, để sửa cả bản trích sẵn.
    pub fn loai(&self, id: &str) -> Option<&str> {
        self.0.get(id)?.iter().find_map(|s| match s {
            Sua::Loai(t) => Some(t.as_str()),
            _ => None,
        })
    }

    /// Ngày ban hành, người ký, trích yếu đã đính chính và nội dung nhầm, áp vào cả bản trích sẵn.
    pub fn sua_thuoc_tinh(&self, d: &mut VanBan) {
        for s in self.0.get(&d.id).into_iter().flatten() {
            match s {
                Sua::NgayBanHanh(n) => d.ngay_ban_hanh = Some(*n),
                Sua::NguoiKy(t) => d.nguoi_ky = t.clone(),
                Sua::TrichYeu(t) => d.trich_yeu = t.clone(),
                Sua::NhamNoiDung => {
                    d.cau_truc.clear();
                    d.so_dieu = 0;
                    d.ghi_chu = Some(NHAM.into());
                }
                _ => {}
            }
        }
    }

    /// Tình trạng và quan hệ hợp nhất ghi tay, áp sau khi kho đã suy từ nội dung các văn bản.
    pub fn sua_quan_he(&self, docs: &mut [VanBan]) {
        let mut hop_nhat: Vec<(usize, usize)> = Vec::new();
        for i in 0..docs.len() {
            for s in self.0.get(&docs[i].id).into_iter().flatten() {
                match s {
                    Sua::TinhTrang(t) => docs[i].tinh_trang = t.clone(),
                    Sua::HopNhatTu(goc) => {
                        hop_nhat.extend(docs.iter().position(|d| d.id == *goc).map(|j| (i, j)));
                    }
                    _ => {}
                }
            }
        }
        for (i, j) in hop_nhat {
            let q = |d: &VanBan| QuanHe {
                loai: "hop_nhat".into(),
                so_ky_hieu: d.so_ky_hieu.clone(),
                id: Some(d.id.clone()),
            };
            let (goc, hn) = (q(&docs[j]), q(&docs[i]));
            docs[i].quan_he = vec![goc];
            docs[j].bi_tac_dong.push(hn);
            docs[j].bi_tac_dong.sort();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_bang() {
        let b = Bang::tu_tsv(
            "# ghi chú\nvanban-1\tso\t26/2009/NĐ-CP\tnguồn gõ nhầm năm\ncongbao-2\tbo\t\ttrùng\n",
        )
        .unwrap();
        assert_eq!(b.so("vanban-1"), Some("26/2009/NĐ-CP"));
        assert_eq!(b.so("congbao-2"), None);
        assert!(Bang::tu_tsv("vanban-1\tso\t26/2009/NĐ-CP\n").is_err());
        assert!(Bang::tu_tsv("vanban-1\tla\tx\ty\n").is_err());
        assert!(Bang::tu_tsv("vanban-1\tngay-ban-hanh\t18/01/2024\tnguồn sai\n").is_ok());
        assert!(Bang::tu_tsv("vanban-1\tngay-ban-hanh\t2024-01-18\tnguồn sai\n").is_err());
        assert!(Bang::tu_tsv("vanban-1\ttinh-trang\thet\tnguồn sai\n").is_err());
        assert!(Bang::tu_tsv("vbpl-1\tnham-noi-dung\t\tchữ của văn bản khác\n").is_ok());
        assert!(Bang::tu_tsv("vbpl-1\tnham-noi-dung\t\t\n").is_err());
        assert!(Bang::tu_tsv("vbpl-1\ttrich-yeu\t\tnguồn sai\n").is_err());
        let b = Bang::tu_tsv("congbao-3\tloai\tPháp lệnh\tnguồn xếp nhầm\n").unwrap();
        assert_eq!(b.loai("congbao-3"), Some("Pháp lệnh"));
        assert_eq!(b.loai("congbao-4"), None);
        assert!(Bang::tu_tsv("congbao-3\tloai\tPhap lenh\tnguồn xếp nhầm\n").is_err());
    }

    #[test]
    fn bang_that_doc_duoc() {
        assert!(!Bang::doc(Path::new(env!("CARGO_MANIFEST_DIR")))
            .unwrap()
            .0
            .is_empty());
    }
}
