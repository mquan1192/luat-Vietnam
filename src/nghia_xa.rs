//! Nhúng câu hỏi qua dịch vụ embedding dùng chung của QHome (qai-embed, chạy ở LXC `ai`).
//!
//! Hợp đồng: repo `qhome-network`, `contracts/ai-api.md`. Dịch vụ dùng đúng mô hình và cách tính
//! của `crate::nghia`, nên vectơ nó trả so được với kho vectơ đã lưu. Mô-đun này giữ bốn quy ước
//! của hợp đồng:
//!
//! 1. Khớp mô hình: so `model`, `revision`, `pooling`, số chiều, số token của dịch vụ với hằng số
//!    trong `crate::nghia`. Lệch thì thôi gọi hẳn, không trộn vectơ của hai mô hình.
//! 2. Hạn chờ ngắn: mỗi câu hỏi chờ tối đa 300 ms.
//! 3. Ngắt mạch: lỗi 3 lần liền thì nghỉ 30 giây rồi mới thử lại.
//! 4. Không ghi nội dung câu hỏi vào log.
//!
//! Khi hàm trả lỗi, bên gọi tự lùi về cách khác (mô hình tại chỗ hoặc chỉ tìm theo từ).

use crate::nghia::{CHIEU, MO_HINH, POOLING, REVISION, TOKEN_TOI_DA};
use anyhow::{anyhow, bail, Context, Result};
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Hạn chờ cho một câu hỏi (kể cả kết nối).
pub const HAN_CHO: Duration = Duration::from_millis(300);
/// Hạn chờ khi hỏi thông tin mô hình lúc khởi động (không nằm trong lượt phục vụ nào).
pub const HAN_CHO_KIEM: Duration = Duration::from_secs(2);
/// Lỗi liền chừng này lần thì ngắt mạch.
pub const LOI_LIEN: u32 = 3;
/// Thời gian nghỉ sau khi ngắt mạch.
pub const NGHI: Duration = Duration::from_secs(30);

/// Biến môi trường của sổ đăng ký trang QHome (`/etc/qhome/sites.env`, `/etc/qhome/qlaw.env`).
pub const BIEN_URL: &str = "QHOME_AI_EMBED_URL";
pub const BIEN_TOKEN: &str = "QHOME_AI_TOKEN";

/// Kết quả so mô hình của dịch vụ với mô hình của kho.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Khop {
    /// Chưa hỏi được dịch vụ (chưa gọi, hoặc dịch vụ chưa trả lời).
    ChuaKiem,
    Khop,
    Lech,
}

const CHUA_KIEM: u8 = 0;
const KHOP: u8 = 1;
const LECH: u8 = 2;

/// Địa chỉ và token của dịch vụ. `Debug` không in token.
#[derive(Clone)]
pub struct CauHinh {
    /// Gốc API kiểu OpenAI, vd. `http://ai.lan:8100/embed/v1`.
    pub url: String,
    pub token: String,
}

impl std::fmt::Debug for CauHinh {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CauHinh")
            .field("url", &self.url)
            .field("token", &"***")
            .finish()
    }
}

impl CauHinh {
    /// Ghép cấu hình từ địa chỉ và token; thiếu một trong hai, hoặc địa chỉ không phải http(s),
    /// thì không dùng dịch vụ.
    pub fn tu(url: Option<String>, token: Option<String>) -> Option<CauHinh> {
        let url = url?.trim().trim_end_matches('/').to_string();
        let token = token?.trim().to_string();
        if token.is_empty() || !(url.starts_with("http://") || url.starts_with("https://")) {
            return None;
        }
        Some(CauHinh { url, token })
    }
}

/// Ngắt mạch của một dịch vụ: lỗi `LOI_LIEN` lần liền thì nghỉ một lúc rồi mới gọi lại.
pub(crate) struct NgatMach {
    ten: &'static str,
    nghi: Duration,
    loi_lien: AtomicU32,
    nghi_den: Mutex<Option<Instant>>,
}

