//! Bản dịch tham khảo tiếng Anh, tiếng Nhật đặt cạnh nguyên văn (`data/ban-dich`), và trang liệt
//! kê các luật, điều đã dịch. Tiếng Việt là bản gốc; xem docs/BAN_DICH.md.

use super::da_ngu::Nn;
use super::html::{dong_loai, esc, fmt_num, layout, ten_gon, Dong, Page, ICON_WARN};
use super::App;
use crate::ban_dich::{dau, Dieu, Van, NHOM};
use crate::build::VanBan;
use crate::structure::Node;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

pub const DUONG: &str = "/ban-dich";

const LUU_Y: &str = "Chỉ bản tiếng Việt có giá trị pháp lý. Bản tiếng Anh, tiếng Nhật do máy soạn để tham khảo, chưa được người có chuyên môn soát. Khi cần căn cứ pháp lý, hãy dùng nguyên văn tiếng Việt và hỏi cơ quan có thẩm quyền hoặc luật sư.";

pub type Kho = HashMap<String, Van>;

/// Lỗi ở phần bản dịch không được làm hỏng trang luật tiếng Việt: báo ra log rồi bỏ phần này.
pub fn nap(root: &Path) -> Kho {
    match crate::ban_dich::doc_het(root) {
        Ok(v) => v.into_iter().map(|v| (v.id.clone(), v)).collect(),
        Err(e) => {
            eprintln!("Bản dịch tham khảo: tắt ({e:#}).");
            Kho::new()
        }
    }
}

/// Vị trí của thứ tiếng trong dữ liệu; None = tiếng Việt.
fn cot(nn: Nn) -> Option<usize> {
    match nn {
        Nn::Vi => None,
        Nn::En => Some(0),
        Nn::Ja => Some(1),
    }
}

/// Bản dịch của một văn bản ở thứ tiếng đang xem.
pub struct Dang<'a> {
    van: &'a Van,
    nn: Nn,
    cot: usize,
}

/// Bản dịch của một điều đang dựng.
pub struct DieuDich<'a> {
    d: &'a Dieu,
    nn: Nn,
    cot: usize,
}

impl<'a> Dang<'a> {
    pub fn moi(app: &'a App, d: &VanBan, nn: Nn) -> Option<Self> {
        let cot = cot(nn)?;
        let van = app.ban_dich.get(&d.id)?;
        Some(Dang { van, nn, cot })
    }

    /// Khối đầu trang: tên đã dịch, lưu ý, danh sách điều đã dịch.
    pub fn dau_trang(&self, d: &VanBan) -> String {
        let mut s = format!(
            r#"<p class="bdt" lang="{}">{}</p><p class="warn" role="note">{ICON_WARN}<span>{LUU_Y}</span></p><nav class="bdm" aria-label="Các điều đã dịch"><p>Đã dịch {}/{} điều. Các điều khác chỉ có tiếng Việt.</p><ul>"#,
            self.nn.ma(),
            esc(&self.van.ten[self.cot]),
            self.van.dieu.len(),
            d.so_dieu,
        );
        for x in &self.van.dieu {
            s.push_str(&muc_dieu("", x, self.cot));
        }
        s.push_str("</ul></nav>");
        s
    }

    pub fn dieu(&self, so: &str) -> Option<DieuDich<'a>> {
        self.van.tim(so).map(|d| DieuDich {
            d,
            nn: self.nn,
            cot: self.cot,
        })
    }
}

impl DieuDich<'_> {
    /// Dòng ngay dưới tên điều: tên đã dịch, và lưu ý khi nguyên văn đã đổi sau lúc dịch.
    pub fn dau(&self, n: &Node) -> String {
        let mut s = format!(
            r#"<p class="bdt" lang="{}">{}</p>"#,
            self.nn.ma(),
            esc(&self.d.ten[self.cot])
        );
        let luu_y = &self.d.luu_y[self.cot];
        if !luu_y.is_empty() {
            let _ = write!(
                s,
                r#"<p class="bdcu" lang="{}">{}</p>"#,
                self.nn.ma(),
                esc(luu_y)
            );
        }
        if self.d.dau != dau(n) {
            s.push_str(r#"<p class="bdcu" data-dich>Nguyên văn đã đổi sau khi dịch, nên bản dịch dưới đây có thể đã cũ. Hãy đọc nguyên văn tiếng Việt.</p>"#);
        }
        s
    }

    /// Chữ đã dịch của dòng thứ `i` (từ 0), chưa có số khoản, chữ điểm.
    pub fn dong(&self, i: usize) -> Option<&str> {
        self.d.dong[self.cot].get(&(i + 1)).map(String::as_str)
    }

    /// Đoạn dịch của một dòng, giữ số khoản, chữ điểm của nguyên văn.
    pub fn doan(&self, i: usize, goc: &str) -> String {
        let Some(t) = self.dong(i) else {
            return String::new();
        };
        let (lop, nhan) = match dong_loai(goc) {
            Dong::Khoan(k, _) => ("k", format!("<b>{k}.</b> ")),
            Dong::Diem(x, _) => ("d", format!("<b>{x})</b> ")),
            Dong::Gach => ("g", "- ".into()),
            Dong::Thuong => ("", String::new()),
        };
        format!(
            r#"<p class="bdv {lop}" lang="{}">{nhan}{}</p>"#,
            self.nn.ma(),
            esc(t)
        )
    }

    pub fn ma(&self) -> &'static str {
        self.nn.ma()
    }
}

