//! Nhận ý định của câu đang gõ: hỏi cách tính, mức phạt, tra bảng hay một câu đã có đáp án thì chỉ
//! thẳng tới công cụ, bảng, thẻ trả lời. Dùng ở hai chỗ: gợi ý khi gõ (`/goi-y`) và hàng "Đi thẳng
//! tới" đầu trang kết quả. Chỉ thêm liên kết, không tự chuyển trang và không đổi thứ tự kết quả.

use std::collections::{HashMap, HashSet};
use std::fmt::Write;

use super::html::{esc, qs, today_vn};
use super::tu_dien::{gap, tach_go};
use super::{bien_bao, giao_thong, luong_vung, tinh, tra_bang, tra_loi, App, CatItem};
use crate::cau_hoi::DieuHoi;

/// Một nơi trả lời thẳng câu hỏi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dich {
    /// Tên nơi đó; ở ô gợi ý là dòng chữ chính.
    pub ten: String,
    /// Loại: "Công cụ tính", "Mức phạt giao thông"...
    pub loai: &'static str,
    /// Địa chỉ, chưa đổi ký tự HTML.
    pub url: String,
}

/// Thẻ trả lời hợp câu hỏi theo luật khớp của thẻ.
fn the<'a>(app: &'a App, q: &str) -> Option<&'a tra_loi::The> {
    tra_loi::tim(&app.tra_loi, q, app.tra_loi_nhap)
}

/// Công cụ tính, bảng mức phạt, bảng tra hợp câu hỏi. Trang kết quả đã tự hiện thẻ trả lời, biển
/// báo, lương tối thiểu và mức phạt của một nhóm lỗi, nên các thứ đó không nằm ở đây.
fn cho_trang_tim(app: &App, q: &str) -> Vec<Dich> {
    let id = the(app, q).map(|t| t.id.as_str());
    tinh::dan(app, q, id)
        .into_iter()
        .chain(giao_thong::dan_ca_bang(app, q))
        .chain(tra_bang::dan(app, q))
        .collect()
}

/// Tên các công cụ, bảng đang trả lời câu hỏi (không kể thẻ), cho danh sách câu cần xem lại.
pub fn noi_tra_loi(app: &App, q: &str) -> Vec<String> {
    giao_thong::dan(app, q)
        .into_iter()
        .chain(cho_trang_tim(app, q))
        .map(|d| d.ten)
        .collect()
}

