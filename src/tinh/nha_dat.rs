//! Thuế, lệ phí trước bạ và phí công chứng khi mua bán, tặng cho, thừa kế nhà đất của cá nhân cư trú.

use super::phan;

/// Mức thu tối đa của lệ phí trước bạ cho một tài sản, một lần (Điều 8 Nghị định 10/2022/NĐ-CP).
const TRAN_TRUOC_BA: i64 = 500_000_000;
/// Phần thừa kế, quà tặng không tính thuế mỗi lần (Điều 18 Luật Thuế thu nhập cá nhân 2025).
pub const NGUONG_TANG: i64 = 20_000_000;

/// Giá dùng để tính từng khoản khi bán: hợp đồng ghi thấp hơn giá của tỉnh thì lấy giá của tỉnh.
pub fn gia_ban(hop_dong: i64, bang: Option<i64>) -> i64 {
    bang.map_or(hop_dong, |b| b.max(hop_dong))
}

/// Giá tính lệ phí trước bạ khi mua: chỉ có đất thì theo bảng giá đất, dù hợp đồng ghi cao hơn.
pub fn gia_truoc_ba(hop_dong: i64, bang: Option<i64>, co_nha: bool) -> i64 {
    match bang {
        Some(b) if !co_nha => b,
        _ => gia_ban(hop_dong, bang),
    }
}

/// Thuế thu nhập cá nhân của người bán: 2% giá chuyển nhượng.
pub fn thue_ban(gia: i64) -> i64 {
    phan(gia, 2, 100)
}

/// Thuế thu nhập cá nhân của người nhận thừa kế, quà tặng: 10% phần vượt 20 triệu đồng.
pub fn thue_tang(gia: i64) -> i64 {
    phan((gia - NGUONG_TANG).max(0), 10, 100)
}

pub fn truoc_ba(gia: i64) -> i64 {
    phan(gia, 5, 1000).min(TRAN_TRUOC_BA)
}

/// Phí công chứng hợp đồng chuyển nhượng, tặng cho, văn bản chia di sản (điểm a khoản 2 Điều 4 Thông tư
/// 257/2016/TT-BTC).
pub fn phi_cong_chung(gia: i64) -> i64 {
    const TR: i64 = 1_000_000;
    const TY: i64 = 1_000_000_000;
    // (từ trên mức này, phí cố định, phần trăm nghìn của phần vượt)
    const BAC: [(i64, i64, i64); 5] = [
        (100 * TY, 32_200_000, 20),
        (10 * TY, 5_200_000, 30),
        (5 * TY, 3_200_000, 40),
        (3 * TY, 2_200_000, 50),
        (TY, 1_000_000, 60),
    ];
    if let Some((moc, co_dinh, ty_le)) = BAC.into_iter().find(|b| gia > b.0) {
        return (co_dinh + phan(gia - moc, ty_le, 100_000)).min(70 * TR);
    }
    match gia {
        g if g > 100 * TR => phan(g, 1, 1000),
        g if g >= 50 * TR => 100_000,
        _ => 50_000,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TR: i64 = 1_000_000;

    #[test]
    fn gia_tinh() {
        assert_eq!(gia_ban(3_000 * TR, None), 3_000 * TR);
        assert_eq!(gia_ban(1_000 * TR, Some(1_800 * TR)), 1_800 * TR);
        assert_eq!(gia_truoc_ba(3_000 * TR, Some(1_800 * TR), true), 3_000 * TR);
        assert_eq!(
            gia_truoc_ba(3_000 * TR, Some(1_800 * TR), false),
            1_800 * TR
        );
        assert_eq!(gia_truoc_ba(3_000 * TR, None, false), 3_000 * TR);
    }

    #[test]
    fn thue_le_phi() {
        assert_eq!(thue_ban(3_000 * TR), 60 * TR);
        assert_eq!(thue_tang(1_520 * TR), 150 * TR);
        assert_eq!(thue_tang(15 * TR), 0);
        assert_eq!(truoc_ba(3_000 * TR), 15 * TR);
        assert_eq!(truoc_ba(100_000 * TR), 500 * TR);
    }

    #[test]
    fn cong_chung_theo_bac() {
        for (gia, phi) in [
            (40 * TR, 50_000),
            (50 * TR, 100_000),
            (100 * TR, 100_000),
            (500 * TR, 500_000),
            (1_000 * TR, 1_000_000),
            (3_000 * TR, 2_200_000),
            (5_000 * TR, 3_200_000),
            (10_000 * TR, 5_200_000),
            (100_000 * TR, 32_200_000),
            (300_000 * TR, 70_000_000),
        ] {
            assert_eq!(phi_cong_chung(gia), phi, "{gia}");
        }
    }
}
