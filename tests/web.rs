//! Kiểm thử web: dựng chỉ mục từ một văn bản mẫu, tìm có dấu / không dấu, dựng trang.

use luat::web::{html, App, Config};
use std::fs;
use std::sync::Arc;

/// Mỗi test dùng một thư mục riêng (`ten`) vì các test chạy song song trong cùng tiến trình.
fn fixture(ten: &str) -> std::path::PathBuf {
    // Hai bài kiểm chạy song song có thể gọi cùng một trang: số thứ tự giữ cho mỗi lần một thư mục.
    static STT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let stt = STT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let root =
        std::env::temp_dir().join(format!("luat-web-test-{ten}-{}-{stt}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("data/van-ban")).unwrap();
    let doc = serde_json::json!({
        "id": "congbao-1", "so_ky_hieu": "31/2024/QH15", "loai": "Luật", "co_quan": "QUỐC HỘI",
        "ngay_ban_hanh": "2024-01-18", "trich_yeu": "Luật Đất đai",
        "nguon": {"ten": "Công báo", "url": "https://congbao.chinhphu.vn/van-ban/x-1.htm",
                  "fetched_at": "2026-12-13T05:00:00Z", "page_sha256": "ab",
                  "files": [{"name": "a.docx", "url": "https://example.invalid/a.docx", "path": "raw/congbao/1/a.docx", "sha256": "0123456789abcdef"}]},
        "kb_path": "kb/x.md", "so_dieu": 2,
        "cau_truc": [
            {"kind": "chuong", "so": "I", "tieu_de": "QUY ĐỊNH CHUNG"},
            {"kind": "dieu", "so": "1", "tieu_de": "Phạm vi điều chỉnh", "noi_dung": ["Luật này quy định về chế độ sở hữu đất đai."]},
            {"kind": "dieu", "so": "2", "tieu_de": "Thời hạn sử dụng đất", "noi_dung": ["Đất nông nghiệp có thời hạn 50 năm.", "| A | <b> |"]}
        ]
    });
    fs::write(root.join("data/van-ban/congbao-1.json"), doc.to_string()).unwrap();
    let cat = serde_json::json!({"tong_hop_den": null, "so_van_ban": 1, "van_ban": [{
        "id": "congbao-1", "so_ky_hieu": "31/2024/QH15", "loai": "Luật", "co_quan": "QUỐC HỘI",
        "ngay_ban_hanh": "2024-01-18", "ngay_hieu_luc": null, "trich_yeu": "Luật Đất đai", "so_dieu": 2,
        "kb_path": "kb/x.md", "nguon": "https://congbao.chinhphu.vn/van-ban/x-1.htm"}]});
    fs::write(root.join("data/catalog.json"), cat.to_string()).unwrap();
    let ngay_doi = "congbao-1\t2026-12-19\tabcdef012345\n";
    fs::write(root.join("data/ngay-doi.tsv"), ngay_doi).unwrap();
    root
}

#[test]
fn search_and_render() {
    let root = fixture("tim");
    let app = App::load(Config {
        data_root: root.clone(),
        index_dir: root.join(".index"),
        base: "/luat".into(),
        goc_base: Some("https://goc.example.com".into()),
        site_url: None,
        nhat_ky: false,
        mo_hinh_dir: None,
        nhung_xa: None,
        doc_ky_xa: None,
        ai_chon_luong: 0,
        tra_loi_nhap: false,
    })
    .unwrap();

    // Tình trạng cho việc canh lỗi: chưa có mô hình thì các phần AI đều "tat".
    assert_eq!(
        luat::web::trang_thai::bao_cao(&app),
        serde_json::json!({
            "tong_hop_den": null,
            "so_van_ban": 1,
            "ai": {"tim_nghia": "tat", "nhung": "tat", "doc_ky": "tat"},
        })
    );

    // Có dấu: trúng Điều 2, có tô sáng.
    let r = app
        .search
        .search("thời hạn sử dụng đất", None, None, 0, 10)
        .unwrap();
    assert_eq!(r.hits[0].anchor, "dieu-2");
    assert!(r.hits[0].snippet_html.contains("<b>"));
    // Không dấu vẫn trúng.
    let r = app
        .search
        .search("thoi han su dung dat", None, None, 0, 10)
        .unwrap();
    assert_eq!(r.hits[0].anchor, "dieu-2");
    // Lọc năm không khớp: không có kết quả.
    let r = app
        .search
        .search("đất", Some("Luật"), Some("2020"), 0, 10)
        .unwrap();
    assert_eq!(r.total, 0);

    let d = luat::web::search::load_doc(&root, "congbao-1").unwrap();
    let page = html::van_ban(&app, &d);
    assert!(page.contains(r#"id="dieu-2""#));
    assert!(page.contains("https://goc.example.com/raw/congbao/1/a.docx"));
    assert!(page.contains("&lt;b&gt;"), "nội dung phải được thoát HTML");
    // Mỗi Điều có nút thêm vào sổ, không kèm bảng trong đoạn trích.
    assert!(page.contains(r#"data-url="/luat/van-ban/congbao-1#dieu-2""#));
    assert!(page.contains(r#"data-vb="Luật 31/2024/QH15: Luật Đất đai""#));
    assert!(page.contains(r#"data-snip="Đất nông nghiệp có thời hạn 50 năm.""#));
    assert!(page.contains(r#"id="soDrawer""#) && page.contains(r#"id="soBtn""#));
    assert!(page.contains(r#"href="/luat/static/style.css?v="#));
    // Phiếu nguồn ghi tên nguồn theo dữ liệu, không ghi cứng "Công báo".
    assert!(page.contains(r#"target="_blank">Công báo</a>"#));
    assert!(
        page.contains(r#"class="stamp""#),
        "trích thẳng từ bản gốc có SHA-256: có ấn"
    );

    // Nguồn khác (nhập tay), nội dung OCR: hiện đúng tên nguồn, cảnh báo nổi bật, không đóng ấn.
    let mut ocr = d.clone();
    ocr.nguon.ten = "thuvienphapluat.vn (nhập tay)".into();
    ocr.nguon.url = String::new();
    ocr.ghi_chu =
        Some("Nguồn chỉ có bản PDF scan; nội dung nhận dạng chữ bằng OCR, có thể sai.".into());
    let page = html::van_ban(&app, &ocr);
    assert!(page.contains("thuvienphapluat.vn (nhập tay)"));
    assert!(page.contains(r#"class="warn ocr""#));
    assert!(!page.contains(r#"class="stamp""#));
    assert!(!page.contains("Mở trang nguồn"));

    assert!(html::home(&app).contains(r#"<svg class="logo" viewBox="0 0 128 128""#));
    let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 13).unwrap();
    // Trang chủ gọn: ô tìm và bốn thẻ, phần tổng quan nằm ở trang Tổng hợp.
    let page = html::home_at(&app, today);
    for k in ["tinh", "viec", "sap", "moi"] {
        assert!(page.contains(&format!(r#"aria-controls="nh-{k}""#)));
        assert!(page.contains(&format!(r#"id="nh-{k}" role="tabpanel""#)));
    }
    assert_eq!(page.matches(r#"class="nh-k mo""#).count(), 1);
    assert!(page.contains("không có văn bản nào đang chờ ngày có hiệu lực"));
    assert!(!page.contains(r#"class="ov""#));

    // Trang Tổng hợp: các mục dựng từ danh mục; mọi neo trong menu đều có chỗ tới.
    let page = html::tong_hop_at(&app, today);
    for must in [
        "Sắp có hiệu lực",
        "Thang văn bản pháp luật",
        r#"data-y="2024" data-n="1""#,
        "Nguồn của kho",
        r#"href="/luat/danh-muc?loai=Lu%E1%BA%ADt""#,
    ] {
        assert!(page.contains(must), "trang Tổng hợp thiếu: {must}");
    }
    let neo: Vec<&str> = page
        .split(r#"href="/luat/tong-hop#"#)
        .skip(1)
        .filter_map(|x| x.split('"').next())
        .collect();
    assert_eq!(neo.len(), 6);
    for id in neo {
        assert!(page.contains(&format!(r#"id="{id}""#)), "thiếu mục #{id}");
    }
    assert!(page.contains("không có văn bản nào đang chờ ngày có hiệu lực"));
    // Dòng thời gian: kho chưa có văn bản năm 2026 nên đánh dấu năm mới nhất có văn bản.
    assert!(
        page.contains(r#"class="nay" aria-current="date" style="--h:100.0%;--i:0" data-y="2024""#)
    );
    assert!(page.contains(r#"<span>Năm 2024</span><b class="num">1</b>"#));

    // Danh mục: tìm không dấu theo tên, đếm rõ số văn bản, bảng và bộ lọc gỡ được.
    let dm = |q: &str, kieu: &str| {
        html::danh_muc(
            &app,
            &html::ListParams {
                loai: "",
                nam: "",
                lv: "",
                tt: "",
                nhom: "",
                cq: "",
                tu: None,
                q,
                sx: "",
                kieu,
                per: html::PER_DEFAULT,
                page: 9,
            },
        )
    };
    let page = dm("dat dai", "bang");
    assert!(page.contains(r#"<p class="tally num"><b>1</b>"#));
    assert!(page.contains("Đang xem <b>1–1</b> trên <b>1</b>"));
    assert!(page.contains(r#"<table class="tbl">"#) && page.contains("31/2024/QH15"));
    assert!(page.contains("Xóa hết bộ lọc"));
    assert!(dm("31/2024", "").contains(r#"<ol class="res">"#));
    assert!(dm("khong co", "").contains("Không có văn bản nào khớp"));
    assert_eq!(html::fold("Đất ĐAI"), "dat dai");

    // Gom theo văn bản (mặc định): mỗi văn bản một kết quả, đếm văn bản và điều.
    let r = app
        .search
        .search_ex(
            "thời hạn sử dụng đất",
            luat::web::search::Filt::default(),
            0,
            10,
            false,
            luat::web::search::Xem::VanBan,
        )
        .unwrap();
    assert_eq!((r.total, r.so_muc, r.nhom.len()), (1, 1, 1));
    assert_eq!(r.nhom[0].dau.hits[0].anchor, "dieu-2");
    let page = html::results(&app, "thời hạn sử dụng đất", "", "", "", 0, &r, 10);
    assert!(page.contains("1 văn bản, 1 điều khớp."));
    assert!(page.contains("<b>Nguồn</b> congbao.chinhphu.vn"));
    assert!(page.contains(r#"Điều<b class="num">2</b>"#));

    // Gom theo văn bản (mặc định): mỗi văn bản một nhóm, mở sẵn ba nhóm đầu.
    assert!(page.contains(r#"<details class="grp" open>"#));
    // Tiêu đề nhóm là loại + số hiệu; trích yếu là dòng phụ.
    assert!(page.contains(r#"<strong class="num" data-ten>Luật 31/2024/QH15</strong>"#));
    assert!(page.contains(r#"<small class="num">1 điều khớp</small>"#));
    assert!(page.contains(r#"<nav class="views""#));
    assert!(page.contains(r#"<a class="pill" href="/luat/tim?q=th%E1%BB%9Di+h%E1%BA%A1n+s%E1%BB%AD+d%E1%BB%A5ng+%C4%91%E1%BA%A5t&amp;xem=dieu">Từng điều</a>"#));
    // Nút thêm vào sổ: ẩn khi chưa có JavaScript, mang đủ dữ liệu.
    for must in [
        r#"class="so-add " type="button" hidden aria-pressed="false""#,
        r#"data-dieu="2""#,
        r#"data-title="Thời hạn sử dụng đất""#,
        r#"data-url="/luat/van-ban/congbao-1#dieu-2""#,
        r#"data-q="thời hạn sử dụng đất""#,
        r#"data-snip="Đất nông nghiệp có thời hạn 50 năm."#,
    ] {
        assert!(page.contains(must), "nút sổ ghi thiếu: {must}");
    }
    // Cột lọc: liên kết thường, giữ tham số khác, bấm lại để bỏ; có số đếm theo truy vấn.
    assert_eq!(r.loai, vec![("Luật".to_string(), 1)]);
    assert_eq!(r.nam, vec![("2024".to_string(), 1)]);
    let r = app
        .search
        .search("đất", Some("Luật"), Some("2024"), 0, 10)
        .unwrap();
    let page = html::results(&app, "đất", "Luật", "2024", "dieu", 0, &r, 10);
    assert!(page.contains(r#"<ol class="res">"#) && !page.contains(r#"class="grp""#));
    assert!(page.contains(r#"href="/luat/tim?q=%C4%91%E1%BA%A5t&amp;nam=2024&amp;xem=dieu" style="--w:100%" aria-current="true""#));
    assert!(page.contains(r#"href="/luat/tim?q=%C4%91%E1%BA%A5t&amp;loai=Lu%E1%BA%ADt&amp;xem=dieu" style="--w:100%" aria-current="true""#));
    assert!(page.contains("Xóa hết bộ lọc"));
    assert!(!page.contains(r#"<select"#));

    // Mở lại: dùng chỉ mục cũ (không dựng lại) vẫn tìm được.
    drop(app);
    let app = App::load(Config {
        data_root: root.clone(),
        index_dir: root.join(".index"),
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
    assert_eq!(
        app.search
            .search("chế độ sở hữu", None, None, 0, 5)
            .unwrap()
            .hits[0]
            .anchor,
        "dieu-1"
    );
    let _ = fs::remove_dir_all(&root);
}

/// Lỗi v0.1.0: dựng lại chỉ mục bằng cách xóa cả `index_dir` nên hỏng dưới systemd
/// (ProtectSystem=strict, ReadWritePaths=<index_dir>: chỉ ghi được bên trong, không xóa được chính nó).
/// Bản sửa giữ nguyên thư mục, chỉ dọn nội dung bên trong.
#[cfg(unix)]
#[test]
fn rebuild_keeps_index_dir() {
    use std::os::unix::fs::MetadataExt;
    let root = fixture("dung-lai");
    let index_dir = root.join("index");
    fs::create_dir_all(index_dir.join("thu-muc-cu")).unwrap();
    fs::write(index_dir.join("file-cu.bin"), b"rac").unwrap();
    fs::write(index_dir.join("thu-muc-cu/con.bin"), b"rac").unwrap();
    fs::write(index_dir.join("fingerprint"), "sai").unwrap();
    // Nhật ký câu tìm nằm trong thư mục chỉ mục nhưng không thuộc chỉ mục: phải còn sau khi dựng lại.
    fs::create_dir_all(index_dir.join("nhat-ky")).unwrap();
    fs::write(index_dir.join("nhat-ky/tim-khong-ra.tsv"), "cu\n").unwrap();
    // Giữ một tham chiếu mở tới thư mục: nếu code xóa rồi tạo lại, hệ thống tệp không thể
    // cấp lại đúng inode cũ cho thư mục mới (inode cũ vẫn đang được giữ).
    let giu = fs::File::open(&index_dir).unwrap();
    let inode = giu.metadata().unwrap().ino();

    let app = App::load(Config {
        data_root: root.clone(),
        index_dir: index_dir.clone(),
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
    let r = app
        .search
        .search("thời hạn sử dụng đất", None, None, 0, 10)
        .unwrap();
    assert_eq!(r.hits[0].anchor, "dieu-2", "chỉ mục phải dựng xong");
    assert!(
        !index_dir.join("file-cu.bin").exists(),
        "file cũ phải bị xóa"
    );
    assert!(
        !index_dir.join("thu-muc-cu").exists(),
        "thư mục con cũ phải bị xóa"
    );
    assert_ne!(
        fs::read_to_string(index_dir.join("fingerprint")).unwrap(),
        "sai"
    );
    assert_eq!(
        fs::read_to_string(index_dir.join("nhat-ky/tim-khong-ra.tsv")).unwrap(),
        "cu\n",
        "nhật ký câu tìm phải được giữ"
    );
    assert_eq!(
        fs::metadata(&index_dir).unwrap().ino(),
        inode,
        "index_dir phải giữ nguyên, không xóa rồi tạo lại"
    );
    assert!(giu.metadata().unwrap().nlink() > 0, "index_dir đã bị xóa");
    drop(giu);
    drop(app);
    let _ = fs::remove_dir_all(&root);
}

/// Chạy router thật trên cổng ngẫu nhiên rồi gọi bằng HTTP (không cần thêm thư viện kiểm thử).
fn get(base: &str, path: &str) -> reqwest::blocking::Response {
    get_site(base, path, None)
}

fn get_site(base: &str, path: &str, site_url: Option<&str>) -> reqwest::blocking::Response {
    gui(base, path, site_url, None)
}

/// `than` có thì gửi POST dạng biểu mẫu, không thì GET.
fn gui(
    base: &str,
    path: &str,
    site_url: Option<&str>,
    than: Option<&'static str>,
) -> reqwest::blocking::Response {
    let ten = format!(
        "http{}{}{}",
        base.len(),
        site_url.is_some() as u8,
        path.replace(['/', '?', '=', '.'], "-")
    );
    let root = fixture(&ten);
    let app = std::sync::Arc::new(
        App::load(Config {
            data_root: root.clone(),
            index_dir: root.join(".index"),
            base: base.into(),
            goc_base: None,
            site_url: site_url.map(Into::into),
            nhat_ky: false,
            mo_hinh_dir: None,
            nhung_xa: None,
            doc_ky_xa: None,
            ai_chon_luong: 0,
            tra_loi_nhap: false,
        })
        .unwrap(),
    );
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    std_listener.set_nonblocking(true).unwrap();
    let addr = std_listener.local_addr().unwrap();
    std::thread::spawn(move || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async move {
                let l = tokio::net::TcpListener::from_std(std_listener).unwrap();
                axum::serve(l, luat::web::router(app)).await.unwrap();
            });
    });
    let c = reqwest::blocking::Client::builder()
        .no_proxy()
        .build()
        .unwrap();
    let url = format!("http://{addr}{path}");
    match than {
        Some(t) => c
            .post(url)
            .header("content-type", "application/x-www-form-urlencoded")
            .body(t),
        None => c.get(url),
    }
    .send()
    .unwrap()
}

#[test]
fn logo_route() {
    for (base, path) in [("", "/static/logo.svg"), ("/luat", "/luat/static/logo.svg")] {
        let res = get(base, path);
        assert_eq!(res.status(), 200, "{path}");
        let h = res.headers();
        assert_eq!(h["content-type"], "image/svg+xml", "{path}");
        assert_eq!(h["cache-control"], "public, max-age=86400", "{path}");
        let body = res.text().unwrap();
        assert!(body.starts_with("<svg"), "{path}");
        assert!(!body.contains("<script"), "logo không được có script");
    }
}

/// Tên thương hiệu QLaw (tên cũ: Tra cứu luật) ở tiêu đề trang, thanh đầu trang, thẻ chia sẻ và manifest.
#[test]
fn ten_thuong_hieu_qlaw() {
    // Gốc /qlaw riêng để thư mục mẫu không trùng với các test khác (chạy song song).
    let base = "/qlaw";
    let home = get(base, "/qlaw/").text().unwrap();
    assert!(home.contains("<title>Trang chủ | QLaw</title>"), "title");
    assert!(home.contains(r#"<meta property="og:site_name" content="QLaw">"#));
    assert!(home.contains(r#"<meta property="og:title" content="Trang chủ | QLaw">"#));
    assert!(home.contains(r#"<meta name="apple-mobile-web-app-title" content="QLaw">"#));
    assert!(home.contains(r#"</svg>QLaw</a>"#), "tên ở thanh đầu trang");
    assert!(!home.contains("| Tra cứu luật</title>"));
    let hd = get(base, "/qlaw/huong-dan").text().unwrap();
    assert!(hd.contains("<title>Hướng dẫn sử dụng | QLaw</title>"));
    assert!(hd.contains("QLaw là tên mới của Luật Việt Nam"));
    let m: serde_json::Value =
        serde_json::from_str(&get(base, "/qlaw/manifest.webmanifest").text().unwrap()).unwrap();
    assert_eq!(m["short_name"], "QLaw");
    assert!(m["name"].as_str().unwrap().starts_with("QLaw"));
    let logo = get(base, "/qlaw/static/logo.svg").text().unwrap();
    assert!(logo.contains(r#"aria-label="QLaw""#));
}

/// Đọc cạnh ảnh PNG từ khối IHDR; None nếu không phải PNG.
fn png_size(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() < 24 || &b[..8] != b"\x89PNG\r\n\x1a\n" || &b[12..16] != b"IHDR" {
        return None;
    }
    let n = |i: usize| u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    Some((n(16), n(20)))
}

/// Icon QLaw: mỗi file tồn tại, là PNG, đúng cạnh; favicon.ico chứa bản 16, 32, 48.
#[test]
fn icon_qlaw_dung_kich_thuoc() {
    for (path, canh) in [
        ("/static/icons/favicon-16.png", 16),
        ("/static/icons/favicon-32.png", 32),
        ("/static/icons/favicon-48.png", 48),
        ("/static/icons/apple-touch-icon.png", 180),
        ("/static/icons/icon-192.png", 192),
        ("/static/icons/icon-512.png", 512),
        ("/static/icons/icon-maskable-512.png", 512),
    ] {
        let res = get("/qlaw", &format!("/qlaw{path}"));
        assert_eq!(res.status(), 200, "{path}");
        assert_eq!(res.headers()["content-type"], "image/png", "{path}");
        let b = res.bytes().unwrap();
        assert_eq!(png_size(&b), Some((canh, canh)), "{path}");
    }
    let ico = get("/qlaw", "/qlaw/static/icons/favicon.ico")
        .bytes()
        .unwrap();
    assert_eq!(&ico[..4], &[0, 0, 1, 0], "đầu file ICO");
    let n = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let mut canh: Vec<u8> = (0..n).map(|i| ico[6 + 16 * i]).collect();
    canh.sort_unstable();
    assert_eq!(canh, [16, 32, 48]);
    let svg = get("/qlaw", "/qlaw/static/icons/favicon.svg")
        .text()
        .unwrap();
    assert!(svg.starts_with("<svg") && !svg.contains("<script"));
}

#[test]
fn icon_routes() {
    for base in ["", "/luat"] {
        for (path, mime) in [
            ("/static/icons/favicon.ico", "image/x-icon"),
            ("/static/icons/favicon.svg", "image/svg+xml"),
            ("/static/icons/apple-touch-icon.png", "image/png"),
            ("/static/icons/icon-192.png", "image/png"),
            ("/static/icons/icon-512.png", "image/png"),
            ("/static/icons/icon-maskable-512.png", "image/png"),
            ("/favicon.ico", "image/x-icon"),
        ] {
            let path = format!("{base}{path}");
            let res = get(base, &path);
            assert_eq!(res.status(), 200, "{path}");
            assert_eq!(res.headers()["content-type"], mime, "{path}");
        }
        assert_eq!(
            get(base, &format!("{base}/static/icons/khong-co.png")).status(),
            404
        );
        let res = get(base, &format!("{base}/manifest.webmanifest"));
        assert_eq!(res.status(), 200);
        let m: serde_json::Value = serde_json::from_str(&res.text().unwrap()).unwrap();
        assert_eq!(m["start_url"], format!("{base}/"));
        assert_eq!(m["icons"].as_array().unwrap().len(), 3);
        let home = get(base, &format!("{base}/")).text().unwrap();
        assert!(home.contains(&format!(
            r#"<link rel="apple-touch-icon" href="{base}/static/icons/apple-touch-icon.png"#
        )));
        assert!(home.contains(&format!(
            r#"<link rel="manifest" href="{base}/manifest.webmanifest">"#
        )));
    }
}

#[test]
fn huong_dan_route() {
    for (base, path) in [("", "/huong-dan"), ("/luat", "/luat/huong-dan")] {
        let res = get(base, path);
        assert_eq!(res.status(), 200, "{path}");
        let body = res.text().unwrap();
        assert!(body.contains("<h1>Hướng dẫn sử dụng</h1>"), "{path}");
        assert!(
            body.contains("không phải cổng thông tin nhà nước"),
            "{path}"
        );
        // Nút ? ở đầu trang là liên kết thường tới trang này, và có hộp thoại hướng dẫn nhanh.
        let want =
            format!(r#"id="helpBtn" href="{base}/huong-dan" aria-label="Hướng dẫn sử dụng""#);
        assert!(body.contains(&want), "{path}: thiếu nút ?");
        assert!(body.contains(r#"<dialog id="helpDlg""#));
    }
}

/// Trang "Về QLaw": có ở cả hai kiểu đường dẫn, chân trang dẫn tới, không nêu tên trang tìm luật
/// nào khác và không có mục tự kể điểm yếu (chủ dự án quyết ngày 23/12/2026).
#[test]
fn ve_qlaw_route() {
    for (base, path) in [("", "/ve-qlaw"), ("/luat", "/luat/ve-qlaw")] {
        let res = get(base, path);
        assert_eq!(res.status(), 200, "{path}");
        let body = res.text().unwrap();
        assert!(body.contains("<span>Hỏi bằng lời thường.</span>"), "{path}");
        assert!(
            body.contains(r#"<th scope="col">Trang khác</th>"#),
            "{path}"
        );
        // Thanh đầu trang vẫn có ô tìm dù trang có phần đầu lớn.
        assert!(body.contains(r#"<form class="hq""#), "{path}");
        // Năm chặng đọc được khi không có JavaScript: mỗi ô số là liên kết tới một chặng.
        for n in 1..=5 {
            assert!(
                body.contains(&format!(r##"<a href="#chang-{n}">"##)),
                "{path}"
            );
            assert!(
                body.contains(&format!(r#"<div class="ve-pane" id="chang-{n}">"#)),
                "{path}"
            );
        }
        let thap = body.to_lowercase();
        for cam in [
            "thư viện pháp luật",
            "luatvietnam",
            "thuvienphapluat",
            "còn yếu",
        ] {
            assert!(!thap.contains(cam), "{path}: có chữ không được nêu: {cam}");
        }
        // Chân trang của mọi trang dẫn tới đây.
        let chan = format!(r#"<a href="{base}/ve-qlaw">Về QLaw</a>"#);
        assert!(body.contains(&chan), "{path}");
        assert!(get(base, &format!("{base}/huong-dan"))
            .text()
            .unwrap()
            .contains(&chan));
    }
    // Sitemap cần địa chỉ công khai của trang.
    let sm = get_site(
        "/luat",
        "/luat/sitemap.xml",
        Some("https://example.org/luat"),
    )
    .text()
    .unwrap();
    assert!(sm.contains("<loc>https://example.org/luat/ve-qlaw</loc>"));
    assert!(sm.contains("<loc>https://example.org/luat/en/ve-qlaw</loc>"));
}

/// Số đo ghi trên trang "Về QLaw" phải khớp bảng "Số đo máy tìm" của docs/TRANG_THAI.md.
/// Đổi số ở một nơi thì đổi nơi kia.
#[test]
fn ve_qlaw_khop_so_do() {
    use luat::web::ve::*;
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let md = std::fs::read_to_string(repo.join("docs/TRANG_THAI.md")).unwrap();
    let bang = md
        .split("## Số đo máy tìm")
        .nth(1)
        .expect("thiếu mục Số đo máy tìm");
    let bang = bang.split("\n## ").next().unwrap();
    assert!(
        bang.contains(&format!("Đo ngày {NGAY_DO} trên bản v{BAN_DO}")),
        "ngày đo hoặc bản đo trên trang lệch với docs/TRANG_THAI.md"
    );
    let dong = |dau: &str| {
        bang.lines()
            .find(|l| l.starts_with(&format!("| {dau} |")))
            .unwrap_or_else(|| panic!("docs/TRANG_THAI.md thiếu dòng: {dau}"))
    };
    for (dau, so) in [
        (
            "Văn bản đúng trong 3 kết quả đầu, có tìm theo nghĩa",
            format!("{VB_DUNG}/{SO_CAU} câu"),
        ),
        (
            "Văn bản đúng trong 3 kết quả đầu, tắt tìm theo nghĩa (`LUAT_NGHIA=0`)",
            format!("{VB_DUNG_TAT_NGHIA}/{SO_CAU} câu"),
        ),
        (
            "Điều đúng trong 3 điều đầu của trang kết quả",
            format!("{DIEU_DUNG}/{SO_CAU} câu"),
        ),
        (
            "Câu không dấu: văn bản đúng trong 3 kết quả đầu",
            format!("{KHONG_DAU_DUNG}/{SO_CAU_KHONG_DAU} câu"),
        ),
        (
            "Khối \"AI chọn\" có điều đúng, mô hình lớn",
            format!("{AI_DUNG}/{SO_CAU} câu, đứng đầu ở {AI_DUNG_DAU} câu"),
        ),
        (
            "Khối \"AI chọn\", hỏi bằng tiếng Anh",
            format!("{AI_DUNG_EN}/{SO_CAU_NGOAI} câu (đo ở v{BAN_DO_NGOAI})"),
        ),
        (
            "Khối \"AI chọn\", hỏi bằng tiếng Nhật",
            format!("{AI_DUNG_JA}/{SO_CAU_NGOAI} câu (đo ở v{BAN_DO_NGOAI})"),
        ),
        // Trang ghi "khoảng 0,2 giây" và "khoảng 3 đến 8 giây".
        ("Thời gian một lượt tìm", "trung vị 225 ms".to_string()),
        (
            "Thời gian khối \"AI chọn\", mô hình lớn 4 luồng",
            "trung vị 3,3 giây, p95 4,8 giây".to_string(),
        ),
    ] {
        let l = dong(dau);
        assert!(
            l.contains(&so),
            "trang Về QLaw ghi {so}, docs/TRANG_THAI.md ghi: {l}"
        );
    }
    // Trang dùng đúng các hằng số đó.
    let trang = luat::web::ve::trang(&load_app(&fixture("ve")));
    assert!(trang.contains(&format!("{VB_DUNG}<small>trên {SO_CAU} câu</small>")));
    assert!(trang.contains(&format!("Số đo ngày {NGAY_DO} trên bản {BAN_DO}")));
}

#[test]
fn doc_nhanh_va_tim_trong_van_ban() {
    let root = fixture("nhanh");
    let app = load_app(&root);
    let mut d = luat::web::search::load_doc(&root, "congbao-1").unwrap();
    // Hai điều: không có ô tìm trong văn bản; có lối tắt "Phạm vi điều chỉnh".
    let page = html::van_ban(&app, &d);
    assert!(!page.contains(r#"class="tvb""#));
    assert!(page.contains(r##"<nav class="dnhanh" aria-label="Đọc nhanh"><b>Đọc nhanh</b><a href="#dieu-1">Phạm vi điều chỉnh"##));
    assert!(!page.contains("sodo"));
    // Đủ năm điều: có ô tìm (ẩn khi không có JavaScript) và đủ lối tắt.
    d.cau_truc = ["Phạm vi điều chỉnh", "Đối tượng áp dụng", "Giải thích từ ngữ", "Quy định chung", "Hiệu lực thi hành"]
        .iter()
        .enumerate()
        .map(|(i, t)| {
            serde_json::from_value(serde_json::json!({"kind": "dieu", "so": format!("{}", i + 1), "tieu_de": t, "noi_dung": ["Nội dung."]}))
                .unwrap()
        })
        .collect();
    d.so_dieu = 5;
    let page = html::van_ban(&app, &d);
    assert!(page.contains(
        r#"<div class="tvb lg" role="search" aria-label="Tìm trong văn bản này" hidden><span class="lg__lens" aria-hidden="true"></span>"#
    ));
    assert_eq!(page.matches(r#"<small class="num">Điều "#).count(), 4);
    assert!(page.contains(r##"<a href="#dieu-5">Hiệu lực thi hành"##));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn header_bao_mat() {
    let res = get("/luat", "/luat/");
    let h = res.headers();
    let csp = h["content-security-policy"].to_str().unwrap();
    assert!(csp.contains("default-src 'self'"));
    assert!(
        csp.contains("script-src 'self' 'sha256-"),
        "script đầu trang phải được phép theo mã băm"
    );
    assert!(!csp.contains("script-src 'self' 'unsafe-inline'"));
    assert!(csp.contains("frame-src 'self' https://id.qhome.cloud;"));
    assert_eq!(h["x-content-type-options"], "nosniff");
    assert_eq!(h["referrer-policy"], "strict-origin-when-cross-origin");
    assert_eq!(h["x-frame-options"], "SAMEORIGIN");
}

#[test]
fn seo_cong_khai() {
    let site = Some("https://example.org/luat/");
    // Trang chính: có mô tả, canonical tuyệt đối theo site_url, không noindex.
    let body = get_site("/luat", "/luat/", site).text().unwrap();
    assert!(body.contains(r#"<meta name="description" content="Tra cứu 1 văn bản pháp luật"#));
    assert!(body.contains(r#"<link rel="canonical" href="https://example.org/luat/">"#));
    assert!(!body.contains("noindex"));
    let body = get_site("/luat", "/luat/van-ban/congbao-1", site)
        .text()
        .unwrap();
    assert!(body.contains(r#"href="https://example.org/luat/van-ban/congbao-1""#));
    // Trang kết quả tìm và danh mục có lọc: không lập chỉ mục nhưng vẫn đi theo liên kết.
    for path in ["/luat/tim?q=dat", "/luat/danh-muc?loai=Lu%E1%BA%ADt"] {
        let body = get_site("/luat", path, site).text().unwrap();
        assert!(
            body.contains(r#"<meta name="robots" content="noindex, follow">"#),
            "{path}"
        );
        assert!(!body.contains(r#"rel="canonical""#), "{path}");
    }
    let robots = get_site("/luat", "/luat/robots.txt", site).text().unwrap();
    assert!(robots.contains("Disallow: /luat/tim"));
    assert!(robots.contains("Sitemap: https://example.org/luat/sitemap.xml"));
    let res = get_site("/luat", "/luat/sitemap.xml", site);
    assert_eq!(res.status(), 200);
    let xml = res.text().unwrap();
    assert!(xml.contains(
        "<loc>https://example.org/luat/van-ban/congbao-1</loc><lastmod>2026-12-19</lastmod>"
    ));
    // Trang chủ lấy ngày của văn bản đổi gần nhất; trang không biết ngày đổi thì không ghi.
    assert!(xml.contains("<loc>https://example.org/luat/</loc><lastmod>2026-12-19</lastmod>"));
    assert!(xml.contains("<loc>https://example.org/luat/huong-dan</loc></url>"));
    // Không đặt site_url thì không có sitemap (sitemap cần URL tuyệt đối).
    assert_eq!(get("/luat", "/luat/sitemap.xml").status(), 404);
}

#[test]
fn ngay_khong_ro_va_cap_tieu_de() {
    let root = fixture("ngay1900");
    let app = App::load(Config {
        data_root: root.clone(),
        index_dir: root.join(".index"),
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
    let mut d = luat::web::search::load_doc(&root, "congbao-1").unwrap();
    d.ngay_hieu_luc = chrono::NaiveDate::from_ymd_opt(1900, 1, 1);
    d.nguon.cong_bao = Some("Công báo số 1337 ngày 2025-09-17".into());
    d.nguon.cong_bao_url = Some("https://congbao.chinhphu.vn/x".into());
    let page = html::van_ban(&app, &d);
    assert!(
        !page.contains("01/01/1900"),
        "ngày giữ chỗ 1900 phải hiện là không nêu"
    );
    assert!(page.contains("Công báo số 1337 ngày 17/09/2025"));
    // Điều nằm ngay dưới Chương (không có Mục) là cấp 3, không nhảy từ h2 xuống h4.
    assert!(page.contains(r#"<h4 aria-level="3"><span>Điều 1.</span>"#));
    drop(app);
    let _ = fs::remove_dir_all(&root);
}

/// Lỗi "(7)" ở bộ lọc loại: văn bản nguồn để trống loại. Danh mục cũ được bù loại theo số ký hiệu.
#[test]
fn bu_loai_trong() {
    let root = fixture("loai-trong");
    let p = root.join("data/catalog.json");
    let cat = fs::read_to_string(&p)
        .unwrap()
        .replace(r#""loai":"Luật""#, r#""loai":"""#)
        .replace("31/2024/QH15", "127/2013/NĐ-CP");
    fs::write(&p, cat).unwrap();
    let app = App::load(Config {
        data_root: root.clone(),
        index_dir: root.join(".index"),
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
    assert_eq!(app.loai_counts, vec![("Nghị định".to_string(), 1)]);
    let r = app.search.search("đất", None, None, 0, 10).unwrap();
    assert_eq!(r.loai, vec![("Nghị định".to_string(), 1)]);
    drop(app);
    let _ = fs::remove_dir_all(&root);
}

const LV_DAT: &str = "Đất đai, xây dựng, giao thông";
const LV_TC: &str = "Tài chính, thuế, ngân hàng";

/// Ba văn bản có lĩnh vực, tình trạng và quan hệ: congbao-1 còn hiệu lực, congbao-2 hết hiệu lực
/// (chưa xếp lĩnh vực, có 16 văn bản tác động tới nó), congbao-3 chưa có hiệu lực (hai lĩnh vực).
fn fixture_lv(ten: &str) -> std::path::PathBuf {
    let root = fixture(ten);
    let base: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("data/van-ban/congbao-1.json")).unwrap())
            .unwrap();
    let mut cat_items = vec![];
    let specs = [
        (
            "congbao-1",
            "31/2024/QH15",
            "Luật",
            "2024-01-18",
            vec![LV_DAT],
            "con_hieu_luc",
        ),
        (
            "congbao-2",
            "10/2020/NĐ-CP",
            "Nghị định",
            "2020-03-02",
            vec![],
            "het_hieu_luc",
        ),
        (
            "congbao-3",
            "05/2022/TT-BTC",
            "Thông tư",
            "2022-05-09",
            vec![LV_DAT, LV_TC],
            "chua_co_hieu_luc",
        ),
    ];
    for (id, so, loai, ngay, lv, tt) in specs {
        let mut d = base.clone();
        d["id"] = id.into();
        d["so_ky_hieu"] = so.into();
        d["loai"] = loai.into();
        d["ngay_ban_hanh"] = ngay.into();
        d["linh_vuc"] = serde_json::json!(lv);
        d["tinh_trang"] = tt.into();
        if id == "congbao-2" {
            d["quan_he"] = serde_json::json!([{"loai": "sua_doi", "so_ky_hieu": "31/2024/QH15", "id": "congbao-1"}]);
            let mut bi = vec![
                serde_json::json!({"loai": "thay_the", "so_ky_hieu": "99/2025/NĐ-CP"}),
                serde_json::json!({"loai": "thay_the", "so_ky_hieu": "05/2022/TT-BTC", "id": "congbao-3"}),
            ];
            for i in 0..14 {
                bi.push(serde_json::json!({"loai": "huong_dan", "so_ky_hieu": format!("{i}/2021/TT-BX")}));
            }
            d["bi_tac_dong"] = serde_json::json!(bi);
        }
        fs::write(root.join(format!("data/van-ban/{id}.json")), d.to_string()).unwrap();
        cat_items.push(serde_json::json!({
            "id": id, "so_ky_hieu": so, "loai": loai, "co_quan": "QUỐC HỘI", "ngay_ban_hanh": ngay,
            "ngay_hieu_luc": null, "trich_yeu": format!("Văn bản mẫu {so}"), "so_dieu": 2, "kb_path": "kb/x.md",
            "nguon": "https://congbao.chinhphu.vn/van-ban/x.htm", "linh_vuc": lv, "tinh_trang": tt}));
    }
    let cat = serde_json::json!({"tong_hop_den": null, "so_van_ban": 3, "van_ban": cat_items});
    fs::write(root.join("data/catalog.json"), cat.to_string()).unwrap();
    root
}

fn load_app(root: &std::path::Path) -> App {
    App::load(Config {
        data_root: root.to_path_buf(),
        index_dir: root.join(".index"),
        base: "/luat".into(),
        goc_base: None,
        site_url: None,
        nhat_ky: false,
        mo_hinh_dir: None,
        nhung_xa: None,
        doc_ky_xa: None,
        ai_chon_luong: 0,
        tra_loi_nhap: false,
    })
    .unwrap()
}

fn lp<'a>(lv: &'a str, tt: &'a str, loai: &'a str) -> html::ListParams<'a> {
    html::ListParams {
        loai,
        nam: "",
        lv,
        tt,
        nhom: "",
        cq: "",
        tu: None,
        q: "",
        sx: "",
        kieu: "",
        per: html::PER_DEFAULT,
        page: 0,
    }
}

#[test]
fn danh_muc_loc_linh_vuc_va_tinh_trang() {
    let root = fixture_lv("lv-dm");
    let app = load_app(&root);
    // Không lọc: chip lĩnh vực kèm số, văn bản có hai nhóm được tính ở cả hai.
    let all = html::danh_muc(&app, &lp("", "", ""));
    assert!(all.contains("Máy tự phân loại, anh chị nên đối chiếu văn bản gốc."));
    assert!(all.contains(&format!("danh-muc?lv={}", html::qs(LV_DAT))));
    assert!(all.contains(&format!("{LV_DAT}<small>2</small>")));
    assert!(all.contains(&format!("{LV_TC}<small>1</small>")));
    assert!(all.contains("Chưa xếp loại<small>1</small>"));
    assert!(all.contains("Còn hiệu lực<small>1</small>"));
    // Lọc theo nhóm: hai văn bản; mục đang lọc có liên kết gỡ.
    let f = html::danh_muc(&app, &lp(LV_DAT, "", ""));
    assert!(f.contains("<b>2</b><span>văn bản khớp bộ lọc"));
    assert!(f.contains(r#"title="Bỏ điều kiện này">"#));
    assert!(!f.contains("10/2020/NĐ-CP</b>"));
    // Chưa xếp loại.
    let none = html::danh_muc(&app, &lp("-", "", ""));
    assert!(none.contains("<b>1</b><span>văn bản khớp bộ lọc"));
    assert!(none.contains("10/2020/NĐ-CP"));
    // Tình trạng, ghép với loại: giữ cả hai tham số trong liên kết chip.
    let both = html::danh_muc(&app, &lp(LV_DAT, "chua_co_hieu_luc", "Thông tư"));
    assert!(both.contains("<b>1</b><span>văn bản khớp bộ lọc"));
    assert!(both.contains("tt=chua_co_hieu_luc"));
    let chip = format!("lv={}&amp;tt=chua_co_hieu_luc", html::qs(LV_DAT));
    assert!(both.contains("loai=Th") && both.contains(&chip), "{both}");
    // Gỡ lĩnh vực thì còn loại và tình trạng.
    assert!(both.contains("Đang lọc"));
    // Số của chip loại tính theo bộ lọc lĩnh vực.
    let het = html::danh_muc(&app, &lp("", "het_hieu_luc", ""));
    assert!(het.contains("Nghị định<small>1</small>") && !het.contains("Luật<small>0</small>"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn huy_hieu_tinh_trang() {
    let root = fixture_lv("lv-badge");
    let app = load_app(&root);
    let list = html::danh_muc(&app, &lp("", "", ""));
    assert!(list.contains(r#"<span class="stt stt-con">Còn hiệu lực</span>"#));
    assert!(list.contains(r#"<span class="stt stt-het">Hết hiệu lực</span>"#));
    assert!(list.contains(r#"<span class="stt stt-chua">Chưa có hiệu lực</span>"#));
    assert!(list.contains(r#"<li class="hit het">"#));
    let mut p = lp("", "", "");
    p.kieu = "bang";
    assert!(html::danh_muc(&app, &p).contains(r#"<tr class="het">"#));
    let d = luat::web::search::load_doc(&root, "congbao-3").unwrap();
    let page = html::van_ban(&app, &d);
    assert!(page.contains(r#"<h1 class="title">"#) && page.contains("stt-chua"));
    assert!(page.contains(&format!(r#"href="/luat/danh-muc?lv={}""#, html::qs(LV_TC))));
    assert!(!page.contains("warn het"));
    // Tìm: huy hiệu ở kết quả, cột lọc có Lĩnh vực và Tình trạng kèm số.
    let r = app
        .search
        .search_ex(
            "đất",
            luat::web::search::Filt::default(),
            0,
            10,
            false,
            luat::web::search::Xem::Dieu,
        )
        .unwrap();
    fn f<'a>(lv: &'a str, tt: &'a str) -> luat::web::search::Filt<'a> {
        luat::web::search::Filt {
            lv,
            tt,
            ..Default::default()
        }
    }
    let page = html::results_ex(&app, "đất", f("", ""), "dieu", 0, &r, 10);
    assert!(page.contains("stt-het") && page.contains("Chỉ văn bản còn hiệu lực"));
    assert!(page.contains("<h2>Lĩnh vực</h2>") && page.contains("<h2>Tình trạng</h2>"));
    // Số đếm theo văn bản: nhóm có hai văn bản gấp đôi nhóm có một.
    let n = |v: &[(String, usize)], k: &str| v.iter().find(|x| x.0 == k).map_or(0, |x| x.1);
    assert!(n(&r.lv, "-") > 0 && n(&r.lv, LV_DAT) == 2 * n(&r.lv, "-"));
    assert_eq!(n(&r.tt, "con_hieu_luc"), n(&r.tt, "het_hieu_luc"));
    // Lọc lĩnh vực trên /tim: tổng và đếm của nhóm khác đổi theo; liên kết giữ tham số.
    let r2 = app
        .search
        .search_ex(
            "đất",
            f(LV_DAT, "chua_co_hieu_luc"),
            0,
            10,
            false,
            luat::web::search::Xem::Dieu,
        )
        .unwrap();
    assert!(r2.hits.iter().all(|h| h.id == "congbao-3"));
    let page2 = html::results_ex(&app, "đất", f(LV_DAT, "chua_co_hieu_luc"), "", 0, &r2, 10);
    assert!(page2.contains("tt=chua_co_hieu_luc") && page2.contains("Xóa hết bộ lọc"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn van_ban_lien_quan_va_het_hieu_luc() {
    let root = fixture_lv("lv-rel");
    let app = load_app(&root);
    let mut d = luat::web::search::load_doc(&root, "congbao-2").unwrap();
    let page = html::van_ban(&app, &d);
    // Cảnh báo hết hiệu lực, có nhắc mục liên quan vì văn bản có quan hệ.
    assert!(page.contains("Văn bản này được ghi nhận đã hết hiệu lực (tự phân loại)."));
    assert!(page.contains(r##"<a href="#lien-quan">Văn bản liên quan</a>"##));
    // Khối liên quan: có liên kết khi id có trong danh mục, văn bản thường khi không.
    assert!(page.contains(r#"id="lien-quan""#));
    assert!(page.contains("Văn bản này tác động tới") && page.contains("Bị tác động bởi"));
    assert!(page.contains(r#"<a class="num" href="/luat/van-ban/congbao-1">31/2024/QH15</a>"#));
    assert!(page.contains(r#"<span class="num">99/2025/NĐ-CP</span>"#));
    assert!(page.contains("Sửa đổi, bổ sung") && page.contains("Bị làm hết hiệu lực bởi"));
    // Cắt ở 12 mục, phần còn lại trong "Xem thêm".
    assert!(page.contains("Xem thêm 4 văn bản"));
    // Sơ đồ vòng tròn chương đã bỏ (16/12/2026) không quay lại; sơ đồ quan hệ giữa các văn bản là
    // phần khác, thu gọn sẵn.
    assert!(!page.contains(r#"class="sr""#));
    assert!(page.contains(r#"<details class="sodo"><summary>Sơ đồ quan hệ"#));
    // Văn bản không quan hệ, còn hiệu lực: không có khối, không có cảnh báo, không có nút ngoài.
    let d1 = luat::web::search::load_doc(&root, "congbao-1").unwrap();
    let p1 = html::van_ban(&app, &d1);
    assert!(!p1.contains("id=\"lien-quan\"") && !p1.contains("warn het"));
    // Hết hiệu lực nhưng không có quan hệ: cảnh báo không nhắc mục liên quan.
    d.quan_he.clear();
    d.bi_tac_dong.clear();
    let p = html::van_ban(&app, &d);
    assert!(p.contains("warn het") && !p.contains("href=\"#lien-quan\""));
    assert!(!p.contains("class=\"sr\""));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn tong_hop_theo_linh_vuc_va_du_lieu_cu() {
    let root = fixture_lv("lv-home");
    let app = load_app(&root);
    let th = html::tong_hop(&app);
    assert!(th.contains(r#"<section id="linh-vuc""#));
    assert_eq!(th.matches(r#"class="g lvc"#).count(), 13);
    assert!(th.contains(r#"href="/luat/danh-muc?lv=-""#));
    // Lối vào theo tình huống nằm ở thẻ của trang chủ; chân trang có liên kết mã nguồn.
    let home = html::home(&app);
    assert!(home.contains(r#"<h2>Việc hay tra</h2>"#) && home.contains("Đăng kiểm ô tô"));
    assert!(home.contains(r#"<a class="gh" href="https://github.com/mquan1192/luat-Vietnam""#));
    assert!(
        home.contains(r#"data-gy autocomplete="off""#) && !home.contains("<datalist"),
        "danh sách gợi ý do app.js dựng, không dùng datalist"
    );
    let _ = fs::remove_dir_all(&root);
    // Dữ liệu cũ, không có ba trường mới: mọi trang vẫn dựng được và không có huy hiệu.
    let root = fixture("lv-cu");
    let app = load_app(&root);
    let list = html::danh_muc(&app, &lp("", "", ""));
    assert!(list.contains("Luật Đất đai") && !list.contains("stt"));
    let d = luat::web::search::load_doc(&root, "congbao-1").unwrap();
    let page = html::van_ban(&app, &d);
    assert!(!page.contains("stt") && !page.contains("lien-quan") && !page.contains("warn het"));
    // Nút ở tiêu đề điều gọn thành biểu tượng (nhãn vẫn đọc được bằng trình đọc màn hình); có nút in.
    assert!(page.contains(r#"<span class="hb"><button class="so-add ic" type="button" hidden"#));
    assert!(page.contains(r#"<button class="inb" type="button" hidden title="In điều này">"#));
    assert!(
        page.contains(r##"<a class="tonguon" href="#nguon">"##)
            && page.contains(r#"<div class="box" id="nguon">"#)
    );
    assert!(page.contains(r#"<span class="cochu" role="group" aria-label="Cỡ chữ" hidden>"#));
    let r = app.search.search("đất", None, None, 0, 10).unwrap();
    assert!(r.total > 0);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn tim_dieu_va_hieu_luc_trong_cau() {
    // "Điều 2 Luật Đất đai" mở thẳng văn bản (neo #dieu-2 nằm ở Location, trình duyệt tự cuộn).
    let r = get(
        "/luat",
        "/luat/tim?q=%C4%90i%E1%BB%81u+2+Lu%E1%BA%ADt+%C4%90%E1%BA%A5t+%C4%91ai",
    );
    assert_eq!(r.url().path(), "/luat/van-ban/congbao-1");
    // Không dấu, viết tắt số hiệu.
    let r = get("/luat", "/luat/tim?q=dieu+1+luat+31%2F2024");
    assert_eq!(r.url().path(), "/luat/van-ban/congbao-1");
    // "còn hiệu lực" trong câu thành bộ lọc.
    let r = get(
        "/luat",
        "/luat/tim?q=%C4%91%E1%BA%A5t+%C4%91ai+c%C3%B2n+hi%E1%BB%87u+l%E1%BB%B1c",
    );
    assert!(r.url().query().unwrap().contains("tt=con_hieu_luc"));
    assert!(!r.url().query().unwrap().contains("hi%E1%BB%87u"));
}

#[test]
fn tim_mo_rong_dong_nghia() {
    let root = fixture("morong");
    let p = root.join("data/van-ban/congbao-1.json");
    let doc = fs::read_to_string(&p).unwrap().replace(
        "chế độ sở hữu đất đai",
        "cấp giấy chứng nhận quyền sử dụng đất",
    );
    fs::write(&p, doc).unwrap();
    let app = load_app(&root);
    // "sổ đỏ" không có trong văn bản nhưng khớp "quyền sử dụng đất" qua từ điển.
    let r = app
        .search
        .search_ex(
            "sổ đỏ",
            Default::default(),
            0,
            10,
            false,
            luat::web::search::Xem::VanBan,
        )
        .unwrap();
    assert_eq!(r.total, 1);
    assert_eq!(r.mo_rong[0].go, "sổ đỏ");
    let page = html::results_ex(&app, "sổ đỏ", Default::default(), "", 0, &r, 20);
    assert!(page.contains(r#"<div class="ctim-n" id="ctim">"#) && page.contains("dung=1"));
    // Tìm đúng từ đã gõ: không mở rộng, không ra.
    let f = luat::web::search::Filt {
        dung: true,
        ..Default::default()
    };
    let r = app
        .search
        .search_ex("sổ đỏ", f, 0, 10, false, luat::web::search::Xem::VanBan)
        .unwrap();
    assert_eq!(r.total, 0);
    assert!(r.mo_rong.is_empty());
    // Trang không có kết quả: lối đi tiếp thay cho một câu chung chung.
    let f = luat::web::search::Filt {
        dung: true,
        loai: "Nghị định",
        ..Default::default()
    };
    let page = html::results_ex(&app, "\"sổ đỏ\"", f, "", 0, &r, 20);
    assert!(page.contains(r#"<div class="empty khong">"#));
    assert!(
        page.contains(
            r#"<a href="/luat/tim?q=%22s%E1%BB%95+%C4%91%E1%BB%8F%22&amp;dung=1">Xóa hết bộ lọc</a>"#
        ),
        "{page}"
    );
    assert!(page.contains("Bỏ ngoặc kép: <a"));
    // Gợi ý khi gõ: số hiệu (có chữ số), tên luật; quá ngắn thì không gợi ý.
    let g = luat::web::goi_y(&app, "31/20");
    assert_eq!(g[0].0, "31/2024/QH15");
    assert_eq!(g[0].2, "/luat/van-ban/congbao-1");
    assert!(luat::web::goi_y(&app, "dat dai")
        .iter()
        .any(|(v, l, _)| v == "31/2024/QH15" && l == "Luật Đất đai (2024)"));
    assert!(luat::web::goi_y(&app, "d").is_empty());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn khoan_diem_va_lien_ket() {
    use html::{dong_loai, Dong};
    assert_eq!(
        dong_loai("2. Giấy tờ phải xuất trình"),
        Dong::Khoan("2", "Giấy tờ phải xuất trình")
    );
    assert_eq!(
        dong_loai("đ) Trường hợp khác;"),
        Dong::Diem("đ", "Trường hợp khác;")
    );
    assert_eq!(dong_loai("- Gạch đầu dòng"), Dong::Gach);
    assert_eq!(dong_loai("2024. Năm"), Dong::Thuong);
    assert_eq!(dong_loai("1.1. Mục con"), Dong::Thuong);

    let root = fixture("khoan");
    let app = load_app(&root);
    let mut d = luat::web::search::load_doc(&root, "congbao-1").unwrap();
    d.cau_truc[2].noi_dung = vec![
        "Đất được sử dụng như sau:".into(),
        "1. Đất nông nghiệp có thời hạn 50 năm.".into(),
        "a) Trường hợp theo điểm b khoản 1 Điều này;".into(),
        "b) Trường hợp tại Điều 1 Luật này và Điều 5 của Luật Nhà ở.".into(),
        "- gạch dưới điểm".into(),
        "2. Căn cứ Luật số 31/2024/QH15 và Nghị định 99/2099/NĐ-CP.".into(),
    ];
    let page = html::van_ban(&app, &d);
    assert!(page.contains(r##"<p class="k" id="dieu-2-k1"><a class="kn" href="#dieu-2-k1""##));
    assert!(page.contains(r#"<p class="d" id="dieu-2-k1-a">"#));
    assert!(page.contains(r#"<p class="g gd">"#));
    // Trỏ trong văn bản: tới đúng điểm, tới điều khác của "Luật này".
    assert!(page.contains(r##"<a class="xr" href="#dieu-2-k1-b">điểm b khoản 1 Điều này</a>"##));
    assert!(page.contains(r##"<a class="xr" href="#dieu-1">Điều 1</a> Luật này"##));
    // "Điều 5 của Luật Nhà ở" là văn bản khác: không nối.
    assert!(!page.contains(r##"href="#dieu-5""##));
    // Chính văn bản này, hoặc số hiệu không có trong kho: không nối.
    assert!(!page.contains(r#"class="xr" href="/luat/van-ban/congbao-1""#));
    assert!(page.contains("Nghị định 99/2099/NĐ-CP"));
    let _ = fs::remove_dir_all(&root);
}

/// Ba văn bản để thử phần ngoài điều, cơ quan ban hành, tìm theo tên và sắp theo ngày.
fn fixture_ngoai_dieu(ten: &str) -> std::path::PathBuf {
    let root = fixture(ten);
    let _ = fs::remove_file(root.join("data/van-ban/congbao-1.json"));
    let nguon = serde_json::json!({"ten": "Công báo", "url": "https://congbao.chinhphu.vn/van-ban/x.htm",
        "fetched_at": "2026-12-13T05:00:00Z", "page_sha256": "ab", "files": []});
    let docs = [
        serde_json::json!({
        "id": "a", "so_ky_hieu": "15/2016/TT-BYT", "loai": "Thông tư", "co_quan": "BỘ Y TẾ",
        "ngay_ban_hanh": "2016-05-15", "trich_yeu": "Quy định về bệnh nghề nghiệp được hưởng bảo hiểm xã hội",
        "nguon": nguon, "kb_path": "kb/a.md", "so_dieu": 1,
        "cau_truc": [
            {"kind": "dieu", "so": "1", "tieu_de": "Danh mục", "noi_dung": ["Danh mục bệnh nghề nghiệp quy định tại Phụ lục."]},
            {"kind": "cuoi", "noi_dung": ["Nơi nhận: Văn phòng Chính phủ; lưu trữ bụi phổi silic."]},
            {"kind": "phu_luc", "so": "1", "tieu_de": "HƯỚNG DẪN CHẨN ĐOÁN", "noi_dung": [
                "Căn cứ Luật an toàn vệ sinh lao động về amiăng;",
                "Bệnh bụi phổi silic là bệnh xơ hóa phổi do hít phải bụi chứa silic tự do.",
                "| Thời gian tiếp xúc | 5 năm |"]}
        ]}),
        serde_json::json!({
        "id": "b", "so_ky_hieu": "88/2020/NĐ-CP", "loai": "Nghị định", "co_quan": "CHÍNH PHỦ",
        "ngay_ban_hanh": "2020-07-28", "trich_yeu": "Quy định chi tiết về bảo hiểm tai nạn lao động",
        "nguon": nguon, "kb_path": "kb/b.md", "so_dieu": 1,
        "cau_truc": [
            {"kind": "dieu", "so": "1", "tieu_de": "Chế độ", "noi_dung": ["Người mắc bệnh nghề nghiệp được hưởng chế độ theo quy định."]}
        ]}),
        serde_json::json!({
        "id": "c", "so_ky_hieu": "2360/QĐ-TTg", "loai": "Quyết định", "co_quan": "THỦ TƯỚNG CHÍNH PHỦ",
        "ngay_ban_hanh": "2026-10-20", "trich_yeu": "Phê duyệt Kế hoạch phát triển hạ tầng",
        "nguon": nguon, "kb_path": "kb/c.md", "so_dieu": 0,
        "cau_truc": [
            {"kind": "mo_dau", "noi_dung": ["THỦ TƯỚNG CHÍNH PHỦ", "Số: 2360/QĐ-TTg", "QUYẾT ĐỊNH", "Phê duyệt Kế hoạch", "Căn cứ Luật Tổ chức Chính phủ;", "Theo đề nghị của Bộ trưởng;",
                "QUYẾT ĐỊNH:", "Xây dựng trung tâm đào tạo nhân lực lò phản ứng nước nhẹ tại Ninh Thuận."]}
        ]}),
    ];
    let mut cat = vec![];
    for d in &docs {
        let id = d["id"].as_str().unwrap();
        fs::write(root.join(format!("data/van-ban/{id}.json")), d.to_string()).unwrap();
        cat.push(serde_json::json!({
            "id": id, "so_ky_hieu": d["so_ky_hieu"], "loai": d["loai"], "co_quan": d["co_quan"],
            "ngay_ban_hanh": d["ngay_ban_hanh"], "ngay_hieu_luc": null, "trich_yeu": d["trich_yeu"],
            "so_dieu": d["so_dieu"], "kb_path": d["kb_path"], "nguon": "https://congbao.chinhphu.vn/van-ban/x.htm"}));
    }
    let cat = serde_json::json!({"tong_hop_den": null, "so_van_ban": 3, "van_ban": cat});
    fs::write(root.join("data/catalog.json"), cat.to_string()).unwrap();
    root
}

#[test]
fn tim_ngoai_dieu_co_quan_ten_va_ngay() {
    use luat::web::search::{Filt, Xem};
    let root = fixture_ngoai_dieu("ngoai-dieu");
    let app = load_app(&root);
    let tim = |q: &str, f: Filt| {
        app.search
            .search_ex(q, f, 0, 10, false, Xem::VanBan)
            .unwrap()
    };

    // Nội dung chỉ có trong phụ lục: tìm ra, trỏ đúng neo của phụ lục; phần "Nơi nhận" không nạp.
    let r = tim("bụi phổi silic", Default::default());
    assert_eq!(r.total, 1);
    let dau = &r.nhom[0].dau;
    assert_eq!((dau.id.as_str(), dau.so_dieu, dau.so_doan), ("a", 0, 1));
    assert_eq!(
        (dau.hits[0].kind.as_str(), dau.hits[0].anchor.as_str()),
        ("doan", "m2")
    );
    let page = html::results_ex(&app, "bụi phổi silic", Default::default(), "", 0, &r, 20);
    assert!(
        page.contains("1 đoạn khớp ngoài các điều") && page.contains("Phụ lục"),
        "{page}"
    );
    assert!(page.contains("/luat/van-ban/a#m2"), "{page}");
    // Dòng căn cứ ban hành không phải nội dung quy định: không nạp.
    assert_eq!(tim("amiăng", Default::default()).total, 0);
    // Văn bản không chia điều: nội dung sau 6 đoạn mở đầu vẫn tìm được.
    let r = tim("lò phản ứng nước nhẹ", Default::default());
    assert_eq!(r.nhom[0].dau.id, "c");
    assert_eq!(r.nhom[0].dau.hits[0].anchor, "m0");
    // Điều khớp xếp trên đoạn ngoài điều khớp ngang nhau.
    let r = app
        .search
        .search_ex(
            "bệnh nghề nghiệp",
            Default::default(),
            0,
            10,
            false,
            Xem::Dieu,
        )
        .unwrap();
    assert_eq!(r.hits[0].kind, "dieu");

    // Cơ quan ban hành: đếm theo tên chuẩn và lọc được.
    let r = tim("bệnh nghề nghiệp", Default::default());
    assert_eq!(r.total, 2);
    assert!(r.cq.contains(&("Bộ Y tế".to_string(), 1)), "{:?}", r.cq);
    assert!(r.cq.contains(&("Chính phủ".to_string(), 1)), "{:?}", r.cq);
    let f = Filt {
        cq: "Chính phủ",
        ..Default::default()
    };
    let r = tim("bệnh nghề nghiệp", f);
    assert_eq!((r.total, r.nhom[0].dau.id.as_str()), (1, "b"));
    let page = html::results_ex(&app, "bệnh nghề nghiệp", f, "", 0, &r, 20);
    assert!(
        page.contains("Cơ quan ban hành") && page.contains("cq=Ch%C3%ADnh+ph%E1%BB%A7"),
        "{page}"
    );

    // Chỉ tìm trong tên văn bản.
    let f = Filt {
        td: true,
        ..Default::default()
    };
    let r = tim("bệnh nghề nghiệp", f);
    assert_eq!((r.total, r.nhom[0].dau.id.as_str()), (1, "a"));
    let page = html::results_ex(&app, "bệnh nghề nghiệp", f, "", 0, &r, 20);
    assert!(
        page.contains("1 văn bản có tên khớp") && page.contains("td=1"),
        "{page}"
    );
    assert_eq!(tim("chế độ", f).total, 0);

    // Sắp theo ngày ban hành, trong các văn bản khớp tốt.
    let sx = |q: &str, sx: &'static str| {
        tim(
            q,
            Filt {
                sx,
                ..Default::default()
            },
        )
    };
    let (moi, cu) = (sx("quy định", "moi"), sx("quy định", "cu"));
    assert_eq!(
        (moi.nhom[0].dau.id.as_str(), cu.nhom[0].dau.id.as_str()),
        ("b", "a")
    );
    // Văn bản chỉ nhắc thoáng qua (điểm dưới nửa văn bản khớp nhất) không chen lên đầu vì mới hơn.
    let moi = sx("bệnh nghề nghiệp", "moi");
    assert_eq!((moi.nhom[0].dau.id.as_str(), moi.bo_yeu), ("a", 1));
    let page = html::results_ex(
        &app,
        "bệnh nghề nghiệp",
        Filt {
            sx: "moi",
            ..Default::default()
        },
        "",
        0,
        &moi,
        20,
    );
    assert!(page.contains("1 mục khớp yếu hơn không hiện"), "{page}");

    // Trang văn bản có neo cho phần ngoài điều.
    let doc = html::van_ban(&app, &luat::web::search::load_doc(&root, "a").unwrap());
    assert!(doc.contains(r#"id="m2""#), "thiếu neo phụ lục");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn nhat_ky_cau_tim_khong_ra() {
    let root = fixture("nhat-ky");
    let index_dir = root.join(".index");
    let app = std::sync::Arc::new(
        App::load(Config {
            data_root: root.clone(),
            index_dir: index_dir.clone(),
            base: String::new(),
            goc_base: None,
            site_url: None,
            nhat_ky: true,
            mo_hinh_dir: None,
            nhung_xa: None,
            doc_ky_xa: None,
            ai_chon_luong: 0,
            tra_loi_nhap: false,
        })
        .unwrap(),
    );
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    std_listener.set_nonblocking(true).unwrap();
    let addr = std_listener.local_addr().unwrap();
    std::thread::spawn(move || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async move {
                let l = tokio::net::TcpListener::from_std(std_listener).unwrap();
                axum::serve(l, luat::web::router(app)).await.unwrap();
            });
    });
    let c = reqwest::blocking::Client::builder()
        .no_proxy()
        .build()
        .unwrap();
    let goi = |q: &str| {
        c.get(format!("http://{addr}/tim"))
            .query(&[("q", q)])
            .header("x-forwarded-for", "203.0.113.9")
            .send()
            .unwrap()
            .status()
    };
    assert_eq!(goi("Hợp đồng   tương lai"), 200); // không có kết quả: ghi
    assert_eq!(goi("đất đai"), 200); // có kết quả: không ghi
    assert_eq!(goi("ai đó a@example.com"), 200); // có vẻ thông tin cá nhân: không ghi
    let s = fs::read_to_string(index_dir.join("nhat-ky/tim-khong-ra.tsv")).unwrap();
    let dong: Vec<&str> = s.lines().collect();
    assert_eq!(dong.len(), 1, "{s}");
    let cot: Vec<&str> = dong[0].split('\t').collect();
    assert_eq!(cot.len(), 3);
    assert_eq!((cot[1], cot[2]), ("khong", "hợp đồng tương lai"));
    // Không có địa chỉ IP hay giờ phút trong nhật ký.
    assert!(!s.contains("203.0.113.9") && cot[0].len() == 10, "{s}");

    // Không có khối "AI chọn" thì không có gì để báo sai: gửi thẳng vào đường dẫn cũng không ghi.
    let r = c
        .post(format!("http://{addr}/phan-hoi"))
        .form(&[
            ("q", "Ly hôn đơn phương"),
            ("noi_dung", "Điều này không nói về ly hôn"),
        ])
        .send()
        .unwrap();
    assert_eq!(r.status(), 409);
    let s = fs::read_to_string(index_dir.join("nhat-ky/tim-khong-ra.tsv")).unwrap();
    assert_eq!(s.lines().count(), 1, "{s}");

    // Không có mô hình xếp lại: đường dẫn trả 204, trang kết quả không có khung "AI chọn".
    let ai = c
        .get(format!("http://{addr}/tim/ai"))
        .query(&[("q", "thời hạn sử dụng đất")])
        .send()
        .unwrap();
    assert_eq!(ai.status(), 204);
    let trang = c
        .get(format!("http://{addr}/tim"))
        .query(&[("q", "thời hạn sử dụng đất")])
        .send()
        .unwrap()
        .text()
        .unwrap();
    assert!(!trang.contains(r#"class="kd aichon""#));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn ai_chon_xep_hang_khong_chan_trang_khac() {
    use luat::web::{ai_chon::AiChon, hang_cho::Cua};
    use std::sync::{atomic::AtomicUsize, atomic::Ordering, mpsc, Mutex};
    use std::time::Duration;
    let root = fixture("ai-hang");
    let mut app = load_app(&root);
    // Mô hình giả: mỗi lượt chấm phải đợi một tín hiệu mới xong.
    let (mo, doi) = mpsc::channel::<bool>();
    let doi = Mutex::new(doi);
    let so_cham = Arc::new(AtomicUsize::new(0));
    let dem = so_cham.clone();
    app.ai_chon = Some(
        AiChon::voi(
            Some(Box::new(move |_, van| {
                dem.fetch_add(1, Ordering::SeqCst);
                anyhow::ensure!(doi.lock().unwrap().recv()?, "mô hình lỗi (thử)");
                Ok(vec![1.0; van.len()])
            })),
            None,
        )
        .unwrap(),
    );
    app.cua_tim = Cua::moi(1, 0, Duration::from_millis(50));
    let app = Arc::new(app);
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    std_listener.set_nonblocking(true).unwrap();
    let addr = std_listener.local_addr().unwrap();
    let app2 = app.clone();
    std::thread::spawn(move || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let l = tokio::net::TcpListener::from_std(std_listener).unwrap();
                axum::serve(l, luat::web::router(app2)).await.unwrap();
            });
    });
    let c = reqwest::blocking::Client::builder()
        .no_proxy()
        .build()
        .unwrap();
    let goi = |duong: &str, q: &str| {
        let r = c
            .get(format!("http://{addr}/luat{duong}"))
            .query(&[("q", q)])
            .send()
            .unwrap();
        (r.status().as_u16(), r.text().unwrap())
    };
    let toi_xong = |q: &str| loop {
        let r = goi("/tim/ai", q);
        if r.0 != 202 {
            return r;
        }
    };

    let (ma, chu) = goi("/tim/ai", "thời hạn sử dụng đất");
    assert_eq!(ma, 202);
    assert!(chu.contains("đang đọc"), "{chu}");
    let (ma, chu) = goi("/tim/ai", "đất nông nghiệp");
    assert_eq!(ma, 202);
    assert!(chu.contains("phía trước còn 1 câu"), "{chu}");
    // AI đang bận: trang tìm và trang văn bản vẫn trả lời.
    let (ma, trang) = goi("/tim", "thời hạn sử dụng đất");
    assert_eq!(ma, 200);
    assert!(trang.contains(r#"class="kd aichon""#));
    // Khung chờ có dòng ba bước, robot và hai ô giữ chỗ; ba thứ này ẩn với trình đọc màn hình.
    assert!(trang.contains(r#"<ol class="aichon-buoc" aria-hidden="true"><li class="xong">"#));
    assert!(
        trang.contains(r#"<div class="rb" aria-hidden="true">"#)
            && trang.contains(r#"<div class="aichon-sk" aria-hidden="true"><i></i><i></i></div>"#)
    );
    assert_eq!(goi("/van-ban/congbao-1", "").0, 200);

    mo.send(true).unwrap();
    // Cùng câu, khác chữ hoa và khoảng trắng: dùng lại kết quả.
    let (ma, chu) = toi_xong("Thời hạn  sử dụng ĐẤT");
    assert_eq!(ma, 200);
    assert!(chu.contains(r#"class="aichon-ds""#), "{chu}");
    mo.send(false).unwrap();
    assert_eq!(toi_xong("đất nông nghiệp").0, 500);
    assert_eq!(so_cham.load(Ordering::SeqCst), 2);

    // Hết lượt tìm: trang báo đang đông, không treo.
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let phep = rt.block_on(app.cua_tim.vao()).unwrap();
    let r = c
        .get(format!("http://{addr}/luat/tim"))
        .query(&[("q", "thời hạn sử dụng đất")])
        .send()
        .unwrap();
    assert_eq!(r.status(), 503);
    assert_eq!(r.headers()["retry-after"], "5");
    drop(phep);
    // Câu đã có kết quả nhớ sẵn: trang tìm gửi luôn khối AI, mô hình không phải chấm lại.
    let (ma, trang) = goi("/tim", "thời hạn sử dụng đất");
    assert_eq!(ma, 200);
    assert!(trang.contains(r#"class="kd aichon aichon-san""#) && trang.contains("data-xong"));
    assert!(trang.contains(r#"class="aichon-ds""#) && !trang.contains("aichon-buoc"));
    // Câu lỗi thì không nhớ; đổi bộ lọc là câu khác.
    assert!(goi("/tim", "đất nông nghiệp").1.contains("aichon-buoc"));
    assert_eq!(so_cham.load(Ordering::SeqCst), 2);
    let _ = fs::remove_dir_all(&root);
}

/// "Kết quả này sai?" chỉ nhận câu trang vừa trả khối AI, từ chính trang này; danh sách cần xem chỉ
/// có câu đủ ngưỡng và không đổi gì ở kết quả tìm.
#[test]
fn bao_sai_va_danh_sach_can_xem() {
    use luat::web::{ai_chon::AiChon, viec_nen};
    let root = fixture("bao-sai");
    let index_dir = root.join(".index");
    let mut app = App::load(Config {
        data_root: root.clone(),
        index_dir: index_dir.clone(),
        base: String::new(),
        goc_base: None,
        site_url: None,
        nhat_ky: true,
        mo_hinh_dir: None,
        nhung_xa: None,
        doc_ky_xa: None,
        ai_chon_luong: 0,
        tra_loi_nhap: false,
    })
    .unwrap();
    app.ai_chon =
        Some(AiChon::voi(Some(Box::new(|_, van| Ok(vec![1.0; van.len()]))), None).unwrap());
    let app = Arc::new(app);
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    std_listener.set_nonblocking(true).unwrap();
    let addr = std_listener.local_addr().unwrap();
    let app2 = app.clone();
    std::thread::spawn(move || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let l = tokio::net::TcpListener::from_std(std_listener).unwrap();
                axum::serve(l, luat::web::router(app2)).await.unwrap();
            });
    });
    let c = reqwest::blocking::Client::builder()
        .no_proxy()
        .build()
        .unwrap();
    let cau = "thời hạn sử dụng đất";
    let gop_y = "Phải là Điều 172, mục [đất ở] mới đúng";
    let bao = |o: &[(&str, &str)], noi: Option<&str>| {
        let mut o = o.to_vec();
        if !o.iter().any(|x| x.0 == "noi_dung") {
            o.push(("noi_dung", gop_y));
        }
        let r = c.post(format!("http://{addr}/phan-hoi")).form(&o);
        match noi {
            Some(n) => r.header("sec-fetch-site", n),
            None => r,
        }
        .send()
        .unwrap()
        .status()
        .as_u16()
    };
    assert_eq!(bao(&[("q", cau)], None), 409, "chưa ai hỏi AI câu này");
    for _ in 0..200 {
        let r = c
            .get(format!("http://{addr}/tim/ai"))
            .query(&[("q", cau)])
            .send()
            .unwrap();
        if r.status() != 202 {
            assert_eq!(r.status(), 200);
            break;
        }
    }
    assert_eq!(bao(&[("q", cau)], Some("cross-site")), 403);
    assert_eq!(bao(&[("q", cau), ("loai", "Nghị định")], None), 409);
    // Không có góp ý, góp ý quá ngắn hoặc có số điện thoại: không thành lượt báo.
    for x in ["", "sai", "gọi tôi số 0912 345 678 nhé"] {
        assert_eq!(bao(&[("q", cau), ("noi_dung", x)], None), 422, "{x}");
    }
    assert_eq!(bao(&[("q", cau)], Some("same-origin")), 204);
    let nk = index_dir.join("nhat-ky/tim-khong-ra.tsv");
    let s = fs::read_to_string(&nk).unwrap();
    let sai: Vec<&str> = s.lines().filter(|l| l.contains("\tsai\t")).collect();
    assert_eq!(sai.len(), 1, "{s}");
    assert!(sai[0].ends_with("\tsai\tthời hạn sử dụng đất"), "{s}");

    // Một lượt: chưa đủ ngưỡng. Ba lượt trong hai ngày: vào danh sách, kèm điều đang trả lời.
    viec_nen::soat(&app).unwrap();
    let xem = index_dir.join("nhat-ky/can-xem.md");
    assert!(!fs::read_to_string(&xem).unwrap().contains("###"));
    let truoc = "2026-12-01\tsai\tthời hạn sử dụng đất\n".repeat(2);
    fs::write(&nk, format!("{truoc}{}\n", sai[0])).unwrap();
    viec_nen::soat(&app).unwrap();
    let ds = fs::read_to_string(&xem).unwrap();
    assert!(
        ds.contains("### “thời hạn sử dụng đất”") && ds.contains("báo sai 3"),
        "{ds}"
    );
    assert!(ds.contains("31/2024/QH15"), "{ds}");
    // Góp ý đi kèm câu, đã bỏ ký tự có nghĩa trong Markdown.
    let g = fs::read_to_string(index_dir.join("nhat-ky/gop-y.tsv")).unwrap();
    assert_eq!(g.lines().count(), 1, "{g}");
    assert!(g.ends_with(&format!("\t{cau}\t{gop_y}\n")), "{g}");
    assert!(
        ds.contains("“Phải là Điều 172, mục đất ở mới đúng”"),
        "{ds}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn ai_chon_doc_ky_loi_thi_lui_ve_mo_hinh_nho() {
    use luat::web::{
        ai_chon::{AiChon, Cach, Chac},
        search::{Filt, Xem},
    };
    use std::sync::atomic::{AtomicBool, Ordering};
    let root = fixture("ai-ky");
    let app = load_app(&root);
    let hong = Arc::new(AtomicBool::new(true));
    let h2 = hong.clone();
    let ai = AiChon::voi(
        Some(Box::new(|_, d| Ok(vec![1.0; d.len()]))),
        Some(Box::new(move |_, d| {
            anyhow::ensure!(!h2.load(Ordering::SeqCst), "dịch vụ lỗi (thử)");
            // Đoạn đưa cho mô hình lớn có tên văn bản đứng trước.
            assert!(d.iter().all(|x| x.contains(". Điều ")), "{d:?}");
            Ok(vec![4.0; d.len()])
        })),
    )
    .unwrap();
    let q = "thời hạn sử dụng đất";
    let fl = Filt::default();
    let r = app
        .search
        .search_ex(q, fl, 0, 20, false, Xem::VanBan)
        .unwrap();
    let kq = ai.chon(&app.data_root, &app.search, q, &fl, &r).unwrap();
    assert_eq!((kq.cach, kq.chac), (Cach::DuPhong, Chac::Thuong));
    let khoi = luat::web::html::ai_chon_khoi(&app, q, &kq);
    assert!(khoi.contains("dùng mô hình nhỏ hơn"), "{khoi}");
    hong.store(false, Ordering::SeqCst);
    let kq = ai.chon(&app.data_root, &app.search, q, &fl, &r).unwrap();
    assert_eq!((kq.cach, kq.chac), (Cach::Ky, Chac::Cao));
    assert!(!kq.chon.is_empty());
    let khoi = luat::web::html::ai_chon_khoi(&app, q, &kq);
    assert!(khoi.contains("Khớp cao") && !khoi.contains("mô hình nhỏ hơn"));

    // Chỉ có mô hình lớn mà nó lỗi: báo lỗi, không trả khối rỗng.
    let ai = AiChon::voi(None, Some(Box::new(|_, _| anyhow::bail!("hỏng")))).unwrap();
    assert!(ai.chon(&app.data_root, &app.search, q, &fl, &r).is_err());
    assert!(AiChon::voi(None, None).is_err());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_dieu_khop_nhat() {
    use luat::web::search::{dieu_dau, Xem};
    let root = fixture("dieu-dau");
    let _ = fs::remove_file(root.join("data/van-ban/congbao-1.json"));
    let dai = "Người lao động đang đóng bảo hiểm thất nghiệp được hưởng trợ cấp thất nghiệp khi đủ điều kiện. ".repeat(6);
    let doc = serde_json::json!({
        "id": "vl", "so_ky_hieu": "74/2025/QH15", "loai": "Luật", "co_quan": "QUỐC HỘI",
        "ngay_ban_hanh": "2025-06-16", "trich_yeu": "Luật Việc làm",
        "nguon": {"ten": "Công báo", "url": "https://congbao.chinhphu.vn/van-ban/x.htm",
                  "fetched_at": "2026-12-13T05:00:00Z", "page_sha256": "ab", "files": []},
        "kb_path": "kb/vl.md", "so_dieu": 3,
        "cau_truc": [
            {"kind": "chuong", "so": "VII", "tieu_de": "BẢO HIỂM THẤT NGHIỆP"},
            {"kind": "muc", "so": "4", "tieu_de": "TRỢ CẤP THẤT NGHIỆP"},
            {"kind": "dieu", "so": "38", "tieu_de": "Điều kiện hưởng", "noi_dung": [
                "Người lao động được hưởng khi có đủ các điều kiện sau đây:",
                "1. Chấm dứt hợp đồng lao động theo quy định của pháp luật;",
                dai, dai,
                "| Thời gian đóng | Số tháng hưởng |"]},
            {"kind": "dieu", "so": "41", "tieu_de": "Chuyển nơi hưởng, tạm dừng, chấm dứt hưởng trợ cấp thất nghiệp", "noi_dung": [
                "Người đang hưởng trợ cấp thất nghiệp được chuyển nơi hưởng trợ cấp thất nghiệp."]},
            {"kind": "muc", "so": "5", "tieu_de": "QUỸ BẢO HIỂM THẤT NGHIỆP"},
            {"kind": "dieu", "so": "42", "tieu_de": "Nguồn hình thành", "noi_dung": ["Quỹ hình thành từ các khoản đóng."]}
        ]
    });
    fs::write(root.join("data/van-ban/vl.json"), doc.to_string()).unwrap();
    let cat = serde_json::json!({"tong_hop_den": null, "so_van_ban": 1, "van_ban": [{
        "id": "vl", "so_ky_hieu": "74/2025/QH15", "loai": "Luật", "co_quan": "QUỐC HỘI",
        "ngay_ban_hanh": "2025-06-16", "ngay_hieu_luc": null, "trich_yeu": "Luật Việc làm", "so_dieu": 3,
        "tinh_trang": "con_hieu_luc",
        "kb_path": "kb/vl.md", "nguon": "https://congbao.chinhphu.vn/van-ban/x.htm"}]});
    fs::write(root.join("data/catalog.json"), cat.to_string()).unwrap();
    let app = load_app(&root);
    let tim = |q: &str| {
        app.search
            .search_ex(q, Default::default(), 0, 10, false, Xem::VanBan)
            .unwrap()
    };
    let tt = |_: &str| Some("con_hieu_luc");

    // Tên điều chỉ ghi "Điều kiện hưởng"; chủ đề nằm ở tên mục. Điều 41 nhắc "trợ cấp thất nghiệp"
    // ngay trong tên nhưng không phải điều được hỏi.
    let q = "điều kiện hưởng trợ cấp thất nghiệp";
    let mut r = tim(q);
    assert!(r.hoi);
    assert_eq!(r.nhom[0].dau.anchor, "dieu-38");
    let d = dieu_dau(&root, &r, tt).unwrap();
    assert_eq!(
        (d.anchor.as_str(), d.heading.as_str()),
        ("dieu-38", "Điều 38. Điều kiện hưởng")
    );
    // Trích nguyên văn từ đầu điều, dừng khi đủ dài và trước bảng.
    assert_eq!(
        d.dong[0],
        "Người lao động được hưởng khi có đủ các điều kiện sau đây:"
    );
    assert!(d.con_nua && d.dong.len() == 4, "{:?}", d.dong.len());
    r.dieu_dau = Some(d);
    let page = html::results_ex(&app, q, Default::default(), "", 0, &r, 20);
    assert!(page.contains("<h2>Điều khớp nhất</h2>"), "{page}");
    assert!(
        page.contains("1. Chấm dứt hợp đồng lao động theo quy định của pháp luật;"),
        "{page}"
    );
    assert!(page.contains("Đọc tiếp cả điều"), "{page}");

    // Tên mục chỉ đi với điều nằm trong mục đó.
    let r = tim("quỹ bảo hiểm thất nghiệp nguồn hình thành");
    assert_eq!(r.nhom[0].dau.anchor, "dieu-42");
    // Câu tìm không phải câu hỏi: không đánh dấu, trang không có thẻ.
    let r = tim("trợ cấp thất nghiệp");
    assert!(!r.hoi);
    let page = html::results_ex(
        &app,
        "trợ cấp thất nghiệp",
        Default::default(),
        "",
        0,
        &r,
        20,
    );
    assert!(!page.contains("Điều khớp nhất"), "{page}");
}

#[test]
fn chi_dao_dieu_hanh() {
    let root = fixture("dieu-hanh");
    fs::create_dir_all(root.join("data/dieu-hanh")).unwrap();
    fs::write(
        root.join("data/dieu-hanh/2026.json"),
        r#"[
{"docid":"220718","so":"636/TB-VPCP","ngay":"2026-12-18","trich_yeu":"Kết luận của Phó Thủ tướng về tạm hoãn xuất cảnh","file":"https://datafiles.chinhphu.vn/cpp/files/vbpq/2026/12/636.pdf"},
{"docid":"220001","so":"79/CĐ-TTg","ngay":"2026-10-02","trich_yeu":"Về việc ứng phó bão số 9 trên đất liền"}
]"#,
    )
    .unwrap();
    fs::write(
        root.join("data/dieu-hanh/2025.json"),
        r#"[{"docid":"210000","so":"2844/QĐ-TTg","ngay":"2025-12-30","trich_yeu":"Phê duyệt quy hoạch sử dụng đất quốc gia"}]"#,
    )
    .unwrap();
    let app = load_app(&root);
    // Mới trước, gộp các năm.
    let so: Vec<&str> = app.dieu_hanh.iter().map(|d| d.m.so.as_str()).collect();
    assert_eq!(so, ["636/TB-VPCP", "79/CĐ-TTg", "2844/QĐ-TTg"]);
    // Lọc không phân biệt dấu, theo năm và loại suy từ ký hiệu.
    assert_eq!(app.loc_dieu_hanh("ung pho bao", "", "").len(), 1);
    assert_eq!(app.loc_dieu_hanh("", "2026", "").len(), 2);
    assert_eq!(app.loc_dieu_hanh("", "", "Quyết định").len(), 1);
    assert_eq!(app.loc_dieu_hanh("636/tb-vpcp", "", "").len(), 1);
    // Gõ có dấu thì so đúng dấu và theo cả từ; tên loại cũng là từ khóa.
    assert_eq!(app.loc_dieu_hanh("bảo", "", "").len(), 0);
    assert_eq!(app.loc_dieu_hanh("xuat", "", "").len(), 1);
    assert_eq!(app.loc_dieu_hanh("xu", "", "").len(), 0);
    assert_eq!(app.loc_dieu_hanh("công điện bão", "", "").len(), 1);

    let page = html::dieu_hanh(&app, "bão", "", "", 0);
    assert!(
        page.contains("79/CĐ-TTg") && !page.contains("636/TB-VPCP"),
        "{page}"
    );
    assert!(
        page.contains("https://vanban.chinhphu.vn/?pageid=27160&amp;docid=220001&amp;classid=2"),
        "{page}"
    );
    assert!(page.contains("02/10/2026"), "{page}");
    assert!(page.contains("noindex"), "{page}");
    let page = html::dieu_hanh(&app, "", "", "", 0);
    assert!(
        page.contains("3 quyết định cá biệt") && page.contains(">PDF</a>"),
        "{page}"
    );
    assert!(page.contains("ban hành đến 18/12/2026"), "{page}");
    assert!(!page.contains("noindex"), "{page}");

    // Trang tìm báo số văn bản điều hành có tên khớp; trang Tổng hợp có lối vào.
    let r = app
        .search
        .search_ex(
            "đất",
            Default::default(),
            0,
            10,
            false,
            luat::web::search::Xem::VanBan,
        )
        .unwrap();
    let page = html::results_ex(&app, "đất", Default::default(), "", 0, &r, 20);
    assert!(
        page.contains("/luat/dieu-hanh?q=%C4%91%E1%BA%A5t")
            && page.contains("2 văn bản có số hiệu"),
        "{page}"
    );
    assert!(html::tong_hop(&app).contains("/luat/dieu-hanh"));
    // Kho chưa thu nhóm này: trang vẫn dựng được, trang tìm không có dòng báo.
    let root = fixture("dieu-hanh-trong");
    let app = load_app(&root);
    assert!(html::dieu_hanh(&app, "", "", "", 0).contains("chưa thu nhóm"));
    assert!(!html::tong_hop(&app).contains("/luat/dieu-hanh"));
}

/// Tìm theo nghĩa: điều gần nghĩa câu hỏi đưa văn bản không chứa từ đã gõ vào kết quả và lên đầu;
/// tắt khi tìm đúng từ, khi xem từng điều; mô hình lỗi thì chỉ tìm theo từ.
#[test]
fn tim_theo_nghia() {
    use luat::nghia::{luong_tu, Kho, Muc, CHIEU, THU_MUC};
    use luat::web::search::{dieu_dau, CachTim, Filt, NguonNhung, Xem};
    use std::sync::atomic::Ordering;
    let root = fixture("nghia");
    let _ = fs::remove_file(root.join("data/van-ban/congbao-1.json"));
    let nguon = serde_json::json!({"ten": "Công báo", "url": "https://congbao.chinhphu.vn/van-ban/x.htm",
        "fetched_at": "2026-12-13T05:00:00Z", "page_sha256": "ab", "files": []});
    let vb = [
        (
            "ld",
            "45/2019/QH14",
            "Bộ luật",
            "Bộ luật Lao động",
            "2019-11-20",
            serde_json::json!([
            {"kind": "dieu", "so": "1", "tieu_de": "Phạm vi điều chỉnh", "noi_dung": ["Bộ luật này quy định tiêu chuẩn lao động."]},
            {"kind": "dieu", "so": "41", "tieu_de": "Nghĩa vụ của người sử dụng lao động khi đơn phương chấm dứt hợp đồng lao động trái pháp luật",
             "noi_dung": ["Phải nhận người lao động trở lại làm việc và trả tiền lương cho những ngày không được làm việc."]}]),
        ),
        (
            "kd",
            "10/2020/NĐ-CP",
            "Nghị định",
            "Nghị định về kinh doanh vận tải",
            "2020-01-17",
            serde_json::json!([
            {"kind": "dieu", "so": "5", "tieu_de": "Lái xe", "noi_dung": ["Lái xe bị công ty đuổi việc phải nộp lại phù hiệu."]}]),
        ),
        (
            "bv",
            "72/2020/QH14",
            "Luật",
            "Luật Bảo vệ môi trường",
            "2020-11-17",
            serde_json::json!([
            {"kind": "dieu", "so": "1", "tieu_de": "Phạm vi điều chỉnh", "noi_dung": ["Luật này quy định về hoạt động bảo vệ môi trường."]}]),
        ),
    ];
    let mut cat = Vec::new();
    for (id, so, loai, ten, ngay, ct) in &vb {
        let doc = serde_json::json!({"id": id, "so_ky_hieu": so, "loai": loai, "co_quan": "QUỐC HỘI",
            "ngay_ban_hanh": ngay, "trich_yeu": ten, "nguon": nguon, "kb_path": "kb/x.md",
            "so_dieu": ct.as_array().unwrap().len(), "cau_truc": ct});
        fs::write(
            root.join(format!("data/van-ban/{id}.json")),
            doc.to_string(),
        )
        .unwrap();
        cat.push(serde_json::json!({"id": id, "so_ky_hieu": so, "loai": loai, "co_quan": "QUỐC HỘI",
            "ngay_ban_hanh": ngay, "ngay_hieu_luc": null, "trich_yeu": ten, "tinh_trang": "con_hieu_luc",
            "so_dieu": ct.as_array().unwrap().len(), "kb_path": "kb/x.md",
            "nguon": "https://congbao.chinhphu.vn/van-ban/x.htm"}));
    }
    fs::write(
        root.join("data/catalog.json"),
        serde_json::json!({"tong_hop_den": null, "so_van_ban": 3, "van_ban": cat}).to_string(),
    )
    .unwrap();

    // Kho vectơ giả: mỗi điều một hướng riêng. Kho nằm trong thư mục chỉ mục và phải còn nguyên
    // sau khi chỉ mục dựng lại.
    let huong = |i: usize| {
        let mut v = vec![0f32; CHIEU];
        v[i] = 1.0;
        v
    };
    let mut kho = Kho::default();
    for (i, (id, anchor)) in [
        ("ld", "dieu-41"),
        ("ld", "dieu-1"),
        ("bv", "dieu-1"),
        ("khong-con", "dieu-9"),
    ]
    .into_iter()
    .enumerate()
    {
        kho.muc.push(Muc {
            id: id.into(),
            anchor: anchor.into(),
            bam: i as u64,
        });
        kho.vec.extend(luong_tu(&huong(i)));
    }
    let kho_dir = root.join(".index").join(THU_MUC);
    kho.ghi(&kho_dir).unwrap();
    let mut app = load_app(&root);
    assert!(
        kho_dir.join("kho.json").is_file(),
        "dựng chỉ mục không được xóa kho vectơ"
    );
    assert_eq!(app.search.so_dieu_nghia(), None);

    let khong = Filt::default();
    let tim = |app: &App, q: &str, fl: Filt, xem: Xem| {
        app.search.search_ex(q, fl, 0, 10, false, xem).unwrap()
    };
    // Chưa bật: chỉ nghị định chứa đúng các từ đã gõ.
    let q = "bị công ty đuổi việc";
    let r = tim(&app, q, khong, Xem::VanBan);
    assert_eq!((r.total, r.gan_nghia), (1, 0));
    assert_eq!(r.nhom[0].dau.id, "kd");
    // Chưa bật thì trang kết quả không có dòng nhãn cách tìm.
    assert_eq!(r.cach, CachTim::Tu);
    assert!(!html::results_ex(&app, q, khong, "", 0, &r, 20).contains("AI hiểu câu hỏi"));

    // Hàm nhúng giả: câu nói về đuổi việc gần Điều 41 Bộ luật Lao động; câu có chữ "hỏng" thì lỗi.
    let kho = Kho::doc(&kho_dir).unwrap();
    let da_loi = std::sync::atomic::AtomicBool::new(false);
    let n = app.search.bat_nghia(
        kho,
        Box::new(move |q: &str| {
            if q.contains("hỏng") {
                anyhow::bail!("mô hình hỏng");
            }
            let mut v = vec![0f32; CHIEU];
            if q.contains("đuổi việc") {
                v[0] = 0.995;
                v[1] = 0.1;
            } else if q.contains("đi trễ") {
                // Hai câu hỏi về đi trễ giống nhau, không gần điều luật nào. Câu gắn sẵn lỗi ở lần
                // nhúng đầu: phải được thử lại.
                if q.contains("trừ lương") && !da_loi.swap(true, Ordering::SeqCst) {
                    anyhow::bail!("dịch vụ chưa sẵn sàng");
                }
                v[7] = 1.0;
            } else {
                v[3] = 1.0;
            }
            // Câu có chữ "sếp" coi như được nhúng ở dịch vụ dùng chung.
            let nguon = if q.contains("sếp") {
                NguonNhung::DichVu
            } else {
                NguonNhung::TaiCho
            };
            Ok((v, nguon))
        }),
    );
    // Dòng của văn bản không còn trong danh mục không tính.
    assert_eq!((n, app.search.so_dieu_nghia()), (3, Some(4)));

    let r = tim(&app, q, khong, Xem::VanBan);
    // Bộ luật Lao động không chứa "công ty", "đuổi việc" nhưng gần nghĩa: có mặt và đứng đầu. Luật
    // Bảo vệ môi trường không liên quan (độ giống 0) thì không được kéo vào.
    assert_eq!((r.total, r.gan_nghia, r.total_dieu), (2, 1, 1));
    let d = &r.nhom[0].dau;
    assert_eq!((d.id.as_str(), d.nghia, d.dieu_nghia), ("ld", true, true));
    assert_eq!(d.anchor, "dieu-41");
    assert_eq!(d.hits[0].anchor, "dieu-41");
    assert!(d.hits[0]
        .heading
        .contains("đơn phương chấm dứt hợp đồng lao động trái pháp luật"));
    // Điều 1 của bộ luật kém Điều 41 quá xa: không tính là gần nghĩa.
    assert_eq!(d.hits.len(), 1);
    let k = &r.nhom[1].dau;
    assert_eq!((k.id.as_str(), k.nghia, k.dieu_nghia), ("kd", false, false));
    // Cột lọc đếm cả văn bản gần nghĩa.
    assert!(r.loai.contains(&("Bộ luật".to_string(), 1)), "{:?}", r.loai);
    let page = html::results_ex(&app, q, khong, "", 0, &r, 20);
    assert!(
        page.contains("1 văn bản, 1 điều khớp; thêm 1 văn bản gần nghĩa câu hỏi"),
        "{page}"
    );
    // Dòng nhãn: AI, nhúng bằng mô hình trên máy chủ này; văn bản do AI đưa lên có nhãn riêng.
    assert!(
        matches!(
            r.cach,
            CachTim::Nghia {
                nguon: NguonNhung::TaiCho,
                nho: false,
                ..
            }
        ),
        "{:?}",
        r.cach
    );
    assert!(
        page.contains(r#"<span class="ctim-c">AI hiểu câu hỏi"#)
            && page.contains(
                "Sử dụng mô hình multilingual-e5-small trên máy chủ này để hiểu câu hỏi trong "
            )
            && page.contains(
                " ms</span>. So nghĩa với <span class=\"num\">4</span> điều trong bộ dữ liệu."
            ),
        "{page}"
    );
    assert_eq!(page.matches(r#"class="stt stt-ai""#).count(), 1, "{page}");
    // Tìm lại cùng câu: vectơ lấy từ bộ đệm.
    let r2 = tim(&app, q, khong, Xem::VanBan);
    assert!(matches!(r2.cach, CachTim::Nghia { nho: true, .. }));
    assert!(html::results_ex(&app, q, khong, "", 0, &r2, 20)
        .contains("để hiểu câu hỏi (dùng lại lần tìm trước). So nghĩa"));
    assert!(
        page.contains("gần nghĩa câu hỏi, không chứa đủ từ đã gõ"),
        "{page}"
    );
    // Có lối bỏ kết quả gần nghĩa, và lối quay lại khi đang tìm đúng từ.
    assert!(page.contains("Tìm đúng từ đã gõ"), "{page}");
    let fd = Filt {
        dung: true,
        ..khong
    };
    let rd = tim(&app, q, fd, Xem::VanBan);
    let pd = html::results_ex(&app, q, fd, "", 0, &rd, 20);
    assert!(pd.contains("Đang tìm đúng từ đã gõ"), "{pd}");
    // Tìm đúng từ đã gõ thì không dùng AI, dòng cách tìm nói rõ.
    assert_eq!(rd.cach, CachTim::KhongAp);
    assert!(
        pd.contains(r#"<span class="ctim-c">Đang tìm đúng từ đã gõ"#),
        "{pd}"
    );
    assert!(html::huong_dan(&app).contains("Hỏi bằng lời thường"));
    // Thẻ trích điều nói rõ điều được chọn theo nghĩa.
    let mut r = r;
    let dd = dieu_dau(&root, &r, |_| Some("con_hieu_luc")).unwrap();
    assert!(dd.nghia && dd.anchor == "dieu-41");
    r.dieu_dau = Some(dd);
    let page = html::results_ex(&app, q, khong, "", 0, &r, 20);
    assert!(page.contains("<h2>Điều gần nghĩa nhất</h2>"), "{page}");
    assert!(
        page.contains("Máy chọn điều theo nghĩa của câu hỏi"),
        "{page}"
    );

    // Lọc loại văn bản áp cho cả kết quả gần nghĩa.
    let r = tim(
        &app,
        q,
        Filt {
            loai: "Nghị định",
            ..khong
        },
        Xem::VanBan,
    );
    assert_eq!((r.total, r.gan_nghia), (1, 0));
    // Không văn bản nào chứa đủ từ: chỉ còn kết quả gần nghĩa, trang nói rõ.
    let q0 = "sếp đuổi việc tôi";
    let r = tim(&app, q0, khong, Xem::VanBan);
    assert_eq!((r.total, r.gan_nghia), (1, 1));
    let page = html::results_ex(&app, q0, khong, "", 0, &r, 20);
    assert!(
        page.contains("Không văn bản nào chứa đủ các từ đã gõ"),
        "{page}"
    );
    // Câu này được nhúng ở dịch vụ dùng chung.
    assert!(
        page.contains(r#"<span class="ctim-c">AI hiểu câu hỏi"#)
            && page.contains("<p>Sử dụng mô hình multilingual-e5-small để hiểu câu hỏi trong "),
        "{page}"
    );
    // Tìm đúng từ đã gõ, xem từng điều, sắp theo ngày, một từ: không dùng nghĩa.
    for (fl, xem, q) in [
        (
            Filt {
                dung: true,
                ..khong
            },
            Xem::VanBan,
            q,
        ),
        (khong, Xem::Dieu, q),
        (Filt { sx: "moi", ..khong }, Xem::VanBan, q),
        (Filt { td: true, ..khong }, Xem::VanBan, q),
    ] {
        let r = tim(&app, q, fl, xem);
        assert_eq!(r.gan_nghia, 0);
        assert!(r.total <= 1);
    }
    assert_eq!(tim(&app, "\"đuổi việc\"", khong, Xem::VanBan).gan_nghia, 0);
    // Câu hỏi gắn sẵn vào điều luật: chưa tính xong vectơ thì chưa có tác dụng.
    let gan = |id: &str, so: &str, hoi: &str| luat::cau_hoi::DieuHoi {
        id: id.into(),
        so: so.into(),
        so_ky_hieu: String::new(),
        ten: String::new(),
        hoi: vec![hoi.into()],
    };
    let tre = "đi trễ có sao không";
    let viec = app.search.viec_cau_hoi(
        vec![
            gan("ld", "1", "đi trễ bị trừ lương à"),
            // Điều không có trong kho vectơ và văn bản không còn trong danh mục: bỏ qua.
            gan("kd", "5", "đi trễ một"),
            gan("khong-con", "9", "đi trễ hai"),
        ],
        std::time::Duration::ZERO,
    );
    assert_eq!(tim(&app, tre, khong, Xem::VanBan).total, 0);
    assert!(app.search.dieu_hoi(tre, &khong).is_empty());
    assert_eq!(viec.unwrap()().unwrap(), 1);
    let r = tim(&app, tre, khong, Xem::VanBan);
    assert_eq!((r.total, r.gan_nghia), (1, 1));
    let d = &r.nhom[0].dau;
    assert_eq!((d.id.as_str(), d.hits[0].anchor.as_str()), ("ld", "dieu-1"));
    assert_eq!(
        app.search.dieu_hoi(tre, &khong),
        [(
            "ld".to_string(),
            "dieu-1".to_string(),
            "đi trễ bị trừ lương à".to_string()
        )]
    );
    // Bộ lọc và kiểu tìm đúng từ vẫn áp cho điều gắn sẵn; câu khác nghĩa thì không khớp.
    let nd = Filt {
        loai: "Nghị định",
        ..khong
    };
    assert_eq!(tim(&app, tre, nd, Xem::VanBan).total, 0);
    assert!(app.search.dieu_hoi(tre, &nd).is_empty());
    assert_eq!(tim(&app, tre, fd, Xem::VanBan).total, 0);
    assert!(app.search.dieu_hoi(q, &khong).is_empty());
    // Khối "AI chọn": mô hình lớn được đọc điều gắn sẵn dù nó không có trên trang.
    let trong = luat::web::search::Results {
        nhom: Vec::new(),
        ..tim(&app, tre, khong, Xem::VanBan)
    };
    let ai = luat::web::ai_chon::AiChon::voi(
        None,
        Some(Box::new(|_, d| {
            let diem = |x: &String| {
                if x.contains("Điều 1. Phạm vi") {
                    4.0
                } else {
                    -4.0
                }
            };
            Ok(d.iter().map(diem).collect())
        })),
    )
    .unwrap();
    let kq = ai
        .chon(&app.data_root, &app.search, tre, &khong, &trong)
        .unwrap();
    assert_eq!(kq.chon[0].hit.id, "ld");
    // Mô hình lỗi: vẫn trả kết quả theo từ.
    let r = tim(&app, "đuổi việc hỏng", khong, Xem::VanBan);
    assert_eq!((r.total, r.gan_nghia), (0, 0));
    assert_eq!(r.cach, CachTim::Lui);
    let page = html::results_ex(&app, "đuổi việc hỏng", khong, "", 0, &r, 20);
    assert!(
        page.contains(r#"<span class="ctim-c">Chỉ tìm theo từ"#)
            && page.contains("Mô hình so nghĩa gặp lỗi"),
        "{page}"
    );

    // Máy chủ được cấu hình gọi dịch vụ dùng chung: nhúng tại chỗ là đường dự phòng. Câu đã nhúng
    // ở dịch vụ vẫn ghi "AI". Trang không nêu tên máy của dịch vụ.
    app.search.dat_co_dich_vu();
    let r = tim(&app, q, khong, Xem::VanBan);
    let page = html::results_ex(&app, q, khong, "", 0, &r, 20);
    assert!(
        page.contains(r#"<span class="ctim-c">AI dự phòng hiểu câu hỏi"#)
            && page.contains(
                "Dịch vụ AI dùng chung không trả lời. Sử dụng mô hình multilingual-e5-small dự phòng trên máy chủ này để hiểu câu hỏi (dùng lại lần tìm trước). So nghĩa"
            ),
        "{page}"
    );
    let r = tim(&app, q0, khong, Xem::VanBan);
    let page = html::results_ex(&app, q0, khong, "", 0, &r, 20);
    assert!(
        page.contains(r#"<span class="ctim-c">AI hiểu câu hỏi"#)
            && page.contains(
                "<p>Sử dụng mô hình multilingual-e5-small để hiểu câu hỏi (dùng lại lần tìm trước)"
            ),
        "{page}"
    );
    let r = tim(&app, "đuổi việc hỏng", khong, Xem::VanBan);
    let page = html::results_ex(&app, "đuổi việc hỏng", khong, "", 0, &r, 20);
    assert!(
        page.contains("Dịch vụ AI dùng chung không trả lời, nên lượt này chỉ tìm theo từ"),
        "{page}"
    );
    assert!(html::huong_dan(&app).contains("AI dự phòng"));
}

/// Tên máy nội bộ của dịch vụ AI dùng chung (host trong QHOME_AI_EMBED_URL) không được lên trang
/// người xem thấy. Dựng máy chủ qua `App::load` như `luat-web`, với một địa chỉ không tới được:
/// dịch vụ không trả lời, trang ghi nhãn "Chỉ theo từ" mà không nêu tên máy.
#[test]
fn trang_tim_khong_in_ten_may_dich_vu_ai() {
    use luat::nghia::{luong_tu, Kho, Muc, CHIEU, THU_MUC};
    use luat::web::search::{CachTim, Filt, Xem};
    // `.invalid` là tên miền dành riêng (RFC 6761): không bao giờ phân giải được.
    let dia_chi = "http://qai-noi-bo.invalid:8100/embed/v1";
    let host = url::Url::parse(dia_chi)
        .unwrap()
        .host_str()
        .unwrap()
        .to_string();
    let root = fixture("an-ten-may");
    let mut kho = Kho::default();
    for (i, anchor) in ["dieu-1", "dieu-2"].into_iter().enumerate() {
        kho.muc.push(Muc {
            id: "congbao-1".into(),
            anchor: anchor.into(),
            bam: i as u64,
        });
        let mut v = vec![0f32; CHIEU];
        v[i] = 1.0;
        kho.vec.extend(luong_tu(&v));
    }
    kho.ghi(&root.join(".index").join(THU_MUC)).unwrap();
    // Thư mục mô hình rỗng: không có mô hình tại chỗ, chỉ có dịch vụ.
    let mo_hinh = root.join("mo-hinh");
    fs::create_dir_all(&mo_hinh).unwrap();
    let app = App::load(Config {
        data_root: root.clone(),
        index_dir: root.join(".index"),
        base: "/luat".into(),
        goc_base: None,
        site_url: None,
        nhat_ky: false,
        mo_hinh_dir: Some(mo_hinh),
        nhung_xa: luat::nghia_xa::CauHinh::tu(Some(dia_chi.into()), Some("t".into())),
        doc_ky_xa: None,
        ai_chon_luong: 0,
        tra_loi_nhap: false,
    })
    .unwrap();
    assert!(app.search.co_dich_vu());
    let q = "thời hạn sử dụng đất";
    let r = app
        .search
        .search_ex(q, Filt::default(), 0, 10, false, Xem::VanBan)
        .unwrap();
    assert_eq!(r.cach, CachTim::Lui);
    let page = html::results_ex(&app, q, Filt::default(), "", 0, &r, 20);
    assert!(
        page.contains(r#"<span class="ctim-c">Chỉ tìm theo từ"#)
            && page.contains("Dịch vụ AI dùng chung không trả lời"),
        "{page}"
    );
    assert!(!page.contains(&host), "trang kết quả lộ tên máy {host}");
    assert!(!html::huong_dan(&app).contains(&host));
}

/// Sơ đồ quan hệ: hiện từ hai quan hệ trở lên, chia văn bản có trước và ra sau, văn bản không có
/// trong kho thì không có liên kết.
#[test]
fn so_do_quan_he() {
    use luat::quan_he::QuanHe;
    let root = fixture("so-do");
    let app = load_app(&root);
    let mut d = luat::web::search::load_doc(&root, "congbao-1").unwrap();
    let qh = |loai: &str, so: &str, id: Option<&str>| QuanHe {
        loai: loai.into(),
        so_ky_hieu: so.into(),
        id: id.map(String::from),
    };
    d.quan_he = vec![qh("thay_the", "1/2000/QH10", None)];
    d.bi_tac_dong = vec![];
    assert_eq!(html::so_do(&app, &d, true), "");
    d.bi_tac_dong = vec![qh("huong_dan", "2/2025/NĐ-CP<", Some("congbao-1"))];
    d.bi_tac_dong
        .extend((0..5).map(|i| qh("sua_doi", &format!("{i}/2026/QH16<"), None)));
    let s = html::so_do(&app, &d, true);
    let (truoc, giua, sau) = (
        s.find(r#"class="sodo-c truoc""#).unwrap(),
        s.find(r#"class="sodo-g""#).unwrap(),
        s.find(r#"class="sodo-c sau""#).unwrap(),
    );
    assert!(truoc < giua && giua < sau);
    assert!(s.contains("Chưa có trong kho") && s.contains("và 2 văn bản khác"));
    assert!(s.contains("/van-ban/congbao-1#lien-quan"));
    assert!(s.contains("0/2026/QH16&lt;") && !s.contains("QH16<<"));
    assert!(html::so_do(&app, &d, false).starts_with(r#"<details class="sodo""#));
}

/// Trang mức phạt giao thông đọc bảng trong repo; chữ người gõ được thoát HTML; nghị định đổi thì
/// cảnh báo và ẩn thẻ ở trang tìm.
#[test]
fn muc_phat_giao_thong() {
    use luat::web::giao_thong::{the_tim, trang, Loc};
    use luat::web::{da_ngu, y_dinh};
    let root = fixture("muc-phat");
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let nay = chrono::NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
    let app = load_app(&root);
    assert!(
        trang(&app, Loc::default(), nay).is_none(),
        "kho không có bảng"
    );
    assert!(!html::home(&app).contains("/giao-thong/muc-phat"));

    fs::create_dir_all(root.join("data/giao-thong")).unwrap();
    for f in [
        luat::muc_phat::FILE,
        "data/van-ban/congbao-43733.json",
        "data/van-ban/congbao-469913.json",
    ] {
        fs::copy(repo.join(f), root.join(f)).unwrap();
    }
    let app = load_app(&root);
    let loc = |q| Loc {
        q,
        ..Loc::default()
    };
    let p = trang(&app, loc("vượt đèn đỏ xe máy"), nay).unwrap();
    assert!(p.contains("4.000.000 đến 6.000.000 đồng") && p.contains("Trừ 4 điểm"));
    assert!(p.contains(r#"/van-ban/congbao-43733#dieu-7-k7-c""#));
    assert!(!p.contains("Bảng này có thể đã cũ"));
    let p = trang(&app, loc("<script>x"), nay).unwrap();
    assert!(!p.contains("<script>x") && p.contains("Không có hành vi nào khớp"));
    let q = "vuot den do xe may phat bao nhieu";
    assert!(the_tim(&app, q, false, nay).contains("4.000.000 đến 6.000.000 đồng"));
    assert!(!the_tim(&app, q, true, nay).contains("<table"));
    // Gợi ý khi gõ: mở thẳng nhóm lỗi; hỏi phạt mà chưa rõ lỗi thì mở cả bảng.
    let g = luat::web::goi_y(&app, "vượt đèn đỏ xe máy phạt");
    let d = g.iter().find(|x| x.1 == "Mức phạt giao thông").unwrap();
    assert!(
        d.2.starts_with("/luat/giao-thong/muc-phat?") && !d.2.contains("&amp;"),
        "{d:?}"
    );
    let chung = "xe tải không có phù hiệu bị phạt bao nhiêu tiền";
    let hang = y_dinh::hang(&app, chung);
    assert!(hang.contains("Tra mức phạt giao thông"), "{hang}");
    assert!(y_dinh::hang(&app, "mua xe máy bao nhiêu tiền thuế").is_empty());
    for nn in [da_ngu::Nn::En, da_ngu::Nn::Ja] {
        let thieu = da_ngu::dich_soat(nn, "/luat", &hang).1;
        assert!(thieu.is_empty(), "câu chưa dịch: {thieu:?}");
    }

    // Nghị định gốc đổi chữ: cảnh báo, không hiện thẻ.
    let f = root.join("data/van-ban/congbao-43733.json");
    let s = fs::read_to_string(&f)
        .unwrap()
        .replace("đèn tín hiệu giao thông", "đèn tín hiệu");
    fs::write(&f, s).unwrap();
    let app = load_app(&root);
    assert!(the_tim(&app, q, false, nay).is_empty());
    assert!(trang(&app, Loc::default(), nay)
        .unwrap()
        .contains("Bảng này có thể đã cũ"));
    let _ = fs::remove_dir_all(&root);
}

/// Trang biển báo đọc dữ liệu trong repo; chữ người gõ được thoát HTML; quy chuẩn hết hiệu lực thì
/// cảnh báo và ẩn thẻ ở trang tìm.
#[test]
fn bien_bao_giao_thong() {
    use luat::web::bien_bao::{mot_muc, the_tim, trang, FILE};
    let root = fixture("bien-bao");
    let app = load_app(&root);
    assert!(trang(&app, "", "").is_none() && the_tim(&app, "P.123a").is_empty());
    fs::create_dir_all(root.join("data/giao-thong")).unwrap();
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::copy(repo.join(FILE), root.join(FILE)).unwrap();
    let mut app = load_app(&root);

    let p = trang(&app, "cấm rẽ trái", "").unwrap();
    assert!(p.contains(r#"src="/luat/giao-thong/hinh/P-123a.webp""#));
    let p = trang(&app, "<script>x", "").unwrap();
    assert!(!p.contains("<script>x") && p.contains("Không có biển báo"));
    let m = mot_muc(&app, "b-23").unwrap();
    assert!(m.contains(r#"id="p-123b""#) && m.contains("Mục B.23 Phụ lục B"));
    assert!(mot_muc(&app, "khong-co").is_none());

    assert!(the_tim(&app, "biển 102 là gì").contains("P-102.webp"));
    for q in [
        "biển đông",
        "biển số xe máy",
        "luật biển việt nam",
        "đường cao tốc",
    ] {
        assert!(the_tim(&app, q).is_empty(), "{q}");
    }

    let mut c = app.catalog[0].clone();
    c.id = "congbao-43387".into();
    c.tinh_trang = "het_hieu_luc".into();
    app.by_id.insert(c.id.clone(), app.catalog.len());
    app.catalog.push(c);
    assert!(the_tim(&app, "P.123a").is_empty());
    assert!(trang(&app, "", "").unwrap().contains("đã hết hiệu lực"));
    let _ = fs::remove_dir_all(&root);
}

/// Bản scan: chữ thường bị đọc thành "| a | b |" trở lại là đoạn văn; bảng vỡ có lối tới ảnh trang gốc.
#[test]
fn anh_trang_goc_cua_bang_scan() {
    let root = fixture("anh-bang");
    let f = root.join("data/anh-bang.json");
    fs::write(
        &f,
        r#"{"congbao-1":[{"file":0,"trang":7,"tep":"0-7.webp","rong":1500,"cao":1060}]}"#,
    )
    .unwrap();
    let app = load_app(&root);
    let mut d = luat::web::search::load_doc(&root, "congbao-1").unwrap();
    d.ghi_chu = Some("nội dung nhận dạng chữ bằng OCR (tesseract)".into());
    let n = d.cau_truc.last_mut().unwrap();
    n.noi_dung = vec![
        "| c) Đối với 02 người trở lên cùng phạm tội; | d) Có tính chất loạn luân, phạm tội nhiều lần; |".into(),
        "Hết bảng.".into(),
        "| 2 |Vănphòng | 47og7| - |".into(),
        "| 3 | Tòa | 7p |".into(),
    ];
    let p = html::van_ban(&app, &d);
    assert!(!p.contains("<table id=\"b1\""));
    assert!(p.contains("Đối với 02 người trở lên cùng phạm tội"));
    assert_eq!(p.matches("class=\"ab-v\"").count(), 1);
    assert!(p.contains(r#"src="/luat/anh-bang/congbao-1/0-7.webp""#));
    assert!(p.contains("Xem ảnh gốc 1 trang có bảng"));

    use luat::web::anh_bang::tep;
    assert!(tep(&app, "congbao-1", "0-7.webp").is_some());
    assert!(tep(&app, "congbao-1", "../../catalog.json").is_none());
    assert!(tep(&app, "../..", "0-7.webp").is_none());
    let _ = fs::remove_dir_all(&root);
}

/// Mọi ảnh trong danh sách đều có file, mọi mã đều là văn bản có trong kho.
#[test]
fn anh_bang_du_file() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let v: serde_json::Value =
        serde_json::from_slice(&fs::read(repo.join("data/anh-bang.json")).unwrap()).unwrap();
    for (id, t) in v.as_object().unwrap() {
        assert!(
            repo.join(format!("data/van-ban/{id}.json")).exists(),
            "{id}"
        );
        for t in t.as_array().unwrap() {
            let f = repo
                .join("data/anh-bang")
                .join(id)
                .join(t["tep"].as_str().unwrap());
            assert!(f.exists(), "{}", f.display());
        }
    }
}

#[test]
fn tra_bang_va_luong_toi_thieu() {
    use luat::web::{da_ngu, luong_vung, tra_bang, y_dinh};
    let root = fixture("tra-bang");
    let app = load_app(&root);
    let nay = chrono::NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
    assert!(tra_bang::chinh(&app).is_none() && tra_bang::nhom(&app, "hoa-chat").is_none());
    assert!(luong_vung::trang(&app, "", "", nay).is_none());

    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut app = load_app(&root);
    let mut them = |id: &str, tt: &str| {
        let f = format!("data/van-ban/{id}.json");
        fs::copy(repo.join(&f), root.join(&f)).unwrap();
        let d = luat::web::search::load_doc(&root, id).unwrap();
        let mut c = app.catalog[0].clone();
        c.id = id.into();
        c.so_ky_hieu = d.so_ky_hieu;
        c.trich_yeu = d.trich_yeu;
        c.ngay_hieu_luc = d.ngay_hieu_luc;
        c.tinh_trang = tt.into();
        app.by_id.insert(c.id.clone(), app.catalog.len());
        app.catalog.push(c);
    };
    them("congbao-46568", "con_hieu_luc");
    them("congbao-470908", "chua_co_hieu_luc");
    them("congbao-468796", "con_hieu_luc");
    them("congbao-44912", "con_hieu_luc");
    app.luong_vung = luong_vung::nap(&root, &app.catalog);
    assert_eq!(app.luong_vung.len(), 2);
    // Sang 2027, Nghị định 293/2025 hết hiệu lực: tháng 12/2026 vẫn lấy đúng mức cũ.
    let mut cu = app.catalog.clone();
    for c in cu.iter_mut().filter(|c| c.id == "congbao-46568") {
        c.tinh_trang = "het_hieu_luc".into();
    }
    let ds = luong_vung::nap(&root, &cu);
    let muc = |y, m| {
        let d = chrono::NaiveDate::from_ymd_opt(y, m, 1).unwrap();
        luong_vung::muc_thang(&ds, d).map(|x| x.2[0])
    };
    assert_eq!(muc(2026, 12), Some(5_310_000));
    assert_eq!(muc(2027, 1), Some(5_700_000));
    assert_eq!(muc(2025, 12), None);

    let p = luong_vung::trang(&app, "Gia Lâm", "", nay).unwrap();
    assert!(p.contains("5.310.000 đồng/tháng") && p.contains("5.700.000 đồng/tháng"));
    assert!(p.contains("Đến hết 31/12/2026") && p.contains("Từ 01/01/2027"));
    // Sang năm mới chỉ còn nghị định mới, dù dữ liệu chưa dựng lại.
    let sau = chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
    let p = luong_vung::trang(&app, "Gia Lâm", "", sau).unwrap();
    assert!(!p.contains("5.310.000") && p.contains("Đang áp dụng"));
    let p = luong_vung::trang(&app, "Bảo Lạc", "Cao Bằng", nay).unwrap();
    assert!(p.contains("không nêu tên") && p.contains("4.040.000 đồng/tháng"));
    let p = luong_vung::trang(&app, "<script>x", "", nay).unwrap();
    assert!(!p.contains("<script>x"));

    assert!(luong_vung::the_tim(&app, "lương tối thiểu Thủ Đức", nay).contains("Phường Thủ Đức"));
    assert!(luong_vung::the_tim(&app, "lương tối thiểu vung tau", nay).contains("Vũng Tàu"));
    assert!(luong_vung::the_tim(&app, "lương tối thiểu Hà Nội", nay).contains("?tinh="));
    let p = luong_vung::the_tim(&app, "lương tối thiểu vùng 2026", nay);
    assert!(p.contains("lv-noi") && !p.contains("<table"));
    assert!(luong_vung::the_tim(&app, "Thủ Đức", nay).is_empty());

    let n = tra_bang::nhom(&app, "hoa-chat").unwrap();
    let p = tra_bang::trang(&app, n, "7664-41-7").unwrap();
    assert!(p.contains("7664-41-7</td>") && p.contains("NH3"));
    let d = tra_bang::dan(&app, "7664-41-7").unwrap();
    assert_eq!(d.url, "/luat/tra-bang/hoa-chat?q=7664-41-7");
    // Hàng "Đi thẳng tới" ở trang kết quả và ô gợi ý cùng dẫn tới đó.
    let hang = y_dinh::hang(&app, "7664-41-7");
    assert!(
        hang.contains(r#"href="/luat/tra-bang/hoa-chat?q=7664-41-7""#),
        "{hang}"
    );
    assert!(luat::web::goi_y(&app, "7664-41-7")
        .iter()
        .any(|x| x.2 == d.url));
    assert!(y_dinh::hang(&app, "thời hạn sử dụng đất").is_empty());
    // Bản tiếng Anh, tiếng Nhật: câu giao diện dịch đủ; bảng, địa danh, tên văn bản giữ nguyên.
    let pc = tra_bang::nhom(&app, "phong-chay").unwrap();
    for h in [
        tra_bang::chinh(&app).unwrap(),
        tra_bang::trang(&app, n, "").unwrap(),
        tra_bang::trang(&app, n, "7664-41-7").unwrap(),
        tra_bang::trang(&app, n, "khongco").unwrap(),
        tra_bang::trang(&app, pc, "karaoke").unwrap(),
        luong_vung::trang(&app, "", "", nay).unwrap(),
        luong_vung::trang(&app, "Trần Phú", "", nay).unwrap(),
        luong_vung::trang(&app, "", "Cao Bằng", nay).unwrap(),
        luong_vung::trang(&app, "Bảo Lạc", "Cao Bằng", nay).unwrap(),
        luong_vung::trang(&app, "khongco", "", nay).unwrap(),
        hang,
        luong_vung::the_tim(&app, "lương tối thiểu Thủ Đức", nay),
    ] {
        for nn in [da_ngu::Nn::En, da_ngu::Nn::Ja] {
            let thieu = da_ngu::dich_soat(nn, "/luat", &h).1;
            assert!(thieu.is_empty(), "câu chưa dịch: {thieu:?}");
        }
    }
    // Kho không có biểu thuế thì không dẫn tới trang trống; số hiệu văn bản không phải mã hàng.
    assert!(tra_bang::dan(&app, "8703.23.61").is_none());
    assert!(tra_bang::dan(&app, "31/2024/QH15").is_none());
    let _ = fs::remove_dir_all(&root);
}

/// Trang tổng quan: văn bản mới 3 tháng theo nhóm; liên kết "Xem tất cả" ra đúng danh mục đã lọc.
#[test]
fn van_ban_moi_ba_thang() {
    let root = fixture("moi3t");
    let vb = |id: &str, so: &str, ngay: &str, hl: serde_json::Value, ty: &str, lv: &[&str]| {
        serde_json::json!({"id": id, "so_ky_hieu": so, "loai": "Nghị định", "co_quan": "Chính phủ",
            "ngay_ban_hanh": ngay, "ngay_hieu_luc": hl, "trich_yeu": ty, "so_dieu": 1,
            "nguon": "https://congbao.chinhphu.vn/x", "linh_vuc": lv})
    };
    let cat = serde_json::json!({"tong_hop_den": null, "so_van_ban": 4, "van_ban": [
        vb("m-1", "9/2026/NĐ-CP", "2026-12-20", "2027-02-01".into(), "Quy định về thuế <b>", &[LV_TC]),
        vb("m-2", "8/2026/NĐ-CP", "2026-09-22", serde_json::Value::Null, "Tên không có nhóm", &[]),
        vb("m-3", "7/2026/NĐ-CP", "2026-09-21", serde_json::Value::Null, "Quy định cũ về thuế", &[LV_TC]),
    ]});
    let goc = fs::read_to_string(root.join("data/van-ban/congbao-1.json")).unwrap();
    for id in ["m-1", "m-2", "m-3"] {
        let mut d: serde_json::Value = serde_json::from_str(&goc).unwrap();
        d["id"] = id.into();
        d["quan_he"] = serde_json::json!([{"loai": "thay_the", "so_ky_hieu": "1/2020/NĐ-CP"}]);
        fs::write(root.join(format!("data/van-ban/{id}.json")), d.to_string()).unwrap();
    }
    fs::write(root.join("data/catalog.json"), cat.to_string()).unwrap();
    let app = load_app(&root);
    let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
    let page = html::tong_hop_at(&app, today);
    let khoi = page
        .split(r#"id="vb-moi""#)
        .nth(1)
        .and_then(|s| s.split("</section>").next())
        .expect("thiếu khối văn bản mới");
    assert!(khoi.contains(r#"<b class="num">2</b> văn bản ban hành từ"#));
    // Ngày 22/09 còn trong khung, 21/09 đã ra ngoài.
    assert!(khoi.contains(r#"data-id="m-1""#) && khoi.contains(r#"data-id="m-2""#));
    assert!(!khoi.contains(r#"data-id="m-3""#));
    assert!(khoi.contains("Có hiệu lực từ 01/02/2027"));
    assert!(khoi.contains(r#"<i class="nml nml-tt">Thay thế</i>"#));
    assert!(khoi.contains("thuế &lt;b&gt;"));
    // Văn bản chưa xếp nhóm vẫn hiện, nhưng không có nút lọc riêng; nhóm trống thì không hiện.
    assert!(khoi.contains(r#"<article class="nmc" data-n="-" data-ids="m-2">"#));
    assert!(!khoi.contains(r#"aria-pressed="false" data-n="-""#));
    assert!(!khoi.contains(r#"data-n="nha-dat""#));
    assert!(khoi.contains(r#"href="/luat/danh-muc?gan=3t&amp;nhom=tai-chinh""#));

    let mut p = lp("", "", "");
    p.nhom = "tai-chinh";
    assert!(html::danh_muc(&app, &p).contains("<b>2</b><span>văn bản khớp bộ lọc"));
    p.tu = Some(luat::web::moi::tu_ngay(today));
    let dm = html::danh_muc(&app, &p);
    assert!(dm.contains("<b>1</b><span>văn bản khớp bộ lọc"));
    assert!(dm.contains("3 tháng gần đây (từ 22/09/2026)"));
    // Ô tìm trong danh mục giữ hai bộ lọc này.
    assert!(dm.contains(r#"<input type="hidden" name="gan" value="3t">"#));
    assert!(dm.contains(r#"<input type="hidden" name="nhom" value="tai-chinh">"#));

    // Kho cũ hơn 3 tháng: nói rõ, không để khối trống.
    let sau = chrono::NaiveDate::from_ymd_opt(2027, 6, 1).unwrap();
    assert!(html::tong_hop_at(&app, sau).contains("Kho chưa có văn bản nào ban hành từ 01/03/2027"));
    let _ = fs::remove_dir_all(&root);
}

/// "Thay đổi gì?": trang so sánh, dấu ở trang luật gốc và ở trang luật sửa đổi.
#[test]
fn thay_doi_gi() {
    let root = fixture("thay-doi");
    let sua = serde_json::json!({
        "id": "congbao-2", "so_ky_hieu": "10/2026/QH16", "loai": "Luật", "co_quan": "QUỐC HỘI",
        "ngay_ban_hanh": "2026-01-18", "trich_yeu": "Luật sửa đổi, bổ sung một số điều của Luật Đất đai",
        "nguon": {"ten": "Công báo", "url": "https://congbao.chinhphu.vn/van-ban/x-2.htm",
                  "fetched_at": "2026-12-13T05:00:00Z", "page_sha256": "ab", "files": []},
        "kb_path": "kb/y.md", "so_dieu": 1,
        "cau_truc": [{"kind": "dieu", "so": "1", "tieu_de": "Sửa đổi, bổ sung một số điều của Luật Đất đai", "noi_dung": [
            "1. Sửa đổi, bổ sung Điều 1 như sau:",
            "“Điều 1. Phạm vi điều chỉnh",
            "Luật này quy định về quyền sở hữu <đất đai>.”.",
            "2. Bãi bỏ Điều 77."
        ]}]
    });
    fs::write(root.join("data/van-ban/congbao-2.json"), sua.to_string()).unwrap();
    let p = root.join("data/catalog.json");
    let mut cat: serde_json::Value = serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
    cat["van_ban"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
        "id": "congbao-2", "so_ky_hieu": "10/2026/QH16", "loai": "Luật", "co_quan": "QUỐC HỘI",
        "ngay_ban_hanh": "2026-01-18", "ngay_hieu_luc": null,
        "trich_yeu": "Luật sửa đổi, bổ sung một số điều của Luật Đất đai", "so_dieu": 1,
        "kb_path": "kb/y.md", "nguon": ""}));
    fs::write(&p, cat.to_string()).unwrap();
    let app = load_app(&root);
    app.thay_doi.lay();

    let d = luat::web::search::load_doc(&root, "congbao-2").unwrap();
    let t = luat::web::doi::trang(&app, &d).expect("có trang so sánh");
    assert!(t.contains(r#"id="l1-dieu-1""#), "{t}");
    assert!(t.contains("<del>chế độ</del>") && t.contains("<ins>quyền</ins>"));
    assert!(!t.contains("<đất đai>"), "nội dung phải được thoát HTML");
    // Lệnh không ghép được vẫn hiện, kèm lý do.
    assert!(t.contains("Chưa ghép được 1 câu lệnh") && t.contains("Bãi bỏ Điều 77"));
    assert!(html::van_ban(&app, &d).contains(r#"href="/luat/thay-doi/congbao-2""#));

    let goc = luat::web::search::load_doc(&root, "congbao-1").unwrap();
    assert!(luat::web::doi::trang(&app, &goc).is_none());
    let h = html::van_ban(&app, &goc);
    assert!(h.contains(r#"href="/luat/thay-doi/congbao-2#l1-dieu-1""#));
    assert!(h.contains("Đây là bản ban hành ban đầu"));
    assert!(
        luat::web::doi::danh_sach(&app, luat::web::doi::Nhom::Luat).contains("Luật 10/2026/QH16")
    );
    let _ = fs::remove_dir_all(&root);
}

/// Nghị định có danh sách riêng; câu lệnh sửa phụ lục không bị tính là chưa ghép được.
#[test]
fn nghi_dinh_thay_doi_gi() {
    use luat::web::doi::{danh_sach, trang, Nhom};
    let root = fixture("nghi-dinh");
    let mut ds = Vec::new();
    let mut ghi = |id: &str, so: &str, ngay: &str, ten: &str, dong: &[&str]| {
        let muc = serde_json::json!({
            "id": id, "so_ky_hieu": so, "loai": "Nghị định", "co_quan": "CHÍNH PHỦ",
            "ngay_ban_hanh": ngay, "ngay_hieu_luc": null, "trich_yeu": ten,
            "so_dieu": 1, "kb_path": "kb/n.md", "nguon": ""});
        let mut vb = muc.clone();
        vb["nguon"] = serde_json::json!({"ten": "Công báo", "url": "https://congbao.chinhphu.vn/x.htm",
            "fetched_at": "2026-12-13T05:00:00Z", "page_sha256": "ab", "files": []});
        vb["cau_truc"] =
            serde_json::json!([{"kind": "dieu", "so": "1", "tieu_de": ten, "noi_dung": dong}]);
        fs::write(root.join(format!("data/van-ban/{id}.json")), vb.to_string()).unwrap();
        ds.push(muc);
    };
    ghi(
        "congbao-20",
        "10/2015/NĐ-CP",
        "2015-06-01",
        "Quy định về du lịch",
        &["1. Nộp hồ sơ tại phường."],
    );
    ghi(
        "congbao-21",
        "20/2020/NĐ-CP",
        "2020-01-01",
        "Sửa đổi, bổ sung một số điều của Nghị định số 10/2015/NĐ-CP",
        &[
            "1. Sửa đổi khoản 1 Điều 1 như sau:",
            "“1. Nộp hồ sơ qua mạng.”.",
            "2. Thay thế Phụ lục I ban hành kèm theo Nghị định số 10/2015/NĐ-CP.",
        ],
    );
    let p = root.join("data/catalog.json");
    let mut cat: serde_json::Value = serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
    cat["van_ban"].as_array_mut().unwrap().extend(ds);
    fs::write(&p, cat.to_string()).unwrap();
    let app = load_app(&root);
    app.thay_doi.lay();

    assert!(danh_sach(&app, Nhom::NghiDinh).contains("Nghị định 20/2020/NĐ-CP"));
    assert!(!danh_sach(&app, Nhom::Luat).contains("20/2020/NĐ-CP"));
    let t = trang(
        &app,
        &luat::web::search::load_doc(&root, "congbao-21").unwrap(),
    )
    .expect("có trang so sánh");
    assert!(t.contains("Sửa phụ lục, biểu mẫu: 1 câu lệnh"), "{t}");
    assert!(!t.contains("Chưa ghép được"), "{t}");
    let _ = fs::remove_dir_all(&root);
}

/// Luật mới thay luật cũ: ghép điều dù đổi số, nêu điều chưa thấy ở mỗi bên, nối từ cả hai trang.
#[test]
fn luat_moi_thay_luat_cu() {
    let root = fixture("thay-the");
    let luat = |id: &str, so: &str, ngay: &str, thay: serde_json::Value, dieu: &[(&str, &str)]| {
        let ct: Vec<_> = dieu
            .iter()
            .enumerate()
            .map(|(i, (ten, dong))| {
                serde_json::json!({"kind": "dieu", "so": (i + 1).to_string(), "tieu_de": ten, "noi_dung": [dong]})
            })
            .collect();
        let muc = serde_json::json!({
            "id": id, "so_ky_hieu": so, "loai": "Luật", "co_quan": "QUỐC HỘI",
            "ngay_ban_hanh": ngay, "ngay_hieu_luc": null, "trich_yeu": "Luật Thư viện",
            "so_dieu": dieu.len(), "kb_path": "kb/t.md", "nguon": ""});
        let mut vb = muc.clone();
        vb["nguon"] = serde_json::json!({"ten": "Công báo", "url": "https://congbao.chinhphu.vn/x.htm",
            "fetched_at": "2026-12-13T05:00:00Z", "page_sha256": "ab", "files": []});
        vb["cau_truc"] = ct.into();
        vb["quan_he"] = thay;
        fs::write(root.join(format!("data/van-ban/{id}.json")), vb.to_string()).unwrap();
        muc
    };
    let chung = [
        (
            "Phạm vi điều chỉnh",
            "Luật này quy định về tổ chức và hoạt động thư viện.",
        ),
        (
            "Bạn đọc",
            "Bạn đọc được mượn sách báo và sử dụng phòng đọc miễn phí.",
        ),
        (
            "Người làm công tác thư viện",
            "Người làm công tác thư viện được đào tạo nghiệp vụ, hưởng phụ cấp độc hại.",
        ),
        (
            "Kinh phí",
            "Ngân sách nhà nước bảo đảm kinh phí mua tài liệu hằng năm.",
        ),
        (
            "Kiểm kê tài liệu",
            "Tài liệu quý hiếm phải được kiểm kê, số hóa định kỳ.",
        ),
        (
            "Khen thưởng",
            "Tổ chức có thành tích xuất sắc được khen thưởng theo quy định.",
        ),
        (
            "Liên thông thư viện",
            "Các thư viện chia sẻ mục lục và cho mượn liên thư viện.",
        ),
    ];
    let mut cu = chung.to_vec();
    cu.push((
        "Đăng ký hoạt động",
        "Thư viện tư nhân nộp hồ sơ xin giấy phép tại sở <văn hóa>.",
    ));
    cu.push((
        "Hiệu lực thi hành",
        "Luật này có hiệu lực từ ngày 01 tháng 7 năm 2012.",
    ));
    let mut moi = vec![(
        "Chuyển đổi số",
        "Nền tảng điện tử dùng chung kết nối dữ liệu mở toàn quốc.",
    )];
    moi.extend(chung);
    moi[2].1 = "Bạn đọc được mượn sách báo và sử dụng phòng đọc có thu tiền.";
    moi.push((
        "Hiệu lực thi hành",
        "Luật này có hiệu lực từ ngày 01 tháng 7 năm 2026.",
    ));
    let muc = [
        luat(
            "congbao-10",
            "11/2011/QH13",
            "2011-06-01",
            serde_json::json!([]),
            &cu,
        ),
        luat(
            "congbao-11",
            "12/2025/QH15",
            "2025-06-01",
            serde_json::json!([{"loai": "thay_the", "so_ky_hieu": "11/2011/QH13", "id": "congbao-10"}]),
            &moi,
        ),
    ];
    let p = root.join("data/catalog.json");
    let mut cat: serde_json::Value = serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
    cat["van_ban"].as_array_mut().unwrap().extend(muc);
    fs::write(&p, cat.to_string()).unwrap();
    let app = load_app(&root);
    app.thay_doi.lay();

    let doc = |id: &str| luat::web::search::load_doc(&root, id).unwrap();
    let (m, c) = (doc("congbao-11"), doc("congbao-10"));
    let t = luat::web::doi::trang_thay(&app, &m, "congbao-10").expect("có trang so sánh");
    // Điều 3 mới là Điều 2 cũ, chữ khác được tô.
    assert!(
        t.contains("Văn bản cũ: <span data-ten>Điều 2. Bạn đọc"),
        "{t}"
    );
    assert!(t.contains("<del>miễn phí</del>") && t.contains("<ins>có thu tiền</ins>"));
    assert!(t.contains(r#"<details class="dt moi" id="m-dieu-1">"#));
    assert!(t.contains(r#"<details class="dt bo" id="c-dieu-8">"#));
    assert!(!t.contains("<văn hóa>"), "nội dung phải được thoát HTML");
    // Chỉ cặp thật sự thay nhau mới có trang.
    assert!(luat::web::doi::trang_thay(&app, &c, "congbao-11").is_none());
    assert!(luat::web::doi::trang_thay(&app, &m, "../catalog").is_none());

    let lk = r#"href="/luat/thay-doi/congbao-11/congbao-10""#;
    assert!(html::van_ban(&app, &m).contains(lk));
    assert!(html::van_ban(&app, &c).contains(lk));
    assert!(luat::web::doi::danh_sach(&app, luat::web::doi::Nhom::Luat).contains(lk));
    let _ = fs::remove_dir_all(&root);
}

/// Luật mới chưa có hiệu lực: tìm tên luật thì luật đang áp dụng đứng trước, trang của luật đó báo
/// ngày bị thay.
#[test]
fn luat_dang_ap_dung_dung_truoc_luat_moi() {
    let root = fixture("sap-thay");
    let luat = |id: &str, so: &str, ngay: &str, hl: &str, tt: &str, qh: serde_json::Value| {
        let muc = serde_json::json!({
            "id": id, "so_ky_hieu": so, "loai": "Luật", "co_quan": "QUỐC HỘI",
            "ngay_ban_hanh": ngay, "ngay_hieu_luc": hl, "trich_yeu": "Luật Thư viện",
            "tinh_trang": tt, "so_dieu": 1, "kb_path": "kb/t.md", "nguon": ""});
        let mut vb = muc.clone();
        vb["nguon"] = serde_json::json!({"ten": "Công báo", "url": "https://congbao.chinhphu.vn/x.htm",
            "fetched_at": "2026-12-13T05:00:00Z", "page_sha256": "ab", "files": []});
        vb["cau_truc"] = serde_json::json!([{"kind": "dieu", "so": "1", "tieu_de": "Phạm vi điều chỉnh",
            "noi_dung": ["Luật này quy định về tổ chức và hoạt động thư viện."]}]);
        vb["quan_he"] = qh;
        fs::write(root.join(format!("data/van-ban/{id}.json")), vb.to_string()).unwrap();
        muc
    };
    let muc = [
        luat(
            "congbao-21",
            "12/2026/QH16",
            "2026-06-01",
            "2099-07-01",
            "chua_co_hieu_luc",
            serde_json::json!([{"loai": "thay_the", "so_ky_hieu": "11/2011/QH13", "id": "congbao-20"}]),
        ),
        luat(
            "congbao-20",
            "11/2011/QH13",
            "2011-06-01",
            "2012-07-01",
            "con_hieu_luc",
            serde_json::json!([]),
        ),
    ];
    let p = root.join("data/catalog.json");
    let mut cat: serde_json::Value = serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
    cat["van_ban"].as_array_mut().unwrap().extend(muc);
    fs::write(&p, cat.to_string()).unwrap();
    let app = load_app(&root);
    let r = app
        .search
        .search_ex(
            "luật thư viện",
            Default::default(),
            0,
            10,
            false,
            luat::web::search::Xem::VanBan,
        )
        .unwrap();
    assert_eq!(r.nhom[0].dau.id, "congbao-20");
    let trang = html::van_ban(
        &app,
        &luat::web::search::load_doc(&root, "congbao-20").unwrap(),
    );
    assert!(trang.contains("Bị thay từ 01/07/2099"), "{trang}");
    let _ = fs::remove_dir_all(&root);
}

/// Bản tiếng Anh, tiếng Nhật: liên kết giữ ngôn ngữ, nội dung luật giữ nguyên, trang chính không
/// còn câu giao diện nào thiếu bản dịch (thiếu thì thêm mục vào src/web/dich, xem docs/NGON_NGU.md).
#[test]
fn giao_dien_en_ja() {
    use luat::web::da_ngu::{dich_soat, Nn};
    let site = Some("https://vd.test");
    let doc = |p: &str| get_site("/luat", p, site).text().unwrap();

    let mut thieu = Vec::new();
    for p in [
        "/luat/",
        "/luat/tim?q=dat+dai",
        "/luat/tim?q=khongcotunay",
        "/luat/danh-muc",
        "/luat/danh-muc?kieu=bang",
        "/luat/tong-hop",
        "/luat/huong-dan",
        "/luat/ve-qlaw",
        "/luat/tra-loi",
        "/luat/thay-doi",
        "/luat/thay-doi?loai=nghi-dinh",
        "/luat/tra-bang",
        "/luat/tinh",
        "/luat/van-ban/congbao-1",
        "/luat/khong-co-trang-nay",
    ] {
        let h = doc(p);
        for nn in [Nn::En, Nn::Ja] {
            for x in dich_soat(nn, "/luat", &h).1 {
                thieu.push(format!("{p} {nn:?}: {x}"));
            }
        }
    }
    assert!(thieu.is_empty(), "câu chưa dịch:\n{}", thieu.join("\n"));

    let en = doc("/luat/en/van-ban/congbao-1");
    assert!(en.contains(r#"<html lang="en""#));
    assert!(en.contains("Đất nông nghiệp có thời hạn 50 năm."));
    assert!(en.contains(r#"href="/luat/en/danh-muc""#));
    assert!(en.contains(r#"href="/luat/ja/van-ban/congbao-1""#));
    // Nội dung chưa dịch nên bản tiếng Việt là bản chính của trang này.
    assert!(en.contains(r#"<link rel="canonical" href="https://vd.test/van-ban/congbao-1">"#));

    // Gợi ý khi gõ ở bản tiếng Anh, tiếng Nhật mở trang cùng thứ tiếng.
    for nn in ["en", "ja"] {
        let g = doc(&format!("/luat/{nn}/goi-y?q=dat+dai"));
        assert!(
            g.contains(&format!(r#""/luat/{nn}/van-ban/congbao-1""#)),
            "{g}"
        );
    }

    // Số phiên bản đang chạy ở chân trang, đủ ba ngôn ngữ.
    for (p, nhan) in [
        ("/luat/", "Phiên bản"),
        ("/luat/en/", "Version"),
        ("/luat/ja/", "バージョン"),
    ] {
        let h = doc(p);
        let chan = &h[h.find("<footer><div").unwrap()..];
        let chan = &chan[..chan.find("</footer>").unwrap()];
        let dong = format!(
            r#"<span class="ver">{nhan} {}</span>"#,
            env!("CARGO_PKG_VERSION")
        );
        assert!(chan.contains(&dong), "{p}: {chan}");
    }

    // Plugin nền tối: khóa Dark Reader phải có trước script đầu trang, màu do trang tự chọn.
    for p in ["/luat/", "/luat/ja/", "/luat/van-ban/congbao-1"] {
        let h = doc(p);
        let khoa = h.find(r#"<meta name="darkreader-lock">"#).unwrap();
        assert!(khoa < h.find("<script>").unwrap(), "{p}");
        assert!(h.contains(r#"<meta name="color-scheme" content="light dark">"#));
        // Nấc Auto chỉ theo mặt trời, không dò xem trình duyệt có ép tối hay không.
        assert!(
            h.contains("m==='auto'?(qlawTroi(Date.now())?'light':'dark'):m"),
            "{p}"
        );
        assert!(!h.contains("__darkreader__"), "{p}");
    }
    let css = doc("/luat/static/style.css");
    assert!(css.contains("color-scheme:only light") && css.contains("color-scheme:only dark"));

    let ja = doc("/luat/ja/");
    assert!(
        ja.contains(r#"hreflang="en" href="https://vd.test/en/""#),
        "{ja}"
    );
    // Script đứng cuối trang, không defer (Safari chạy defer trước khi có CSS); từ điển trước app.js.
    let cho = |f: &str| {
        ja.find(&format!(r#"<script src="/luat/static/{f}?v="#))
            .unwrap_or_else(|| panic!("thiếu {f}"))
    };
    assert!(cho("dich-ja.js") < cho("app.js"));
    assert!(ja.find("</aside>").is_some_and(|p| p < cho("dich-ja.js")));
    assert!(ja
        .split("<script")
        .skip(1)
        .all(|x| !x[..x.find('>').unwrap()].contains("defer")));
    let js = doc("/luat/static/dich-ja.js");
    assert!(js.starts_with("window.QLAW_DICH={"));
    // Gõ đúng số hiệu ở bản tiếng Anh vẫn mở bản tiếng Anh.
    let r = get_site("/luat", "/luat/en/tim?q=31%2F2024%2FQH15", site);
    assert!(
        r.url().path().starts_with("/luat/en/van-ban/"),
        "{}",
        r.url()
    );
}

/// Trang điều ước quốc tế: dùng danh mục thật trong repo, đủ ba thứ tiếng, lọc theo chủ đề và nước.
#[test]
fn trang_quoc_te() {
    use luat::web::da_ngu::{dich_soat, Nn};
    use luat::web::quoc_te::{trang, Loc};
    let root = fixture("quoc-te");
    for f in ["dieu-uoc.json", "dieu-uoc-bo-sung.json"] {
        fs::copy(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("data")
                .join(f),
            root.join("data").join(f),
        )
        .unwrap();
    }
    let app = load_app(&root);
    assert!(app.quoc_te.len() > 1900);
    let rong = Loc::default();
    let mut thieu = std::collections::BTreeSet::new();
    for (l, p) in [
        (rong, 0),
        (rong, 5),
        (
            Loc {
                cd: "Thuế",
                nhom: "song_phuong",
                ..rong
            },
            0,
        ),
        (
            Loc {
                q: "khong co cai nay",
                ..rong
            },
            0,
        ),
    ] {
        let h = trang(&app, l, p);
        for nn in [Nn::En, Nn::Ja] {
            for x in dich_soat(nn, "/luat", &h).1 {
                thieu.insert(format!("{nn:?}: {x}"));
            }
        }
    }
    assert!(
        thieu.is_empty(),
        "câu chưa dịch:\n{}",
        thieu.into_iter().collect::<Vec<_>>().join("\n")
    );
    let h = trang(
        &app,
        Loc {
            q: "thue hai lan",
            dt: "Nhật Bản",
            ..rong
        },
        0,
    );
    assert!(
        h.contains("Nhật Bản") && h.contains("treaty.mofa.gov.vn"),
        "{h}"
    );
}

/// Luật có bản dịch tham khảo: đoạn dịch đứng cạnh nguyên văn, bản tiếng Việt không đổi, nguyên
/// văn đổi thì báo bản dịch cũ, và không còn câu giao diện thiếu bản dịch.
#[test]
fn ban_dich_tham_khao() {
    use luat::web::ban_dich;
    use luat::web::da_ngu::{dich_soat, Nn};
    let root = fixture("ban-dich");
    let p = root.join("data/ban-dich");
    fs::create_dir_all(&p).unwrap();
    fs::write(
        p.join("congbao-1.txt"),
        "= nhom doanh-nghiep\n= e Land Law\n= j 土地法\n@ 2\n#e Term of land use\n#j 土地使用期間\n\
         !e Amended later.\n!j 後に改正。\n\
         1e Agricultural land has a term of 50 years.\n1j 農地の期間は50年とする。\n\
         2e | A & Co | <c> |\n2j | 甲 | <d> |\n",
    )
    .unwrap();
    assert_eq!(luat::ban_dich::ghi_dau(&root).unwrap(), 1);
    let k = luat::ban_dich::soat(&root).unwrap();
    assert!(k.loi.is_empty() && k.cu.is_empty(), "{k:?}");

    let app = load_app(&root);
    let d = luat::web::search::load_doc(&root, "congbao-1").unwrap();
    let vi = html::van_ban(&app, &d);
    assert!(!vi.contains("50 years") && !vi.contains(r#"class="bd""#));

    let en = html::van_ban_nn(&app, &d, Nn::En);
    for x in [
        "Land Law",
        "Term of land use",
        "Amended later.",
        "Agricultural land has a term of 50 years.",
        "Đất nông nghiệp có thời hạn 50 năm.",
        "A &amp; Co",
        "&lt;c&gt;",
        "Đã dịch 1/2 điều.",
        "Chỉ bản tiếng Việt có giá trị pháp lý.",
    ] {
        assert!(en.contains(x), "thiếu {x}");
    }
    assert!(!en.contains("Nguyên văn đã đổi"));
    assert!(html::van_ban_nn(&app, &d, Nn::Ja).contains("農地の期間は50年とする。"));

    let mut thieu = vec![];
    for nn in [Nn::En, Nn::Ja] {
        for h in [ban_dich::trang(&app, nn), html::van_ban_nn(&app, &d, nn)] {
            thieu.extend(dich_soat(nn, "/luat", &h).1);
        }
    }
    assert!(thieu.is_empty(), "câu chưa dịch:\n{}", thieu.join("\n"));

    let f = p.join("congbao-1.txt");
    let s = fs::read_to_string(&f).unwrap();
    let doi: String = s
        .lines()
        .map(|l| {
            if l.starts_with("@ 2 ") {
                "@ 2 000000000000"
            } else {
                l
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(&f, doi).unwrap();
    let app = load_app(&root);
    let en = html::van_ban_nn(&app, &d, Nn::En);
    assert!(en.contains("Nguyên văn đã đổi sau khi dịch"));
    let _ = fs::remove_dir_all(&root);
}

/// Công cụ tính chạy trên đúng các văn bản làm căn cứ trong repo: kết quả, lỗi nhập, liên kết căn
/// cứ mở đúng khoản và nằm trong `can_cu` đã soát, bản Anh, Nhật không còn câu tiếng Việt.
#[test]
fn cong_cu_tinh_theo_van_ban_trong_repo() {
    use luat::web::da_ngu::{dich_soat, Nn};
    use luat::web::tinh;
    use std::collections::{BTreeSet, HashMap};

    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = fixture("tinh");
    fs::create_dir_all(root.join("data/tinh")).unwrap();
    // Nghị định giảm thuế giá trị gia tăng đã hết hiệu lực, chỉ còn dùng khi tính cho năm 2026 nên
    // không ghi trong can_cu.
    const HET_HAN: &str = "congbao-45374";
    // Nghị định lương tối thiểu không ghi trong can_cu vì trang tự tìm bản đang áp dụng.
    let mut ma = BTreeSet::from(["congbao-46568", "congbao-470908", HET_HAN].map(String::from));
    let mut can_cu: HashMap<String, BTreeSet<(String, String)>> = HashMap::new();
    for khoa in tinh::cac_trang()
        .iter()
        .filter_map(|d| d.strip_prefix("/tinh/"))
    {
        let f = format!("data/tinh/{khoa}.md");
        // Căn cứ chỉ có trong gói dữ liệu (không nằm trong git) thì trang ghi chữ thường, không dẫn.
        let s: String = fs::read_to_string(repo.join(&f))
            .unwrap()
            .lines()
            .filter(|l| {
                l.strip_prefix("can_cu: ").is_none_or(|c| {
                    let id = c.split(' ').next().unwrap();
                    repo.join(format!("data/van-ban/{id}.json")).exists()
                })
            })
            .map(|l| format!("{l}\n"))
            .collect();
        for l in s.lines().filter_map(|l| l.strip_prefix("can_cu: ")) {
            let (id, dieu) = l.split('|').next().unwrap().trim().split_once(' ').unwrap();
            ma.insert(id.into());
            for d in dieu.split(',') {
                can_cu
                    .entry(khoa.into())
                    .or_default()
                    .insert((id.into(), d.trim().into()));
            }
        }
        fs::write(root.join(&f), s).unwrap();
    }
    for id in &ma {
        let f = format!("data/van-ban/{id}.json");
        fs::copy(repo.join(&f), root.join(&f)).unwrap();
    }
    let mut cat: serde_json::Value =
        serde_json::from_slice(&fs::read(repo.join("data/catalog.json")).unwrap()).unwrap();
    cat["van_ban"]
        .as_array_mut()
        .unwrap()
        .retain(|v| v["id"].as_str().is_some_and(|x| ma.contains(x)));
    fs::write(root.join("data/catalog.json"), cat.to_string()).unwrap();
    let mut app = load_app(&root);
    // Ở đây chỉ thử cách tính. Căn cứ còn đúng hay không đổi theo dữ liệu từng ngày, có ca riêng:
    // `can_cu_cong_cu_tinh_con_dung`.
    for t in &mut app.tinh {
        t.can_soat.clear();
    }

    let nay = chrono::NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
    // (công cụ, số nhập, các chữ phải có)
    let ca: &[(&str, &str, &[&str])] = &[
        ("luong-huu", "", &["Điền các ô rồi bấm Tính."]),
        (
            "luong-huu",
            "gioi=nam&ts=3&ns=1966&dn=32&dt=4&bq=10.000.000&dien=thuong",
            &["7.000.000 đồng", "Nhận từ tháng 01/2028"],
        ),
        (
            "luong-huu",
            "gioi=nam&ts=3&ns=1966&dn=37&dt=3&bq=10tr&dien=thuong&nt=12&nn=2028",
            &["7.500.000 đồng", "35.000.000 đồng"],
        ),
        (
            "luong-huu",
            "gioi=nam&ts=13&ns=1920&dn=70&bq=10",
            &["Chưa tính được", "Năm sinh từ 1940", "Số tiền quá nhỏ."],
        ),
        ("thue-tncn", "", &["Tiền lương đóng bảo hiểm"]),
        (
            "thue-tncn",
            "tn=250.000.000&pt=2&vung=4&hn=5.000.000",
            &[
                "60.243.550 đồng",
                "trần 74.000.000 đồng",
                "184.209.450 đồng",
                "Ban hành",
                "10/12/2025",
            ],
        ),
        // Gõ kiểu nào cũng viết lại thành 50.000.000; đủ năm bậc, phép tính viết ra số.
        (
            "thue-tncn",
            "tn=50tr&pt=1",
            &[
                r#"value="50.000.000""#,
                "1.805.000 đồng",
                "50.000.000 − 5.250.000 − 21.700.000 = <b>23.050.000</b>",
                "Trên 100.000.000 đồng",
            ],
        ),
        ("thue-tncn", "tn=15tr", &["nên không phải nộp thuế"]),
        // Bốn cách nhập cùng ra một kết quả. Số ở cách khác gửi kèm thì bỏ qua.
        (
            "thue-tncn",
            "co=tong&tg=53tr&mt=3tr&pt=1&tn=abc",
            &[
                "1.805.000 đồng",
                "53.000.000 − 3.000.000 = <b>50.000.000</b>",
                "50.000.000 − 5.250.000 − 1.805.000 + 3.000.000 = <b>45.945.000</b>",
            ],
        ),
        (
            "thue-tncn",
            "co=bh&lb=20tr&pc=30tr&pt=1",
            &[
                "20.000.000 + 30.000.000 = <b>50.000.000</b>",
                "8% × 20.000.000",
            ],
        ),
        (
            "thue-tncn",
            "co=nhan&nh=42.945.000&pt=1",
            &[
                "1.805.000 đồng",
                "42.945.000 + 5.250.000 + 1.805.000 = <b>50.000.000</b>",
                "Tính trên thu nhập chịu thuế 50.000.000 đồng",
            ],
        ),
        (
            "thue-tncn",
            "co=nhan&nh=43.945.000&mt=1tr&pt=1",
            &["42.945.000 + 5.250.000 + 1.805.000 = <b>50.000.000</b>"],
        ),
        (
            "thue-tncn",
            "co=tong&tg=10tr&mt=10tr",
            &["Chưa tính được", "Phải nhỏ hơn số tiền ở ô trên."],
        ),
        (
            "thue-tncn",
            "co=bh&lb=1tr",
            &["Chưa tính được", "thấp nhất là 2.530.000 đồng"],
        ),
        // Liên kết mở sẵn một cách nhập, chưa có số thì chưa báo lỗi.
        ("thue-tncn", "co=nhan", &["Điền các ô rồi bấm Tính."]),
        (
            "thue-tncn",
            "ky=nam&tn=600.000.000&bh=55.000.000&pt=12&yt=28.000.000&gd=20.000.000&hn=50tr",
            &["14.560.000 đồng", "tối đa 36.000.000 đồng"],
        ),
        (
            "thoi-viec",
            "ly=thoi&ln=16&lt=4&bn=10&luong=12.000.000",
            &["39.000.000 đồng"],
        ),
        (
            "thoi-viec",
            "ly=mat&ln=1&lt=4&tt=3&luong=12.000.000",
            &["24.000.000 đồng", "ít nhất bằng 2 tháng lương"],
        ),
        (
            "thoi-viec",
            "ly=khong&ln=6&luong=12.000.000",
            &["Không có trợ cấp thôi việc"],
        ),
        (
            "thoi-viec",
            "luong=<script>x</script>",
            &["Chưa tính được", "&lt;script&gt;x&lt;/script&gt;"],
        ),
        ("lam-them", "", &["Ban đêm tính từ 22 giờ"]),
        (
            "lam-them",
            "luong=10.400.000&gc=208&tn=30&td=4&truoc=1&nn=8&nd=2&ln=1,5&ld=1&dc=16",
            &["4.400.000 đồng", "210%", "là 46,5 giờ, vượt mức 40 giờ"],
        ),
        // Giờ lẻ gõ dấu chấm thì viết lại bằng dấu phẩy.
        (
            "lam-them",
            "luong=10tr&gc=208&tn=2.5&dc=1.5",
            &[r#"value="2,5""#, r#"value="1,5""#],
        ),
        (
            "lam-them",
            "luong=10tr&gc=0&tn=2,555",
            &["Chưa tính được", "Chỉ nhập số giờ"],
        ),
        ("that-nghiep", "", &["Lý do nghỉ việc"]),
        (
            "that-nghiep",
            "ly=dung&dn=5&dt=5&bq=10.000.000&vung=1",
            &["6.000.000 đồng", "Nhận trong 5 tháng", "5 × 5.310.000"],
        ),
        // Tháng đóng cuối sang năm 2027: mức tối đa theo lương tối thiểu mới.
        (
            "that-nghiep",
            "ly=dung&dn=13&dt=2&bq=80.000.000&vung=4&tc=1&nc=2027",
            &["20.200.000 đồng", "399/2026/NĐ-CP", "14 tháng vượt"],
        ),
        ("that-nghiep", "ly=dung&dt=8&bq=9tr", &["Chưa đủ điều kiện"]),
        ("that-nghiep", "ly=trai", &["Không có trợ cấp thất nghiệp"]),
        ("thai-san", "", &["Người mẹ"]),
        ("thai-san", "ai=chong", &["Người chồng"]),
        (
            "thai-san",
            "dk=6&ts=12&ns=2026&con=1&hai=1&bq=10.000.000",
            &["75.060.000 đồng", "Nghỉ 7 tháng"],
        ),
        // Sinh con thứ hai trước ngày 01/07/2026: vẫn 6 tháng, mức tham chiếu cũ.
        (
            "thai-san",
            "dk=vs&ts=6&ns=2026&hai=1&bq=10.000.000",
            &["64.680.000 đồng", "Nghỉ 6 tháng"],
        ),
        (
            "thai-san",
            "dk=6&ts=12&ns=2026&con=2&hai=1&bq=10.000.000",
            &["Luật chưa nói rõ"],
        ),
        (
            "thai-san",
            "ai=chong&ts=12&ns=2026&con=1&hai=1&mot=1&bq=12.000.000",
            &["10.060.000 đồng", "10 ngày làm việc"],
        ),
        (
            "thai-san",
            "ai=chong&ts=12&ns=2025&con=3&pt=1&bq=12.000.000",
            &["8.500.000 đồng", "17 ngày làm việc"],
        ),
        (
            "thai-san",
            "dk=khong&ts=1&ns=2020",
            &["Chưa tính được", "Chỉ nhận từ tháng 07/2025"],
        ),
        ("nha-dat", "", &["Giá ghi trong hợp đồng"]),
        ("nha-dat", "viec=tang", &["Người cho, người để lại di sản"]),
        (
            "nha-dat",
            "gia=3.000.000.000&bang=1.800.000.000&co=nha&mien=khong",
            &["77.200.000 đồng", "60.000.000 đồng", "2.200.000 đồng"],
        ),
        (
            "nha-dat",
            "gia=3.000.000.000&bang=4.800.000.000&co=dat&mien=mot",
            &["Miễn khi bán nhà ở, đất ở duy nhất", "24.000.000 đồng"],
        ),
        (
            "nha-dat",
            "gia=1.000.000.000&co=dat&mien=than",
            &["6.000.000 đồng", "tạm lấy giá hợp đồng"],
        ),
        (
            "nha-dat",
            "viec=tang&bang=1.520.000.000&than=khong",
            &["150.000.000 đồng", "7.600.000 đồng"],
        ),
        (
            "nha-dat",
            "viec=tang&bang=1.520.000.000&than=co",
            &["1.312.000 đồng", "giữa người thân"],
        ),
        ("ho-kinh-doanh", "", &["Doanh thu dịch vụ"]),
        ("ho-kinh-doanh", "loai=thue", &["Tiền cho thuê thu được"]),
        (
            "ho-kinh-doanh",
            "nam=2026&hh=2.000.000.000&cp=1.999.000.000",
            &["20.105.000 đồng", "theo lợi nhuận, ít hơn cách kia"],
        ),
        (
            "ho-kinh-doanh",
            "nam=2026&hh=1.200.000.000&dv=800.000.000&giam=1",
            &["45.100.000 đồng", "1% × 80% × 1.200.000.000 đồng"],
        ),
        (
            "ho-kinh-doanh",
            "nam=2026&sx=5.000.000.000&cp=4 tỷ",
            &["269.000.000 đồng", "17% × 1.000.000.000 đồng"],
        ),
        (
            "ho-kinh-doanh",
            "nam=2026&hh=4.000.000.000",
            &["Chưa tính được", "cần nhập chi phí"],
        ),
        (
            "ho-kinh-doanh",
            "nam=2027&hh=4.000.000.000&giam=1",
            &["50.500.000 đồng", "Luật 33/2026/QH16"],
        ),
        (
            "ho-kinh-doanh",
            "nam=2027&hh=10.000.000.001",
            &["Chưa tính được", "Doanh thu trên 10 tỷ đồng"],
        ),
        (
            "ho-kinh-doanh",
            "hh=1 tỷ",
            &["Không phải nộp hai loại thuế này"],
        ),
        (
            "ho-kinh-doanh",
            "loai=thue&tt=1.200.000.000",
            &["67.000.000 đồng"],
        ),
        ("an-phi", "", &["Loại vụ án"]),
        (
            "an-phi",
            "loai=ds&gia=500.000.000&duoc=300.000.000",
            &["25.000.000 đồng", "12.000.000 đồng"],
        ),
        (
            "an-phi",
            "loai=lh&gia=2.000.000.000&duoc=1.000.000.000&rg=1",
            &["42.150.000 đồng", "Giảm 50% theo thủ tục rút gọn"],
        ),
        ("an-phi", "loai=hc", &["300.000 đồng", "Đối thoại thành"]),
        (
            "an-phi",
            "loai=ld&gia=900tr",
            &["22.000.000 đồng", "Người lao động đòi lương"],
        ),
        (
            "an-phi",
            "loai=chia&gia=5tr&duoc=9tr",
            &["Chưa tính được", "không được lớn hơn"],
        ),
    ];
    let mut dan: BTreeSet<(String, String)> = BTreeSet::new();
    let mut thieu = Vec::new();
    for &(khoa, q, co) in ca {
        let p: HashMap<String, String> = q
            .split('&')
            .filter_map(|x| x.split_once('='))
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let h = tinh::trang(&app, khoa, &p, nay).unwrap();
        for c in co {
            assert!(h.contains(c), "{khoa}?{q}: thiếu {c:?}\n{h}");
        }
        assert!(!h.contains("có thể đã đổi"), "{khoa}: căn cứ cần soát lại");
        // Ô nào cũng có chú thích; bảng căn cứ có ngày ban hành.
        let o = h.matches(r#"class="ct-o"#).count();
        assert_eq!(h.matches(r#"class="ct-i""#).count(), o, "{khoa}?{q}");
        assert!(h.contains("Căn cứ pháp luật"), "{khoa}");
        assert!(!h.contains(r#"data-c="Ban hành"><span></span>"#), "{khoa}");
        for x in h.split("/luat/van-ban/").skip(1) {
            let Some((id, neo)) = x.split('"').next().and_then(|u| u.split_once('#')) else {
                continue;
            };
            let so = neo.trim_start_matches("dieu-").split('-').next().unwrap();
            assert!(
                id == HET_HAN || can_cu[khoa].contains(&(id.into(), so.into())),
                "{khoa}: dẫn {id}#{neo} nhưng không có trong data/tinh/{khoa}.md"
            );
            dan.insert((id.into(), neo.into()));
        }
        for nn in [Nn::En, Nn::Ja] {
            for x in dich_soat(nn, "/luat", &h).1 {
                thieu.push(format!("{khoa}?{q} {nn:?}: {x}"));
            }
        }
    }
    assert!(thieu.is_empty(), "câu chưa dịch:\n{}", thieu.join("\n"));
    assert!(dan.len() > 20, "{dan:?}");
    for id in dan.iter().map(|x| &x.0).collect::<BTreeSet<_>>() {
        let d = luat::web::search::load_doc(&root, id).unwrap();
        let h = html::van_ban(&app, &d);
        for (_, neo) in dan.iter().filter(|x| &x.0 == id) {
            assert!(
                h.contains(&format!("id=\"{neo}\"")),
                "{id}: không có chỗ #{neo}"
            );
        }
    }
    assert!(tinh::trang(&app, "khong-co", &HashMap::new(), nay).is_none());

    // Căn cứ đổi mà công thức chưa soát lại: trang phải cảnh báo.
    let f = root.join("data/tinh/thoi-viec.md");
    let s = fs::read_to_string(&f).unwrap().replace("| ", "| 0");
    fs::write(&f, s).unwrap();
    let h = tinh::trang(&load_app(&root), "thoi-viec", &HashMap::new(), nay).unwrap();
    assert!(h.contains("có thể đã đổi"));
    let _ = fs::remove_dir_all(&root);
}

/// Căn cứ của công cụ tính còn hiệu lực, chưa đổi chữ, không bị văn bản lạ sửa. Đỏ nghĩa là phải đọc
/// lại luật rồi sửa `data/tinh`. Workflow `cap-nhat` bỏ qua ca này trước khi tự gộp: dữ liệu mới vẫn
/// phải lên trang để công cụ hiện cảnh báo, và việc soát đã có issue "Thẻ trả lời cần soát" nhắc.
#[test]
fn can_cu_cong_cu_tinh_con_dung() {
    use luat::web::tra_loi;
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let ds = tra_loi::nap(repo, tra_loi::THU_MUC_TINH);
    assert!(!ds.is_empty());
    let sai: Vec<String> = ds
        .iter()
        .flat_map(|t| t.can_soat.iter().map(move |l| format!("{}: {l}", t.id)))
        // Văn bản chỉ có trong gói dữ liệu, không nằm trong git.
        .filter(|l| !l.contains(": kho không có văn bản "))
        .collect();
    assert!(sai.is_empty(), "{}", sai.join("\n"));
}

/// Lương, thu nhập gửi trong thân POST: không có trong địa chỉ trang, không vào bộ đệm.
#[test]
fn cong_cu_tinh_khong_de_so_o_dia_chi() {
    let r = gui(
        "/luat",
        "/luat/en/tinh/thue-tncn?ky=nam",
        None,
        Some("tn=600.000.000&bh=55.000.000&pt=12"),
    );
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers()["cache-control"], "no-store");
    assert!(r.url().as_str().ends_with("/luat/en/tinh/thue-tncn?ky=nam"));
    let h = r.text().unwrap();
    assert!(h.contains("Personal income tax for the year"), "{h}");
    assert!(h.contains(r#"action="/luat/en/tinh/thue-tncn?ky=nam#kq" method="post""#));
    // Số đã nhập chỉ nằm trong ô nhập, không nằm trong liên kết nào của trang.
    assert!(h.contains(r#"value="600.000.000""#));
    assert!(!h.contains("tn=600"));

    let dai: &'static str = Box::leak("tn=1&".repeat(4000).into_boxed_str());
    let r = gui("/luat", "/luat/tinh/thue-tncn", None, Some(dai));
    assert_eq!(r.status(), 413);
}

/// Thang văn bản: một bậc có nhiều loại thì đếm riêng từng loại, "Nghị quyết" và "Quyết định" đếm
/// theo cơ quan; liên kết mở danh mục đã lọc đúng số đó và gỡ được bộ lọc cơ quan.
#[test]
fn thang_van_ban_dem_theo_co_quan() {
    let root = fixture_lv("thang-cq");
    let mut app = load_app(&root);
    for (i, loai, cq) in [
        (0, "Nghị quyết", "QUỐC HỘI"),
        (1, "Quyết định", "THỦ TƯỚNG CHÍNH PHỦ"),
        (2, "Nghị quyết", "Uỷ ban Thường vụ Quốc hội"),
    ] {
        app.catalog[i].loai = loai.into();
        app.catalog[i].co_quan = cq.into();
    }
    let p = html::tong_hop(&app);
    let url = |loai: &str, cq: &str| {
        format!(
            "/luat/danh-muc?loai={}&amp;cq={}",
            html::qs(loai),
            html::qs(cq)
        )
    };
    let ttg = url("Quyết định", "Thủ tướng Chính phủ");
    assert!(p.contains(&format!(r#"<a class="g" href="{ttg}">"#)));
    assert!(p.contains(r#"<em class="num">1 quyết định</em>"#));
    // Chỉ một nghị quyết của Quốc hội, nghị quyết của Ủy ban Thường vụ không tính vào.
    let qh = url("Nghị quyết", "Quốc hội");
    assert!(
        p.contains(&format!(r#"<a href="{qh}">1 nghị quyết</a>"#)),
        "{p}"
    );

    let mut q = lp("", "", "Nghị quyết");
    q.cq = "Quốc hội";
    let dm = html::danh_muc(&app, &q);
    assert!(dm.contains("<b>1</b><span>văn bản khớp bộ lọc"));
    assert!(dm.contains(r#"title="Bỏ điều kiện này">Quốc hội<i"#));
}

/// Ghi chú cách trích hiện bằng lời của người đọc, không lộ tên công cụ hay câu lệnh.
#[test]
fn ghi_chu_khong_lo_cau_lenh() {
    let root = fixture("ghi-chu");
    let app = load_app(&root);
    let goc = luat::web::search::load_doc(&root, "congbao-1").unwrap();
    let trang = |g: &str| {
        let mut d = goc.clone();
        d.ghi_chu = Some(g.into());
        html::van_ban(&app, &d)
    };
    let mo = "chưa có chữ để đọc trên trang này; xem bản gốc ở Phiếu nguồn.</span>";
    for (g, can) in [
        ("Nguồn chỉ có bản PDF scan, chưa nhận dạng chữ; chạy `luat ocr` (cần tesseract-ocr-vie).", mo),
        ("Nguồn chỉ có bản .doc/.rtf, chưa chuyển đổi được; chạy `luat chuyen-doc` (cần LibreOffice).", mo),
        ("Nguồn chỉ có bản .doc/.rtf, chưa chuyển đổi được; chạy `luat chuyen-doc`.", mo),
        ("Nguồn chỉ có bản .doc (Word 97), chưa tải hoặc chưa chuyển đổi; chạy `luat chuyen-doc` (cần LibreOffice).", mo),
        ("Chưa có file gốc để trích toàn văn; xem bản gốc theo đường dẫn nguồn (chạy `luat bo-sung-pdf` để tải PDF).", "theo đường dẫn nguồn.</span>"),
        ("Nguồn chỉ có bản .doc (Word 97); nội dung trích từ bản chuyển sang .docx bằng LibreOffice.", r#"class="warn nhe""#),
        ("Nguồn chỉ có bản PDF; nội dung trích bằng pdftotext, có thể lệch xuống dòng hoặc bảng.", r#"class="warn nhe""#),
        ("Nguồn chỉ có bản PDF scan; nội dung nhận dạng chữ bằng OCR (tesseract), có thể sai chữ, số.", r#"class="warn ocr""#),
    ] {
        let p = trang(g);
        assert!(p.contains(can), "{g}");
        for lo in ["`", "luat ocr", "tesseract", "LibreOffice", "pdftotext"] {
            let dau = p.find(r#"role="note""#).unwrap();
            let doan = &p[dau..dau + p[dau..].find("</p>").unwrap()];
            assert!(!doan.contains(lo), "còn {lo}: {doan}");
        }
    }
}

/// Không có kết quả và không bật bộ lọc: không hiện cột lọc, nút sắp xếp vô dụng.
#[test]
fn khong_ket_qua_khong_hien_bo_loc() {
    let app = load_app(&fixture("trong"));
    let f = luat::web::search::Filt {
        dung: true,
        ..Default::default()
    };
    let r = app
        .search
        .search_ex("zzkhongco", f, 0, 10, false, luat::web::search::Xem::VanBan)
        .unwrap();
    assert_eq!(r.so_muc, 0);
    let p = html::results_ex(&app, "zzkhongco", f, "", 0, &r, 20);
    assert!(p.contains(r#"<div class="empty khong">"#));
    assert!(!p.contains(r#"id="loc""#) && !p.contains(r#"class="hxem""#));
    let co = luat::web::search::Filt {
        loai: "Nghị định",
        ..f
    };
    let p = html::results_ex(&app, "zzkhongco", co, "", 0, &r, 20);
    assert!(p.contains(r#"id="loc""#));
}

/// Tài khoản: tắt thì trang không có dấu vết nào; bật thì HTML vẫn không phụ thuộc người xem, và API sổ ghi đòi
/// đăng nhập, không cho lưu đệm.
#[test]
fn tai_khoan_tat_bat() {
    let phuc_vu = |bat: Option<bool>| {
        let root = fixture("tai-khoan");
        let mut app = App::load(Config {
            data_root: root.clone(),
            index_dir: root.join(".index"),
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
        app.tai_khoan = bat.map(|nut| {
            let bien = |k: &str| {
                let v = match k {
                    "QID_CLIENT_ID" => "qlaw",
                    "QID_CLIENT_SECRET" => "chi-de-thu",
                    "QID_REDIRECT_URL" => "https://law.example.com/auth/callback",
                    "QID_ISSUER" => "https://id.example.invalid/auth/v1/",
                    _ => return None,
                };
                Some(v.to_string())
            };
            let c =
                qid_client::Config::from_lookup("qlaw", qid_client::Access::OpenByDefault, bien);
            luat::web::so_ghi::TaiKhoan::moi(c.unwrap(), &root.join("so-ghi"), nut).unwrap()
        });
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.set_nonblocking(true).unwrap();
        let addr = l.local_addr().unwrap();
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            rt.block_on(async move {
                let l = tokio::net::TcpListener::from_std(l).unwrap();
                axum::serve(l, luat::web::router(Arc::new(app)))
                    .await
                    .unwrap();
            });
        });
        format!("http://{addr}")
    };
    let c = reqwest::blocking::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let doc = |u: String| c.get(u).send().unwrap().text().unwrap();
    let trang = "/van-ban/congbao-1";

    let tat = phuc_vu(None);
    let html = doc(format!("{tat}{trang}"));
    for dau in ["qid.js", "dnBtn", "tkM", "soDrawer\" data-tk"] {
        assert!(!html.contains(dau), "{dau}");
    }
    let r = c.get(format!("{tat}/api/so-ghi")).send().unwrap();
    assert_eq!(r.status(), 404);

    // Nút đăng nhập chỉ hiện khi được bật riêng.
    let bat = phuc_vu(Some(false));
    let html = doc(format!("{bat}{trang}"));
    assert!(html.contains("/auth/qid.js") && html.contains("tkM") && !html.contains("dnBtn"));
    let html = doc(format!("{}{trang}", phuc_vu(Some(true))));
    // Hợp đồng header chung: nút tài khoản ngoài cùng, chỉ một chỗ đăng xuất, A+ và sáng tối có cả bản trong Cài đặt.
    let dau = &html[html.find("<header").unwrap()..html.find("</header>").unwrap()];
    let cho = |x: &str| dau.find(x).unwrap_or_else(|| panic!("thiếu {x}"));
    assert!(cho("helpBtn") < cho("data-chu-to") && cho("data-chu-to") < cho("modebtn"));
    assert!(cho("modebtn") < cho("m-nn") && cho("m-nn") < cho("m-cd"));
    assert!(cho("m-cd") < cho("dnBtn") && cho("dnBtn") < cho("tkM"));
    assert_eq!(html.matches("/auth/logout").count(), 1);
    assert_eq!(dau.matches("data-chu-to").count(), 2);
    assert_eq!(dau.matches("role=\"radiogroup\"").count(), 2);

    let api = format!("{bat}/api/so-ghi");
    for r in [
        c.post(&api).json(&serde_json::json!({"muc": []})),
        c.delete(&api),
        c.put(format!("{api}/1"))
            .json(&serde_json::json!({"ban": 1, "note": "", "co": []})),
        c.delete(format!("{api}/1?ban=1")),
    ] {
        let r = r.send().unwrap();
        assert!(r.status().is_client_error(), "{}", r.status());
    }
    let r = c.get(format!("{api}/tai-ve")).send().unwrap();
    assert!(r.status().is_redirection());
    let me = c.get(format!("{bat}/api/me")).send().unwrap();
    assert_eq!(me.headers()["cache-control"], "no-store");
    assert!(me.text().unwrap().contains("\"signed_in\":false"));
}
