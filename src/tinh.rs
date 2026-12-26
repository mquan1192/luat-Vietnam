//! Công cụ tính: lương hưu, thuế thu nhập cá nhân từ tiền lương, trợ cấp thôi việc và mất việc làm; các
//! công cụ khác ở mô-đun con.
//!
//! Chỉ có phép tính trên số nguyên (đồng, tháng), không đụng tới trang web. Mức tiền, tỷ lệ và mốc
//! tuổi lấy từ các điều ghi trong `data/tinh/*.md`; `luat tra-loi` báo khi các điều đó đổi.

pub mod an_phi;
pub mod ho_kinh_doanh;
pub mod lam_them;
pub mod nha_dat;
pub mod thai_san;
pub mod that_nghiep;

/// Tháng dương lịch, đếm liên tục để cộng trừ được.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Thang(i32);

impl Thang {
    /// `None` khi tháng nằm ngoài 1 tới 12 hoặc năm ngoài 1900 tới 2200.
    pub fn new(nam: i32, thang: i32) -> Option<Self> {
        ((1..=12).contains(&thang) && (1900..=2200).contains(&nam))
            .then_some(Self(nam * 12 + thang - 1))
    }

    pub fn nam(self) -> i32 {
        self.0.div_euclid(12)
    }

    pub fn thang(self) -> i32 {
        self.0.rem_euclid(12) + 1
    }

    pub fn cong(self, thang: i32) -> Self {
        Self(self.0 + thang)
    }

    /// Số tháng từ `moc` tới tháng này.
    pub fn cach(self, moc: Self) -> i32 {
        self.0 - moc.0
    }
}

impl std::fmt::Display for Thang {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}/{}", self.thang(), self.nam())
    }
}

/// `so × tu / mau`, làm tròn nửa lên. Dùng i128 ở giữa để số lớn không tràn.
fn phan(so: i64, tu: i64, mau: i64) -> i64 {
    let (t, m) = (i128::from(so) * i128::from(tu), i128::from(mau));
    i64::try_from((t * 2 + m).div_euclid(m * 2)).unwrap_or(i64::MAX)
}

// ---------- Lương hưu ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gioi {
    Nam,
    Nu,
}

/// Diện nghỉ hưu, quyết định mốc tuổi và số năm đóng tối thiểu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dien {
    ThuongLe,
    /// Từ đủ 15 năm làm việc nặng nhọc, độc hại, nguy hiểm hoặc ở vùng đặc biệt khó khăn.
    NangNhoc,
    /// Từ đủ 15 năm khai thác than trong hầm lò.
    HamLo,
    /// Suy giảm khả năng lao động từ 61% đến dưới 81%.
    SuyGiam61,
    /// Suy giảm khả năng lao động từ 81% trở lên.
    SuyGiam81,
}

impl Dien {
    /// Số năm được thấp hơn tuổi nghỉ hưu thông thường (Điều 64, Điều 65 Luật BHXH 2024).
    pub fn thap_hon(self) -> i32 {
        match self {
            Self::ThuongLe => 0,
            Self::NangNhoc | Self::SuyGiam61 => 5,
            Self::HamLo | Self::SuyGiam81 => 10,
        }
    }

    pub fn suy_giam(self) -> bool {
        matches!(self, Self::SuyGiam61 | Self::SuyGiam81)
    }

    /// Số năm đóng tối thiểu.
    pub fn nam_toi_thieu(self) -> i32 {
        if self.suy_giam() {
            20
        } else {
            15
        }
    }
}

/// Tuổi nghỉ hưu trong điều kiện bình thường, tính bằng tháng, của người nghỉ trong năm `nam`
/// (Điều 4 Nghị định 135/2020/NĐ-CP).
pub fn tuoi_nghi_huu(gioi: Gioi, nam: i32) -> i32 {
    let n = (nam - 2021).max(0);
    match gioi {
        Gioi::Nam => (60 * 12 + 3 + 3 * n).min(62 * 12),
        Gioi::Nu => (55 * 12 + 4 + 4 * n).min(60 * 12),
    }
}

/// Tháng đầu tiên đủ tuổi, với tuổi thấp hơn `thap_hon` năm. Lương hưu tính từ tháng liền sau.
pub fn thang_du_tuoi(gioi: Gioi, sinh: Thang, thap_hon: i32) -> Thang {
    let mut t = sinh.cong(tuoi_nghi_huu(gioi, 2021) - thap_hon * 12);
    // Mỗi năm tuổi tăng 3 hoặc 4 tháng nên vòng lặp luôn dừng khi lộ trình chạm trần.
    while t.cach(sinh) < tuoi_nghi_huu(gioi, t.nam()) - thap_hon * 12 {
        t = t.cong(1);
    }
    t
}

