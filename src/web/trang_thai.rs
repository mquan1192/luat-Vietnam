//! `/trang-thai`: tình trạng của trang cho việc canh lỗi (`tools/canh_bao.py`).
//!
//! Trang này công khai nên chỉ nêu ngày dữ liệu, số văn bản và từng phần AI còn trả lời hay không:
//! không có địa chỉ, tên máy hay nội dung lỗi.
//!
//! AI ở máy khác được thử bằng một lượt gọi thật rất ngắn. Kết quả nhớ trong `NHO` và mỗi lúc chỉ
//! một lượt thử, nên gọi trang này dồn dập cũng không làm máy AI bận thêm hay giữ hết luồng.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::State;
use axum::http::header;
use axum::response::{IntoResponse, Response};

use super::App;

/// Kết quả thử dùng lại trong chừng này.
const NHO: Duration = Duration::from_secs(60);

const OK: &str = "ok";
const LOI: &str = "loi";
const TAT: &str = "tat";
const CHUA_KIEM: &str = "chua-kiem";

/// Một phép thử: true khi dịch vụ trả lời đúng.
pub type Do = Box<dyn Fn() -> bool + Send + Sync>;

/// Cách biết một phần AI còn chạy không.
#[derive(Default)]
pub enum Phan {
    /// Không cấu hình.
    #[default]
    Tat,
    /// Mô hình nằm trong tiến trình này: đã nạp được là chạy.
    TaiCho,
    /// Ở dịch vụ khác: gọi thử.
    Xa(Do),
}

impl Phan {
    fn thu(&self) -> &'static str {
        match self {
            Phan::Tat => TAT,
            Phan::TaiCho => OK,
            Phan::Xa(f) if f() => OK,
            Phan::Xa(_) => LOI,
        }
    }

    /// Trạng thái biết ngay, không phải gọi thử.
    fn san(&self) -> &'static str {
        match self {
            Phan::Xa(_) => CHUA_KIEM,
            p => p.thu(),
        }
    }
}

#[derive(Clone, Copy)]
struct KetQua {
    nhung: &'static str,
    doc_ky: &'static str,
}

#[derive(Default)]
pub struct DoAi {
    nhung: Phan,
    doc_ky: Phan,
    /// Lần thử gần nhất.
    nho: Mutex<Option<(Instant, KetQua)>>,
    /// Giữ trong lúc đang thử.
    dang_thu: Mutex<()>,
}

impl DoAi {
    pub fn moi(nhung: Phan, doc_ky: Phan) -> Self {
        DoAi {
            nhung,
            doc_ky,
            ..Default::default()
        }
    }

    fn cu(&self) -> Option<(Instant, KetQua)> {
        self.nho.lock().ok().and_then(|g| *g)
    }

    /// Kết quả còn mới thì dùng lại. Người khác đang thử thì trả kết quả cũ (hoặc "chua-kiem")
    /// chứ không đứng chờ. Gọi từ luồng được phép chặn.
    fn lay(&self) -> KetQua {
        let cu = self.cu();
        if let Some((luc, kq)) = cu {
            if luc.elapsed() < NHO {
                return kq;
            }
        }
        let Ok(_giu) = self.dang_thu.try_lock() else {
            return cu.map_or(
                KetQua {
                    nhung: self.nhung.san(),
                    doc_ky: self.doc_ky.san(),
                },
                |x| x.1,
            );
        };
        let kq = KetQua {
            nhung: self.nhung.thu(),
            doc_ky: self.doc_ky.thu(),
        };
        if let Ok(mut g) = self.nho.lock() {
            *g = Some((Instant::now(), kq));
        }
        kq
    }
}

/// Nội dung trả về (JSON). Có gọi thử dịch vụ nên chạy ở luồng được phép chặn.
pub fn bao_cao(app: &App) -> serde_json::Value {
    let ai = app.do_ai.lay();
    serde_json::json!({
        "tong_hop_den": app.as_of,
        "so_van_ban": app.catalog.len(),
        "ai": {
            "tim_nghia": if app.search.so_dieu_nghia().is_some() { OK } else { TAT },
            "nhung": ai.nhung,
            "doc_ky": ai.doc_ky,
        },
    })
}

pub(super) async fn trang(State(app): State<Arc<App>>) -> Response {
    match tokio::task::spawn_blocking(move || bao_cao(&app)).await {
        Ok(v) => (
            [
                (header::CONTENT_TYPE, "application/json; charset=utf-8"),
                (header::CACHE_CONTROL, "no-store"),
            ],
            v.to_string(),
        )
            .into_response(),
        Err(_) => axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn thu_mot_lan_roi_nho() {
        let dem = Arc::new(AtomicUsize::new(0));
        let d = dem.clone();
        let ai = DoAi::moi(
            Phan::Xa(Box::new(move || {
                d.fetch_add(1, Ordering::SeqCst);
                false
            })),
            Phan::TaiCho,
        );
        for _ in 0..3 {
            let kq = ai.lay();
            assert_eq!((kq.nhung, kq.doc_ky), (LOI, OK));
        }
        assert_eq!(dem.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn dang_thu_thi_khong_dung_cho() {
        let ai = DoAi::moi(Phan::Tat, Phan::Xa(Box::new(|| true)));
        let giu = ai.dang_thu.lock().unwrap();
        let kq = ai.lay();
        assert_eq!((kq.nhung, kq.doc_ky), (TAT, CHUA_KIEM));
        drop(giu);
        assert_eq!(ai.lay().doc_ky, OK);
    }
}
