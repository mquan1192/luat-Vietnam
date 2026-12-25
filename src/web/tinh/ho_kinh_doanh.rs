//! Trang `/tinh/ho-kinh-doanh`: thuế của hộ kinh doanh, cá nhân kinh doanh và cá nhân cho thuê nhà đất.

use super::*;
use crate::tinh::ho_kinh_doanh::{
    cho_thue, tinh, Ra, Tncn, CHO_THUE, NGUONG, NGUONG_LOI_NHUAN, NHOM,
};

const GTGT: Vb = Vb {
    id: "congbao-43576",
    ten: "Luật Thuế giá trị gia tăng 2024",
};
const ND68: Vb = Vb {
    id: "congbao-469047",
    ten: "Nghị định 68/2026/NĐ-CP",
};
const ND141: Vb = Vb {
    id: "congbao-469455",
    ten: "Nghị định 141/2026/NĐ-CP",
};
const ND174: Vb = Vb {
    id: "congbao-45374",
    ten: "Nghị định 174/2025/NĐ-CP",
};
const ND398: Vb = Vb {
    id: "congbao-470896",
    ten: "Nghị định 398/2026/NĐ-CP",
};
const CHI_PHI: &str = "Chi phí kinh doanh cả năm";
const TIEN_THUE: &str = "Tiền cho thuê thu được cả năm";

/// Ô doanh thu theo thứ tự của `NHOM`: khóa, tên, gợi ý.
const O: [(&str, &str, &str); 5] = [
    (
        "hh",
        "Doanh thu bán hàng hóa",
        "Cửa hàng tạp hóa, quần áo, vật liệu, bán hàng trên mạng.",
    ),
    (
        "dv",
        "Doanh thu dịch vụ",
        "Cắt tóc, tư vấn, môi giới, nhà nghỉ, xây dựng không kèm vật liệu.",
    ),
    (
        "sx",
        "Doanh thu ăn uống, sản xuất, vận tải",
        "Gồm cả sửa chữa xe, máy móc và xây dựng có kèm vật liệu.",
    ),
    (
        "so",
        "Doanh thu nội dung số, cho thuê tài sản",
        "Trò chơi, phim, nhạc, quảng cáo số. Cho thuê xe, máy móc không kèm người lái.",
    ),
    ("kh", "Doanh thu hoạt động khác", ""),
];

pub(super) fn trang(app: &App, n: &mut Nhap) -> Khung {
    let thue = n.chu("loai") == "thue";
    let kq =
        n.p.keys()
            .any(|k| k != "loai")
            .then(|| {
                if thue {
                    let dt = n.tien_bat_buoc("tt", TIEN_THUE);
                    return kq_thue(app, dt);
                }
                let dt = O.map(|(k, ten, _)| n.tien(k, ten).unwrap_or(0));
                let tong: i64 = dt.iter().sum();
                if tong == 0 && n.loi.is_empty() {
                    n.sai(O[0].0, O[0].1, "Nhập doanh thu ở ít nhất một ô.");
                }
                let chi_phi = n.tien("cp", CHI_PHI);
                if tong > NGUONG_LOI_NHUAN && chi_phi.is_none() && n.loi.is_empty() {
                    n.sai(
                    "cp",
                    CHI_PHI,
                    "Doanh thu trên 3 tỷ đồng phải tính thuế theo lợi nhuận nên cần nhập chi phí.",
                );
                }
                let giam = n.co("giam");
                match tinh(dt, chi_phi, giam) {
                    Some(r) => kq_kinh_doanh(app, &r, giam),
                    None => khong_phai_nop(app, tong),
                }
            })
            .filter(|_| n.loi.is_empty());
    let mut f = String::new();
    if thue {
        f.push_str(&n.o_tien(
            "tt",
            TIEN_THUE,
            "Cộng tiền thuê của mọi nhà, đất, mặt bằng cho thuê trong năm. Không gồm tiền điện, nước thu hộ.",
        ));
    } else {
        for (k, ten, goi_y) in O {
            f.push_str(&n.o_tien(k, ten, goi_y));
        }
        f.push_str(&n.o_tien(
            "cp",
            CHI_PHI,
            "Chỉ tính chi phí có hóa đơn, chứng từ. Bắt buộc khi doanh thu trên 3 tỷ đồng, còn lại để trống được.",
        ));
        f.push_str(&n.o_danh_dau(
            "giam",
            "Năm 2026, hàng hóa, dịch vụ thuộc diện được giảm thuế giá trị gia tăng",
        ));
    }
    Khung {
        lede: "Tính thuế giá trị gia tăng và thuế thu nhập cá nhân cả năm của hộ kinh doanh, người bán hàng và người cho thuê nhà đất, áp dụng cho năm 2026 và 2027.",
        tab: day_tab(
            app,
            "ho-kinh-doanh",
            "Nguồn thu",
            &[
                ("", "Kinh doanh", !thue),
                ("?loai=thue", "Cho thuê nhà, đất", thue),
            ],
        ),
        ky: if thue { "?loai=thue" } else { "" },
        form: f,
        kq,
        vi_du: if thue {
            "loai=thue&tt=1.200.000.000"
        } else {
            "hh=2.000.000.000&cp=1.950.000.000"
        },
        them_vb: None,
        gioi_han: &[
            "Người vừa kinh doanh vừa cho thuê nhà đất.",
            "Đại lý bảo hiểm, xổ số, bán hàng đa cấp.",
            "Vàng, bạc, đá quý và hàng chịu thuế tiêu thụ đặc biệt.",
            "Thuế tài nguyên, thuế bảo vệ môi trường và tiền thuê đất.",
            "Phần thuế sàn thương mại điện tử đã khấu trừ, nộp thay.",
        ],
    }
}

