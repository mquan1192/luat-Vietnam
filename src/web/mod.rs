//! Web tra cứu: axum + Tantivy, HTML dựng ở máy chủ.

pub mod html;
pub mod search;

use crate::store::Manifest;
use anyhow::{Context, Result};
use axum::extract::{Path as AxPath, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone, Deserialize)]
pub struct CatItem {
    pub id: String,
    pub so_ky_hieu: String,
    pub loai: String,
    pub co_quan: String,
    pub ngay_ban_hanh: Option<NaiveDate>,
    #[allow(dead_code)]
    pub ngay_hieu_luc: Option<NaiveDate>,
    pub trich_yeu: String,
    pub so_dieu: usize,
    /// URL trang nguồn của văn bản.
    #[serde(default)]
    pub nguon: String,
    /// Tên nguồn (vd. "Công báo", "vanban.chinhphu.vn"). Danh mục cũ chưa có trường này.
    #[serde(default)]
    pub nguon_ten: Option<String>,
}

impl CatItem {
    pub fn nam(&self) -> String {
        self.ngay_ban_hanh
            .map(|d| d.format("%Y").to_string())
            .unwrap_or_default()
    }
}

#[derive(Deserialize)]
struct Catalog {
    van_ban: Vec<CatItem>,
}

pub struct App {
    pub data_root: PathBuf,
    /// Tiền tố đường dẫn khi chạy sau reverse proxy, vd. "/luat".
    pub base: String,
    /// Gốc URL kho bản gốc (vd. R2 có tên miền riêng). Không đặt = trỏ về URL của nguồn.
    pub goc_base: Option<String>,
    pub as_of: Option<DateTime<Utc>>,
    pub catalog: Vec<CatItem>,
    pub ids: HashSet<String>,
    /// Vị trí của mỗi văn bản trong `catalog`, để gắn nguồn vào từng kết quả tìm.
    pub by_id: HashMap<String, usize>,
    pub loai_counts: Vec<(String, usize)>,
    pub years: Vec<String>,
    pub search: search::Search,
}

pub struct Config {
    pub data_root: PathBuf,
    pub index_dir: PathBuf,
    pub base: String,
    pub goc_base: Option<String>,
}

