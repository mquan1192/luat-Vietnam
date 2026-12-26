//! Văn bản mới trong 3 tháng gần đây ở trang tổng quan: tám nhóm theo nhu cầu người đọc, nhãn
//! "Sửa đổi", "Thay thế", "Hợp nhất", "Ban hành mới" và khối HTML.

use super::html::{esc, fmt_num, qs, ten_gon, LV_NOTE};
use super::{App, CatItem};
use crate::build::vn_date;
use chrono::NaiveDate;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::OnceLock;

/// Số tháng của khung "gần đây".
pub const THANG: u32 = 3;
/// Số văn bản hiện sẵn ở mỗi nhóm; chọn riêng một nhóm thì hiện tới `HIEN_CHON`.
const HIEN: usize = 5;
const HIEN_CHON: usize = 10;
/// Nhóm của văn bản chưa xếp được: chỉ hiện ở "Tất cả".
pub const KHONG_NHOM: &str = "-";

pub struct Nhom {
    /// Khóa trong đường dẫn (`/danh-muc?nhom=...`).
    pub khoa: &'static str,
    pub ten: &'static str,
    /// Các lĩnh vực trong `quan_he::LINH_VUC` gom vào nhóm này.
    linh_vuc: &'static [&'static str],
    /// Từ khóa bù cho trích yếu mà khung 12 lĩnh vực không nhận ra (chữ thường).
    them: &'static [&'static str],
}

pub const NHOM: [Nhom; 8] = [
    Nhom {
        khoa: "lao-dong",
        ten: "Lương, bảo hiểm, việc làm",
        linh_vuc: &["Lao động, việc làm, an sinh xã hội"],
        them: &["trợ giúp xã hội", "thanh niên xung phong", "bảng lương"],
    },
    Nhom {
        khoa: "tai-chinh",
        ten: "Thuế, tài chính, ngân hàng",
        linh_vuc: &["Tài chính, thuế, ngân hàng"],
        them: &[
            "luật thuế",
            "thanh toán không dùng tiền mặt",
            "rửa tiền",
            "kinh doanh vàng",
            "tài sản công",
        ],
    },
    Nhom {
        khoa: "doanh-nghiep",
        ten: "Doanh nghiệp, đầu tư, thương mại",
        linh_vuc: &["Doanh nghiệp, đầu tư, thương mại"],
        them: &[
            "nguồn gốc sản phẩm",
            "tập đoàn",
            "tổng công ty",
            "hàng giả",
            "người tiêu dùng",
        ],
    },
    Nhom {
        khoa: "nha-dat",
        ten: "Nhà đất, xây dựng, giao thông",
        linh_vuc: &["Đất đai, xây dựng, giao thông"],
        them: &[],
    },
    Nhom {
        khoa: "y-te-giao-duc",
        ten: "Y tế, giáo dục, văn hóa, công nghệ",
        linh_vuc: &[
            "Y tế, dược, thực phẩm",
            "Giáo dục, khoa học, thông tin",
            "Văn hóa, thể thao, du lịch, dân tộc, tôn giáo",
        ],
        them: &["mỹ thuật", "xác thực điện tử"],
    },
    Nhom {
        khoa: "moi-truong",
        ten: "Môi trường, nông nghiệp",
        linh_vuc: &["Tài nguyên, môi trường, nông nghiệp"],
        them: &[
            "khí nhà kính",
            "hồ chứa nước",
            "liên hồ chứa",
            "nguồn nước",
            "cấp nước sạch",
            "kiểm dịch thực vật",
        ],
    },
    Nhom {
        khoa: "dan-su-hinh-su",
        ten: "Dân sự, hình sự, an ninh",
        linh_vuc: &["Dân sự, gia đình, tư pháp", "Hình sự, an ninh, quốc phòng"],
        them: &[
            "nuôi con nuôi",
            "xử lý vi phạm hành chính",
            "tham nhũng",
            "bồi thường của nhà nước",
        ],
    },
    Nhom {
        khoa: "bo-may",
        ten: "Bộ máy nhà nước, đối ngoại",
        linh_vuc: &["Bộ máy nhà nước, cán bộ, công chức", "Đối ngoại, hội nhập"],
        them: &[
            "thủ tục hành chính",
            "đơn vị sự nghiệp công lập",
            "trưng mua",
            "hệ thống quy phạm pháp luật",
        ],
    },
];

