//! Trang `/tinh/nha-dat`: thuế thu nhập cá nhân, lệ phí trước bạ, phí công chứng khi chuyển nhà đất.

use super::*;
use crate::tinh::nha_dat::{gia_ban, gia_truoc_ba, phi_cong_chung, thue_ban, thue_tang, truoc_ba};

const ND10: Vb = Vb {
    id: "congbao-36658",
    ten: "Nghị định 10/2022/NĐ-CP",
};
const ND175: Vb = Vb {
    id: "congbao-45318",
    ten: "Nghị định 175/2025/NĐ-CP",
};
const TT257: Vb = Vb {
    id: "congbao-21566",
    ten: "Thông tư 257/2016/TT-BTC",
};
const BANG: &str = "Giá trị theo bảng giá của tỉnh";
const BANG_GOI_Y: &str =
    "Đất theo bảng giá đất, nhà theo giá tính lệ phí trước bạ, đều do tỉnh ban hành.";

pub(super) fn trang(app: &App, n: &mut Nhap) -> Khung {
    let tang = n.chu("viec") == "tang";
    let kq =
        n.p.keys()
            .any(|k| k != "viec")
            .then(|| {
                if tang {
                    let gia = n.tien_bat_buoc("bang", BANG);
                    let than = match n.chu("than") {
                        "co" => true,
                        "khong" => false,
                        _ => {
                            n.sai("than", "Người cho, người để lại di sản", LOI_CHON);
                            false
                        }
                    };
                    return kq_tang(app, gia, than);
                }
                let gia = n.tien_bat_buoc("gia", "Giá ghi trong hợp đồng");
                let bang = n.tien("bang", BANG).filter(|b| *b > 0);
                kq_ban(app, gia, bang, n.chu("co") != "dat", n.chu("mien"))
            })
            .filter(|_| n.loi.is_empty());
    let mut f = String::new();
    if tang {
        f.push_str(&n.o_tien("bang", BANG, BANG_GOI_Y));
        f.push_str(&n.chon(
            "than",
            "Người cho, người để lại di sản",
            &[
                (
                    "co",
                    "Vợ chồng, cha mẹ và con, cha mẹ và con dâu, con rể, ông bà và cháu, anh chị em ruột",
                ),
                ("khong", "Người khác"),
            ],
            "",
        ));
    } else {
        f.push_str(&n.o_tien("gia", "Giá ghi trong hợp đồng", ""));
        f.push_str(&n.o_tien(
            "bang",
            BANG,
            &format!("{BANG_GOI_Y} Chưa biết thì để trống."),
        ));
        f.push_str(&n.chon(
            "co",
            "Tài sản",
            &[("nha", "Nhà gắn với đất, căn hộ"), ("dat", "Chỉ có đất")],
            "nha",
        ));
        f.push_str(&n.chon(
            "mien",
            "Bên bán có được miễn thuế thu nhập cá nhân không",
            &[
                ("khong", "Không"),
                (
                    "than",
                    "Có, bán cho vợ chồng, cha mẹ, con, con dâu, con rể, ông bà, cháu hoặc anh chị em ruột",
                ),
                (
                    "mot",
                    "Có, bán toàn bộ nhà ở, đất ở duy nhất đã đứng tên từ đủ 183 ngày",
                ),
            ],
            "khong",
        ));
    }
    Khung {
        lede: "Tính thuế thu nhập cá nhân, lệ phí trước bạ và phí công chứng khi cá nhân mua bán, tặng cho hoặc thừa kế nhà đất.",
        tab: day_tab(
            app,
            "nha-dat",
            "Loại giao dịch",
            &[
                ("", "Mua bán", !tang),
                ("?viec=tang", "Tặng cho, thừa kế", tang),
            ],
        ),
        ky: if tang { "?viec=tang" } else { "" },
        form: f,
        kq,
        vi_du: if tang {
            "viec=tang&bang=1.520.000.000&than=khong"
        } else {
            "gia=3.000.000.000&bang=1.800.000.000&co=nha&mien=khong"
        },
        them_vb: None,
        gioi_han: &[
            "Phí thẩm định hồ sơ và lệ phí cấp giấy chứng nhận: mỗi tỉnh quy định một mức.",
            "Thù lao công chứng, phí đo đạc và tiền môi giới.",
            "Tiền sử dụng đất khi chuyển mục đích và tiền còn nợ Nhà nước.",
            "Người bán là doanh nghiệp hoặc cá nhân không cư trú.",
            "Trường hợp khác được miễn lệ phí trước bạ, như nhà đất được bồi thường, tái định cư.",
        ],
    }
}

