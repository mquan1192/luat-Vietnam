//! Trang `/tinh`: công cụ tính lương hưu, thuế thu nhập cá nhân từ tiền lương, trợ cấp thôi việc; các công
//! cụ khác ở mô-đun con.
//!
//! Biểu mẫu gửi bằng POST để lương, thu nhập không nằm trong địa chỉ trang, nhật ký máy chủ hay bộ
//! đệm trung gian. Máy chủ tính và dựng kết quả nên tắt JavaScript vẫn dùng được. Query chỉ dùng cho
//! số ví dụ và các tab. Phép tính nằm ở `src/tinh.rs`; mỗi dòng kết quả dẫn tới điều luật, các điều đó phải có trong `data/tinh/*.md`.

use std::collections::HashMap;
use std::fmt::Write;

use chrono::{Datelike, NaiveDate};
use unicode_normalization::UnicodeNormalization;

use super::html::{esc, layout, ten_gon, Page, DM_I, ICON_TINH};
use super::{luong_vung, tra_loi, App};
use crate::build::fmt_num;
use crate::tinh::{
    luong_huu, muc_tham_chieu, tro_cap, Dien, DuHuu, Gioi, Huu, HuuRa, HuuVao, LyDo, MucHuu, Thang,
    ThoiRa, ThoiVao, HUU_TU,
};

mod an_phi;
mod chu_thich;
mod ho_kinh_doanh;
mod lam_them;
mod nha_dat;
mod thai_san;
mod that_nghiep;
mod thue;

pub const DUONG: &str = "/tinh";
/// Nhãn của công cụ tính ở ô gợi ý khi gõ.
pub const LOAI: &str = "Công cụ tính";

struct CongCu {
    khoa: &'static str,
    ten: &'static str,
    ta: &'static str,
    /// Thẻ trả lời soạn sẵn cùng chủ đề (`data/tra-loi`); trống khi chưa có thẻ.
    the: &'static str,
}

const CONG_CU: [CongCu; 9] = [
    CongCu {
        khoa: "luong-huu",
        ten: "Tính lương hưu",
        ta: "Tuổi nghỉ hưu, tỷ lệ hưởng, lương hưu mỗi tháng",
        the: "cach-tinh-luong-huu",
    },
    CongCu {
        khoa: "thue-tncn",
        ten: "Tính thuế thu nhập cá nhân",
        ta: "Từ tiền lương, theo tháng hoặc cả năm",
        the: "thue-tncn-tien-luong",
    },
    CongCu {
        khoa: "lam-them",
        ten: "Tính tiền làm thêm giờ",
        ta: "Ngày thường, ngày nghỉ, lễ tết và làm đêm",
        the: "",
    },
    CongCu {
        khoa: "that-nghiep",
        ten: "Tính trợ cấp thất nghiệp",
        ta: "Mức hưởng mỗi tháng và số tháng được nhận",
        the: "tro-cap-that-nghiep",
    },
    CongCu {
        khoa: "thoi-viec",
        ten: "Tính trợ cấp thôi việc, mất việc làm",
        ta: "Theo thời gian làm việc và lương 6 tháng cuối",
        the: "tro-cap-thoi-viec-mat-viec",
    },
    CongCu {
        khoa: "thai-san",
        ten: "Tính tiền thai sản",
        ta: "Thời gian nghỉ và trợ cấp của mẹ, của chồng",
        the: "",
    },
    CongCu {
        khoa: "nha-dat",
        ten: "Tính thuế, phí nhà đất",
        ta: "Khi mua bán, tặng cho, thừa kế",
        the: "",
    },
    CongCu {
        khoa: "ho-kinh-doanh",
        ten: "Tính thuế hộ kinh doanh, cho thuê nhà",
        ta: "Thuế giá trị gia tăng và thuế thu nhập cá nhân cả năm",
        the: "",
    },
    CongCu {
        khoa: "an-phi",
        ten: "Tính án phí",
        ta: "Án phí và tiền tạm ứng khi khởi kiện",
        the: "",
    },
];

/// Đường dẫn các trang, cho sitemap.
pub fn cac_trang() -> Vec<String> {
    std::iter::once(DUONG.to_string())
        .chain(CONG_CU.iter().map(|c| format!("{DUONG}/{}", c.khoa)))
        .collect()
}

/// Dải dẫn tới một công cụ: tên, công cụ cho biết gì, nút mở.
fn dai(app: &App, c: &CongCu) -> String {
    format!(
        r#"<a class="ct-moi" href="{}{DUONG}/{}"><span class="ct-moi-i">{ICON_TINH}</span><span class="ct-moi-t"><b>{}</b><small>{}</small></span><span class="ct-moi-n">Nhập số để tính</span></a>"#,
        app.base, c.khoa, c.ten, c.ta
    )
}

/// Dải mở công cụ tính đặt ở đầu thẻ trả lời cùng chủ đề.
pub fn nut_cho_the(app: &App, the: &str) -> String {
    CONG_CU
        .iter()
        .find(|c| c.the == the)
        .map(|c| dai(app, c))
        .unwrap_or_default()
}

/// Công cụ hợp câu hỏi. `the` = thẻ trả lời đang hiện cho câu đó; thẻ cùng chủ đề đã có nút mở công
/// cụ thì thôi.
fn cho_cau(app: &App, q: &str, the: Option<&str>) -> Option<&'static CongCu> {
    let t = tra_loi::tim(&app.tinh, q, true)?;
    CONG_CU
        .iter()
        .find(|c| c.khoa == t.id && the != Some(c.the))
}

pub fn dan(app: &App, q: &str, the: Option<&str>) -> Option<super::y_dinh::Dich> {
    cho_cau(app, q, the).map(|c| super::y_dinh::Dich {
        ten: c.ten.into(),
        loai: LOAI,
        url: format!("{}{DUONG}/{}", app.base, c.khoa),
    })
}

/// Dải mở công cụ ở đầu trang kết quả tìm; trống khi không hợp hoặc thẻ trả lời đã có dải đó.
pub fn dai_tim(app: &App, q: &str) -> String {
    let the = tra_loi::tim(&app.tra_loi, q, app.tra_loi_nhap).map(|t| t.id.as_str());
    cho_cau(app, q, the)
        .map(|c| dai(app, c))
        .unwrap_or_default()
}

/// Đường dẫn và tên ngắn của mọi công cụ, việc hay dùng đứng trước; dùng ở menu và trang chủ.
pub fn loi_vao() -> impl Iterator<Item = (String, &'static str)> {
    [
        ("thue-tncn", "Thuế thu nhập cá nhân"),
        ("luong-huu", "Lương hưu"),
        ("lam-them", "Tiền làm thêm giờ"),
        ("thai-san", "Tiền thai sản"),
        ("that-nghiep", "Trợ cấp thất nghiệp"),
        ("thoi-viec", "Trợ cấp thôi việc, mất việc"),
        ("nha-dat", "Thuế, phí nhà đất"),
        ("ho-kinh-doanh", "Thuế hộ kinh doanh"),
        ("an-phi", "Án phí"),
    ]
    .into_iter()
    .map(|(khoa, ten)| (format!("{DUONG}/{khoa}"), ten))
}

/// Các ô dẫn tới công cụ, dùng ở `/tinh` và `/tra-bang`.
pub fn cac_o(app: &App) -> String {
    let mut s = String::from(r#"<div class="gt-nhom tb-nhom">"#);
    for c in &CONG_CU {
        let _ = write!(
            s,
            r#"<a href="{}{DUONG}/{}"><span><b>{}</b><small>{}</small></span></a>"#,
            app.base, c.khoa, c.ten, c.ta
        );
    }
    s.push_str("</div>");
    s
}

pub fn chinh(app: &App) -> String {
    let s = format!(
        r#"<h1>Công cụ tính</h1><p class="lede">Nhập số của anh chị, trang tính theo quy định đang áp dụng và ghi điều luật bên cạnh từng bước.</p>{}{MIEN_TRU}"#,
        cac_o(app)
    );
    layout(
        app,
        Page {
            title: "Công cụ tính",
            q: "",
            cur: "tinh",
            hero: None,
            body: s,
            desc: "Tính lương hưu, thuế, tiền làm thêm giờ, trợ cấp thất nghiệp, thôi việc, thai sản, thuế phí nhà đất và án phí, kèm điều luật của từng bước.".into(),
            canon: Some(DUONG.into()),
        },
    )
}

const MIEN_TRU: &str = r#"<p class="soan-ft">Kết quả để tham khảo. Số chính thức do cơ quan có thẩm quyền hoặc người sử dụng lao động xác định theo hồ sơ.</p>"#;

// ---------- Đọc số nhập ----------

const LOI_TRONG: &str = "Chưa nhập ô này.";
const LOI_TIEN: &str = "Không đọc được số tiền. Ghi như 15.000.000 hoặc 15,5 triệu.";
const LOI_TIEN_NHO: &str = "Số tiền quá nhỏ. Ghi đủ số đồng, như 15.000.000, hoặc ghi 15 triệu.";
const LOI_TIEN_LON: &str = "Số tiền quá lớn, tối đa 100 tỷ đồng.";
const LOI_SO: &str = "Chỉ nhập số nguyên.";
const LOI_GIO: &str = "Chỉ nhập số giờ, như 8 hoặc 2,5.";
const LOI_THANG: &str = "Số tháng từ 0 đến 11.";
const LOI_CHON: &str = "Chưa chọn mục này.";

const TRAN: i64 = 100_000_000_000;

/// "15.000.000", "15 000 000", "15,5 triệu", "15tr5", "1 tỷ 200 triệu", "1.234.567,89" thành số đồng.
/// `doc` trong app.js đọc cùng một cách.
fn doc_tien(s: &str) -> Result<i64, &'static str> {
    let s: String = s.nfc().collect::<String>().to_lowercase();
    let s = s.replace(['\u{a0}', '\u{202f}'], " ");
    let s = s.trim();
    let s = ["đồng", "vnd", "vnđ", "đ", "₫"]
        .iter()
        .find_map(|d| s.strip_suffix(d))
        .unwrap_or(s)
        .trim();
    let n = if s.chars().any(char::is_alphabetic) {
        doc_don_vi(s)?
    } else {
        doc_dong(s)?
    };
    match n {
        0 => Ok(0),
        n if n < 10_000 => Err(LOI_TIEN_NHO),
        n if n > TRAN => Err(LOI_TIEN_LON),
        n => Ok(n),
    }
}

