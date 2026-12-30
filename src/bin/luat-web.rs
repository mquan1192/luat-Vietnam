//! Máy chủ web tra cứu luật. Ví dụ: `luat-web --data . --listen 127.0.0.1:8090 --base /luat`

use anyhow::{Context, Result};
use clap::Parser;
use luat::web::so_ghi::TaiKhoan;
use luat::web::{cua_tim, router, search, App, Config, LUOT_VAN_BAN};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

/// Biến do sổ đăng ký trang của QHome đặt cho QLaw (repo qhome-network, `gen/sites.env`).
const BIEN_QHOME_URL: &str = "QHOME_URL_QLAW";

/// Địa chỉ công khai của trang: `LUAT_SITE_URL` nếu có, không thì địa chỉ trong sổ đăng ký trang.
/// Nhờ vậy đổi tên miền chỉ cần sửa sổ đăng ký, không phải sửa unit của trang.
fn dia_chi_trang(site_url: Option<String>, qhome: Option<String>) -> Option<String> {
    let co = |s: &String| !s.trim().is_empty();
    site_url.filter(co).or(qhome.filter(co))
}

#[derive(Parser)]
#[command(
    name = "luat-web",
    version,
    about = "Web tra cứu văn bản pháp luật (axum + Tantivy)"
)]
struct Cli {
    /// Thư mục repo dữ liệu (chứa data/).
    #[arg(long, default_value = ".", env = "LUAT_DATA")]
    data: PathBuf,
    /// Thư mục chỉ mục tìm kiếm (tự dựng lại khi dữ liệu đổi). Mặc định <data>/.index
    #[arg(long, env = "LUAT_INDEX")]
    index: Option<PathBuf>,
    #[arg(long, default_value = "127.0.0.1:8090", env = "LUAT_LISTEN")]
    listen: String,
    /// Tiền tố đường dẫn khi chạy sau reverse proxy, vd. /luat
    #[arg(long, default_value = "", env = "LUAT_BASE")]
    base: String,
    /// Gốc URL kho bản gốc, vd. https://goc.example.com (file = <gốc>/<đường dẫn trong raw/>)
    #[arg(long, env = "LUAT_GOC_BASE")]
    goc_base: Option<String>,
    /// Địa chỉ công khai của trang, gồm cả tiền tố, vd. https://example.com/luat
    /// (canonical, Open Graph, sitemap.xml). Không đặt thì lấy QHOME_URL_QLAW (sổ đăng ký trang
    /// của QHome, /etc/qhome/sites.env); cả hai đều trống thì không có sitemap.
    #[arg(long, env = "LUAT_SITE_URL")]
    site_url: Option<String>,
    /// Số luồng xử lý (mặc định 2: đủ cho máy nhà, RAM thấp).
    #[arg(long, default_value_t = 2, env = "LUAT_THREADS")]
    threads: usize,
    /// Ghi câu tìm không ra kết quả vào <index>/nhat-ky/tim-khong-ra.tsv (chỉ ngày và câu tìm,
    /// không ghi địa chỉ IP). Đặt 0 hoặc false để tắt.
    #[arg(long, default_value = "1", env = "LUAT_NHAT_KY")]
    nhat_ky: String,
    /// Thư mục mô hình tìm theo nghĩa (model_quantized.onnx, tokenizer.json, libonnxruntime.so;
    /// tải bằng deploy/tai-mo-hinh.sh). Mặc định <data>/mo-hinh. Thiếu mô hình hoặc chưa chạy
    /// `luat nhung` thì chỉ tìm theo từ.
    #[arg(long, env = "LUAT_MO_HINH")]
    mo_hinh: Option<PathBuf>,
    /// Đặt 0 hoặc false để tắt tìm theo nghĩa dù có mô hình.
    #[arg(long, default_value = "1", env = "LUAT_NGHIA")]
    nghia: String,
    /// Gốc API của dịch vụ embedding dùng chung (qai-embed), vd. http://ai.lan:8100/embed/v1.
    /// Không đặt thì lấy QHOME_AI_EMBED_URL. Chỉ gọi dịch vụ khi có token trong QHOME_AI_TOKEN;
    /// khi đó câu hỏi nhúng ở dịch vụ, mô hình tại chỗ chỉ nạp làm dự phòng lúc dịch vụ lỗi.
    #[arg(long, env = "LUAT_NHUNG_URL")]
    nhung_url: Option<String>,
    /// Đặt 0 hoặc false để không gọi dịch vụ embedding dùng chung dù đã cấu hình.
    #[arg(long, default_value = "1", env = "LUAT_NHUNG_XA")]
    nhung_xa: String,
    /// Không chạy máy chủ: dựng hoặc cập nhật kho vectơ tìm theo nghĩa (<index>/nghia) rồi thoát,
    /// như `luat nhung`. Có ở đây để máy chủ chỉ cần file chạy này (bản `luat` dựng tĩnh không
    /// nạp được ONNX Runtime).
    #[arg(long)]
    nhung: bool,
    /// Gốc API của dịch vụ đọc kỹ cho khối "AI chọn", vd. http://ai.lan:8100/rerank/v1. Không đặt
    /// thì lấy QHOME_AI_RERANK_URL. Chỉ gọi khi có token trong QHOME_AI_TOKEN. Không có dịch vụ
    /// thì dùng mô hình ở <mô hình>/doc-ky nếu có, không thì chỉ mô hình nhỏ.
    #[arg(long, env = "LUAT_DOC_KY_URL")]
    doc_ky_url: Option<String>,
    /// Đặt 0 hoặc false để không gọi dịch vụ đọc kỹ dù đã cấu hình.
    #[arg(long, default_value = "1", env = "LUAT_DOC_KY_XA")]
    doc_ky_xa: String,
    /// Không chạy trang web: chạy dịch vụ đọc kỹ ở địa chỉ này (vd. 127.0.0.1:8102) với mô hình ở
    /// <mô hình>/doc-ky, dùng LUAT_AI_CHON_LUONG luồng. Chạy ở máy AI, đứng sau proxy kiểm token;
    /// đặt QHOME_AI_TOKEN thì dịch vụ tự kiểm token, bắt buộc khi địa chỉ không phải 127.0.0.1.
    #[arg(long)]
    dich_vu_xep_lai: Option<String>,
    /// Số luồng cho các mô hình của khối "AI chọn" chạy tại chỗ (<mô hình>/xep-lai và doc-ky, tải
    /// bằng deploy/tai-mo-hinh.sh). 0 = tắt khối này.
    #[arg(long, default_value_t = 2, env = "LUAT_AI_CHON_LUONG")]
    ai_chon_luong: usize,
    /// Hiện cả trả lời soạn sẵn chưa duyệt (trang_thai: ban-nhap). Chỉ bật ở máy thử.
    #[arg(long, default_value = "0", env = "LUAT_TRA_LOI_NHAP")]
    tra_loi_nhap: String,
    /// Đặt 0 hoặc false để tắt việc nền: tính sẵn khối "AI chọn" cho các câu hay gợi ý lúc máy rảnh,
    /// và mỗi ngày soát câu tìm trượt thành <index>/nhat-ky/can-xem.md.
    #[arg(long, default_value = "1", env = "LUAT_VIEC_NEN")]
    viec_nen: String,
    /// Thư mục sổ ghi theo tài khoản (ghi chú và cờ của người đăng nhập). Mặc định <data>/.so-ghi.
    /// Chỉ dùng khi có QID_CLIENT_ID, QID_CLIENT_SECRET, QID_REDIRECT_URL (đăng nhập chung QHome);
    /// không có thì trang chạy không có tài khoản, sổ ghi nằm trong trình duyệt.
    #[arg(long, env = "LUAT_SO_GHI")]
    so_ghi: Option<PathBuf>,
    /// Đặt 1 để hiện nút Đăng nhập cho khách. Tắt thì chỉ người đã đăng nhập ở trang QHome khác tự vào.
    #[arg(long, default_value = "0", env = "LUAT_NUT_DANG_NHAP")]
    nut_dang_nhap: String,
    /// Với --nhung: chỉ tính luật, pháp lệnh, nghị định, nghị quyết, văn bản hợp nhất.
    #[arg(long, requires = "nhung")]
    chi_goc: bool,
    /// Với --nhung: số luồng tính (mỗi luồng giữ một bản mô hình, khoảng 0,5 GB RAM).
    #[arg(long, default_value_t = 2, env = "LUAT_NHUNG_LUONG")]
    luong: usize,
}

