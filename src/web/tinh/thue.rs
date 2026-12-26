//! Trang `/tinh/thue-tncn`: thuế thu nhập cá nhân từ tiền lương, theo tháng hoặc cả năm.

use super::*;
use crate::tinh::{
    bao_hiem, cac_bac, thue_tncn, tu_thuc_nhan, BaoHiem, Ky, ThueRa, ThueVao, BAN_THAN, PHU_THUOC,
};

/// Con số người dùng có trong tay ở kỳ tháng; mỗi cách có ô nhập riêng, các ô còn lại dùng chung.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cach {
    ChiuThue,
    Tong,
    BaoHiem,
    ThucNhan,
}

const CACH: [(&str, Cach, &str, &str); 4] = [
    (
        "thue",
        Cach::ChiuThue,
        "Lương chịu thuế",
        "Trước khi trừ bảo hiểm và thuế",
    ),
    (
        "tong",
        Cach::Tong,
        "Tổng lương",
        "Gồm cả tiền ăn, tiền làm thêm giờ",
    ),
    (
        "bh",
        Cach::BaoHiem,
        "Lương đóng bảo hiểm",
        "Ghi trong hợp đồng, sổ bảo hiểm",
    ),
    (
        "nhan",
        Cach::ThucNhan,
        "Lương thực nhận",
        "Số tiền về tài khoản",
    ),
];

/// Thu nhập chịu thuế lấy từ đâu ra, để viết thành phép tính ở kết quả.
#[derive(Clone, Copy)]
struct Nguon {
    cach: Cach,
    /// Số đã nhập ở ô chính của cách đó.
    so: i64,
    /// Khoản không tính thuế nằm trong số đã nhập.
    mien: i64,
    /// Khoản chịu thuế ngoài lương đóng bảo hiểm.
    them: i64,
}

/// Nút chọn con số đang có. Đổi nút thì CSS đổi ô nhập (`.ct-m`), không cần tải lại trang.
fn chon_cach(n: &Nhap, cach: Cach) -> String {
    let mut s = String::from(
        r#"<div class="ct-o" id="co" role="radiogroup" aria-labelledby="co-t"><p class="ct-co-t" id="co-t">Anh chị đang có con số nào?</p><div class="ct-co">"#,
    );
    for (k, c, ten, ta) in CACH {
        let _ = write!(
            s,
            r#"<label><input type="radio" name="co" value="{k}"{}><span><b>{ten}</b><small>{ta}</small></span></label>"#,
            if c == cach { " checked" } else { "" }
        );
    }
    let _ = write!(s, "</div>{}</div>", n.chu_i("co"));
    s
}

