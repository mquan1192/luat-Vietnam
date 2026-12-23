//! Ngày nội dung của từng văn bản đổi lần cuối (`data/ngay-doi.tsv`), cho `lastmod` trong sitemap.
//!
//! Mỗi dòng: mã văn bản, ngày, dấu nội dung. Dựng lại kho mà dấu không đổi thì giữ ngày cũ, nên
//! dựng nhiều lần cho cùng một file. Dấu chỉ tính phần người đọc thấy ở trang văn bản: thuộc tính,
//! tình trạng hiệu lực và chữ của từng điều; bỏ qua khoảng trắng, lĩnh vực và liên kết liên quan.

use crate::build::VanBan;
use crate::store::{sha256_hex, write_if_changed};
use anyhow::{Context, Result};
use chrono::NaiveDate;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;
use std::path::Path;

pub const TEP: &str = "data/ngay-doi.tsv";
/// Bản kèm trong git cho gói `goi/` phát hành trước khi có file này; gói có file riêng thì thôi dùng.
const TEP_GOI_CU: &str = "data/ngay-doi-goi.tsv";

/// Thêm một mẩu chữ đã gộp khoảng trắng, kết thúc bằng ký tự ngăn để hai mẩu liền nhau không lẫn.
fn them(s: &mut String, chu: &str) {
    for (i, t) in chu.split_whitespace().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        s.push_str(t);
    }
    s.push('\u{1f}');
}

/// Dấu nội dung: 12 ký tự đầu của SHA-256.
pub fn dau(d: &VanBan) -> String {
    let mut s = String::new();
    let ngay = |x: Option<NaiveDate>| x.map(|x| x.to_string()).unwrap_or_default();
    for t in [
        d.so_ky_hieu.as_str(),
        &d.loai,
        &d.co_quan,
        &ngay(d.ngay_ban_hanh),
        &ngay(d.ngay_hieu_luc),
        &d.trich_yeu,
        &d.nguoi_ky,
        &d.tinh_trang,
    ] {
        them(&mut s, t);
    }
    for n in &d.cau_truc {
        them(&mut s, &n.so);
        them(&mut s, &n.tieu_de);
        for t in &n.noi_dung {
            them(&mut s, t);
        }
    }
    let mut h = sha256_hex(s.as_bytes());
    h.truncate(12);
    h
}

/// Đọc file; không có file thì trả None, dòng hỏng thì báo lỗi kèm số dòng.
fn doc_tep(goc: &Path) -> Result<Option<HashMap<String, (NaiveDate, String)>>> {
    let mut p = goc.join(TEP);
    if !p.exists() && goc.ends_with(crate::build::GOI_DIR) {
        p = goc.with_file_name(TEP_GOI_CU);
    }
    let chu = match std::fs::read_to_string(&p) {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| format!("đọc {}", p.display())),
    };
    let mut ra = HashMap::new();
    for (i, dong) in chu.lines().enumerate() {
        let mut o = dong.split('\t');
        let (Some(id), Some(ngay), Some(dau), None) = (o.next(), o.next(), o.next(), o.next())
        else {
            anyhow::bail!("{} dòng {}: cần đúng 3 cột", p.display(), i + 1);
        };
        let ngay = ngay
            .parse()
            .with_context(|| format!("{} dòng {}: ngày sai", p.display(), i + 1))?;
        ra.insert(id.to_string(), (ngay, dau.to_string()));
    }
    Ok(Some(ra))
}

/// Ngày đổi theo mã văn bản, cho máy chủ web. Không có file thì trả bảng trống.
pub fn doc(goc: &Path) -> Result<HashMap<String, NaiveDate>> {
    Ok(doc_tep(goc)?
        .unwrap_or_default()
        .into_iter()
        .map(|(id, (ngay, _))| (id, ngay))
        .collect())
}