/// Hàng "Đi thẳng tới" ở đầu trang kết quả; trống khi không có gì hợp.
pub fn hang(app: &App, q: &str) -> String {
    // Công cụ tính có dải riêng ở đầu trang (`tinh::dai_tim`).
    let mut ds = cho_trang_tim(app, q);
    ds.retain(|d| d.loai != tinh::LOAI);
    if ds.is_empty() {
        return String::new();
    }
    let mut s =
        String::from(r#"<nav class="dthang" aria-label="Đi thẳng tới"><p>Đi thẳng tới</p><ul>"#);
    for d in ds {
        let _ = write!(
            s,
            r#"<li><a class="pill" href="{}">{}</a></li>"#,
            esc(&d.url),
            esc(&d.ten)
        );
    }
    s.push_str("</ul></nav>");
    s
}

/// Một từ: đã gập dấu, và đúng như viết (chữ thường).
type Tu = (String, String);

/// Câu có sẵn đáp án (câu gắn vào điều luật, tên thẻ), tách từ sẵn để so khi gõ.
#[derive(Debug, Clone)]
pub struct CauSan {
    cau: String,
    nhan: String,
    /// Các câu cùng điều luật chỉ hiện một câu.
    dieu: String,
    tu: Vec<Tu>,
}

/// Các câu gắn vào điều luật, nhãn là điều và văn bản sẽ mở ra.
pub fn cau_san(ds: &[DieuHoi], catalog: &[CatItem], by_id: &HashMap<String, usize>) -> Vec<CauSan> {
    ds.iter()
        .flat_map(|d| {
            let loai = by_id
                .get(&d.id)
                .map_or("Văn bản", |&i| catalog[i].loai.as_str());
            let nhan = format!("Điều {}, {loai} {}", d.so, d.so_ky_hieu);
            let dieu = format!("{} {}", d.id, d.so);
            d.hoi.iter().map(move |h| CauSan {
                cau: h.clone(),
                nhan: nhan.clone(),
                dieu: dieu.clone(),
                tu: tach_go(h),
            })
        })
        .collect()
}

impl CauSan {
    pub fn cau(&self) -> &str {
        &self.cau
    }
}

/// Từ đệm, từ hỏi: người gõ dùng khác câu có sẵn cũng không sao.
const DEM: &[&str] = &[
    "bi", "thi", "la", "co", "khong", "duoc", "gi", "nao", "sao", "bao", "nhieu", "khi", "lam",
    "the", "phai", "cua", "va", "cho", "toi", "minh", "nhu", "o", "ve", "muon", "hoi", "cach",
    "voi", "nay", "ma",
];

/// Độ hợp của phần đang gõ với một câu: (số từ đúng cả dấu, gõ từ đầu câu, gõ liền một cụm). Mọi từ
/// có nghĩa phải có mặt, từ cuối tính cả khi mới gõ một phần. None = không hợp.
fn hop(go: &[Tu], xong_tu_cuoi: bool, cau: &[Tu]) -> Option<(usize, bool, bool)> {
    let cuoi = go.len().checked_sub(1)?;
    let bang = |i: usize, t: &Tu| {
        if i == cuoi && !xong_tu_cuoi {
            t.0.starts_with(&go[i].0)
        } else {
            t.0 == go[i].0
        }
    };
    let la_dem = |i: usize| DEM.contains(&go[i].0.as_str());
    let toan_dem = (0..=cuoi).all(la_dem);
    let mut dung_dau = 0;
    for (i, tu) in go.iter().enumerate() {
        if !toan_dem && la_dem(i) && (i != cuoi || xong_tu_cuoi) {
            continue;
        }
        if !cau.iter().any(|t| bang(i, t)) {
            return None;
        }
        // Từ gõ có dấu và đã gõ xong: câu viết đúng dấu đó thì hơn.
        if i != cuoi && tu.0 != tu.1 && cau.iter().any(|t| t.1 == tu.1) {
            dung_dau += 1;
        }
    }
    let lien = |tu: usize| (0..=cuoi).all(|i| cau.get(tu + i).is_some_and(|t| bang(i, t)));
    let vi_tri = (0..cau.len()).find(|&tu| lien(tu));
    // Chỉ gõ từ đệm ("làm sao", "có được") thì câu phải bắt đầu y như vậy.
    if toan_dem && vi_tri != Some(0) {
        return None;
    }
    Some((dung_dau, vi_tri == Some(0), vi_tri.is_some()))
}

/// Các câu có sẵn hợp phần đang gõ, hợp nhất trước, mỗi điều luật một câu.
fn loc<'a>(q: &str, ds: impl Iterator<Item = &'a CauSan>, toi_da: usize) -> Vec<&'a CauSan> {
    let go = tach_go(q);
    let xong = q.ends_with(char::is_whitespace);
    let mut v: Vec<_> = ds
        .filter_map(|c| hop(&go, xong, &c.tu).map(|d| (d, c)))
        .collect();
    // Có câu đúng dấu hơn thì bỏ câu chỉ giống khi bỏ dấu ("má" và "mà").
    let cao = v.iter().map(|x| x.0 .0).max().unwrap_or(0);
    v.retain(|x| x.0 .0 == cao);
    v.sort_by(|a, b| {
        (b.0 .1, b.0 .2)
            .cmp(&(a.0 .1, a.0 .2))
            .then(a.1.tu.len().cmp(&b.1.tu.len()))
    });
    let mut da_co = HashSet::new();
    v.retain(|x| da_co.insert(x.1.dieu.as_str()));
    v.into_iter().take(toi_da).map(|x| x.1).collect()
}

