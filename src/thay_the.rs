//! Luật mới thay cả luật cũ: tìm điều nào của luật cũ ứng với điều nào của luật mới.
//!
//! Luật thay thế không nói "Điều 62 cũ nay là Điều 79", nên phải ghép theo chữ: tên điều và độ giống
//! nội dung (cosin trên từ và cặp từ, từ càng hiếm trong hai luật càng nặng). Mỗi điều ghép với
//! nhiều nhất một điều. Điều không ghép được vẫn có thể gần giống một điều đã có cặp (điều cũ bị
//! tách đôi, hoặc hai điều cũ gộp lại): khi đó ghi điều gần nhất để người đọc tự xem.

use crate::sua_doi::{gap, Dieu};
use std::collections::{HashMap, HashSet};

/// Dưới mức này không coi là cùng một điều. Chọn bằng cách đối chiếu với các điều trùng tên
/// (xem `luat thay-doi --thay-the`).
const NGUONG: f32 = 0.42;
/// Điều bị viết lại nhiều: chấp nhận điểm thấp hơn nếu hai điều rõ là gần nhau nhất.
const NGUONG_THAP: f32 = 0.2;
const BO_XA: f32 = 1.4;
/// Khi điểm chung thấp, tên hai điều ít nhất phải có chút gì giống nhau.
const TEN_TOI_THIEU: f32 = 0.12;
/// Phần của tên điều trong điểm ghép.
const PHAN_TEN: f32 = 0.3;

/// Các điều của hai luật đã ghép; chỉ số trỏ vào hai danh sách điều đưa vào.
#[derive(Debug, Clone, Default)]
pub struct Ghep {
    /// Điều mới → điều cũ.
    pub moi: Vec<Doi>,
    /// Điều cũ → điều mới.
    pub cu: Vec<Doi>,
    /// Theo điều mới: cặp chỉ gần giống nhau, ghép kém chắc hơn.
    pub yeu: Vec<bool>,
}

/// Bên kia của một điều.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Doi {
    /// Ghép thành cặp.
    Cap(usize),
    /// Không có cặp, nhưng gần giống điều này (vốn đã có cặp khác).
    Gan(usize),
    Khong,
}

impl Ghep {
    pub fn so_cap(&self) -> usize {
        self.moi.iter().filter(|d| matches!(d, Doi::Cap(_))).count()
    }
}

/// Véc-tơ thưa của một đoạn: khóa là từ hoặc cặp từ.
type VecTu = HashMap<u64, f32>;

/// Đánh số từ để so cho nhanh; 0 dành cho "không có từ".
#[derive(Default)]
struct BangTu(HashMap<String, u32>);

impl BangTu {
    fn so<'a>(&mut self, dong: impl IntoIterator<Item = &'a str>) -> Vec<u32> {
        let mut out = Vec::new();
        for l in dong {
            for w in gap(l).split(|c: char| !c.is_alphanumeric()) {
                if w.is_empty() {
                    continue;
                }
                let n = self.0.len() as u32 + 1;
                out.push(match self.0.get(w) {
                    Some(k) => *k,
                    None => *self.0.entry(w.to_string()).or_insert(n),
                });
            }
        }
        out
    }
}

/// Số lần của từng từ và từng cặp từ liền nhau.
fn dem(tu: &[u32]) -> VecTu {
    let mut m = VecTu::new();
    for w in tu {
        *m.entry(u64::from(*w)).or_default() += 1.0;
    }
    for w in tu.windows(2) {
        *m.entry(u64::from(w[0]) << 32 | u64::from(w[1]))
            .or_default() += 1.0;
    }
    m
}

/// Cosin của từng đoạn cũ với từng đoạn mới, từ hiếm nặng hơn: `[i * moi.len() + j]`.
fn cosin(cu: &[VecTu], moi: &[VecTu]) -> Vec<f32> {
    let n = (cu.len() + moi.len()) as f32;
    let mut hiem: HashMap<u64, f32> = HashMap::new();
    for k in cu.iter().chain(moi).flat_map(HashMap::keys) {
        *hiem.entry(*k).or_default() += 1.0;
    }
    for x in hiem.values_mut() {
        *x = (1.0 + n / *x).ln();
    }
    // Khóa xếp thứ tự để cộng số thực luôn cùng một trình tự, kết quả giống nhau mọi lần chạy.
    let chuan = |v: &VecTu| {
        let mut v: Vec<(u64, f32)> = v
            .iter()
            .map(|(k, x)| (*k, (1.0 + x.ln()) * hiem[k]))
            .collect();
        v.sort_by_key(|x| x.0);
        let dai = v.iter().map(|x| x.1 * x.1).sum::<f32>().sqrt();
        for x in &mut v {
            x.1 /= dai.max(f32::EPSILON);
        }
        v
    };
    let mut nguoc: HashMap<u64, Vec<(usize, f32)>> = HashMap::new();
    for (j, v) in moi.iter().enumerate() {
        for (k, x) in chuan(v) {
            nguoc.entry(k).or_default().push((j, x));
        }
    }
    let mut out = vec![0f32; cu.len() * moi.len()];
    for (v, hang) in cu.iter().zip(out.chunks_mut(moi.len().max(1))) {
        for (k, x) in chuan(v) {
            for (j, y) in nguoc.get(&k).into_iter().flatten() {
                hang[*j] += x * y;
            }
        }
    }
    out
}

