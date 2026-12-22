//! Máy chủ web tra cứu luật. Ví dụ: `luat-web --data . --listen 127.0.0.1:8090 --base /luat`

use anyhow::Result;
use clap::Parser;
use luat::web::{router, search, App, Config};
use std::path::PathBuf;
use std::sync::Arc;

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
    /// Số luồng cho khối "AI chọn" (mô hình xếp lại ở <mô hình>/xep-lai, tải bằng
    /// deploy/tai-mo-hinh.sh). 0 = tắt khối này.
    #[arg(long, default_value_t = 2, env = "LUAT_AI_CHON_LUONG")]
    ai_chon_luong: usize,
    /// Hiện cả trả lời soạn sẵn chưa duyệt (trang_thai: ban-nhap). Chỉ bật ở máy thử.
    #[arg(long, default_value = "0", env = "LUAT_TRA_LOI_NHAP")]
    tra_loi_nhap: String,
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
    let index_dir = cli
        .index
        .clone()
        .unwrap_or_else(|| search::default_index_dir(&cli.data));
    let app = Arc::new(App::load(Config {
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
        ai_chon_luong: if tat(&cli.nghia) {
            0
        } else {
            cli.ai_chon_luong
        },
        tra_loi_nhap: !tat(&cli.tra_loi_nhap),
    })?);
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(cli.threads.max(1))
        .max_blocking_threads(cli.threads.max(1) * 2)
        .enable_all()
        .build()?;
    rt.block_on(async move {
        let listener = tokio::net::TcpListener::bind(&cli.listen).await?;
        eprintln!(
            "Đang phục vụ http://{}{}/",
            cli.listen,
            cli.base.trim_end_matches('/')
        );
        axum::serve(listener, router(app))
            .with_graceful_shutdown(async {
                let _ = tokio::signal::ctrl_c().await;
            })
            .await?;
        Ok(())
    })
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
