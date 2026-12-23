//! Tình trạng của văn bản hợp nhất và các chỗ tình trạng tự mâu thuẫn trong kho.
//!
//! Văn bản hợp nhất không có hiệu lực riêng: nó chép lại một văn bản gốc đã được sửa đổi, nên còn hay hết
//! hiệu lực là theo văn bản gốc. Chạy sau `quan_he::dien` và `vbpl::Bang::ap_dung`.

use crate::build::VanBan;
use crate::quan_he::QuanHe;
use chrono::NaiveDate;
use std::collections::HashMap;
use std::sync::OnceLock;

pub const LOAI: &str = "Văn bản hợp nhất";
/// Câu nêu văn bản gốc nằm ngay sau tiêu đề; quá chừng này dòng thì đã sang nội dung.
const DONG_DAU: usize = 40;

/// Tên gọi để so: chữ thường, bỏ "hợp nhất", phần trong ngoặc và dấu câu.
fn ten(trich_yeu: &str) -> String {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        regex::Regex::new(r"^(?:văn bản )?h[ợơ]p nhất\s+|\([^)]*\)|[^\p{L}\p{N}]+").unwrap()
    });
    let t = trich_yeu.trim().to_lowercase();
    let t = r.replace_all(&t, " ");
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Khóa tìm luật cùng tên: loại văn bản kèm tên không có chữ chỉ loại ("Luật Báo chí" và "Báo chí").
fn khoa_ten(loai: &str, ten: &str) -> String {
    let t = ["bộ luật ", "luật ", "pháp lệnh "]
        .iter()
        .find_map(|k| ten.strip_prefix(k))
        .unwrap_or(ten);
    format!(
        "{}|{t}",
        if loai == "Bộ luật" {
            "Luật"
        } else {
            loai
        }
    )
}

fn la_sua_doi(ten: &str) -> bool {
    ten.starts_with("sửa đổi")
        || ten.starts_with("luật sửa đổi")
        || ten.contains(" sửa đổi bổ sung một số")
}

/// Loại văn bản gốc theo tên của bản hợp nhất ("hợp nhất Luật Đất đai" là Luật).
fn loai_goc(ten: &str) -> Option<&'static str> {
    const L: [(&str, &str); 10] = [
        ("bộ luật ", "Luật"),
        ("luật ", "Luật"),
        ("pháp lệnh ", "Pháp lệnh"),
        ("nghị quyết liên tịch ", "Nghị quyết liên tịch"),
        ("nghị quyết ", "Nghị quyết"),
        ("nghị định ", "Nghị định"),
        ("thông tư liên tịch ", "Thông tư liên tịch"),
        ("thông tư ", "Thông tư"),
        ("quyết định ", "Quyết định"),
        ("hiến pháp ", "Hiến pháp"),
    ];
    L.iter().find(|(k, _)| ten.starts_with(k)).map(|x| x.1)
}

fn cung_loai(goc: &str, d: &str) -> bool {
    goc == d || (goc == "Luật" && d == "Bộ luật")
}

/// Số hiệu văn bản gốc, đọc từ câu đầu bản hợp nhất: "Luật Điện lực số 28/2004/QH11 ngày 03 tháng 12
/// năm 2004 của Quốc hội, ..., được sửa đổi, bổ sung bởi:".
fn so_goc(d: &VanBan) -> Option<String> {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        regex::Regex::new(
            r"(?i)(?:luật|pháp lệnh|nghị quyết|nghị định|thông tư|quyết định)[^.;]{0,250}?\bsố:?\s*(\d{1,4}\s?/\s?(?:19|20)\d{2}\s?/\s?[A-ZĐ][A-ZĐ0-9]*(?:-[A-ZĐ0-9]+)*)",
        )
        .unwrap()
    });
    let trong_ten = crate::thieu::norm(&d.trich_yeu);
    d.cau_truc
        .iter()
        .flat_map(|n| std::iter::once(&n.tieu_de).chain(&n.noi_dung))
        .filter(|l| !l.is_empty())
        .take(DONG_DAU)
        .take_while(|l| !l.trim_start().to_lowercase().starts_with("căn cứ"))
        .flat_map(|l| r.captures_iter(l))
        .map(|c| c[1].split_whitespace().collect::<String>())
        // Số hiệu nằm trong tên ("Thông tư hướng dẫn Nghị định số ...") không phải văn bản gốc.
        .find(|so| !so.contains("VBHN") && !trong_ten.contains(&crate::thieu::norm(so)))
}