fn tat(v: &str) -> bool {
    matches!(
        v.trim().to_lowercase().as_str(),
        "0" | "false" | "no" | "off" | "tat"
    )
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    if cli.nhung {
        return luat::nghia::chay(
            &cli.data,
            cli.mo_hinh.clone(),
            cli.index.clone(),
            cli.chi_goc,
            cli.luong,
        );
    }
    if let Some(dia_chi) = &cli.dich_vu_xep_lai {
        return dich_vu_xep_lai(&cli, dia_chi);
    }
    let index_dir = cli
        .index
        .clone()
        .unwrap_or_else(|| search::default_index_dir(&cli.data));
    let luong = cli.threads.max(1);
    let mut app = App::load(Config {
        data_root: cli.data.clone(),
        index_dir,
        base: cli.base.clone(),
        goc_base: cli.goc_base.clone().filter(|s| !s.is_empty()),
        site_url: dia_chi_trang(cli.site_url.clone(), std::env::var(BIEN_QHOME_URL).ok()),
        nhat_ky: !tat(&cli.nhat_ky),
        mo_hinh_dir: (!tat(&cli.nghia)).then(|| {
            cli.mo_hinh
                .clone()
                .unwrap_or_else(|| cli.data.join(luat::nghia::THU_MUC_MO_HINH))
        }),
        nhung_xa: if tat(&cli.nhung_xa) {
            None
        } else {
            let co = |s: &String| !s.trim().is_empty();
            luat::nghia_xa::CauHinh::tu(
                cli.nhung_url
                    .clone()
                    .filter(co)
                    .or(std::env::var(luat::nghia_xa::BIEN_URL).ok()),
                std::env::var(luat::nghia_xa::BIEN_TOKEN).ok(),
            )
        },
        doc_ky_xa: if tat(&cli.doc_ky_xa) {
            None
        } else {
            let co = |s: &String| !s.trim().is_empty();
            luat::nghia_xa::CauHinh::tu(
                cli.doc_ky_url
                    .clone()
                    .filter(co)
                    .or(std::env::var(luat::xep_xa::BIEN_URL).ok()),
                std::env::var(luat::nghia_xa::BIEN_TOKEN).ok(),
            )
        },
        ai_chon_luong: if tat(&cli.nghia) {
            0
        } else {
            cli.ai_chon_luong
        },
        tra_loi_nhap: !tat(&cli.tra_loi_nhap),
    })?;
    app.cua_tim = cua_tim(luong * 2);
    app.tai_khoan = tai_khoan(&cli);
    let app = Arc::new(app);
    if !tat(&cli.viec_nen) {
        if let Err(e) = luat::web::viec_nen::bat(app.clone()) {
            eprintln!("Việc nền: không chạy được ({e}).");
        }
    }
    // Mỗi cửa (trang tìm, trang văn bản) có đủ luồng của mình; "AI chọn" chạy ở luồng riêng.
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(luong)
        .max_blocking_threads(luong * 2 + LUOT_VAN_BAN)
        .enable_all()
        .build()?;
    let app2 = app.clone();
    let r: Result<()> = rt.block_on(async move {
        let listener = tokio::net::TcpListener::bind(&cli.listen).await?;
        eprintln!(
            "Đang phục vụ http://{}{}/",
            cli.listen,
            cli.base.trim_end_matches('/')
        );
        let (bao, dung) = tokio::sync::oneshot::channel();
        let phuc_vu = axum::serve(listener, router(app2)).with_graceful_shutdown(async move {
            tin_hieu_dung().await;
            eprintln!("Đang dừng: trả lời nốt các lượt đang chạy.");
            let _ = bao.send(());
        });
        tokio::select! {
            r = phuc_vu => r?,
            // Kết nối còn mở quá lâu thì không chờ nữa.
            () = async {
                if dung.await.is_err() {
                    std::future::pending::<()>().await;
                }
                tokio::time::sleep(CHO_DUNG).await;
            } => {}
        }
        Ok(())
    });
    // Đợi lượt AI đang chạy: thoát giữa lúc mô hình tính có thể làm tiến trình đổ vỡ.
    if let Some(ai) = &app.ai_chon {
        ai.hang.dung(CHO_DUNG);
    }
    rt.shutdown_timeout(Duration::from_secs(5));
    r
}

