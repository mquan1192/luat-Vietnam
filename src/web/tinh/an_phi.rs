//! Trang `/tinh/an-phi`: án phí sơ thẩm, tạm ứng án phí và án phí phúc thẩm.

use super::*;
use crate::tinh::an_phi::{tinh, Loai, Vao};

const NQ326: Vb = Vb {
    id: "vbpl-126526",
    ten: "Nghị quyết 326/2016/UBTVQH14",
};
const TO_TUNG: Vb = Vb {
    id: "congbao-18411",
    ten: "Bộ luật Tố tụng dân sự 2015",
};
const GIA: &str = "Giá trị tranh chấp";
const DUOC: &str = "Phần nguyên đơn được Tòa án chấp nhận hoặc được chia";

pub(super) fn trang(app: &App, n: &mut Nhap) -> Khung {
    let kq = (!n.p.is_empty())
        .then(|| {
            let loai = match n.chu("loai") {
                "ds" => Loai::DanSu,
                "chia" => Loai::ChiaTaiSan,
                "lh" => Loai::LyHon,
                "kd" => Loai::KinhDoanh,
                "ld" => Loai::LaoDong,
                "hc" => Loai::HanhChinh,
                _ => {
                    n.sai("loai", "Loại vụ án", LOI_CHON);
                    Loai::DanSu
                }
            };
            let gia = n.tien("gia", GIA).filter(|g| *g > 0);
            let duoc = n.tien("duoc", DUOC);
            let gia_tri = match (gia, duoc) {
                _ if loai == Loai::HanhChinh => None,
                (None, None) => None,
                (None, Some(_)) => {
                    n.sai("gia", GIA, LOI_TRONG);
                    None
                }
                (Some(_), None) if loai.chia() => {
                    n.sai(
                        "duoc",
                        DUOC,
                        "Chia tài sản thì cần ghi phần nguyên đơn được chia.",
                    );
                    None
                }
                (Some(g), Some(d)) if d > g => {
                    n.sai(
                        "duoc",
                        DUOC,
                        "Số này không được lớn hơn giá trị tranh chấp.",
                    );
                    None
                }
                (Some(g), d) => Some((g, d.unwrap_or(g))),
            };
            let v = Vao {
                loai,
                gia_tri,
                rut_gon: n.co("rg"),
            };
            ket_qua(app, &v)
        })
        .filter(|_| n.loi.is_empty());
    let mut f = n.chon(
        "loai",
        "Loại vụ án",
        &[
            ("ds", "Dân sự: đòi nợ, bồi thường, hợp đồng, nhà đất"),
            ("chia", "Chia thừa kế, chia tài sản chung"),
            ("lh", "Ly hôn, có hoặc không chia tài sản"),
            ("kd", "Kinh doanh, thương mại"),
            ("ld", "Lao động"),
            ("hc", "Hành chính: kiện quyết định của cơ quan nhà nước"),
        ],
        "",
    );
    f.push_str(&n.o_tien(
        "gia",
        GIA,
        "Số tiền đòi hoặc tổng giá trị tài sản xin chia. Để trống nếu yêu cầu không tính được bằng tiền.",
    ));
    f.push_str(&n.o_tien(
        "duoc",
        DUOC,
        "Để trống thì tính như Tòa án chấp nhận toàn bộ. Chia tài sản thì ghi phần nguyên đơn được chia.",
    ));
    f.push_str(&n.o_danh_dau("rg", "Tòa án giải quyết theo thủ tục rút gọn"));
    Khung {
        lede: "Tính án phí sơ thẩm của mỗi bên, tiền tạm ứng phải nộp khi khởi kiện và án phí phúc thẩm khi kháng cáo.",
        tab: String::new(),
        ky: "",
        form: f,
        kq,
        vi_du: "loai=ds&gia=500.000.000&duoc=300.000.000",
        them_vb: None,
        gioi_han: &[
            "Yêu cầu phản tố của bị đơn và yêu cầu độc lập của người liên quan.",
            "Vụ án có nhiều nguyên đơn, nhiều bị đơn hoặc nhiều người được chia tài sản.",
            "Án phí hình sự và lệ phí giải quyết việc dân sự, như công nhận thuận tình ly hôn.",
            "Chi phí giám định, định giá tài sản, luật sư và thi hành án.",
        ],
    }
}