impl NgatMach {
    pub(crate) fn moi(ten: &'static str, nghi: Duration) -> Self {
        NgatMach {
            ten,
            nghi,
            loi_lien: AtomicU32::new(0),
            nghi_den: Mutex::new(None),
        }
    }

    /// Đang trong thời gian nghỉ sau khi ngắt mạch?
    pub(crate) fn dang_nghi(&self) -> bool {
        let Ok(mut den) = self.nghi_den.lock() else {
            return false;
        };
        match *den {
            Some(t) if Instant::now() < t => true,
            Some(_) => {
                *den = None;
                false
            }
            None => false,
        }
    }

    pub(crate) fn ghi_tot(&self) {
        self.loi_lien.store(0, Ordering::Relaxed);
    }

    pub(crate) fn ghi_loi(&self) {
        let n = self.loi_lien.fetch_add(1, Ordering::Relaxed) + 1;
        if n >= LOI_LIEN {
            if let Ok(mut den) = self.nghi_den.lock() {
                if den.is_none() {
                    eprintln!(
                        "{}: lỗi {n} lần liền, nghỉ {} giây rồi thử lại.",
                        self.ten,
                        self.nghi.as_secs()
                    );
                }
                *den = Some(Instant::now() + self.nghi);
            }
        }
    }
}

/// Máy khách của qai-embed, dùng chung giữa các luồng tìm kiếm.
pub struct NhungXa {
    cfg: CauHinh,
    http: reqwest::blocking::Client,
    khop: AtomicU8,
    mach: NgatMach,
}

impl NhungXa {
    pub fn mo(cfg: CauHinh) -> Result<Self> {
        Self::mo_voi(cfg, HAN_CHO, NGHI)
    }

    /// Như `mo`, cho phép đổi hạn chờ và thời gian nghỉ (kiểm thử).
    pub fn mo_voi(cfg: CauHinh, han_cho: Duration, nghi: Duration) -> Result<Self> {
        let http = reqwest::blocking::Client::builder()
            .timeout(han_cho)
            .connect_timeout(han_cho)
            .user_agent(concat!("luat-web/", env!("CARGO_PKG_VERSION")))
            .build()
            .context("tạo máy khách HTTP cho qai-embed")?;
        Ok(NhungXa {
            cfg,
            http,
            khop: AtomicU8::new(CHUA_KIEM),
            mach: NgatMach::moi("qai-embed", nghi),
        })
    }

    pub fn url(&self) -> &str {
        &self.cfg.url
    }

    pub fn khop(&self) -> Khop {
        match self.khop.load(Ordering::Relaxed) {
            KHOP => Khop::Khop,
            LECH => Khop::Lech,
            _ => Khop::ChuaKiem,
        }
    }

    /// Hỏi `/models` và so với mô hình của kho. Dịch vụ không trả lời: giữ `ChuaKiem` (lần gọi
    /// sau thử lại). `han_cho` riêng vì lúc khởi động được chờ lâu hơn một câu hỏi.
    pub fn kiem(&self, han_cho: Duration) -> Khop {
        if self.khop() == Khop::Lech {
            return Khop::Lech;
        }
        let r = self
            .http
            .get(format!("{}/models", self.cfg.url))
            .bearer_auth(&self.cfg.token)
            .timeout(han_cho)
            .send()
            .map_err(|e| anyhow!("{}", mo_ta_loi(&e)))
            .and_then(doc_json);
        match r {
            Ok(v) => {
                let ds = v["data"].as_array().cloned().unwrap_or_default();
                let mo_ta = ds
                    .iter()
                    .find(|m| m["id"] == MO_HINH)
                    .or_else(|| ds.first())
                    .cloned()
                    .unwrap_or(serde_json::Value::Null);
                match lech(&mo_ta, "id") {
                    None => self.khop.store(KHOP, Ordering::Relaxed),
                    Some(vi_sao) => self.danh_dau_lech(&vi_sao),
                }
            }
            Err(e) => eprintln!("qai-embed: chưa hỏi được thông tin mô hình ({e:#})."),
        }
        self.khop()
    }

