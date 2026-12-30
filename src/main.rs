use anyhow::{bail, Result};
use clap::{Parser, Subcommand};
use luat::{build, congbao, http::Fetcher, store::Store};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Parser)]
#[command(
    name = "luat",
    version,
    about = "Thu thập văn bản pháp luật từ nguồn chính thống và dựng KB tra cứu"
)]
struct Cli {
    /// Thư mục gốc của repo dữ liệu (chứa raw/, data/, kb/).
    #[arg(long, global = true, default_value = ".")]
    root: PathBuf,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Soát bản dịch tham khảo tiếng Anh, tiếng Nhật (data/ban-dich) với nguyên văn: đủ dòng, đủ số, nguyên văn chưa đổi. Có lỗi thì mã thoát 2
    BanDich {
        /// Ghi dấu nguyên văn cho các điều vừa dịch (dòng "@" chưa có dấu) trước khi soát
        #[arg(long)]
        ghi_dau: bool,
    },
    /// Liệt kê chữ giao diện chưa có trong từ điển tiếng Anh, tiếng Nhật (src/web/dich), từ các
    /// trang tiếng Việt đã lưu thành file HTML.
    SoatDich { file: Vec<PathBuf> },
    /// Soát các trả lời soạn sẵn (data/tra-loi) và công cụ tính (data/tinh) với văn bản trong kho; có thẻ cần soát lại thì mã thoát 2.
    TraLoi {
        /// Ghi băm hiện tại của căn cứ vào file (chỉ chạy sau khi đã đọc lại căn cứ).
        #[arg(long)]
        ghi: bool,
        /// Ghi báo cáo soát định kỳ (Markdown) vào file này: thẻ đang ẩn, mốc trong 30 ngày tới, thẻ
        /// quá một quý chưa kiểm. Không có việc thì file trống. Luôn thoát mã 0.
        #[arg(long, value_name = "FILE", conflicts_with = "ghi")]
        bao_cao: Option<PathBuf>,
    },
    /// Soát các câu hỏi đời thường gắn vào điều luật (data/cau-hoi.txt) với văn bản trong kho; có
    /// chỗ cần soát lại thì mã thoát 2.
    CauHoi,
    /// Lập bảng mức phạt giao thông (data/giao-thong/muc-phat.json) từ nghị định trong kho.
    MucPhat,
    /// Soát phần "Thay đổi gì?": tỷ lệ lệnh sửa đổi ghép được với điều cũ, từng văn bản. Có mã
    /// văn bản thì in chữ cũ, chữ mới của văn bản đó.
    ThayDoi {
        /// Mã hoặc số hiệu văn bản sửa đổi.
        van_ban: Option<String>,
        /// Chỉ in các lệnh chưa ghép được.
        #[arg(long)]
        loi: bool,
        /// Gộp mọi lần sửa rồi so với văn bản hợp nhất trong kho, từng điều đã bị sửa. Kèm số hiệu
        /// văn bản hợp nhất thì in cả hai bản của các điều lệch.
        #[arg(long)]
        doi_chieu: bool,
        /// Soát phần luật mới thay cả luật cũ: từng cặp luật, số điều ghép được, và so với các điều
        /// trùng tên. Kèm số hiệu luật mới thì in từng điều.
        #[arg(long)]
        thay_the: bool,
    },
    /// Thu thập văn bản mới từ Công báo (congbao.chinhphu.vn), rồi dựng lại KB.
    Crawl {
        /// Loại văn bản, cách nhau dấu phẩy (vd. luat,nghi-dinh,van-ban-hop-nhat) hoặc "all".
        #[arg(long, default_value = "luat")]
        loai: String,
        /// Chỉ đọc tối đa N trang danh sách mỗi loại.
        #[arg(long)]
        max_pages: Option<u32>,
        /// Dừng sau N văn bản mới (để chạy thử).
        #[arg(long)]
        limit: Option<usize>,
        /// Đi hết danh sách, không dừng sớm khi gặp văn bản đã có.
        #[arg(long)]
        full: bool,
        /// Tải cả bản PDF (mặc định chỉ lưu .docx, PDF ghi URL để tiết kiệm dung lượng repo).
        #[arg(long)]
        pdf: bool,
        /// Khoảng cách tối thiểu giữa hai yêu cầu, mili giây (không đặt dưới 1000).
        #[arg(long, default_value_t = 1000)]
        delay_ms: u64,
        /// Chỉ lấy văn bản có đường dẫn chứa chuỗi này (vd. vbhn-vpqh = luật, pháp lệnh hợp nhất).
        #[arg(long)]
        chi_gom: Option<String>,
        /// Chỉ lấy văn bản quy phạm (số hiệu có năm, vd. 37/2026/QĐ-TTg), bỏ quyết định cá biệt.
        #[arg(long)]
        chi_qppl: bool,
        /// Bắt đầu đọc danh sách từ trang này (chạy bù theo từng đoạn cùng --max-pages).
        #[arg(long, default_value_t = 1)]
        tu_trang: u32,
        /// Không dựng lại KB sau khi thu thập.
        #[arg(long)]
        no_build: bool,
    },
    /// Thu thập từ Hệ thống văn bản Chính phủ (vanban.chinhphu.vn), bỏ qua số hiệu đã có, rồi dựng lại KB.
    Vanban {
        /// Cơ quan, cách nhau dấu phẩy: quoc-hoi, ubtvqh, chu-tich-nuoc, chinh-phu, hoi-dong-chinh-phu, thu-tuong;
        /// moi-co-quan = mọi cơ quan trung ương (cả bộ, ngành), bỏ văn bản UBND, HĐND.
        #[arg(long, default_value = "quoc-hoi")]
        co_quan: String,
        /// Loại văn bản: luat, nghi-dinh, nghi-quyet, quyet-dinh, chi-thi.
        #[arg(long, default_value = "luat")]
        loai: String,
        #[arg(long, default_value_t = 1992)]
        tu_nam: i32,
        /// Mặc định: năm hiện tại.
        #[arg(long)]
        den_nam: Option<i32>,
        /// Lấy cả nghị quyết, văn bản khác (mặc định chỉ Hiến pháp, Bộ luật, Luật).
        #[arg(long)]
        tat_ca: bool,
        /// Chỉ đọc 500 văn bản mới nhất mỗi cơ quan, năm (trang nguồn giới hạn 500 kết quả một lần
        /// tìm; mặc định lệnh tìm lại theo từng lĩnh vực để lấy đủ cả năm).
        #[arg(long)]
        moi_nhat: bool,
        #[arg(long)]
        limit: Option<usize>,
        #[arg(long, default_value_t = 1000)]
        delay_ms: u64,
        /// Chạy OCR cho PDF scan vừa tải (cần tesseract-ocr-vie), trước khi dựng KB.
        #[arg(long)]
        ocr: bool,
        #[arg(long)]
        no_build: bool,
    },
    /// Bù theo số hiệu: tra trên vanban.chinhphu.vn các văn bản đã có trong kho nhưng file nguồn không có toàn văn (không dựng KB).
    VanbanBu {
        /// Chỉ tra tối đa N số hiệu.
        #[arg(long)]
        limit: Option<usize>,
        /// Chỉ xét văn bản ban hành năm này.
        #[arg(long)]
        nam: Option<i32>,
        #[arg(long, default_value_t = 1000)]
        delay_ms: u64,
    },
    /// Thu danh sách văn bản chỉ đạo điều hành (quyết định cá biệt, thông báo, công điện, công văn)
    /// từ vanban.chinhphu.vn vào data/dieu-hanh/<năm>.json. Chỉ lấy số hiệu, ngày, trích yếu, liên kết.
    DieuHanh {
        #[arg(long, default_value_t = 2025)]
        tu_nam: i32,
        /// Mặc định là năm hiện tại.
        #[arg(long)]
        den_nam: Option<i32>,
        /// Chỉ đọc 500 văn bản mới nhất của mỗi năm (cho lần cập nhật hằng ngày).
        #[arg(long)]
        moi_nhat: bool,
        #[arg(long, default_value_t = 1000)]
        delay_ms: u64,
    },
    /// Thu án lệ của Tòa án nhân dân tối cao (anle.toaan.gov.vn), cập nhật trạng thái án lệ đã có.
    /// Bản tải về phần lớn là PDF scan: chạy `luat ocr` sau đó. Không dựng KB.
    AnLe {
        /// Dừng sau N án lệ mới.
        #[arg(long)]
        limit: Option<usize>,
        #[arg(long, default_value_t = 2000)]
        delay_ms: u64,
    },
    /// Thu danh mục điều ước quốc tế (treaty.mofa.gov.vn) vào data/dieu-uoc.json và kb/luat/dieu-uoc/.
    /// Mặc định chỉ lấy thuộc tính và liên kết; `--tai` tải thêm file toàn văn vào raw/dieuuoc/.
    DieuUoc {
        /// Tải toàn văn: điều ước đa phương, và song phương về thuế, tư pháp, đầu tư, thương mại...
        #[arg(long)]
        tai: bool,
        /// Cùng `--tai`: lấy cả nhóm còn lại (vay, viện trợ, hợp tác ngành).
        #[arg(long, requires = "tai")]
        tat_ca: bool,
        /// Cùng `--tai`: không đọc lại danh mục, chỉ tải file theo data/dieu-uoc.json.
        #[arg(long, requires = "tai")]
        chi_tai: bool,
        /// Dừng sau N điều ước tải mới.
        #[arg(long, requires = "tai")]
        limit: Option<usize>,
        #[arg(long, default_value_t = 1000)]
        delay_ms: u64,
    },
    /// Lấy nguyên văn luật Nhật Bản từ API e-Gov vào data/nuoc-ngoai/jp/, theo danh-muc.json.
    /// Không lẫn vào kho luật Việt Nam, không dựng KB.
    Nhat {
        /// Chỉ lấy các luật này (khóa trong danh-muc.json, cách nhau dấu phẩy).
        #[arg(long, value_delimiter = ',')]
        luat: Vec<String>,
        /// Không tải; soát bản dịch với nguyên văn đang có. Sai cấu trúc thì mã thoát 2.
        #[arg(long)]
        soat: bool,
        /// Không tải; ghi dấu nguyên văn vào các điều vừa dịch (điều chưa có dấu).
        #[arg(long)]
        ghi_dau: bool,
        #[arg(long, default_value_t = 1000)]
        delay_ms: u64,
    },
    /// Nhận dạng chữ (OCR) cho PDF scan, trang scan lẫn trong PDF và ảnh scan chưa có lớp chữ, rồi dựng lại KB.
    Ocr {
        /// Độ phân giải ảnh trang (300 cho bản scan thường).
        #[arg(long, default_value_t = 300)]
        dpi: u32,
        #[arg(long)]
        limit: Option<usize>,
        /// Chỉ một nguồn (tên thư mục trong raw/, vd. dieuuoc).
        #[arg(long)]
        nguon: Option<String>,
        /// Không dựng lại KB sau khi OCR.
        #[arg(long)]
        no_build: bool,
    },
    /// Dựng data/ và kb/ từ raw/ (không cần mạng).
    Build,
    /// Báo lỗi thiếu điều / văn bản bị cắt theo data/kiem-tra.json (sinh khi build); có lỗi thì thoát mã 1.
    KiemTra,
    /// Chuyển các bản gốc .doc (Word 97) sang .docx bằng LibreOffice để trích được toàn văn.
    ChuyenDoc {
        /// Không dựng lại KB sau khi chuyển.
        #[arg(long)]
        no_build: bool,
    },
    /// Tải lại file gốc của văn bản đang chờ OCR hoặc chờ chuyển .doc/.rtf (máy mới clone không có
    /// file gốc); sau đó chạy `luat chuyen-doc` và `luat ocr`.
    TaiGoc {
        /// Chỉ tải một loại: pdf (chờ OCR), word (.doc/.rtf chờ chuyển) hoặc khac (ảnh scan, HTML). Mặc định tất cả.
        #[arg(long)]
        chi: Option<String>,
        /// Tải mọi file của đúng các mã này (vd. congbao-30258,vanban-7231), kể cả bản đã trích xong,
        /// để trích lại từ file gốc.
        #[arg(long, value_delimiter = ',')]
        ma: Vec<String>,
        #[arg(long)]
        limit: Option<usize>,
        #[arg(long, default_value_t = 1000)]
        delay_ms: u64,
    },
    /// Nạp bản sao công khai của vbpl.vn (Hugging Face, CC BY 4.0): tình trạng hiệu lực vào
    /// data/vbpl/, toàn văn của văn bản kho chưa có vào raw/vbpl/. Bộ dữ liệu chưa đổi thì bỏ qua.
    /// Cần gói goi/ để không nạp trùng. Không dựng KB.
    Vbpl {
        /// Nơi giữ các tệp parquet tải về (toàn văn gần 800 MB). Mặc định <thư mục tạm>/luat-vbpl.
        #[arg(long, env = "LUAT_VBPL_TAM")]
        kho_tam: Option<PathBuf>,
        /// Loại văn bản cần nạp toàn văn, cách nhau dấu phẩy (vd. "Quyết định"). Mặc định luật,
        /// pháp lệnh, nghị định, nghị quyết, chỉ thị, thông tư.
        #[arg(long, value_delimiter = ',')]
        loai: Vec<String>,
        /// Chỉ lấy tình trạng hiệu lực (tải khoảng 15 MB).
        #[arg(long)]
        chi_tinh_trang: bool,
        /// Chỉ dựng lại noi-dung.html của văn bản đã nạp mà cả data/ lẫn goi/ đều chưa có bản trích.
        #[arg(long, conflicts_with_all = ["loai", "chi_tinh_trang", "ep"])]
        bu_goc: bool,
        /// Chạy cả khi bộ dữ liệu chưa đổi.
        #[arg(long)]
        ep: bool,
    },
    /// Ghi danh sách bản gốc cần đưa lên R2 (deploy/r2-dong-bo.sh), mỗi dòng một đường dẫn trong raw/.
    R2DanhSach { file: PathBuf },
    /// Tải PDF cho các văn bản chưa có file gốc (nguồn không có bản Word), rồi dựng lại KB.
    BoSungPdf {
        /// Chỉ xét văn bản ban hành năm này
        #[arg(long)]
        nam: Option<i32>,
        /// Chỉ xét đúng mã này (vd. congbao-472153)
        #[arg(long)]
        ma: Option<String>,
        /// Không dựng lại KB sau khi tải
        #[arg(long)]
        no_build: bool,
        #[arg(long, default_value_t = 1000)]
        delay_ms: u64,
    },
    /// Lập danh sách văn bản được viện dẫn mà kho chưa có, kèm link tìm (docs/CAN_BO_SUNG.md).
    Thieu {
        /// Số dòng hiện trong bảng markdown.
        #[arg(long, default_value_t = 300)]
        top: usize,
    },
    /// Nhập file .docx/.doc/.pdf anh tự tải (vd. từ thuvienphapluat) vào kho, ghi nguồn, rồi dựng lại KB.
    Nhap {
        /// File hoặc thư mục chứa file.
        duong_dan: PathBuf,
        /// Tên nguồn hiển thị trên web và KB.
        #[arg(long, default_value = "thuvienphapluat.vn (nhập tay)")]
        nguon: String,
        /// Link trang văn bản nơi đã tải (nên có, để người đọc đối chiếu).
        #[arg(long)]
        url: Option<String>,
        /// Số hiệu, khi máy không nhận ra (chỉ dùng khi nhập một file).
        #[arg(long)]
        so: Option<String>,
        #[arg(long)]
        loai: Option<String>,
        /// Ngày ban hành dd/mm/yyyy.
        #[arg(long)]
        ngay: Option<String>,
        #[arg(long)]
        trich_yeu: Option<String>,
        #[arg(long)]
        co_quan: Option<String>,
    },
    /// Dựng kho vectơ cho tìm theo nghĩa (mỗi điều một vectơ; chỉ tính điều mới hoặc đổi nội
    /// dung). Cần mô hình trong thư mục --mo-hinh (tải bằng deploy/tai-mo-hinh.sh).
    Nhung {
        /// Thư mục mô hình. Mặc định <root>/mo-hinh.
        #[arg(long, env = "LUAT_MO_HINH")]
        mo_hinh: Option<PathBuf>,
        /// Thư mục chỉ mục của luat-web (kho vectơ nằm trong <chỉ mục>/nghia). Mặc định <root>/.index.
        #[arg(long, env = "LUAT_INDEX")]
        index: Option<PathBuf>,
        /// Chỉ tính luật, pháp lệnh, nghị định, nghị quyết, văn bản hợp nhất (kho vectơ nhỏ hơn;
        /// thông tư, quyết định khi đó chỉ tìm được theo từ). Mặc định tính mọi văn bản.
        #[arg(long)]
        chi_goc: bool,
        /// Số luồng tính (mỗi luồng giữ một bản mô hình, khoảng 0,5 GB RAM).
        #[arg(long, default_value_t = 2, env = "LUAT_NHUNG_LUONG")]
        luong: usize,
    },
    /// In danh sách loại văn bản hỗ trợ.
    Loai,
    /// In văn bản trích từ một file .docx (kiểm tra bộ tách điều).
    Docx { file: PathBuf },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let store = Store::new(&cli.root);
    match cli.cmd {
        Cmd::Crawl {
            loai,
            max_pages,
            limit,
            full,
            pdf,
            delay_ms,
            chi_gom,
            chi_qppl,
            tu_trang,
            no_build,
        } => {
            if delay_ms < 1000 {
                bail!("--delay-ms phải từ 1000 trở lên (tôn trọng máy chủ nguồn)");
            }
            let loai: Vec<&'static str> = if loai == "all" {
                congbao::LOAI.iter().map(|(s, _)| *s).collect()
            } else {
                loai.split(',')
                    .map(|k| congbao::loai_slug(k.trim()))
                    .collect::<Result<_>>()?
            };
            let mut f = Fetcher::new(Duration::from_millis(delay_ms))?;
            let mut manifest = store.load_manifest()?;
            let opts = congbao::CrawlOpts {
                loai,
                max_pages,
                full,
                with_pdf: pdf,
                limit,
                url_filter: chi_gom,
                chi_qppl,
                tu_trang,
            };
            let st = congbao::crawl(&mut f, &store, &mut manifest, &opts)?;
            eprintln!(
                "Thu thập xong: {} văn bản mới, {} đã có, {} lỗi, {} yêu cầu HTTP.",
                st.new_docs,
                st.skipped,
                st.errors.len(),
                f.requests
            );
            for e in &st.errors {
                eprintln!("  lỗi: {e}");
            }
            if !no_build {
                // Bản .doc cần LibreOffice; máy không có thì bỏ qua, trang KB sẽ ghi chú.
                if let Err(e) = build::convert_docs(&store) {
                    eprintln!("Bỏ qua chuyển .doc: {e:#}");
                }
                run_build(&store)?;
            }
            if !st.errors.is_empty() {
                std::process::exit(2);
            }
        }
        Cmd::Build => run_build(&store)?,
        Cmd::KiemTra => {
            let v: serde_json::Value =
                serde_json::from_slice(&std::fs::read(store.root.join("data/kiem-tra.json"))?)?;
            let loi = v["so_loi"].as_u64().unwrap_or(0);
            eprintln!(
                "Kiểm tra kho: {} lỗi, {} cảnh báo (chi tiết: docs/KIEM_TRA.md).",
                loi,
                v["so_canh_bao"].as_u64().unwrap_or(0)
            );
            for d in v["van_de"].as_array().into_iter().flatten() {
                if d["loi"].as_bool() == Some(true) {
                    eprintln!(
                        "  x {} {} [{}]: {}",
                        d["so_ky_hieu"].as_str().unwrap_or(""),
                        d["id"].as_str().unwrap_or(""),
                        d["muc"].as_str().unwrap_or(""),
                        d["chi_tiet"].as_str().unwrap_or("")
                    );
                }
            }
            if loi > 0 {
                std::process::exit(1);
            }
        }
        Cmd::Vanban {
            co_quan,
            loai,
            tu_nam,
            den_nam,
            tat_ca,
            moi_nhat,
            limit,
            delay_ms,
            ocr,
            no_build,
        } => {
            if delay_ms < 1000 {
                bail!("--delay-ms phải từ 1000 trở lên (tôn trọng máy chủ nguồn)");
            }
            use chrono::Datelike;
            let co_quan = co_quan
                .split(',')
                .map(|k| {
                    luat::vanban::CO_QUAN
                        .iter()
                        .find(|(c, _, _)| *c == k.trim())
                        .map(|(c, _, _)| *c)
                        .ok_or_else(|| anyhow::anyhow!("không biết cơ quan '{k}'"))
                })
                .collect::<Result<Vec<_>>>()?;
            let mut f = Fetcher::new(Duration::from_millis(delay_ms))?;
            let mut manifest = store.load_manifest()?;
            let o = luat::vanban::VanbanOpts {
                co_quan,
                tu_nam,
                den_nam: den_nam.unwrap_or_else(|| chrono::Utc::now().year()),
                tat_ca,
                loai: luat::vanban::LOAI
                    .iter()
                    .find(|(k, _)| *k == loai.trim())
                    .map(|(k, _)| *k)
                    .ok_or_else(|| anyhow::anyhow!("không biết loại '{loai}'"))?,
                limit,
                moi_nhat,
            };
            let st = luat::vanban::crawl(&mut f, &store, &mut manifest, &o)?;
            eprintln!(
                "vanban.chinhphu.vn: {} văn bản mới, {} đã có, {} lỗi, {} yêu cầu HTTP.",
                st.new_docs,
                st.skipped,
                st.errors.len(),
                f.requests
            );
            for e in &st.errors {
                eprintln!("  lỗi: {e}");
            }
            if ocr {
                let n = luat::ocr::run(&store, 300, None, None)?;
                eprintln!("Đã OCR {n} file.");
            }
            if !no_build {
                run_build(&store)?;
            }
            if !st.errors.is_empty() {
                std::process::exit(2);
            }
        }
        Cmd::VanbanBu {
            limit,
            nam,
            delay_ms,
        } => {
            if delay_ms < 1000 {
                bail!("--delay-ms phải từ 1000 trở lên (tôn trọng máy chủ nguồn)");
            }
            let mut f = Fetcher::new(Duration::from_millis(delay_ms))?;
            let st =
                luat::vanban::bu_theo_so(&mut f, &store, &luat::vanban::BuOpts { limit, nam })?;
            eprintln!(
                "Bù theo số hiệu: đã tra {}, tải mới {}, đã có {}, không thấy {}, {} lỗi, {} yêu cầu HTTP. Chạy `luat build` để dựng lại KB.",
                st.xet,
                st.bu_duoc,
                st.da_co,
                st.khong_thay,
                st.errors.len(),
                f.requests
            );
            if !st.errors.is_empty() {
                std::process::exit(2);
            }
        }
        Cmd::DieuHanh {
            tu_nam,
            den_nam,
            moi_nhat,
            delay_ms,
        } => {
            if delay_ms < 1000 {
                bail!("--delay-ms phải từ 1000 trở lên (tôn trọng máy chủ nguồn)");
            }
            let den_nam = den_nam.unwrap_or_else(|| {
                use chrono::Datelike;
                chrono::Utc::now().year()
            });
            let mut f = Fetcher::new(Duration::from_millis(delay_ms))?;
            let st = luat::dieu_hanh::thu(
                &mut f,
                &store,
                &luat::dieu_hanh::Opts {
                    tu_nam,
                    den_nam,
                    moi_nhat,
                },
            )?;
            eprintln!(
                "Chỉ đạo điều hành: {} văn bản trong các năm đã đọc, {} mới, {} yêu cầu HTTP.",
                st.tong, st.moi, f.requests
            );
            for c in &st.cham_tran {
                eprintln!("  ! vẫn chạm trần 500 kết quả: {c} (có thể thiếu)");
            }
        }
        Cmd::AnLe { limit, delay_ms } => {
            if delay_ms < 1000 {
                bail!("--delay-ms phải từ 1000 trở lên (tôn trọng máy chủ nguồn)");
            }
            let mut f = Fetcher::new(Duration::from_millis(delay_ms))?;
            let mut manifest = store.load_manifest()?;
            let st = luat::an_le::thu(&mut f, &store, &mut manifest, limit)?;
            eprintln!(
                "Án lệ: nguồn có {}, {} mới, {} đổi thuộc tính, {} lỗi, {} yêu cầu HTTP.",
                st.tong,
                st.moi,
                st.doi,
                st.errors.len(),
                f.requests
            );
            for e in &st.errors {
                eprintln!("  lỗi: {e}");
            }
            if !st.errors.is_empty() {
                std::process::exit(2);
            }
        }
        Cmd::DieuUoc {
            tai,
            tat_ca,
            chi_tai,
            limit,
            delay_ms,
        } => {
            if delay_ms < 1000 {
                bail!("--delay-ms phải từ 1000 trở lên (tôn trọng máy chủ nguồn)");
            }
            let mut f = Fetcher::new(Duration::from_millis(delay_ms))?;
            if !chi_tai {
                let mut manifest = store.load_manifest()?;
                let st = luat::dieu_uoc::thu(&mut f, &store, &mut manifest)?;
                eprintln!(
                    "Điều ước quốc tế: {} điều ước, {} mới, {} đổi thuộc tính, {} yêu cầu HTTP.",
                    st.tong, st.moi, st.doi, f.requests
                );
            }
            if tai {
                let st = luat::dieu_uoc::tai(&mut f, &store, tat_ca, limit)?;
                eprintln!(
                    "Toàn văn điều ước: cần {}, {} mới, {} đổi thuộc tính, {} nguồn không còn file, {} lỗi, {} yêu cầu HTTP.",
                    st.can,
                    st.moi,
                    st.doi,
                    st.mat.len(),
                    st.errors.len(),
                    f.requests
                );
                for e in &st.mat {
                    eprintln!("  nguồn không còn file: {e}");
                }
                for e in &st.errors {
                    eprintln!("  lỗi: {e}");
                }
                if !st.errors.is_empty() {
                    std::process::exit(2);
                }
            }
        }
        Cmd::SoatDich { file } => {
            let mut dem: std::collections::BTreeMap<String, (usize, String)> = Default::default();
            for f in &file {
                let s = std::fs::read_to_string(f)?;
                for x in luat::web::da_ngu::dich_soat(luat::web::da_ngu::Nn::En, "", &s).1 {
                    let ten = f.file_stem().unwrap_or_default().to_string_lossy();
                    dem.entry(x).or_insert((0, ten.into_owned())).0 += 1;
                }
            }
            for (x, (n, f)) in &dem {
                // Phần giữ nguyên (hình, nội dung luật) hiện thành ◆.
                let x: String = x
                    .chars()
                    .map(|c| if c as u32 >= 0xF0000 { '◆' } else { c })
                    .collect();
                println!("{n}\t{f}\t{x}");
            }
            eprintln!("{} chuỗi chưa dịch.", dem.len());
        }
        Cmd::BanDich { ghi_dau } => {
            if ghi_dau {
                println!(
                    "Đã ghi dấu cho {} điều.",
                    luat::ban_dich::ghi_dau(&cli.root)?
                );
            }
            let k = luat::ban_dich::soat(&cli.root)?;
            for x in &k.loi {
                println!("  lỗi: {x}");
            }
            for x in &k.cu {
                println!("  nguyên văn đã đổi, cần dịch lại: {x}");
            }
            println!(
                "Bản dịch: {} văn bản, {} điều, {} lỗi, {} điều cần dịch lại.",
                k.van_ban,
                k.dieu,
                k.loi.len(),
                k.cu.len()
            );
            if !k.loi.is_empty() {
                std::process::exit(2);
            }
        }
        Cmd::Nhat {
            luat,
            soat,
            ghi_dau,
            delay_ms,
        } => {
            if ghi_dau {
                println!("Đã ghi dấu cho {} điều.", luat::nhat::ghi_dau(&cli.root)?);
            }
            if soat {
                let k = luat::nhat::soat(&cli.root)?;
                for (ten, ds) in [
                    ("lỗi", &k.loi),
                    ("cần dịch lại", &k.cu),
                    ("cần đọc lại", &k.ngo),
                ] {
                    for x in ds {
                        println!("  {ten}: {x}");
                    }
                }
                println!(
                    "Luật Nhật: đã dịch {}/{} điều, {} lỗi, {} điều cần dịch lại, {} dòng cần đọc lại số.",
                    k.dieu_da_dich, k.tong_dieu, k.loi.len(), k.cu.len(), k.ngo.len()
                );
                if !k.loi.is_empty() {
                    std::process::exit(2);
                }
            }
            if !soat && !ghi_dau {
                if delay_ms < 1000 {
                    bail!("--delay-ms phải từ 1000 trở lên (tôn trọng máy chủ nguồn)");
                }
                let mut f = Fetcher::new(Duration::from_millis(delay_ms))?;
                luat::nhat::thu(&cli.root, &mut f, &luat)?;
            }
        }
        Cmd::Ocr {
            dpi,
            limit,
            nguon,
            no_build,
        } => {
            let n = luat::ocr::run(&store, dpi, limit, nguon.as_deref())?;
            eprintln!("Đã OCR {n} file.");
            if !no_build {
                run_build(&store)?;
            }
        }
        Cmd::TaiGoc {
            chi,
            ma,
            limit,
            delay_ms,
        } => {
            if delay_ms < 1000 {
                bail!("--delay-ms phải từ 1000 trở lên");
            }
            let chi = match chi.as_deref() {
                None => None,
                Some("pdf") => Some(luat::tai_goc::Can::Pdf),
                Some("word") => Some(luat::tai_goc::Can::Word),
                Some("khac") => Some(luat::tai_goc::Can::Khac),
                Some(x) => bail!("--chi chỉ nhận pdf, word hoặc khac, không phải '{x}'"),
            };
            let mut f = Fetcher::new(Duration::from_millis(delay_ms))?;
            let st = luat::tai_goc::run(&mut f, &store, chi, &ma, limit)?;
            eprintln!(
                "Đã tải lại {} file của {} văn bản, {} file khác bản đã ghi, {} lỗi.",
                st.files,
                st.van_ban,
                st.doi_noi_dung,
                st.errors.len()
            );
            for e in &st.errors {
                eprintln!("  lỗi: {e}");
            }
            eprintln!("Tiếp theo: `luat chuyen-doc --no-build`, `luat ocr`.");
        }
        Cmd::BoSungPdf {
            nam,
            ma,
            no_build,
            delay_ms,
        } => {
            if delay_ms < 1000 {
                bail!("--delay-ms phải từ 1000 trở lên");
            }
            let mut f = Fetcher::new(Duration::from_millis(delay_ms))?;
            let n = congbao::backfill_pdf(&mut f, &store, nam, ma.as_deref())?;
            eprintln!("Đã tải {n} file.");
            if !no_build {
                run_build(&store)?;
            }
        }
        Cmd::ChuyenDoc { no_build } => {
            let n = build::convert_docs(&store)?;
            eprintln!("Đã chuyển {n} file .doc.");
            if !no_build {
                run_build(&store)?;
            }
        }
        Cmd::Nhung {
            mo_hinh,
            index,
            chi_goc,
            luong,
        } => {
            luat::nghia::chay(&store.root, mo_hinh, index, chi_goc, luong)?;
        }
        Cmd::Thieu { top } => {
            let manifest = store.load_manifest()?;
            let as_of = build::as_of(&manifest)
                .map(|t| build::vn_datetime(&t))
                .unwrap_or_else(|| "chưa rõ".into());
            let list = luat::thieu::quet(&store.root.join("data"), &manifest)?;
            luat::thieu::ghi(&store.root, &list, &as_of, top)?;
            eprintln!(
                "{} số hiệu được viện dẫn mà kho chưa có. Xem docs/CAN_BO_SUNG.md.",
                list.len()
            );
        }
        Cmd::Nhap {
            duong_dan,
            nguon,
            url,
            so,
            loai,
            ngay,
            trich_yeu,
            co_quan,
        } => {
            let files: Vec<PathBuf> = if duong_dan.is_dir() {
                let mut v: Vec<PathBuf> = std::fs::read_dir(&duong_dan)?
                    .filter_map(|e| e.ok().map(|e| e.path()))
                    .filter(|p| {
                        let n = p.to_string_lossy().to_lowercase();
                        [".docx", ".doc", ".pdf"].iter().any(|e| n.ends_with(e))
                            && !n.ends_with(build::CONVERTED_SUFFIX)
                    })
                    .collect();
                v.sort();
                v
            } else {
                vec![duong_dan]
            };
            if files.len() > 1 && (so.is_some() || url.is_some()) {
                bail!("--so và --url chỉ dùng khi nhập một file");
            }
            let o = luat::nhap::NhapOpts {
                nguon,
                url,
                so,
                loai,
                ngay,
                trich_yeu,
                co_quan,
            };
            let mut loi = 0;
            for f in &files {
                match luat::nhap::nhap_file(&store, f, &o) {
                    Ok(id) => eprintln!("Đã nhập {} -> raw/nhap/{id}", f.display()),
                    Err(e) => {
                        loi += 1;
                        eprintln!("Bỏ qua: {e:#}");
                    }
                }
            }
            run_build(&store)?;
            if loi > 0 {
                std::process::exit(2);
            }
        }
        Cmd::ThayDoi {
            doi_chieu: true,
            van_ban,
            ..
        } => doi_chieu_hop_nhat(&cli.root, van_ban.as_deref())?,
        Cmd::ThayDoi {
            thay_the: true,
            van_ban,
            ..
        } => in_thay_the(&cli.root, van_ban.as_deref())?,
        Cmd::ThayDoi { van_ban, loi, .. } => in_thay_doi(&cli.root, van_ban.as_deref(), loi)?,
        Cmd::TraLoi { ghi, bao_cao } => {
            use luat::web::tra_loi::{self, THU_MUC, THU_MUC_TINH};
            if ghi {
                let n = tra_loi::ghi_bam(&cli.root, THU_MUC)?
                    + tra_loi::ghi_bam(&cli.root, THU_MUC_TINH)?;
                eprintln!("Đã ghi băm căn cứ vào {n} file.");
            }
            let nay = tra_loi::hom_nay();
            let ds = [THU_MUC, THU_MUC_TINH].map(|tm| (tm, tra_loi::nap(&cli.root, tm)));
            if let Some(f) = bao_cao {
                std::fs::write(&f, tra_loi::bao_cao(&ds, nay))?;
                return Ok(());
            }
            let mut soat = 0;
            for (tm, t) in ds
                .iter()
                .flat_map(|(tm, v)| v.iter().map(move |t| (*tm, t)))
            {
                let tt = if tm == THU_MUC_TINH {
                    "công cụ tính"
                } else if t.duyet {
                    "đã duyệt"
                } else {
                    "bản nháp"
                };
                let l = t.ly_do_an(nay);
                if l.is_empty() {
                    println!("{:<28} {tt}, còn khớp căn cứ", t.id);
                } else {
                    soat += 1;
                    println!("{:<28} {tt}, CẦN SOÁT: {}", t.id, l.join("; "));
                }
            }
            if soat > 0 {
                std::process::exit(2);
            }
        }
        Cmd::CauHoi => {
            let (dung, bo) = luat::cau_hoi::nap(&cli.root)?;
            let so_cau: usize = dung.iter().map(|d| d.hoi.len()).sum();
            println!("{} điều dùng được, {so_cau} câu hỏi.", dung.len());
            for b in &bo {
                let d = &b.dieu;
                println!("CẦN SOÁT: {} Điều {}: {}", d.so_ky_hieu, d.so, b.ly_do);
            }
            if !bo.is_empty() {
                std::process::exit(2);
            }
        }
        Cmd::Vbpl {
            kho_tam,
            loai,
            chi_tinh_trang,
            bu_goc,
            ep,
        } => {
            let kho_tam = kho_tam.unwrap_or_else(|| std::env::temp_dir().join("luat-vbpl"));
            if bu_goc {
                luat::vbpl_nap::bu_goc(&cli.root, &kho_tam)?;
            } else {
                let o = luat::vbpl_nap::NapOpts {
                    kho_tam,
                    loai: loai.iter().map(|l| l.trim().to_string()).collect(),
                    chi_tinh_trang,
                    ep,
                };
                luat::vbpl_nap::nap(&cli.root, &o)?;
            }
        }
        Cmd::R2DanhSach { file } => {
            let (ds, byte) = luat::r2::danh_sach(&cli.root)?;
            std::fs::write(&file, ds.join("\n") + "\n")?;
            eprintln!("{} file, {:.2} GB", ds.len(), byte as f64 / 1e9);
        }
        Cmd::MucPhat => {
            let n = luat::muc_phat::ghi(&cli.root)?;
            eprintln!("Đã ghi {n} hành vi vào {}.", luat::muc_phat::FILE);
        }
        Cmd::Loai => {
            for (slug, ten) in congbao::LOAI {
                println!("{:<22} {ten}", slug.rsplit_once('-').unwrap().0);
            }
        }
        Cmd::Docx { file } => {
            let bytes = std::fs::read(&file)?;
            let blocks = luat::docx::extract_blocks(&bytes)?;
            for n in luat::structure::split(&blocks) {
                println!(
                    "## {}  [{}] ({} dòng)",
                    n.heading(),
                    n.vi_tri,
                    n.noi_dung.len()
                );
            }
        }
    }
    Ok(())
}

