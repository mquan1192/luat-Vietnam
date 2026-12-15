//! Trường suy ra từ nội dung kho: lĩnh vực, quan hệ giữa các văn bản, tình trạng hiệu lực.
//!
//! Tất cả đều là phân loại tự động (theo trích yếu và điều "Hiệu lực thi hành"), không phải dữ liệu
//! chính thức của cơ quan ban hành; trang KB và web phải ghi rõ điều đó.
//! Kết quả chỉ phụ thuộc dữ liệu trong kho (không dùng ngày chạy) để CI dựng lại ra y hệt.

use crate::build::VanBan;
use crate::structure::Kind;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Một quan hệ có hướng giữa hai văn bản.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct QuanHe {
    /// sua_doi | huong_dan | thay_the (làm văn bản kia hết hiệu lực) | bai_bo_mot_phan
    pub loai: String,
    /// Số hiệu văn bản bên kia (rỗng nếu chỉ nhận ra theo tên).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub so_ky_hieu: String,
    /// Mã văn bản bên kia trong kho (None nếu kho chưa có).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

/// Khung lĩnh vực: 12 nhóm gom từ các chủ đề của Bộ pháp điển. Từ khóa so trên trích yếu (chữ thường).
pub const LINH_VUC: &[(&str, &[&str])] = &[
    (
        "Bộ máy nhà nước, cán bộ, công chức",
        &[
            "quốc hội",
            "chính phủ",
            "chính quyền địa phương",
            "hội đồng nhân dân",
            "cán bộ",
            "công chức",
            "viên chức",
            "thi đua",
            "khen thưởng",
            "tổ chức bộ máy",
            "đơn vị hành chính",
            "biên chế",
            "bầu cử",
            "trưng cầu",
            "chức năng, nhiệm vụ",
            "văn bản quy phạm pháp luật",
        ],
    ),
    (
        "Dân sự, gia đình, tư pháp",
        &[
            "dân sự",
            "hôn nhân",
            "gia đình",
            "hộ tịch",
            "quốc tịch",
            "công chứng",
            "chứng thực",
            "luật sư",
            "thi hành án",
            "tố tụng",
            "tòa án",
            "viện kiểm sát",
            "trợ giúp pháp lý",
            "giám định tư pháp",
            "thừa phát lại",
            "đấu giá",
            "trọng tài",
            "lý lịch tư pháp",
            "hòa giải",
        ],
    ),
    (
        "Hình sự, an ninh, quốc phòng",
        &[
            "hình sự",
            "an ninh",
            "quốc phòng",
            "công an",
            "quân đội",
            "quân sự",
            "nghĩa vụ quân sự",
            "biên giới",
            "cảnh sát",
            "phòng cháy",
            "ma túy",
            "trật tự",
            "vũ khí",
            "cơ yếu",
            "bí mật nhà nước",
            "tạm giữ",
            "tạm giam",
            "đặc xá",
            "xuất cảnh",
            "nhập cảnh",
            "cư trú",
            "căn cước",
        ],
    ),
    (
        "Doanh nghiệp, đầu tư, thương mại",
        &[
            "doanh nghiệp",
            "đầu tư",
            "thương mại",
            "cạnh tranh",
            "hợp tác xã",
            "kinh doanh",
            "xúc tiến",
            "quản lý thị trường",
            "phá sản",
            "đấu thầu",
            "xuất khẩu",
            "nhập khẩu",
            "hàng hóa",
            "thương nhân",
            "bảo vệ quyền lợi người tiêu dùng",
            "điện lực",
            "năng lượng",
            "công nghiệp",
            "hóa chất",
        ],
    ),
    (
        "Tài chính, thuế, ngân hàng",
        &[
            "thuế",
            "phí",
            "lệ phí",
            "ngân sách",
            "tài chính",
            "ngân hàng",
            "tiền tệ",
            "tín dụng",
            "kế toán",
            "kiểm toán",
            "chứng khoán",
            "kinh doanh bảo hiểm",
            "hải quan",
            "giá",
            "tài sản công",
            "nợ công",
            "kho bạc",
            "dự trữ quốc gia",
            "ngoại hối",
        ],
    ),
    (
        "Lao động, việc làm, an sinh xã hội",
        &[
            "lao động",
            "việc làm",
            "tiền lương",
            "bảo hiểm xã hội",
            "bảo hiểm y tế",
            "bảo hiểm thất nghiệp",
            "người có công",
            "trợ cấp",
            "bảo trợ xã hội",
            "an toàn, vệ sinh lao động",
            "công đoàn",
            "giáo dục nghề nghiệp",
            "người khuyết tật",
            "người cao tuổi",
            "trẻ em",
            "bình đẳng giới",
        ],
    ),
    (
        "Đất đai, xây dựng, giao thông",
        &[
            "đất đai",
            "sử dụng đất",
            "xây dựng",
            "nhà ở",
            "đô thị",
            "quy hoạch",
            "kiến trúc",
            "bất động sản",
            "giao thông",
            "đường bộ",
            "đường sắt",
            "hàng không",
            "hàng hải",
            "đường thủy",
            "vận tải",
            "phương tiện",
            "cảng",
        ],
    ),
    (
        "Tài nguyên, môi trường, nông nghiệp",
        &[
            "môi trường",
            "tài nguyên",
            "khoáng sản",
            "tài nguyên nước",
            "biển",
            "khí tượng",
            "biến đổi khí hậu",
            "nông nghiệp",
            "nông thôn",
            "thủy sản",
            "lâm nghiệp",
            "rừng",
            "trồng trọt",
            "chăn nuôi",
            "thú y",
            "bảo vệ thực vật",
            "thủy lợi",
            "đê điều",
            "phòng, chống thiên tai",
            "đa dạng sinh học",
        ],
    ),
    (
        "Giáo dục, khoa học, thông tin",
        &[
            "giáo dục",
            "đào tạo",
            "giáo viên",
            "học sinh",
            "sinh viên",
            "đại học",
            "khoa học",
            "công nghệ",
            "sở hữu trí tuệ",
            "chuyển giao công nghệ",
            "tiêu chuẩn",
            "đo lường",
            "chất lượng sản phẩm",
            "thông tin",
            "truyền thông",
            "báo chí",
            "xuất bản",
            "viễn thông",
            "bưu chính",
            "internet",
            "an toàn thông tin",
            "an ninh mạng",
            "giao dịch điện tử",
            "chuyển đổi số",
            "dữ liệu",
            "tần số",
        ],
    ),
    (
        "Y tế, dược, thực phẩm",
        &[
            "y tế",
            "khám bệnh",
            "chữa bệnh",
            "dược",
            "thuốc",
            "trang thiết bị y tế",
            "an toàn thực phẩm",
            "phòng, chống bệnh",
            "truyền nhiễm",
            "dân số",
            "hiến, lấy, ghép",
            "mỹ phẩm",
            "vắc xin",
            "dinh dưỡng",
        ],
    ),
    (
        "Văn hóa, thể thao, du lịch, dân tộc, tôn giáo",
        &[
            "văn hóa",
            "di sản",
            "thể dục",
            "thể thao",
            "du lịch",
            "điện ảnh",
            "nghệ thuật",
            "quảng cáo",
            "thư viện",
            "dân tộc",
            "tôn giáo",
            "tín ngưỡng",
            "lễ hội",
            "gia đình văn hóa",
        ],
    ),
    (
        "Đối ngoại, hội nhập",
        &[
            "điều ước quốc tế",
            "thỏa thuận quốc tế",
            "đối ngoại",
            "ngoại giao",
            "lãnh sự",
            "hội nhập",
            "người việt nam ở nước ngoài",
            "cơ quan đại diện",
            "viện trợ",
            "oda",
            "vốn vay ưu đãi",
            "hiệp định",
        ],
    ),
];

/// Gán tối đa 2 lĩnh vực theo số từ khóa khớp; không khớp gì thì để trống (web xếp "Chưa phân loại").
pub fn linh_vuc(trich_yeu: &str) -> Vec<String> {
    let t = trich_yeu.to_lowercase();
    let mut diem: Vec<(usize, usize)> = LINH_VUC
        .iter()
        .enumerate()
        .map(|(i, (_, kws))| (kws.iter().filter(|k| t.contains(*k)).count(), i))
        .filter(|(n, _)| *n > 0)
        .collect();
    // Nhiều từ khóa trước; hòa thì theo thứ tự khung.
    diem.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    diem.iter()
        .take(2)
        .map(|(_, i)| LINH_VUC[*i].0.to_string())
        .collect()
}

fn re_so() -> &'static regex::Regex {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    R.get_or_init(|| {
        regex::Regex::new(r"\b\d{1,4}/(?:(?:19|20)\d{2}/)?[A-ZĐ][A-ZĐ0-9]*(?:[-/][A-ZĐ0-9]+)*")
            .unwrap()
    })
}