/// Tên nhóm theo khóa; khóa lạ trả về chuỗi rỗng.
pub fn ten_nhom(khoa: &str) -> &'static str {
    if khoa == KHONG_NHOM {
        return "Chưa xếp nhóm";
    }
    NHOM.iter().find(|n| n.khoa == khoa).map_or("", |n| n.ten)
}

/// "Nghị định số ... ngày ... năm 2020 của Chính phủ quy định ...": cụm cơ quan ở đây chỉ là gốc
/// gác của văn bản được nhắc tới. Để nguyên thì mọi nghị định sửa đổi đều rơi vào "Bộ máy nhà nước".
fn re_goc_gac() -> &'static regex::Regex {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    R.get_or_init(|| {
        regex::Regex::new(
            r"(?:năm \d{4}|hành động) của (?:thủ tướng chính phủ|chính phủ|ủy ban thường vụ quốc hội|quốc hội)",
        )
        .expect("biểu thức cố định")
    })
}

/// Chữ thường, dấu câu thành dấu cách, có dấu cách hai đầu: để so khớp nguyên từ. So chuỗi con thì
/// "giá" (tài chính) khớp cả "giáo dục", "giám sát".
fn nguyen_tu(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push(' ');
    for w in s
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        o.extend(w.chars().flat_map(char::to_lowercase));
        o.push(' ');
    }
    o
}

/// Từ khóa đã chuẩn hóa: theo 12 lĩnh vực (kèm vị trí nhóm), và phần bù của từng nhóm.
struct TuKhoa {
    linh_vuc: Vec<(u8, Vec<String>)>,
    them: Vec<Vec<String>>,
}

fn tu_khoa() -> &'static TuKhoa {
    static T: OnceLock<TuKhoa> = OnceLock::new();
    let chuan = |v: &[&str]| v.iter().map(|k| nguyen_tu(k)).collect::<Vec<_>>();
    T.get_or_init(|| TuKhoa {
        linh_vuc: crate::quan_he::LINH_VUC
            .iter()
            .filter_map(|(ten, kws)| {
                let i = NHOM.iter().position(|n| n.linh_vuc.contains(ten))?;
                Some((i as u8, chuan(kws)))
            })
            .collect(),
        them: NHOM.iter().map(|n| chuan(n.them)).collect(),
    })
}

/// Nhóm theo cơ quan ban hành (phần đuôi số hiệu), chỉ dùng khi trích yếu không gợi ra nhóm nào.
const CO_QUAN: [(&str, u8); 17] = [
    ("BLĐTBXH", 0),
    ("BTC", 1),
    ("NHNN", 1),
    ("KTNN", 1),
    ("BCT", 2),
    ("BKHĐT", 2),
    ("BXD", 3),
    ("BGTVT", 3),
    ("BYT", 4),
    ("BGDĐT", 4),
    ("BKHCN", 4),
    ("BVHTTDL", 4),
    ("BNNMT", 5),
    ("BTP", 6),
    ("BQP", 6),
    ("BNV", 7),
    ("BNG", 7),
];