fn dong_cong_chung(app: &App, b: &mut Bang, gia: i64) -> i64 {
    let phi = phi_cong_chung(gia);
    b.dong(
        "Phí công chứng",
        &dong(phi),
        &format!("Theo bậc, tính trên {} đồng", so(gia)),
        &[cc(app, &TT257, "Khoản 2 Điều 4")],
    );
    phi
}

fn chung(app: &App) -> Vec<String> {
    vec![
        "Tổ chức công chứng còn thu thù lao soạn thảo, sao chụp và chi phí khác nếu anh chị yêu cầu.".into(),
        format!("Thuế thu nhập cá nhân tính theo giá đất của tỉnh có thể phải nhân thêm hệ số điều chỉnh giá đất, nếu tỉnh có quy định.<br>{}", cc(app, &ND253, "Điều 57")),
    ]
}

fn kq_ban(app: &App, gia: i64, bang: Option<i64>, co_nha: bool, mien: &str) -> String {
    let gia_tinh = gia_ban(gia, bang);
    let duoc_mien = matches!(mien, "than" | "mot");
    let thue = if duoc_mien { 0 } else { thue_ban(gia_tinh) };
    let gia_tb = gia_truoc_ba(gia, bang, co_nha);
    let le_phi = truoc_ba(gia_tb);
    let phi = phi_cong_chung(gia_tinh);
    let mut s = dau_kq(
        "Tổng thuế, lệ phí và phí công chứng",
        &dong(thue + le_phi + phi),
        &format!(
            "Bên bán {} đồng, bên mua {} đồng, phí công chứng {} đồng",
            so(thue),
            so(le_phi),
            so(phi)
        ),
    );
    let mut b = Bang::new();
    let theo_gia = |g: i64| {
        if g > gia {
            format!("{} đồng, giá của tỉnh vì cao hơn giá hợp đồng", so(g))
        } else if g < gia {
            format!("{} đồng, giá đất của tỉnh", so(g))
        } else {
            format!("{} đồng, giá hợp đồng", so(g))
        }
    };
    match mien {
        "than" => b.dong(
            "Thuế thu nhập cá nhân của bên bán",
            &dong(0),
            "Miễn khi chuyển nhượng giữa người thân",
            &[
                cc(app, &THUE, "Khoản 1 Điều 4"),
                cc(app, &ND253, "Khoản 1 Điều 18"),
            ],
        ),
        "mot" => b.dong(
            "Thuế thu nhập cá nhân của bên bán",
            &dong(0),
            "Miễn khi bán nhà ở, đất ở duy nhất",
            &[cc(app, &THUE, "Khoản 2 Điều 4"), cc(app, &ND253, "Điều 19")],
        ),
        _ => b.dong(
            "Thuế thu nhập cá nhân của bên bán",
            &dong(thue),
            &format!("2% × {}", theo_gia(gia_tinh)),
            &[
                cc(app, &THUE, "Khoản 1 Điều 14"),
                cc(app, &ND253, "Điều 57"),
            ],
        ),
    }
    let mut cc_tb = vec![
        cc(app, &ND10, "Khoản 1 Điều 8"),
        cc(app, &ND10, "Khoản 1 Điều 7"),
    ];
    if co_nha {
        cc_tb.push(cc(app, &ND175, "Khoản 2 Điều 1"));
    }
    b.dong(
        "Lệ phí trước bạ của bên mua",
        &dong(le_phi),
        &format!("0,5% × {}", theo_gia(gia_tb)),
        &cc_tb,
    );
    dong_cong_chung(app, &mut b, gia_tinh);
    s.push_str(&b.xong());
    let mut l = vec![];
    if bang.is_none() && !co_nha {
        l.push(format!("Chỉ có đất thì lệ phí trước bạ tính theo bảng giá đất của tỉnh. Anh chị chưa nhập giá này nên trang tạm lấy giá hợp đồng.<br>{}", cc(app, &ND10, "Khoản 1 Điều 7")));
    } else if bang.is_none() {
        l.push("Chưa nhập giá của tỉnh nên trang lấy giá hợp đồng. Nếu giá của tỉnh cao hơn thì thuế, lệ phí và phí công chứng đều tăng.".into());
    }
    if mien == "than" {
        l.push(format!("Mua bán giữa người thân vẫn phải nộp lệ phí trước bạ. Chỉ tặng cho và thừa kế mới được miễn.<br>{}", cc(app, &ND10, "Khoản 10 Điều 10")));
    }
    l.push("Hai bên có thể thỏa thuận người trả các khoản này khác với bảng trên.".into());
    l.extend(chung(app));
    s.push_str(&luu_y(&l));
    s
}