/// Văn bản gốc của từng văn bản hợp nhất: (vị trí bản hợp nhất, vị trí bản gốc).
fn tim_goc(docs: &[VanBan], theo_ten: &HashMap<String, Vec<usize>>) -> Vec<(usize, usize)> {
    let mut theo_so: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, d) in docs.iter().enumerate() {
        if d.loai != LOAI && !d.so_ky_hieu.is_empty() {
            theo_so
                .entry(crate::thieu::norm(&d.so_ky_hieu))
                .or_default()
                .push(i);
        }
    }
    let mut ra = Vec::new();
    for (i, d) in docs.iter().enumerate().filter(|(_, d)| d.loai == LOAI) {
        let t = ten(&d.trich_yeu);
        let Some(loai) = loai_goc(&t) else { continue };
        let truoc = |j: &usize| docs[*j].ngay_ban_hanh <= d.ngay_ban_hanh;
        let so = so_goc(d);
        let goc = so
            .as_ref()
            .and_then(|so| theo_so.get(&crate::thieu::norm(so)))
            .and_then(|v| {
                v.iter()
                    .copied()
                    .filter(|&j| {
                        cung_loai(loai, &docs[j].loai)
                            && !la_sua_doi(&ten(&docs[j].trich_yeu))
                            && truoc(&j)
                    })
                    // Kho có khi giữ hai bản của một số hiệu: lấy bản đủ điều hơn.
                    .max_by_key(|&j| docs[j].so_dieu)
            })
            // Không đọc được câu đầu (bản quét thiếu trang) hoặc luật thời chưa có số: theo tên, bản gần nhất.
            .or_else(|| {
                let v = theo_ten.get(&khoa_ten(loai, &t))?;
                v.iter()
                    .copied()
                    .filter(truoc)
                    .max_by_key(|&j| docs[j].ngay_ban_hanh)
            });
        if let Some(j) = goc {
            ra.push((i, j));
        }
    }
    ra
}