/// Các nhóm của một văn bản (vị trí trong `NHOM`): hai lĩnh vực khớp nhiều từ khóa nhất của trích
/// yếu, cộng phần bù; không khớp gì thì theo cơ quan ban hành.
pub fn xep_nhom(c: &CatItem) -> Vec<u8> {
    let thuong = c.trich_yeu.to_lowercase();
    // "Đánh giá" không nói về giá cả.
    let t = nguyen_tu(&re_goc_gac().replace_all(&thuong, " ")).replace(" đánh giá ", " đánh ");
    let tk = tu_khoa();
    let mut diem: Vec<(usize, u8)> = tk
        .linh_vuc
        .iter()
        .map(|(i, kws)| (kws.iter().filter(|k| t.contains(k.as_str())).count(), *i))
        .filter(|(n, _)| *n > 0)
        .collect();
    diem.sort_by_key(|x| std::cmp::Reverse(x.0));
    let mut v: Vec<u8> = diem.iter().take(2).map(|x| x.1).collect();
    v.extend(
        (0u8..)
            .zip(&tk.them)
            .filter(|(_, kws)| kws.iter().any(|k| t.contains(k.as_str())))
            .map(|(i, _)| i),
    );
    // Phần web đã bổ sung cho trích yếu nói tới xe cơ giới, tàu bay...
    if let Some(i) = NHOM.iter().position(|n| {
        n.khoa == "nha-dat" && c.linh_vuc.iter().any(|x| n.linh_vuc.contains(&x.as_str()))
    }) {
        v.push(i as u8);
    }
    if v.is_empty() {
        v.extend(
            c.so_ky_hieu
                .rsplit(['-', '/'])
                .next()
                .and_then(|d| CO_QUAN.iter().find(|(k, _)| *k == d))
                .map(|(_, i)| *i),
        );
    }
    v.sort_unstable();
    v.dedup();
    v
}

/// Văn bản thuộc nhóm có khóa `khoa` ("-" = chưa xếp nhóm).
pub fn thuoc_nhom(c: &CatItem, khoa: &str) -> bool {
    if khoa == KHONG_NHOM {
        c.nhom.is_empty()
    } else {
        c.nhom.iter().any(|&i| NHOM[i as usize].khoa == khoa)
    }
}

/// Ngày đầu của khung 3 tháng tính tới `today`.
pub fn tu_ngay(today: NaiveDate) -> NaiveDate {
    today
        .checked_sub_months(chrono::Months::new(THANG))
        .unwrap_or(today)
}

/// Văn bản có làm hết hiệu lực văn bản khác không, đọc từ dữ liệu của từng văn bản. Chỉ đọc cho
/// văn bản mới (vài trăm tệp), nên không phải thêm trường vào danh mục.
pub fn doc_thay_the(root: &Path, id: &str) -> bool {
    super::search::load_doc(root, id).is_ok_and(|d| d.quan_he.iter().any(|q| q.loai == "thay_the"))
}

/// Nhãn loại thay đổi: (lớp CSS, chữ). Dựa vào tên văn bản và quan hệ đã nhận ra; không nhận ra
/// quan hệ thì chỉ nói "Ban hành mới", không khẳng định nội dung hoàn toàn mới.
pub fn nhan(c: &CatItem) -> (&'static str, &'static str) {
    if c.loai == "Văn bản hợp nhất" {
        return ("hn", "Hợp nhất");
    }
    let t = c.trich_yeu.trim().to_lowercase();
    let t = ["luật ", "nghị quyết ", "nghị định ", "về việc ", "về "]
        .iter()
        .fold(t.as_str(), |t, p| t.strip_prefix(p).unwrap_or(t));
    if t.starts_with("sửa đổi") || t.starts_with("bổ sung") || t.starts_with("đính chính")
    {
        ("sd", "Sửa đổi")
    } else if t.starts_with("bãi bỏ") {
        ("sd", "Bãi bỏ")
    } else if t.starts_with("thay thế") || c.thay_the {
        ("tt", "Thay thế")
    } else {
        ("mo", "Ban hành mới")
    }
}

/// Văn bản ban hành trong khung 3 tháng, mới nhất trước (theo thứ tự danh mục).
pub(super) fn trong_khung(app: &App, today: NaiveDate) -> Vec<&CatItem> {
    let tu = tu_ngay(today);
    app.catalog
        .iter()
        .filter(|c| c.ngay_ban_hanh.is_some_and(|d| d >= tu && d <= today))
        .collect()
}