fn kq_tang(app: &App, gia: i64, than: bool) -> String {
    let (thue, le_phi) = if than {
        (0, 0)
    } else {
        (thue_tang(gia), truoc_ba(gia))
    };
    let phi = phi_cong_chung(gia);
    let mut s = dau_kq(
        "Tổng thuế, lệ phí và phí công chứng",
        &dong(thue + le_phi + phi),
        &format!(
            "Người nhận nộp {} đồng thuế và lệ phí trước bạ, phí công chứng {} đồng",
            so(thue + le_phi),
            so(phi)
        ),
    );
    let mut b = Bang::new();
    if than {
        b.dong(
            "Thuế thu nhập cá nhân của người nhận",
            &dong(0),
            "Miễn khi tặng cho, thừa kế giữa người thân",
            &[
                cc(app, &THUE, "Khoản 1 Điều 4"),
                cc(app, &ND253, "Khoản 1 Điều 18"),
            ],
        );
        b.dong(
            "Lệ phí trước bạ",
            &dong(0),
            "Miễn khi tặng cho, thừa kế giữa người thân",
            &[cc(app, &ND10, "Khoản 10 Điều 10")],
        );
    } else {
        b.dong(
            "Thuế thu nhập cá nhân của người nhận",
            &dong(thue),
            &if thue > 0 {
                format!("10% × ({} đồng − 20.000.000 đồng)", so(gia))
            } else {
                "Giá trị không quá 20.000.000 đồng thì không phải nộp".into()
            },
            &[
                cc(app, &THUE, "Điều 18"),
                cc(app, &ND253, "Khoản 4 Điều 61"),
            ],
        );
        b.dong(
            "Lệ phí trước bạ",
            &dong(le_phi),
            &format!("0,5% × {} đồng", so(gia)),
            &[
                cc(app, &ND10, "Khoản 1 Điều 8"),
                cc(app, &ND10, "Khoản 1 Điều 7"),
            ],
        );
    }
    dong_cong_chung(app, &mut b, gia);
    s.push_str(&b.xong());
    let mut l = vec![];
    if than {
        l.push("Người nhận vẫn phải nộp hồ sơ khai thuế, lệ phí trước bạ và giấy tờ chứng minh quan hệ để được miễn.".into());
    } else {
        l.push(format!("Nhiều người cùng nhận thì mỗi người tính thuế trên phần của mình và đều được trừ 20.000.000 đồng.<br>{}", cc(app, &THUE, "Khoản 2 Điều 18")));
    }
    l.extend(chung(app));
    s.push_str(&luu_y(&l));
    s
}
