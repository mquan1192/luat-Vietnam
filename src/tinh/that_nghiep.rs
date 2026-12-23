//! Trợ cấp thất nghiệp (Điều 38, Điều 39 Luật Việc làm 2025; Điều 8 Nghị định 374/2025/NĐ-CP).

use super::phan;

#[derive(Debug, Clone, Copy)]
pub struct Vao {
    /// Số tháng đã đóng bảo hiểm thất nghiệp mà chưa hưởng trợ cấp.
    pub dong: i32,
    /// Bình quân tiền lương đóng của 6 tháng gần nhất.
    pub binh_quan: i64,
    /// Lương tối thiểu tháng theo vùng ở tháng đóng cuối cùng; không rõ thì không áp mức trần.
    pub toi_thieu: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ra {
    /// 60% bình quân, trước khi áp mức trần.
    pub theo_luong: i64,
    pub tran: Option<i64>,
    pub muc: i64,
    pub thang: i32,
    pub tong: i64,
    /// Số tháng đóng chưa tính hưởng, được giữ lại cho lần sau.
    pub bao_luu: i32,
    /// Số tháng đóng chưa tính hưởng nhưng không được giữ lại (đóng trên 144 tháng).
    pub mat: i32,
}

/// `None` khi đóng chưa đủ 12 tháng.
pub fn tinh(v: &Vao) -> Option<Ra> {
    if v.dong < 12 {
        return None;
    }
    let theo_luong = phan(v.binh_quan, 60, 100);
    let tran = v.toi_thieu.map(|t| 5 * t);
    let muc = tran.map_or(theo_luong, |t| theo_luong.min(t));
    let thang = (3 + (v.dong - 36).max(0) / 12).min(12);
    let (bao_luu, mat) = match v.dong {
        ..=36 => (0, 0),
        37..=144 => ((v.dong - 36) % 12, 0),
        d => (0, d - 144),
    };
    Some(Ra {
        theo_luong,
        tran,
        muc,
        thang,
        tong: muc * i64::from(thang),
        bao_luu,
        mat,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(dong: i32, binh_quan: i64) -> Option<Ra> {
        tinh(&Vao {
            dong,
            binh_quan,
            toi_thieu: Some(5_310_000),
        })
    }

    /// Ví dụ ở thẻ trả lời: đóng 60 tháng, bình quân 10 triệu.
    #[test]
    fn vi_du_the() {
        let r = t(60, 10_000_000).unwrap();
        assert_eq!((r.muc, r.thang, r.tong), (6_000_000, 5, 30_000_000));
        assert_eq!((r.bao_luu, r.mat), (0, 0));
    }

    #[test]
    fn so_thang_huong() {
        assert_eq!(t(11, 10_000_000), None);
        for (dong, thang, bao_luu, mat) in [
            (12, 3, 0, 0),
            (36, 3, 0, 0),
            (47, 3, 11, 0),
            (48, 4, 0, 0),
            (65, 5, 5, 0),
            (143, 11, 11, 0),
            (144, 12, 0, 0),
            (150, 12, 0, 6),
        ] {
            let r = t(dong, 10_000_000).unwrap();
            assert_eq!((r.thang, r.bao_luu, r.mat), (thang, bao_luu, mat), "{dong}");
        }
    }

    #[test]
    fn muc_tran() {
        let r = t(24, 60_000_000).unwrap();
        assert_eq!((r.theo_luong, r.muc), (36_000_000, 26_550_000));
    }
}