fn dong(s: &mut String, app: &App, c: &CatItem, today: NaiveDate, them: bool) {
    let (k, chu) = nhan(c);
    let _ = write!(
        s,
        r#"<li{cls} data-id="{id}"><a href="{b}/van-ban/{id}"><span class="nmt num"><b>{so}</b><time datetime="{iso}">{ngay}</time><i class="nml nml-{k}">{chu}</i>"#,
        cls = if them { r#" class="them""# } else { "" },
        id = esc(&c.id),
        b = app.base,
        so = esc(&c.so_ky_hieu),
        iso = c.ngay_ban_hanh.map(|d| d.to_string()).unwrap_or_default(),
        ngay = c.ngay_ban_hanh.as_ref().map(vn_date).unwrap_or_default(),
    );
    if let Some(d) = c.ngay_hieu_luc.filter(|d| *d > today) {
        let _ = write!(
            s,
            r#"<i class="nml nml-sap">Có hiệu lực từ {}</i>"#,
            vn_date(&d)
        );
    }
    let _ = write!(
        s,
        r#"</span><span class="nmn" data-ten>{}</span></a></li>"#,
        esc(&ten_gon(c))
    );
}

/// Khối "Văn bản mới 3 tháng gần đây" ở trang tổng quan.
pub fn khoi(app: &App, today: NaiveDate, icon: &str) -> String {
    let b = &app.base;
    let ds = trong_khung(app, today);
    let mut s = format!(
        r#"<section id="vb-moi" class="blk nm"><h2 class="sec">{icon}Văn bản mới 3 tháng gần đây</h2>"#
    );
    if ds.is_empty() {
        let _ = write!(
            s,
            r#"<p class="note">Kho chưa có văn bản nào ban hành từ {} đến nay. <a href="{b}/danh-muc">Xem các văn bản mới nhất trong Danh mục</a>.</p></section>"#,
            vn_date(&tu_ngay(today))
        );
        return s;
    }
    let _ = write!(
        s,
        r#"<p class="note"><b class="num">{}</b> văn bản ban hành từ <span class="num">{}</span> đến nay. Một văn bản có thể thuộc nhiều nhóm. {LV_NOTE}</p>"#,
        fmt_num(ds.len()),
        vn_date(&tu_ngay(today))
    );
    let nhom: Vec<(&str, &str, Vec<&CatItem>)> = NHOM
        .iter()
        .map(|n| (n.khoa, n.ten))
        .chain([(KHONG_NHOM, ten_nhom(KHONG_NHOM))])
        .map(|(k, t)| {
            let v = ds.iter().copied().filter(|c| thuoc_nhom(c, k)).collect();
            (k, t, v)
        })
        .filter(|(_, _, v): &(_, _, Vec<_>)| !v.is_empty())
        .collect();
    // Dòng "Mới từ lần xem trước": app.js điền, so với danh sách lưu trên trình duyệt.
    s.push_str(
        r#"<div class="nmm" hidden><p role="status"></p><button type="button" class="pill">Đánh dấu đã xem</button></div>"#,
    );
    // Nút lọc chỉ chạy khi có JavaScript; không có thì mọi nhóm đã hiện sẵn bên dưới.
    let _ = write!(
        s,
        r#"<div class="chips nmf" role="group" aria-label="Lọc theo nhóm" hidden><button type="button" class="chip" aria-pressed="true" data-n="">Tất cả<small>{}</small></button>"#,
        fmt_num(ds.len())
    );
    for (k, t, v) in nhom.iter().filter(|x| x.0 != KHONG_NHOM) {
        let _ = write!(
            s,
            r#"<button type="button" class="chip" aria-pressed="false" data-n="{k}">{t}<small>{}</small></button>"#,
            fmt_num(v.len())
        );
    }
    s.push_str(r#"</div><div class="nmg">"#);
    for (k, t, v) in &nhom {
        let n = fmt_num(v.len());
        let _ = write!(
            s,
            r#"<article class="nmc" data-n="{k}" data-ids="{}"><h3>{t}<b class="num">{n}</b></h3><ul>"#,
            // Mọi mã trong nhóm, để trình duyệt biết văn bản nào xuất hiện sau lần xem trước.
            esc(&v
                .iter()
                .map(|c| c.id.as_str())
                .collect::<Vec<_>>()
                .join(" "))
        );
        for (i, c) in v.iter().take(HIEN_CHON).enumerate() {
            dong(&mut s, app, c, today, i >= HIEN);
        }
        let _ = write!(
            s,
            r#"</ul><a class="nmx" href="{b}/danh-muc?gan=3t&amp;nhom={}">Xem tất cả {n} văn bản<span class="vh"> nhóm {t}</span></a></article>"#,
            qs(k)
        );
    }
    let _ = write!(
        s,
        r#"</div><p class="all"><a class="btn2" href="{b}/danh-muc?gan=3t">Xem tất cả {} văn bản mới</a></p></section>"#,
        fmt_num(ds.len())
    );
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vb(trich_yeu: &str) -> CatItem {
        let mut c: CatItem = serde_json::from_value(serde_json::json!({
            "id": "x", "so_ky_hieu": "1/2026/NĐ-CP", "loai": "Nghị định", "co_quan": "Chính phủ",
            "ngay_ban_hanh": "2026-12-01", "ngay_hieu_luc": null, "trich_yeu": trich_yeu, "so_dieu": 1,
            "linh_vuc": crate::quan_he::linh_vuc(trich_yeu)
        }))
        .unwrap();
        c.nhom = xep_nhom(&c);
        c
    }
    fn khoa(t: &str) -> Vec<&'static str> {
        vb(t).nhom.iter().map(|&i| NHOM[i as usize].khoa).collect()
    }

    #[test]
    fn tam_nhom_phu_het_linh_vuc() {
        for (lv, _) in crate::quan_he::LINH_VUC {
            let n = NHOM.iter().filter(|n| n.linh_vuc.contains(lv)).count();
            assert_eq!(n, 1, "{lv} phải nằm trong đúng một nhóm");
        }
    }

    #[test]
    fn cum_cua_chinh_phu_khong_keo_vao_bo_may() {
        let goc = "Sửa đổi, bổ sung một số điều của Nghị định số 52/2024/NĐ-CP ngày 15 tháng 5 năm 2024 của Chính phủ quy định về ";
        assert_eq!(
            khoa(&format!("{goc}thanh toán không dùng tiền mặt")),
            ["tai-chinh"]
        );
        assert_eq!(khoa(&format!("{goc}hoạt động mỹ thuật")), ["y-te-giao-duc"]);
        // Nội dung thật sự về bộ máy thì vẫn ở nhóm bộ máy.
        assert!(khoa(&format!(
            "{goc}chức năng, nhiệm vụ và cơ cấu tổ chức của Bộ Tư pháp"
        ))
        .contains(&"bo-may"));
        assert_eq!(khoa("Luật Nuôi con nuôi"), ["dan-su-hinh-su"]);
        // "giá" không khớp "giáo dục", "đánh giá".
        assert_eq!(
            khoa("Chính sách phát triển giáo dục mầm non"),
            ["y-te-giao-duc"]
        );
        assert_eq!(
            khoa("Quy định về đánh giá học viên theo học Chương trình giáo dục"),
            ["y-te-giao-duc"]
        );
        // Không có từ khóa: theo bộ ban hành, còn văn bản của Chính phủ thì để trống.
        let mut c = vb("Một tên không có từ khóa nào");
        assert!(c.nhom.is_empty());
        c.so_ky_hieu = "71/2026/TT-BNNMT".into();
        assert_eq!(xep_nhom(&c), [5]);
    }

    #[test]
    fn nhan_loai_thay_doi() {
        assert_eq!(
            nhan(&vb("Luật sửa đổi, bổ sung một số điều của Luật Điện lực")).1,
            "Sửa đổi"
        );
        assert_eq!(nhan(&vb("Bãi bỏ một số văn bản")).1, "Bãi bỏ");
        // Nhắc tới một văn bản sửa đổi khác ở giữa câu thì không phải văn bản sửa đổi.
        let mut c = vb("Chương trình thực hiện Nghị quyết số 1 sửa đổi, bổ sung Nghị quyết số 2");
        assert_eq!(nhan(&c).1, "Ban hành mới");
        c.thay_the = true;
        assert_eq!(nhan(&c).1, "Thay thế");
        c.loai = "Văn bản hợp nhất".into();
        assert_eq!(nhan(&c).1, "Hợp nhất");
    }
}
