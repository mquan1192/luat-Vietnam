//! Sổ ghi theo tài khoản: ghi chú và cờ của người đã đăng nhập qua `id.qhome.cloud`.
//!
//! - Tắt khi thiếu cấu hình `QID_*`: trang chạy y như không có tài khoản, sổ nằm trong trình duyệt.
//! - Mỗi người một file `<thư mục sổ>/nguoi/<sub>.json`, chép riêng mỗi ngày vào `chep/<ngày>/`.
//! - Mục trong sổ nhận ra điều luật bằng số hiệu, ngày, loại văn bản và số điều, không bằng địa chỉ
//!   trang: mã văn bản đổi khi đổi nguồn thì ghi chú vẫn về đúng chỗ. Điều không còn trong kho thì
//!   mục vẫn giữ nguyên, chỉ không có đường dẫn.
//! - Ghi chú không vào nhật ký, không vào máy tìm, không gửi cho dịch vụ AI.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use anyhow::{Context, Result};
use axum::extract::{DefaultBodyLimit, FromRef, Path as AxPath, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, put};
use axum::{Json, Router};
use chrono::NaiveDate;
use qid_client::{Access, Config as QidConfig, Qid, User};
use serde::{Deserialize, Serialize};

use super::{html, App, CatItem};

/// Số mục nhiều nhất trong sổ của một người.
pub const TOI_DA_MUC: usize = 1000;
/// Số chữ nhiều nhất của một ghi chú.
pub const TOI_DA_GHI_CHU: usize = 10_000;
/// Cỡ file sổ lớn nhất của một người.
const TOI_DA_FILE: usize = 4 * 1024 * 1024;
/// Số bản chép hằng ngày được giữ.
const SO_BAN_CHEP: usize = 7;
/// Nằm giữa hai ghi chú khi phải giữ cả hai.
const NGAN: &str = "\n\n---\n\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Co {
    QuanTrong,
    DocLai,
    ApDung,
}

/// Một mục như lưu trong file.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Muc {
    khoa: u64,
    /// Tăng mỗi lần sửa: máy đang giữ bản cũ thì không ghi đè được.
    ban: u64,
    /// Số hiệu, ngày ban hành, loại của văn bản. Trống khi văn bản không có số hiệu.
    #[serde(default)]
    so: String,
    #[serde(default)]
    ngay: Option<NaiveDate>,
    #[serde(default)]
    loai: String,
    /// Mã văn bản lần cuối nhìn thấy; dùng khi số hiệu không đủ để nhận ra.
    ma: String,
    /// Neo của điều trong trang văn bản (`dieu-5`); trống = cả văn bản.
    #[serde(default)]
    neo: String,
    #[serde(default)]
    dieu: String,
    title: String,
    vb: String,
    #[serde(default)]
    q: String,
    #[serde(default)]
    snip: String,
    #[serde(default)]
    note: String,
    #[serde(default)]
    co: BTreeSet<Co>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct So {
    /// Số khóa đã cấp; không dùng lại khóa của mục đã xóa.
    cap: u64,
    muc: Vec<Muc>,
}

/// Mục trả về trình duyệt, kèm đường dẫn hiện thời.
#[derive(Debug, Serialize)]
struct MucRa<'a> {
    khoa: u64,
    ban: u64,
    /// None = không tìm thấy điều này trong kho nữa.
    url: Option<String>,
    dieu: &'a str,
    title: &'a str,
    vb: &'a str,
    q: &'a str,
    snip: &'a str,
    note: &'a str,
    co: &'a BTreeSet<Co>,
}

/// Mục trình duyệt gửi lên để thêm: cùng dạng với sổ trong trình duyệt của khách.
#[derive(Debug, Deserialize)]
struct Them {
    url: String,
    #[serde(default)]
    dieu: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    vb: String,
    #[serde(default)]
    q: String,
    #[serde(default)]
    snip: String,
    #[serde(default)]
    note: String,
    #[serde(default)]
    co: BTreeSet<Co>,
}

