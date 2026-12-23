//! Án phí Tòa án và tiền tạm ứng (Nghị quyết 326/2016/UBTVQH14, Danh mục án phí mục A).

use super::phan;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loai {
    DanSu,
    /// Chia di sản thừa kế, chia tài sản chung: mỗi người chịu theo phần mình được chia.
    ChiaTaiSan,
    LyHon,
    KinhDoanh,
    LaoDong,
    HanhChinh,
}

impl Loai {
    /// Án phí sơ thẩm khi yêu cầu không tính được bằng tiền.
    pub fn khong_gia_ngach(self) -> i64 {
        match self {
            Self::KinhDoanh => 3_000_000,
            _ => 300_000,
        }
    }

    pub fn phuc_tham(self) -> i64 {
        match self {
            Self::KinhDoanh => 2_000_000,
            _ => 300_000,
        }
    }

    /// Mỗi bên chịu theo phần tài sản được chia, không theo phần thắng thua.
    pub fn chia(self) -> bool {
        matches!(self, Self::ChiaTaiSan | Self::LyHon)
    }

    /// Bậc của phần giá trị `gia`: từ trên mức này, phí cố định, phần nghìn của phần vượt.
    pub fn bac(self, gia: i64) -> (i64, i64, i64) {
        const TR: i64 = 1_000_000;
        const CHUNG: [(i64, i64, i64); 4] = [
            (4_000 * TR, 112 * TR, 1),
            (2_000 * TR, 72 * TR, 20),
            (800 * TR, 36 * TR, 30),
            (400 * TR, 20 * TR, 40),
        ];
        const LAO_DONG: [(i64, i64, i64); 2] = [(2_000 * TR, 44 * TR, 1), (400 * TR, 12 * TR, 20)];
        let (bac, dau): (&[_], _) = if self == Self::LaoDong {
            (&LAO_DONG, 30)
        } else {
            (&CHUNG, 50)
        };
        bac.iter()
            .find(|b| gia > b.0)
            .copied()
            .unwrap_or((0, 0, dau))
    }

    /// Án phí sơ thẩm có giá ngạch của phần giá trị `gia`; phần bằng 0 thì không có án phí.
    pub fn theo_gia_tri(self, gia: i64) -> i64 {
        if gia <= 0 {
            return 0;
        }
        let (moc, co_dinh, ty_le) = self.bac(gia);
        (co_dinh + phan(gia - moc, ty_le, 1000)).max(self.khong_gia_ngach())
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Vao {
    pub loai: Loai,
    /// Giá trị tranh chấp và phần nguyên đơn được Tòa án chấp nhận hoặc được chia.
    pub gia_tri: Option<(i64, i64)>,
    pub rut_gon: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ra {
    /// Yêu cầu không tính được bằng tiền thì bên thua chịu cả; ở đây ghi cho trường hợp bị đơn thua.
    pub nguyen_don: i64,
    pub bi_don: i64,
    pub tam_ung: i64,
    pub phuc_tham: i64,
}

/// Án phí sơ thẩm của mỗi bên. Vụ ly hôn: nguyên đơn chịu thêm phần không có giá ngạch.
pub fn tinh(v: &Vao) -> Ra {
    let l = v.loai;
    let goc = l.khong_gia_ngach();
    let ly_hon = if l == Loai::LyHon { goc } else { 0 };
    let (nguyen, bi, ung) = match v.gia_tri {
        None if l == Loai::LyHon => (goc, 0, goc),
        None => (0, goc, goc),
        Some((gia, duoc)) => {
            let duoc = duoc.clamp(0, gia);
            let con = gia - duoc;
            // Chia tài sản thì yêu cầu của nguyên đơn là phần mình xin chia.
            let (nguyen, bi, yeu_cau) = if l.chia() {
                (l.theo_gia_tri(duoc), l.theo_gia_tri(con), duoc)
            } else {
                (l.theo_gia_tri(con), l.theo_gia_tri(duoc), gia)
            };
            let ung = phan(l.theo_gia_tri(yeu_cau), 1, 2).max(goc);
            (nguyen + ly_hon, bi, ung + ly_hon)
        }
    };
    let giam = |n: i64| if v.rut_gon { phan(n, 1, 2) } else { n };
    Ra {
        nguyen_don: giam(nguyen),
        bi_don: giam(bi),
        tam_ung: giam(ung),
        phuc_tham: giam(l.phuc_tham()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TR: i64 = 1_000_000;

    #[test]
    fn theo_danh_muc() {
        for (gia, phi) in [
            (0, 0),
            (5 * TR, 300_000),
            (6 * TR, 300_000),
            (100 * TR, 5 * TR),
            (400 * TR, 20 * TR),
            (500 * TR, 24 * TR),
            (800 * TR, 36 * TR),
            (1_000 * TR, 42 * TR),
            (2_000 * TR, 72 * TR),
            (3_000 * TR, 92 * TR),
            (4_000 * TR, 112 * TR),
            (10_000 * TR, 118 * TR),
        ] {
            assert_eq!(Loai::DanSu.theo_gia_tri(gia), phi, "{gia}");
        }
        assert_eq!(Loai::KinhDoanh.theo_gia_tri(60 * TR), 3 * TR);
        assert_eq!(Loai::KinhDoanh.theo_gia_tri(100 * TR), 5 * TR);
        for (gia, phi) in [
            (8 * TR, 300_000),
            (100 * TR, 3 * TR),
            (400 * TR, 12 * TR),
            (1_000 * TR, 24 * TR),
            (2_000 * TR, 44 * TR),
            (3_000 * TR, 45 * TR),
        ] {
            assert_eq!(Loai::LaoDong.theo_gia_tri(gia), phi, "{gia}");
        }
    }

    fn t(loai: Loai, gia_tri: Option<(i64, i64)>, rut_gon: bool) -> (i64, i64, i64) {
        let r = tinh(&Vao {
            loai,
            gia_tri,
            rut_gon,
        });
        (r.nguyen_don, r.bi_don, r.tam_ung)
    }

    /// Đòi 500 triệu, Tòa án chấp nhận 300 triệu.
    #[test]
    fn chia_theo_phan_thang() {
        assert_eq!(
            t(Loai::DanSu, Some((500 * TR, 300 * TR)), false),
            (10 * TR, 15 * TR, 12 * TR)
        );
        assert_eq!(
            t(Loai::DanSu, Some((500 * TR, 500 * TR)), true),
            (0, 12 * TR, 6 * TR)
        );
        assert_eq!(t(Loai::DanSu, None, false), (0, 300_000, 300_000));
        // Tạm ứng không thấp hơn mức không có giá ngạch.
        assert_eq!(
            t(Loai::DanSu, Some((8 * TR, 8 * TR)), false),
            (0, 400_000, 300_000)
        );
    }

    #[test]
    fn ly_hon() {
        assert_eq!(t(Loai::LyHon, None, false), (300_000, 0, 300_000));
        assert_eq!(
            t(Loai::LyHon, Some((2_000 * TR, 1_000 * TR)), false),
            (42_300_000, 42 * TR, 21_300_000)
        );
        assert_eq!(
            t(Loai::ChiaTaiSan, Some((900 * TR, 300 * TR)), false),
            (15 * TR, 28 * TR, 7_500_000)
        );
    }
}
