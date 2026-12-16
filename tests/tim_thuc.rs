//! Ca thử tìm kiếm trên kho thật: truy vấn đời thường phải đưa văn bản đúng chủ đề lên đầu.
//! Cần dữ liệu đầy đủ (git + gói goi/), nên bỏ qua mặc định. Chạy:
//!   LUAT_DATA_THAT=/đường/dẫn/repo cargo test --release --test tim_thuc -- --ignored

use luat::web::search::{Filt, Xem};
use luat::web::{App, Config};

/// (truy vấn, chuỗi phải có trong trích yếu của ít nhất một văn bản top 5, chuỗi không được có ở top 5)
const CA: &[(&str, &str, &str)] = &[
    ("đăng kiểm bán tải", "kiểm định xe cơ giới", "tàu biển"),
    ("dang kiem ban tai", "kiểm định xe cơ giới", "tàu biển"),
    ("bằng lái xe", "giấy phép lái xe", ""),
    ("thuế tncn", "thu nhập cá nhân", ""),
    ("làm sổ đỏ", "giấy chứng nhận", ""),
    ("cccd", "căn cước", ""),
    ("mở công ty", "đăng ký doanh nghiệp", ""),
    ("ly hôn", "hôn nhân", ""),
    ("phạt vượt đèn đỏ", "xử phạt", ""),
    ("bhxh 1 lần", "bảo hiểm xã hội", ""),
    ("hóa đơn điện tử", "hóa đơn", ""),
    ("lương tối thiểu", "lương tối thiểu", ""),
];

#[test]
#[ignore]
fn truy_van_doi_thuong() {
    let Ok(root) = std::env::var("LUAT_DATA_THAT") else {
        eprintln!("Chưa đặt LUAT_DATA_THAT, bỏ qua.");
        return;
    };
    let root = std::path::PathBuf::from(root);
    let app = App::load(Config {
        data_root: root.clone(),
        index_dir: std::env::temp_dir().join("luat-tim-thuc-index"),
        base: String::new(),
        goc_base: None,
        site_url: None,
    })
    .unwrap();
    let mut loi = Vec::new();
    for (q, can, cam) in CA {
        let r = app
            .search
            .search_ex(q, Filt::default(), 0, 5, false, Xem::VanBan)
            .unwrap();
        let ty: Vec<String> = r
            .nhom
            .iter()
            .map(|n| app.catalog[app.by_id[&n.dau.id]].trich_yeu.to_lowercase())
            .collect();
        if !ty.iter().any(|t| t.contains(can)) {
            loi.push(format!("{q}: không có “{can}” ở top 5: {ty:?}"));
        }
        if !cam.is_empty() && ty.iter().any(|t| t.contains(cam)) {
            loi.push(format!("{q}: lẫn “{cam}” ở top 5: {ty:?}"));
        }
    }
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}