    fn danh_dau_lech(&self, vi_sao: &str) {
        if self.khop.swap(LECH, Ordering::Relaxed) != LECH {
            eprintln!(
                "qai-embed: mô hình của dịch vụ lệch với kho vectơ ({vi_sao}); thôi gọi dịch vụ."
            );
        }
    }

    /// Vectơ đơn vị `CHIEU` chiều của câu hỏi. Lỗi khi dịch vụ lệch mô hình, đang nghỉ sau ngắt
    /// mạch, quá hạn chờ hoặc trả lời sai khuôn.
    pub fn nhung_cau_hoi(&self, q: &str) -> Result<Vec<f32>> {
        if self.khop() == Khop::Lech {
            bail!("qai-embed lệch mô hình với kho vectơ");
        }
        if self.mach.dang_nghi() {
            bail!("qai-embed đang nghỉ sau khi lỗi liên tiếp");
        }
        match self.goi(q) {
            Ok(v) => {
                self.mach.ghi_tot();
                Ok(v)
            }
            Err(e) => {
                // Lệch mô hình là lỗi cấu hình, không phải dịch vụ chập chờn: không tính ngắt mạch.
                if self.khop() != Khop::Lech {
                    self.mach.ghi_loi();
                }
                Err(e)
            }
        }
    }

    fn goi(&self, q: &str) -> Result<Vec<f32>> {
        let than = serde_json::to_vec(&serde_json::json!({"input": q, "input_type": "query"}))?;
        let v = self
            .http
            .post(format!("{}/embeddings", self.cfg.url))
            .bearer_auth(&self.cfg.token)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(than)
            .send()
            .map_err(|e| anyhow!("{}", mo_ta_loi(&e)))
            .and_then(doc_json)?;
        // Mỗi phản hồi tự khai mô hình: so luôn, phòng khi dịch vụ đổi bản trong lúc trang đang chạy.
        if let Some(vi_sao) = lech(&v, "model") {
            self.danh_dau_lech(&vi_sao);
            bail!("qai-embed lệch mô hình với kho vectơ");
        }
        self.khop.store(KHOP, Ordering::Relaxed);
        let so = v["data"][0]["embedding"]
            .as_array()
            .ok_or_else(|| anyhow!("phản hồi của qai-embed thiếu data[0].embedding"))?;
        if so.len() != CHIEU {
            bail!("qai-embed trả vectơ {} chiều, cần {CHIEU}", so.len());
        }
        let vec: Vec<f32> = so
            .iter()
            .map(|x| x.as_f64().map(|x| x as f32))
            .collect::<Option<_>>()
            .ok_or_else(|| anyhow!("vectơ của qai-embed có phần tử không phải số"))?;
        let dai = vec.iter().map(|x| x * x).sum::<f32>().sqrt();
        if !(0.99..=1.01).contains(&dai) {
            bail!("qai-embed trả vectơ không phải vectơ đơn vị (độ dài {dai:.3})");
        }
        Ok(vec)
    }
}

/// Mô tả lỗi mạng; không kèm nội dung câu hỏi (câu hỏi nằm trong thân yêu cầu, không ở địa chỉ).
fn mo_ta_loi(e: &reqwest::Error) -> String {
    if e.is_timeout() {
        "qai-embed quá hạn chờ".into()
    } else if e.is_connect() {
        "không kết nối được qai-embed".into()
    } else {
        format!("lỗi khi gọi qai-embed: {e}")
    }
}

fn doc_json(r: reqwest::blocking::Response) -> Result<serde_json::Value> {
    let ma = r.status();
    if !ma.is_success() {
        bail!("qai-embed trả mã {}", ma.as_u16());
    }
    let than = r
        .bytes()
        .map_err(|e| anyhow!("{}", mo_ta_loi(&e)))
        .context("đọc phản hồi")?;
    serde_json::from_slice(&than).context("phản hồi của qai-embed không phải JSON")
}