/// Số tháng thành số "nửa năm": tháng lẻ 1 tới 6 là nửa năm, 7 tới 11 là một năm. Dùng chung cho mức
/// hưởng bảo hiểm xã hội (khoản 6 Điều 5) và trợ cấp thôi việc (Điều 8 Nghị định 145/2020/NĐ-CP).
pub fn nua_nam(thang: i32) -> i32 {
    thang / 12 * 2
        + match thang % 12 {
            0 => 0,
            1..=6 => 1,
            _ => 2,
        }
}

/// Mức tham chiếu theo tháng: bằng mức lương cơ sở khi chưa bỏ lương cơ sở.
pub fn muc_tham_chieu(t: Thang) -> i64 {
    match (t.nam(), t.thang()) {
        (n, th) if (n, th) >= (2026, 7) => 2_530_000,
        _ => 2_340_000,
    }
}

/// Luật Bảo hiểm xã hội 2024 áp dụng cho người nghỉ hưu từ tháng này.
pub const HUU_TU: Thang = Thang(2025 * 12 + 6);

#[derive(Debug, Clone, Copy)]
pub struct HuuVao {
    pub gioi: Gioi,
    pub sinh: Thang,
    /// Tháng nghỉ hưu; `None` = tháng sớm nhất có thể, không sớm hơn `nay`.
    pub nghi: Option<Thang>,
    /// Số tháng đóng bảo hiểm xã hội tính tới lúc nghỉ.
    pub dong: i32,
    pub binh_quan: i64,
    pub dien: Dien,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HuuRa {
    /// Tháng đầu tiên đủ tuổi theo diện đã chọn, và tuổi lúc đó (tháng).
    pub du_tuoi: Thang,
    pub tuoi: i32,
    pub nghi: Thang,
    /// Tháng bắt đầu nhận lương hưu.
    pub tu: Thang,
    pub ket: Huu,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Huu {
    /// Tháng nghỉ đã chọn sớm hơn tháng đủ tuổi.
    ChuaDuTuoi,
    /// Còn thiếu số tháng đóng này.
    ThieuDong(i32),
    Duoc(MucHuu),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MucHuu {
    /// Thời gian đóng làm tròn theo nửa năm.
    pub nua_nam: i32,
    /// Các tỷ lệ tính bằng phần nghìn: 455 là 45,5%.
    pub ty_le_goc: i64,
    pub som_thang: i32,
    pub giam: i64,
    pub ty_le: i64,
    pub luong_huu: i64,
    pub tham_chieu: i64,
    pub mot_lan: Option<MotLan>,
}

/// Trợ cấp một lần cho thời gian đóng vượt 35 năm (nam), 30 năm (nữ).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotLan {
    pub truoc_nua_nam: i32,
    pub sau_nua_nam: i32,
    pub tien: i64,
}

/// Tỷ lệ hưởng theo thời gian đóng, phần nghìn (khoản 1 Điều 66).
fn ty_le_huu(gioi: Gioi, nua: i32) -> i64 {
    let t = match gioi {
        Gioi::Nu => 450 + (nua - 30) * 10,
        Gioi::Nam if nua >= 40 => 450 + (nua - 40) * 10,
        Gioi::Nam => 400 + (nua - 30) * 5,
    };
    i64::from(t.min(750))
}

fn mot_lan(v: &HuuVao, nghi: Thang) -> Option<MotLan> {
    let nguong = match v.gioi {
        Gioi::Nam => 35 * 12,
        Gioi::Nu => 30 * 12,
    };
    let vuot = v.dong - nguong;
    if vuot <= 0 {
        return None;
    }
    // Người suy giảm khả năng lao động nghỉ sớm: mốc vẫn là tuổi thông thường.
    let moc = if v.dien.suy_giam() {
        0
    } else {
        v.dien.thap_hon()
    };
    let sau = nghi.cach(thang_du_tuoi(v.gioi, v.sinh, moc)).clamp(0, vuot);
    let truoc = vuot - sau;
    // Tháng lẻ trước tuổi nghỉ hưu chuyển sang phần sau (Luật 53/2026/QH16 sửa khoản 2 Điều 68).
    let (truoc, sau) = if sau > 0 {
        (truoc / 12 * 2, nua_nam(sau + truoc % 12))
    } else {
        (nua_nam(truoc), 0)
    };
    Some(MotLan {
        truoc_nua_nam: truoc,
        sau_nua_nam: sau,
        // Mỗi năm 0,5 lần hoặc 2 lần mức bình quân, tức mỗi nửa năm 1/4 hoặc 4/4.
        tien: phan(v.binh_quan, i64::from(truoc + sau * 4), 4),
    })
}

/// Tính lương hưu. `nay` là tháng hiện tại, dùng khi không chọn tháng nghỉ.
pub fn luong_huu(v: &HuuVao, nay: Thang) -> HuuRa {
    let du_tuoi = thang_du_tuoi(v.gioi, v.sinh, v.dien.thap_hon());
    let nghi = v.nghi.unwrap_or(du_tuoi.max(nay));
    let thieu = v.dien.nam_toi_thieu() * 12 - v.dong;
    let ket = if nghi < du_tuoi {
        Huu::ChuaDuTuoi
    } else if thieu > 0 {
        Huu::ThieuDong(thieu)
    } else {
        let nua = nua_nam(v.dong);
        let goc = ty_le_huu(v.gioi, nua);
        let som = if v.dien.suy_giam() {
            (tuoi_nghi_huu(v.gioi, nghi.nam()) - nghi.cach(v.sinh)).max(0)
        } else {
            0
        };
        let giam = i64::from(som / 12 * 20 + if som % 12 >= 6 { 10 } else { 0 });
        Huu::Duoc(MucHuu {
            nua_nam: nua,
            ty_le_goc: goc,
            som_thang: som,
            giam,
            ty_le: goc - giam,
            luong_huu: phan(v.binh_quan, goc - giam, 1000),
            tham_chieu: muc_tham_chieu(nghi.cong(1)),
            mot_lan: mot_lan(v, nghi),
        })
    };
    HuuRa {
        du_tuoi,
        tuoi: du_tuoi.cach(v.sinh),
        nghi,
        tu: nghi.cong(1),
        ket,
    }
}

// ---------- Thuế thu nhập cá nhân từ tiền lương ----------

/// Kỳ tính: tạm khấu trừ từng tháng, hoặc quyết toán cả năm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ky {
    Thang,
    Nam,
}

impl Ky {
    fn so_thang(self) -> i64 {
        match self {
            Self::Thang => 1,
            Self::Nam => 12,
        }
    }
}

/// Giảm trừ gia cảnh mỗi tháng (Điều 10 Luật Thuế thu nhập cá nhân 2025).
pub const BAN_THAN: i64 = 15_500_000;
pub const PHU_THUOC: i64 = 6_200_000;
/// Mức trừ tối đa cho hưu trí bổ sung, hưu trí tự nguyện, bảo hiểm nhân thọ, mỗi tháng.
pub const TU_NGUYEN: i64 = 3_000_000;
/// Mức trừ tối đa mỗi năm cho chi phí y tế và chi phí giáo dục, đào tạo.
pub const Y_TE: i64 = 23_000_000;
pub const GIAO_DUC: i64 = 24_000_000;

/// Biểu thuế tháng: mức trên của bậc và thuế suất phần trăm (Điều 9).
const BIEU: [(Option<i64>, i64); 5] = [
    (Some(10_000_000), 5),
    (Some(30_000_000), 10),
    (Some(60_000_000), 20),
    (Some(100_000_000), 30),
    (None, 35),
];

/// Đủ các bậc của biểu thuế trong kỳ: (mức dưới, mức trên, thuế suất phần trăm).
pub fn cac_bac(ky: Ky) -> Vec<(i64, Option<i64>, i64)> {
    let mut tu = 0;
    BIEU.iter()
        .map(|&(den, suat)| {
            let den = den.map(|d| d * ky.so_thang());
            let bac = (tu, den, suat);
            tu = den.unwrap_or(tu);
            bac
        })
        .collect()
}

/// Phần thu nhập rơi vào một bậc thuế.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bac {
    pub tu: i64,
    pub den: Option<i64>,
    pub suat: i64,
    pub phan: i64,
    pub thue: i64,
}