fn khong_phai_nop(app: &App, tong: i64) -> String {
    khong(
        "Không phải nộp hai loại thuế này",
        &format!(
            "Thu cả năm {} đồng, chưa vượt 1 tỷ đồng nên không phải nộp thuế giá trị gia tăng và thuế thu nhập cá nhân.",
            so(tong)
        ),
    ) + &luu_y(&[format!(
        "Vẫn phải thông báo doanh thu của năm cho cơ quan thuế, chậm nhất ngày 31/01 năm sau.<br>{}",
        cc(app, &ND68, "Khoản 1 Điều 8")
    )]) + &can_cu(&[
        cc(app, &ND68, "Khoản 1 Điều 3"),
        cc(app, &ND68, "Khoản 1 Điều 4"),
        cc(app, &ND141, "Khoản 1 Điều 1"),
    ])
}

fn dong_giam(app: &App, b: &mut Bang, t: &Tncn) {
    if t.giam > 0 {
        b.dong(
            "Giảm 30% thuế thu nhập cá nhân",
            &format!("−{}", dong(t.giam)),
            "Áp dụng năm 2026 và 2027 khi doanh thu cả năm không quá 10 tỷ đồng",
            &[cc(app, &ND398, "Khoản 2 Điều 2")],
        );
    }
}

fn kq_thue(app: &App, dt: i64) -> String {
    let Some((gtgt, t)) = cho_thue(dt) else {
        return khong_phai_nop(app, dt);
    };
    let mut s = dau_kq(
        "Tổng thuế cả năm",
        &dong(gtgt + t.thue),
        &format!(
            "Thuế giá trị gia tăng {} đồng, thuế thu nhập cá nhân {} đồng",
            so(gtgt),
            so(t.thue)
        ),
    );
    let mut b = Bang::new();
    b.dong(
        "Thuế giá trị gia tăng",
        &dong(gtgt),
        &format!("{} × {} đồng", pt(CHO_THUE.gtgt), so(dt)),
        &[
            cc(app, &GTGT, "Khoản 2 Điều 12"),
            cc(app, &ND68, "Khoản 2 Điều 3"),
        ],
    );
    b.dong(
        "Thuế thu nhập cá nhân",
        &dong(t.truoc_giam),
        &format!(
            "{} × ({} đồng − {} đồng)",
            pt(CHO_THUE.tncn),
            so(dt),
            so(NGUONG)
        ),
        &[
            cc(app, &THUE, "Khoản 4 Điều 7"),
            cc(app, &ND68, "Khoản 4 Điều 4"),
        ],
    );
    dong_giam(app, &mut b, &t);
    s.push_str(&b.xong());
    s.push_str(&luu_y(&[
        "Mức trừ 1 tỷ đồng tính chung cho mọi nhà đất cho thuê trong năm.".into(),
        format!("Khai một lần, chậm nhất ngày 31/01 năm sau, hoặc hai lần, chậm nhất ngày 31/07 và ngày 31/01 năm sau.<br>{}", cc(app, &ND68, "Khoản 3 Điều 8")),
        "Cho thuê theo ngày như nhà nghỉ, homestay là dịch vụ lưu trú. Hãy dùng mục Kinh doanh, ô Doanh thu dịch vụ.".into(),
    ]));
    s
}

