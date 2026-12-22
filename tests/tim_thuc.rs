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

/// Kho thật, nạp một lần cho mọi ca (hai ca chạy song song không dựng chung một chỉ mục được).
fn kho_that() -> Option<&'static App> {
    static KHO: std::sync::OnceLock<Option<App>> = std::sync::OnceLock::new();
    KHO.get_or_init(|| {
        let root = std::env::var("LUAT_DATA_THAT").ok()?;
        Some(
            App::load(Config {
                data_root: std::path::PathBuf::from(root),
                index_dir: std::env::temp_dir().join("luat-tim-thuc-index"),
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
            .unwrap(),
        )
    })
    .as_ref()
}

#[test]
#[ignore]
fn truy_van_doi_thuong() {
    let Some(app) = kho_that() else {
        eprintln!("Chưa đặt LUAT_DATA_THAT, bỏ qua.");
        return;
    };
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

/// Bộ câu hỏi mẫu (tests/tim-mau.tsv): văn bản đúng phải nằm trong 3 và 10 nhóm kết quả đầu.
/// Ngưỡng đặt thấp hơn số đo lúc viết vài câu, vì kho thay đổi theo từng đợt thu thập.
#[test]
#[ignore]
fn bo_cau_hoi_mau() {
    let Some(app) = kho_that() else {
        eprintln!("Chưa đặt LUAT_DATA_THAT, bỏ qua.");
        return;
    };
    // (bộ, tối thiểu trong top 3, tối thiểu trong top 10)
    const NGUONG: &[(&str, usize, usize)] = &[("A", 23, 24), ("B", 21, 27)];
    let mau = include_str!("tim-mau.tsv");
    let mut bang = String::new();
    let mut loi = Vec::new();
    for (bo, min3, min10) in NGUONG {
        let (mut n, mut top1, mut top3, mut top10) = (0, 0, 0, 0);
        for l in mau.lines().filter(|l| !l.starts_with('#')) {
            let c: Vec<&str> = l.split('\t').collect();
            if c.len() != 3 || c[0] != *bo {
                continue;
            }
            n += 1;
            let dung: Vec<&str> = c[2].split('|').collect();
            let r = app
                .search
                .search_ex(c[1], Filt::default(), 0, 10, false, Xem::VanBan)
                .unwrap();
            let hang = r.nhom.iter().position(|g| {
                std::iter::once(&g.dau)
                    .chain(g.ban_khac.iter())
                    .any(|v| dung.contains(&app.catalog[app.by_id[&v.id]].so_ky_hieu.as_str()))
            });
            top1 += usize::from(hang == Some(0));
            top3 += usize::from(hang.is_some_and(|h| h < 3));
            top10 += usize::from(hang.is_some());
            bang.push_str(&format!(
                "{bo} {:>2} | {}\n",
                hang.map_or("-".to_string(), |h| (h + 1).to_string()),
                c[1]
            ));
        }
        bang.push_str(&format!(
            "Bộ {bo}: top 1 {top1}/{n}, top 3 {top3}/{n}, top 10 {top10}/{n}\n"
        ));
        if top3 < *min3 || top10 < *min10 {
            loi.push(format!(
                "Bộ {bo}: top 3 {top3} (cần {min3}), top 10 {top10} (cần {min10})"
            ));
        }
    }
    eprintln!("{bang}");
    assert!(loi.is_empty(), "{}\n{bang}", loi.join("\n"));
}
