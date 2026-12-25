//! Trang `/tinh/that-nghiep`: mức và thời gian hưởng trợ cấp thất nghiệp.

use super::*;
use crate::tinh::that_nghiep::{tinh, Vao};

const DONG: &str = "Thời gian đã đóng bảo hiểm thất nghiệp";
const CUOI: &str = "Tháng đóng cuối cùng";

pub(super) fn trang(app: &App, n: &mut Nhap, nay: NaiveDate) -> Khung {
    let kq = (!n.p.is_empty())
        .then(|| {
            let ly = n.chu("ly");
            if !matches!(ly, "dung" | "trai" | "huu") {
                n.sai("ly", "Lý do nghỉ việc", LOI_CHON);
            }
            if matches!(ly, "trai" | "huu") {
                return khong_huong(app, ly);
            }
            let dong = n.nam_thang("dn", "dt", DONG).unwrap_or_else(|| {
                n.sai("dn", DONG, LOI_TRONG);
                0
            });
            let binh_quan = n.tien_bat_buoc("bq", "Bình quân tiền lương đóng bảo hiểm thất nghiệp");
            let thang_nay = Thang::new(nay.year(), nay.month() as i32).unwrap_or(HUU_TU);
            // Luật Việc làm 2025 áp dụng từ 01/2026.
            let dau = Thang::new(2026, 1).unwrap_or(HUU_TU);
            let cuoi = n
                .thang_nam(("tc", "nc"), CUOI, dau, thang_nay.cong(12))
                .unwrap_or(thang_nay);
            let i = n.chu("vung").parse::<usize>().unwrap_or(1).clamp(1, 4) - 1;
            let ngay = NaiveDate::from_ymd_opt(cuoi.nam(), cuoi.thang() as u32, 1).unwrap_or(nay);
            let vung = luong_vung::muc_thang(&app.luong_vung, ngay).map(|x| (x.0, x.1, x.2[i]));
            ket_qua(app, dong, binh_quan, vung)
        })
        .filter(|_| n.loi.is_empty());
    let mut f = n.chon(
        "ly",
        "Lý do nghỉ việc",
        &[
            (
                "dung",
                "Hết hạn hợp đồng, hai bên thỏa thuận, mất việc, bị sa thải hoặc xin nghỉ đúng luật",
            ),
            ("trai", "Tự chấm dứt hợp đồng trái luật"),
            ("huu", "Nghỉ khi đã đủ điều kiện hưởng lương hưu"),
        ],
        "",
    );
    f.push_str(&n.o_nam_thang(
        "dn",
        "dt",
        DONG,
        "Chỉ tính phần chưa hưởng trợ cấp. Xem trên sổ bảo hiểm xã hội.",
    ));
    f.push_str(&n.o_tien(
        "bq",
        "Bình quân tiền lương đóng bảo hiểm thất nghiệp",
        "Mỗi tháng, của 6 tháng đã đóng gần nhất trước khi nghỉ.",
    ));
    f.push_str(&n.chon("vung", "Vùng lương tối thiểu nơi làm việc", &VUNG, "1"));
    let _ = write!(
        f,
        r#"<p class="ct-g ct-sau">Dùng để tính mức tối đa. <a href="{}{}">Tra vùng theo xã, phường</a></p>"#,
        app.base,
        luong_vung::DUONG
    );
    f.push_str(&n.o_thang_nam("tc", "nc", CUOI, "Để trống thì lấy tháng này."));
    Khung {
        lede: "Tính mức trợ cấp thất nghiệp mỗi tháng, số tháng được nhận và phần thời gian đóng được giữ lại, theo Luật Việc làm 2025.",
        tab: String::new(),
        ky: "",
        form: f,
        kq,
        vi_du: "ly=dung&dn=5&dt=5&bq=10.000.000&vung=1",
        them_vb: None,
        gioi_han: &[
            "Trường hợp bị tạm dừng, chấm dứt hưởng giữa chừng hoặc được bổ sung thời gian đóng sau khi đã hưởng.",
            "Hỗ trợ học nghề và các chế độ khác của bảo hiểm thất nghiệp.",
            "Trợ cấp thôi việc, mất việc làm do người sử dụng lao động trả, có công cụ riêng.",
        ],
    }
}

fn khong_huong(app: &App, ly: &str) -> String {
    let loi = if ly == "trai" {
        "Người lao động tự chấm dứt hợp đồng trái luật không được hưởng trợ cấp thất nghiệp."
    } else {
        "Người nghỉ việc khi đã đủ điều kiện hưởng lương hưu nhận lương hưu, không hưởng trợ cấp thất nghiệp."
    };
    khong("Không có trợ cấp thất nghiệp", loi) + &can_cu(&[cc(app, &VIEC_LAM, "Khoản 1 Điều 38")])
}