/// Cách tính án phí trên phần giá trị `gia`.
fn cach_tinh(l: Loai, gia: i64, rut_gon: bool) -> String {
    if gia <= 0 {
        return "Không có phần này nên không chịu án phí".into();
    }
    let (moc, co_dinh, ty_le) = l.bac(gia);
    let mut s = if moc > 0 {
        format!(
            "{} đồng, thêm {} của phần vượt {} đồng, tính trên {} đồng",
            so(co_dinh),
            pt(ty_le),
            so(moc),
            so(gia)
        )
    } else if l.theo_gia_tri(gia) == l.khong_gia_ngach() {
        format!("Mức thấp nhất, tính trên {} đồng", so(gia))
    } else {
        format!("{} × {} đồng", pt(ty_le), so(gia))
    };
    if rut_gon {
        s.push_str("<br>Giảm 50% theo thủ tục rút gọn");
    }
    s
}

fn ket_qua(app: &App, v: &Vao) -> String {
    let l = v.loai;
    let r = tinh(v);
    let hanh_chinh = l == Loai::HanhChinh;
    let ly_hon = l == Loai::LyHon;
    // Phần án phí của riêng yêu cầu ly hôn.
    let rieng = if ly_hon {
        tinh(&Vao {
            gia_tri: None,
            ..*v
        })
        .nguyen_don
    } else {
        0
    };
    let muc = |dieu: &str| {
        let mut c = vec![cc(app, &NQ326, "Khoản 1 Điều 6"), cc(app, &NQ326, dieu)];
        if v.rut_gon {
            c.push(cc(app, &NQ326, "Khoản 2 Điều 6"));
        }
        c
    };
    let rg = if v.rut_gon {
        "<br>Giảm 50% theo thủ tục rút gọn"
    } else {
        ""
    };
    let mut b = Bang::new();
    let mut s = if let Some((gia, duoc)) = v.gia_tri {
        let con = gia - duoc;
        let (phan_ng, phan_bi, dieu) = if l.chia() {
            (
                duoc,
                con,
                if ly_hon {
                    "Khoản 5 Điều 27"
                } else {
                    "Khoản 7 Điều 27"
                },
            )
        } else {
            (con, duoc, "Khoản 4 Điều 26")
        };
        if ly_hon {
            b.dong(
                "Án phí ly hôn",
                &dong(rieng),
                &format!("Nguyên đơn chịu, dù Tòa án có chấp nhận yêu cầu hay không{rg}"),
                &muc("Khoản 5 Điều 27"),
            );
        }
        b.dong(
            if l.chia() {
                "Nguyên đơn, trên phần được chia"
            } else {
                "Nguyên đơn, trên phần không được chấp nhận"
            },
            &dong(r.nguyen_don - rieng),
            &cach_tinh(l, phan_ng, v.rut_gon),
            &muc(dieu),
        );
        b.dong(
            if l.chia() {
                "Bị đơn, trên phần được chia"
            } else {
                "Bị đơn, trên phần được chấp nhận"
            },
            &dong(r.bi_don),
            &cach_tinh(l, phan_bi, v.rut_gon),
            &muc(dieu),
        );
        dau_kq(
            "Tổng án phí sơ thẩm",
            &dong(r.nguyen_don + r.bi_don),
            &format!(
                "Nguyên đơn chịu {} đồng, bị đơn chịu {} đồng",
                so(r.nguyen_don),
                so(r.bi_don)
            ),
        )
    } else {
        let phi = r.nguyen_don + r.bi_don;
        b.dong(
            "Án phí sơ thẩm",
            &dong(phi),
            &format!("Mức cố định{rg}"),
            &muc(if hanh_chinh {
                "Điều 32"
            } else if ly_hon {
                "Khoản 5 Điều 27"
            } else {
                "Điều 26"
            }),
        );
        dau_kq(
            "Án phí sơ thẩm",
            &dong(phi),
            if ly_hon {
                "Nguyên đơn chịu, dù Tòa án có chấp nhận yêu cầu hay không"
            } else if hanh_chinh {
                "Người khởi kiện chịu nếu thua, bên bị kiện chịu nếu quyết định, hành vi bị kiện là trái luật"
            } else {
                "Bên thua kiện chịu"
            },
        )
    };
    b.dong(
        "Tạm ứng khi khởi kiện",
        &dong(r.tam_ung),
        if v.gia_tri.is_some() {
            "Khoảng 50% án phí của phần nguyên đơn yêu cầu, Tòa án ghi số chính thức trong thông báo"
        } else {
            "Bằng mức án phí"
        },
        &[cc(
            app,
            &NQ326,
            if v.rut_gon {
                "Khoản 4 Điều 7"
            } else if hanh_chinh {
                "Khoản 3 Điều 7"
            } else {
                "Khoản 2 Điều 7"
            },
        )],
    );
    b.dong(
        "Án phí phúc thẩm",
        &dong(r.phuc_tham),
        "Người kháng cáo chịu nếu Tòa án cấp phúc thẩm giữ nguyên bản án",
        &muc(if hanh_chinh {
            "Điều 34"
        } else {
            "Điều 29"
        }),
    );
    s.push_str(&b.xong());
    let mut ds = vec![];
    if hanh_chinh {
        ds.push(format!(
            "Nộp tạm ứng trong 10 ngày kể từ ngày nhận thông báo của Tòa án.<br>{}",
            cc(app, &NQ326, "Khoản 2 Điều 17")
        ));
        ds.push(format!(
            "Đối thoại thành trước khi mở phiên tòa thì chỉ chịu 50% án phí.<br>{}",
            cc(app, &NQ326, "Khoản 4 Điều 32")
        ));
        ds.push("Có đòi bồi thường thiệt hại thì phần đó tính án phí như vụ án dân sự.".into());
    } else {
        ds.push(format!("Nộp tạm ứng trong 7 ngày kể từ ngày nhận giấy báo của Tòa án, sau đó Tòa án mới thụ lý vụ án.<br>{}", cc(app, &TO_TUNG, "Điều 195")));
        ds.push(format!(
            "Hòa giải thành trước khi mở phiên tòa thì chỉ chịu 50% án phí.<br>{}",
            cc(app, &NQ326, "Khoản 7 Điều 26")
        ));
    }
    if ly_hon {
        ds.push(format!(
            "Thuận tình ly hôn thì mỗi bên chịu một nửa án phí ly hôn.<br>{}",
            cc(app, &NQ326, "Khoản 5 Điều 27")
        ));
    }
    if l == Loai::DanSu {
        ds.push(format!("Tranh chấp đất hoặc tài sản mà Tòa án chỉ xét ai có quyền, không định giá, thì án phí là 300.000 đồng.<br>{}", cc(app, &NQ326, "Khoản 2 Điều 27")));
    }
    ds.push(format!(
        "{}<br>{}",
        if l == Loai::LaoDong {
            "Người lao động đòi lương, trợ cấp, bảo hiểm xã hội, bồi thường hoặc kiện vì bị sa thải trái luật được miễn án phí và tạm ứng."
        } else {
            "Trẻ em, người cao tuổi, người khuyết tật, hộ nghèo, hộ cận nghèo, người có công và một số trường hợp khác được miễn án phí và tạm ứng."
        },
        cc(app, &NQ326, "Khoản 1 Điều 12")
    ));
    s.push_str(&luu_y(&ds));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viet_cach_tinh() {
        const TR: i64 = 1_000_000;
        assert_eq!(
            cach_tinh(Loai::DanSu, 300 * TR, false),
            "5% × 300.000.000 đồng"
        );
        assert_eq!(
            cach_tinh(Loai::DanSu, 5_000 * TR, false),
            "112.000.000 đồng, thêm 0,1% của phần vượt 4.000.000.000 đồng, tính trên 5.000.000.000 đồng"
        );
        assert_eq!(
            cach_tinh(Loai::DanSu, 2 * TR, false),
            "Mức thấp nhất, tính trên 2.000.000 đồng"
        );
    }
}
