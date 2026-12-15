//! Kiểm thử web: dựng chỉ mục từ một văn bản mẫu, tìm có dấu / không dấu, dựng trang.

use luat::web::{html, App, Config};
use std::fs;

/// Mỗi test dùng một thư mục riêng (`ten`) vì các test chạy song song trong cùng tiến trình.
fn fixture(ten: &str) -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!("luat-web-test-{ten}-{}", std::process::id()));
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
    })
    .unwrap();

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

    // Mỗi kết quả tìm mang theo dòng nguồn.
    let r = app
        .search
        .search("thời hạn sử dụng đất", None, None, 0, 10)
        .unwrap();
    assert!(html::home(&app).contains(r#"<svg class="logo" viewBox="0 0 128 128""#));
    // Trang chủ: sáu mục tổng quan dựng từ danh mục.
    let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 13).unwrap();
    let page = html::home_at(&app, today);
    for must in [
        "Sắp có hiệu lực",
        "Bắt đầu từ đâu",
        "Thang văn bản pháp luật",
        r#"data-y="2024" data-n="1""#,
        "Danh sách văn bản",
        "Nguồn của kho",
        r#"href="/luat/danh-muc?loai=Lu%E1%BA%ADt""#,
    ] {
        assert!(page.contains(must), "trang chủ thiếu: {must}");
    }
    assert!(page.contains("không có văn bản nào đang chờ ngày có hiệu lực"));

    // Danh mục: tìm không dấu theo tên, đếm rõ số văn bản, bảng và bộ lọc gỡ được.
    let dm = |q: &str, kieu: &str| {
        html::danh_muc(
            &app,
            &html::ListParams {
                loai: "",
                nam: "",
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

    let page = html::results(&app, "thời hạn sử dụng đất", "", "", "", 0, &r, 10);
    assert!(page.contains("<b>Nguồn</b> congbao.chinhphu.vn"));
    assert!(page.contains(r#"Điều<b class="num">2</b>"#));

    // Gom theo văn bản (mặc định): mỗi văn bản một nhóm, mở sẵn ba nhóm đầu.
    assert!(page.contains(r#"<details class="grp" open>"#));
    assert!(page.contains("1 điều khớp trong trang này"));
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
    let page = html::results(&app, "đất", "Luật", "2024", "dieu", 0, &r, 10);
    assert!(page.contains(r#"<ol class="res">"#) && !page.contains(r#"class="grp""#));
    assert!(page.contains(r#"href="/luat/tim?q=%C4%91%E1%BA%A5t&amp;nam=2024&amp;xem=dieu" style="--w:100%" aria-current="true""#));
    assert!(page.contains(r#"href="/luat/tim?q=%C4%91%E1%BA%A5t&amp;loai=Lu%E1%BA%ADt&amp;xem=dieu" style="--w:100%" aria-current="true""#));
    assert!(page.contains("Bỏ mọi bộ lọc"));
    assert!(!page.contains(r#"<select"#));

    // Mở lại: dùng chỉ mục cũ (không dựng lại) vẫn tìm được.
    drop(app);
    let app = App::load(Config {
        data_root: root.clone(),
        index_dir: root.join(".index"),
        base: String::new(),
        goc_base: None,
        site_url: None,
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
    reqwest::blocking::Client::builder()
        .no_proxy()
        .build()
        .unwrap()
        .get(format!("http://{addr}{path}"))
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

#[test]
fn so_do_van_ban() {
    let root = fixture("sodo");
    let app = App::load(Config {
        data_root: root.clone(),
        index_dir: root.join(".index"),
        base: "/luat".into(),
        goc_base: None,
        site_url: None,
    })
    .unwrap();
    let mut d = luat::web::search::load_doc(&root, "congbao-1").unwrap();
    let nodes = |n: usize| -> Vec<luat::structure::Node> {
        let mut v = vec![];
        for i in 1..=n {
            v.push(
                serde_json::json!({"kind": "chuong", "so": format!("{i}"), "tieu_de": "QUY ĐỊNH"}),
            );
            v.push(serde_json::json!({"kind": "dieu", "so": format!("{i}"), "tieu_de": "Điều mẫu", "noi_dung": ["Nội dung."]}));
        }
        v.into_iter()
            .map(|x| serde_json::from_value(x).unwrap())
            .collect()
    };
    // Hai chương: không vẽ sơ đồ.
    d.cau_truc = nodes(2);
    assert!(!html::van_ban(&app, &d).contains(r#"class="sodo""#));
    // Ba chương: sơ đồ SVG dựng sẵn, mỗi chương là một liên kết tới đúng chỗ.
    d.cau_truc = nodes(3);
    let page = html::van_ban(&app, &d);
    assert!(page.contains(r#"<details class="sodo"><summary>Sơ đồ văn bản</summary>"#));
    assert!(!page.contains(r#"<details class="sodo" open"#));
    assert_eq!(page.matches(r##"<a class="sn" href="#m"##).count(), 3);
    assert!(page.contains("<title>Chương 2. QUY ĐỊNH, 1 điều</title>"));
    // Trên 24 chương: lưới thẻ thay cho vòng tròn.
    d.cau_truc = nodes(25);
    let page = html::van_ban(&app, &d);
    assert!(page.contains(r#"class="cchips""#) && !page.contains("<svg class=\"sodo-svg\""));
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
    assert!(xml.contains("<loc>https://example.org/luat/van-ban/congbao-1</loc>"));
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
