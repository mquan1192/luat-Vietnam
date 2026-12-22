//! Khối "AI chọn": mô hình xếp lại (cross-encoder, `crate::nghia::XepLai`) chấm lại các điều đầu
//! của trang kết quả, trộn với thứ tự cũ, đưa 3 điều hợp câu hỏi nhất lên đầu trang.
//!
//! Trang `/tim` trả ngay kết quả tìm nhanh và một khung giữ chỗ; trình duyệt gọi `/tim/ai` để lấy
//! khối này (khoảng 1–2 giây trên CPU). Đo trên 115 câu có đáp án (21/12/2026): điều đúng đứng đầu
//! 49 → 61, trong 3 điều đầu 61 → 71.

use anyhow::Result;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use super::hang_cho::{HangCho, Muc};
use super::search::{Hit, Results};

/// Số điều đầu của trang kết quả đưa cho mô hình chấm lại.
pub const SO_UNG_VIEN: usize = 20;
/// Số điều hiện trong khối.
pub const SO_CHON: usize = 3;
/// Hằng số trộn hạng (RRF), cùng giá trị với `search::NGHIA_K`.
const K: f32 = 10.0;
/// Mỗi điều đưa vào mô hình tối đa chừng này ký tự (mô hình còn cắt ở `XEP_LAI_TOKEN`).
const KY_TU: usize = 2500;
/// Điểm cao nhất (logit) dưới mức này: mô hình thấy không điều nào hợp, ghi nhật ký "kem".
/// Đo 22/12/2026: 4 câu kho không có đáp án đều từ -2,02 trở xuống; 95% câu AI chọn đúng từ -2,0 trở lên.
pub const DIEM_KEM: f32 = -2.0;

/// Hàng chờ của khối này: một lượt chấm mỗi lúc, tối đa 30 câu đứng chờ, nhớ 2.000 câu gần nhất.
/// Kết quả nhớ trong bộ nhớ của tiến trình, nên dữ liệu đổi (máy chủ chạy lại) thì tính lại.
const HANG: Muc = Muc {
    cho: 30,
    nho: 2000,
    bo_sau: Duration::from_secs(10),
    nho_loi: Duration::from_secs(30),
};
/// Mỗi lần trình duyệt hỏi, máy chủ giữ kết nối tối đa chừng này để chờ kết quả.
pub const GIU_KET_NOI: Duration = Duration::from_secs(2);
/// Như trên, khi còn câu khác đứng trước: trả lời sớm để trang hiện số thứ tự.
pub const GIU_KHI_XEP: Duration = Duration::from_millis(300);

/// Hai điều cùng số có tỷ lệ từ chung từ mức này trở lên là một điều (luật và văn bản hợp nhất).
const TRUNG: f32 = 0.8;

/// Một điều được chọn.
#[derive(Debug, Clone)]
pub struct Chon {
    pub hit: Hit,
    /// Điểm của mô hình (logit; càng cao càng hợp).
    pub diem: f32,
    /// Hạng của điều này trong danh sách tìm nhanh (từ 1).
    pub hang_cu: usize,
}

/// Kết quả một lượt chọn.
#[derive(Debug, Clone)]
pub struct KetQua {
    pub chon: Vec<Chon>,
    /// Thời gian chấm (mili giây), không tính lượt tìm.
    pub ms: u128,
    /// Số điều đã chấm.
    pub so_cham: usize,
    /// Không điều nào được mô hình cho là hợp.
    pub kem: bool,
    /// Điểm cao nhất trong các điều đã chấm.
    pub diem_cao: f32,
}

/// Hàm chấm: câu hỏi và các đoạn, trả điểm từng đoạn.
type Cham = Box<dyn Fn(&str, &[String]) -> Result<Vec<f32>> + Send + Sync>;

pub struct AiChon {
    cham: Cham,
    pub hang: HangCho<Arc<KetQua>>,
}

/// Các điều theo thứ tự trên trang kết quả (văn bản đầu nhóm, rồi từng điều trong đó).
pub fn ung_vien(r: &Results) -> Vec<Hit> {
    let tu_nhom = r.nhom.iter().flat_map(|n| n.dau.hits.iter());
    let ds: Vec<&Hit> = if r.nhom.is_empty() {
        r.hits.iter().collect()
    } else {
        tu_nhom.collect()
    };
    ds.into_iter()
        .filter(|h| h.kind == "dieu" && !h.anchor.is_empty())
        .take(SO_UNG_VIEN)
        .cloned()
        .collect()
}

/// Chữ của một điều đưa cho mô hình: "Điều N. Tên. Nội dung…".
fn van_dieu(
    data_root: &Path,
    id: &str,
    anchor: &str,
    cache: &mut HashMap<String, crate::build::VanBan>,
) -> String {
    if !cache.contains_key(id) {
        match super::search::load_doc(data_root, id) {
            Ok(d) => {
                cache.insert(id.to_string(), d);
            }
            Err(_) => return String::new(),
        }
    }
    let d = &cache[id];
    d.cau_truc
        .iter()
        .find(|n| {
            n.kind == crate::structure::Kind::Dieu && super::search::anchor_of(&n.so) == anchor
        })
        .map(|n| {
            let s = format!(
                "Điều {}. {}. {}",
                n.so,
                n.tieu_de.trim(),
                n.noi_dung.join(" ")
            );
            let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
            s.chars().take(KY_TU).collect()
        })
        .unwrap_or_default()
}