/// `vung`: mã, số hiệu nghị định lương tối thiểu và mức tháng của vùng.
fn ket_qua(app: &App, dong_bh: i32, binh_quan: i64, vung: Option<(&str, &str, i64)>) -> String {
    let v = Vao {
        dong: dong_bh,
        binh_quan,
        toi_thieu: vung.map(|x| x.2),
    };
    let Some(r) = tinh(&v) else {
        return khong(
            "Chưa đủ điều kiện",
            "Cần đóng bảo hiểm thất nghiệp từ đủ 12 tháng trong 24 tháng trước khi nghỉ việc. Hợp đồng từ đủ 1 tháng đến dưới 12 tháng thì xét trong 36 tháng.",
        ) + &can_cu(&[cc(app, &VIEC_LAM, "Khoản 1 Điều 38")]);
    };
    let mut s = dau_kq(
        "Trợ cấp thất nghiệp mỗi tháng",
        &dong(r.muc),
        &format!(
            "Nhận trong {} tháng, tổng cộng {} đồng",
            r.thang,
            so(r.tong)
        ),
    );
    let mut b = Bang::new();
    b.dong(
        "60% bình quân tiền lương",
        &dong(r.theo_luong),
        &format!("60% × {} đồng", so(binh_quan)),
        &[cc(app, &VIEC_LAM, "Khoản 1 Điều 39")],
    );
    if let (Some(tran), Some((id, so_nd, muc))) = (r.tran, vung) {
        b.dong(
            "Mức tối đa",
            &dong(tran),
            &format!("5 × {} đồng, lương tối thiểu tháng của vùng", so(muc)),
            &[
                cc(app, &VIEC_LAM, "Khoản 1 Điều 39"),
                format!(
                    r#"<a href="{}/van-ban/{id}">Nghị định {so_nd}</a>"#,
                    app.base
                ),
            ],
        );
    }
    b.dong(
        "Số tháng được nhận",
        &format!("{} tháng", r.thang),
        &format!(
            "Đã đóng {}. Đủ 12 đến 36 tháng được 3 tháng, thêm mỗi 12 tháng được 1 tháng, tối đa 12 tháng",
            nam_thang(dong_bh)
        ),
        &[cc(app, &VIEC_LAM, "Khoản 2 Điều 39")],
    );
    b.dong(
        "Tổng số tiền",
        &dong(r.tong),
        &format!("{} tháng × {} đồng", r.thang, so(r.muc)),
        &[],
    );
    if r.bao_luu > 0 {
        b.dong(
            "Thời gian đóng được giữ lại",
            &format!("{} tháng", r.bao_luu),
            "Tính cho lần hưởng sau",
            &[cc(app, &ND374, "Khoản 1 Điều 8")],
        );
    }
    s.push_str(&b.xong());
    let mut l = vec![];
    if vung.is_none() {
        l.push(
            "Chưa xét mức tối đa, vì kho luật không có mức lương tối thiểu của tháng này.".into(),
        );
    }
    if r.mat > 0 {
        l.push(format!(
            "Đóng trên 144 tháng thì {} tháng vượt không được giữ lại cho lần sau.<br>{}",
            r.mat,
            cc(app, &ND374, "Khoản 1 Điều 8")
        ));
    }
    l.push(format!("Phải đóng đủ 12 tháng trong 24 tháng trước khi nghỉ việc. Hợp đồng từ đủ 1 tháng đến dưới 12 tháng thì xét trong 36 tháng.<br>{}", cc(app, &VIEC_LAM, "Khoản 1 Điều 38")));
    l.push(format!("Nộp hồ sơ trong 3 tháng từ ngày chấm dứt hợp đồng. Trợ cấp tính từ ngày làm việc thứ 11 sau khi nộp đủ hồ sơ, nếu lúc đó vẫn chưa có việc làm phải đóng bảo hiểm xã hội bắt buộc.<br>{}<br>{}", cc(app, &VIEC_LAM, "Khoản 1 Điều 38"), cc(app, &VIEC_LAM, "Khoản 3 Điều 39")));
    l.push(format!("Hằng tháng phải thông báo việc tìm việc làm, không thông báo thì bị tạm dừng trợ cấp.<br>{}<br>{}", cc(app, &VIEC_LAM, "Điều 40"), cc(app, &VIEC_LAM, "Khoản 2 Điều 41")));
    l.push(format!(
        "Trợ cấp thất nghiệp không phải chịu thuế thu nhập cá nhân.<br>{}",
        cc(app, &ND253, "Khoản 3 Điều 8")
    ));
    s.push_str(&luu_y(&l));
    s
}