fn run_build(store: &Store) -> Result<()> {
    let s = build::build(store)?;
    eprintln!(
        "Đã dựng KB: {} văn bản, {} điều, {} văn bản chưa có toàn văn; kiểm tra: {} lỗi, {} cảnh báo.",
        build::fmt_num(s.docs),
        build::fmt_num(s.dieu),
        s.no_text,
        s.loi,
        s.canh_bao
    );
    if let Some(g) = &s.goi {
        eprintln!(
            "Gói {}/ (Thông tư, Quyết định; không vào git): {} văn bản, {} điều, {} chưa có toàn văn; kiểm tra: {} lỗi, {} cảnh báo.",
            build::GOI_DIR,
            build::fmt_num(g.docs),
            build::fmt_num(g.dieu),
            g.no_text,
            g.loi,
            g.canh_bao
        );
    }
    Ok(())
}

fn in_thay_the(root: &std::path::Path, van_ban: Option<&str>) -> anyhow::Result<()> {
    use luat::thay_the::{doi_chieu_ten, ghep, Doi};
    let kho = luat::thay_doi::nap(root)?;
    let chon = van_ban.map(|v| kho.tra.theo_so(v).unwrap_or(v).to_string());
    let ten = |id: &str| {
        kho.tra
            .muc(id)
            .map_or_else(|| id.to_string(), |m| format!("{} {}", m.so, m.ten))
    };
    let (mut dung, mut sai, mut tong) = (0, 0, 0);
    for c in kho.cap_thay() {
        if chon.as_ref().is_some_and(|x| *x != c.moi) {
            continue;
        }
        let moi = luat::web::search::load_doc(root, &c.moi)?;
        let cu = luat::web::search::load_doc(root, &c.cu)?;
        let (a, b) = kho.hai_ban(&moi, &cu);
        let (x, y, z) = doi_chieu_ten(&a.dieu, &b.dieu);
        dung += x;
        sai += y;
        tong += z;
        println!(
            "{}\t{}\t{}/{} điều mới có điều cũ\t{} điều cũ\ttrùng tên: đúng {x}, lệch {y} / {z}",
            ten(&c.moi),
            ten(&c.cu),
            c.ghep,
            c.tong,
            a.dieu.len()
        );
        if chon.is_none() {
            continue;
        }
        let g = ghep(&a.dieu, &b.dieu);
        let in_ = |d: &luat::sua_doi::Dieu| format!("Điều {}. {}", d.so, d.ten);
        for (d, k) in b.dieu.iter().zip(&g.moi) {
            let kia = match k {
                Doi::Cap(i) => format!("= {}", in_(&a.dieu[*i])),
                Doi::Gan(i) => format!("~ {}", in_(&a.dieu[*i])),
                Doi::Khong => "(mới)".into(),
            };
            println!("  {} {kia}", in_(d));
        }
        for (d, k) in a.dieu.iter().zip(&g.cu) {
            match k {
                Doi::Cap(_) => {}
                Doi::Gan(j) => println!("  bỏ {} ~ {}", in_(d), in_(&b.dieu[*j])),
                Doi::Khong => println!("  bỏ {}", in_(d)),
            }
        }
    }
    println!(
        "{} cặp. Ghép bằng nội dung, so với điều trùng tên: đúng {dung}, lệch {sai} / {tong}.",
        kho.cap_thay().len()
    );
    Ok(())
}

