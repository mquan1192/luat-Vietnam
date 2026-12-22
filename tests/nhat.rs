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
