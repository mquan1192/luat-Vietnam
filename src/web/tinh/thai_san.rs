//! Trang `/tinh/thai-san`: chế độ thai sản của người mẹ và của chồng khi sinh con.

use super::*;
use crate::tinh::thai_san::{mot_ngay_duong_suc, theo_ngay, Sinh, CON_HAI_TU};

const DAN_SO: Vb = Vb {
    id: "congbao-468675",
    ten: "Luật Dân số 2025",
};
const ND168: Vb = Vb {
    id: "congbao-469560",
    ten: "Nghị định 168/2026/NĐ-CP",
};
const THANG_SINH: &str = "Tháng sinh con";
const BQ: &str = "Bình quân tiền lương đóng bảo hiểm xã hội 6 tháng cuối";

fn doc_sinh(n: &mut Nhap, nay: NaiveDate) -> Sinh {
    let thang_nay = Thang::new(nay.year(), nay.month() as i32).unwrap_or(HUU_TU);
    // Luật Bảo hiểm xã hội 2024 áp dụng từ 07/2025.
    let thang = n
        .thang_nam(("ts", "ns"), THANG_SINH, HUU_TU, thang_nay.cong(12))
        .unwrap_or_else(|| {
            n.sai("ts", THANG_SINH, LOI_TRONG);
            HUU_TU
        });
    Sinh {
        thang,
        so_con: n.so("con", "Số con sinh lần này", 5).unwrap_or(1).max(1),
        con_hai: n.co("hai"),
        phau_thuat: n.co("pt"),
        duoi_32_tuan: n.co("non"),
    }
}

pub(super) fn trang(app: &App, n: &mut Nhap, nay: NaiveDate) -> Khung {
    let chong = n.chu("ai") == "chong";
    let kq =
        n.p.keys()
            .any(|k| k != "ai")
            .then(|| {
                if chong {
                    let sinh = doc_sinh(n, nay);
                    let binh_quan = n.tien_bat_buoc("bq", BQ);
                    return kq_chong(app, &sinh, binh_quan, n.co("mot"));
                }
                let dk = n.chu("dk");
                if !matches!(dk, "6" | "3" | "vs" | "khong") {
                    n.sai("dk", "Thời gian đóng bảo hiểm xã hội của mẹ", LOI_CHON);
                }
                let sinh = doc_sinh(n, nay);
                if dk == "khong" {
                    return khong_du(app, &sinh);
                }
                let binh_quan = n.tien_bat_buoc("bq", BQ);
                kq_me(app, &sinh, binh_quan, dk)
            })
            .filter(|_| n.loi.is_empty());
    let mut f = String::new();
    if !chong {
        f.push_str(&n.chon(
            "dk",
            "Thời gian đóng bảo hiểm xã hội của mẹ",
            &[
                ("6", "Từ đủ 6 tháng trong 12 tháng trước khi sinh"),
                (
                    "3",
                    "Phải nghỉ dưỡng thai theo chỉ định: đã đóng từ đủ 12 tháng, trong đó từ đủ 3 tháng trong 12 tháng trước khi sinh",
                ),
                (
                    "vs",
                    "Phải nghỉ việc để điều trị vô sinh: từ đủ 6 tháng trong 24 tháng trước khi sinh",
                ),
                ("khong", "Chưa đủ các mức trên"),
            ],
            "",
        ));
    }
    f.push_str(&n.o_thang_nam("ts", "ns", THANG_SINH, "Chưa sinh thì ghi tháng dự sinh."));
    f.push_str(&n.o_so(
        "con",
        "Số con sinh lần này",
        "con",
        "Để trống thì tính 1 con. Sinh đôi ghi 2.",
    ));
    f.push_str(&n.o_danh_dau(
        "hai",
        "Sinh con thứ hai: lúc sinh, người mẹ đang có một con đẻ còn sống",
    ));
    f.push_str(&n.o_danh_dau("pt", "Sinh phải phẫu thuật"));
    if chong {
        f.push_str(&n.o_danh_dau("non", "Con sinh dưới 32 tuần tuổi"));
        f.push_str(&n.o_danh_dau(
            "mot",
            "Vợ không đủ điều kiện hưởng, chồng đã đóng từ đủ 6 tháng trong 12 tháng trước khi vợ sinh",
        ));
    }
    f.push_str(&n.o_tien(
        "bq",
        BQ,
        if chong {
            "Mỗi tháng, của 6 tháng gần nhất trước khi nghỉ. Đóng chưa đủ 6 tháng thì lấy bình quân các tháng đã đóng."
        } else {
            "Mỗi tháng, của 6 tháng gần nhất trước khi nghỉ. Sinh từ ngày 15 trở đi và tháng đó có đóng thì tính cả tháng sinh."
        },
    ));
    Khung {
        lede: "Tính thời gian nghỉ và số tiền bảo hiểm xã hội trả khi sinh con, gồm mức mới cho con thứ hai áp dụng từ 01/07/2026.",
        tab: day_tab(
            app,
            "thai-san",
            "Người hưởng",
            &[
                ("", "Người mẹ", !chong),
                ("?ai=chong", "Người chồng", chong),
            ],
        ),
        ky: if chong { "?ai=chong" } else { "" },
        form: f,
        kq,
        vi_du: if chong {
            "ai=chong&ts=12&ns=2026&con=1&pt=1&bq=12.000.000"
        } else {
            "dk=6&ts=12&ns=2026&con=1&hai=1&bq=10.000.000"
        },
        them_vb: None,
        gioi_han: &[
            "Sảy thai, phá thai, thai chết, tránh thai, nhận con nuôi và mang thai hộ.",
            "Trường hợp mẹ hoặc con chết sau khi sinh.",
            "Người đóng bảo hiểm xã hội tự nguyện, quân đội, công an.",
            "Ngày nghỉ và tiền công ty tự trả thêm ngoài bảo hiểm xã hội.",
        ],
    }
}