/// Bảng điểm giống nhau và riêng điểm của tên: `[i * moi.len() + j]` là điều cũ i với điều mới j.
fn bang_diem(cu: &[Dieu], moi: &[Dieu], phan_ten: f32) -> (Vec<f32>, Vec<f32>) {
    let mut tu = BangTu::default();
    let mut ten =
        |ds: &[Dieu]| -> Vec<VecTu> { ds.iter().map(|d| dem(&tu.so([d.ten.as_str()]))).collect() };
    let t = cosin(&ten(cu), &ten(moi));
    let mut than = |ds: &[Dieu]| -> Vec<VecTu> {
        ds.iter()
            .map(|d| dem(&tu.so(d.dong.iter().map(String::as_str))))
            .collect()
    };
    let n = cosin(&than(cu), &than(moi));
    let chung = t
        .iter()
        .zip(n)
        .map(|(t, n)| phan_ten * t + (1.0 - phan_ten) * n)
        .collect();
    (chung, t)
}

/// Ghép điều của luật cũ với điều của luật mới.
pub fn ghep(cu: &[Dieu], moi: &[Dieu]) -> Ghep {
    ghep_theo(cu, moi, PHAN_TEN)
}

fn ghep_theo(cu: &[Dieu], moi: &[Dieu], phan_ten: f32) -> Ghep {
    let m = moi.len();
    let (diem, ten) = bang_diem(cu, moi, phan_ten);
    let mut ung: Vec<(usize, usize)> = (0..cu.len())
        .flat_map(|i| (0..m).map(move |j| (i, j)))
        .filter(|(i, j)| diem[i * m + j] >= NGUONG_THAP)
        .collect();
    ung.sort_by(|a, b| {
        diem[b.0 * m + b.1]
            .total_cmp(&diem[a.0 * m + a.1])
            .then(a.cmp(b))
    });
    let mut g = Ghep {
        moi: vec![Doi::Khong; m],
        cu: vec![Doi::Khong; cu.len()],
        yeu: vec![false; m],
    };
    // Vòng 1: giống rõ thì ghép, cặp giống nhất trước.
    let cap = |g: &mut Ghep, i: usize, j: usize| {
        g.cu[i] = Doi::Cap(j);
        g.moi[j] = Doi::Cap(i);
    };
    for &(i, j) in &ung {
        if diem[i * m + j] >= NGUONG && g.cu[i] == Doi::Khong && g.moi[j] == Doi::Khong {
            cap(&mut g, i, j);
        }
    }
    // Vòng 2: điều bị viết lại nhiều. Chỉ ghép khi trong các điều còn lại, hai điều là gần nhất của
    // nhau và bỏ xa điều đứng nhì.
    let con: Vec<(usize, usize)> = ung
        .iter()
        .copied()
        .filter(|&(i, j)| g.cu[i] == Doi::Khong && g.moi[j] == Doi::Khong)
        .collect();
    for &(i, j) in &con {
        let nhi = con
            .iter()
            .filter(|&&(a, b)| (a == i) != (b == j))
            .map(|&(a, b)| diem[a * m + b])
            .fold(0.0, f32::max);
        // `phan_ten` bằng 0 là lúc đối chiếu, không được nhìn tên.
        let ten_hop = phan_ten == 0.0 || ten[i * m + j] >= TEN_TOI_THIEU;
        if ten_hop && diem[i * m + j] >= nhi * BO_XA {
            cap(&mut g, i, j);
            g.yeu[j] = true;
        }
    }
    // `ung` xếp giống nhất trước nên lần gặp đầu là điều gần nhất.
    for (i, j) in ung.into_iter().filter(|(i, j)| diem[i * m + j] >= NGUONG) {
        if g.cu[i] == Doi::Khong {
            g.cu[i] = Doi::Gan(j);
        }
        if g.moi[j] == Doi::Khong {
            g.moi[j] = Doi::Gan(i);
        }
    }
    g
}

/// Đối chiếu độc lập: ghép chỉ bằng nội dung (không nhìn tên) rồi so với các điều có tên trùng hẳn
/// và chỉ xuất hiện một lần ở mỗi bên. Trả (số cặp ghép đúng, ghép sang điều khác, số cặp trùng tên).
pub fn doi_chieu_ten(cu: &[Dieu], moi: &[Dieu]) -> (usize, usize, usize) {
    let bang = |ds: &[Dieu]| {
        let mut m: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, d) in ds.iter().enumerate() {
            m.entry(gap(d.ten.trim().trim_end_matches('.')))
                .or_default()
                .push(i);
        }
        m
    };
    let (a, b) = (bang(cu), bang(moi));
    let g = ghep_theo(cu, moi, 0.0);
    let (mut dung, mut sai, mut tong) = (0, 0, 0);
    for (t, i) in &a {
        let (Some(j), [i]) = (b.get(t), i.as_slice()) else {
            continue;
        };
        let ([j], false) = (j.as_slice(), t.is_empty()) else {
            continue;
        };
        tong += 1;
        match g.moi[*j] {
            Doi::Cap(k) if k == *i => dung += 1,
            Doi::Cap(_) => sai += 1,
            _ => {}
        }
    }
    (dung, sai, tong)
}