fn re_mot_phan() -> &'static regex::Regex {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    R.get_or_init(|| {
        regex::Regex::new(r"(?i)\b(?:điều|khoản|điểm|chương|mục|phụ lục)\s+[\dIVXLa-zđ]").unwrap()
    })
}

/// Một bản của văn bản mang tên: (ngày ban hành, mã, số hiệu).
type Ban = (Option<NaiveDate>, String, String);

/// Tên Luật, Bộ luật, Pháp lệnh trong kho (chữ thường) → các văn bản mang tên đó.
struct TenLuat {
    ten: Vec<(String, Vec<Ban>)>,
}

impl TenLuat {
    fn new(docs: &[&VanBan]) -> Self {
        let mut m: HashMap<String, Vec<Ban>> = HashMap::new();
        for d in docs {
            let t = d.trich_yeu.trim().trim_end_matches('.').to_lowercase();
            let la_ten = ["luật ", "bộ luật ", "pháp lệnh "]
                .iter()
                .any(|p| t.starts_with(p));
            // Luật sửa đổi có tên dài, hiếm khi được nhắc lại đúng nguyên văn: bỏ qua.
            if !la_ten || t.contains("sửa đổi") || t.chars().count() > 80 {
                continue;
            }
            m.entry(t)
                .or_default()
                .push((d.ngay_ban_hanh, d.id.clone(), d.so_ky_hieu.clone()));
        }
        let mut ten: Vec<_> = m.into_iter().collect();
        // Tên dài trước để "Luật Đầu tư công" không bị nhận thành "Luật Đầu tư".
        ten.sort_by(|a, b| {
            b.0.chars()
                .count()
                .cmp(&a.0.chars().count())
                .then(a.0.cmp(&b.0))
        });
        for (_, v) in ten.iter_mut() {
            v.sort();
        }
        TenLuat { ten }
    }