fn in_thay_doi(root: &std::path::Path, van_ban: Option<&str>, chi_loi: bool) -> anyhow::Result<()> {
    let kho = luat::thay_doi::nap(root)?;
    let mo = |id: &str| luat::web::search::load_doc(root, id).ok();
    let ten = |id: &str| {
        kho.tra
            .muc(id)
            .map_or_else(|| id.to_string(), |m| m.so.clone())
    };
    let chon = van_ban.map(|v| kho.tra.theo_so(v).unwrap_or(v).to_string());
    let (mut tong, mut duoc, mut phu_luc) = (0, 0, 0);
    for l in kho.lan_sua() {
        if chon.as_ref().is_some_and(|c| *c != l.id) {
            continue;
        }
        for s in kho.so_sanh(&l.id, mo) {
            let ok = s.muc.iter().filter(|m| m.loi.is_none()).count();
            let pl = s.muc.iter().filter(|m| m.la_phu_luc()).count();
            tong += s.muc.len() - pl;
            duoc += ok;
            phu_luc += pl;
            println!(
                "{}\t{}\t{}\t{}\t{ok}/{}\tthiếu: {}",
                ten(&l.id),
                l.id,
                l.ngay.map(|n| n.to_string()).unwrap_or_default(),
                ten(&s.goc),
                s.muc.len() - pl,
                s.thieu_lan.join(", ")
            );
            for m in &s.muc {
                if (chon.is_none() && !chi_loi) || (chi_loi && m.loi.is_none()) {
                    continue;
                }
                println!(
                    "  [{}] {} | {}",
                    m.lenh.vi_tri.nhan(),
                    m.lenh.cau.chars().take(200).collect::<String>(),
                    m.loi.unwrap_or("")
                );
                if chon.is_some() && !chi_loi {
                    for x in m.cu.iter().flatten() {
                        println!("    - {x}");
                    }
                    for x in m.moi.iter().flatten() {
                        println!("    + {x}");
                    }
                }
            }
        }
    }
    println!("Ghép được {duoc}/{tong} lệnh, thêm {phu_luc} lệnh sửa phụ lục, biểu mẫu.");
    Ok(())
}