/// Đăng nhập và sổ ghi theo tài khoản. Cấu hình sai thì báo ra nhật ký và chạy không có tài khoản:
/// tra cứu luật không được dừng vì phần này.
fn tai_khoan(cli: &Cli) -> Option<TaiKhoan> {
    let thu_muc = cli
        .so_ghi
        .clone()
        .unwrap_or_else(|| cli.data.join(".so-ghi"));
    let tk = match TaiKhoan::tu_bien(&thu_muc, !tat(&cli.nut_dang_nhap)) {
        Ok(tk) => tk?,
        Err(e) => {
            eprintln!("Tài khoản: tắt ({e:#}).");
            return None;
        }
    };
    if !cli.base.trim_end_matches('/').is_empty() {
        eprintln!("Tài khoản: tắt (chỉ dùng được khi trang chạy ở gốc tên miền).");
        return None;
    }
    if let Err(e) = tk.bat_chep() {
        eprintln!("Tài khoản: tắt (không chạy được việc chép sổ hằng ngày: {e}).");
        return None;
    }
    eprintln!("Tài khoản: bật, sổ ghi ở {}.", thu_muc.display());
    Some(tk)
}

/// Dịch vụ đọc kỹ (`--dich-vu-xep-lai`): chỉ nạp mô hình lớn, không đụng tới kho văn bản.
fn dich_vu_xep_lai(cli: &Cli, dia_chi: &str) -> Result<()> {
    use luat::nghia::{XepLai, DOC_KY_REVISION, DOC_KY_TEN, FILE_XEP_LAI, THU_MUC_DOC_KY};
    let dia_chi: std::net::SocketAddr = dia_chi
        .parse()
        .with_context(|| format!("địa chỉ {dia_chi} phải có dạng 127.0.0.1:8102"))?;
    let token = std::env::var(luat::nghia_xa::BIEN_TOKEN)
        .ok()
        .filter(|t| !t.trim().is_empty());
    anyhow::ensure!(
        token.is_some() || dia_chi.ip().is_loopback(),
        "nghe ở {dia_chi} thì phải đặt {}",
        luat::nghia_xa::BIEN_TOKEN
    );
    let dir = cli
        .mo_hinh
        .clone()
        .unwrap_or_else(|| cli.data.join(luat::nghia::THU_MUC_MO_HINH));
    let file = dir.join(THU_MUC_DOC_KY).join(FILE_XEP_LAI);
    anyhow::ensure!(
        luat::xep_xa::dung_ban(&file)?,
        "{} không phải bản {DOC_KY_REVISION} của {DOC_KY_TEN}",
        file.display()
    );
    let luong = cli.ai_chon_luong.max(1);
    let mh = XepLai::mo_doc_ky(&dir, luong)?;
    // Chạy thử một lượt: lỗi mô hình lộ ngay lúc khởi động, và câu hỏi đầu tiên không bị chậm.
    mh.cham("thử", &["Điều 1. Phạm vi điều chỉnh".to_string()])?;
    let r = luat::xep_xa::router(Box::new(move |q, d| mh.cham(q, d)), token.as_deref());
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()?
        .block_on(async move {
            let l = tokio::net::TcpListener::bind(dia_chi).await?;
            eprintln!("Dịch vụ đọc kỹ: {DOC_KY_TEN}, {luong} luồng, nghe {dia_chi}.");
            axum::serve(l, r)
                .with_graceful_shutdown(tin_hieu_dung())
                .await?;
            Ok(())
        })
}

/// Chờ tối đa khi dừng (systemd mặc định chờ 90 giây rồi mới buộc dừng).
const CHO_DUNG: Duration = Duration::from_secs(20);

/// Ctrl+C, hoặc SIGTERM (systemctl stop, restart).
async fn tin_hieu_dung() {
    let ctrl_c = async {
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let term = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {}
        () = term => {}
    }
}

#[cfg(test)]
mod tests {
    use super::dia_chi_trang;

    #[test]
    fn dia_chi_trang_uu_tien_bien_rieng() {
        let s = |x: &str| Some(x.to_string());
        assert_eq!(
            dia_chi_trang(s("https://a.vn/luat"), s("https://qlaw.qhome.cloud/")),
            s("https://a.vn/luat")
        );
        assert_eq!(
            dia_chi_trang(None, s("https://qlaw.qhome.cloud/")),
            s("https://qlaw.qhome.cloud/")
        );
        assert_eq!(
            dia_chi_trang(s("  "), s("https://qlaw.qhome.cloud/")),
            s("https://qlaw.qhome.cloud/")
        );
        assert_eq!(dia_chi_trang(s(""), s("")), None);
        assert_eq!(dia_chi_trang(None, None), None);
    }
}