#[derive(Debug, Deserialize)]
struct ThemVao {
    muc: Vec<Them>,
}

#[derive(Debug, Deserialize)]
struct Sua {
    ban: u64,
    note: String,
    co: BTreeSet<Co>,
}

#[derive(Debug, Deserialize)]
struct BanQ {
    ban: u64,
}

/// Vì sao một mục không vào sổ được.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Loi {
    /// Đường dẫn không trỏ tới văn bản nào trong kho.
    KhongRo,
    /// Ghi chú dài quá, hoặc hai ghi chú ghép lại thì dài quá.
    QuaDai,
    /// Sổ đã đủ mục hoặc đủ cỡ.
    Day,
}

fn cat(s: &str, toi_da: usize) -> String {
    s.chars().take(toi_da).collect()
}

fn dai_qua(s: &str) -> bool {
    s.chars().count() > TOI_DA_GHI_CHU
}

/// Ghép hai ghi chú, không mất chữ nào; ghi chú này đã nằm trong ghi chú kia thì không lặp lại.
fn ghep(a: &str, b: &str) -> String {
    let (x, y) = (a.trim(), b.trim());
    if x.contains(y) {
        a.to_string()
    } else if y.contains(x) {
        b.to_string()
    } else {
        format!("{x}{NGAN}{y}")
    }
}

/// Văn bản của một mục trong danh mục hiện thời.
fn tim_van_ban<'a>(app: &'a App, m: &Muc) -> Option<&'a CatItem> {
    let theo_ma = app.by_id.get(&m.ma).map(|&i| &app.catalog[i]);
    if m.so.is_empty() {
        return theo_ma;
    }
    let dung_so = |c: &&CatItem| crate::thieu::norm(&c.so_ky_hieu) == m.so;
    if let Some(c) = theo_ma.filter(dung_so) {
        return Some(c);
    }
    // Trùng số hiệu (luật và nghị quyết của Quốc hội, các xã cùng số): cần thêm ngày và loại.
    let ds: Vec<&CatItem> = app
        .theo_so(&m.so)
        .iter()
        .map(|&i| &app.catalog[i])
        .collect();
    let mot = |v: Vec<&'a CatItem>| (v.len() == 1).then(|| v[0]);
    let cung = |c: &&&CatItem| c.ngay_ban_hanh == m.ngay && c.loai == m.loai;
    mot(ds.iter().filter(cung).copied().collect()).or_else(|| mot(ds))
}

/// Đường dẫn hiện thời của mục; None khi văn bản hoặc điều không còn.
fn duong_dan(app: &App, m: &Muc) -> Option<String> {
    let b = &app.base;
    if let Some(khoa) = m.ma.strip_prefix(NHAT) {
        return super::nhat::duong_dan_neo(app, khoa, &m.neo);
    }
    let c = tim_van_ban(app, m)?;
    if !m.neo.is_empty() && !app.search.co_neo(&c.id, &m.neo) {
        return None;
    }
    Some(match m.neo.as_str() {
        "" => format!("{b}/van-ban/{}", c.id),
        neo => format!("{b}/van-ban/{}#{neo}", c.id),
    })
}

/// Đầu mã của mục thuộc phần luật Nhật.
const NHAT: &str = "nhat/";