/// Độ giống của hai đoạn theo số từ chung (hệ số Dice), bỏ dấu câu và số chú thích.
fn do_giong(a: &str, b: &str) -> f64 {
    let tu = |s: &str| {
        let mut m = std::collections::HashMap::<String, i32>::new();
        for w in luat::sua_doi::gap(s).split(|c: char| !c.is_alphabetic()) {
            if !w.is_empty() {
                *m.entry(w.to_string()).or_default() += 1;
            }
        }
        m
    };
    let (a, b) = (tu(a), tu(b));
    let tong: i32 = a.values().chain(b.values()).sum();
    let chung: i32 = a.iter().map(|(k, n)| *n.min(b.get(k).unwrap_or(&0))).sum();
    if tong == 0 {
        1.0
    } else {
        f64::from(2 * chung) / f64::from(tong)
    }
}

/// Bỏ chú thích cuối trang của văn bản hợp nhất bị nguồn trộn vào giữa điều: "Khoản này được sửa đổi
/// theo quy định tại khoản 1 Điều 1 Nghị định số ...", kể cả khi nó dính vào cuối dòng nội dung hoặc
/// tràn xuống dòng sau ("... số 45/2016/" rồi "NĐ-CP ngày ...").
fn bo_chu_thich(dong: &mut Vec<String>) {
    let mau = regex::Regex::new(concat!(
        r"(?:^|[\s.])(?:dieu|khoan|diem|cum tu|doan|noi dung)\s[^.;]{0,120}?",
        r"duoc (?:sua doi|bo sung|bai bo|thay the)[^.;]{0,60}?theo quy dinh tai (?:khoan|dieu|diem) ",
        r".*(?:nghi dinh|luat)"
    ))
    .expect("biểu thức cố định");
    let mut tran = false;
    dong.retain_mut(|l| {
        let g = luat::sua_doi::gap(l)
            .replace('đ', "d")
            .replace('ư', "u")
            .replace('ơ', "o");
        if tran && g.trim_start().starts_with("nd-cp") {
            return false;
        }
        let Some(m) = mau.find(&g) else {
            tran = false;
            return true;
        };
        tran = true;
        let n = g[..m.start()].chars().count();
        *l = l.chars().take(n).collect();
        l.chars().any(char::is_alphabetic)
    });
}

