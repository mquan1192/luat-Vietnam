//! Dữ liệu luật Nhật có trong repo phải đọc được và bản dịch phải khớp cấu trúc nguyên văn.
//! Nguyên văn đổi sau khi dịch không làm hỏng test: trang tự báo bản dịch đã cũ.

use std::path::Path;

#[test]
fn du_lieu_trong_repo() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dm = luat::nhat::doc_danh_muc(root).unwrap();
    for m in &dm.luat {
        let l = luat::nhat::doc_luat(root, &m.khoa).unwrap();
        assert_eq!((l.nuoc.as_str(), &l.ma), ("JP", &m.ma), "{}", m.khoa);
        assert!(l.dieu().count() > 0, "{}: không có điều nào", m.khoa);
        assert!(l.nguon.starts_with("https://laws.e-gov.go.jp/law/"));
    }
    let k = luat::nhat::soat(root).unwrap();
    assert!(k.loi.is_empty(), "{:#?}", k.loi);
}

mod trang {
    use luat::web::{html, nhat, App, Config};
    use std::fs;
    use std::path::Path;

    /// Kho tạm: một văn bản Việt Nam và một luật Nhật có hai điều, chỉ điều 37 có bản dịch.
    fn app(ten: &str, dau: &str) -> App {
        let root = std::env::temp_dir().join(format!("luat-nhat-{ten}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let jp = root.join("data/nuoc-ngoai/jp");
        fs::create_dir_all(jp.join("luat")).unwrap();
        fs::create_dir_all(jp.join("dich")).unwrap();
        fs::create_dir_all(root.join("data/van-ban")).unwrap();
        let ghi = |p: &Path, s: &str| fs::write(p, s).unwrap();
        ghi(&root.join("data/catalog.json"), r#"{"van_ban":[]}"#);
        ghi(
            &jp.join("danh-muc.json"),
            r#"{"chu_de":[{"khoa":"lao-dong","ten":"Lao động","mo_ta":"m"}],
            "luat":[{"khoa":"mau","ma":"X1","ten_vi":"Luật Mẫu","chu_de":"lao-dong","mo_ta":"m"}],
            "tinh_huong":[{"hoi":"Thiếu tiền tăng ca","chu_de":"lao-dong","dieu":["mau#37","mau#38"]}]}"#,
        );
        ghi(
            &jp.join("luat/mau.json"),
            r#"{"nuoc":"JP","ma":"X1","ten":"見本法","so_hieu":"昭和","ngay_ban_hanh":"1947-04-07","phien_ban":"X1_1",
            "ngay_hieu_luc":"2026-07-17","nguon":"https://laws.e-gov.go.jp/law/X1_1","ngay_lay":"2026-12-22","sha256":"ab","nut":[
            {"loai":"muc","cap":1,"ten":"第一章"},
            {"loai":"dieu","khoa":"37","so":"第三十七条","ten":"割増賃金","dong":[{"khoa":"1","chu":"割増賃金<b>"},{"khoa":"1.1","nhan":"一","chu":"深夜"}]},
            {"loai":"dieu","khoa":"38","so":"第三十八条","ten":"時間計算","dong":[{"khoa":"1","chu":"時間"}]}]}"#,
        );
        ghi(
            &jp.join("dich/mau.txt"),
            &format!("~ 第一章 = Chương I. Thử\n@ 37 {dau}\n# Tiền lương tăng thêm\n1: Trả thêm khi làm thêm giờ\n1.1: Ban đêm\n"),
        );
        App::load(Config {
            data_root: root.clone(),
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

    #[test]
    fn dich_canh_nguyen_van() {
        let app = app("dich", "");
        let k = app.nhat.as_ref().unwrap();
        let h = nhat::trang_luat(&app, &k.muc[0], false);
        assert!(h.contains("Chương I. Thử") && h.contains("Trả thêm khi làm thêm giờ"));
        assert!(
            h.contains("割増賃金&lt;b&gt;"),
            "nguyên văn phải được thoát ký tự"
        );
        assert!(h.contains("bản dịch tham khảo"));
        // Điều chưa dịch chỉ hiện khi xem cả luật, và ghi rõ là chưa dịch.
        assert!(!h.contains("第三十八条"));
        let h = nhat::trang_luat(&app, &k.muc[0], true);
        assert!(h.contains("第三十八条") && h.contains("chưa có bản dịch"));
        // Tình huống trỏ tới điều chưa dịch thì mở cả luật.
        let c = nhat::trang_chinh(&app, k);
        assert!(c.contains(r#"href="/luat/luat-nhat/mau#d-37""#));
        assert!(c.contains(r#"href="/luat/luat-nhat/mau?xem=het#d-38""#));
    }

    #[test]
    fn dich_cu_co_canh_bao() {
        let app = app("cu", "000000000000");
        let k = app.nhat.as_ref().unwrap();
        assert!(nhat::trang_luat(&app, &k.muc[0], false).contains("đã được sửa sau khi dịch"));
    }

    #[test]
    fn tim_viet_nhat_va_tach_kho() {
        let app = app("tim", "");
        let k = app.nhat.as_ref().unwrap();
        for q in ["làm thêm giờ", "lam them gio", "tăng ca", "tang ca", "深夜"] {
            assert_eq!(k.tim(q).len(), 1, "{q}");
        }
        assert_eq!(k.tim("時間").len(), 1);
        assert!(k.tim("đất đai").is_empty() && k.tim("  ").is_empty());
        // Luật Nhật không lọt vào kho luật Việt Nam.
        assert!(app.catalog.is_empty());
        assert_eq!(
            app.search
                .search("làm thêm giờ", None, None, 0, 10)
                .unwrap()
                .total,
            0
        );
        assert!(html::home(&app).contains("/luat/quoc-te"));
        let qt = luat::web::quoc_te::trang(&app, Default::default(), 0);
        assert!(qt.contains("/luat/luat-nhat"));
    }
}