/// Dựng mục từ dữ liệu trình duyệt gửi. Số hiệu, ngày, loại lấy từ danh mục của máy chủ.
fn dung_muc(app: &App, t: Them) -> Result<Muc, Loi> {
    if dai_qua(&t.note) {
        return Err(Loi::QuaDai);
    }
    let duong = t.url.strip_prefix(&app.base).ok_or(Loi::KhongRo)?;
    let (duong, neo) = duong.split_once('#').unwrap_or((duong, ""));
    let duong = duong.split('?').next().unwrap_or("");
    let neo_dung = neo.len() <= 80
        && neo
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.'));
    if !neo_dung {
        return Err(Loi::KhongRo);
    }
    let mut m = Muc {
        khoa: 0,
        ban: 1,
        so: String::new(),
        ngay: None,
        loai: String::new(),
        ma: String::new(),
        neo: neo.to_string(),
        dieu: cat(&t.dieu, 40),
        title: cat(&t.title, 500),
        vb: cat(&t.vb, 1000),
        q: cat(&t.q, 300),
        snip: cat(&t.snip, 300),
        note: t.note,
        co: t.co,
    };
    if let Some(khoa) = duong.strip_prefix("/luat-nhat/") {
        m.ma = format!("{NHAT}{khoa}");
        return duong_dan(app, &m).map(|_| m).ok_or(Loi::KhongRo);
    }
    let id = duong.strip_prefix("/van-ban/").ok_or(Loi::KhongRo)?;
    let c = &app.catalog[*app.by_id.get(id).ok_or(Loi::KhongRo)?];
    m.so = crate::thieu::norm(&c.so_ky_hieu);
    m.ngay = c.ngay_ban_hanh;
    m.loai = c.loai.clone();
    m.ma = c.id.clone();
    Ok(m)
}

impl So {
    /// Hai mục cùng chỉ một điều (hoặc một văn bản).
    fn vi_tri(&self, app: &App, m: &Muc) -> Option<usize> {
        let ma = |x: &Muc| tim_van_ban(app, x).map(|c| c.id.clone());
        let ma_moi = ma(m).unwrap_or_else(|| m.ma.clone());
        self.muc
            .iter()
            .position(|x| x.neo == m.neo && ma(x).unwrap_or_else(|| x.ma.clone()) == ma_moi)
    }

    /// Thêm một mục; đã có thì giữ cả hai ghi chú và gộp cờ.
    fn them(&mut self, app: &App, m: Muc) -> Result<(), Loi> {
        if let Some(i) = self.vi_tri(app, &m) {
            let cu = &mut self.muc[i];
            let note = ghep(&cu.note, &m.note);
            if dai_qua(&note) {
                return Err(Loi::QuaDai);
            }
            let co: BTreeSet<Co> = cu.co.union(&m.co).copied().collect();
            if note != cu.note || co != cu.co {
                (cu.note, cu.co) = (note, co);
                cu.ban += 1;
            }
            return Ok(());
        }
        if self.muc.len() >= TOI_DA_MUC {
            return Err(Loi::Day);
        }
        self.cap += 1;
        self.muc.push(Muc {
            khoa: self.cap,
            ..m
        });
        Ok(())
    }

    fn ra<'a>(&'a self, app: &App) -> Vec<MucRa<'a>> {
        self.muc.iter().map(|m| muc_ra(app, m)).collect()
    }
}

fn muc_ra<'a>(app: &App, m: &'a Muc) -> MucRa<'a> {
    MucRa {
        khoa: m.khoa,
        ban: m.ban,
        url: duong_dan(app, m),
        dieu: &m.dieu,
        title: &m.title,
        vb: &m.vb,
        q: &m.q,
        snip: &m.snip,
        note: &m.note,
        co: &m.co,
    }
}

/// Nơi giữ sổ của mọi người trên đĩa.
pub struct Kho {
    goc: PathBuf,
    /// Đọc rồi ghi lại cả file nên mỗi lúc chỉ một lượt; file nhỏ, ít người dùng.
    khoa: Mutex<()>,
}

/// Sổ quá cỡ: không ghi, giữ bản cũ.
#[derive(Debug)]
struct QuaCo;

impl Kho {
    pub fn mo(goc: &Path) -> Result<Self> {
        for d in ["nguoi", "chep"] {
            let p = goc.join(d);
            fs::create_dir_all(&p).with_context(|| format!("tạo {}", p.display()))?;
        }
        rieng(goc)?;
        Ok(Self {
            goc: goc.to_path_buf(),
            khoa: Mutex::new(()),
        })
    }

