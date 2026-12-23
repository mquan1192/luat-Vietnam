//! Chế độ thai sản khi sinh con (Điều 53, Điều 58 tới Điều 60 Luật Bảo hiểm xã hội 2024; Điều 139 Bộ
//! luật Lao động; Điều 14 Luật Dân số 2025).

use super::{muc_tham_chieu, phan, Thang};

/// Từ tháng này, sinh con thứ hai mẹ nghỉ 7 tháng, cha nghỉ 10 ngày làm việc (Luật Dân số 2025).
pub const CON_HAI_TU: Thang = Thang(2026 * 12 + 6);

/// Một lần sinh.
#[derive(Debug, Clone, Copy)]
pub struct Sinh {
    pub thang: Thang,
    pub so_con: i32,
    /// Lúc sinh, người mẹ đang có đúng một con đẻ còn sống.
    pub con_hai: bool,
    pub phau_thuat: bool,
    pub duoi_32_tuan: bool,
}

impl Sinh {
    /// Được nghỉ theo mức sinh con thứ hai của Luật Dân số.
    pub fn huong_con_hai(&self) -> bool {
        self.con_hai && self.thang >= CON_HAI_TU
    }

    /// Số tháng người mẹ nghỉ. Sinh đôi ở lần có con thứ hai: luật chưa nói có cộng dồn hai mức hay
    /// không nên lấy mức cao hơn.
    pub fn thang_nghi_me(&self) -> i32 {
        let goc = 6 + (self.so_con - 1).max(0);
        if self.huong_con_hai() {
            goc.max(7)
        } else {
            goc
        }
    }

    /// Số ngày làm việc người cha nghỉ.
    pub fn ngay_nghi_cha(&self) -> i32 {
        let goc = match (self.so_con, self.phau_thuat) {
            (..=1, pt) if pt || self.duoi_32_tuan => 7,
            (..=1, _) => 5,
            (n, false) => 10 + 3 * (n - 2),
            (n, true) => 14 + 3 * (n - 2),
        };
        if self.huong_con_hai() {
            goc.max(10)
        } else {
            goc
        }
    }

    /// Trợ cấp một lần: 2 lần mức tham chiếu của tháng sinh cho mỗi con.
    pub fn mot_lan(&self) -> i64 {
        2 * muc_tham_chieu(self.thang) * i64::from(self.so_con)
    }

    /// Số ngày nghỉ dưỡng sức tối đa sau khi hết thời gian nghỉ sinh.
    pub fn ngay_duong_suc(&self) -> i32 {
        match self.so_con {
            2.. => 10,
            _ if self.phau_thuat => 7,
            _ => 5,
        }
    }
}

/// Trợ cấp của `ngay` ngày làm việc (khám thai, chồng nghỉ khi vợ sinh): tháng chia 24.
pub fn theo_ngay(binh_quan: i64, ngay: i32) -> i64 {
    phan(binh_quan, i64::from(ngay), 24)
}

/// Mức một ngày dưỡng sức: 30% mức tham chiếu.
pub fn mot_ngay_duong_suc(t: Thang) -> i64 {
    phan(muc_tham_chieu(t), 30, 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(nam: i32, thang: i32, so_con: i32) -> Sinh {
        Sinh {
            thang: Thang::new(nam, thang).unwrap(),
            so_con,
            con_hai: false,
            phau_thuat: false,
            duoi_32_tuan: false,
        }
    }

    #[test]
    fn me_nghi() {
        assert_eq!(s(2026, 12, 1).thang_nghi_me(), 6);
        assert_eq!(s(2026, 12, 3).thang_nghi_me(), 8);
        let hai = |nam, thang, n| {
            Sinh {
                con_hai: true,
                ..s(nam, thang, n)
            }
            .thang_nghi_me()
        };
        assert_eq!(
            (hai(2026, 6, 1), hai(2026, 7, 1), hai(2026, 7, 2)),
            (6, 7, 7)
        );
    }

    #[test]
    fn cha_nghi() {
        let n = |so_con, phau_thuat, duoi_32_tuan, con_hai| {
            Sinh {
                phau_thuat,
                duoi_32_tuan,
                con_hai,
                ..s(2026, 12, so_con)
            }
            .ngay_nghi_cha()
        };
        assert_eq!(n(1, false, false, false), 5);
        assert_eq!(n(1, true, false, false), 7);
        assert_eq!(n(1, false, true, false), 7);
        assert_eq!(n(2, false, true, false), 10);
        assert_eq!(n(3, false, false, false), 13);
        assert_eq!(n(2, true, false, false), 14);
        assert_eq!(n(3, true, false, false), 17);
        assert_eq!(n(1, true, false, true), 10);
        assert_eq!(n(2, true, false, true), 14);
    }

    #[test]
    fn tien() {
        assert_eq!(s(2026, 6, 1).mot_lan(), 4_680_000);
        assert_eq!(s(2026, 7, 2).mot_lan(), 10_120_000);
        assert_eq!(theo_ngay(12_000_000, 5), 2_500_000);
        assert_eq!(mot_ngay_duong_suc(Thang::new(2026, 7).unwrap()), 759_000);
    }
}
