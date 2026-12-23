//! Câu hỏi đời thường gắn sẵn vào điều luật (`data/cau-hoi.txt`): người dân hỏi "bị công ty nợ
//! lương thì làm gì", luật viết "nguyên tắc trả lương". Máy tìm so câu đang gõ với các câu này;
//! gần giống thì đưa điều đã gắn lên (`web::search`).
//!
//! Mỗi điều là một khối: dòng `@ <mã văn bản> <số điều> | <số ký hiệu> | <tên điều>`, rồi mỗi dòng
//! một câu hỏi. Điều gắn sẵn tự bị bỏ khi văn bản hết hiệu lực hoặc tên điều không còn đúng;
//! `luat cau-hoi` liệt kê các chỗ phải soát lại.

use anyhow::{bail, Context, Result};
use std::collections::{HashMap, HashSet};
use std::path::Path;

use crate::build::VanBan;
use crate::structure::{Kind, Node};

/// File câu hỏi, tính từ thư mục dữ liệu.
pub const FILE: &str = "data/cau-hoi.txt";

/// Một điều luật và các câu hỏi gắn vào nó.
#[derive(Debug, Clone, PartialEq)]
pub struct DieuHoi {
    /// Mã văn bản trong kho.
    pub id: String,
    /// Số điều.
    pub so: String,
    /// Số ký hiệu văn bản và tên điều lúc gắn.
    pub so_ky_hieu: String,
    pub ten: String,
    pub hoi: Vec<String>,
}

/// Điều bị bỏ, kèm lý do.
#[derive(Debug, Clone, PartialEq)]
pub struct CanSoat {
    pub dieu: DieuHoi,
    pub ly_do: String,
}

/// Đọc nội dung file. Một câu chỉ gắn vào một điều, một điều chỉ có một khối.
pub fn doc(src: &str) -> Result<Vec<DieuHoi>> {
    let mut ra: Vec<DieuHoi> = Vec::new();
    let (mut co_dieu, mut co_cau) = (HashSet::new(), HashSet::new());
    for (i, l) in src.lines().enumerate() {
        let l = l.trim();
        let dong = i + 1;
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let Some(dau) = l.strip_prefix('@') else {
            if !co_cau.insert(l.to_lowercase()) {
                bail!("dòng {dong}: câu \"{l}\" đã có ở trên");
            }
            ra.last_mut()
                .with_context(|| format!("dòng {dong}: câu hỏi đứng trước điều luật"))?
                .hoi
                .push(l.to_string());
            continue;
        };
        let sai = || format!("dòng {dong}: cần \"@ mã số-điều | số ký hiệu | tên điều\"");
        let mut o = dau.splitn(3, '|').map(str::trim);
        let (Some(ma), Some(skh), Some(ten)) = (o.next(), o.next(), o.next()) else {
            bail!(sai());
        };
        let (id, so) = ma.split_once(' ').with_context(sai)?;
        if !co_dieu.insert((id.to_string(), so.trim().to_string())) {
            bail!("dòng {dong}: {skh} Điều {so} đã có ở trên");
        }
        ra.push(DieuHoi {
            id: id.into(),
            so: so.trim().into(),
            so_ky_hieu: skh.into(),
            ten: ten.into(),
            hoi: Vec::new(),
        });
    }
    if let Some(d) = ra.iter().find(|d| d.hoi.is_empty()) {
        bail!("{} Điều {} chưa có câu hỏi nào", d.so_ky_hieu, d.so);
    }
    Ok(ra)
}

