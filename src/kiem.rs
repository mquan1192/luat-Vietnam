//! Kiểm tra độ đầy đủ của kho sau khi dựng: phát hiện văn bản bị cắt, thiếu điều, điều nhảy cóc.
//!
//! Lỗi (CI đỏ): còn phần file nguồn chưa ghép, còn dòng nối "(Xem tiếp Công báo số ...)",
//! luật / bộ luật / pháp lệnh / hiến pháp có chữ mà không tách được điều nào.
//! Cảnh báo (ghi vào báo cáo để rà tay): điều nhảy cóc, không bắt đầu từ Điều 1, thiếu câu
//! "... đã được Quốc hội thông qua", file nguồn chỉ có trang bìa.

use crate::build::VanBan;
use crate::store::write_if_changed;
use crate::structure::Kind;
use anyhow::Result;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct VanDe {
    pub id: String,
    pub so_ky_hieu: String,
    pub kb_path: String,
    pub muc: &'static str,
    pub loi: bool,
    pub chi_tiet: String,
}

const LOAI_CHINH: [&str; 4] = ["Luật", "Bộ luật", "Hiến pháp", "Pháp lệnh"];

fn so_dau(so: &str) -> Option<u32> {
    let d: String = so.chars().take_while(|c| c.is_ascii_digit()).collect();
    d.parse().ok()
}

pub fn kiem(d: &VanBan) -> Vec<VanDe> {
    let mut out = Vec::new();
    let mut add = |muc: &'static str, loi: bool, chi_tiet: String| {
        out.push(VanDe {
            id: d.id.clone(),
            so_ky_hieu: d.so_ky_hieu.clone(),
            kb_path: d.kb_path.clone(),
            muc,
            loi,
            chi_tiet,
        })
    };
    let ghi_chu = d.ghi_chu.as_deref().unwrap_or("");
    if ghi_chu.contains("THIẾU PHẦN") {
        add("thieu_phan", true, ghi_chu.to_string());
    }
    let noi = d
        .cau_truc
        .iter()
        .flat_map(|n| n.noi_dung.iter())
        .find(|l| l.contains("Xem tiếp Công báo") || l.contains("xem tiếp Công báo"));
    if let Some(l) = noi {
        add("con_dong_noi", true, l.chars().take(120).collect());
    }
    let chinh = LOAI_CHINH.contains(&d.loai.as_str());
    let chi_bia = ghi_chu.contains("không chứa toàn văn");
    if chi_bia {
        add("nguon_chi_co_bia", false, ghi_chu.to_string());
    }
    if chinh && d.so_dieu == 0 && !d.cau_truc.is_empty() && !chi_bia {
        add(
            "khong_tach_duoc_dieu",
            true,
            "có nội dung nhưng không nhận ra điều nào".into(),
        );
    }
    if d.cau_truc.is_empty() && !chi_bia {
        add(
            "chua_co_toan_van",
            false,
            if ghi_chu.is_empty() {
                "chưa có toàn văn".into()
            } else {
                ghi_chu.to_string()
            },
        );
    }
    let so: Vec<u32> = d
        .cau_truc
        .iter()
        .filter(|n| n.kind == Kind::Dieu)
        .filter_map(|n| so_dau(&n.so))
        .collect();
    if let Some(&first) = so.first() {
        if first != 1 {
            add(
                "khong_bat_dau_dieu_1",
                false,
                format!("điều đầu tiên là Điều {first}"),
            );
        }
    }
    let gaps: Vec<String> = so
        .windows(2)
        .filter(|w| w[1] > w[0] + 1)
        .map(|w| {
            if w[1] == w[0] + 2 {
                format!("thiếu Điều {}", w[0] + 1)
            } else {
                format!("thiếu Điều {}–{}", w[0] + 1, w[1] - 1)
            }
        })
        .collect();
    if !gaps.is_empty() {
        add("nhay_coc", false, gaps.join(", "));
    }
    // Pháp lệnh (Ủy ban thường vụ Quốc hội) không có câu "thông qua"; chỉ xét luật, bộ luật, hiến pháp.
    if chinh
        && d.loai != "Pháp lệnh"
        && d.so_dieu > 0
        && !d.cau_truc.iter().any(|n| {
            // "Phần cuối" chỉ có chữ ký (tách từ điều cuối) không thay được câu "... thông qua".
            n.kind == Kind::Cuoi && n.noi_dung.iter().any(|l| l.contains("thông qua"))
        })
    {
        add(
            "thieu_cau_ket",
            false,
            format!(
                "không thấy câu \"... thông qua ngày ...\" (Điều cuối: {})",
                so.last().map(|n| n.to_string()).unwrap_or_default()
            ),
        );
    }
    out
}