/// Chia thu nhập tính thuế vào các bậc; trả các bậc có thu nhập và tổng thuế.
pub fn thue_luy_tien(tinh_thue: i64, ky: Ky) -> (Vec<Bac>, i64) {
    let mut ra = Vec::new();
    let mut tu = 0;
    let mut tram = 0;
    for (den, suat) in BIEU {
        let den = den.map(|d| d * ky.so_thang());
        let phan_bac = den.map_or(tinh_thue, |d| tinh_thue.min(d)) - tu;
        if phan_bac <= 0 {
            break;
        }
        tram += i128::from(phan_bac) * i128::from(suat);
        ra.push(Bac {
            tu,
            den,
            suat,
            phan: phan_bac,
            thue: phan(phan_bac, suat, 100),
        });
        tu = den.unwrap_or(tinh_thue);
    }
    (ra, i64::try_from((tram + 50) / 100).unwrap_or(i64::MAX))
}

/// Bảo hiểm bắt buộc người lao động đóng mỗi tháng.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BaoHiem {
    pub xa_hoi: i64,
    pub y_te: i64,
    pub that_nghiep: i64,
    /// Tiền lương làm căn cứ sau khi áp mức trần: chung cho xã hội, y tế; và riêng cho thất nghiệp.
    pub can_cu: i64,
    pub can_cu_tn: i64,
}

impl BaoHiem {
    pub fn tong(&self) -> i64 {
        self.xa_hoi + self.y_te + self.that_nghiep
    }
}

