//! Trang `/tinh/lam-them`: tiền làm thêm giờ và làm việc ban đêm.

use super::*;
use crate::tinh::lam_them::{mot_gio, tien, Gio, TRAN_THANG};

const NGAY_THUONG: &str = "Làm thêm vào ngày thường";
const NGAY_NGHI: &str = "Làm thêm vào ngày nghỉ hằng tuần";
const NGAY_LE: &str = "Làm thêm vào ngày lễ, tết";
const DEM: &str = "Giờ ban đêm trong ca bình thường";
const GIO_THANG: &str = "Số giờ làm việc bình thường trong tháng";

/// Tên dòng kết quả.
fn ten(g: Gio) -> &'static str {
    match g {
        Gio::DemTrongCa => "Trả thêm cho giờ đêm trong ca",
        Gio::ThuongNgay => "Ngày thường, ban ngày",
        Gio::ThuongDem | Gio::ThuongDemSauNgay => "Ngày thường, ban đêm",
        Gio::NghiNgay => "Ngày nghỉ hằng tuần, ban ngày",
        Gio::NghiDem => "Ngày nghỉ hằng tuần, ban đêm",
        Gio::LeNgay => "Ngày lễ, tết, ban ngày",
        Gio::LeDem => "Ngày lễ, tết, ban đêm",
    }
}

pub(super) fn trang(app: &App, n: &mut Nhap) -> Khung {
    let kq = (!n.p.is_empty())
        .then(|| {
            let luong = n.tien_bat_buoc("luong", "Tiền lương tháng để tính làm thêm giờ");
            // Tháng dài nhất 31 ngày, mỗi ngày 8 giờ.
            let gio_thang = n.so("gc", GIO_THANG, 248).unwrap_or(0);
            if gio_thang == 0 {
                n.sai("gc", GIO_THANG, LOI_TRONG);
            }
            let dem_thuong = if n.co("truoc") {
                Gio::ThuongDemSauNgay
            } else {
                Gio::ThuongDem
            };
            let gio = [
                (Gio::ThuongNgay, n.gio("tn", NGAY_THUONG, 300)),
                (dem_thuong, n.gio("td", NGAY_THUONG, 300)),
                (Gio::NghiNgay, n.gio("nn", NGAY_NGHI, 300)),
                (Gio::NghiDem, n.gio("nd", NGAY_NGHI, 300)),
                (Gio::LeNgay, n.gio("ln", NGAY_LE, 300)),
                (Gio::LeDem, n.gio("ld", NGAY_LE, 300)),
                (Gio::DemTrongCa, n.gio("dc", DEM, 300)),
            ];
            if gio.iter().all(|g| g.1 == 0) {
                n.sai("tn", NGAY_THUONG, "Nhập số giờ ở ít nhất một ô.");
            }
            (luong, i64::from(gio_thang), gio)
        })
        .filter(|_| n.loi.is_empty())
        .map(|(luong, gio_thang, gio)| ket_qua(app, luong, gio_thang, &gio));
    let mut f = n.o_tien(
        "luong",
        "Tiền lương tháng để tính làm thêm giờ",
        "Lương thực trả cho công việc trong tháng. Không gồm tiền làm thêm giờ, thưởng, ăn giữa ca, xăng xe, điện thoại, nhà ở và khoản hỗ trợ khác.",
    );
    f.push_str(&n.o_so(
        "gc",
        GIO_THANG,
        "giờ",
        "Số ngày nhân số giờ mỗi ngày. Làm 26 ngày, mỗi ngày 8 giờ là 208.",
    ));
    f.push_str(&n.o_ngay_dem(
        "tn",
        "td",
        NGAY_THUONG,
        "Ban đêm tính từ 22 giờ đến 6 giờ sáng hôm sau.",
    ));
    f.push_str(&n.o_danh_dau(
        "truoc",
        "Trước khi làm thêm đêm ngày thường, đã làm thêm ban ngày trong cùng ngày",
    ));
    f.push_str(&n.o_ngay_dem("nn", "nd", NGAY_NGHI, ""));
    f.push_str(&n.o_ngay_dem(
        "ln",
        "ld",
        NGAY_LE,
        "Ngày lễ trùng ngày nghỉ hằng tuần thì ghi ở đây. Làm vào ngày nghỉ bù thì ghi ở ô ngày nghỉ hằng tuần.",
    ));
    f.push_str(&n.o_so(
        "dc",
        DEM,
        "giờ",
        "Không phải giờ làm thêm. Để trống nếu không có.",
    ));
    Khung {
        lede: "Tính số tiền ít nhất người sử dụng lao động phải trả cho giờ làm thêm và giờ làm đêm trong một tháng, theo Bộ luật Lao động 2019.",
        tab: String::new(),
        ky: "",
        form: f,
        kq,
        vi_du: "luong=10.400.000&gc=208&tn=10&td=4&nn=8",
        them_vb: None,
        gioi_han: &[
            "Người hưởng lương theo sản phẩm: cùng tỷ lệ, nhưng tính trên đơn giá sản phẩm.",
            "Mức cao hơn luật ghi trong hợp đồng, thỏa ước lao động tập thể hoặc quy chế công ty.",
            "Giới hạn làm thêm theo ngày: mỗi ngày không quá một nửa số giờ làm việc bình thường.",
        ],
    }
}

