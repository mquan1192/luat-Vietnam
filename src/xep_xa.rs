//! Đọc kỹ các điều cho khối "AI chọn" ở máy khác: mô hình lớn (`nghia::XepLai::mo_doc_ky`) cần
//! hơn 1 GB RAM nên chạy ở LXC `ai`, trang web gọi qua mạng nội bộ.
//!
//! Hai đầu nằm chung file này để cùng một hợp đồng:
//! - dịch vụ: `luat-web --dich-vu-xep-lai 127.0.0.1:8102`, đứng sau Caddy của LXC `ai`;
//! - máy khách `XepXa`: gọi `POST <gốc>/rerank` với `{"query", "documents"}`, nhận
//!   `{"model", "revision", "results": [{"index", "relevance_score"}]}` (điểm là logit).
//!
//! Máy khách theo các quy ước của `nghia_xa`: so mô hình trước khi tin điểm, có hạn chờ, ngắt mạch
//! khi lỗi liền, không ghi nội dung câu hỏi vào log. Lỗi thì "AI chọn" lùi về mô hình nhỏ tại chỗ.

use crate::nghia::{DOC_KY_REVISION, DOC_KY_TEN};
use crate::nghia_xa::{CauHinh, NgatMach};
use anyhow::{anyhow, bail, Context, Result};
use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use std::time::Duration;

/// Biến môi trường chứa gốc API, vd. `http://ai.lan:8100/rerank/v1`; token dùng chung với
/// `nghia_xa::BIEN_TOKEN`.
pub const BIEN_URL: &str = "QHOME_AI_RERANK_URL";
/// Hạn chờ một lượt đọc: thường 3 đến 6 giây, lượt dài nhất khoảng gấp đôi.
pub const HAN_CHO: Duration = Duration::from_secs(20);
/// Hạn chờ kết nối: LXC `ai` tắt thì lùi về mô hình nhỏ ngay.
const HAN_KET_NOI: Duration = Duration::from_millis(500);
/// Thời gian nghỉ sau khi ngắt mạch.
const NGHI: Duration = Duration::from_secs(30);

/// Một lượt chấm nhận tối đa chừng này đoạn.
pub const TOI_DA_DOAN: usize = 100;
/// Câu hỏi dài tối đa (byte).
const TOI_DA_HOI: usize = 2000;
/// Số lượt đứng chờ ở dịch vụ (mô hình chấm từng lượt một).
const TOI_DA_CHO: usize = 8;

#[derive(Serialize, Deserialize)]
struct YeuCau {
    query: String,
    documents: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct TraLoi {
    model: String,
    revision: String,
    results: Vec<Diem>,
}

#[derive(Serialize, Deserialize)]
struct Diem {
    index: usize,
    relevance_score: f32,
}

/// Máy khách của dịch vụ đọc kỹ.
pub struct XepXa {
    cfg: CauHinh,
    http: reqwest::blocking::Client,
    mach: NgatMach,
}

impl XepXa {
    pub fn mo(cfg: CauHinh) -> Result<Self> {
        Self::mo_voi(cfg, HAN_CHO, NGHI)
    }

    /// Như `mo`, cho phép đổi hạn chờ và thời gian nghỉ (kiểm thử).
    pub fn mo_voi(cfg: CauHinh, han_cho: Duration, nghi: Duration) -> Result<Self> {
        let http = reqwest::blocking::Client::builder()
            .timeout(han_cho)
            .connect_timeout(han_cho.min(HAN_KET_NOI))
            .user_agent(concat!("luat-web/", env!("CARGO_PKG_VERSION")))
            .build()
            .context("tạo máy khách HTTP cho dịch vụ đọc kỹ")?;
        Ok(XepXa {
            cfg,
            http,
            mach: NgatMach::moi("dịch vụ đọc kỹ", nghi),
        })
    }

    pub fn url(&self) -> &str {
        &self.cfg.url
    }

    /// Điểm (logit) của từng đoạn với câu hỏi, cùng thứ tự với `doan`.
    pub fn cham(&self, q: &str, doan: &[String]) -> Result<Vec<f32>> {
        if doan.is_empty() {
            return Ok(Vec::new());
        }
        if self.mach.dang_nghi() {
            bail!("dịch vụ đọc kỹ đang nghỉ sau khi lỗi liên tiếp");
        }
        let r = self.goi(q, doan);
        match &r {
            Ok(_) => self.mach.ghi_tot(),
            Err(_) => self.mach.ghi_loi(),
        }
        r
    }