    fn file(&self, sub: &str) -> Result<PathBuf> {
        // `sub` do nơi đăng nhập cấp; vẫn kiểm vì nó thành tên file.
        let dung = (1..=64).contains(&sub.len())
            && sub
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        anyhow::ensure!(dung, "mã người dùng không dùng làm tên file được");
        Ok(self.goc.join("nguoi").join(format!("{sub}.json")))
    }

    fn doc(p: &Path) -> Result<So> {
        match fs::read(p) {
            // File hỏng thì báo lỗi, không coi là sổ trống: ghi tiếp sẽ mất hết.
            Ok(b) => serde_json::from_slice(&b).context("file sổ hỏng"),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(So::default()),
            Err(e) => Err(e).context("đọc sổ"),
        }
    }

    fn xem<T>(&self, sub: &str, f: impl FnOnce(&So) -> T) -> Result<T> {
        let p = self.file(sub)?;
        let _g = self.khoa.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(f(&Self::doc(&p)?))
    }

    /// Sửa sổ rồi ghi xuống đĩa. `f` trả về cờ "có đổi": không đổi thì không ghi.
    fn sua<T>(&self, sub: &str, f: impl FnOnce(&mut So) -> (bool, T)) -> Result<Result<T, QuaCo>> {
        let p = self.file(sub)?;
        let _g = self.khoa.lock().unwrap_or_else(PoisonError::into_inner);
        let mut so = Self::doc(&p)?;
        let (doi, ra) = f(&mut so);
        if doi {
            let b = serde_json::to_vec(&so)?;
            if b.len() > TOI_DA_FILE {
                return Ok(Err(QuaCo));
            }
            ghi_nguyen(&p, &b)?;
        }
        Ok(Ok(ra))
    }

    fn xoa(&self, sub: &str) -> Result<()> {
        let p = self.file(sub)?;
        let _g = self.khoa.lock().unwrap_or_else(PoisonError::into_inner);
        match fs::remove_file(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e).context("xóa sổ"),
            _ => Ok(()),
        }
    }

    /// Chép mọi sổ sang `chep/<ngày>` nếu ngày đó chưa có bản, rồi bỏ các bản cũ quá số giữ lại.
    /// Trả true khi vừa chép.
    pub fn chep_ngay(&self, ngay: NaiveDate) -> Result<bool> {
        let chep = self.goc.join("chep");
        let dich = chep.join(ngay.to_string());
        if dich.exists() {
            return Ok(false);
        }
        let tam = chep.join("tam");
        let _g = self.khoa.lock().unwrap_or_else(PoisonError::into_inner);
        if tam.exists() {
            fs::remove_dir_all(&tam)?;
        }
        fs::create_dir(&tam)?;
        for f in fs::read_dir(self.goc.join("nguoi"))? {
            let f = f?;
            if f.path().extension().is_some_and(|x| x == "json") {
                fs::copy(f.path(), tam.join(f.file_name()))?;
            }
        }
        fs::rename(&tam, &dich)?;
        let mut cu: Vec<String> = fs::read_dir(&chep)?
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| n.parse::<NaiveDate>().is_ok())
            .collect();
        cu.sort();
        for n in cu.iter().rev().skip(SO_BAN_CHEP) {
            fs::remove_dir_all(chep.join(n))?;
        }
        Ok(true)
    }
}

/// Chỉ tài khoản chạy dịch vụ đọc được.
fn rieng(p: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(p, fs::Permissions::from_mode(0o700))
            .with_context(|| format!("đặt quyền {}", p.display()))?;
    }
    #[cfg(not(unix))]
    let _ = p;
    Ok(())
}