/// Mức lương cơ sở của tháng `t`: nghị định hiện hành chỉ là căn cứ từ 07/2026.
fn cc_tham_chieu(app: &App, t: Thang) -> Vec<String> {
    let mut v = vec![cc(app, &BHXH, "Khoản 4 Điều 58")];
    if t >= CON_HAI_TU {
        v.push(cc(app, &LUONG_CO_SO, "Điều 3"));
    }
    v
}

fn dong_mot_lan(app: &App, b: &mut Bang, s: &Sinh) {
    b.dong(
        "Trợ cấp một lần khi sinh con",
        &dong(s.mot_lan()),
        &format!(
            "{} con × 2 × {} đồng, mức tham chiếu của tháng sinh",
            s.so_con,
            so(muc_tham_chieu(s.thang))
        ),
        &cc_tham_chieu(app, s.thang),
    );
}

fn khong_du(app: &App, sinh: &Sinh) -> String {
    khong(
        "Chưa đủ điều kiện hưởng chế độ thai sản",
        &format!(
            "Nếu chồng đã đóng bảo hiểm xã hội bắt buộc từ đủ 6 tháng trong 12 tháng trước khi sinh thì chồng được nhận trợ cấp một lần {} đồng.",
            so(sinh.mot_lan())
        ),
    ) + &can_cu(&[
        cc(app, &BHXH, "Khoản 2 Điều 50"),
        cc(app, &BHXH, "Khoản 1 Điều 58"),
    ])
}

fn kq_me(app: &App, sinh: &Sinh, binh_quan: i64, dk: &str) -> String {
    let thang = sinh.thang_nghi_me();
    let hang_thang = binh_quan * i64::from(thang);
    let mut s = dau_kq(
        "Tiền thai sản của người mẹ",
        &dong(hang_thang + sinh.mot_lan()),
        &format!("Nghỉ {thang} tháng, tính cả trợ cấp một lần"),
    );
    let mut b = Bang::new();
    let mut cc_nghi = vec![
        cc(app, &LAO_DONG, "Khoản 1 Điều 139"),
        cc(app, &BHXH, "Khoản 1 Điều 53"),
    ];
    if sinh.huong_con_hai() {
        cc_nghi.push(cc(app, &DAN_SO, "Khoản 1 Điều 14"));
        cc_nghi.push(cc(app, &ND168, "Khoản 1 Điều 2"));
    }
    b.dong(
        "Thời gian nghỉ",
        &format!("{thang} tháng"),
        if sinh.huong_con_hai() && thang == 7 {
            "Sinh con thứ hai từ 01/07/2026"
        } else if sinh.so_con > 1 {
            "6 tháng, thêm 1 tháng cho mỗi con từ con thứ hai trong lần sinh này"
        } else {
            "Gồm cả thời gian nghỉ trước khi sinh, tối đa 2 tháng"
        },
        &cc_nghi,
    );
    b.dong(
        "Trợ cấp trong thời gian nghỉ",
        &dong(hang_thang),
        &format!("{thang} tháng × {} đồng", so(binh_quan)),
        &[
            cc(app, &BHXH, "Khoản 1 Điều 59"),
            cc(app, &BHXH, "Khoản 3 Điều 59"),
        ],
    );
    dong_mot_lan(app, &mut b, sinh);
    s.push_str(&b.xong());
    let mut l = vec![format!(
        "Điều kiện về thời gian đóng anh chị đã chọn.<br>{}",
        cc(
            app,
            &BHXH,
            match dk {
                "3" => "Khoản 3 Điều 50",
                "vs" => "Khoản 5 Điều 50",
                _ => "Khoản 2 Điều 50",
            }
        )
    )];
    if sinh.huong_con_hai() && sinh.so_con > 1 {
        l.push("Luật chưa nói rõ sinh đôi ở lần sinh con thứ hai có được cộng cả hai mức hay không. Trang tính theo mức cao hơn, anh chị nên hỏi cơ quan bảo hiểm xã hội.".into());
    }
    l.push(format!(
        "Trước khi sinh được nghỉ khám thai tối đa 5 lần, mỗi lần không quá 2 ngày làm việc, mỗi ngày {} đồng.<br>{}<br>{}",
        so(theo_ngay(binh_quan, 1)),
        cc(app, &BHXH, "Điều 51"),
        cc(app, &BHXH, "Khoản 2 Điều 59")
    ));
    l.push(format!(
        "Trong 30 ngày sau khi hết thời gian nghỉ, sức khỏe chưa phục hồi thì được nghỉ dưỡng sức tối đa {} ngày, mỗi ngày {} đồng.<br>{}",
        sinh.ngay_duong_suc(),
        so(mot_ngay_duong_suc(sinh.thang)),
        cc(app, &BHXH, "Điều 60")
    ));
    l.push(format!(
        "Thời gian nghỉ sinh được tính là thời gian đóng bảo hiểm xã hội, mẹ và người sử dụng lao động không phải đóng. Mẹ đã nghỉ việc trước khi sinh thì không được tính.<br>{}<br>{}",
        cc(app, &BHXH, "Khoản 8 Điều 53"),
        cc(app, &BHXH, "Khoản 4 Điều 50")
    ));
    if sinh.thang >= CON_HAI_TU {
        l.push(format!("Ngoài bảo hiểm xã hội, phụ nữ dân tộc thiểu số rất ít người được hỗ trợ ít nhất 2.000.000 đồng khi sinh con. Từ 01/01/2027 có thêm phụ nữ ở tỉnh, thành phố có mức sinh thấp và phụ nữ sinh đủ 2 con trước 35 tuổi.<br>{}", cc(app, &ND168, "Khoản 1 Điều 3")));
    }
    s.push_str(&luu_y(&l));
    s
}