    /// Văn bản được nhắc tên trong `s`, lấy bản ban hành gần nhất không sau `ngay`.
    fn tim(&self, s: &str, ngay: Option<NaiveDate>, bo_qua: &str) -> Vec<(String, String)> {
        let t = s.to_lowercase();
        let mut da: Vec<(usize, usize)> = Vec::new();
        let mut out = Vec::new();
        for (ten, ban) in &self.ten {
            let mut from = 0;
            while let Some(p) = t[from..].find(ten.as_str()) {
                let start = from + p;
                let end = start + ten.len();
                from = end;
                if da.iter().any(|(a, b)| start < *b && end > *a) {
                    continue;
                }
                if t[end..].chars().next().is_some_and(|c| c.is_alphanumeric()) {
                    continue;
                }
                da.push((start, end));
                let chon = ban
                    .iter()
                    .rev()
                    .find(|(n, id, _)| {
                        id != bo_qua && (ngay.is_none() || n.is_none() || *n <= ngay)
                    })
                    .or_else(|| ban.iter().find(|(_, id, _)| id != bo_qua));
                if let Some((_, id, so)) = chon {
                    out.push((id.clone(), so.clone()));
                }
            }
        }
        out
    }
}

/// Điền linh_vuc, quan_he, bi_tac_dong, tinh_trang cho `docs`.
/// `ngoai`: văn bản ở tập khác (vd. phần trong git khi dựng gói) để nhận ra đích của quan hệ;
/// quan hệ ngược (bi_tac_dong) chỉ tính trong `docs` để kết quả không phụ thuộc tập kia.
pub fn dien(docs: &mut [VanBan], ngoai: &[VanBan], moc: Option<NaiveDate>) {
    let mut so_map: HashMap<String, String> = HashMap::new();
    for d in ngoai.iter().chain(docs.iter()) {
        if !d.so_ky_hieu.is_empty() {
            so_map
                .entry(crate::thieu::norm(&d.so_ky_hieu))
                .or_insert_with(|| d.id.clone());
        }
    }
    let ten = {
        let all: Vec<&VanBan> = ngoai.iter().chain(docs.iter()).collect();
        TenLuat::new(&all)
    };
    let tra_so = |so: &str| so_map.get(&crate::thieu::norm(so)).cloned();

    for d in docs.iter_mut() {
        d.linh_vuc = linh_vuc(&d.trich_yeu);
        let mut qh: Vec<QuanHe> = Vec::new();
        let rieng = crate::thieu::norm(&d.so_ky_hieu);
        let them = |loai: &str, so: String, id: Option<String>, qh: &mut Vec<QuanHe>| {
            if (!so.is_empty() && crate::thieu::norm(&so) == rieng)
                || id.as_deref() == Some(d.id.as_str())
            {
                return;
            }
            let q = QuanHe {
                loai: loai.into(),
                so_ky_hieu: so,
                id,
            };
            if !qh.contains(&q) {
                qh.push(q);
            }
        };
        // Văn bản hợp nhất nhắc lại điều hiệu lực của các văn bản gốc: không suy quan hệ từ nó.
        if d.loai != "Văn bản hợp nhất" {
            let ty = d.trich_yeu.to_lowercase();
            let loai_ty = if ty.contains("sửa đổi") || ty.contains("bổ sung một số") {
                Some("sua_doi")
            } else if ty.contains("hướng dẫn") || ty.contains("quy định chi tiết") {
                Some("huong_dan")
            } else {
                None
            };
            if let Some(l) = loai_ty {
                for m in re_so().find_iter(&d.trich_yeu) {
                    let so = m.as_str().to_string();
                    let id = tra_so(&so);
                    them(l, so, id, &mut qh);
                }
                for (id, so) in ten.tim(&d.trich_yeu, d.ngay_ban_hanh, &d.id) {
                    them(l, so, Some(id), &mut qh);
                }
            }
            // Điều "Hiệu lực thi hành": câu có "hết hiệu lực" / "bãi bỏ".
            for n in d
                .cau_truc
                .iter()
                .filter(|n| n.kind == Kind::Dieu && n.tieu_de.to_lowercase().contains("hiệu lực"))
            {
                for line in &n.noi_dung {
                    let l = line.to_lowercase();
                    let het = l.contains("hết hiệu lực");
                    let bai = l.contains("bãi bỏ");
                    if !het && !bai {
                        continue;
                    }
                    for m in re_so().find_iter(line) {
                        // Vế câu chứa số hiệu (tách theo dấu ";").
                        let ve_dau = line[..m.start()].rfind(';').map(|i| i + 1).unwrap_or(0);
                        let ve = &line[ve_dau..m.start()];
                        let ve_l = ve.to_lowercase();
                        // "Luật X số A đã được sửa đổi, bổ sung theo Luật số B, C..." : B, C là luật sửa
                        // đổi được liệt kê kèm, không phải văn bản bị làm hết hiệu lực.
                        if ve_l.contains("sửa đổi")
                            || ve_l.contains("bổ sung")
                            || ve_l.contains(" theo ")
                        {
                            continue;
                        }
                        let truoc_start =
                            ve.char_indices().rev().nth(60).map(|(i, _)| i).unwrap_or(0);
                        let truoc = &ve[truoc_start..];
                        let mot_phan = re_mot_phan().is_match(truoc) || (bai && !het);
                        let loai = if mot_phan {
                            "bai_bo_mot_phan"
                        } else {
                            "thay_the"
                        };
                        let so = m.as_str().to_string();
                        let id = tra_so(&so);
                        them(loai, so, id, &mut qh);
                    }
                }
            }
        }
        qh.sort();
        d.quan_he = qh;
        d.bi_tac_dong.clear();
    }

    // Quan hệ ngược trong cùng tập.
    let idx: HashMap<String, usize> = docs
        .iter()
        .enumerate()
        .map(|(i, d)| (d.id.clone(), i))
        .collect();
    let mut nguoc: Vec<(usize, QuanHe, Option<NaiveDate>)> = Vec::new();
    for d in docs.iter() {
        for q in &d.quan_he {
            if let Some(&j) = q.id.as_ref().and_then(|id| idx.get(id)) {
                nguoc.push((
                    j,
                    QuanHe {
                        loai: q.loai.clone(),
                        so_ky_hieu: d.so_ky_hieu.clone(),
                        id: Some(d.id.clone()),
                    },
                    d.ngay_hieu_luc.or(d.ngay_ban_hanh),
                ));
            }
        }
    }
    let mut het: HashMap<usize, bool> = HashMap::new();
    for (j, q, hl) in nguoc {
        if q.loai == "thay_the" && (moc.is_none() || hl.is_none() || hl <= moc) {
            het.insert(j, true);
        }
        let v = &mut docs[j].bi_tac_dong;
        if !v.contains(&q) {
            v.push(q);
        }
    }
    for (i, d) in docs.iter_mut().enumerate() {
        d.bi_tac_dong.sort();
        d.tinh_trang = if het.contains_key(&i) {
            "het_hieu_luc".into()
        } else {
            match (d.ngay_hieu_luc, moc) {
                (Some(h), Some(m)) if h > m => "chua_co_hieu_luc".into(),
                (Some(_), _) => "con_hieu_luc".into(),
                _ => String::new(),
            }
        };
    }
}