impl App {
    pub fn load(cfg: Config) -> Result<Self> {
        let cat_path = cfg.data_root.join("data/catalog.json");
        let mut cat: Catalog = serde_json::from_slice(
            &std::fs::read(&cat_path).with_context(|| format!("đọc {}", cat_path.display()))?,
        )?;
        // Gói Thông tư, Quyết định (goi/, tải từ GitHub Releases): có thì gộp vào danh mục.
        let goi_cat = cfg
            .data_root
            .join(crate::build::GOI_DIR)
            .join("data/catalog.json");
        if let Ok(b) = std::fs::read(&goi_cat) {
            let g: Catalog =
                serde_json::from_slice(&b).with_context(|| format!("đọc {}", goi_cat.display()))?;
            eprintln!("Gói dữ liệu: {} văn bản.", g.van_ban.len());
            cat.van_ban.extend(g.van_ban);
            cat.van_ban.sort_by(|a, b| {
                b.ngay_ban_hanh
                    .cmp(&a.ngay_ban_hanh)
                    .then(a.so_ky_hieu.cmp(&b.so_ky_hieu))
            });
        }
        let manifest: Manifest = std::fs::read(cfg.data_root.join("data/manifest.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let as_of = crate::build::as_of(&manifest);
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for c in &cat.van_ban {
            *counts.entry(c.loai.clone()).or_default() += 1;
        }
        let mut loai_counts: Vec<(String, usize)> = counts.into_iter().collect();
        loai_counts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut years: Vec<String> = cat
            .van_ban
            .iter()
            .map(|c| c.nam())
            .filter(|y| !y.is_empty())
            .collect();
        years.sort();
        years.dedup();
        years.reverse();
        let id_list: Vec<String> = cat.van_ban.iter().map(|c| c.id.clone()).collect();
        let t = std::time::Instant::now();
        let search = search::Search::open_or_build(&cfg.data_root, &cfg.index_dir, &id_list)?;
        eprintln!(
            "Chỉ mục sẵn sàng sau {:.1}s ({} văn bản).",
            t.elapsed().as_secs_f32(),
            id_list.len()
        );
        let base = cfg.base.trim_end_matches('/').to_string();
        Ok(App {
            data_root: cfg.data_root,
            base,
            goc_base: cfg.goc_base,
            as_of,
            ids: id_list.into_iter().collect(),
            by_id: cat
                .van_ban
                .iter()
                .enumerate()
                .map(|(i, c)| (c.id.clone(), i))
                .collect(),
            catalog: cat.van_ban,
            loai_counts,
            years,
            search,
        })
    }
}

type St = State<Arc<App>>;

#[derive(Deserialize, Default)]
struct ListQ {
    #[serde(default)]
    q: String,
    #[serde(default)]
    loai: String,
    #[serde(default)]
    nam: String,
    /// Thứ tự trong danh mục: "" mới trước, "cu", "ten".
    #[serde(default)]
    sx: String,
    /// Kiểu hiển thị danh mục: "" thẻ, "bang".
    #[serde(default)]
    kieu: String,
    /// Số văn bản mỗi trang của danh mục.
    #[serde(default)]
    moi: Option<usize>,
    #[serde(default)]
    trang: Option<usize>,
}

const PER_PAGE: usize = 20;

async fn home(State(app): St) -> Html<String> {
    Html(html::home(&app))
}

async fn danh_muc(State(app): St, Query(q): Query<ListQ>) -> Html<String> {
    let page = q.trang.unwrap_or(1).max(1) - 1;
    Html(html::danh_muc(
        &app,
        &html::ListParams {
            loai: &q.loai,
            nam: &q.nam,
            q: &q.q,
            sx: &q.sx,
            kieu: &q.kieu,
            per: match q.moi {
                Some(20) => 20,
                Some(100) => 100,
                _ => html::PER_DEFAULT,
            },
            page,
        },
    ))
}

async fn tong_hop(State(app): St) -> Html<String> {
    Html(html::tong_hop(&app))
}

/// Tìm theo đúng số hiệu (vd. 45/2013/QH13) thì mở thẳng văn bản.
fn exact_so(app: &App, q: &str) -> Option<String> {
    let k = q.trim().to_uppercase();
    if !k.contains('/') {
        return None;
    }
    let hits: Vec<&CatItem> = app
        .catalog
        .iter()
        .filter(|c| c.so_ky_hieu.to_uppercase() == k)
        .collect();
    (hits.len() == 1).then(|| hits[0].id.clone())
}

async fn tim(State(app): St, Query(q): Query<ListQ>) -> Response {
    let query = q.q.trim().to_string();
    if query.is_empty() {
        return axum::response::Redirect::to(&format!("{}/", app.base)).into_response();
    }
    if let Some(id) = exact_so(&app, &query) {
        return axum::response::Redirect::to(&format!("{}/van-ban/{id}", app.base)).into_response();
    }
    let page = q.trang.unwrap_or(1).clamp(1, 50) - 1;
    let app2 = app.clone();
    let (loai, nam) = (q.loai.clone(), q.nam.clone());
    let qq = query.clone();
    // Tìm kiếm là việc tính toán: chạy ngoài luồng async.
    let r = tokio::task::spawn_blocking(move || {
        app2.search
            .search(&qq, Some(&loai), Some(&nam), page * PER_PAGE, PER_PAGE)
    })
    .await;
    match r {
        Ok(Ok(res)) => Html(html::results(
            &app, &query, &q.loai, &q.nam, page, &res, PER_PAGE,
        ))
        .into_response(),
        Ok(Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Lỗi tìm kiếm: {e:#}"),
        )
            .into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Lỗi: {e}")).into_response(),
    }
}

async fn van_ban(State(app): St, AxPath(id): AxPath<String>) -> Response {
    // Chỉ nhận mã có trong danh mục: chặn đọc file ngoài data/.
    if !app.ids.contains(&id) {
        return (StatusCode::NOT_FOUND, Html(html::not_found(&app))).into_response();
    }
    let root = app.data_root.clone();
    match tokio::task::spawn_blocking(move || search::load_doc(&root, &id)).await {
        Ok(Ok(d)) => Html(html::van_ban(&app, &d)).into_response(),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, "Không đọc được văn bản").into_response(),
    }
}

pub(crate) const STYLE_CSS: &str = include_str!("style.css");
pub(crate) const APP_JS: &str = include_str!("app.js");
/// Logo động (SVG tự chạy khi nhúng bằng thẻ ảnh); trang nhà cũng lấy file này cho thẻ dẫn.
/// Phát ở /static/logo.svg, không kèm mã phiên bản nên chỉ cache 1 ngày (không dùng CACHE_LONG).
pub(crate) const LOGO_SVG: &str = include_str!("logo.svg");

macro_rules! fonts {
    ($($name:literal),* $(,)?) => {
        /// Font tự lưu (giấy phép OFL), nhúng vào file chạy để không gọi máy chủ ngoài.
        const FONTS: &[(&str, &[u8])] = &[$(($name, include_bytes!(concat!("fonts/", $name)))),*];
    };
}
fonts!(
    "be-vietnam-pro-vietnamese-400-normal.woff2",
    "be-vietnam-pro-latin-400-normal.woff2",
    "be-vietnam-pro-vietnamese-500-normal.woff2",
    "be-vietnam-pro-latin-500-normal.woff2",
    "be-vietnam-pro-vietnamese-600-normal.woff2",
    "be-vietnam-pro-latin-600-normal.woff2",
    "be-vietnam-pro-vietnamese-700-normal.woff2",
    "be-vietnam-pro-latin-700-normal.woff2",
    "source-serif-4-vietnamese-wght-normal.woff2",
    "source-serif-4-latin-wght-normal.woff2",
);

// CSS và JS mang mã phiên bản trên URL (xem html::asset_v) nên trình duyệt được giữ lâu.
const CACHE_LONG: &str = "public, max-age=31536000, immutable";

async fn style() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, CACHE_LONG),
        ],
        STYLE_CSS,
    )
        .into_response()
}