fn kq_kinh_doanh(app: &App, r: &Ra, giam_gtgt: bool) -> String {
    let (dt, ln) = (r.theo_doanh_thu.as_ref(), r.theo_loi_nhuan.as_ref());
    let thue_dt = dt.map(|t| t.thue);
    let thue_ln = ln.map(|l| l.thue.thue);
    // Có cả hai cách thì lấy số thấp hơn.
    let theo_ln = match (thue_dt, thue_ln) {
        (Some(a), Some(b)) => b < a,
        (a, _) => a.is_none(),
    };
    let tncn = if theo_ln { thue_ln } else { thue_dt }.unwrap_or(0);
    let mut s = dau_kq(
        "Tổng thuế cả năm",
        &dong(r.gtgt + tncn),
        &format!(
            "Thuế giá trị gia tăng {} đồng, thuế thu nhập cá nhân {} đồng",
            so(r.gtgt),
            so(tncn)
        ),
    );
    let co: Vec<_> = (0..5).filter(|&i| r.dong[i].doanh_thu > 0).collect();
    let _ = write!(s, r#"<h3 class="ct-h3">Thuế giá trị gia tăng</h3>"#);
    let mut b = Bang::new();
    for &i in &co {
        let mut c = vec![
            cc(app, &GTGT, "Khoản 2 Điều 12"),
            cc(app, &ND68, "Khoản 2 Điều 3"),
        ];
        if giam_gtgt {
            c.push(cc(app, &ND174, "Khoản 2 Điều 1"));
        }
        b.dong(
            O[i].1,
            &dong(r.dong[i].gtgt),
            &format!(
                "{}{} × {} đồng",
                pt(NHOM[i].gtgt),
                if giam_gtgt { " × 80%" } else { "" },
                so(r.dong[i].doanh_thu)
            ),
            &c,
        );
    }
    s.push_str(&b.xong());
    if let Some(t) = dt {
        let _ = write!(
            s,
            r#"<h3 class="ct-h3">Thuế thu nhập cá nhân theo doanh thu: {}</h3>"#,
            dong(t.thue)
        );
        let mut b = Bang::new();
        for &i in &co {
            let d = &r.dong[i];
            b.dong(
                O[i].1,
                &dong(d.tncn),
                &if d.tru == 0 {
                    format!("{} × {} đồng", pt(NHOM[i].tncn), so(d.doanh_thu))
                } else {
                    format!(
                        "{} × ({} đồng − {} đồng)",
                        pt(NHOM[i].tncn),
                        so(d.doanh_thu),
                        so(d.tru)
                    )
                },
                &[
                    cc(app, &THUE, "Khoản 3 Điều 7"),
                    cc(app, &ND68, "Khoản 3 Điều 4"),
                ],
            );
        }
        dong_giam(app, &mut b, t);
        s.push_str(&b.xong());
    }
    if let Some(l) = ln {
        let _ = write!(
            s,
            r#"<h3 class="ct-h3">Thuế thu nhập cá nhân theo lợi nhuận: {}</h3>"#,
            dong(l.thue.thue)
        );
        let mut b = Bang::new();
        b.dong(
            "Lợi nhuận",
            &dong(l.thu_nhap),
            &format!("Doanh thu {} đồng, trừ chi phí", so(r.tong)),
            &[cc(app, &ND68, "Khoản 5 Điều 4")],
        );
        b.dong(
            "Thuế thu nhập cá nhân",
            &dong(l.thue.truoc_giam),
            &format!("{}% × {} đồng", l.suat, so(l.thu_nhap)),
            &[cc(app, &THUE, "Khoản 2 Điều 7")],
        );
        dong_giam(app, &mut b, &l.thue);
        s.push_str(&b.xong());
    }
    let mut l = vec![];
    match (thue_dt, thue_ln) {
        (Some(a), Some(b)) => {
            l.push(format!(
                "{}<br>{}",
                if a == b {
                    "Hai cách tính ra số thuế bằng nhau.".to_string()
                } else {
                    format!(
                        "Tổng ở trên lấy cách tính theo {}, ít hơn cách kia {} đồng.",
                        if theo_ln { "lợi nhuận" } else { "doanh thu" },
                        so((a - b).abs())
                    )
                },
                cc(app, &ND68, "Khoản 5 Điều 4")
            ));
            l.push("Chọn cách tính theo lợi nhuận thì phải giữ cách này trong 2 năm liên tục.".into());
        }
        (Some(_), None) => l.push("Doanh thu từ 3 tỷ đồng trở xuống được chọn tính theo lợi nhuận. Nhập thêm chi phí để so sánh hai cách.".into()),
        _ => l.push("Doanh thu trên 3 tỷ đồng bắt buộc tính thuế thu nhập cá nhân theo lợi nhuận, và giữ cách này trong 2 năm liên tục.".into()),
    }
    if dt.is_some() && co.len() > 1 {
        l.push(format!("Mức trừ 1 tỷ đồng được trừ vào ngành có thuế suất cao trước, là cách có lợi nhất.<br>{}", cc(app, &ND68, "Khoản 3 Điều 4")));
    }
    if giam_gtgt {
        l.push(format!("Giảm thuế giá trị gia tăng chỉ áp dụng đến hết ngày 31/12/2026. Tính cho năm 2027 thì bỏ đánh dấu ô này.<br>{}", cc(app, &ND174, "Điều 2")));
    }
    s.push_str(&luu_y(&l));
    s
}
