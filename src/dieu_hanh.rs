//! Văn bản chỉ đạo điều hành (quyết định cá biệt, thông báo, công điện, công văn của Chính phủ, Thủ
//! tướng, Văn phòng Chính phủ) trên vanban.chinhphu.vn, nhóm `classid=2`. Đây không phải văn bản
//! quy phạm: kho chỉ giữ số hiệu, ngày, trích yếu và liên kết về nguồn, không tải file, không đưa
//! vào danh mục chính. Dữ liệu nằm ở `data/dieu-hanh/<năm>.json`.

use crate::http::Fetcher;
use crate::store::Store;
use crate::vanban::{self, Row, Tim, TRAN_KET_QUA};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

const LIST: &str = "https://vanban.chinhphu.vn/he-thong-van-ban?classid=2&mode=1";
pub const DIR: &str = "data/dieu-hanh";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Muc {
    pub docid: String,
    pub so: String,
    /// Ngày ban hành, yyyy-mm-dd (rỗng nếu nguồn không ghi).
    pub ngay: String,
    pub trich_yeu: String,
    /// File đính kèm đầu tiên trên nguồn (thường là PDF có chữ ký số).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub file: String,
}

impl Muc {
    /// Trang của văn bản trên nguồn.
    pub fn url(&self) -> String {
        format!(
            "{}/?pageid=27160&docid={}&classid=2",
            vanban::BASE,
            self.docid
        )
    }

    /// Loại văn bản suy từ ký hiệu ("2488/QĐ-TTg" → Quyết định). Không nhận ra thì là Công văn,
    /// vì công văn mang ký hiệu đơn vị soạn thảo ("12755/VPCP-KTTH").
    pub fn loai(&self) -> &'static str {
        loai_cua(&self.so)
    }
}

pub const LOAI: [&str; 7] = [
    "Quyết định",
    "Thông báo",
    "Công điện",
    "Chỉ thị",
    "Nghị quyết",
    "Công văn",
    "Khác",
];

pub fn loai_cua(so: &str) -> &'static str {
    let s = so.to_uppercase();
    let sau = s.split_once('/').map_or("", |(_, b)| b.trim());
    let ma = sau.split(['-', '/']).next().unwrap_or("");
    match ma {
        "QĐ" => "Quyết định",
        "TB" => "Thông báo",
        "CĐ" => "Công điện",
        "CT" => "Chỉ thị",
        "NQ" => "Nghị quyết",
        "" => "Khác",
        _ if sau.contains('-') => "Công văn",
        _ => "Khác",
    }
}

/// "18/12/2026" → "2026-12-18".
fn ngay_iso(s: &str) -> String {
    let p: Vec<&str> = s.trim().split('/').collect();
    match p[..] {
        [d, m, y] if y.len() == 4 => format!("{y}-{m:0>2}-{d:0>2}"),
        _ => String::new(),
    }
}

fn tu_dong(r: Row) -> Muc {
    Muc {
        docid: r.docid,
        so: r.so.trim().to_string(),
        ngay: ngay_iso(&r.ngay),
        trich_yeu: r.trich_yeu,
        file: r.files.into_iter().next().unwrap_or_default(),
    }
}

fn file_nam(store: &Store, nam: i32) -> PathBuf {
    store.root.join(DIR).join(format!("{nam}.json"))
}

/// Đọc mọi năm đã thu, mới trước.
pub fn doc(root: &std::path::Path) -> Vec<Muc> {
    let mut out: Vec<Muc> = Vec::new();
    let Ok(rd) = std::fs::read_dir(root.join(DIR)) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "json") {
            if let Ok(b) = std::fs::read(&p) {
                out.extend(serde_json::from_slice::<Vec<Muc>>(&b).unwrap_or_default());
            }
        }
    }
    sap(&mut out);
    out
}

/// Mới trước; cùng ngày thì mã lớn (đăng sau) trước.
fn sap(v: &mut [Muc]) {
    let so = |m: &Muc| m.docid.parse::<u64>().unwrap_or(0);
    v.sort_by(|a, b| b.ngay.cmp(&a.ngay).then(so(b).cmp(&so(a))));
}

pub struct Opts {
    pub tu_nam: i32,
    pub den_nam: i32,
    /// Chỉ đọc 500 văn bản mới nhất của mỗi năm (đủ cho lần cập nhật hằng ngày).
    pub moi_nhat: bool,
}

pub struct Stats {
    pub moi: usize,
    pub tong: usize,
    /// Lần tìm vẫn chạm trần sau khi đã chia nhỏ: danh sách có thể thiếu.
    pub cham_tran: Vec<String>,
}