/// Ghi lại file sau khi dựng kho: dấu cũ giữ ngày cũ, văn bản mới hoặc đổi nội dung lấy `nay`.
/// Kho chưa có file thì lấy ngày tải bản gốc, để lần dựng đầu không ghi cả kho là vừa đổi.
pub fn ghi(goc: &Path, docs: &[VanBan], nay: NaiveDate) -> Result<()> {
    let cu = doc_tep(goc)?;
    let mut dong = BTreeMap::new();
    for d in docs {
        let dau = dau(d);
        let ngay = match &cu {
            None => crate::build::ngay_vn(&d.nguon.fetched_at),
            Some(c) => match c.get(&d.id) {
                Some((ngay, x)) if *x == dau => *ngay,
                _ => nay,
            },
        };
        dong.insert(d.id.as_str(), (ngay, dau));
    }
    let mut s = String::new();
    for (id, (ngay, dau)) in dong {
        let _ = writeln!(s, "{id}\t{ngay}\t{dau}");
    }
    write_if_changed(&goc.join(TEP), s.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vb(id: &str, noi_dung: &str) -> VanBan {
        serde_json::from_value(serde_json::json!({
            "id": id, "so_ky_hieu": "1/2026/QH16", "loai": "Luật", "co_quan": "QUỐC HỘI",
            "trich_yeu": "thử", "kb_path": "", "so_dieu": 1,
            "cau_truc": [{"kind": "dieu", "so": "1", "noi_dung": [noi_dung]}],
            "nguon": {"ten": "", "url": "", "fetched_at": "2026-12-14T20:00:00Z",
                      "page_sha256": "", "files": []}
        }))
        .unwrap()
    }

    #[test]
    fn chi_doi_ngay_khi_noi_dung_doi() {
        let t = std::env::temp_dir().join(format!("luat-ngay-doi-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(t.join("data")).unwrap();
        let ngay = |s: &str| s.parse::<NaiveDate>().unwrap();
        assert!(doc(&t).unwrap().is_empty());

        // Gói chưa có file riêng thì đọc bản kèm trong git, có rồi thì đọc của gói.
        let goi = t.join("goi");
        std::fs::create_dir_all(goi.join("data")).unwrap();
        let g = vb("g", "x");
        let dong = |ngay: &str| format!("g\t{ngay}\t{}\n", dau(&g));
        std::fs::write(t.join(TEP_GOI_CU), dong("2026-12-16")).unwrap();
        assert_eq!(doc(&goi).unwrap()["g"], ngay("2026-12-16"));
        ghi(&goi, std::slice::from_ref(&g), ngay("2026-12-20")).unwrap();
        assert_eq!(
            std::fs::read_to_string(goi.join(TEP)).unwrap(),
            dong("2026-12-16")
        );
        std::fs::write(t.join(TEP_GOI_CU), dong("2026-12-01")).unwrap();
        assert_eq!(doc(&goi).unwrap()["g"], ngay("2026-12-16"));

        // Lần đầu lấy ngày tải theo giờ Việt Nam.
        ghi(&t, &[vb("a", "x y"), vb("b", "x")], ngay("2026-12-20")).unwrap();
        assert_eq!(doc(&t).unwrap()["a"], ngay("2026-12-15"));

        // Khoảng trắng và lĩnh vực không tính; chữ đổi và văn bản mới thì lấy ngày dựng.
        let mut a = vb("a", " x  y");
        a.linh_vuc = vec!["Lao động".into()];
        ghi(&t, &[a, vb("b", "z"), vb("c", "x")], ngay("2026-12-21")).unwrap();
        let m = doc(&t).unwrap();
        assert_eq!(m["a"], ngay("2026-12-15"));
        assert_eq!(m["b"], ngay("2026-12-21"));
        assert_eq!(m["c"], ngay("2026-12-21"));

        // Tình trạng hiệu lực đổi là nội dung đổi.
        let mut a = vb("a", "x y");
        a.tinh_trang = "het_hieu_luc".into();
        ghi(&t, &[a], ngay("2026-12-22")).unwrap();
        let m = doc(&t).unwrap();
        assert_eq!(m["a"], ngay("2026-12-22"));
        assert_eq!(m.len(), 1);
        std::fs::remove_dir_all(&t).unwrap();
    }
}