/// Ghi ra file tạm, đẩy xuống đĩa rồi mới đổi tên: mất điện giữa chừng thì còn nguyên bản cũ.
fn ghi_nguyen(p: &Path, b: &[u8]) -> Result<()> {
    let tam = p.with_extension("tam");
    let mut f = fs::File::create(&tam).context("tạo file sổ")?;
    f.write_all(b).context("ghi sổ")?;
    f.sync_all().context("ghi sổ")?;
    fs::rename(&tam, p).context("đổi tên file sổ")?;
    if let Some(d) = p.parent() {
        fs::File::open(d)
            .and_then(|d| d.sync_all())
            .context("ghi thư mục sổ")?;
    }
    Ok(())
}

/// Phần tài khoản của trang.
#[derive(Clone)]
pub struct TaiKhoan {
    qid: Qid,
    kho: Arc<Kho>,
    /// Hiện nút Đăng nhập cho khách. Tắt cho tới khi QHome mở đăng ký.
    pub nut_dang_nhap: bool,
}

impl TaiKhoan {
    pub fn moi(cau_hinh: QidConfig, thu_muc: &Path, nut_dang_nhap: bool) -> Result<Self> {
        Ok(Self {
            qid: Qid::new(cau_hinh).map_err(anyhow::Error::msg)?,
            kho: Arc::new(Kho::mo(thu_muc)?),
            nut_dang_nhap,
        })
    }

    /// Đọc các biến `QID_*`. None = chưa cấu hình, trang chạy không có tài khoản.
    pub fn tu_bien(thu_muc: &Path, nut_dang_nhap: bool) -> Result<Option<Self>> {
        if std::env::var("QID_CLIENT_ID").map_or(true, |v| v.trim().is_empty()) {
            return Ok(None);
        }
        let c = QidConfig::from_env("qlaw", Access::OpenByDefault).map_err(anyhow::Error::msg)?;
        Self::moi(c, thu_muc, nut_dang_nhap).map(Some)
    }

    /// Luồng chép sổ hằng ngày: chép ngay khi sang ngày mới (giờ Việt Nam) hoặc khi máy vừa chạy
    /// lại mà hôm nay chưa có bản.
    pub fn bat_chep(&self) -> std::io::Result<()> {
        let kho = self.kho.clone();
        std::thread::Builder::new()
            .name("chep-so".into())
            .spawn(move || loop {
                match kho.chep_ngay(html::today_vn()) {
                    Ok(true) => eprintln!("Sổ ghi: đã chép bản hôm nay."),
                    Ok(false) => {}
                    Err(e) => eprintln!("Sổ ghi: không chép được ({e:#})."),
                }
                std::thread::sleep(std::time::Duration::from_secs(600));
            })?;
        Ok(())
    }
}

#[derive(Clone)]
struct Tt {
    app: Arc<App>,
    tk: TaiKhoan,
}

impl FromRef<Tt> for Qid {
    fn from_ref(t: &Tt) -> Self {
        t.tk.qid.clone()
    }
}

/// Đường đăng nhập và API sổ ghi. Không đi qua lớp ngôn ngữ.
pub fn duong(app: Arc<App>, tk: TaiKhoan) -> Router {
    let qid = tk.qid.clone();
    Router::new()
        .route("/api/so-ghi", get(xem).post(them).delete(xoa_het))
        .route("/api/so-ghi/tai-ve", get(tai_ve))
        .route("/api/so-ghi/{khoa}", put(sua).delete(xoa))
        // Lượt đưa cả sổ của máy lên là lượt lớn nhất.
        .layer(DefaultBodyLimit::max(TOI_DA_FILE))
        .with_state(Tt { app, tk })
        .merge(qid.routes())
}

fn khong_luu(r: impl IntoResponse) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], r).into_response()
}