/// Danh sách của một năm. Một lần tìm trả tối đa 500 dòng: chạm trần thì tìm lại theo từng lĩnh
/// vực, lĩnh vực nào còn chạm trần thì chia tiếp theo ba cơ quan ban hành chính.
fn nam(f: &mut Fetcher, y: i32, moi_nhat: bool, cham: &mut Vec<String>) -> Result<Vec<Row>> {
    let first = f.get_text(LIST)?;
    let hidden = vanban::hidden_fields(&first);
    let q = Tim {
        org: "0",
        year: y,
        cat: "0",
        keyword: "",
        gioi_han: TRAN_KET_QUA,
    };
    let (mut rows, total) = vanban::tim_het_trang_o(f, LIST, &hidden, &q)?;
    if total >= TRAN_KET_QUA && !moi_nhat {
        eprintln!("  năm {y}: hơn {TRAN_KET_QUA} văn bản, đọc theo từng lĩnh vực");
        // Chính phủ, Thủ tướng Chính phủ, Văn phòng Chính phủ (hai mã).
        const CO_QUAN: [&str; 4] = ["3", "13998", "29", "2"];
        for cat in vanban::select_values(&first, "drdDocCategory") {
            let qc = Tim {
                cat: &cat,
                ..q.clone()
            };
            let (more, t) = vanban::tim_het_trang_o(f, LIST, &hidden, &qc)?;
            rows.extend(more);
            if t < TRAN_KET_QUA {
                continue;
            }
            for org in CO_QUAN {
                let (more, t) =
                    vanban::tim_het_trang_o(f, LIST, &hidden, &Tim { org, ..qc.clone() })?;
                rows.extend(more);
                if t >= TRAN_KET_QUA {
                    cham.push(format!("năm {y}, lĩnh vực {cat}, cơ quan {org}"));
                }
            }
        }
    }
    vanban::bo_trung(&mut rows);
    Ok(rows)
}

/// Thu danh sách các năm, gộp với file đã có (theo mã văn bản; dòng mới thay dòng cũ).
pub fn thu(f: &mut Fetcher, store: &Store, o: &Opts) -> Result<Stats> {
    let mut st = Stats {
        moi: 0,
        tong: 0,
        cham_tran: Vec::new(),
    };
    for y in (o.tu_nam..=o.den_nam).rev() {
        let rows = nam(f, y, o.moi_nhat, &mut st.cham_tran)?;
        let p = file_nam(store, y);
        let cu: Vec<Muc> = std::fs::read(&p)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let mut gop: BTreeMap<String, Muc> = cu.into_iter().map(|m| (m.docid.clone(), m)).collect();
        let truoc = gop.len();
        for r in rows {
            let m = tu_dong(r);
            // Dòng không có số hiệu lẫn trích yếu không dùng được.
            if m.so.is_empty() && m.trich_yeu.is_empty() {
                continue;
            }
            gop.insert(m.docid.clone(), m);
        }
        let mut v: Vec<Muc> = gop.into_values().collect();
        sap(&mut v);
        st.moi += v.len() - truoc;
        st.tong += v.len();
        eprintln!("  năm {y}: {} văn bản ({} mới)", v.len(), v.len() - truoc);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        // Mỗi văn bản một dòng: khác biệt giữa hai lần thu đọc được trong git.
        let dong: Vec<String> = v
            .iter()
            .map(serde_json::to_string)
            .collect::<Result<_, _>>()?;
        std::fs::write(&p, format!("[\n{}\n]\n", dong.join(",\n")))?;
    }
    Ok(st)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loai_va_ngay() {
        assert_eq!(loai_cua("2488/QĐ-TTg"), "Quyết định");
        assert_eq!(loai_cua("636/TB-VPCP"), "Thông báo");
        assert_eq!(loai_cua("79/CĐ-TTg "), "Công điện");
        assert_eq!(loai_cua("12/CT-TTg"), "Chỉ thị");
        assert_eq!(loai_cua("404/NQ-CP"), "Nghị quyết");
        assert_eq!(loai_cua("12755/VPCP-KTTH"), "Công văn");
        assert_eq!(loai_cua("1234/TTg-CN"), "Công văn");
        assert_eq!(loai_cua("abc"), "Khác");
        assert_eq!(ngay_iso("18/12/2026"), "2026-12-18");
        assert_eq!(ngay_iso("1/2/2025"), "2025-02-01");
        assert_eq!(ngay_iso(""), "");
    }
}