    fn goi(&self, q: &str, doan: &[String]) -> Result<Vec<f32>> {
        let than = serde_json::to_vec(&YeuCau {
            query: q.to_string(),
            documents: doan.to_vec(),
        })?;
        let r = self
            .http
            .post(format!("{}/rerank", self.cfg.url))
            .bearer_auth(&self.cfg.token)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(than)
            .send()
            .map_err(|e| anyhow!("{}", mo_ta_loi(&e)))?;
        if !r.status().is_success() {
            bail!("dịch vụ đọc kỹ trả mã {}", r.status().as_u16());
        }
        let than = r.bytes().map_err(|e| anyhow!("{}", mo_ta_loi(&e)))?;
        let t: TraLoi =
            serde_json::from_slice(&than).context("phản hồi của dịch vụ đọc kỹ sai khuôn")?;
        // Ngưỡng "Khớp cao" và "chưa chắc" chỉ đúng với mô hình đã đo.
        if t.model != DOC_KY_TEN || t.revision != DOC_KY_REVISION {
            bail!(
                "dịch vụ đọc kỹ chạy mô hình {} ({}), cần {DOC_KY_TEN} ({DOC_KY_REVISION})",
                t.model,
                t.revision
            );
        }
        let mut diem = vec![f32::NAN; doan.len()];
        for d in t.results {
            if let Some(x) = diem.get_mut(d.index) {
                *x = d.relevance_score;
            }
        }
        if diem.iter().any(|x| !x.is_finite()) {
            bail!("dịch vụ đọc kỹ trả thiếu điểm hoặc điểm không phải số");
        }
        Ok(diem)
    }
}

/// Mô tả lỗi mạng; không kèm nội dung câu hỏi.
fn mo_ta_loi(e: &reqwest::Error) -> String {
    if e.is_connect() {
        "không kết nối được dịch vụ đọc kỹ".into()
    } else if e.is_timeout() {
        "dịch vụ đọc kỹ quá hạn chờ".into()
    } else {
        format!("lỗi khi gọi dịch vụ đọc kỹ: {e}")
    }
}

/// Hàm chấm mà dịch vụ chạy: câu hỏi, các đoạn, trả logit từng đoạn.
pub type Cham = Box<dyn Fn(&str, &[String]) -> Result<Vec<f32>> + Send + Sync>;

struct DichVu {
    cham: Cham,
    /// Băm của token; None = không kiểm (dịch vụ chỉ nghe máy này, Caddy đã kiểm).
    token: Option<[u8; 32]>,
    cua: crate::web::hang_cho::Cua,
}

/// Router của dịch vụ: `/v1/rerank`, `/v1/models`, `/healthz`.
pub fn router(cham: Cham, token: Option<&str>) -> Router {
    let dv = Arc::new(DichVu {
        cham,
        token: token.map(bam),
        cua: crate::web::hang_cho::Cua::moi(1, TOI_DA_CHO, HAN_CHO),
    });
    Router::new()
        .route("/v1/rerank", post(xep))
        .route("/v1/models", get(mo_hinh))
        .route("/healthz", get(|| async { "ok" }))
        .with_state(dv)
}

fn bam(token: &str) -> [u8; 32] {
    Sha256::digest(token.trim().as_bytes()).into()
}

fn loi(ma: StatusCode, chu: &str) -> Response {
    (
        ma,
        Json(serde_json::json!({"error": {"message": chu, "type": "invalid_request_error"}})),
    )
        .into_response()
}

impl DichVu {
    /// So băm của token, nên thời gian so không lộ token giống tới đâu.
    fn duoc_vao(&self, h: &HeaderMap) -> bool {
        let Some(can) = &self.token else {
            return true;
        };
        h.get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .is_some_and(|t| bam(t) == *can)
    }
}

async fn mo_hinh(State(dv): State<Arc<DichVu>>, h: HeaderMap) -> Response {
    if !dv.duoc_vao(&h) {
        return loi(StatusCode::UNAUTHORIZED, "sai token");
    }
    Json(serde_json::json!({
        "object": "list",
        "data": [{"id": DOC_KY_TEN, "object": "model", "revision": DOC_KY_REVISION}],
    }))
    .into_response()
}

async fn xep(State(dv): State<Arc<DichVu>>, h: HeaderMap, Json(y): Json<YeuCau>) -> Response {
    if !dv.duoc_vao(&h) {
        return loi(StatusCode::UNAUTHORIZED, "sai token");
    }
    if y.query.trim().is_empty() || y.query.len() > TOI_DA_HOI {
        return loi(StatusCode::BAD_REQUEST, "query trống hoặc quá dài");
    }
    if y.documents.is_empty() || y.documents.len() > TOI_DA_DOAN {
        return loi(
            StatusCode::BAD_REQUEST,
            "documents trống hoặc quá nhiều đoạn",
        );
    }
    let Some(luot) = dv.cua.vao().await else {
        return loi(StatusCode::SERVICE_UNAVAILABLE, "đang đông");
    };
    let dv2 = dv.clone();
    // Giữ lượt tới khi chấm xong, kể cả khi bên gọi đã bỏ đi.
    let kq = tokio::task::spawn_blocking(move || {
        let _luot = luot;
        (dv2.cham)(&y.query, &y.documents)
    })
    .await;
    match kq {
        Ok(Ok(diem)) => Json(TraLoi {
            model: DOC_KY_TEN.into(),
            revision: DOC_KY_REVISION.into(),
            results: diem
                .into_iter()
                .enumerate()
                .map(|(index, relevance_score)| Diem {
                    index,
                    relevance_score,
                })
                .collect(),
        })
        .into_response(),
        Ok(Err(e)) => {
            eprintln!("Đọc kỹ lỗi: {e:#}");
            loi(StatusCode::INTERNAL_SERVER_ERROR, "mô hình lỗi")
        }
        Err(_) => loi(StatusCode::INTERNAL_SERVER_ERROR, "mô hình dừng đột ngột"),
    }
}

/// SHA-256 của file mô hình có đúng bản đã đo không (đọc cả file, chỉ làm một lần lúc khởi động).
pub fn dung_ban(file: &std::path::Path) -> Result<bool> {
    let mut f = std::fs::File::open(file).with_context(|| format!("mở {}", file.display()))?;
    let mut h = Sha256::new();
    std::io::copy(&mut f, &mut h).with_context(|| format!("đọc {}", file.display()))?;
    let ma: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    Ok(ma.starts_with(DOC_KY_REVISION))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Chạy dịch vụ với hàm chấm giả, trả địa chỉ gốc.
    fn dich_vu(cham: Cham) -> String {
        let l = std::net::TcpListener::bind("127.0.0.1:0").expect("mở cổng");
        l.set_nonblocking(true).expect("cổng");
        let url = format!("http://{}/v1", l.local_addr().expect("địa chỉ"));
        std::thread::spawn(move || {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("runtime")
                .block_on(async {
                    let l = tokio::net::TcpListener::from_std(l).expect("cổng");
                    axum::serve(l, router(cham, Some("bi-mat")))
                        .await
                        .expect("phục vụ");
                });
        });
        url
    }

    fn khach(url: &str, token: &str, han_ms: u64) -> XepXa {
        let cfg = CauHinh::tu(Some(url.into()), Some(token.into())).expect("cấu hình");
        XepXa::mo_voi(cfg, Duration::from_millis(han_ms), Duration::from_secs(30)).expect("khách")
    }

    fn doan(n: usize) -> Vec<String> {
        (0..n).map(|i| "x".repeat(i + 1)).collect()
    }

    #[test]
    fn hai_dau_khop_nhau() {
        let url = dich_vu(Box::new(|q, d| {
            assert_eq!(q, "nghỉ thai sản");
            Ok(d.iter().map(|x| -(x.len() as f32)).collect())
        }));
        let k = khach(&url, "bi-mat", 5000);
        assert_eq!(
            k.cham("nghỉ thai sản", &doan(3)).expect("điểm"),
            [-1.0, -2.0, -3.0]
        );
        assert!(k.cham("nghỉ thai sản", &[]).expect("rỗng").is_empty());
        let e = k.cham("nghỉ thai sản", &doan(TOI_DA_DOAN + 1));
        assert!(format!("{:#}", e.expect_err("quá nhiều")).contains("400"));
        let e = khach(&url, "sai", 5000).cham("nghỉ thai sản", &doan(1));
        assert!(format!("{:#}", e.expect_err("sai token")).contains("401"));
    }

    #[test]
    fn mo_hinh_loi_ba_lan_thi_nghi() {
        let dem = Arc::new(AtomicUsize::new(0));
        let d2 = dem.clone();
        let url = dich_vu(Box::new(move |_, _| {
            d2.fetch_add(1, Ordering::SeqCst);
            bail!("hỏng")
        }));
        let k = khach(&url, "bi-mat", 5000);
        for _ in 0..5 {
            assert!(k.cham("q", &doan(2)).is_err());
        }
        assert_eq!(dem.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn diem_khong_phai_so_hoac_qua_han_thi_loi() {
        let url = dich_vu(Box::new(|q, d| {
            if q == "cham" {
                std::thread::sleep(Duration::from_millis(600));
            }
            Ok(vec![f32::NAN; d.len()])
        }));
        assert!(khach(&url, "bi-mat", 5000).cham("q", &doan(2)).is_err());
        let e = khach(&url, "bi-mat", 150).cham("cham", &doan(1));
        assert!(format!("{:#}", e.expect_err("quá hạn")).contains("quá hạn"));
    }
}