/// So mô tả mô hình (một mục của `/models`, hoặc một phản hồi `/embeddings`) với mô hình của kho.
/// `khoa_ten` là khóa chứa tên mô hình (`id` ở `/models`, `model` ở `/embeddings`). Khớp thì trả
/// None, lệch thì trả lý do.
fn lech(v: &serde_json::Value, khoa_ten: &str) -> Option<String> {
    let chuoi = |k: &str| v[k].as_str().unwrap_or("(thiếu)").to_string();
    let so = |k: &str| v[k].as_u64();
    if v[khoa_ten] != MO_HINH {
        return Some(format!("model {} khác {MO_HINH}", chuoi(khoa_ten)));
    }
    if v["revision"] != REVISION {
        return Some(format!("revision {} khác {REVISION}", chuoi("revision")));
    }
    if v["pooling"] != POOLING {
        return Some(format!("pooling {} khác {POOLING}", chuoi("pooling")));
    }
    if so("dimensions") != Some(CHIEU as u64) {
        return Some(format!("số chiều {:?} khác {CHIEU}", so("dimensions")));
    }
    if so("max_tokens") != Some(TOKEN_TOI_DA as u64) {
        return Some(format!(
            "số token {:?} khác {TOKEN_TOI_DA}",
            so("max_tokens")
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::atomic::AtomicUsize;
    use std::sync::Arc;

    /// Cách máy chủ giả trả lời.
    #[derive(Clone, Copy, PartialEq)]
    enum Kieu {
        Dung,
        SaiRevision,
        Loi500,
        Cham,
        SaiRevisionKhiNhung,
    }

    struct MayGia {
        url: String,
        /// Số yêu cầu `/embeddings` đã nhận.
        so_nhung: Arc<AtomicUsize>,
        kieu: Arc<Mutex<Kieu>>,
        /// Thân yêu cầu `/embeddings` cuối cùng và header Authorization của nó.
        cuoi: Arc<Mutex<(String, String)>>,
    }

    fn mo_ta(revision: &str, khoa_ten: &str) -> serde_json::Value {
        serde_json::json!({
            khoa_ten: MO_HINH, "revision": revision, "pooling": POOLING,
            "dimensions": CHIEU, "max_tokens": TOKEN_TOI_DA,
        })
    }

    fn may_gia(kieu: Kieu) -> MayGia {
        let l = TcpListener::bind("127.0.0.1:0").expect("mở cổng");
        let url = format!("http://{}/embed/v1", l.local_addr().expect("địa chỉ"));
        let so_nhung = Arc::new(AtomicUsize::new(0));
        let kieu = Arc::new(Mutex::new(kieu));
        let cuoi = Arc::new(Mutex::new((String::new(), String::new())));
        let (dem, k, c) = (so_nhung.clone(), kieu.clone(), cuoi.clone());
        std::thread::spawn(move || {
            for s in l.incoming() {
                let Ok(mut s) = s else { continue };
                let mut r = BufReader::new(s.try_clone().expect("nhân bản"));
                let mut dong = String::new();
                if r.read_line(&mut dong).is_err() {
                    continue;
                }
                let (mut dai, mut auth) = (0usize, String::new());
                loop {
                    let mut h = String::new();
                    if r.read_line(&mut h).unwrap_or(0) == 0 || h == "\r\n" {
                        break;
                    }
                    let thuong = h.to_ascii_lowercase();
                    if let Some(x) = thuong.strip_prefix("content-length:") {
                        dai = x.trim().parse().unwrap_or(0);
                    }
                    if thuong.starts_with("authorization:") {
                        auth = h["authorization:".len()..].trim().to_string();
                    }
                }
                let mut than = vec![0u8; dai];
                let _ = r.read_exact(&mut than);
                let kieu = *k.lock().expect("khóa");
                let (ma, tra) = if auth != "Bearer bi-mat" {
                    (401, serde_json::json!({"error": {"message": "sai token"}}))
                } else if dong.starts_with("GET /embed/v1/models") {
                    let rev = if kieu == Kieu::SaiRevision {
                        "khac"
                    } else {
                        REVISION
                    };
                    (
                        200,
                        serde_json::json!({"object": "list", "data": [mo_ta(rev, "id")]}),
                    )
                } else if dong.starts_with("POST /embed/v1/embeddings") {
                    dem.fetch_add(1, Ordering::SeqCst);
                    *c.lock().expect("khóa") =
                        (String::from_utf8_lossy(&than).into_owned(), auth.clone());
                    match kieu {
                        Kieu::Loi500 => (500, serde_json::json!({"error": {"message": "hỏng"}})),
                        _ => {
                            if kieu == Kieu::Cham {
                                std::thread::sleep(Duration::from_millis(400));
                            }
                            let rev = if kieu == Kieu::SaiRevisionKhiNhung {
                                "khac"
                            } else {
                                REVISION
                            };
                            let mut v = vec![0.0f32; CHIEU];
                            v[0] = 0.6;
                            v[1] = 0.8;
                            let mut tra = mo_ta(rev, "model");
                            tra["data"] = serde_json::json!([{"index": 0, "embedding": v}]);
                            (200, tra)
                        }
                    }
                } else {
                    (404, serde_json::json!({"error": {"message": "không có"}}))
                };
                let than = tra.to_string();
                let _ = write!(
                    s,
                    "HTTP/1.1 {ma} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{than}",
                    than.len()
                );
            }
        });
        MayGia {
            url,
            so_nhung,
            kieu,
            cuoi,
        }
    }

    fn khach(m: &MayGia, han_cho_ms: u64, nghi_ms: u64) -> NhungXa {
        let cfg =
            CauHinh::tu(Some(format!("{}/", m.url)), Some(" bi-mat ".into())).expect("cấu hình");
        NhungXa::mo_voi(
            cfg,
            Duration::from_millis(han_cho_ms),
            Duration::from_millis(nghi_ms),
        )
        .expect("máy khách")
    }

    #[test]
    fn cau_hinh_can_du_dia_chi_va_token() {
        let s = |x: &str| Some(x.to_string());
        assert!(CauHinh::tu(s("http://ai.lan:8100/embed/v1"), None).is_none());
        assert!(CauHinh::tu(None, s("t")).is_none());
        assert!(CauHinh::tu(s("http://ai.lan:8100/embed/v1"), s("  ")).is_none());
        assert!(CauHinh::tu(s("ai.lan:8100"), s("t")).is_none());
        let c = CauHinh::tu(s(" http://ai.lan:8100/embed/v1/ "), s("t")).expect("đủ");
        assert_eq!(c.url, "http://ai.lan:8100/embed/v1");
        assert!(!format!("{c:?}").contains("\"t\""), "Debug không in token");
    }

    #[test]
    fn khop_mo_hinh_roi_nhung() {
        let m = may_gia(Kieu::Dung);
        let k = khach(&m, 1000, 30_000);
        assert_eq!(k.khop(), Khop::ChuaKiem);
        assert_eq!(k.kiem(Duration::from_secs(1)), Khop::Khop);
        let v = k.nhung_cau_hoi("cách tính lương hưu").expect("vectơ");
        assert_eq!(v.len(), CHIEU);
        assert!((v[0] - 0.6).abs() < 1e-6 && (v[1] - 0.8).abs() < 1e-6);
        let (than, auth) = m.cuoi.lock().expect("khóa").clone();
        assert_eq!(auth, "Bearer bi-mat");
        let than: serde_json::Value = serde_json::from_str(&than).expect("json");
        assert_eq!(than["input"], "cách tính lương hưu");
        assert_eq!(than["input_type"], "query");
    }

    #[test]
    fn lech_mo_hinh_thi_khong_goi_nua() {
        let m = may_gia(Kieu::SaiRevision);
        let k = khach(&m, 1000, 30_000);
        assert_eq!(k.kiem(Duration::from_secs(1)), Khop::Lech);
        assert!(k.nhung_cau_hoi("x").is_err());
        assert_eq!(
            m.so_nhung.load(Ordering::SeqCst),
            0,
            "lệch thì không gửi câu hỏi"
        );
        // Dịch vụ có sửa lại thì cũng phải khởi động lại trang mới dùng tiếp.
        *m.kieu.lock().expect("khóa") = Kieu::Dung;
        assert_eq!(k.kiem(Duration::from_secs(1)), Khop::Lech);
    }

    #[test]
    fn phan_hoi_khai_mo_hinh_khac_thi_danh_dau_lech() {
        let m = may_gia(Kieu::SaiRevisionKhiNhung);
        let k = khach(&m, 1000, 30_000);
        assert_eq!(k.kiem(Duration::from_secs(1)), Khop::Khop);
        assert!(k.nhung_cau_hoi("x").is_err());
        assert_eq!(k.khop(), Khop::Lech);
        assert!(k.nhung_cau_hoi("x").is_err());
        assert_eq!(m.so_nhung.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn qua_han_cho_thi_bao_loi_som() {
        let m = may_gia(Kieu::Cham);
        let k = khach(&m, 100, 30_000);
        let t = Instant::now();
        let e = k.nhung_cau_hoi("x").expect_err("quá hạn");
        assert!(
            t.elapsed() < Duration::from_millis(350),
            "chờ {:?}",
            t.elapsed()
        );
        assert!(format!("{e:#}").contains("quá hạn"), "{e:#}");
    }

    #[test]
    fn loi_ba_lan_thi_nghi_roi_thu_lai() {
        let m = may_gia(Kieu::Loi500);
        let k = khach(&m, 1000, 300);
        for _ in 0..3 {
            assert!(k.nhung_cau_hoi("x").is_err());
        }
        assert_eq!(m.so_nhung.load(Ordering::SeqCst), 3);
        // Đang nghỉ: không gọi dịch vụ.
        for _ in 0..5 {
            assert!(k.nhung_cau_hoi("x").is_err());
        }
        assert_eq!(m.so_nhung.load(Ordering::SeqCst), 3);
        // Hết nghỉ, dịch vụ đã khỏe lại: gọi được và xóa bộ đếm lỗi.
        *m.kieu.lock().expect("khóa") = Kieu::Dung;
        std::thread::sleep(Duration::from_millis(350));
        assert!(k.nhung_cau_hoi("x").is_ok());
        assert_eq!(m.so_nhung.load(Ordering::SeqCst), 4);
        *m.kieu.lock().expect("khóa") = Kieu::Loi500;
        assert!(k.nhung_cau_hoi("x").is_err());
        assert!(k.nhung_cau_hoi("x").is_err());
        assert_eq!(
            m.so_nhung.load(Ordering::SeqCst),
            6,
            "chưa đủ 3 lỗi liền thì vẫn gọi"
        );
    }

    #[test]
    fn dich_vu_tat_thi_chua_kiem_va_bao_loi() {
        // Cổng vừa đóng: không ai nghe.
        let cong = {
            let l = TcpListener::bind("127.0.0.1:0").expect("mở cổng");
            l.local_addr().expect("địa chỉ").port()
        };
        let cfg = CauHinh::tu(
            Some(format!("http://127.0.0.1:{cong}/embed/v1")),
            Some("bi-mat".into()),
        )
        .expect("cấu hình");
        let k = NhungXa::mo_voi(cfg, Duration::from_millis(200), Duration::from_secs(30))
            .expect("máy khách");
        assert_eq!(k.kiem(Duration::from_millis(200)), Khop::ChuaKiem);
        assert!(k.nhung_cau_hoi("x").is_err());
    }
}
