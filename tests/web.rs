//! Kiểm thử web: dựng chỉ mục từ một văn bản mẫu, tìm có dấu / không dấu, dựng trang.

use luat::web::{html, App, Config};
use std::fs;

fn fixture() -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!("luat-web-test-{}", std::process::id()));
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
    let root = fixture();
    let app = App::load(Config {
        data_root: root.clone(),
        index_dir: root.join(".index"),
        base: "/luat".into(),
        goc_base: Some("https://goc.example.com".into()),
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
    assert!(html::home(&app).contains(r#"<img class="logo" src="/luat/static/logo.svg?v="#));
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

    let page = html::results(&app, "thời hạn sử dụng đất", "", "", 0, &r, 10);
    assert!(page.contains("<b>Nguồn</b> congbao.chinhphu.vn"));
    assert!(page.contains(r#"Điều<b class="num">2</b>"#));

    // Mở lại: dùng chỉ mục cũ (không dựng lại) vẫn tìm được.
    drop(app);
    let app = App::load(Config {
        data_root: root.clone(),
        index_dir: root.join(".index"),
        base: String::new(),
        goc_base: None,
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