/// Trộn hạng cũ (vị trí `i`) với hạng theo điểm mô hình; trả chỉ số theo thứ tự mới.
pub fn tron(diem: &[f32]) -> Vec<usize> {
    let mut theo_diem: Vec<usize> = (0..diem.len()).collect();
    theo_diem.sort_by(|&a, &b| diem[b].total_cmp(&diem[a]).then(a.cmp(&b)));
    let mut hang_moi = vec![0usize; diem.len()];
    for (r, &i) in theo_diem.iter().enumerate() {
        hang_moi[i] = r;
    }
    let mut tong: Vec<(f32, usize)> = (0..diem.len())
        .map(|i| {
            (
                1.0 / (K + i as f32 + 1.0) + 1.0 / (K + hang_moi[i] as f32 + 1.0),
                i,
            )
        })
        .collect();
    tong.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    tong.into_iter().map(|x| x.1).collect()
}

/// Tỷ lệ từ chung của hai đoạn (Jaccard trên tập từ), 0..1.
fn giong(a: &str, b: &str) -> f32 {
    let tap = |s: &str| -> std::collections::HashSet<String> {
        s.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(String::from)
            .collect()
    };
    let (a, b) = (tap(a), tap(b));
    let chung = a.intersection(&b).count();
    let tat_ca = a.len() + b.len() - chung;
    if tat_ca == 0 {
        0.0
    } else {
        chung as f32 / tat_ca as f32
    }
}

impl AiChon {
    /// Nạp mô hình xếp lại ở `<mo_hinh>/xep-lai`.
    pub fn mo(mo_hinh: &Path, luong: usize) -> Result<Self> {
        let mh = crate::nghia::XepLai::mo(mo_hinh, luong)?;
        Self::voi(Box::new(move |q, van| mh.cham(q, van)))
    }

    /// Dùng hàm chấm cho trước (kiểm thử không cần mô hình).
    pub fn voi(cham: Cham) -> Result<Self> {
        Ok(AiChon {
            cham,
            hang: HangCho::mo("ai-chon", HANG)?,
        })
    }

    /// Chọn các điều hợp câu hỏi nhất trong kết quả `r`.
    pub fn chon(&self, data_root: &Path, q: &str, r: &Results) -> Result<KetQua> {
        let uv = ung_vien(r);
        let mut cache = HashMap::new();
        let van: Vec<String> = uv
            .iter()
            .map(|h| van_dieu(data_root, &h.id, &h.anchor, &mut cache))
            .collect();
        let t = std::time::Instant::now();
        let diem = (self.cham)(q, &van)?;
        let ms = t.elapsed().as_millis();
        let diem_cao = diem.iter().copied().fold(f32::MIN, f32::max);
        let kem = diem_cao < DIEM_KEM;
        let mut giu: Vec<usize> = Vec::with_capacity(SO_CHON);
        for i in tron(&diem) {
            if giu.len() == SO_CHON {
                break;
            }
            let trung = giu
                .iter()
                .any(|&j| uv[i].anchor == uv[j].anchor && giong(&van[i], &van[j]) >= TRUNG);
            if !van[i].is_empty() && !trung {
                giu.push(i);
            }
        }
        let chon = giu
            .into_iter()
            .map(|i| Chon {
                hit: uv[i].clone(),
                diem: diem[i],
                hang_cu: i + 1,
            })
            .collect();
        Ok(KetQua {
            chon,
            ms,
            so_cham: uv.len(),
            kem: kem && !uv.is_empty(),
            diem_cao,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn giong_nhan_ra_dieu_hop_nhat() {
        let luat = "Điều 56. Ly hôn theo yêu cầu của một bên. Khi vợ hoặc chồng yêu cầu ly hôn";
        let vbhn = "Điều 56. Ly hôn theo yêu cầu của một bên. Khi vợ hoặc chồng yêu cầu ly hôn [3]";
        assert!(giong(luat, vbhn) >= TRUNG);
        assert!(giong(luat, "Điều 56. Mức đóng bảo hiểm y tế của người lao động") < TRUNG);
        assert_eq!(giong("", ""), 0.0);
    }

    #[test]
    fn tron_giu_thu_tu_khi_mo_hinh_dong_y() {
        assert_eq!(tron(&[3.0, 2.0, 1.0]), [0, 1, 2]);
    }

    #[test]
    fn tron_dua_dieu_mo_hinh_cham_cao_len() {
        // Điều thứ 5 được mô hình chấm cao nhất: vượt các điều mô hình chấm thấp hơn nó.
        let d = [0.1, -1.0, -2.0, -3.0, 5.0];
        assert_eq!(tron(&d), [0, 1, 4, 2, 3]);
        assert!(tron(&[]).is_empty());
    }
}