/// So tên điều không kể hoa thường và khoảng trắng.
fn chuan(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Lý do không dùng được một điều; None = dùng được.
/// `vb` là tình trạng hiệu lực và các phần của văn bản; None = kho không có văn bản đó.
fn soat(d: &DieuHoi, vb: Option<(&str, &[Node])>) -> Option<String> {
    let Some((tinh_trang, phan)) = vb else {
        return Some("kho không có văn bản này".into());
    };
    if tinh_trang == "het_hieu_luc" {
        return Some("văn bản đã hết hiệu lực".into());
    }
    match phan.iter().find(|n| n.kind == Kind::Dieu && n.so == d.so) {
        None => Some("văn bản không có điều này".into()),
        Some(n) if chuan(&n.tieu_de) != chuan(&d.ten) => {
            Some(format!("tên điều nay là \"{}\"", n.tieu_de.trim()))
        }
        Some(_) => None,
    }
}

/// Đọc file và so với kho: trả các điều dùng được và các điều phải soát lại. Không có file thì trả
/// hai danh sách trống.
pub fn nap(data_root: &Path) -> Result<(Vec<DieuHoi>, Vec<CanSoat>)> {
    let p = data_root.join(FILE);
    let src = match std::fs::read_to_string(&p) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Default::default()),
        Err(e) => return Err(e).with_context(|| format!("đọc {}", p.display())),
    };
    let mut vb: HashMap<String, Option<VanBan>> = HashMap::new();
    let (mut dung, mut bo) = (Vec::new(), Vec::new());
    for d in doc(&src).with_context(|| FILE.to_string())? {
        let v = vb
            .entry(d.id.clone())
            .or_insert_with(|| crate::web::search::load_doc(data_root, &d.id).ok());
        let phan = v
            .as_ref()
            .map(|v| (v.tinh_trang.as_str(), v.cau_truc.as_slice()));
        match soat(&d, phan) {
            None => dung.push(d),
            Some(ly_do) => bo.push(CanSoat { dieu: d, ly_do }),
        }
    }
    Ok((dung, bo))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAU: &str = "# Lao động\n@ congbao-1 94 | 45/2019/QH14 | Nguyên tắc trả lương\ncông ty nợ lương phải làm sao\nchủ quỵt lương\n\n@ congbao-1 97 | 45/2019/QH14 | Kỳ hạn trả lương\ntrả lương trễ\n";

    #[test]
    fn doc_file() {
        let d = doc(MAU).unwrap();
        assert_eq!(d.len(), 2);
        assert_eq!((d[0].id.as_str(), d[0].so.as_str()), ("congbao-1", "94"));
        assert_eq!(d[0].ten, "Nguyên tắc trả lương");
        assert_eq!(d[0].hoi.len(), 2);
        for sai in [
            "câu mồ côi\n",
            "@ congbao-1 94 | thiếu tên\ncâu\n",
            "@ congbao-1 94 | a | b\n",
            "@ congbao-1 94 | a | b\ncâu\nCâu\n",
            "@ congbao-1 94 | a | b\ncâu\n@ congbao-1 94 | a | b\ncâu khác\n",
        ] {
            assert!(doc(sai).is_err(), "{sai}");
        }
    }

    #[test]
    fn soat_dieu() {
        let d = &doc(MAU).unwrap()[0];
        let phan = |ten: &str| {
            [Node {
                kind: Kind::Dieu,
                so: "94".into(),
                tieu_de: ten.into(),
                vi_tri: String::new(),
                noi_dung: Vec::new(),
            }]
        };
        assert_eq!(soat(d, Some(("", &phan("Nguyên tắc  trả lương")))), None);
        assert!(soat(d, None).is_some());
        assert!(soat(d, Some(("con_hieu_luc", &[]))).is_some());
        let het = soat(d, Some(("het_hieu_luc", &phan("Nguyên tắc trả lương"))));
        assert!(het.unwrap().contains("hết hiệu lực"));
        let doi = soat(d, Some(("", &phan("Hình thức trả lương"))));
        assert!(doi.unwrap().contains("Hình thức trả lương"));
    }

    /// File trong repo đọc được; gần như mọi điều còn khớp kho. Văn bản hết hiệu lực dần theo
    /// thời gian không làm hỏng lượt thu tự động, chỉ được báo ở `luat cau-hoi`.
    #[test]
    fn file_trong_repo() {
        let (dung, bo) = nap(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
        assert!(dung.len() >= 200, "chỉ còn {} điều", dung.len());
        assert!(bo.len() * 10 <= dung.len(), "phải soát: {bo:?}");
    }
}
