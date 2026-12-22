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
    /// Soát các trả lời soạn sẵn (data/tra-loi) với văn bản trong kho; có thẻ cần soát lại thì mã thoát 2.
    TraLoi {
        /// Ghi băm hiện tại của căn cứ vào file (chỉ chạy sau khi đã đọc lại căn cứ).
        #[arg(long)]
        ghi: bool,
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
        #[arg(long)]
        limit: Option<usize>,
        #[arg(long, default_value_t = 1000)]
        delay_ms: u64,
    },
    /// Tải PDF cho các văn bản chưa có file gốc (nguồn không có bản Word), rồi dựng lại KB.
    BoSungPdf {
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
                    "Toàn văn điều ước: cần {}, {} mới, {} đổi thuộc tính, {} lỗi, {} yêu cầu HTTP.",
                    st.can,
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
            let st = luat::tai_goc::run(&mut f, &store, chi, limit)?;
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
        Cmd::BoSungPdf { delay_ms } => {
            if delay_ms < 1000 {
                bail!("--delay-ms phải từ 1000 trở lên");
            }
            let mut f = Fetcher::new(Duration::from_millis(delay_ms))?;
            let n = congbao::backfill_pdf(&mut f, &store)?;
            eprintln!("Đã tải {n} PDF.");
            run_build(&store)?;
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
        Cmd::TraLoi { ghi } => {
            if ghi {
                let n = luat::web::tra_loi::ghi_bam(&cli.root)?;
                eprintln!("Đã ghi băm căn cứ vào {n} file.");
            }
            let mut soat = 0;
            for t in luat::web::tra_loi::nap(&cli.root) {
                let tt = if t.duyet {
                    "đã duyệt"
                } else {
                    "bản nháp"
                };
                if t.can_soat.is_empty() {
                    println!("{:<28} {tt}, còn khớp căn cứ", t.id);
                } else {
                    soat += 1;
                    println!("{:<28} {tt}, CẦN SOÁT: {}", t.id, t.can_soat.join("; "));
                }
            }
            if soat > 0 {
                std::process::exit(2);
            }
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