/// Chạy việc đụng đĩa ngoài luồng async. Lỗi chỉ ghi nguyên nhân, không ghi nội dung sổ.
async fn viec(f: impl FnOnce() -> Result<Response> + Send + 'static) -> Response {
    let r = match tokio::task::spawn_blocking(f).await {
        Ok(Ok(r)) => r,
        Ok(Err(e)) => {
            eprintln!("Sổ ghi: {e:#}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    khong_luu(r)
}

fn qua_co() -> Response {
    StatusCode::INSUFFICIENT_STORAGE.into_response()
}

async fn xem(user: User, State(t): State<Tt>) -> Response {
    viec(move || {
        t.tk.kho.xem(&user.sub, |so| {
            Json(serde_json::json!({ "muc": so.ra(&t.app) })).into_response()
        })
    })
    .await
}

async fn them(user: User, State(t): State<Tt>, Json(v): Json<ThemVao>) -> Response {
    if v.muc.len() > TOI_DA_MUC {
        return khong_luu(StatusCode::PAYLOAD_TOO_LARGE);
    }
    viec(move || {
        let r = t.tk.kho.sua(&user.sub, |so| {
            // Mục không nhận được thì báo lại đúng mục đó, để máy của người dùng giữ nguyên.
            let loi: Vec<(usize, Loi)> = v
                .muc
                .into_iter()
                .enumerate()
                .filter_map(|(i, m)| {
                    let r = dung_muc(&t.app, m).and_then(|m| so.them(&t.app, m));
                    r.err().map(|e| (i, e))
                })
                .collect();
            let ra = serde_json::json!({ "muc": so.ra(&t.app), "loi": loi });
            (true, Json(ra).into_response())
        })?;
        Ok(r.unwrap_or_else(|QuaCo| qua_co()))
    })
    .await
}

/// 409 kèm mục hiện có (null = đã xóa ở máy khác) khi bản đang giữ không phải bản mới nhất.
fn lech(app: &App, m: Option<&Muc>) -> Response {
    let ra = serde_json::json!({ "muc": m.map(|m| muc_ra(app, m)) });
    (StatusCode::CONFLICT, Json(ra)).into_response()
}

async fn sua(
    user: User,
    State(t): State<Tt>,
    AxPath(khoa): AxPath<u64>,
    Json(s): Json<Sua>,
) -> Response {
    if dai_qua(&s.note) {
        return khong_luu(StatusCode::PAYLOAD_TOO_LARGE);
    }
    viec(move || {
        let r = t.tk.kho.sua(&user.sub, |so| {
            let Some(m) = so.muc.iter_mut().find(|m| m.khoa == khoa) else {
                return (false, lech(&t.app, None));
            };
            let giong = m.note == s.note && m.co == s.co;
            if m.ban != s.ban && !giong {
                return (false, lech(&t.app, Some(m)));
            }
            if !giong {
                (m.note, m.co) = (s.note, s.co);
                m.ban += 1;
            }
            (!giong, Json(muc_ra(&t.app, m)).into_response())
        })?;
        Ok(r.unwrap_or_else(|QuaCo| qua_co()))
    })
    .await
}

async fn xoa(
    user: User,
    State(t): State<Tt>,
    AxPath(khoa): AxPath<u64>,
    Query(b): Query<BanQ>,
) -> Response {
    viec(move || {
        let r = t.tk.kho.sua(&user.sub, |so| {
            let Some(i) = so.muc.iter().position(|m| m.khoa == khoa) else {
                return (false, StatusCode::NO_CONTENT.into_response());
            };
            if so.muc[i].ban != b.ban {
                return (false, lech(&t.app, Some(&so.muc[i])));
            }
            so.muc.remove(i);
            (true, StatusCode::NO_CONTENT.into_response())
        })?;
        Ok(r.unwrap_or_else(|QuaCo| qua_co()))
    })
    .await
}

async fn xoa_het(user: User, State(t): State<Tt>) -> Response {
    viec(move || {
        t.tk.kho.xoa(&user.sub)?;
        Ok(StatusCode::NO_CONTENT.into_response())
    })
    .await
}

async fn tai_ve(user: User, State(t): State<Tt>) -> Response {
    viec(move || {
        t.tk.kho.xem(&user.sub, |so| {
            let dau = [(
                header::CONTENT_DISPOSITION,
                r#"attachment; filename="so-ghi-qlaw.json""#,
            )];
            (dau, Json(serde_json::json!({ "muc": so.muc }))).into_response()
        })
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ghep_khong_mat_chu() {
        assert_eq!(ghep("a", ""), "a");
        assert_eq!(ghep("", "b"), "b");
        assert_eq!(ghep("gọi luật sư", "gọi"), "gọi luật sư");
        let hai = ghep("a", "b");
        assert_eq!(hai, "a\n\n---\n\nb");
        // Đưa lên lần hai không lặp lại.
        assert_eq!(ghep(&hai, "b"), hai);
    }

    #[test]
    fn chep_moi_ngay_giu_bay_ban() {
        let goc = std::env::temp_dir().join(format!("qlaw-chep-{}", std::process::id()));
        let _ = fs::remove_dir_all(&goc);
        let kho = Kho::mo(&goc).unwrap();
        fs::write(goc.join("nguoi/an.json"), "{}").unwrap();
        let d0 = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap();
        for i in 0..9 {
            assert!(kho.chep_ngay(d0 + chrono::Days::new(i)).unwrap());
        }
        assert!(!kho.chep_ngay(d0 + chrono::Days::new(8)).unwrap());
        let mut v: Vec<String> = fs::read_dir(goc.join("chep"))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        v.sort();
        assert_eq!(v.len(), SO_BAN_CHEP);
        assert_eq!((v[0].as_str(), v[6].as_str()), ("2026-12-30", "2027-01-05"));
        assert!(goc.join("chep/2027-01-05/an.json").exists());
        fs::remove_dir_all(&goc).unwrap();
    }

    #[test]
    fn ma_nguoi_dung_khong_thanh_duong_dan() {
        let goc = std::env::temp_dir().join(format!("qlaw-ma-{}", std::process::id()));
        let kho = Kho::mo(&goc).unwrap();
        for xau in ["", "../x", "a/b", "a.b", &"a".repeat(65)] {
            assert!(kho.file(xau).is_err(), "{xau}");
        }
        assert!(kho.file("Ab1-_x").is_ok());
        fs::remove_dir_all(&goc).unwrap();
    }

    /// Kho mẫu: hai văn bản cùng số hiệu, khác loại; `ma` là mã của luật ở lượt dựng này.
    /// Dọn thư mục này không được đòi thành công: `App` còn luồng nền ghi vào chỉ mục.
    fn app_mau(ten: &str, ma: &str) -> (PathBuf, App) {
        let goc = std::env::temp_dir().join(format!("qlaw-so-{ten}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&goc);
        fs::create_dir_all(goc.join("data/van-ban")).unwrap();
        let mut cat = Vec::new();
        for (id, loai, ngay) in [
            (ma, "Luật", "2026-11-21"),
            ("nq", "Nghị quyết", "2026-08-24"),
        ] {
            let chung = serde_json::json!({
                "id": id, "so_ky_hieu": "44/2026/QH16", "loai": loai, "co_quan": "QUỐC HỘI",
                "ngay_ban_hanh": ngay, "trich_yeu": "Văn bản mẫu", "so_dieu": 1, "kb_path": "kb/x.md"
            });
            let mut doc = chung.clone();
            doc["nguon"] = serde_json::json!({"ten": "Công báo", "url": "https://example.invalid/",
                "fetched_at": "2026-12-13T05:00:00Z", "page_sha256": "ab", "files": []});
            doc["cau_truc"] = serde_json::json!([{"kind": "dieu", "so": "1", "tieu_de": "Phạm vi",
                "noi_dung": ["Nội dung mẫu."]}]);
            let file = goc.join(format!("data/van-ban/{id}.json"));
            fs::write(file, doc.to_string()).unwrap();
            let mut muc = chung;
            muc["ngay_hieu_luc"] = serde_json::Value::Null;
            muc["nguon"] = "https://example.invalid/".into();
            cat.push(muc);
        }
        let cat = serde_json::json!({"tong_hop_den": null, "so_van_ban": 2, "van_ban": cat});
        fs::write(goc.join("data/catalog.json"), cat.to_string()).unwrap();
        let app = App::load(super::super::Config {
            data_root: goc.clone(),
            index_dir: goc.join(".index"),
            base: String::new(),
            goc_base: None,
            site_url: None,
            nhat_ky: false,
            mo_hinh_dir: None,
            nhung_xa: None,
            doc_ky_xa: None,
            ai_chon_luong: 0,
            tra_loi_nhap: false,
        })
        .unwrap();
        (goc, app)
    }

    fn gui_len(url: &str, note: &str) -> Them {
        serde_json::from_value(serde_json::json!({"url": url, "dieu": "1", "note": note})).unwrap()
    }

    #[test]
    fn ghi_chu_theo_dieu_khi_ma_van_ban_doi() {
        let (g1, cu) = app_mau("cu", "congbao-1");
        let m = dung_muc(&cu, gui_len("/van-ban/congbao-1#dieu-1", "a")).unwrap();
        let mat = dung_muc(&cu, gui_len("/van-ban/congbao-1#dieu-9", "b")).unwrap();
        let (g2, moi) = app_mau("moi", "vbpl-7");
        // Đổi nguồn: về đúng luật, không lẫn sang nghị quyết cùng số hiệu.
        assert_eq!(
            duong_dan(&moi, &m).as_deref(),
            Some("/van-ban/vbpl-7#dieu-1")
        );
        // Điều không có trong kho: mục còn, đường dẫn thì không.
        let mut so = So::default();
        so.them(&moi, mat).unwrap();
        assert!(so.ra(&moi)[0].url.is_none());
        assert_eq!(so.ra(&moi)[0].note, "b");
        let _ = fs::remove_dir_all(g1);
        let _ = fs::remove_dir_all(g2);
    }

    #[test]
    fn them_trung_giu_ca_hai_va_giu_gioi_han() {
        let (goc, app) = app_mau("trung", "congbao-1");
        let muc = |note: &str| dung_muc(&app, gui_len("/van-ban/congbao-1#dieu-1", note));
        let mut so = So::default();
        so.them(&app, muc("ở máy tính").unwrap()).unwrap();
        so.them(&app, muc("ở điện thoại").unwrap()).unwrap();
        so.them(&app, muc("ở điện thoại").unwrap()).unwrap();
        assert_eq!(so.muc.len(), 1);
        assert_eq!(so.muc[0].note, "ở máy tính\n\n---\n\nở điện thoại");
        assert_eq!(so.muc[0].ban, 2);

        let dai = "ă".repeat(TOI_DA_GHI_CHU);
        assert_eq!(
            so.them(&app, muc(&dai).unwrap()).unwrap_err(),
            Loi::QuaDai,
            "ghép lại thì quá dài"
        );
        assert_eq!(muc(&format!("{dai}ă")).unwrap_err(), Loi::QuaDai);
        for sai in ["https://a.example/", "/van-ban/khong-co", "/van-ban/nq#<b>"] {
            assert_eq!(
                dung_muc(&app, gui_len(sai, "")).unwrap_err(),
                Loi::KhongRo,
                "{sai}"
            );
        }
        let mau = so.muc[0].clone();
        so.muc = vec![mau; TOI_DA_MUC];
        let khac = dung_muc(&app, gui_len("/van-ban/nq#dieu-1", "")).unwrap();
        assert_eq!(so.them(&app, khac).unwrap_err(), Loi::Day);
        let _ = fs::remove_dir_all(goc);
    }
}