const LOI: [&str; 3] = ["thieu_phan", "con_dong_noi", "khong_tach_duoc_dieu"];

const MO_TA: [(&str, &str); 8] = [
    (
        "thieu_phan",
        "Thiếu phần file nguồn (văn bản chia nhiều số Công báo)",
    ),
    (
        "con_dong_noi",
        "Còn dòng \"Xem tiếp Công báo\": nội dung chưa ghép đủ",
    ),
    (
        "khong_tach_duoc_dieu",
        "Có nội dung nhưng không tách được điều",
    ),
    ("nhay_coc", "Số điều nhảy cóc"),
    ("khong_bat_dau_dieu_1", "Không bắt đầu từ Điều 1"),
    ("thieu_cau_ket", "Không thấy câu kết \"... thông qua\""),
    (
        "nguon_chi_co_bia",
        "File nguồn chỉ có trang bìa / lệnh công bố",
    ),
    ("chua_co_toan_van", "Chưa có toàn văn"),
];

/// Ghi data/kiem-tra.json và docs/KIEM_TRA.md; trả về danh sách vấn đề.
pub fn ghi(root: &Path, docs: &[VanBan]) -> Result<Vec<VanDe>> {
    // Lỗi đã biết do chính nguồn (vd. một phần file trả HTTP 500 ở cả bản Word lẫn PDF): người rà
    // ghi vào data/kiem-tra-chap-nhan.json {"<id>": "lý do"}; lỗi đó hạ thành cảnh báo, vẫn hiện
    // trong báo cáo và trên trang văn bản.
    // Gói goi/ dùng chung file chấp nhận của repo (goi/ không nằm trong git).
    let mut chap_nhan: std::collections::BTreeMap<String, String> = Default::default();
    for dir in [Some(root), root.parent()].into_iter().flatten() {
        if let Ok(b) = std::fs::read(dir.join("data/kiem-tra-chap-nhan.json")) {
            let m: std::collections::BTreeMap<String, String> = serde_json::from_slice(&b)?;
            chap_nhan.extend(m);
        }
    }
    let mut all: Vec<VanDe> = docs.iter().flat_map(kiem).collect();
    for v in all.iter_mut().filter(|v| v.loi) {
        if let Some(ly_do) = chap_nhan.get(&v.id) {
            v.loi = false;
            v.chi_tiet = format!("{} (đã chấp nhận: {ly_do})", v.chi_tiet);
        }
    }
    all.sort_by(|a, b| (a.muc, &a.id).cmp(&(b.muc, &b.id)));
    let loi = all.iter().filter(|v| v.loi).count();
    #[derive(Serialize)]
    struct Out<'a> {
        so_van_ban: usize,
        so_loi: usize,
        so_canh_bao: usize,
        van_de: &'a [VanDe],
    }
    crate::store::write_json(
        &root.join("data/kiem-tra.json"),
        &Out {
            so_van_ban: docs.len(),
            so_loi: loi,
            so_canh_bao: all.len() - loi,
            van_de: &all,
        },
    )?;
    let mut md = String::new();
    md.push_str("# Kiểm tra độ đầy đủ của kho\n\n");
    md.push_str("Sinh tự động bởi `luat build` (module `src/kiem.rs`). Không sửa tay.\n\n");
    md.push_str(&format!(
        "Đã kiểm {} văn bản: **{} lỗi**, {} cảnh báo. CI chạy `luat kiem-tra` và báo đỏ khi có lỗi.\n\n",
        crate::build::fmt_num(docs.len()),
        loi,
        all.len() - loi
    ));
    md.push_str("| Mục | Mức | Số văn bản |\n|---|---|---|\n");
    for (k, t) in MO_TA {
        let n = all.iter().filter(|v| v.muc == k).count();
        let muc = if LOI.contains(&k) {
            "Lỗi"
        } else {
            "Cảnh báo"
        };
        md.push_str(&format!("| {t} | {muc} | {n} |\n"));
    }
    for (k, t) in MO_TA {
        let items: Vec<&VanDe> = all.iter().filter(|v| v.muc == k).collect();
        if items.is_empty() {
            continue;
        }
        md.push_str(&format!("\n## {t}\n\n"));
        for v in items {
            md.push_str(&format!(
                "- [{}](../{}) ({}): {}\n",
                v.so_ky_hieu,
                v.kb_path,
                v.id,
                v.chi_tiet.replace('\n', " ")
            ));
        }
    }
    write_if_changed(&root.join("docs/KIEM_TRA.md"), md.as_bytes())?;
    Ok(all)
}
