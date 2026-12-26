//! Thuế giá trị gia tăng và thuế thu nhập cá nhân của hộ kinh doanh, cá nhân kinh doanh, cá nhân cho
//! thuê bất động sản (Điều 7 Luật Thuế thu nhập cá nhân 2025; Nghị định 68/2026/NĐ-CP).

use super::phan;

const TY: i64 = 1_000_000_000;
/// Doanh thu năm từ mức này trở xuống không phải nộp hai loại thuế (Nghị định 141/2026/NĐ-CP).
pub const NGUONG: i64 = TY;
/// Trên mức này thuế suất theo lợi nhuận là 17%, và đến hết năm 2026 phải tính theo lợi nhuận.
const NGUONG_SUAT_15: i64 = 3 * TY;

/// Trên mức này phải tính thuế thu nhập cá nhân theo lợi nhuận. Luật 33/2026/QH16 (khoản 2 Điều 3,
/// khoản 2 Điều 4) nâng lên 10 tỷ đồng từ kỳ tính thuế 2027; thuế suất theo lợi nhuận giữ nguyên.
pub fn nguong_loi_nhuan(nam: i32) -> i64 {
    if nam >= 2027 {
        10 * TY
    } else {
        NGUONG_SUAT_15
    }
}
/// Doanh thu năm không quá mức này được giảm 30% thuế thu nhập cá nhân của năm 2026, 2027.
pub const NGUONG_GIAM: i64 = 10 * TY;

/// Nhóm ngành nghề với hai tỷ lệ trên doanh thu, phần nghìn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nhom {
    pub gtgt: i64,
    pub tncn: i64,
}

/// Hàng hóa; dịch vụ; sản xuất, vận tải, dịch vụ gắn với hàng hóa; nội dung số, cho thuê tài sản; khác.
pub const NHOM: [Nhom; 5] = [
    Nhom { gtgt: 10, tncn: 5 },
    Nhom { gtgt: 50, tncn: 20 },
    Nhom { gtgt: 30, tncn: 15 },
    Nhom { gtgt: 50, tncn: 50 },
    Nhom { gtgt: 20, tncn: 10 },
];

pub const CHO_THUE: Nhom = Nhom { gtgt: 50, tncn: 50 };

fn giam_30(thue: i64, tong: i64) -> i64 {
    if tong <= NGUONG_GIAM {
        phan(thue, 30, 100)
    } else {
        0
    }
}

/// Thuế thu nhập cá nhân tính theo một cách.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tncn {
    pub truoc_giam: i64,
    pub giam: i64,
    pub thue: i64,
}

impl Tncn {
    fn new(truoc_giam: i64, tong: i64) -> Self {
        let giam = giam_30(truoc_giam, tong);
        Self {
            truoc_giam,
            giam,
            thue: truoc_giam - giam,
        }
    }
}