/// `luong` là tiền lương làm căn cứ đóng; `vung` là lương tối thiểu tháng của vùng (không rõ thì
/// không áp mức trần của bảo hiểm thất nghiệp).
pub fn bao_hiem(luong: i64, tham_chieu: i64, vung: Option<i64>) -> BaoHiem {
    let can_cu = luong.min(20 * tham_chieu);
    let can_cu_tn = vung.map_or(luong, |v| luong.min(20 * v));
    BaoHiem {
        xa_hoi: phan(can_cu, 8, 100),
        y_te: phan(can_cu, 15, 1000),
        that_nghiep: phan(can_cu_tn, 1, 100),
        can_cu,
        can_cu_tn,
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThueVao {
    pub ky: Ky,
    /// Thu nhập chịu thuế từ tiền lương trong kỳ, trước khi trừ bảo hiểm.
    pub thu_nhap: i64,
    pub bao_hiem: i64,
    /// Số người phụ thuộc (kỳ tháng) hoặc tổng số tháng giảm trừ người phụ thuộc (kỳ năm).
    pub phu_thuoc: i64,
    pub tu_nguyen: i64,
    /// Ba khoản chỉ trừ khi quyết toán năm.
    pub y_te: i64,
    pub giao_duc: i64,
    pub tu_thien: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThueRa {
    pub ban_than: i64,
    pub phu_thuoc: i64,
    /// Các khoản dưới đây đã cắt ở mức tối đa được trừ.
    pub tu_nguyen: i64,
    pub y_te: i64,
    pub giao_duc: i64,
    pub tu_thien: i64,
    pub tong_giam: i64,
    pub tinh_thue: i64,
    pub bac: Vec<Bac>,
    pub thue: i64,
    /// Còn lại sau bảo hiểm bắt buộc và thuế.
    pub con_lai: i64,
}

pub fn thue_tncn(v: &ThueVao) -> ThueRa {
    let nam = v.ky == Ky::Nam;
    let ban_than = BAN_THAN * v.ky.so_thang();
    let phu_thuoc = PHU_THUOC * v.phu_thuoc;
    let tu_nguyen = v.tu_nguyen.min(TU_NGUYEN * v.ky.so_thang());
    let y_te = if nam { v.y_te.min(Y_TE) } else { 0 };
    let giao_duc = if nam { v.giao_duc.min(GIAO_DUC) } else { 0 };
    let tu_thien = if nam { v.tu_thien } else { 0 };
    let tong_giam = v.bao_hiem + ban_than + phu_thuoc + tu_nguyen + y_te + giao_duc + tu_thien;
    let tinh_thue = (v.thu_nhap - tong_giam).max(0);
    let (bac, thue) = thue_luy_tien(tinh_thue, v.ky);
    ThueRa {
        ban_than,
        phu_thuoc,
        tu_nguyen,
        y_te,
        giao_duc,
        tu_thien,
        tong_giam,
        tinh_thue,
        bac,
        thue,
        con_lai: v.thu_nhap - v.bao_hiem - thue,
    }
}

/// Tìm ngược thu nhập chịu thuế để sau bảo hiểm và thuế còn lại `nhan` đồng (khoản 4 Điều 46 Nghị định
/// 253/2026/NĐ-CP). `v` giữ các khoản giảm trừ, `bao_hiem` cho tiền bảo hiểm theo thu nhập. Thuế làm
/// tròn tới đồng nên có số không khớp tuyệt đối; khi đó lấy thu nhập nhỏ nhất đủ `nhan`.
pub fn tu_thuc_nhan(nhan: i64, v: &ThueVao, bao_hiem: impl Fn(i64) -> i64) -> i64 {
    let con = |thu_nhap| {
        let v = ThueVao {
            thu_nhap,
            bao_hiem: bao_hiem(thu_nhap),
            ..*v
        };
        thue_tncn(&v).con_lai
    };
    // Thêm một đồng thu nhập thì còn lại thêm ít nhất nửa đồng, nên nhân đôi vài lần là đủ.
    let (mut thieu, mut du) = (0, nhan.max(1));
    while con(du) < nhan {
        thieu = du;
        du *= 2;
    }
    while du - thieu > 1 {
        let giua = thieu + (du - thieu) / 2;
        if con(giua) < nhan {
            thieu = giua;
        } else {
            du = giua;
        }
    }
    (du - 3..=du + 3).find(|&x| con(x) == nhan).unwrap_or(du)
}

// ---------- Trợ cấp thôi việc, mất việc làm ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LyDo {
    /// Hết hạn hợp đồng, hai bên thỏa thuận, đơn phương chấm dứt đúng luật... (trợ cấp thôi việc).
    ThoiViec,
    /// Đổi cơ cấu, công nghệ, lý do kinh tế, chia tách, sáp nhập (trợ cấp mất việc làm).
    MatViec,
    /// Tự ý bỏ việc, bị sa thải, đơn phương chấm dứt trái luật.
    KhongHuong,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DuHuu {
    Chua,
    Roi,
}

#[derive(Debug, Clone, Copy)]
pub struct ThoiVao {
    pub ly_do: LyDo,
    pub du_huu: DuHuu,
    /// Tổng thời gian làm việc thực tế, thời gian đã đóng bảo hiểm thất nghiệp, thời gian đã được trả
    /// trợ cấp; tính bằng tháng.
    pub lam: i32,
    pub that_nghiep: i32,
    pub da_tra: i32,
    pub luong: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThoiRa {
    /// Lý do chấm dứt không được trợ cấp.
    LyDoKhongHuong,
    /// Làm chưa đủ 12 tháng.
    Duoi12Thang,
    /// Đủ điều kiện hưởng lương hưu nên không có trợ cấp thôi việc.
    DuDieuKienHuu,
    /// Toàn bộ thời gian đã có bảo hiểm thất nghiệp hoặc đã được trả trợ cấp.
    KhongConThoiGian,
    Duoc {
        thang: i32,
        nua_nam: i32,
        /// Số tiền theo thời gian tính trợ cấp.
        theo_nam: i64,
        /// Số tiền được nhận; cao hơn `theo_nam` khi áp mức tối thiểu 2 tháng lương.
        tien: i64,
    },
}

pub fn tro_cap(v: &ThoiVao) -> ThoiRa {
    if v.ly_do == LyDo::KhongHuong {
        return ThoiRa::LyDoKhongHuong;
    }
    if v.lam < 12 {
        return ThoiRa::Duoi12Thang;
    }
    if v.ly_do == LyDo::ThoiViec && v.du_huu == DuHuu::Roi {
        return ThoiRa::DuDieuKienHuu;
    }
    let thang = (v.lam - v.that_nghiep - v.da_tra).max(0);
    let nua = nua_nam(thang);
    let nua_dai = i64::from(nua);
    let (theo_nam, tien) = match v.ly_do {
        // Mỗi năm nửa tháng lương, tức mỗi nửa năm một phần tư.
        LyDo::ThoiViec if thang == 0 => return ThoiRa::KhongConThoiGian,
        LyDo::ThoiViec => {
            let t = phan(v.luong, nua_dai, 4);
            (t, t)
        }
        _ => {
            let t = phan(v.luong, nua_dai, 2);
            (t, t.max(2 * v.luong))
        }
    };
    ThoiRa::Duoc {
        thang,
        nua_nam: nua,
        theo_nam,
        tien,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn t(thang: i32, nam: i32) -> Thang {
        Thang::new(nam, thang).unwrap()
    }

    const NAY: Thang = Thang(2026 * 12 + 11);

    fn huu(gioi: Gioi, dong: i32, dien: Dien) -> HuuVao {
        HuuVao {
            gioi,
            sinh: t(3, 1966),
            nghi: None,
            dong,
            binh_quan: 10_000_000,
            dien,
        }
    }

    fn duoc(r: HuuRa) -> MucHuu {
        match r.ket {
            Huu::Duoc(m) => m,
            k => panic!("chưa đủ điều kiện: {k:?}"),
        }
    }

    /// Dòng Phụ lục Nghị định 135/2020/NĐ-CP: tháng, năm sinh; tuổi; tháng, năm hưởng. Cột nam và nữ.
    /// So từng dòng có đủ tháng năm sinh và tháng năm hưởng; ô tuổi trống là lặp lại dòng trên.
    fn soat_phu_luc(so: &str, thap_hon: i32) -> usize {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/van-ban/congbao-32525.json");
        let d: crate::build::VanBan =
            serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
        let n = d
            .cau_truc
            .iter()
            .find(|n| matches!(n.kind, crate::structure::Kind::PhuLuc) && n.so == so)
            .unwrap();
        let mut dem = 0;
        for l in n.noi_dung.iter().filter(|l| l.starts_with('|')) {
            let o: Vec<&str> = l.trim_matches('|').split('|').map(str::trim).collect();
            // Cột nam hết ở 62 tuổi thì gộp ô: năm ô cuối vẫn là cột nữ.
            let nam = (o.len() == 10).then(|| (Gioi::Nam, &o[..5]));
            let nu = (o.len() > 5).then(|| (Gioi::Nu, &o[o.len() - 5..]));
            for (gioi, c) in nam.into_iter().chain(nu) {
                let o_so = |i: usize| c[i].parse::<i32>().ok();
                let (Some(ts), Some(ns), Some(th), Some(nh)) = (o_so(0), o_so(1), o_so(3), o_so(4))
                else {
                    continue;
                };
                let r = thang_du_tuoi(gioi, t(ts, ns), thap_hon).cong(1);
                assert_eq!(r, t(th, nh), "{gioi:?} sinh {ts}/{ns}, phụ lục {so}");
                dem += 1;
            }
        }
        dem
    }

    #[test]
    fn tuoi_khop_phu_luc_nghi_dinh_135() {
        // 63 tháng sinh của nam, 112 tháng sinh của nữ trước khi tuổi thôi tăng.
        assert_eq!(soat_phu_luc("I", 0), 175);
        assert_eq!(soat_phu_luc("II", 5), 175);
    }

    #[test]
    fn tuoi_theo_lo_trinh() {
        for (g, nam, tuoi) in [
            (Gioi::Nam, 2026, (61, 6)),
            (Gioi::Nam, 2027, (61, 9)),
            (Gioi::Nam, 2028, (62, 0)),
            (Gioi::Nam, 2050, (62, 0)),
            (Gioi::Nu, 2026, (57, 0)),
            (Gioi::Nu, 2027, (57, 4)),
            (Gioi::Nu, 2035, (60, 0)),
            (Gioi::Nu, 2050, (60, 0)),
        ] {
            assert_eq!(tuoi_nghi_huu(g, nam), tuoi.0 * 12 + tuoi.1, "{g:?} {nam}");
        }
    }

    /// Ba ví dụ trong thẻ `cach-tinh-luong-huu` đã duyệt.
    #[test]
    fn luong_huu_nhu_the_tra_loi() {
        for (g, nam, ty_le, tien) in [
            (Gioi::Nu, 25, 650, 6_500_000),
            (Gioi::Nam, 32, 690, 6_900_000),
            (Gioi::Nam, 17, 420, 4_200_000),
        ] {
            let m = duoc(luong_huu(&huu(g, nam * 12, Dien::ThuongLe), NAY));
            assert_eq!((m.ty_le, m.luong_huu), (ty_le, tien), "{g:?} {nam} năm");
            assert_eq!(m.mot_lan, None);
        }
    }

    #[test]
    fn thang_le_khi_tinh_muc_huong() {
        let ty_le = |g, th| duoc(luong_huu(&huu(g, th, Dien::ThuongLe), NAY)).ty_le;
        assert_eq!(ty_le(Gioi::Nu, 25 * 12 + 1), 660);
        assert_eq!(ty_le(Gioi::Nu, 25 * 12 + 6), 660);
        assert_eq!(ty_le(Gioi::Nu, 25 * 12 + 7), 670);
        assert_eq!(ty_le(Gioi::Nam, 17 * 12 + 3), 425);
        // 19 năm 7 tháng tính tròn 20 năm: hai cách tính của nam gặp nhau ở 45%.
        assert_eq!(ty_le(Gioi::Nam, 19 * 12 + 7), 450);
        assert_eq!(ty_le(Gioi::Nu, 30 * 12), 750);
        assert_eq!(ty_le(Gioi::Nu, 42 * 12), 750);
        assert_eq!(ty_le(Gioi::Nam, 35 * 12), 750);
    }

    #[test]
    fn so_nam_dong_toi_thieu_phai_du_thang() {
        let k = |th, d| luong_huu(&huu(Gioi::Nam, th, d), NAY).ket;
        assert_eq!(k(179, Dien::ThuongLe), Huu::ThieuDong(1));
        assert!(matches!(k(180, Dien::ThuongLe), Huu::Duoc(_)));
        assert_eq!(k(234, Dien::SuyGiam61), Huu::ThieuDong(6));
        assert!(matches!(k(240, Dien::SuyGiam81), Huu::Duoc(_)));
    }

    #[test]
    fn chon_nghi_som_hon_tuoi() {
        let mut v = huu(Gioi::Nam, 300, Dien::ThuongLe);
        v.nghi = Some(t(1, 2027));
        let r = luong_huu(&v, NAY);
        assert_eq!(r.ket, Huu::ChuaDuTuoi);
        // Sinh 03/1966: 61 tuổi 9 tháng rơi vào 12/2027.
        assert_eq!((r.du_tuoi, r.tuoi), (t(12, 2027), 61 * 12 + 9));
        v.nghi = Some(t(12, 2027));
        assert_eq!(luong_huu(&v, NAY).tu, t(1, 2028));
    }

    #[test]
    fn nghi_som_do_suy_giam_thi_giam_ty_le() {
        // Nam sinh 03/1966 nghỉ 03/2027: 61 tuổi, sớm 9 tháng so với 61 tuổi 9 tháng, giảm 1%.
        let mut v = huu(Gioi::Nam, 30 * 12, Dien::SuyGiam61);
        v.nghi = Some(t(3, 2027));
        let m = duoc(luong_huu(&v, NAY));
        assert_eq!(
            (m.ty_le_goc, m.som_thang, m.giam, m.ty_le),
            (650, 9, 10, 640)
        );
        // Sớm 5 tháng: không giảm.
        v.nghi = Some(t(7, 2027));
        assert_eq!(duoc(luong_huu(&v, NAY)).giam, 0);
        // Sinh 03/1970, nghỉ 03/2027 ở 57 tuổi: sớm 4 năm 9 tháng, giảm 4 × 2% + 1%.
        v.sinh = t(3, 1970);
        v.nghi = Some(t(3, 2027));
        assert_eq!(duoc(luong_huu(&v, NAY)).giam, 90);
        // Việc nặng nhọc: nghỉ sớm 5 tuổi mà không giảm.
        v.dien = Dien::NangNhoc;
        assert_eq!(duoc(luong_huu(&v, NAY)).giam, 0);
    }

    #[test]
    fn tro_cap_mot_lan() {
        // Nam 37 năm 3 tháng, nghỉ đúng tuổi: vượt 2 năm 3 tháng, tính 2,5 năm × 0,5.
        let mut v = huu(Gioi::Nam, 37 * 12 + 3, Dien::ThuongLe);
        assert_eq!(
            duoc(luong_huu(&v, NAY)).mot_lan,
            Some(MotLan {
                truoc_nua_nam: 5,
                sau_nua_nam: 0,
                tien: 12_500_000
            })
        );
        // Làm thêm 12 tháng sau tuổi nghỉ hưu: 1 năm 3 tháng trước, 12 tháng sau. Ba tháng lẻ chuyển
        // sang phần sau thành 15 tháng, tính 1,5 năm × 2.
        v.nghi = Some(t(12, 2028));
        assert_eq!(
            duoc(luong_huu(&v, NAY)).mot_lan,
            Some(MotLan {
                truoc_nua_nam: 2,
                sau_nua_nam: 3,
                tien: 35_000_000
            })
        );
        let v = huu(Gioi::Nu, 30 * 12, Dien::ThuongLe);
        assert_eq!(duoc(luong_huu(&v, NAY)).mot_lan, None);
    }

    #[test]
    fn muc_tham_chieu_theo_thang() {
        assert_eq!(muc_tham_chieu(t(6, 2026)), 2_340_000);
        assert_eq!(muc_tham_chieu(t(7, 2026)), 2_530_000);
    }

    fn thue_thang(thu_nhap: i64, phu_thuoc: i64) -> ThueRa {
        let bh = bao_hiem(thu_nhap, 2_530_000, Some(5_310_000));
        thue_tncn(&ThueVao {
            ky: Ky::Thang,
            thu_nhap,
            bao_hiem: bh.tong(),
            phu_thuoc,
            tu_nguyen: 0,
            y_te: 0,
            giao_duc: 0,
            tu_thien: 0,
        })
    }

    /// Hai ví dụ trong thẻ `thue-tncn-tien-luong` đã duyệt.
    #[test]
    fn thue_nhu_the_tra_loi() {
        let a = thue_thang(30_000_000, 1);
        assert_eq!((a.tinh_thue, a.thue), (5_150_000, 257_500));
        assert_eq!(a.con_lai, 30_000_000 - 3_150_000 - 257_500);
        let b = thue_thang(50_000_000, 0);
        assert_eq!((b.tinh_thue, b.thue), (29_250_000, 2_425_000));
        let c = thue_thang(15_000_000, 0);
        assert_eq!((c.tinh_thue, c.thue, c.bac.len()), (0, 0, 0));
    }

    /// Đi từ thu nhập ra thực nhận rồi quy ngược lại phải về đúng chỗ cũ, qua đủ các bậc và mức trần.
    #[test]
    fn quy_nguoc_tu_thuc_nhan() {
        for phu_thuoc in [0, 2] {
            let v = ThueVao {
                ky: Ky::Thang,
                thu_nhap: 0,
                bao_hiem: 0,
                phu_thuoc,
                tu_nguyen: 0,
                y_te: 0,
                giao_duc: 0,
                tu_thien: 0,
            };
            for luong in [None, Some(0), Some(6_000_000)] {
                let bh = |t: i64| bao_hiem(luong.unwrap_or(t), 2_530_000, Some(5_310_000)).tong();
                for i in 1..400 {
                    let nhan = i * 777_777;
                    let thu_nhap = tu_thuc_nhan(nhan, &v, bh);
                    let r = thue_tncn(&ThueVao {
                        thu_nhap,
                        bao_hiem: bh(thu_nhap),
                        ..v
                    });
                    assert!((r.con_lai - nhan).abs() <= 1, "{nhan}: {}", r.con_lai);
                }
            }
        }
        // 30 triệu đồng thu nhập, một người phụ thuộc: ví dụ ở thẻ trả lời.
        let v = ThueVao {
            ky: Ky::Thang,
            thu_nhap: 0,
            bao_hiem: 0,
            phu_thuoc: 1,
            tu_nguyen: 0,
            y_te: 0,
            giao_duc: 0,
            tu_thien: 0,
        };
        let bh = |t| bao_hiem(t, 2_530_000, None).tong();
        assert_eq!(tu_thuc_nhan(26_592_500, &v, bh), 30_000_000);
    }

    /// Thuế ở mép bậc bằng công thức "tính nhanh" trong thẻ.
    #[test]
    fn thue_o_mep_bac() {
        for (tn, thue) in [
            (10_000_000, 500_000),
            (30_000_000, 2_500_000),
            (60_000_000, 8_500_000),
            (100_000_000, 20_500_000),
            (200_000_000, 55_500_000),
        ] {
            assert_eq!(thue_luy_tien(tn, Ky::Thang).1, thue, "{tn}");
            assert_eq!(thue_luy_tien(tn * 12, Ky::Nam).1, thue * 12, "{tn} × 12");
        }
        let (bac, _) = thue_luy_tien(40_000_000, Ky::Thang);
        assert_eq!(
            bac.iter().map(|b| b.phan).collect::<Vec<_>>(),
            [10_000_000, 20_000_000, 10_000_000]
        );
    }

    #[test]
    fn bao_hiem_co_muc_tran() {
        let b = bao_hiem(120_000_000, 2_530_000, Some(5_310_000));
        assert_eq!((b.can_cu, b.can_cu_tn), (50_600_000, 106_200_000));
        assert_eq!(
            (b.xa_hoi, b.y_te, b.that_nghiep),
            (4_048_000, 759_000, 1_062_000)
        );
        assert_eq!(
            bao_hiem(120_000_000, 2_530_000, None).can_cu_tn,
            120_000_000
        );
    }

    #[test]
    fn quyet_toan_nam_cat_o_muc_toi_da() {
        let r = thue_tncn(&ThueVao {
            ky: Ky::Nam,
            thu_nhap: 600_000_000,
            bao_hiem: 60_000_000,
            phu_thuoc: 12,
            tu_nguyen: 50_000_000,
            y_te: 30_000_000,
            giao_duc: 10_000_000,
            tu_thien: 5_000_000,
        });
        assert_eq!(
            (r.ban_than, r.phu_thuoc, r.tu_nguyen, r.y_te, r.giao_duc),
            (186_000_000, 74_400_000, 36_000_000, 23_000_000, 10_000_000)
        );
        // 600 − 60 − 186 − 74,4 − 36 − 23 − 10 − 5 = 205,6 triệu; 6 + 8,56 triệu thuế.
        assert_eq!((r.tinh_thue, r.thue), (205_600_000, 14_560_000));
    }

    fn thoi(ly_do: LyDo, lam: i32, that_nghiep: i32) -> ThoiVao {
        ThoiVao {
            ly_do,
            du_huu: DuHuu::Chua,
            lam,
            that_nghiep,
            da_tra: 0,
            luong: 12_000_000,
        }
    }

    /// Ví dụ trong thẻ `tro-cap-thoi-viec-mat-viec` đã duyệt: còn 6 năm 4 tháng, tính 6,5 năm.
    #[test]
    fn tro_cap_nhu_the_tra_loi() {
        for (l, mong) in [(LyDo::ThoiViec, 39_000_000), (LyDo::MatViec, 78_000_000)] {
            assert_eq!(
                tro_cap(&thoi(l, 200, 200 - 76)),
                ThoiRa::Duoc {
                    thang: 76,
                    nua_nam: 13,
                    theo_nam: mong,
                    tien: mong
                }
            );
        }
    }

    #[test]
    fn mat_viec_it_nhat_hai_thang_luong() {
        // Đã đóng bảo hiểm thất nghiệp toàn bộ thời gian vẫn có 2 tháng lương.
        assert_eq!(
            tro_cap(&thoi(LyDo::MatViec, 60, 60)),
            ThoiRa::Duoc {
                thang: 0,
                nua_nam: 0,
                theo_nam: 0,
                tien: 24_000_000
            }
        );
        assert!(matches!(
            tro_cap(&thoi(LyDo::MatViec, 18, 0)),
            ThoiRa::Duoc {
                theo_nam: 18_000_000,
                tien: 24_000_000,
                ..
            }
        ));
    }

    #[test]
    fn cac_truong_hop_khong_co_tro_cap() {
        assert_eq!(
            tro_cap(&thoi(LyDo::KhongHuong, 60, 0)),
            ThoiRa::LyDoKhongHuong
        );
        assert_eq!(tro_cap(&thoi(LyDo::MatViec, 11, 0)), ThoiRa::Duoi12Thang);
        assert_eq!(
            tro_cap(&thoi(LyDo::ThoiViec, 60, 60)),
            ThoiRa::KhongConThoiGian
        );
        let mut v = thoi(LyDo::ThoiViec, 60, 0);
        v.du_huu = DuHuu::Roi;
        assert_eq!(tro_cap(&v), ThoiRa::DuDieuKienHuu);
        // Trợ cấp mất việc làm không loại người đủ điều kiện hưởng lương hưu.
        v.ly_do = LyDo::MatViec;
        assert!(matches!(tro_cap(&v), ThoiRa::Duoc { .. }));
    }
}