/// Nhãn tiếng Việt của loại quan hệ (chiều đi, chiều về).
pub fn nhan(loai: &str) -> (&'static str, &'static str) {
    match loai {
        "sua_doi" => ("Sửa đổi, bổ sung", "Được sửa đổi, bổ sung bởi"),
        "huong_dan" => ("Hướng dẫn, quy định chi tiết", "Được hướng dẫn bởi"),
        "thay_the" => ("Làm hết hiệu lực", "Bị làm hết hiệu lực bởi"),
        "bai_bo_mot_phan" => ("Bãi bỏ một phần", "Bị bãi bỏ một phần bởi"),
        _ => ("Liên quan", "Liên quan"),
    }
}

pub fn nhan_tinh_trang(t: &str) -> &'static str {
    match t {
        "het_hieu_luc" => "Hết hiệu lực",
        "chua_co_hieu_luc" => "Chưa có hiệu lực",
        "con_hieu_luc" => "Còn hiệu lực",
        _ => "Chưa rõ",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phan_linh_vuc() {
        assert_eq!(linh_vuc("Luật Đất đai")[0], "Đất đai, xây dựng, giao thông");
        assert!(linh_vuc("Nghị định quy định về thuế giá trị gia tăng")
            .contains(&"Tài chính, thuế, ngân hàng".to_string()));
        assert!(linh_vuc("về việc phê chuẩn kết quả").is_empty());
    }

    #[test]
    fn so_hieu() {
        let s =
            "Nghị định số 43/2014/NĐ-CP và Thông tư liên tịch 36/2009/TTLT-BTC-BTP, 44/VBHN-VPQH";
        let v: Vec<&str> = re_so().find_iter(s).map(|m| m.as_str()).collect();
        assert_eq!(v, ["43/2014/NĐ-CP", "36/2009/TTLT-BTC-BTP", "44/VBHN-VPQH"]);
    }
}