/// Các số điều bị hụt trong một văn bản đáng ra đánh số liền từ 1. Nguồn thiếu trang hoặc OCR hỏng
/// thì điều có thật lại không thấy, và máy sẽ báo nhầm là "điều mới".
pub fn dieu_hut(ds: &[Dieu]) -> Vec<u32> {
    let co: HashSet<u32> = ds.iter().filter_map(|d| d.so.parse().ok()).collect();
    let het = co.iter().max().copied().unwrap_or(0);
    (1..=het).filter(|n| !co.contains(n)).collect()
}

/// Mấy điều cuối của một luật luôn có điều về hiệu lực hoặc hướng dẫn thi hành; không thấy là bản
/// trong kho bị cụt.
pub fn cut_duoi(ds: &[Dieu]) -> bool {
    !ds.iter().rev().take(6).any(|d| {
        let g = gap(&format!("{} {}", d.ten, d.dong.join(" ")));
        g.contains("hieu luc")
            || g.contains("huong dan thi hanh")
            || g.contains("quy đinh chi tiet")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(so: &str, ten: &str, dong: &[&str]) -> Dieu {
        Dieu {
            so: so.into(),
            ten: ten.into(),
            dong: dong.iter().map(|s| s.to_string()).collect(),
            da_sua: Vec::new(),
            thieu: Vec::new(),
        }
    }

    #[test]
    fn ghep_theo_noi_dung_du_doi_so_va_doi_ten() {
        let cu = [
            d(
                "1",
                "Phạm vi điều chỉnh",
                &["Luật này quy định về quyền sử dụng đất và trách nhiệm của Nhà nước."],
            ),
            d(
                "2",
                "Thu hồi đất vì mục đích quốc phòng",
                &["Nhà nước thu hồi đất để làm nơi đóng quân, căn cứ quân sự, ga, cảng quân sự."],
            ),
            d(
                "3",
                "Hộ gia đình",
                &["Hộ gia đình sử dụng đất nông nghiệp được thừa kế, tặng cho."],
            ),
        ];
        let moi = [
            d("1", "Phạm vi điều chỉnh", &["Luật này quy định về quyền sử dụng đất, chế độ sở hữu và trách nhiệm của Nhà nước."]),
            d("2", "Ngân hàng đất", &["Tổ chức phát triển quỹ quản lý tiền ứng vốn và bồi thường."]),
            d("78", "Thu hồi đất cho quốc phòng, an ninh", &["Nhà nước thu hồi đất để làm nơi đóng quân, căn cứ quân sự, ga, cảng quân sự, thông tin quân sự."]),
        ];
        let g = ghep(&cu, &moi);
        assert_eq!(g.moi, [Doi::Cap(0), Doi::Khong, Doi::Cap(1)]);
        assert_eq!(g.cu, [Doi::Cap(0), Doi::Cap(2), Doi::Khong]);
        assert_eq!(g.so_cap(), 2);
    }

    /// Điều cũ tách làm hai: một điều được ghép, điều kia chỉ ghi là gần giống.
    #[test]
    fn dieu_tach_doi_ghi_dieu_gan_nhat() {
        let cu = [d(
            "5",
            "Hồ sơ và thời hạn cấp phép",
            &[
                "1. Hồ sơ gồm đơn đề nghị, bản vẽ thiết kế và giấy tờ về đất.",
                "2. Thời hạn cấp phép là 20 ngày kể từ ngày nhận đủ hồ sơ hợp lệ.",
            ],
        )];
        let moi = [
            d(
                "7",
                "Hồ sơ cấp phép",
                &["Hồ sơ gồm đơn đề nghị, bản vẽ thiết kế và giấy tờ về đất."],
            ),
            d(
                "8",
                "Thời hạn cấp phép",
                &["Thời hạn cấp phép là 20 ngày kể từ ngày nhận đủ hồ sơ hợp lệ."],
            ),
        ];
        let g = ghep(&cu, &moi);
        assert_eq!(g.so_cap(), 1);
        assert!(g.moi.contains(&Doi::Gan(0)), "{g:?}");
    }

    #[test]
    fn nhan_ra_ban_thieu_dieu() {
        let ds = [
            d("1", "Phạm vi", &[]),
            d("3", "Giải thích từ ngữ", &[]),
            d("3a", "", &[]),
            d("4", "Hiệu lực thi hành", &[]),
        ];
        assert_eq!(dieu_hut(&ds), [2]);
        assert!(!cut_duoi(&ds));
        assert!(cut_duoi(&ds[..2]));
    }
}