/// Một điều trong danh sách, tên điều bằng tiếng Anh (0) hoặc tiếng Nhật (1).
fn muc_dieu(trang: &str, x: &Dieu, cot: usize) -> String {
    let (ma, ten) = (["en", "ja"][cot], &x.ten[cot]);
    format!(
        r##"<li><a href="{trang}#{}"><span class="num">Điều {}.</span> <span lang="{ma}">{}</span></a></li>"##,
        esc(&super::search::anchor_of(&x.so)),
        esc(&x.so),
        esc(ten)
    )
}

/// Trang các luật Việt Nam có bản dịch tham khảo.
pub fn trang(app: &App, nn: Nn) -> String {
    let cot = cot(nn);
    let n_dieu: usize = app.ban_dich.values().map(|v| v.dieu.len()).sum();
    let mut s = format!(
        r#"<h1>Luật Việt Nam bằng tiếng Anh, tiếng Nhật</h1><p class="lede">Các điều người nước ngoài ở Việt Nam hay cần: {} văn bản, {} điều. Bản dịch đặt cạnh nguyên văn tiếng Việt.</p><p class="warn" role="note">{ICON_WARN}<span>{LUU_Y}</span></p>"#,
        app.ban_dich.len(),
        fmt_num(n_dieu),
    );
    for (k, ten) in NHOM {
        let mut v: Vec<&Van> = app.ban_dich.values().filter(|v| v.nhom == k).collect();
        if v.is_empty() {
            continue;
        }
        v.sort_by_key(|v| std::cmp::Reverse(v.dieu.len()));
        let _ = write!(
            s,
            r#"<section class="bdn" id="{k}"><h2 class="sec">{ten}</h2>"#
        );
        for v in v {
            let Some(c) = app.by_id.get(&v.id).map(|&i| &app.catalog[i]) else {
                continue;
            };
            let trang = format!("{}/van-ban/{}", app.base, esc(&v.id));
            let goc = ten_gon(c);
            let _ = write!(s, r#"<h3><a href="{trang}">"#);
            let _ = match cot {
                Some(i) => write!(
                    s,
                    r#"<span lang="{}">{}</span></a></h3><p class="bdg" lang="vi">{goc}, {}</p>"#,
                    nn.ma(),
                    esc(&v.ten[i]),
                    esc(&c.so_ky_hieu),
                    goc = esc(&goc),
                ),
                None => write!(
                    s,
                    r#"<span lang="vi">{}</span></a></h3><p class="bdg">{}</p>"#,
                    esc(&goc),
                    esc(&c.so_ky_hieu)
                ),
            };
            s.push_str(r#"<ul class="bdl">"#);
            for x in &v.dieu {
                // Bản tiếng Việt của trang này chỉ để biết đã dịch gì nên hiện tên tiếng Anh.
                s.push_str(&muc_dieu(&trang, x, cot.unwrap_or(0)));
            }
            s.push_str("</ul>");
        }
        s.push_str("</section>");
    }
    layout(
        app,
        Page {
            title: "Luật Việt Nam bằng tiếng Anh, tiếng Nhật",
            q: "",
            cur: "",
            hero: None,
            body: s,
            desc: "Bản dịch tham khảo tiếng Anh, tiếng Nhật các điều luật Việt Nam người nước ngoài hay cần: lao động, thị thực, doanh nghiệp, đầu tư, thuế.".into(),
            canon: Some(DUONG.into()),
        },
    )
}