/// Doanh thu của một nhóm: phần được trừ trong mức 1 tỷ đồng và thuế tính ra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dong {
    pub doanh_thu: i64,
    pub gtgt: i64,
    pub tru: i64,
    pub tncn: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ra {
    pub tong: i64,
    pub dong: [Dong; 5],
    pub gtgt: i64,
    /// Theo tỷ lệ trên doanh thu; `None` khi doanh thu trên `nguong_loi_nhuan` của năm.
    pub theo_doanh_thu: Option<Tncn>,
    /// Theo lợi nhuận; `None` khi không nhập chi phí.
    pub theo_loi_nhuan: Option<LoiNhuan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoiNhuan {
    pub thu_nhap: i64,
    /// Phần trăm.
    pub suat: i64,
    pub thue: Tncn,
}

/// `nam`: năm tính thuế. `giam_gtgt`: hàng hóa, dịch vụ được giảm 20% tỷ lệ tính thuế giá trị gia tăng.
/// `None` khi doanh thu chưa vượt mức phải nộp thuế.
pub fn tinh(nam: i32, doanh_thu: [i64; 5], chi_phi: Option<i64>, giam_gtgt: bool) -> Option<Ra> {
    let tong: i64 = doanh_thu.iter().sum();
    if tong <= NGUONG {
        return None;
    }
    let mut dong = [Dong {
        doanh_thu: 0,
        gtgt: 0,
        tru: 0,
        tncn: 0,
    }; 5];
    // Mức trừ 1 tỷ đồng dành cho nhóm có thuế suất cao trước: cách có lợi nhất cho người nộp thuế.
    let mut thu_tu = [0, 1, 2, 3, 4];
    thu_tu.sort_by_key(|&i| -NHOM[i].tncn);
    let mut con = NGUONG;
    for i in thu_tu {
        let (dt, n) = (doanh_thu[i], NHOM[i]);
        let tru = dt.min(con);
        con -= tru;
        dong[i] = Dong {
            doanh_thu: dt,
            gtgt: phan(dt, n.gtgt * if giam_gtgt { 80 } else { 100 }, 100_000),
            tru,
            tncn: phan(dt - tru, n.tncn, 1000),
        };
    }
    let theo_doanh_thu =
        (tong <= nguong_loi_nhuan(nam)).then(|| Tncn::new(dong.iter().map(|d| d.tncn).sum(), tong));
    let theo_loi_nhuan = chi_phi.map(|c| {
        let thu_nhap = (tong - c).max(0);
        let suat = match tong {
            ..=NGUONG_SUAT_15 => 15,
            t if t <= 50 * TY => 17,
            _ => 20,
        };
        LoiNhuan {
            thu_nhap,
            suat,
            thue: Tncn::new(phan(thu_nhap, suat, 100), tong),
        }
    });
    Some(Ra {
        tong,
        dong,
        gtgt: dong.iter().map(|d| d.gtgt).sum(),
        theo_doanh_thu,
        theo_loi_nhuan,
    })
}

/// Cho thuê bất động sản, trừ kinh doanh lưu trú: (thuế giá trị gia tăng, thuế thu nhập cá nhân).
pub fn cho_thue(doanh_thu: i64) -> Option<(i64, Tncn)> {
    (doanh_thu > NGUONG).then(|| {
        (
            phan(doanh_thu, CHO_THUE.gtgt, 1000),
            Tncn::new(phan(doanh_thu - NGUONG, CHO_THUE.tncn, 1000), doanh_thu),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TR: i64 = 1_000_000;

    #[test]
    fn duoi_nguong() {
        assert_eq!(tinh(2026, [1_000 * TR, 0, 0, 0, 0], Some(0), true), None);
        assert_eq!(cho_thue(1_000 * TR), None);
    }

    /// Tạp hóa bán 2 tỷ đồng, chi phí 1,8 tỷ: 5 triệu theo doanh thu, 30 triệu theo lợi nhuận.
    #[test]
    fn mot_nganh() {
        let r = tinh(2026, [2_000 * TR, 0, 0, 0, 0], Some(1_800 * TR), false).unwrap();
        assert_eq!(r.gtgt, 20 * TR);
        let d = r.theo_doanh_thu.unwrap();
        assert_eq!(
            (d.truoc_giam, d.giam, d.thue),
            (5 * TR, 1_500_000, 3_500_000)
        );
        let l = r.theo_loi_nhuan.unwrap();
        assert_eq!((l.suat, l.thu_nhap, l.thue.thue), (15, 200 * TR, 21 * TR));
        // Giảm 20% tỷ lệ tính thuế giá trị gia tăng: 0,8% thay cho 1%.
        let g = tinh(2026, [2_000 * TR, 0, 0, 0, 0], None, true).unwrap();
        assert_eq!((g.gtgt, g.theo_loi_nhuan), (16 * TR, None));
    }

    /// Hàng hóa 1,2 tỷ và dịch vụ 800 triệu: trừ hết 800 triệu dịch vụ, còn 200 triệu trừ vào hàng hóa.
    #[test]
    fn tru_nganh_thue_cao_truoc() {
        let r = tinh(2026, [1_200 * TR, 800 * TR, 0, 0, 0], None, false).unwrap();
        assert_eq!((r.dong[1].tru, r.dong[0].tru), (800 * TR, 200 * TR));
        assert_eq!((r.dong[1].tncn, r.dong[0].tncn), (0, 5 * TR));
        assert_eq!(r.gtgt, 52 * TR);
    }

    #[test]
    fn theo_loi_nhuan() {
        let r = tinh(2026, [0, 0, 5_000 * TR, 0, 0], Some(4_000 * TR), false).unwrap();
        assert_eq!(r.theo_doanh_thu, None);
        let l = r.theo_loi_nhuan.unwrap();
        assert_eq!((l.suat, l.thue.thue), (17, 119 * TR));
        // Trên 10 tỷ đồng: không giảm 30%. Lỗ thì không có thuế thu nhập cá nhân.
        let r = tinh(2026, [60_000 * TR, 0, 0, 0, 0], Some(50_000 * TR), false).unwrap();
        let l = r.theo_loi_nhuan.unwrap();
        assert_eq!((l.suat, l.thue.giam, l.thue.thue), (20, 0, 2_000 * TR));
        let r = tinh(2026, [4_000 * TR, 0, 0, 0, 0], Some(5_000 * TR), false).unwrap();
        assert_eq!(r.theo_loi_nhuan.unwrap().thue.thue, 0);
    }

    /// Từ kỳ tính thuế 2027, doanh thu đến 10 tỷ đồng được chọn tính theo doanh thu.
    #[test]
    fn nam_2027() {
        let r = tinh(2027, [5_000 * TR, 0, 0, 0, 0], Some(4_000 * TR), false).unwrap();
        assert_eq!(r.theo_doanh_thu.unwrap().thue, 14 * TR);
        let l = r.theo_loi_nhuan.unwrap();
        assert_eq!((l.suat, l.thue.thue), (17, 119 * TR));
        let co = |tong| {
            tinh(2027, [tong, 0, 0, 0, 0], None, false)
                .unwrap()
                .theo_doanh_thu
                .is_some()
        };
        assert!(co(10_000 * TR));
        assert!(!co(10_000 * TR + 1));
    }

    #[test]
    fn cho_thue_nha() {
        let (gtgt, t) = cho_thue(1_200 * TR).unwrap();
        assert_eq!((gtgt, t.truoc_giam, t.thue), (60 * TR, 10 * TR, 7 * TR));
    }
}
