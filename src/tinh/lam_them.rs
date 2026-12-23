//! Tiền lương làm thêm giờ và làm việc ban đêm (Điều 98 Bộ luật Lao động; Điều 55 tới Điều 57 Nghị
//! định 145/2020/NĐ-CP).

use super::phan;

/// Loại giờ làm được trả thêm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gio {
    /// Giờ ban đêm nằm trong ca bình thường: chỉ tính phần trả thêm.
    DemTrongCa,
    ThuongNgay,
    ThuongDem,
    /// Làm thêm đêm ngày thường, trước đó cùng ngày đã làm thêm ban ngày.
    ThuongDemSauNgay,
    NghiNgay,
    NghiDem,
    LeNgay,
    LeDem,
}

impl Gio {
    /// Mức trả ít nhất, phần trăm tiền lương giờ thực trả của ngày làm việc bình thường.
    pub fn phan_tram(self) -> i64 {
        // Làm thêm ban đêm: mức ban ngày, cộng 30%, cộng 20% tiền lương giờ ban ngày của ngày đó.
        let dem = |ngay: i64, gio_ngay: i64| ngay + 30 + gio_ngay * 20 / 100;
        match self {
            Self::DemTrongCa => 30,
            Self::ThuongNgay => 150,
            Self::ThuongDem => dem(150, 100),
            Self::ThuongDemSauNgay => dem(150, 150),
            Self::NghiNgay => 200,
            Self::NghiDem => dem(200, 200),
            Self::LeNgay => 300,
            Self::LeDem => dem(300, 300),
        }
    }
}

/// Giới hạn làm thêm trong một tháng, tính bằng phần trăm giờ.
pub const TRAN_THANG: i64 = 40 * 100;

/// Tiền của `gio` (phần trăm giờ: 250 là 2,5 giờ) loại `loai`; `gio_thang` là số giờ làm việc bình
/// thường trong tháng ứng với `luong`.
pub fn tien(luong: i64, gio_thang: i64, loai: Gio, gio: i64) -> i64 {
    phan(luong, gio * loai.phan_tram(), gio_thang * 10_000)
}

/// Tiền lương một giờ, để hiện cho người xem.
pub fn mot_gio(luong: i64, gio_thang: i64) -> i64 {
    phan(luong, 1, gio_thang)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn muc_tra() {
        for (g, m) in [
            (Gio::DemTrongCa, 30),
            (Gio::ThuongNgay, 150),
            (Gio::ThuongDem, 200),
            (Gio::ThuongDemSauNgay, 210),
            (Gio::NghiNgay, 200),
            (Gio::NghiDem, 270),
            (Gio::LeNgay, 300),
            (Gio::LeDem, 390),
        ] {
            assert_eq!(g.phan_tram(), m, "{g:?}");
        }
    }

    /// Lương 10.400.000 đồng, 26 ngày × 8 giờ = 208 giờ, tức 50.000 đồng một giờ.
    #[test]
    fn tien_lam_them() {
        let t = |l, g| tien(10_400_000, 208, l, g);
        assert_eq!(mot_gio(10_400_000, 208), 50_000);
        assert_eq!(t(Gio::ThuongNgay, 1000), 750_000);
        assert_eq!(t(Gio::NghiDem, 250), 337_500);
        assert_eq!(t(Gio::LeDem, 800), 1_560_000);
        assert_eq!(t(Gio::DemTrongCa, 4000), 600_000);
        // Không làm tròn tiền lương giờ trước khi nhân: 10 triệu ÷ 208 giờ × 10 giờ × 150%.
        assert_eq!(tien(10_000_000, 208, Gio::ThuongNgay, 1000), 721_154);
    }
}