/// So bản tự gộp với các văn bản hợp nhất chính thức có trong kho.
fn doi_chieu_hop_nhat(root: &std::path::Path, chi: Option<&str>) -> anyhow::Result<()> {
    let kho = luat::thay_doi::nap(root)?;
    let (mut tong, mut khop) = (0, 0);
    for (id, ten, ngay) in luat::thay_doi::hop_nhat(root)? {
        let hn = luat::web::search::load_doc(root, &id)?;
        if chi.is_some_and(|c| c != id && c != hn.so_ky_hieu) {
            continue;
        }
        let goc = if hn.so_ky_hieu.contains("VPQH") {
            kho.tra.tim(&ten, ngay, &id).into_iter().next()
        } else {
            // Tên nghị định dài và hay trùng: dùng số hiệu văn bản gốc ghi trong bản hợp nhất.
            hn.quan_he
                .iter()
                .find(|q| q.loai == "hop_nhat")
                .and_then(|q| q.id.clone())
        };
        let Some(goc) = goc else {
            continue;
        };
        let goc = luat::web::search::load_doc(root, &goc)?;
        let ban = kho.gop_den(&goc, ngay);
        let mut ban_hn = luat::sua_doi::BanGoc::tu(&hn);
        for d in &mut ban_hn.dieu {
            bo_chu_thich(&mut d.dong);
        }
        let (mut n, mut k, mut lech) = (0, 0, Vec::new());
        for d in ban
            .dieu
            .iter()
            .filter(|d| !d.da_sua.is_empty() && d.thieu.is_empty() && d.ten != "(được bãi bỏ)")
        {
            let Some(h) = ban_hn.dieu.iter().find(|h| h.so == d.so) else {
                continue;
            };
            let t = |d: &luat::sua_doi::Dieu| format!("{} {}", d.ten, d.dong.join(" "));
            let g = do_giong(&t(d), &t(h));
            n += 1;
            if g >= 0.97 {
                k += 1;
            } else {
                lech.push(format!("Điều {} {:.2}", d.so, g));
                if chi.is_some() {
                    println!("== Điều {} ({g:.2}), sửa bởi {:?}", d.so, d.da_sua);
                    println!("  tự gộp: {}\n  hợp nhất: {}", t(d), t(h));
                }
            }
        }
        if n > 0 {
            println!(
                "{}\t{}\t{}\t{k}/{n}\t{}",
                hn.so_ky_hieu,
                ngay.map(|n| n.to_string()).unwrap_or_default(),
                goc.so_ky_hieu,
                lech.join(", ")
            );
        }
        tong += n;
        khop += k;
    }
    println!("Khớp {khop}/{tong} điều đã bị sửa.");
    Ok(())
}