fn la_so(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())
}

/// Số viết đủ từng đồng. Dấu chấm, dấu phẩy, dấu cách chỉ nhận khi ngăn đúng hàng nghìn; một hoặc hai
/// chữ số lẻ ở cuối ("1.234.567,89") thì làm tròn. "15.5" không rõ nghĩa nên báo lỗi.
fn doc_dong(s: &str) -> Result<i64, &'static str> {
    if let Some(i) = s.rfind(['.', ',']) {
        let (nguyen, le) = (&s[..i], &s[i + 1..]);
        if la_so(le) && le.len() <= 2 && !nguyen.contains(&s[i..=i]) {
            return match doc_dong(nguyen)? {
                n if n < 10_000 => Err(LOI_TIEN),
                n => Ok(n + i64::from(le.as_bytes()[0] >= b'5')),
            };
        }
    }
    let v: Vec<&str> = s.split(['.', ',', ' ']).collect();
    let dung = v.iter().all(|x| la_so(x))
        && (v.len() == 1 || v[0].len() <= 3)
        && v[1..].iter().all(|x| x.len() == 3);
    if !dung {
        return Err(LOI_TIEN);
    }
    let so = v.concat();
    if so.len() > 15 {
        return Err(LOI_TIEN_LON);
    }
    so.parse().map_err(|_| LOI_TIEN)
}

/// Số đi với "tỷ", "triệu", "nghìn", ghép được từ lớn tới nhỏ: "1 tỷ 200 triệu", "15tr5".
fn doc_don_vi(s: &str) -> Result<i64, &'static str> {
    let (mut con, mut tong, mut truoc) = (s, 0, i64::MAX);
    while !con.is_empty() {
        let het = |f: &dyn Fn(char) -> bool, s: &str| s.find(|c| !f(c)).unwrap_or(s.len());
        let i = het(&|c| c.is_ascii_digit() || matches!(c, '.' | ',' | ' '), con);
        let (so, sau) = (con[..i].trim(), &con[i..]);
        let j = het(&char::is_alphabetic, sau);
        let don_vi = &sau[..j];
        con = sau[j..].trim_start();
        let nhan = match don_vi {
            "tỷ" | "tỉ" => 1_000_000_000,
            "triệu" | "trieu" | "million" | "tr" => 1_000_000,
            "nghìn" | "nghin" | "ngàn" | "ngan" | "k" => 1_000,
            // Phần đuôi không ghi đơn vị: "15tr5" là 15 triệu 500 nghìn.
            "" if con.is_empty() && truoc < i64::MAX => {
                let duoi = if la_so(so) && so.len() <= 3 {
                    format!("{so:0<3}").parse::<i64>().map_err(|_| LOI_TIEN)? * (truoc / 1000)
                } else {
                    doc_dong(so)?
                };
                return if duoi < truoc {
                    Ok(tong + duoi)
                } else {
                    Err(LOI_TIEN)
                };
            }
            _ => return Err(LOI_TIEN),
        };
        let n = so_le(so, nhan)?;
        if nhan >= truoc || (truoc < i64::MAX && n >= truoc) {
            return Err(LOI_TIEN);
        }
        tong += n;
        truoc = nhan;
    }
    Ok(tong)
}

/// Số đứng trước đơn vị, nhân ra đồng. "1.500": dấu chấm trước đúng ba số vẫn là ngăn hàng nghìn, còn
/// lại là phần lẻ; dấu phẩy luôn là phần lẻ.
fn so_le(so: &str, nhan: i64) -> Result<i64, &'static str> {
    let (nguyen, le) = so.split_once(',').unwrap_or((so, ""));
    let v: Vec<&str> = nguyen.split('.').collect();
    let nghin = v.len() > 1 && (1..=3).contains(&v[0].len()) && v[1..].iter().all(|x| x.len() == 3);
    let (a, b) = match (nghin, nguyen.split_once('.')) {
        (true, _) => (v.concat(), le),
        (false, Some((a, b))) if le.is_empty() => (a.to_string(), b),
        _ => (nguyen.to_string(), le),
    };
    if !la_so(&a) || a.len() > 6 || b.len() > 6 || !(b.is_empty() || la_so(b)) {
        return Err(LOI_TIEN);
    }
    let so = |x: &str| x.parse::<i64>().map_err(|_| LOI_TIEN);
    Ok(so(&a)? * nhan + so(&format!("{b:0<6}"))? * nhan / 1_000_000)
}

/// Ô nhận số lẻ: bàn phím điện thoại có dấu phẩy, app.js đổi dấu chấm thành dấu phẩy ngay khi gõ.
const LE: &str = r#" inputmode="decimal" data-le"#;

/// Số đã nhập và lỗi của từng ô.
struct Nhap<'a> {
    p: &'a HashMap<String, String>,
    /// Khóa của công cụ, để lấy chú thích từng ô ở `chu_thich`.
    khoa: &'static str,
    /// (mã ô, tên ô, lỗi), theo thứ tự ô trong biểu mẫu.
    loi: Vec<(&'static str, &'static str, String)>,
}

impl<'a> Nhap<'a> {
    fn new(p: &'a HashMap<String, String>, khoa: &'static str) -> Self {
        Self {
            p,
            khoa,
            loi: vec![],
        }
    }