async fn logo() -> Response {
    (
        [
            (header::CONTENT_TYPE, "image/svg+xml"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        LOGO_SVG,
    )
        .into_response()
}

async fn app_js() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, CACHE_LONG),
        ],
        APP_JS,
    )
        .into_response()
}

async fn font(AxPath(name): AxPath<String>) -> Response {
    match FONTS.iter().find(|(n, _)| *n == name) {
        Some((_, bytes)) => (
            [
                (header::CONTENT_TYPE, "font/woff2"),
                (header::CACHE_CONTROL, CACHE_LONG),
            ],
            *bytes,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn healthz() -> &'static str {
    "ok"
}

async fn not_found(State(app): St) -> Response {
    (StatusCode::NOT_FOUND, Html(html::not_found(&app))).into_response()
}

pub fn router(app: Arc<App>) -> Router {
    let inner = Router::new()
        .route("/", get(home))
        .route("/tim", get(tim))
        .route("/danh-muc", get(danh_muc))
        .route("/tong-hop", get(tong_hop))
        .route("/van-ban/{id}", get(van_ban))
        .route("/static/style.css", get(style))
        .route("/static/app.js", get(app_js))
        .route("/static/logo.svg", get(logo))
        .route("/static/fonts/{name}", get(font))
        .route("/healthz", get(healthz))
        .fallback(not_found)
        .with_state(app.clone());
    let r = if app.base.is_empty() {
        inner
    } else {
        // nest() không khớp "/luat/" (có gạch cuối) nên thêm riêng: liên kết về trang chủ dùng dạng này.
        Router::new()
            .route(&format!("{}/", app.base), get(home).with_state(app.clone()))
            .nest(&app.base, inner)
    };
    r.layer(tower_http::compression::CompressionLayer::new())
}
