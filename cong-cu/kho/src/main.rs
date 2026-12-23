//! Công cụ chạy khi cần cho kho luật, không nằm trong bản phát hành. Chạy từ gốc repo:
//!
//! ```text
//! cargo run --release -p cong-cu -- <lệnh> ...
//! ```
//!
//! Tách khỏi gói `luat` để trang web không kéo theo thư viện xử lý ảnh.

mod anh_bang;
mod bien_bao;
mod chung;
mod do_tim;
mod icon;
mod logo;
mod sua_dau;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "cong-cu", version, about = "Công cụ chạy khi cần cho kho luật")]
struct Cli {
    /// Thư mục gốc của repo.
    #[arg(long, global = true, default_value = ".")]
    root: PathBuf,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Cắt ảnh các trang có bảng kẻ khung trong bản scan vào data/anh-bang/. Cần poppler.
    AnhBang {
        /// Thư mục tạm chứa PDF tải về.
        #[arg(long)]
        tam: PathBuf,
        /// Mã văn bản (vd. congbao-22235). Không ghi thì làm lại mọi văn bản OCR trong data/van-ban.
        ma: Vec<String>,
    },
    /// Tách biển báo, vạch kẻ đường từ bản Word của QCVN 41:2024/BGTVT vào data/giao-thong/.
    /// Cần LibreOffice và poppler.
    BienBao {
        /// Thư mục chứa 5 file .doc của Thông tư 51/2024/TT-BGTVT (nhận theo SHA-256 ở
        /// raw/congbao/43387/meta.json).
        thu_muc: PathBuf,
    },
    /// Khôi phục dấu tiếng Việt bị đổi phông nhầm trong bản trích ("khụng" → "không"). Mặc định chỉ
    /// đếm và in ví dụ.
    SuaDau {
        /// Ghi lại file.
        #[arg(long)]
        ghi: bool,
        /// Đo độ đúng trên đoạn lành bị làm hỏng giả, không ghi gì.
        #[arg(long = "do", conflicts_with = "ghi")]
        do_thu: bool,
        /// Thư mục JSON, vd. data/van-ban goi/data/van-ban.
        #[arg(required = true)]
        thu_muc: Vec<PathBuf>,
    },
    /// Sinh các file SVG của logo QLaw vào src/web/ và cong-cu/kho/icon/.
    Logo,
    /// Vẽ PNG và favicon.ico từ SVG do lệnh `logo` sinh, kèm ảnh xem trước.
    Icon,
    /// Chấm trang /tim ở cấp văn bản và cấp điều.
    DoTim {
        /// Địa chỉ luat-web.
        web: String,
        /// File nhãn điều.
        nhan: PathBuf,
        /// Bộ câu hỏi .tsv.
        #[arg(required = true)]
        bo: Vec<PathBuf>,
        /// Ghi kết quả từng câu.
        #[arg(long)]
        ra: Option<PathBuf>,
    },
    /// Chấm khối "AI chọn": điều đúng trong 3 điều chọn, điểm cao nhất, thời gian.
    DoAi {
        /// Địa chỉ luat-web; nhiều server cách nhau dấu phẩy thì chạy song song, mỗi server một lượt.
        web: String,
        nhan: PathBuf,
        #[arg(required = true)]
        bo: Vec<PathBuf>,
        #[arg(long)]
        ra: Option<PathBuf>,
        /// File dịch câu hỏi (tiếng Việt, Anh, Nhật): chỉ hỏi các câu có trong file, chấm theo nhãn
        /// của câu tiếng Việt.
        #[arg(long, requires = "tieng")]
        dich: Option<PathBuf>,
        /// Hỏi bằng tiếng nào trong file dịch.
        #[arg(long, value_enum, requires = "dich")]
        tieng: Option<do_tim::Tieng>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::AnhBang { tam, ma } => anh_bang::chay(&cli.root, &tam, &ma),
        Cmd::BienBao { thu_muc } => bien_bao::chay(&cli.root, &thu_muc),
        Cmd::SuaDau {
            ghi,
            do_thu,
            thu_muc,
        } => sua_dau::chay(&thu_muc, ghi, do_thu),
        Cmd::Logo => logo::chay(&cli.root),
        Cmd::Icon => icon::chay(&cli.root),
        Cmd::DoTim { web, nhan, bo, ra } => do_tim::tim(&web, &nhan, &bo, ra.as_deref()),
        Cmd::DoAi {
            web,
            nhan,
            bo,
            ra,
            dich,
            tieng,
        } => do_tim::ai(
            &web.split(',').collect::<Vec<_>>(),
            &nhan,
            &bo,
            ra.as_deref(),
            dich.as_deref().zip(tieng),
        ),
    }
}
