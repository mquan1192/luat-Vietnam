//! Một lượt của khối "AI chọn": câu hỏi, bộ lọc, khóa trong hàng chờ và việc phải làm. Trang tìm,
//! `/tim/ai`, `/phan-hoi` và việc nền (`viec_nen`) cùng dùng, nên cùng câu thì cùng một kết quả nhớ.

use anyhow::Context;
use std::sync::Arc;

use super::ai_chon::KetQua;
use super::hang_cho::Viec;
use super::search::{CachTim, Filt, Xem};
use super::{html, App, ListQ, PER_PAGE};

#[derive(Debug, Clone, Default)]
pub struct LuotAi {
    /// Câu hỏi, khoảng trắng đã gọn.
    pub cau: String,
    loai: String,
    nam: String,
    lv: String,
    tt: String,
    cq: String,
    xem: &'static str,
    dung: bool,
}

impl LuotAi {
    /// Lượt không có bộ lọc.
    pub fn cau(q: &str) -> Self {
        LuotAi {
            cau: q.split_whitespace().collect::<Vec<_>>().join(" "),
            ..Default::default()
        }
    }

    /// Lượt của một địa chỉ `/tim`; None = khối này không áp dụng cho kiểu tìm đó.
    pub(super) fn tu(q: &ListQ) -> Option<Self> {
        html::ai_chon_ap_dung(q.q.trim(), q.td == "1", &q.sx).then(|| LuotAi {
            loai: q.loai.clone(),
            nam: q.nam.clone(),
            lv: q.lv.clone(),
            tt: q.tt.clone(),
            cq: q.cq.clone(),
            xem: match q.xem.as_str() {
                "dieu" => "dieu",
                "luat" => "luat",
                _ => "",
            },
            dung: q.dung == "1",
            ..Self::cau(&q.q)
        })
    }

    /// Có bộ lọc hoặc tìm đúng từ: kết quả kém có thể do bộ lọc chứ không phải do câu hỏi.
    pub fn co_loc(&self) -> bool {
        self.dung
            || [&self.loai, &self.nam, &self.lv, &self.tt, &self.cq]
                .iter()
                .any(|v| !v.is_empty())
    }

    /// Khóa trong hàng chờ: câu hỏi (không kể chữ hoa) và bộ lọc.
    pub fn khoa(&self) -> String {
        [
            self.cau.to_lowercase().as_str(),
            &self.loai,
            &self.nam,
            &self.lv,
            &self.tt,
            &self.cq,
            self.xem,
            if self.dung { "dung" } else { "" },
        ]
        .join("\u{1f}")
    }

    /// Việc cho hàng chờ: tìm lại trang đầu rồi để mô hình chọn.
    pub fn viec(&self, app: &Arc<App>) -> Viec<Arc<KetQua>> {
        let (l, app) = (self.clone(), app.clone());
        Box::new(move || {
            let fl = Filt {
                loai: &l.loai,
                nam: &l.nam,
                lv: &l.lv,
                tt: &l.tt,
                cq: &l.cq,
                dung: l.dung,
                td: false,
                sx: "",
            };
            let che_do = if l.xem == "dieu" {
                Xem::Dieu
            } else {
                Xem::VanBan
            };
            let dang_nap = app.search.dang_nap_hoi();
            let r = app
                .search
                .search_ex(&l.cau, fl, 0, PER_PAGE, l.xem == "luat", che_do)?;
            // Câu đã thêm dấu thì mô hình đọc câu có dấu.
            let cau = r.them_dau.as_deref().unwrap_or(&l.cau);
            let ai = app.ai_chon.as_ref().context("AI chọn đã tắt")?;
            let mut kq = ai.chon(&app.data_root, &app.search, cau, &fl, &r)?;
            kq.tam = dang_nap || r.cach == CachTim::Lui;
            Ok(Arc::new(kq))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn khoa_theo_cau_va_bo_loc() {
        let q = |q: &str, tt: &str| ListQ {
            q: q.into(),
            tt: tt.into(),
            ..Default::default()
        };
        let k = |x: &ListQ| LuotAi::tu(x).map(|l| l.khoa());
        // Việc nền dựng lượt từ câu trơn: phải trùng khóa với người mở trang tìm.
        let nen = LuotAi::cau("bị công ty nợ lương");
        assert_eq!(k(&q(" Bị công ty  NỢ lương ", "")), Some(nen.khoa()));
        assert!(!nen.co_loc());
        let loc = q("bị công ty nợ lương", "con_hieu_luc");
        assert_ne!(k(&loc), Some(nen.khoa()));
        assert!(LuotAi::tu(&loc).unwrap().co_loc());
        // Câu một từ, câu trong ngoặc kép: không có khối AI.
        assert!(k(&q("lương", "")).is_none() && k(&q("\"nợ lương\"", "")).is_none());
    }
}