fn ket_qua(app: &App, luong: i64, gio_thang: i64, ds: &[(Gio, i64)]) -> String {
    let ds: Vec<_> = ds.iter().filter(|d| d.1 > 0).copied().collect();
    let tong: i64 = ds.iter().map(|&(l, g)| tien(luong, gio_thang, l, g)).sum();
    let mut s = dau_kq(
        "Tiền làm thêm giờ, làm đêm",
        &dong(tong),
        "Mức ít nhất phải trả, ngoài tiền lương tháng",
    );
    let mut b = Bang::new();
    b.dong(
        "Tiền lương một giờ",
        &dong(mot_gio(luong, gio_thang)),
        &format!("{} đồng ÷ {gio_thang} giờ", so(luong)),
        &[cc(app, &ND145, "Khoản 1 Điều 55")],
    );
    for &(l, g) in &ds {
        let (khoan, dieu) = match l {
            Gio::DemTrongCa => ("Khoản 2 Điều 98", "Khoản 1 Điều 56"),
            Gio::ThuongNgay | Gio::NghiNgay | Gio::LeNgay => ("Khoản 1 Điều 98", "Khoản 1 Điều 55"),
            _ => ("Khoản 3 Điều 98", "Khoản 1 Điều 57"),
        };
        b.dong(
            ten(l),
            &dong(tien(luong, gio_thang, l, g)),
            &format!("{} giờ × {}% tiền lương một giờ", gio(g), l.phan_tram()),
            &[cc(app, &LAO_DONG, khoan), cc(app, &ND145, dieu)],
        );
    }
    s.push_str(&b.xong());
    let mut l = vec![];
    let lam_them: i64 = ds
        .iter()
        .filter(|d| d.0 != Gio::DemTrongCa)
        .map(|d| d.1)
        .sum();
    if lam_them > TRAN_THANG {
        l.push(format!(
            "Tổng số giờ làm thêm là {} giờ, vượt mức 40 giờ trong một tháng.<br>{}",
            gio(lam_them),
            cc(app, &LAO_DONG, "Khoản 2 Điều 107")
        ));
    }
    if lam_them > 0 {
        l.push(format!(
            "Mỗi năm được làm thêm tối đa 200 giờ, một số ngành nghề và trường hợp là 300 giờ.<br>{}",
            cc(app, &LAO_DONG, "Điều 107")
        ));
    }
    if ds.iter().any(|d| matches!(d.0, Gio::LeNgay | Gio::LeDem)) {
        l.push("Người hưởng lương ngày còn được trả tiền lương của chính ngày lễ, tết đó.".into());
    }
    l.push(format!(
        "Tiền làm thêm giờ, làm đêm theo đúng mức luật định được miễn thuế thu nhập cá nhân, phần trả cao hơn thì phải chịu thuế.<br>{}",
        cc(app, &ND253, "Điều 26")
    ));
    l.push(
        "Tiền lương một giờ hiện số đã làm tròn, các dòng khác tính từ số chưa làm tròn.".into(),
    );
    s.push_str(&luu_y(&l));
    s
}