/// `het_tu`: ngày hết hiệu lực muộn nhất mà kho suy ra cho từng văn bản (theo id).
pub fn soat(docs: &mut [VanBan], het_tu: &HashMap<String, NaiveDate>, moc: Option<NaiveDate>) {
    let mut theo_ten: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, d) in docs.iter().enumerate() {
        if matches!(d.loai.as_str(), "Luật" | "Bộ luật" | "Pháp lệnh") {
            let t = ten(&d.trich_yeu);
            if !t.is_empty() && !la_sua_doi(&t) {
                theo_ten.entry(khoa_ten(&d.loai, &t)).or_default().push(i);
            }
        }
    }
    let goc = tim_goc(docs, &theo_ten);

    // Văn phòng Quốc hội, bộ còn hợp nhất một văn bản sau ngày nó bị ghi là hết hiệu lực thì văn bản đó
    // thật ra còn: điều thi hành của văn bản kia bị đọc nhầm, hoặc vbpl.vn ghi sai.
    let mut con_den: HashMap<usize, (NaiveDate, String)> = HashMap::new();
    for &(i, j) in &goc {
        if let Some(n) = docs[i].ngay_ban_hanh {
            let so = docs[i].so_ky_hieu.clone();
            let e = con_den.entry(j).or_insert_with(|| (n, so.clone()));
            if n > e.0 {
                *e = (n, so);
            }
        }
    }
    for (j, (hn, so)) in con_den {
        let d = &mut docs[j];
        let vbpl = d
            .hieu_luc_vbpl
            .as_ref()
            .filter(|h| h.ma == "het" && h.trai_voi.is_none())
            .map(|h| h.het_tu);
        let ngay = match (vbpl, het_tu.get(&d.id)) {
            (Some(None), _) => None,
            (Some(a), b) => a.max(b.copied()),
            (None, b) => b.copied(),
        };
        if d.tinh_trang == "het_hieu_luc" && ngay.is_some_and(|n| n < hn) {
            d.tinh_trang = "con_hieu_luc".into();
            if let Some(h) = d.hieu_luc_vbpl.as_mut().filter(|h| h.ma == "het") {
                h.trai_voi = Some(so);
            }
        }
    }

    // Luật mới cùng tên đang có hiệu lực thì luật cũ hết, kể cả khi luật mới chưa có trong quan hệ (luật
    // trước 2000 thiếu số hiệu, điều thi hành ghi sai số). Bản hợp nhất không rõ gốc cũng theo cách này.
    let co_goc: std::collections::HashSet<usize> = goc.iter().map(|x| x.0).collect();
    let mut het: Vec<usize> = Vec::new();
    // (luật cũ, luật mới cùng tên ra ngay sau nó) khi kho chưa có quan hệ thay thế nào: điều thi hành của
    // luật mới bị nhận dạng sai chữ hoặc nằm ngoài các điều.
    let mut thay: Vec<(usize, usize)> = Vec::new();
    for (i, d) in docs.iter().enumerate() {
        let t = ten(&d.trich_yeu);
        let loai = match d.loai.as_str() {
            LOAI if co_goc.contains(&i) => continue,
            LOAI => loai_goc(&t).unwrap_or_default(),
            l => l,
        };
        let Some(v) = theo_ten.get(&khoa_ten(loai, &t)) else {
            continue;
        };
        if v.iter().any(|&j| {
            docs[j].ngay_ban_hanh > d.ngay_ban_hanh
                && crate::thieu::norm(&docs[j].so_ky_hieu) != crate::thieu::norm(&d.so_ky_hieu)
                && docs[j]
                    .ngay_hieu_luc
                    .is_some_and(|h| Some(h) > d.ngay_ban_hanh && moc.is_none_or(|m| h <= m))
        }) {
            het.push(i);
        }
        // Chỉ nối cho luật mà kho đang ghi còn hiệu lực: luật xưa hơn có thể đã bị một luật kho chưa có thay.
        if d.loai != LOAI
            && d.tinh_trang == "con_hieu_luc"
            && !d.bi_tac_dong.iter().any(|q| q.loai == "thay_the")
        {
            thay.extend(
                v.iter()
                    .copied()
                    .filter(|&j| {
                        docs[j].ngay_ban_hanh > d.ngay_ban_hanh
                            && docs[j].ngay_hieu_luc > d.ngay_ban_hanh
                            && crate::thieu::norm(&docs[j].so_ky_hieu)
                                != crate::thieu::norm(&d.so_ky_hieu)
                    })
                    .min_by_key(|&j| docs[j].ngay_ban_hanh)
                    .map(|j| (i, j)),
            );
        }
    }
    for i in het {
        docs[i].tinh_trang = "het_hieu_luc".into();
    }
    for (cu, moi) in thay {
        let q = |d: &VanBan| QuanHe {
            loai: "thay_the".into(),
            so_ky_hieu: d.so_ky_hieu.clone(),
            id: Some(d.id.clone()),
        };
        let (toi, boi) = (q(&docs[cu]), q(&docs[moi]));
        docs[moi].quan_he.push(toi);
        docs[moi].quan_he.sort();
        docs[cu].bi_tac_dong.push(boi);
        docs[cu].bi_tac_dong.sort();
    }

    for (i, j) in goc {
        let (id, so, tt) = (
            docs[j].id.clone(),
            docs[j].so_ky_hieu.clone(),
            docs[j].tinh_trang.clone(),
        );
        docs[i].quan_he = vec![QuanHe {
            loai: "hop_nhat".into(),
            so_ky_hieu: so,
            id: Some(id),
        }];
        if !tt.is_empty() {
            docs[i].tinh_trang = tt;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structure::{Kind, Node};

    fn vb(id: &str, loai: &str, so: &str, ngay: &str, hl: &str, ten: &str, tt: &str) -> VanBan {
        let mut d: VanBan = serde_json::from_value(serde_json::json!({
            "id": id, "loai": loai, "so_ky_hieu": so, "co_quan": "", "trich_yeu": ten,
            "nguoi_ky": "", "nguon": {"ten": "", "url": "", "fetched_at": "2026-12-01T00:00:00Z", "page_sha256": "", "files": []}, "kb_path": "", "so_dieu": 10, "cau_truc": [],
            "tinh_trang": tt,
        }))
        .unwrap();
        d.ngay_ban_hanh = ngay.parse().ok();
        d.ngay_hieu_luc = hl.parse().ok();
        d
    }

    fn hn(id: &str, ngay: &str, ten: &str, dau: &str) -> VanBan {
        let mut d = vb(id, LOAI, "26/VBHN-VPQH", ngay, "", ten, "con_hieu_luc");
        d.cau_truc = vec![Node {
            kind: Kind::MoDau,
            so: String::new(),
            vi_tri: Default::default(),
            tieu_de: String::new(),
            noi_dung: dau.lines().map(str::to_string).collect(),
        }];
        d
    }

    fn chay(mut docs: Vec<VanBan>, het: &[(&str, &str)]) -> HashMap<String, String> {
        let het = het
            .iter()
            .map(|(a, b)| (a.to_string(), b.parse().unwrap()))
            .collect();
        soat(&mut docs, &het, "2026-12-19".parse().ok());
        docs.into_iter().map(|d| (d.id, d.tinh_trang)).collect()
    }

    const NS: &str = "LUẬT\nNGÂN SÁCH NHÀ NƯỚC\nLuật Ngân sách nhà nước số 83/2015/QH13 ngày 25 tháng 6 năm 2015 của Quốc hội được sửa đổi, bổ sung bởi:\nLuật số 56/2024/QH15 ngày 29 tháng 11 năm 2024";

    #[test]
    fn luat_moi_cung_ten_noi_voi_luat_cu() {
        let dat = |id: &str, so: &str, ngay: &str, hl: &str, tt: &str| {
            vb(id, "Luật", so, ngay, hl, "Luật Đất đai", tt)
        };
        let mut docs = vec![
            dat(
                "a",
                "45/2013/QH13",
                "2013-11-29",
                "2014-07-01",
                "het_hieu_luc",
            ),
            dat(
                "b",
                "31/2024/QH15",
                "2024-01-18",
                "2024-08-01",
                "con_hieu_luc",
            ),
            dat(
                "c",
                "47/2026/QH16",
                "2026-11-21",
                "2027-07-01",
                "chua_co_hieu_luc",
            ),
        ];
        soat(&mut docs, &HashMap::new(), "2026-12-19".parse().ok());
        // Luật mới chưa tới ngày hiệu lực: luật cũ vẫn còn, chỉ có thêm quan hệ thay thế.
        assert_eq!(docs[1].tinh_trang, "con_hieu_luc");
        let thay = |v: &[QuanHe]| -> Vec<(String, Option<String>)> {
            v.iter().map(|q| (q.loai.clone(), q.id.clone())).collect()
        };
        assert_eq!(
            thay(&docs[2].quan_he),
            [("thay_the".into(), Some("b".into()))]
        );
        assert_eq!(
            thay(&docs[1].bi_tac_dong),
            [("thay_the".into(), Some("c".into()))]
        );
        assert!(docs[0].bi_tac_dong.is_empty());
        // Chạy lại không thêm lần nữa.
        soat(&mut docs, &HashMap::new(), "2026-12-19".parse().ok());
        assert_eq!(docs[2].quan_he.len(), 1);
    }

    #[test]
    fn hop_nhat_theo_van_ban_goc() {
        let goc = |tt| {
            vb(
                "g",
                "Luật",
                "83/2015/QH13",
                "2015-06-25",
                "2017-01-01",
                "Luật Ngân sách nhà nước.",
                tt,
            )
        };
        let h = || hn("h", "2025-02-26", "hợp nhất Luật Ngân sách nhà nước.", NS);
        let k = chay(vec![goc("het_hieu_luc"), h()], &[("g", "2026-01-01")]);
        assert_eq!(k["h"], "het_hieu_luc");
        // Bị ghi hết trước ngày được hợp nhất: bản gốc thật ra còn.
        let k = chay(vec![goc("het_hieu_luc"), h()], &[("g", "2020-01-01")]);
        assert_eq!(
            (k["g"].as_str(), k["h"].as_str()),
            ("con_hieu_luc", "con_hieu_luc")
        );
        // Không biết ngày hết thì không đảo.
        let k = chay(vec![goc("het_hieu_luc"), h()], &[]);
        assert_eq!(k["g"], "het_hieu_luc");
        // Bản gốc chưa rõ thì giữ tình trạng đang có.
        assert_eq!(chay(vec![goc(""), h()], &[])["h"], "con_hieu_luc");
    }

    #[test]
    fn so_goc_tu_cau_dau() {
        let h = |ten: &str, dau: &str| so_goc(&hn("h", "2025-01-01", ten, dau));
        assert_eq!(
            h("hợp nhất Luật Ngân sách nhà nước.", NS).as_deref(),
            Some("83/2015/QH13")
        );
        assert_eq!(
            h(
                "hợp nhất Thông tư hướng dẫn Nghị định số 92/2007/NĐ-CP",
                "Hướng dẫn Nghị định số 92/2007/NĐ-CP\nThông tư số 07/2011/TT-BVHTTDL ngày 07 tháng 6 năm 2011"
            )
            .as_deref(),
            Some("07/2011/TT-BVHTTDL")
        );
        assert_eq!(
            h("hợp nhất Luật X", "Căn cứ Hiến pháp;\nLuật số 1/2020/QH14"),
            None
        );
    }

    #[test]
    fn luat_moi_cung_ten() {
        let l = |id, so, ngay, hl, ten, tt| vb(id, "Luật", so, ngay, hl, ten, tt);
        let docs = || {
            vec![
                l(
                    "a",
                    "21/2017/QH14",
                    "2017-11-24",
                    "2019-01-01",
                    "luật Quy hoạch.",
                    "con_hieu_luc",
                ),
                l(
                    "b",
                    "112/2025/QH15",
                    "2025-12-10",
                    "2026-03-01",
                    "Luật Quy hoạch",
                    "con_hieu_luc",
                ),
                // Luật mới chưa có hiệu lực: luật cũ vẫn còn.
                l(
                    "c",
                    "101/2015/QH13",
                    "2015-11-27",
                    "2016-07-01",
                    "Bộ luật Tố tụng hình sự",
                    "con_hieu_luc",
                ),
                l(
                    "d",
                    "50/2026/QH16",
                    "2026-11-21",
                    "2027-03-01",
                    "Bộ luật Tố tụng hình sự",
                    "chua_co_hieu_luc",
                ),
                // Hai luật sửa đổi trùng tên không thay nhau.
                l(
                    "e",
                    "1/2010/QH12",
                    "2010-01-01",
                    "2010-07-01",
                    "Luật sửa đổi, bổ sung một số điều của Luật Y",
                    "con_hieu_luc",
                ),
                l(
                    "f",
                    "2/2020/QH14",
                    "2020-01-01",
                    "2020-07-01",
                    "Luật sửa đổi, bổ sung một số điều của Luật Y",
                    "con_hieu_luc",
                ),
                // Bản hợp nhất không đọc được số văn bản gốc.
                hn("h", "2018-12-10", "hợp nhất Luật Quy hoạch", ""),
            ]
        };
        let k = chay(docs(), &[]);
        assert_eq!(k["a"], "het_hieu_luc");
        assert_eq!(k["h"], "het_hieu_luc");
        for i in ["b", "c", "e", "f"] {
            assert_eq!(k[i], "con_hieu_luc", "{i}");
        }
    }
}