/// Gợi ý khi gõ: nơi trả lời thẳng trước, rồi tên thẻ và câu hỏi có sẵn đáp án.
pub fn goi_y(app: &App, q: &str) -> Vec<Dich> {
    let b = &app.base;
    let tim_url = |c: &str| format!("{b}/tim?q={}", qs(c));
    // Thẻ hiện ở đầu trang kết quả khi tìm bằng chính tên thẻ; tên không tự khớp thì mở trang thẻ.
    let ra_the = |t: &tra_loi::The| Dich {
        ten: t.tieu_de.clone(),
        loai: "Trả lời nhanh",
        url: match the(app, &t.tieu_de) {
            Some(x) if x.id == t.id => tim_url(&t.tieu_de),
            _ => format!("{b}/tra-loi#{}", t.id),
        },
    };
    let dung = the(app, q);
    let mut out: Vec<Dich> = dung.map(ra_the).into_iter().collect();
    out.extend(giao_thong::dan(app, q));
    // Thẻ có nút mở công cụ, nhưng đang gõ thì mở thẳng công cụ nhanh hơn.
    out.extend(tinh::dan(app, q, None));
    out.extend(cho_trang_tim(app, q));
    if !bien_bao::the_tim(app, q).is_empty() {
        out.push(Dich {
            ten: q.trim().to_string(),
            loai: "Biển báo, vạch kẻ đường",
            url: format!("{b}{}?q={}", bien_bao::DUONG, qs(q.trim())),
        });
    }
    if !luong_vung::the_tim(app, q, today_vn()).is_empty() {
        out.push(Dich {
            ten: "Lương tối thiểu theo xã, phường".into(),
            loai: "Tra bảng",
            url: format!("{b}{}", luong_vung::DUONG),
        });
    }
    let ten_the: Vec<(CauSan, &tra_loi::The)> = tra_loi::dang_hien(&app.tra_loi, app.tra_loi_nhap)
        .filter(|t| dung.is_none_or(|d| d.id != t.id))
        .map(|t| {
            let c = CauSan {
                cau: t.tieu_de.clone(),
                nhan: String::new(),
                dieu: t.id.clone(),
                tu: tach_go(&t.tieu_de),
            };
            (c, t)
        })
        .collect();
    for c in loc(q, ten_the.iter().map(|x| &x.0), 2) {
        if let Some((_, t)) = ten_the.iter().find(|x| x.0.dieu == c.dieu) {
            out.push(ra_the(t));
        }
    }
    out
}

/// Câu hỏi gắn sẵn vào điều luật hợp phần đang gõ: (câu, nhãn, địa chỉ).
pub fn goi_y_cau(app: &App, q: &str, toi_da: usize) -> Vec<(String, String, String)> {
    loc(q, app.cau_san.iter(), toi_da)
        .into_iter()
        .map(|c| {
            (
                c.cau.clone(),
                c.nhan.clone(),
                format!("{}/tim?q={}", app.base, qs(&c.cau)),
            )
        })
        .collect()
}

/// Hai câu gợi ý trùng nhau khi bỏ dấu và chữ hoa.
pub fn trung(a: &str, b: &str) -> bool {
    gap(a) == gap(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ds() -> Vec<CauSan> {
        let d = |so: &str, hoi: &[&str]| DieuHoi {
            id: "ld".into(),
            so: so.into(),
            so_ky_hieu: "45/2019/QH14".into(),
            ten: String::new(),
            hoi: hoi.iter().map(|x| x.to_string()).collect(),
        };
        cau_san(
            &[
                d(
                    "97",
                    &[
                        "bị công ty nợ lương thì làm gì",
                        "công ty chậm trả lương quá lâu",
                    ],
                ),
                d("113", &["nghỉ phép năm được bao nhiêu ngày"]),
                d("139", &["mẹ nghỉ thai sản mấy tháng"]),
            ],
            &[],
            &HashMap::new(),
        )
    }

    fn ra(q: &str) -> Vec<String> {
        loc(q, ds().iter(), 5)
            .into_iter()
            .map(|c| c.cau.clone())
            .collect()
    }

    #[test]
    fn go_mot_phan_ra_cau_co_san() {
        // Từ cuối mới gõ một phần, gõ không dấu, bỏ từ đệm, đảo thứ tự từ.
        assert_eq!(ra("công ty nợ lư"), ["bị công ty nợ lương thì làm gì"]);
        assert_eq!(ra("no luong"), ["bị công ty nợ lương thì làm gì"]);
        assert_eq!(
            ra("bao nhiêu ngày phép"),
            ["nghỉ phép năm được bao nhiêu ngày"]
        );
        // Hai câu của cùng một điều: chỉ hiện một câu, câu gõ đúng từ đầu đứng trước.
        assert_eq!(ra("công ty"), ["công ty chậm trả lương quá lâu"]);
        assert_eq!(ra("nghỉ").len(), 2);
    }

    #[test]
    fn go_cau_khac_thi_khong_goi_y() {
        assert!(ra("công ty nợ thuế").is_empty());
        // Đã gõ xong từ "lư" (có dấu cách) thì không còn là phần đầu của "lương".
        assert!(ra("nợ lư ").is_empty());
        assert!(ra("").is_empty());
        // Chỉ có từ đệm: không đổ cả danh sách ra.
        assert!(ra("làm gì").is_empty());
        // Có câu đúng dấu thì bỏ câu chỉ giống khi bỏ dấu.
        assert_eq!(ra("mẹ nghỉ"), ["mẹ nghỉ thai sản mấy tháng"]);
    }
}