/// Các ô chỉ hiện ở vài cách nhập; `cach` là các mã ở `CACH`, cách nhau một dấu cách.
fn nhom(cach: &str, o: &str) -> String {
    format!(r#"<div class="ct-m" data-co="{cach}">{o}</div>"#)
}

pub(super) fn trang(app: &App, n: &mut Nhap, nay: NaiveDate) -> Khung {
    const TN: &str = "Thu nhập chịu thuế từ tiền lương";
    const TONG: &str = "Tổng lương trong tháng";
    const LUONG_BH: &str = "Lương đóng bảo hiểm";
    const THEM: &str = "Phụ cấp, thưởng chịu thuế ngoài lương đóng bảo hiểm";
    const NHAN: &str = "Lương thực nhận";
    const MIEN: &str = "Trong đó, khoản không tính thuế";
    const TU_NGUYEN_TEN: &str = "Hưu trí bổ sung, hưu trí tự nguyện, bảo hiểm nhân thọ";
    let ky = if n.chu("ky") == "nam" {
        Ky::Nam
    } else {
        Ky::Thang
    };
    if ky == Ky::Nam {
        n.khoa = "thue-tncn-nam";
    }
    let cach = CACH
        .iter()
        .find(|c| ky == Ky::Thang && c.0 == n.chu("co"))
        .map_or(Cach::ChiuThue, |c| c.1);
    let nhap = n.p.keys().any(|k| k != "ky" && k != "co");
    let vung = luong_vung::muc_thang(&app.luong_vung, nay);
    let kq = nhap
        .then(|| {
            let mut nguon = Nguon {
                cach,
                so: match cach {
                    Cach::ChiuThue => n.tien_bat_buoc("tn", TN),
                    Cach::Tong => n.tien_bat_buoc("tg", TONG),
                    Cach::BaoHiem => n.tien_bat_buoc("lb", LUONG_BH),
                    Cach::ThucNhan => n.tien_bat_buoc("nh", NHAN),
                },
                mien: 0,
                them: 0,
            };
            match cach {
                Cach::ChiuThue => {}
                Cach::BaoHiem => nguon.them = n.tien("pc", THEM).unwrap_or(0),
                Cach::Tong | Cach::ThucNhan => {
                    nguon.mien = n.tien("mt", MIEN).unwrap_or(0);
                    if n.loi.is_empty() && nguon.mien >= nguon.so {
                        n.sai("mt", MIEN, "Phải nhỏ hơn số tiền ở ô trên.");
                    }
                }
            }
            // Với lương thực nhận, đây mới là phần sau bảo hiểm và thuế; quy đổi ở dưới.
            let thu_nhap = nguon.so + nguon.them - nguon.mien;
            let tu_nguyen = n.tien("hn", TU_NGUYEN_TEN).unwrap_or(0);
            let mut v = ThueVao {
                ky,
                thu_nhap,
                bao_hiem: 0,
                phu_thuoc: 0,
                tu_nguyen,
                y_te: 0,
                giao_duc: 0,
                tu_thien: 0,
            };
            if ky == Ky::Nam {
                const BH: &str = "Bảo hiểm bắt buộc đã đóng trong năm";
                v.bao_hiem = n.tien("bh", BH).unwrap_or_else(|| {
                    n.sai("bh", BH, "Chưa nhập ô này. Không đóng thì ghi 0.");
                    0
                });
                if n.loi.is_empty() && v.bao_hiem > thu_nhap {
                    n.sai("bh", BH, "Lớn hơn thu nhập chịu thuế.");
                }
                v.phu_thuoc = i64::from(
                    n.so("pt", "Số tháng giảm trừ người phụ thuộc", 240)
                        .unwrap_or(0),
                );
                v.y_te = n.tien("yt", "Chi phí khám bệnh, chữa bệnh").unwrap_or(0);
                v.giao_duc = n.tien("gd", "Học phí, chi phí đào tạo").unwrap_or(0);
                v.tu_thien = n.tien("tt", "Đóng góp từ thiện, nhân đạo").unwrap_or(0);
                return kq_thue(app, &v, nguon, None, None);
            }
            const LUONG: &str = "Tiền lương đóng bảo hiểm";
            let tham_chieu = Thang::new(nay.year(), nay.month() as i32).map_or(0, muc_tham_chieu);
            // Không ghi riêng thì đóng bảo hiểm trên cả thu nhập chịu thuế.
            let (o_luong, ten_luong, luong) = match cach {
                Cach::BaoHiem => ("lb", LUONG_BH, Some(nguon.so)),
                _ => ("ld", LUONG, n.tien("ld", LUONG)),
            };
            let i = n.chu("vung").parse::<usize>().unwrap_or(1).clamp(1, 4) - 1;
            let dong_bh =
                |thu_nhap| bao_hiem(luong.unwrap_or(thu_nhap), tham_chieu, vung.map(|x| x.2[i]));
            v.phu_thuoc = i64::from(n.so("pt", "Số người phụ thuộc", 20).unwrap_or(0));
            if cach == Cach::ThucNhan && n.loi.is_empty() {
                v.thu_nhap = tu_thuc_nhan(thu_nhap, &v, |t| dong_bh(t).tong());
            }
            let can_cu = luong.unwrap_or(v.thu_nhap);
            if n.loi.is_empty() && can_cu > 0 && can_cu < tham_chieu {
                n.sai(
                    o_luong,
                    ten_luong,
                    format!(
                        "Tiền lương đóng bảo hiểm thấp nhất là {} đồng. Không đóng thì ghi 0.",
                        so(tham_chieu)
                    ),
                );
            }
            let bh = dong_bh(v.thu_nhap);
            if n.loi.is_empty() && bh.tong() > v.thu_nhap {
                n.sai("ld", LUONG, "Tiền bảo hiểm lớn hơn thu nhập chịu thuế.");
            }
            v.bao_hiem = bh.tong();
            kq_thue(
                app,
                &v,
                nguon,
                Some((&bh, tham_chieu)),
                vung.map(|x| (x.1, 20 * x.2[i])),
            )
        })
        .filter(|_| n.loi.is_empty());

    let mut f = String::new();
    if ky == Ky::Nam {
        f.push_str(&n.o_tien("tn", TN, "Cả năm, trước khi trừ bảo hiểm và thuế."));
        f.push_str(&n.o_tien(
            "bh",
            "Bảo hiểm bắt buộc đã đóng trong năm",
            "Phần trừ vào lương của anh chị. Không đóng thì ghi 0.",
        ));
        f.push_str(&n.o_so("pt", "Số tháng giảm trừ người phụ thuộc", "tháng", ""));
    } else {
        f.push_str(&chon_cach(n, cach));
        f.push_str(&nhom(
            "thue",
            &n.o_tien("tn", TN, "Mỗi tháng, trước khi trừ bảo hiểm và thuế."),
        ));
        f.push_str(&nhom(
            "tong",
            &n.o_tien("tg", TONG, "Mỗi tháng, trước khi trừ bảo hiểm và thuế."),
        ));
        f.push_str(&nhom(
            "bh",
            &(n.o_tien(
                "lb",
                LUONG_BH,
                "Mỗi tháng, số dùng để tính 8% bảo hiểm xã hội.",
            ) + &n.o_tien("pc", THEM, "Để trống nếu không có.")),
        ));
        f.push_str(&nhom(
            "nhan",
            &n.o_tien("nh", NHAN, "Mỗi tháng, sau khi trừ bảo hiểm và thuế."),
        ));
        f.push_str(&nhom(
            "tong nhan",
            &n.o_tien(
                "mt",
                MIEN,
                "Tiền làm thêm giờ, làm đêm, tiền ăn ca. Để trống nếu không có.",
            ),
        ));
        f.push_str(&n.o_so("pt", "Số người phụ thuộc", "người", ""));
    }
    // Các ô ít người cần thì gập lại; đã nhập hoặc có lỗi ở đó thì mở sẵn.
    let mut g = String::new();
    if ky == Ky::Thang {
        g.push_str(&nhom(
            "thue tong nhan",
            &n.o_tien(
                "ld",
                "Tiền lương đóng bảo hiểm",
                "Để trống nếu bằng thu nhập chịu thuế. Không đóng bảo hiểm thì ghi 0.",
            ),
        ));
        if vung.is_some() {
            g.push_str(&n.chon("vung", "Vùng lương tối thiểu nơi làm việc", &VUNG, "1"));
            let _ = write!(
                g,
                r#"<p class="ct-g ct-sau"><a href="{}{}">Tra vùng theo xã, phường</a></p>"#,
                app.base,
                luong_vung::DUONG
            );
        }
    }
    g.push_str(&n.o_tien(
        "hn",
        TU_NGUYEN_TEN,
        if ky == Ky::Nam {
            "Được trừ tối đa 36.000.000 đồng mỗi năm."
        } else {
            "Được trừ tối đa 3.000.000 đồng mỗi tháng."
        },
    ));
    if ky == Ky::Nam {
        g.push_str(&n.o_tien(
            "yt",
            "Chi phí khám bệnh, chữa bệnh",
            "Được trừ tối đa 23.000.000 đồng mỗi năm.",
        ));
        g.push_str(&n.o_tien(
            "gd",
            "Học phí, chi phí đào tạo",
            "Được trừ tối đa 24.000.000 đồng mỗi năm.",
        ));
        g.push_str(&n.o_tien("tt", "Đóng góp từ thiện, nhân đạo", ""));
    }
    let mo = ["ld", "hn", "yt", "gd", "tt"]
        .iter()
        .any(|k| !n.chu(k).is_empty() || n.loi_cua(k).is_some())
        || !matches!(n.chu("vung"), "" | "1");
    let _ = write!(
        f,
        r#"<details class="ct-them"{}><summary><b>{}</b><small>{}</small></summary><div>{g}</div></details>"#,
        if mo { " open" } else { "" },
        if ky == Ky::Nam {
            "Các khoản được trừ thêm"
        } else {
            "Bảo hiểm và khoản trừ khác"
        },
        if ky == Ky::Nam {
            "Bảo hiểm nhân thọ, y tế, học phí, từ thiện"
        } else {
            "Khi đóng bảo hiểm trên mức lương khác, hoặc có bảo hiểm nhân thọ"
        }
    );
    Khung {
        lede: "Tính thuế thu nhập cá nhân từ tiền lương của cá nhân cư trú theo biểu thuế năm bậc, áp dụng từ kỳ tính thuế 2026.",
        tab: day_tab(
            app,
            "thue-tncn",
            "Kỳ tính thuế",
            &[
                ("", "Theo tháng", ky == Ky::Thang),
                ("?ky=nam", "Cả năm, để quyết toán", ky == Ky::Nam),
            ],
        ),
        ky: if ky == Ky::Nam { "?ky=nam" } else { "" },
        form: f,
        kq,
        vi_du: if ky == Ky::Nam {
            "ky=nam&tn=600.000.000&bh=55.000.000&pt=12&yt=8.000.000&gd=20.000.000"
        } else {
            "tn=50.000.000&pt=1&vung=1"
        },
        them_vb: vung.filter(|_| ky == Ky::Thang).map(|x| x.0.to_string()),
        gioi_han: if ky == Ky::Nam {
            &[
                KHONG_CU_TRU,
                "Phần làm thêm giờ, phụ cấp, tiền ăn được miễn thuế: anh chị cần trừ ra trước khi nhập.",
                "Lương thỏa thuận theo số thực nhận, phải quy đổi ngược ra thu nhập chịu thuế.",
            ]
        } else {
            &[
                KHONG_CU_TRU,
                "Tiền thuê nhà, điện nước và khoản khác công ty trả thay cho người lao động.",
            ]
        },
    }
}

const KHONG_CU_TRU: &str =
    "Cá nhân không cư trú, hợp đồng dưới 3 tháng và thu nhập khác ngoài tiền lương.";

/// `bh` là các khoản bảo hiểm tính được (kỳ tháng) kèm mức tham chiếu; kỳ năm thì người dùng nhập.
/// `tran_tn` là số hiệu nghị định lương tối thiểu và mức trần bảo hiểm thất nghiệp.
fn kq_thue(
    app: &App,
    v: &ThueVao,
    nguon: Nguon,
    bh: Option<(&BaoHiem, i64)>,
    tran_tn: Option<(&str, i64)>,
) -> String {
    let r = thue_tncn(v);
    let nam = v.ky == Ky::Nam;
    let mut s = dau_kq(
        if nam {
            "Thuế thu nhập cá nhân cả năm"
        } else {
            "Thuế thu nhập cá nhân mỗi tháng"
        },
        &dong(r.thue),
        &if nguon.cach == Cach::ChiuThue {
            String::new()
        } else {
            format!("Tính trên thu nhập chịu thuế {} đồng", so(v.thu_nhap))
        },
    );
    s.push_str(&chia(v, &r, nguon.mien));
    s.push_str(r#"<h3 class="ct-h3">Cách tính từng bước</h3><ol class="tt-b">"#);

    buoc_dau(app, &mut s, v, &r, nguon);

    // Bảo hiểm bắt buộc
    if let Some((x, tham_chieu)) = bh.filter(|x| x.0.can_cu > 0) {
        let mut d = Dong::default();
        d.them("Bảo hiểm xã hội", &pt_cua("8%", x.can_cu), x.xa_hoi);
        d.them("Bảo hiểm y tế", &pt_cua("1,5%", x.can_cu), x.y_te);
        d.them(
            "Bảo hiểm thất nghiệp",
            &pt_cua("1%", x.can_cu_tn),
            x.that_nghiep,
        );
        if x.can_cu == 20 * tham_chieu {
            d.ghi(&format!(
                "Bảo hiểm xã hội, y tế tính trên mức trần {} đồng, bằng 20 × {} đồng mức tham chiếu.",
                so(x.can_cu),
                so(tham_chieu)
            ));
        }
        if let Some((so_nd, tran)) = tran_tn.filter(|t| t.1 == x.can_cu_tn) {
            d.ghi(&format!(
                "Bảo hiểm thất nghiệp tính trên mức trần {} đồng, bằng 20 lần lương tối thiểu vùng theo Nghị định {so_nd}.",
                so(tran)
            ));
        }
        buoc(
            &mut s,
            "Trừ bảo hiểm bắt buộc",
            &dong(-v.bao_hiem),
            &d.xong(),
            &[
                cc(app, &BHXH, "Khoản 1 Điều 33"),
                cc(app, &BHXH, "Khoản 1 Điều 31"),
                cc(app, &ND188, "Khoản 1 Điều 6"),
                cc(app, &ND374, "Khoản 1 Điều 4"),
                cc(app, &VIEC_LAM, "Khoản 2 Điều 34"),
            ],
        );
    } else if v.bao_hiem > 0 {
        buoc(
            &mut s,
            "Trừ bảo hiểm bắt buộc",
            &dong(-v.bao_hiem),
            "",
            &[cc(app, &ND253, "Khoản 2 Điều 46")],
        );
    }

    // Giảm trừ gia cảnh
    let mut d = Dong::default();
    d.them(
        "Bản thân",
        &if nam {
            nhan("12", "tháng", BAN_THAN)
        } else {
            String::new()
        },
        r.ban_than,
    );
    if r.phu_thuoc > 0 {
        d.them(
            "Người phụ thuộc",
            &nhan(
                &v.phu_thuoc.to_string(),
                if nam { "tháng" } else { "người" },
                PHU_THUOC,
            ),
            r.phu_thuoc,
        );
    }
    buoc(
        &mut s,
        "Trừ giảm trừ gia cảnh",
        &dong(-(r.ban_than + r.phu_thuoc)),
        &d.xong(),
        &[cc(app, &THUE, "Khoản 1 Điều 10")],
    );

    khoan_khac(app, &mut s, v, &r);

    // Thu nhập tính thuế
    let mut cong = so(v.thu_nhap);
    for x in [
        v.bao_hiem,
        r.ban_than + r.phu_thuoc,
        r.tu_nguyen + r.y_te + r.giao_duc + r.tu_thien,
    ] {
        if x > 0 {
            let _ = write!(cong, " − {}", so(x));
        }
    }
    let mut giai = phep(&cong, v.thu_nhap - r.tong_giam);
    if r.tinh_thue == 0 {
        giai.push_str(
            r#"<p class="ct-g">Các khoản giảm trừ lớn hơn thu nhập nên không phải nộp thuế</p>"#,
        );
    }
    buoc(
        &mut s,
        "Thu nhập tính thuế",
        &dong(r.tinh_thue),
        &giai,
        &[
            cc(app, &THUE, "Khoản 2 Điều 8"),
            cc(app, &ND253, "Khoản 2 Điều 46"),
        ],
    );
    if r.thue > 0 {
        buoc(
            &mut s,
            "Thuế theo từng bậc",
            &dong(r.thue),
            &bieu(v.ky, &r),
            &[cc(app, &THUE, "Điều 9")],
        );
    }
    let mut cong = so(v.thu_nhap);
    for x in [v.bao_hiem, r.thue] {
        if x > 0 {
            let _ = write!(cong, " − {}", so(x));
        }
    }
    if nguon.mien > 0 {
        let _ = write!(cong, " + {}", so(nguon.mien));
    }
    let mut giai = phep(&cong, r.con_lai + nguon.mien);
    if nguon.mien > 0 {
        giai.push_str(
            r#"<p class="ct-g">Khoản không tính thuế được cộng lại vì vẫn trả cho anh chị</p>"#,
        );
    }
    buoc(
        &mut s,
        "Thực nhận",
        &dong(r.con_lai + nguon.mien),
        &giai,
        &[],
    );
    s.push_str("</ol>");

    let mut l = vec![];
    if r.phu_thuoc > 0 {
        l.push(format!(
            "Mỗi người phụ thuộc chỉ được tính cho một người nộp thuế.<br>{}",
            cc(app, &THUE, "Khoản 3 Điều 10")
        ));
    }
    if r.y_te + r.giao_duc + r.tu_thien > 0 {
        l.push(format!("Muốn trừ chi phí y tế, giáo dục hoặc đóng góp từ thiện, anh chị phải tự quyết toán với cơ quan thuế.<br>{}", cc(app, &ND253, "Khoản 3 Điều 51")));
    }
    l.push(format!("Luật có hiệu lực từ 01/07/2026, riêng phần thuế từ tiền lương áp dụng cho cả năm 2026.<br>{}", cc(app, &THUE, "Khoản 2 Điều 29")));
    s.push_str(&luu_y(&l));
    s
}

/// Bước đầu: thu nhập chịu thuế, kèm phép tính từ con số đã nhập.
fn buoc_dau(app: &App, s: &mut String, v: &ThueVao, r: &ThueRa, nguon: Nguon) {
    let mut can_cu = vec![cc(app, &ND253, "Điều 8")];
    if nguon.mien > 0 {
        can_cu.push(cc(app, &ND253, "Khoản 1 Điều 26"));
    }
    let giai = match nguon.cach {
        Cach::ThucNhan => {
            can_cu.insert(0, cc(app, &ND253, "Khoản 4 Điều 46"));
            // Dùng `con_lai` thay cho số đã nhập để phép cộng luôn đúng tới từng đồng.
            let mut cong = so(r.con_lai);
            for x in [v.bao_hiem, r.thue] {
                if x > 0 {
                    let _ = write!(cong, " + {}", so(x));
                }
            }
            format!(
                r#"{}<p class="ct-g">{}</p>"#,
                phep(&cong, v.thu_nhap),
                if nguon.mien > 0 {
                    "Quy đổi ngược: lương thực nhận sau khi bỏ khoản không tính thuế, cộng bảo hiểm và thuế ở các bước dưới"
                } else {
                    "Quy đổi ngược: lương thực nhận cộng bảo hiểm và thuế ở các bước dưới"
                }
            )
        }
        _ if nguon.mien > 0 => phep(
            &format!("{} − {}", so(nguon.so), so(nguon.mien)),
            v.thu_nhap,
        ),
        _ if nguon.them > 0 => phep(
            &format!("{} + {}", so(nguon.so), so(nguon.them)),
            v.thu_nhap,
        ),
        _ => String::new(),
    };
    buoc(s, "Thu nhập chịu thuế", &dong(v.thu_nhap), &giai, &can_cu);
}

/// Phần trăm của `tong`, một chữ số lẻ.
fn ty_le(n: i64, tong: i64) -> String {
    pt((n * 1000 + tong / 2) / tong.max(1))
}

/// Thanh chia thu nhập thành ba phần: thực nhận, bảo hiểm, thuế.
fn chia(v: &ThueVao, r: &ThueRa, mien: i64) -> String {
    let phan = [
        ("nhan", "Thực nhận", r.con_lai + mien),
        ("bh", "Bảo hiểm bắt buộc", v.bao_hiem),
        ("thue", "Thuế", r.thue),
    ];
    let mut thanh = String::from(r#"<div class="tt-c"><div class="tt-t" aria-hidden="true">"#);
    let mut ds = String::from("<ul>");
    for (lop, ten, n) in phan {
        if n > 0 {
            let _ = write!(thanh, r#"<i class="{lop}" style="flex-grow:{n}"></i>"#);
        }
        let _ = write!(
            ds,
            r#"<li class="{lop}"><span>{ten}</span><b class="num">{}</b><small class="num">{}</small></li>"#,
            dong(n),
            ty_le(n, v.thu_nhap + mien)
        );
    }
    format!("{thanh}</div>{ds}</ul></div>")
}

/// Một bước: tên, kết quả, phần giải và các điều luật.
fn buoc(s: &mut String, ten: &str, kq: &str, giai: &str, can_cu: &[String]) {
    let _ = write!(
        s,
        r#"<li><div class="tt-d"><h4>{ten}</h4><b class="num">{kq}</b></div>{giai}"#
    );
    if !can_cu.is_empty() {
        let _ = write!(
            s,
            r#"<p class="tt-l"><span>Căn cứ:</span> {}</p>"#,
            can_cu
                .iter()
                .map(|c| format!("<span>{c}</span>"))
                .collect::<String>()
        );
    }
    s.push_str("</li>");
}

/// "8% × 30.000.000".
fn pt_cua(suat: &str, n: i64) -> String {
    format!(r#"<span translate="no">{suat} × {}</span>"#, so(n))
}

/// "2 người × 6.200.000 đồng".
fn nhan(n: &str, don_vi: &str, muc: i64) -> String {
    format!("{n} {don_vi} × {} đồng", so(muc))
}

/// Phép cộng trừ viết đủ số, kèm kết quả.
fn phep(ve_trai: &str, kq: i64) -> String {
    format!(
        r#"<p class="tt-p num" translate="no">{ve_trai} = <b>{}</b></p>"#,
        so(kq)
    )
}

/// Các khoản cộng lại thành một bước: tên, phép tính, số tiền.
#[derive(Default)]
struct Dong {
    hang: String,
    ghi: String,
}

impl Dong {
    fn them(&mut self, ten: &str, phep: &str, n: i64) {
        let _ = write!(
            self.hang,
            r#"<li><span>{ten}</span><small class="num">{phep}</small><b class="num">{}</b></li>"#,
            dong(n)
        );
    }

    fn ghi(&mut self, cau: &str) {
        let _ = write!(self.ghi, r#"<p class="ct-g">{cau}</p>"#);
    }

    fn xong(self) -> String {
        format!(r#"<ul class="tt-k">{}</ul>{}"#, self.hang, self.ghi)
    }
}

/// Đủ năm bậc của biểu thuế, thanh ở mỗi bậc cho thấy đã dùng bao nhiêu phần của bậc đó.
fn bieu(ky: Ky, r: &ThueRa) -> String {
    let mut s = String::from(
        r#"<table class="soan-b tt-bac"><thead><tr><th>Bậc thu nhập tính thuế</th><th>Thuế suất</th><th>Phần ở bậc này</th><th>Thuế</th></tr></thead><tbody>"#,
    );
    for (i, (tu, den, suat)) in cac_bac(ky).into_iter().enumerate() {
        let ten = match (tu, den) {
            (0, Some(d)) => format!("Đến {} đồng", so(d)),
            (t, Some(d)) => format!("Trên {} đến {} đồng", so(t), so(d)),
            (t, None) => format!("Trên {} đồng", so(t)),
        };
        let x = r.bac.get(i);
        // Bậc cuối không có mức trên nên có thu nhập là đầy thanh.
        let day = x.map_or(0, |x| den.map_or(100, |d| (x.phan * 100 / (d - tu)).max(2)));
        let (phan, thue) = x.map_or(("0".into(), "0".into()), |x| (dong(x.phan), dong(x.thue)));
        let _ = write!(
            s,
            r#"<tr{}><td>{ten}<i class="tt-m" aria-hidden="true"><i style="width:{day}%"></i></i></td><td class="num" data-c="Thuế suất"><span>{suat}%</span></td><td class="num" data-c="Phần ở bậc này"><span>{phan}</span></td><td class="num" data-c="Thuế"><span>{thue}</span></td></tr>"#,
            if x.is_none() {
                r#" class="khong-dung""#
            } else {
                ""
            },
        );
    }
    s.push_str("</tbody></table>");
    if r.bac.len() > 1 {
        let cong: Vec<String> = r.bac.iter().map(|x| so(x.thue)).collect();
        s.push_str(&phep(&cong.join(" + "), r.thue));
    }
    s
}

/// Các khoản giảm trừ khác; khoản nhập quá mức thì ghi mức tối đa đã áp.
fn khoan_khac(app: &App, s: &mut String, v: &ThueVao, r: &ThueRa) {
    let mut d = Dong::default();
    let mut can_cu = vec![];
    let mut tong = 0;
    for (ten, nhap, tinh, dieu, luat) in [
        (
            "Hưu trí, bảo hiểm nhân thọ tự nguyện",
            v.tu_nguyen,
            r.tu_nguyen,
            "Khoản 2 Điều 46",
            "Điều 8",
        ),
        (
            "Khám bệnh, chữa bệnh",
            v.y_te,
            r.y_te,
            "Khoản 2 Điều 49",
            "Điều 11",
        ),
        (
            "Giáo dục, đào tạo",
            v.giao_duc,
            r.giao_duc,
            "Khoản 2 Điều 49",
            "Điều 11",
        ),
        (
            "Từ thiện, nhân đạo",
            v.tu_thien,
            r.tu_thien,
            "Khoản 1 Điều 49",
            "Điều 11",
        ),
    ] {
        if tinh == 0 {
            continue;
        }
        tong += tinh;
        d.them(ten, "", tinh);
        if nhap > tinh {
            d.ghi(&format!(
                "Đã nhập {} đồng, chỉ được trừ tối đa {} đồng",
                so(nhap),
                so(tinh)
            ));
        }
        for c in [cc(app, &THUE, luat), cc(app, &ND253, dieu)] {
            if !can_cu.contains(&c) {
                can_cu.push(c);
            }
        }
    }
    if tong > 0 {
        buoc(s, "Trừ các khoản khác", &dong(-tong), &d.xong(), &can_cu);
    }
}