fn kq_chong(app: &App, sinh: &Sinh, binh_quan: i64, mot_lan: bool) -> String {
    let ngay = sinh.ngay_nghi_cha();
    let tien = theo_ngay(binh_quan, ngay);
    let tong = tien + if mot_lan { sinh.mot_lan() } else { 0 };
    let mut s = dau_kq(
        "Tiền thai sản của người chồng",
        &dong(tong),
        &format!("Nghỉ {ngay} ngày làm việc"),
    );
    let mut b = Bang::new();
    let theo_dan_so = sinh.huong_con_hai() && ngay == 10 && sinh.so_con == 1;
    let mut cc_nghi = vec![cc(app, &BHXH, "Khoản 2 Điều 53")];
    if theo_dan_so {
        cc_nghi.push(cc(app, &DAN_SO, "Khoản 1 Điều 14"));
        cc_nghi.push(cc(app, &ND168, "Khoản 1 Điều 2"));
    }
    b.dong(
        "Thời gian nghỉ",
        &format!("{ngay} ngày làm việc"),
        match sinh.so_con {
            _ if theo_dan_so => "Vợ sinh con thứ hai từ 01/07/2026",
            1 if ngay == 7 => "Vợ sinh phải phẫu thuật hoặc con sinh dưới 32 tuần tuổi",
            1 => "Vợ sinh một con, không phẫu thuật",
            _ if sinh.phau_thuat => {
                "Sinh đôi phải phẫu thuật 14 ngày, thêm 3 ngày cho mỗi con từ con thứ ba"
            }
            _ => "Sinh đôi 10 ngày, thêm 3 ngày cho mỗi con từ con thứ ba",
        },
        &cc_nghi,
    );
    b.dong(
        "Trợ cấp trong thời gian nghỉ",
        &dong(tien),
        &format!("{} đồng ÷ 24 × {ngay} ngày", so(binh_quan)),
        &[
            cc(app, &BHXH, "Khoản 1 Điều 59"),
            cc(app, &BHXH, "Khoản 2 Điều 59"),
        ],
    );
    if mot_lan {
        dong_mot_lan(app, &mut b, sinh);
    }
    s.push_str(&b.xong());
    let mut l = vec![
        format!("Chồng phải đang đóng bảo hiểm xã hội bắt buộc khi vợ sinh.<br>{}", cc(app, &BHXH, "Khoản 1 Điều 50")),
        format!("Phải bắt đầu nghỉ trong 60 ngày từ ngày vợ sinh. Có thể chia nhiều lần, lần cuối cũng phải bắt đầu trong 60 ngày đó.<br>{}", cc(app, &BHXH, "Khoản 3 Điều 53")),
    ];
    if !mot_lan {
        l.push(format!("Vợ không đủ điều kiện mà chồng đã đóng từ đủ 6 tháng trong 12 tháng trước khi vợ sinh thì chồng nhận thêm trợ cấp một lần {} đồng.<br>{}", so(sinh.mot_lan()), cc(app, &BHXH, "Khoản 1 Điều 58")));
    }
    s.push_str(&luu_y(&l));
    s
}