    fn chu(&self, k: &str) -> &'a str {
        self.p.get(k).map_or("", |s| s.trim())
    }

    fn sai(&mut self, k: &'static str, ten: &'static str, loi: impl Into<String>) {
        if !self.loi.iter().any(|l| l.0 == k) {
            self.loi.push((k, ten, loi.into()));
        }
    }

    /// Số tiền; ô trống là `None`.
    fn tien(&mut self, k: &'static str, ten: &'static str) -> Option<i64> {
        let s = self.chu(k);
        if s.is_empty() {
            return None;
        }
        doc_tien(s).map_err(|e| self.sai(k, ten, e)).ok()
    }

    /// Số tiền phải có và lớn hơn 0.
    fn tien_bat_buoc(&mut self, k: &'static str, ten: &'static str) -> i64 {
        match self.tien(k, ten) {
            Some(0) | None => {
                self.sai(k, ten, LOI_TRONG);
                0
            }
            Some(n) => n,
        }
    }

    /// Số nguyên từ 0 tới `tran`; ô trống là `None`.
    fn so(&mut self, k: &'static str, ten: &'static str, tran: i32) -> Option<i32> {
        let s = self.chu(k);
        if s.is_empty() {
            return None;
        }
        match s.parse::<i32>() {
            Ok(n) if (0..=tran).contains(&n) && !s.starts_with('+') => Some(n),
            Ok(n) if n > tran => {
                self.sai(k, ten, format!("Số lớn nhất nhận được là {tran}."));
                None
            }
            _ => {
                self.sai(k, ten, LOI_SO);
                None
            }
        }
    }

    /// Hai ô "năm" và "tháng" cạnh nhau, trả tổng số tháng; `None` khi cả hai trống.
    fn nam_thang(&mut self, kn: &'static str, kt: &'static str, ten: &'static str) -> Option<i32> {
        let n = self.so(kn, ten, 60);
        let t = self.so(kt, ten, 99);
        if t.is_some_and(|t| t > 11) {
            self.sai(kt, ten, LOI_THANG);
        }
        match (n, t) {
            (None, None) => None,
            (n, t) => Some(n.unwrap_or(0) * 12 + t.unwrap_or(0)),
        }
    }

    /// Số giờ có tối đa hai chữ số lẻ ("2,5"), trả phần trăm giờ; ô trống là 0.
    fn gio(&mut self, k: &'static str, ten: &'static str, tran: i64) -> i64 {
        let s = self.chu(k);
        let (a, b) = s.split_once([',', '.']).unwrap_or((s, ""));
        let la_so = |x: &str| x.bytes().all(|c| c.is_ascii_digit());
        if s.is_empty() {
            return 0;
        }
        if a.is_empty() || a.len() > 4 || b.len() > 2 || !la_so(a) || !la_so(b) {
            self.sai(k, ten, LOI_GIO);
            return 0;
        }
        let n = format!("{a}{b:0<2}").parse::<i64>().unwrap_or(0);
        if n > tran * 100 {
            self.sai(k, ten, format!("Số lớn nhất nhận được là {tran}."));
            return 0;
        }
        n
    }

    /// Ô tháng và ô năm; cả hai trống là `None`. Chỉ nhận tháng từ `dau` tới `cuoi`.
    fn thang_nam(
        &mut self,
        (kt, kn): (&'static str, &'static str),
        ten: &'static str,
        dau: Thang,
        cuoi: Thang,
    ) -> Option<Thang> {
        let t = self.so(kt, ten, 12).filter(|t| *t > 0);
        let n = self.so(kn, ten, 9999);
        match (t, n) {
            (None, None) => None,
            (None, Some(_)) => {
                self.sai(kt, ten, LOI_CHON);
                None
            }
            (Some(_), None) => {
                self.sai(kn, ten, LOI_TRONG);
                None
            }
            (Some(t), Some(n)) => {
                let ra = Thang::new(n, t).filter(|x| (dau..=cuoi).contains(x));
                if ra.is_none() {
                    self.sai(
                        kn,
                        ten,
                        format!("Chỉ nhận từ tháng {dau} đến tháng {cuoi}."),
                    );
                }
                ra
            }
        }
    }

    /// Ô đánh dấu đang bật.
    fn co(&self, k: &str) -> bool {
        self.chu(k) == "1"
    }

    fn loi_cua(&self, k: &str) -> Option<&str> {
        self.loi.iter().find(|l| l.0 == k).map(|l| l.2.as_str())
    }

    /// Chữ i ở góc ô: rê chuột, chạm hoặc đưa tiêu điểm vào thì hiện cách điền và ví dụ.
    fn chu_i(&self, k: &str) -> String {
        let Some((dien, vi_du)) = chu_thich::cua(self.khoa, k) else {
            return String::new();
        };
        format!(
            r#"<div class="ct-i"><button type="button" aria-label="Cách điền ô này" aria-expanded="false" aria-controls="{k}-i">{DM_I}</button><div class="ct-in" id="{k}-i"><p>{dien}</p><p class="ct-iv"><b>Ví dụ</b><span>{vi_du}</span></p></div></div>"#
        )
    }

    /// Thuộc tính `aria-*` và đoạn lời dẫn, lời báo lỗi của một ô.
    fn mo_ta(&self, k: &str, goi_y: &str) -> (String, String) {
        let (mut ids, mut sau) = (vec![], String::new());
        if !goi_y.is_empty() {
            ids.push(format!("{k}-g"));
            let _ = write!(sau, r#"<p class="ct-g" id="{k}-g">{goi_y}</p>"#);
        }
        let loi = self.loi_cua(k);
        if let Some(l) = loi {
            ids.push(format!("{k}-l"));
            let _ = write!(sau, r#"<p class="ct-loi" id="{k}-l">{}</p>"#, esc(l));
        }
        let mut tt = String::new();
        if !ids.is_empty() {
            let _ = write!(tt, r#" aria-describedby="{}""#, ids.join(" "));
        }
        if loi.is_some() {
            tt.push_str(r#" aria-invalid="true""#);
        }
        (tt, sau)
    }

    fn o_tien(&self, k: &str, nhan: &str, goi_y: &str) -> String {
        let (tt, sau) = self.mo_ta(k, goi_y);
        // Đọc được thì viết lại kiểu Việt Nam: "15,5 triệu" thành "15.500.000".
        let go = self.chu(k);
        let hien = match doc_tien(go) {
            Ok(n) if !go.is_empty() => so(n),
            _ => esc(go).to_string(),
        };
        format!(
            r#"<div class="ct-o"><label for="{k}">{nhan}</label><span class="ct-dv ct-tien"><input id="{k}" name="{k}" value="{hien}" data-tien inputmode="numeric" autocomplete="off" maxlength="24"{tt}><span>đồng</span></span>{}{sau}</div>"#,
            self.chu_i(k)
        )
    }

    fn o_so(&self, k: &str, nhan: &str, don_vi: &str, goi_y: &str) -> String {
        // Đếm người thì có nút bớt, thêm (app.js).
        let them = if matches!(don_vi, "người" | "con") {
            r#" inputmode="numeric" data-dem"#
        } else {
            r#" inputmode="numeric""#
        };
        self.o_ngan(k, nhan, don_vi, goi_y, them)
    }

    /// Số giờ, có phần lẻ sau dấu phẩy.
    fn o_gio(&self, k: &str, nhan: &str, goi_y: &str) -> String {
        self.o_ngan(k, nhan, "giờ", goi_y, LE)
    }

    fn o_ngan(&self, k: &str, nhan: &str, don_vi: &str, goi_y: &str, them: &str) -> String {
        let (tt, sau) = self.mo_ta(k, goi_y);
        let go = if them == LE {
            self.le(k)
        } else {
            self.chu(k).to_string()
        };
        format!(
            r#"<div class="ct-o"><label for="{k}">{nhan}</label><span class="ct-dv ngan"><input id="{k}" name="{k}" value="{}"{them} autocomplete="off" maxlength="6"{tt}><span>{don_vi}</span></span>{}{sau}</div>"#,
            esc(&go),
            self.chu_i(k)
        )
    }

    /// Số lẻ viết lại bằng dấu phẩy: "2.5" thành "2,5".
    fn le(&self, k: &str) -> String {
        self.chu(k).replace('.', ",")
    }

    fn o_nam_thang(&self, kn: &str, kt: &str, nhan: &str, goi_y: &str) -> String {
        let (tn, sau_n) = self.mo_ta(kn, goi_y);
        let (tt, sau_t) = self.mo_ta(kt, "");
        let o = |k: &str, dv: &str, tt: &str| {
            format!(
                r#"<label class="ct-dv ngan"><input id="{k}" name="{k}" value="{}" inputmode="numeric" autocomplete="off" maxlength="6"{tt}><span>{dv}</span></label>"#,
                esc(self.chu(k))
            )
        };
        format!(
            r#"<fieldset class="ct-o"><legend>{nhan}</legend><div class="ct-hai">{}{}</div>{}{sau_n}{sau_t}</fieldset>"#,
            o(kn, "năm", &tn),
            o(kt, "tháng", &tt),
            self.chu_i(kn)
        )
    }

    /// Tháng (chọn) và năm (gõ).
    fn o_thang_nam(&self, kt: &str, kn: &str, nhan: &str, goi_y: &str) -> String {
        let (tt, sau_t) = self.mo_ta(kt, goi_y);
        let (tn, sau_n) = self.mo_ta(kn, "");
        let mut s = format!(
            r#"<fieldset class="ct-o"><legend>{nhan}</legend><div class="ct-hai"><label class="ct-dv ngan truoc"><span>Tháng</span><select id="{kt}" name="{kt}"{tt}><option value="">--</option>"#
        );
        for i in 1..=12 {
            let chon = if self.chu(kt).parse() == Ok(i) {
                " selected"
            } else {
                ""
            };
            let _ = write!(s, r#"<option value="{i}"{chon}>{i}</option>"#);
        }
        let _ = write!(
            s,
            r#"</select></label><label class="ct-dv ngan truoc"><span>Năm</span><input id="{kn}" name="{kn}" value="{}" inputmode="numeric" autocomplete="off" maxlength="4"{tn}></label></div>{}{sau_t}{sau_n}</fieldset>"#,
            esc(self.chu(kn)),
            self.chu_i(kt)
        );
        s
    }

    /// Hai ô số giờ ban ngày, ban đêm.
    fn o_ngay_dem(&self, kn: &str, kd: &str, nhan: &str, goi_y: &str) -> String {
        let (tn, sau_n) = self.mo_ta(kn, goi_y);
        let (td, sau_d) = self.mo_ta(kd, "");
        let o = |k: &str, truoc: &str, tt: &str| {
            format!(
                r#"<label class="ct-dv ngan"><span>{truoc}</span><input id="{k}" name="{k}" value="{}"{LE} autocomplete="off" maxlength="6"{tt}><span>giờ</span></label>"#,
                esc(&self.le(k))
            )
        };
        format!(
            r#"<fieldset class="ct-o"><legend>{nhan}</legend><div class="ct-hai">{}{}</div>{}{sau_n}{sau_d}</fieldset>"#,
            o(kn, "Ban ngày", &tn),
            o(kd, "Ban đêm", &td),
            self.chu_i(kn)
        )
    }

    fn o_danh_dau(&self, k: &str, nhan: &str) -> String {
        format!(
            r#"<div class="ct-o ct-ch"><label><input type="checkbox" name="{k}" value="1"{}><span>{nhan}</span></label>{}</div>"#,
            if self.co(k) { " checked" } else { "" },
            self.chu_i(k)
        )
    }

    /// Nhóm nút chọn một; `mac_dinh` là giá trị được chọn khi chưa nhập.
    fn chon(&self, k: &str, nhan: &str, ds: &[(&str, &str)], mac_dinh: &str) -> String {
        let nay = match self.chu(k) {
            "" => mac_dinh,
            x => x,
        };
        let (_, sau) = self.mo_ta(k, "");
        // Nhãn ngắn thì xếp ngang cho gọn.
        let ngang = if ds.iter().all(|d| d.1.chars().count() < 10) {
            " ngang"
        } else {
            ""
        };
        let mut s = format!(
            r#"<fieldset class="ct-o" id="{k}"><legend>{nhan}</legend><div class="ct-ch{ngang}">"#
        );
        for (v, ten) in ds {
            let _ = write!(
                s,
                r#"<label><input type="radio" name="{k}" value="{v}"{}><span>{ten}</span></label>"#,
                if *v == nay { " checked" } else { "" }
            );
        }
        let _ = write!(s, "</div>{}{sau}</fieldset>", self.chu_i(k));
        s
    }
}

// ---------- Viết số ----------

fn so(n: i64) -> String {
    let s = fmt_num(usize::try_from(n.unsigned_abs()).unwrap_or(usize::MAX));
    if n < 0 {
        format!("−{s}")
    } else {
        s
    }
}

fn dong(n: i64) -> String {
    format!("{} đồng", so(n))
}

/// Phần nghìn thành "45,5%".
fn pt(n: i64) -> String {
    match n % 10 {
        0 => format!("{}%", n / 10),
        l => format!("{},{l}%", n / 10),
    }
}

/// Phần trăm giờ thành "2,5".
fn gio(n: i64) -> String {
    match n % 100 {
        0 => so(n / 100),
        l if l % 10 == 0 => format!("{},{}", so(n / 100), l / 10),
        l => format!("{},{l:02}", so(n / 100)),
    }
}

/// Số nửa năm thành "25,5".
fn nua(n: i32) -> String {
    format!("{}{}", n / 2, if n % 2 == 1 { ",5" } else { "" })
}

fn nam_thang(t: i32) -> String {
    match (t / 12, t % 12) {
        (0, t) => format!("{t} tháng"),
        (n, 0) => format!("{n} năm"),
        (n, t) => format!("{n} năm {t} tháng"),
    }
}

fn tuoi(t: i32) -> String {
    match (t / 12, t % 12) {
        (n, 0) => format!("{n} tuổi"),
        (n, t) => format!("{n} tuổi {t} tháng"),
    }
}

// ---------- Căn cứ, bảng kết quả ----------

struct Vb {
    id: &'static str,
    ten: &'static str,
}

const BHXH: Vb = Vb {
    id: "congbao-42576",
    ten: "Luật Bảo hiểm xã hội 2024",
};
const ND158: Vb = Vb {
    id: "congbao-45240",
    ten: "Nghị định 158/2025/NĐ-CP",
};
const ND135: Vb = Vb {
    id: "congbao-32525",
    ten: "Nghị định 135/2020/NĐ-CP",
};
const LUONG_CO_SO: Vb = Vb {
    id: "congbao-469550",
    ten: "Nghị định 161/2026/NĐ-CP",
};
const THUE: Vb = Vb {
    id: "congbao-468671",
    ten: "Luật Thuế thu nhập cá nhân 2025",
};
const ND253: Vb = Vb {
    id: "congbao-469959",
    ten: "Nghị định 253/2026/NĐ-CP",
};
const ND188: Vb = Vb {
    id: "congbao-45593",
    ten: "Nghị định 188/2025/NĐ-CP",
};
const ND374: Vb = Vb {
    id: "congbao-468724",
    ten: "Nghị định 374/2025/NĐ-CP",
};
const VIEC_LAM: Vb = Vb {
    id: "congbao-45562",
    ten: "Luật Việc làm 2025",
};
const LAO_DONG: Vb = Vb {
    id: "congbao-30232",
    ten: "Bộ luật Lao động 2019",
};
const ND145: Vb = Vb {
    id: "congbao-32732",
    ten: "Nghị định 145/2020/NĐ-CP",
};

/// "Khoản 1 Điều 66" của `vb` thành liên kết tới đúng khoản; kho không có văn bản thì chỉ là chữ.
fn cc(app: &App, vb: &Vb, dieu: &str) -> String {
    if !app.by_id.contains_key(vb.id) {
        return format!("{dieu} {}", vb.ten);
    }
    let (truoc, so_dieu) = dieu.rsplit_once("iều ").unwrap_or(("", dieu));
    let khoan = truoc
        .rsplit_once("hoản ")
        .and_then(|x| x.1.split_whitespace().next())
        .map(|k| format!("-k{k}"))
        .unwrap_or_default();
    format!(
        r#"<a href="{}/van-ban/{}#dieu-{so_dieu}{khoan}">{dieu} {}</a>"#,
        app.base, vb.id, vb.ten
    )
}

/// Bảng ba cột: bước, kết quả (kèm lời giải), căn cứ.
struct Bang(String);

impl Bang {
    fn new() -> Self {
        Self(
            r#"<table class="soan-b ct-b"><thead><tr><th>Bước tính</th><th>Kết quả</th><th>Căn cứ</th></tr></thead><tbody>"#
                .into(),
        )
    }

    fn dong(&mut self, ten: &str, kq: &str, giai: &str, can_cu: &[String]) {
        let _ = write!(
            self.0,
            r#"<tr><td>{ten}</td><td data-c="Kết quả"><span><b class="num">{kq}</b>{}</span></td><td data-c="Căn cứ"><span>{}</span></td></tr>"#,
            if giai.is_empty() {
                String::new()
            } else {
                format!("<br><small>{giai}</small>")
            },
            can_cu.join("<br>")
        );
    }

    fn xong(self) -> String {
        self.0 + "</tbody></table>"
    }
}

fn dau_kq(nhan: &str, so_lon: &str, duoi: &str) -> String {
    format!(
        r#"<h2 id="kq-h">{nhan}</h2><p class="ct-so num">{so_lon}</p><p class="ct-duoi">{duoi}</p>"#
    )
}

/// Kết luận bằng lời: chưa đủ điều kiện, không có trợ cấp.
fn khong(nhan: &str, loi: &str) -> String {
    format!(r#"<h2 id="kq-h">{nhan}</h2><p class="ct-duoi">{loi}</p>"#)
}

fn luu_y(ds: &[String]) -> String {
    if ds.is_empty() {
        return String::new();
    }
    let mut s = String::from(r#"<ul class="ct-luu">"#);
    for l in ds {
        let _ = write!(s, "<li>{l}</li>");
    }
    s.push_str("</ul>");
    s
}

/// Căn cứ của kết luận bằng lời, khi không có bảng từng bước.
fn can_cu(ds: &[String]) -> String {
    format!(r#"<p class="soan-ft">Căn cứ:<br>{}</p>"#, ds.join("<br>"))
}

/// Dãy nút đổi biểu mẫu trong cùng công cụ: (query, chữ, đang mở).
fn day_tab(app: &App, khoa: &str, nhan: &str, ds: &[(&str, &str, bool)]) -> String {
    let mut s = format!(r#"<nav class="gt-loc ct-tab" aria-label="{nhan}">"#);
    for (q, ten, mo) in ds {
        let _ = write!(
            s,
            r#"<a class="pill" href="{}{DUONG}/{khoa}{q}"{}>{ten}</a>"#,
            app.base,
            if *mo { r#" aria-current="page""# } else { "" }
        );
    }
    s.push_str("</nav>");
    s
}

/// Một trang công cụ đã dựng xong phần riêng.
struct Khung {
    lede: &'static str,
    /// Dãy nút trên biểu mẫu (tháng, năm).
    tab: String,
    /// Query giữ lại khi gửi biểu mẫu (kỳ tính thuế).
    ky: &'static str,
    form: String,
    /// Kết quả; `None` khi chưa nhập.
    kq: Option<String>,
    vi_du: &'static str,
    gioi_han: &'static [&'static str],
    /// Mã nghị định lương tối thiểu đã dùng: trang tự chọn theo ngày nên không ghi trong `can_cu`.
    them_vb: Option<String>,
}

/// "10/12/2025"; trống khi kho không ghi ngày.
fn ngay_o(n: Option<NaiveDate>) -> String {
    n.map(|d| d.format("%d/%m/%Y").to_string())
        .unwrap_or_default()
}

/// Bảng văn bản làm căn cứ: điều đã dùng, ngày ban hành, ngày có hiệu lực, văn bản sửa đổi.
fn bang_van_ban(app: &App, t: &tra_loi::The, them: Option<&str>) -> String {
    let muc = |id: &str| app.by_id.get(id).map(|&i| &app.catalog[i]);
    let mut s = format!(
        r#"<section class="ct-vb"><h2 class="sec" id="can-cu">Căn cứ pháp luật</h2><p class="ct-duoi">Đối chiếu công thức với các văn bản dưới đây lần gần nhất: <b class="num">{}</b></p><div class="tblw"><table class="soan-b"><thead><tr><th>Văn bản</th><th>Điều đã dùng</th><th>Ban hành</th><th>Có hiệu lực</th><th>Đã được sửa đổi bởi</th></tr></thead><tbody>"#,
        esc(&t.kiem_ngay)
    );
    let hang = t
        .can_cu
        .iter()
        .map(|c| (c.id.as_str(), c.dieu.as_slice()))
        .chain(them.map(|id| (id, &[][..])));
    for (id, dieu) in hang {
        let Some(v) = muc(id) else { continue };
        let b = &app.base;
        let _ = write!(
            s,
            r##"<tr><td><a href="{b}/van-ban/{id}">{} {}</a><br><small data-ten lang="vi">{}</small></td><td data-c="Điều đã dùng"><span>"##,
            esc(&v.loai),
            esc(&v.so_ky_hieu),
            esc(&ten_gon(v))
        );
        for (i, d) in dieu.iter().enumerate() {
            let _ = write!(
                s,
                r##"{}<a class="num" href="{b}/van-ban/{id}#dieu-{d}">{d}</a>"##,
                if i > 0 { ", " } else { "" }
            );
        }
        let _ = write!(
            s,
            r#"</span></td><td class="num" data-c="Ban hành"><span>{}</span></td><td class="num" data-c="Có hiệu lực"><span>{}</span></td><td data-c="Đã được sửa đổi bởi"><span>"#,
            ngay_o(v.ngay_ban_hanh),
            ngay_o(v.ngay_hieu_luc)
        );
        let sua: Vec<String> = t
            .tac_dong
            .iter()
            .filter(|x| x.0 == id)
            .map(|x| match x.2.as_deref().and_then(|m| Some((m, muc(m)?))) {
                Some((m, v)) => format!(
                    r#"<a href="{b}/van-ban/{m}">{} {}</a><br><small>Có hiệu lực từ {}</small>"#,
                    esc(&v.loai),
                    esc(&v.so_ky_hieu),
                    ngay_o(v.ngay_hieu_luc)
                ),
                None => esc(&x.1).to_string(),
            })
            .collect();
        if sua.is_empty() {
            s.push_str("Chưa có");
        } else {
            s.push_str(&sua.join("<br>"));
        }
        s.push_str("</span></td></tr>");
    }
    s.push_str("</tbody></table></div>");
    if let Some(d) = app.as_of {
        let _ = write!(
            s,
            r#"<p class="soan-ft">Kho văn bản tổng hợp đến ngày {}. Khi một điều trong bảng thay đổi, trang hiện cảnh báo cho tới khi công thức được soát lại.</p>"#,
            ngay_o(Some((d + chrono::TimeDelta::hours(7)).date_naive()))
        );
    }
    s.push_str("</section>");
    s
}

/// Trang của công cụ `khoa`; `None` khi không có công cụ đó.
pub fn trang(app: &App, khoa: &str, p: &HashMap<String, String>, nay: NaiveDate) -> Option<String> {
    let c = CONG_CU.iter().find(|c| c.khoa == khoa)?;
    let mut n = Nhap::new(p, c.khoa);
    let k = match khoa {
        "luong-huu" => trang_huu(app, &mut n, nay),
        "thue-tncn" => thue::trang(app, &mut n, nay),
        "lam-them" => lam_them::trang(app, &mut n),
        "that-nghiep" => that_nghiep::trang(app, &mut n, nay),
        "thai-san" => thai_san::trang(app, &mut n, nay),
        "nha-dat" => nha_dat::trang(app, &mut n),
        "ho-kinh-doanh" => ho_kinh_doanh::trang(app, &mut n, nay),
        "an-phi" => an_phi::trang(app, &mut n),
        _ => trang_thoi(app, &mut n),
    };
    let b = &app.base;
    let mut s = format!(
        r#"<p class="bb-ve"><a href="{b}{DUONG}">Công cụ tính</a> › {}</p><h1>{}</h1><p class="lede">{}</p>"#,
        c.ten, c.ten, k.lede
    );
    let goc = app.tinh.iter().find(|t| t.id == khoa);
    let can_soat = goc.map(|t| t.ly_do_an(nay)).unwrap_or_default();
    if !can_soat.is_empty() {
        let _ = write!(
            s,
            r#"<div class="warn het"><div><p><b>Quy định dùng để tính có thể đã đổi.</b> Hãy mở điều luật ở cột Căn cứ để đối chiếu trước khi dùng kết quả.</p><p lang="vi">{}</p></div></div>"#,
            esc(&can_soat.join("; "))
        );
    }
    let _ = write!(
        s,
        r##"{}<div class="ct"><form class="ct-f" action="{b}{DUONG}/{khoa}{}#kq" method="post" aria-label="{}">{}<button class="pbtn">Tính</button></form><section class="ct-k" id="kq" tabindex="-1" aria-labelledby="kq-h">"##,
        k.tab, k.ky, c.ten, k.form
    );
    if !n.loi.is_empty() {
        s.push_str(r#"<div role="alert"><h2 id="kq-h">Chưa tính được</h2><p class="ct-duoi">Sửa các ô sau rồi bấm lại nút Tính:</p><ul class="ct-luu">"#);
        for (k, ten, loi) in &n.loi {
            let _ = write!(s, r##"<li><a href="#{k}">{ten}</a><br>{}</li>"##, esc(loi));
        }
        s.push_str("</ul></div>");
    } else if let Some(kq) = &k.kq {
        s.push_str(kq);
        s.push_str(
            r#"<p class="soan-ft">Số anh chị nhập chỉ dùng để tính, trang không lưu lại.</p>"#,
        );
    } else {
        let _ = write!(
            s,
            r#"<h2 id="kq-h">Kết quả</h2><p class="ct-duoi">Điền các ô rồi bấm Tính. Kết quả hiện ở đây, mỗi bước kèm điều luật.</p><p><a class="pill" href="{b}{DUONG}/{khoa}?{}#kq">Xem thử với số ví dụ</a></p>"#,
            k.vi_du.replace('&', "&amp;")
        );
    }
    s.push_str("</section></div>");
    if let Some(t) = goc {
        s.push_str(&bang_van_ban(app, t, k.them_vb.as_deref()));
    }
    s.push_str(r#"<h2 class="sec">Công cụ này chưa tính</h2><ul class="ct-luu">"#);
    for g in k.gioi_han {
        let _ = write!(s, "<li>{g}</li>");
    }
    s.push_str("</ul>");
    s.push_str(MIEN_TRU);
    let mut chan = vec![];
    if app
        .tra_loi
        .iter()
        .any(|t| t.id == c.the && t.duyet && t.ly_do_an(nay).is_empty())
    {
        chan.push(format!(
            r#"<a href="{b}/tra-loi#{}">Đọc công thức và ví dụ</a>"#,
            c.the
        ));
    }
    for x in chan {
        let _ = write!(s, r#"<p class="soan-ft">{x}</p>"#);
    }
    Some(layout(
        app,
        Page {
            title: c.ten,
            q: "",
            cur: "tinh",
            hero: None,
            body: s,
            desc: format!("{}. {}.", c.ten, c.ta),
            // Trang đã có số nhập thì không đưa vào máy tìm kiếm.
            canon: p.is_empty().then(|| format!("{DUONG}/{khoa}")),
        },
    ))
}

// ---------- Lương hưu ----------

const DIEN: [(&str, &str, Dien); 5] = [
    ("thuong", "Bình thường", Dien::ThuongLe),
    (
        "nang-nhoc",
        "Từ đủ 15 năm làm việc nặng nhọc, độc hại, nguy hiểm hoặc ở vùng đặc biệt khó khăn",
        Dien::NangNhoc,
    ),
    (
        "ham-lo",
        "Từ đủ 15 năm khai thác than trong hầm lò",
        Dien::HamLo,
    ),
    (
        "suy-giam-61",
        "Suy giảm khả năng lao động từ 61% đến dưới 81%",
        Dien::SuyGiam61,
    ),
    (
        "suy-giam-81",
        "Suy giảm khả năng lao động từ 81% trở lên",
        Dien::SuyGiam81,
    ),
];

fn doc_huu(n: &mut Nhap, nay: NaiveDate) -> HuuVao {
    const SINH: &str = "Tháng, năm sinh";
    const NGHI: &str = "Tháng dự định nghỉ hưu";
    const DONG: &str = "Thời gian đóng bảo hiểm xã hội";
    let gioi = match n.chu("gioi") {
        "nam" => Gioi::Nam,
        "nu" => Gioi::Nu,
        _ => {
            n.sai("gioi", "Giới tính", LOI_CHON);
            Gioi::Nam
        }
    };
    let ts = n.so("ts", SINH, 12);
    let ns = n.so("ns", SINH, 9999);
    if ts.is_none_or(|t| t == 0) {
        n.sai("ts", SINH, LOI_CHON);
    }
    if ns.is_none() {
        n.sai("ns", SINH, LOI_TRONG);
    }
    let (dau, cuoi) = (1940, nay.year() - 15);
    if ns.is_some_and(|y| !(dau..=cuoi).contains(&y)) {
        n.sai("ns", SINH, format!("Năm sinh từ {dau} đến {cuoi}."));
    }
    let sinh = ns
        .zip(ts)
        .and_then(|(y, m)| Thang::new(y, m))
        .unwrap_or(HUU_TU);
    let dong = n.nam_thang("dn", "dt", DONG).unwrap_or_else(|| {
        n.sai("dn", DONG, LOI_TRONG);
        0
    });
    let binh_quan = n.tien_bat_buoc("bq", "Mức bình quân tiền lương đóng bảo hiểm xã hội");
    let dien = DIEN
        .iter()
        .find(|d| d.0 == n.chu("dien"))
        .map_or(Dien::ThuongLe, |d| d.2);
    let (nt, nn) = (n.so("nt", NGHI, 12), n.so("nn", NGHI, 9999));
    let nghi = match (nt.filter(|t| *t > 0), nn) {
        (None, None) => None,
        (None, Some(_)) => {
            n.sai("nt", NGHI, LOI_CHON);
            None
        }
        (Some(_), None) => {
            n.sai("nn", NGHI, LOI_TRONG);
            None
        }
        (Some(t), Some(y)) => match Thang::new(y, t) {
            Some(x) if x >= HUU_TU && y <= nay.year() + 60 => Some(x),
            _ => {
                n.sai(
                    "nn",
                    NGHI,
                    format!(
                        "Tháng nghỉ hưu từ {HUU_TU} đến hết năm {}.",
                        nay.year() + 60
                    ),
                );
                None
            }
        },
    };
    HuuVao {
        gioi,
        sinh,
        nghi,
        dong,
        binh_quan,
        dien,
    }
}

fn trang_huu(app: &App, n: &mut Nhap, nay: NaiveDate) -> Khung {
    let kq = (!n.p.is_empty())
        .then(|| {
            let v = doc_huu(n, nay);
            let thang_nay = Thang::new(nay.year(), nay.month() as i32).unwrap_or(HUU_TU);
            let r = luong_huu(&v, thang_nay);
            // Không thể đóng lâu hơn thời gian từ lúc đủ 15 tuổi.
            if n.loi.is_empty() && v.dong > r.nghi.cach(v.sinh) - 15 * 12 {
                n.sai(
                    "dn",
                    "Thời gian đóng bảo hiểm xã hội",
                    "Thời gian đóng dài hơn khoảng từ lúc 15 tuổi đến lúc nghỉ hưu.",
                );
            }
            kq_huu(app, &v, &r)
        })
        .filter(|_| n.loi.is_empty());
    let mut f = n.chon("gioi", "Giới tính", &[("nam", "Nam"), ("nu", "Nữ")], "");
    f.push_str(&n.o_thang_nam("ts", "ns", "Tháng, năm sinh", ""));
    f.push_str(&n.o_nam_thang(
        "dn",
        "dt",
        "Thời gian đóng bảo hiểm xã hội",
        "Tính đến lúc nghỉ hưu, gồm cả phần sẽ đóng thêm.",
    ));
    f.push_str(&n.o_tien(
        "bq",
        "Mức bình quân tiền lương đóng bảo hiểm xã hội",
        &format!(
            "Mỗi tháng, đã điều chỉnh theo trượt giá. Cách tính ở<br>{}",
            cc(app, &BHXH, "Điều 72")
        ),
    ));
    f.push_str(&n.chon(
        "dien",
        "Điều kiện làm việc, sức khỏe",
        &DIEN.map(|d| (d.0, d.1)),
        "thuong",
    ));
    f.push_str(&n.o_thang_nam(
        "nt",
        "nn",
        "Tháng dự định nghỉ hưu",
        "Để trống thì tính theo tháng sớm nhất được nghỉ.",
    ));
    Khung {
        lede: "Tính tuổi nghỉ hưu, tháng bắt đầu nhận lương hưu, tỷ lệ hưởng và số tiền mỗi tháng theo Luật Bảo hiểm xã hội 2024.",
        tab: String::new(),
        ky: "",
        form: f,
        kq,
        vi_du: "gioi=nam&ts=3&ns=1966&dn=32&dt=4&bq=10.000.000&dien=thuong",
        them_vb: None,
        gioi_han: &[
            "Người vừa làm việc nặng nhọc, độc hại vừa bị suy giảm khả năng lao động.",
            "Quân đội, công an, cơ yếu và người có thời gian đóng ở nước ngoài theo điều ước quốc tế.",
            "Mức bình quân tiền lương từ lịch sử đóng: anh chị cần có sẵn con số này.",
            "Thay đổi sau này của lương cơ sở, mức tham chiếu và hệ số trượt giá.",
        ],
    }
}

fn kq_huu(app: &App, v: &HuuVao, r: &HuuRa) -> String {
    match &r.ket {
        Huu::ChuaDuTuoi => {
            let mut s = khong(
                "Chưa đủ tuổi nghỉ hưu",
                &format!(
                    "Sớm nhất là hết tháng {}, khi đủ {}. Lương hưu nhận từ tháng {}.",
                    r.du_tuoi,
                    tuoi(r.tuoi),
                    r.du_tuoi.cong(1)
                ),
            );
            let mut b = Bang::new();
            dong_tuoi(app, &mut b, v, r);
            s.push_str(&b.xong());
            s
        }
        Huu::ThieuDong(t) => {
            let toi_thieu = v.dien.nam_toi_thieu();
            let mut s = khong(
                "Chưa đủ thời gian đóng",
                &format!(
                    "Còn thiếu {} so với mức tối thiểu {toi_thieu} năm đóng bảo hiểm xã hội.",
                    nam_thang(*t)
                ),
            );
            let mut b = Bang::new();
            dong_tuoi(app, &mut b, v, r);
            b.dong(
                "Thời gian đóng",
                &nam_thang(v.dong),
                &format!("Tối thiểu {toi_thieu} năm, mỗi năm đủ 12 tháng"),
                &[cc_dieu_kien(app, v.dien), cc(app, &BHXH, "Khoản 6 Điều 5")],
            );
            s.push_str(&b.xong());
            let mut l = vec![];
            if *t <= 6 && matches!(v.dien, Dien::ThuongLe | Dien::SuyGiam61 | Dien::SuyGiam81) {
                l.push(format!("Khi đã đủ tuổi, người đóng bảo hiểm xã hội bắt buộc được đóng tiếp một lần cho tối đa 6 tháng còn thiếu.<br>{}", cc(app, &BHXH, "Khoản 7 Điều 33")));
            }
            if !v.dien.suy_giam() {
                l.push(format!("Người không còn thuộc diện bắt buộc có thể đóng tiếp bảo hiểm xã hội tự nguyện.<br>{}", cc(app, &BHXH, "Khoản 4 Điều 2")));
            }
            s.push_str(&luu_y(&l));
            s
        }
        Huu::Duoc(m) => kq_duoc_huu(app, v, r, m),
    }
}

fn cc_dieu_kien(app: &App, d: Dien) -> String {
    cc(
        app,
        &BHXH,
        if d.suy_giam() {
            "Khoản 1 Điều 65"
        } else {
            "Khoản 1 Điều 64"
        },
    )
}

fn dong_tuoi(app: &App, b: &mut Bang, v: &HuuVao, r: &HuuRa) {
    let thap = v.dien.thap_hon();
    let giai = match thap {
        0 => format!("Vào tháng {}", r.du_tuoi),
        _ => format!(
            "Vào tháng {}, thấp hơn {thap} tuổi so với mức thông thường",
            r.du_tuoi
        ),
    };
    let nd = if thap == 5 {
        "Khoản 2 Điều 5"
    } else {
        "Khoản 2 Điều 4"
    };
    b.dong(
        "Tuổi được nghỉ hưu",
        &tuoi(r.tuoi),
        &giai,
        &[cc_dieu_kien(app, v.dien), cc(app, &ND135, nd)],
    );
}

fn kq_duoc_huu(app: &App, v: &HuuVao, r: &HuuRa, m: &MucHuu) -> String {
    let mut s = dau_kq(
        "Lương hưu mỗi tháng",
        &dong(m.luong_huu),
        &format!("Nhận từ tháng {}", r.tu),
    );
    let mut b = Bang::new();
    dong_tuoi(app, &mut b, v, r);
    b.dong(
        "Tháng nghỉ hưu",
        &r.nghi.to_string(),
        "Lương hưu tính từ tháng liền sau",
        &[cc(app, &ND135, "Khoản 1 Điều 3"), cc(app, &BHXH, "Điều 69")],
    );
    b.dong(
        "Thời gian đóng để tính mức hưởng",
        &format!("{} năm", nua(m.nua_nam)),
        &if v.dong % 12 == 0 {
            String::new()
        } else {
            format!(
                "Đã đóng {}. Lẻ 1 đến 6 tháng tính nửa năm, 7 đến 11 tháng tính một năm",
                nam_thang(v.dong)
            )
        },
        &[cc(app, &BHXH, "Khoản 6 Điều 5")],
    );
    b.dong(
        "Tỷ lệ hưởng",
        &pt(m.ty_le_goc),
        match v.gioi {
            Gioi::Nu => "Nữ: 45% cho 15 năm, thêm mỗi năm 2%, tối đa 75%",
            Gioi::Nam if m.nua_nam >= 40 => "Nam: 45% cho 20 năm, thêm mỗi năm 2%, tối đa 75%",
            Gioi::Nam => "Nam đóng dưới 20 năm: 40% cho 15 năm, thêm mỗi năm 1%",
        },
        &[cc(app, &BHXH, "Khoản 1 Điều 66")],
    );
    if v.dien.suy_giam() {
        b.dong(
            "Giảm do nghỉ trước tuổi",
            &pt(m.giam),
            &if m.som_thang == 0 {
                "Không nghỉ sớm so với tuổi thông thường".to_string()
            } else {
                format!(
                    "Sớm {}. Mỗi năm giảm 2%, phần lẻ từ 6 tháng giảm 1%",
                    nam_thang(m.som_thang)
                )
            },
            &[
                cc(app, &BHXH, "Khoản 3 Điều 66"),
                cc(app, &ND158, "Khoản 2 Điều 13"),
            ],
        );
    }
    b.dong(
        "Lương hưu mỗi tháng",
        &dong(m.luong_huu),
        &format!("{} × {} đồng", pt(m.ty_le), so(v.binh_quan)),
        &[cc(app, &ND158, "Khoản 1 Điều 13")],
    );
    if let Some(x) = &m.mot_lan {
        let mut giai = vec![];
        if x.truoc_nua_nam > 0 {
            giai.push(format!(
                "{} năm vượt trước tuổi nghỉ hưu × 0,5 tháng lương bình quân",
                nua(x.truoc_nua_nam)
            ));
        }
        if x.sau_nua_nam > 0 {
            giai.push(format!(
                "{} năm vượt sau tuổi nghỉ hưu × 2 tháng lương bình quân",
                nua(x.sau_nua_nam)
            ));
        }
        b.dong(
            "Trợ cấp một lần khi nghỉ hưu",
            &dong(x.tien),
            &giai.join("<br>"),
            &[cc(app, &BHXH, "Điều 68")],
        );
    }
    s.push_str(&b.xong());
    let mut l = vec![];
    if m.luong_huu < m.tham_chieu {
        l.push(format!(
            "Số này thấp hơn mức tham chiếu {} đồng. Người đóng bảo hiểm xã hội bắt buộc từ đủ 20 năm và đã tham gia trước 01/07/2025 được nhận ít nhất bằng mức tham chiếu.<br>{}<br>{}",
            so(m.tham_chieu),
            cc(app, &BHXH, "Khoản 11 Điều 141"),
            cc(app, &LUONG_CO_SO, "Điều 3")
        ));
    }
    if m.mot_lan.as_ref().is_some_and(|x| x.sau_nua_nam > 0) {
        l.push("Phần đóng sau tuổi nghỉ hưu tính từ tháng đủ tuổi đến tháng nghỉ, coi như đóng liên tục. Tháng lẻ trước tuổi được chuyển sang phần sau, theo cách ghi ở Luật 53/2026/QH16, hiệu lực từ 01/03/2027.".into());
    }
    s.push_str(&luu_y(&l));
    s
}

const VUNG: [(&str, &str); 4] = [
    ("1", "Vùng I"),
    ("2", "Vùng II"),
    ("3", "Vùng III"),
    ("4", "Vùng IV"),
];

// ---------- Trợ cấp thôi việc, mất việc làm ----------

fn trang_thoi(app: &App, n: &mut Nhap) -> Khung {
    const LAM: &str = "Tổng thời gian làm việc cho người sử dụng lao động này";
    const BHTN: &str = "Trong đó, thời gian đã đóng bảo hiểm thất nghiệp";
    const TRA: &str = "Trong đó, thời gian đã được trả trợ cấp";
    let kq = (!n.p.is_empty())
        .then(|| {
            let ly_do = match n.chu("ly") {
                "thoi" => LyDo::ThoiViec,
                "mat" => LyDo::MatViec,
                "khong" => LyDo::KhongHuong,
                _ => {
                    n.sai("ly", "Lý do nghỉ việc", LOI_CHON);
                    LyDo::KhongHuong
                }
            };
            let lam = n.nam_thang("ln", "lt", LAM).unwrap_or_else(|| {
                n.sai("ln", LAM, LOI_TRONG);
                0
            });
            let that_nghiep = n.nam_thang("bn", "bt", BHTN).unwrap_or(0);
            let da_tra = n.nam_thang("tn", "tt", TRA).unwrap_or(0);
            if n.loi.is_empty() && that_nghiep + da_tra > lam {
                n.sai(
                    "bn",
                    BHTN,
                    "Phần đã đóng bảo hiểm thất nghiệp và đã trả trợ cấp dài hơn tổng thời gian làm việc.",
                );
            }
            let v = ThoiVao {
                ly_do,
                du_huu: if n.co("huu") {
                    DuHuu::Roi
                } else {
                    DuHuu::Chua
                },
                lam,
                that_nghiep,
                da_tra,
                luong: n.tien_bat_buoc("luong", "Tiền lương bình quân 6 tháng cuối"),
            };
            kq_thoi(app, &v)
        })
        .filter(|_| n.loi.is_empty());
    let mut f = n.chon(
        "ly",
        "Lý do nghỉ việc",
        &[
            (
                "thoi",
                "Hết hạn hợp đồng, hai bên thỏa thuận hoặc một bên chấm dứt đúng luật",
            ),
            (
                "mat",
                "Bị mất việc do đổi cơ cấu, công nghệ, lý do kinh tế, chia tách hoặc sáp nhập",
            ),
            (
                "khong",
                "Tự ý bỏ việc, bị sa thải hoặc tự chấm dứt trái luật",
            ),
        ],
        "",
    );
    f.push_str(&n.o_nam_thang(
        "ln",
        "lt",
        LAM,
        "Gồm cả thử việc, nghỉ ốm đau, thai sản, nghỉ hằng năm.",
    ));
    f.push_str(&n.o_nam_thang(
        "bn",
        "bt",
        BHTN,
        "Gồm cả thời gian được trả tiền thay cho đóng bảo hiểm thất nghiệp cùng kỳ lương.",
    ));
    f.push_str(&n.o_nam_thang("tn", "tt", TRA, "Để trống nếu chưa nhận lần nào."));
    f.push_str(&n.o_tien(
        "luong",
        "Tiền lương bình quân 6 tháng cuối",
        "Mỗi tháng, theo hợp đồng lao động, của 6 tháng liền trước khi nghỉ.",
    ));
    f.push_str(&n.o_danh_dau("huu", "Đã đủ điều kiện hưởng lương hưu"));
    Khung {
        lede: "Tính số tiền người sử dụng lao động phải trả khi hợp đồng lao động chấm dứt, theo Bộ luật Lao động 2019.",
        tab: String::new(),
        ky: "",
        form: f,
        kq,
        vi_du: "ly=thoi&ln=16&lt=4&bn=10&bt=0&luong=12.000.000",
        them_vb: None,
        gioi_han: &[
            "Trợ cấp thất nghiệp do cơ quan bảo hiểm trả, là khoản khác với hai khoản này.",
            "Thời gian làm ở khu vực nhà nước trước năm 1995 và trường hợp doanh nghiệp đã chia tách, sáp nhập.",
            "Mức cao hơn luật ghi trong hợp đồng, thỏa ước lao động tập thể hoặc quy chế công ty.",
            "Cán bộ, công chức, viên chức.",
        ],
    }
}

fn kq_thoi(app: &App, v: &ThoiVao) -> String {
    let mat = v.ly_do == LyDo::MatViec;
    let r = tro_cap(v);
    let (nhan, loi, can_cu) = match r {
        ThoiRa::LyDoKhongHuong => (
            "Không có trợ cấp thôi việc",
            "Người tự ý bỏ việc từ 5 ngày làm việc liên tục, bị sa thải hoặc đơn phương chấm dứt hợp đồng trái luật không được trả trợ cấp thôi việc.",
            vec![
                cc(app, &LAO_DONG, "Khoản 1 Điều 46"),
                cc(app, &LAO_DONG, "Điều 40"),
                cc(app, &ND145, "Khoản 1 Điều 8"),
            ],
        ),
        ThoiRa::Duoi12Thang => (
            "Chưa đủ điều kiện",
            "Cần làm việc thường xuyên cho người sử dụng lao động từ đủ 12 tháng.",
            vec![
                cc(app, &LAO_DONG, if mat { "Khoản 1 Điều 47" } else { "Khoản 1 Điều 46" }),
                cc(app, &ND145, if mat { "Khoản 2 Điều 8" } else { "Khoản 1 Điều 8" }),
            ],
        ),
        ThoiRa::DuDieuKienHuu => (
            "Không có trợ cấp thôi việc",
            "Người đã đủ điều kiện hưởng lương hưu nhận lương hưu, không nhận trợ cấp thôi việc.",
            vec![
                cc(app, &LAO_DONG, "Khoản 1 Điều 46"),
                cc(app, &ND145, "Khoản 1 Điều 8"),
            ],
        ),
        ThoiRa::KhongConThoiGian => (
            "Trợ cấp thôi việc bằng 0",
            "Toàn bộ thời gian làm việc đã có bảo hiểm thất nghiệp hoặc đã được trả trợ cấp. Anh chị có thể xem điều kiện nhận trợ cấp thất nghiệp.",
            vec![
                cc(app, &LAO_DONG, "Khoản 2 Điều 46"),
                cc(app, &ND145, "Khoản 3 Điều 8"),
            ],
        ),
        ThoiRa::Duoc {
            thang,
            nua_nam,
            theo_nam,
            tien,
        } => return kq_duoc_thoi(app, v, (thang, nua_nam, theo_nam, tien)),
    };
    let mut s = khong(nhan, loi);
    s.push_str(&self::can_cu(&can_cu));
    s
}

fn kq_duoc_thoi(
    app: &App,
    v: &ThoiVao,
    (thang, nua_nam, theo_nam, tien): (i32, i32, i64, i64),
) -> String {
    let mat = v.ly_do == LyDo::MatViec;
    let dieu = if mat { "Điều 47" } else { "Điều 46" };
    let mut s = dau_kq(
        if mat {
            "Trợ cấp mất việc làm"
        } else {
            "Trợ cấp thôi việc"
        },
        &dong(tien),
        "Người sử dụng lao động trả một lần",
    );
    let mut b = Bang::new();
    let tru = match (v.that_nghiep, v.da_tra) {
        (0, 0) => String::new(),
        (t, 0) => format!(
            "{} trừ {} đã đóng bảo hiểm thất nghiệp",
            nam_thang(v.lam),
            nam_thang(t)
        ),
        (0, d) => format!(
            "{} trừ {} đã được trả trợ cấp",
            nam_thang(v.lam),
            nam_thang(d)
        ),
        (t, d) => format!(
            "{} trừ {} đã đóng bảo hiểm thất nghiệp, trừ {} đã được trả trợ cấp",
            nam_thang(v.lam),
            nam_thang(t),
            nam_thang(d)
        ),
    };
    b.dong(
        "Thời gian tính trợ cấp",
        &nam_thang(thang),
        &tru,
        &[
            cc(app, &LAO_DONG, &format!("Khoản 2 {dieu}")),
            cc(app, &ND145, "Khoản 3 Điều 8"),
        ],
    );
    b.dong(
        "Làm tròn",
        &format!("{} năm", nua(nua_nam)),
        "Lẻ đến 6 tháng tính nửa năm, trên 6 tháng tính một năm",
        &[cc(app, &ND145, "Khoản 3 Điều 8")],
    );
    b.dong(
        "Mức mỗi năm làm việc",
        if mat {
            "1 tháng lương"
        } else {
            "0,5 tháng lương"
        },
        "",
        &[cc(app, &LAO_DONG, &format!("Khoản 1 {dieu}"))],
    );
    b.dong(
        "Số tiền theo thời gian",
        &dong(theo_nam),
        &format!(
            "{} × {} × {} đồng",
            nua(nua_nam),
            if mat { "1" } else { "0,5" },
            so(v.luong)
        ),
        &[cc(app, &ND145, "Khoản 5 Điều 8")],
    );
    if tien > theo_nam {
        b.dong(
            "Mức tối thiểu",
            &dong(tien),
            "Trợ cấp mất việc làm ít nhất bằng 2 tháng lương",
            &[
                cc(app, &LAO_DONG, "Khoản 1 Điều 47"),
                cc(app, &ND145, "Khoản 2 Điều 8"),
            ],
        );
    }
    s.push_str(&b.xong());
    let mut l = vec![
        format!("Hạn trả: 14 ngày làm việc từ ngày chấm dứt hợp đồng, một số trường hợp được kéo dài đến 30 ngày.<br>{}", cc(app, &LAO_DONG, "Khoản 1 Điều 48")),
        format!("Phần trợ cấp trong mức luật định không phải chịu thuế thu nhập cá nhân.<br>{}", cc(app, &ND253, "Khoản 3 Điều 8")),
    ];
    if v.that_nghiep > 0 {
        l.push("Thời gian đã đóng bảo hiểm thất nghiệp được tính ở trợ cấp thất nghiệp, do cơ quan bảo hiểm trả.".into());
    }
    s.push_str(&luu_y(&l));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Menu và trang chủ dẫn tới đủ mọi công cụ, mỗi công cụ một lần.
    #[test]
    fn loi_vao_du_cong_cu() {
        let mut vao: Vec<String> = loi_vao().map(|(d, _)| d).collect();
        let mut co = cac_trang();
        co.retain(|d| d != DUONG);
        vao.sort();
        co.sort();
        assert_eq!(vao, co);
    }

    #[test]
    fn doc_so_tien() {
        for (s, n) in [
            ("15000000", 15_000_000),
            ("15.000.000", 15_000_000),
            ("15,000,000 đ", 15_000_000),
            ("15 000 000 đồng", 15_000_000),
            ("15tr", 15_000_000),
            ("15,5 triệu", 15_500_000),
            ("15.25 Triệu đồng", 15_250_000),
            ("1,2 tỷ", 1_200_000_000),
            ("1.500 triệu", 1_500_000_000),
            ("1.500,5 triệu", 1_500_500_000),
            ("0", 0),
            ("15tr5", 15_500_000),
            ("15 triệu 250", 15_250_000),
            ("1 tỷ 200 triệu", 1_200_000_000),
            ("1 tỷ 2", 1_200_000_000),
            ("15 triệu 500 nghìn đồng", 15_500_000),
            ("15 triệu 500.000", 15_500_000),
            ("500k", 500_000),
            ("500 ngàn", 500_000),
            ("1.234.567,89", 1_234_568),
            ("1,234,567.4", 1_234_567),
            ("15500000,5", 15_500_001),
            // Chữ có dấu tách rời, như khi dán từ máy Mac.
            ("15 trie\u{323}\u{302}u", 15_000_000),
        ] {
            assert_eq!(doc_tien(s), Ok(n), "{s}");
        }
        for (s, loi) in [
            ("15.5", LOI_TIEN),
            ("15.00.000", LOI_TIEN),
            ("abc", LOI_TIEN),
            ("15,5", LOI_TIEN),
            ("1.234.56", LOI_TIEN),
            ("200 triệu 1 tỷ", LOI_TIEN),
            ("1 triệu 2000 nghìn", LOI_TIEN),
            ("15 triệu 5 cái", LOI_TIEN),
            ("5k", LOI_TIEN_NHO),
            ("-5000000", LOI_TIEN),
            ("triệu", LOI_TIEN),
            (".000", LOI_TIEN),
            ("15", LOI_TIEN_NHO),
            ("101 tỷ", LOI_TIEN_LON),
            ("99999999999999999999", LOI_TIEN_LON),
        ] {
            assert_eq!(doc_tien(s), Err(loi), "{s}");
        }
    }

    #[test]
    fn doc_gio() {
        let doc = |s: &str| {
            let p = HashMap::from([("g".to_string(), s.to_string())]);
            let mut n = Nhap::new(&p, "");
            let g = n.gio("g", "Giờ", 100);
            (g, n.loi.is_empty())
        };
        for (s, g) in [
            ("", 0),
            ("8", 800),
            ("2,5", 250),
            ("2.25", 225),
            ("100", 10_000),
        ] {
            assert_eq!(doc(s), (g, true), "{s}");
        }
        for s in ["-1", "+5", "2,555", ",5", "101", "100,01", "8 giờ", "99999"] {
            assert!(!doc(s).1, "{s}");
        }
    }

    #[test]
    fn viet_so() {
        assert_eq!((so(-3_150_000), so(0)), ("−3.150.000".into(), "0".into()));
        assert_eq!((pt(455), pt(750)), ("45,5%".into(), "75%".into()));
        assert_eq!((nua(13), nua(12)), ("6,5".into(), "6".into()));
        assert_eq!(
            (gio(800), gio(250), gio(225), gio(5)),
            ("8".into(), "2,5".into(), "2,25".into(), "0,05".into())
        );
        assert_eq!(nam_thang(76), "6 năm 4 tháng");
        assert_eq!(nam_thang(0), "0 tháng");
        assert_eq!(
            (tuoi(744), tuoi(741)),
            ("62 tuổi".into(), "61 tuổi 9 tháng".into())
        );
    }
}
