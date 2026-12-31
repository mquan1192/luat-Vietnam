//! Văn bản nào bị một văn bản sửa đổi hoặc bãi bỏ, đọc từ tên điều và câu lệnh trong từng điều.
//!
//! Trích yếu thường không nêu đích danh ("Luật sửa đổi, bổ sung một số điều của 10 Luật có liên quan
//! đến an ninh, trật tự", "Nghị định bãi bỏ một số nghị định của Chính phủ"), nên chỉ đọc trích yếu thì
//! sót quan hệ. Ở đây đọc các câu mở đầu bằng động từ sửa đổi, bãi bỏ và các dòng liệt kê dưới câu dẫn
//! "Bãi bỏ toàn bộ các văn bản sau đây:". Chữ trong ngoặc kép là nội dung mới, không phải câu lệnh.

use crate::structure::{Kind, Node};
use regex::Regex;
use std::sync::OnceLock;

macro_rules! re {
    ($s:expr) => {{
        static R: OnceLock<Regex> = OnceLock::new();
        #[allow(clippy::regex_creation_in_loops)]
        let r = R.get_or_init(|| Regex::new($s).expect("biểu thức chính quy viết sẵn"));
        r
    }};
}

/// Câu lệnh làm gì với văn bản nó nêu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Viec {
    Sua,
    /// Bãi bỏ vài điều, khoản.
    BoMotPhan,
    /// Bãi bỏ cả văn bản.
    BoCa,
}

/// Một văn bản được nêu trong câu lệnh.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dich {
    pub viec: Viec,
    /// Số hiệu ghi trong câu, đã bỏ khoảng trắng thừa. Rỗng khi câu chỉ nêu tên luật.
    pub so: String,
    /// Phần câu đứng trước và sau số hiệu; khi `so` rỗng thì `truoc` là cả câu, để tra theo tên luật.
    pub truoc: String,
    pub sau: String,
}

/// Như `sua_doi::gap` (bỏ dấu, chữ thường, giữ "đ", mỗi ký tự một chỗ) nhưng từ "bộ" thành "bô", để "Bộ
/// luật Dân sự" không bị đọc thành động từ "bỏ".
fn gap(s: &str) -> String {
    let mut g: Vec<char> = crate::sua_doi::gap(s).chars().collect();
    let c: Vec<char> = s.chars().collect();
    if g.len() == c.len() {
        let chu = |i: Option<usize>| i.and_then(|i| c.get(i)).is_some_and(|x| x.is_alphabetic());
        for i in 1..c.len() {
            if matches!(c[i], 'ộ' | 'Ộ')
                && matches!(c[i - 1], 'b' | 'B')
                && !chu(i.checked_sub(2))
                && !chu(Some(i + 1))
            {
                g[i] = 'ô';
            }
        }
    }
    g.into_iter().collect()
}

// Mọi biểu thức dưới đây chạy trên chữ đã `gap`.
const LOAI: &str = r"(?:bô luat|luat|phap lenh|nghi đinh|nghi quyet lien tich|nghi quyet|quyet đinh|thong tu lien tich|thong tu lien bô|thong tu|chi thi)";

/// Động từ mở đầu câu lệnh, kể cả chuỗi "sửa đổi, bổ sung, bãi bỏ".
fn re_lenh() -> &'static Regex {
    re!(concat!(
        r"^(?:(?:viec )?(?:sua đoi|sua|bo sung|thay the|thay|bai bo|huy bo|bo)\b(?:,| va| hoac|;)?\s*)+",
        r"(?:cac |mot so |mot |nhung |toan bô |mot phan |noi dung |\d+ )*",
        r"(?:cac |mot so )?",
        r"(?:khoan|điem|đieu|muc|chuong|phan|phu luc|cum tu|tu|ten|mau|bieu|bang|đoan|tiet|gach|tieu đe|can cu|dong|so thu tu|",
        r"quy đinh|quy che|van ban|nghi đinh|thong tu|quyet đinh|chi thi|nghi quyet|luat|bô luat|phap lenh)\b"
    ))
}

/// Bỏ số thứ tự đầu dòng: "1. ", "a) ", "Điều 2. ", "- ", "2.1. ".
fn bo_dau_dong(l: &str) -> &str {
    let r = re!(
        r"^\s*(?:(?:(?:Điều|Khoản|ĐIỀU)\s+)?\d+(?:\.\d+)*[a-zđ]?\s*[.):/]+\s*|\d+\s+(?:\p{Lu})|[a-zđ]{1,2}\s*[).]\s+|[-+–•*]\s*)+"
    );
    match r.find(l) {
        // "1 Nghị định số ...": chữ hoa thuộc về câu, không thuộc số thứ tự.
        Some(m) => {
            let het = m.end();
            let lui = l[..het]
                .chars()
                .next_back()
                .filter(|c| c.is_uppercase())
                .map_or(0, char::len_utf8);
            &l[het - lui..]
        }
        None => l.trim_start(),
    }
}

/// Bỏ chữ trong ngoặc kép và phần kể các lần sửa trước ("đã được sửa đổi, bổ sung theo Luật số ...").
fn lam_sach(s: &str) -> String {
    let s = re!(r#"“[^”]*”|"[^"]*""#).replace_all(s, "“”");
    let ky_tu: Vec<char> = s.chars().collect();
    let g: Vec<char> = gap(&s).chars().collect();
    // `gap` giữ số ký tự; lệch thì thôi, không cắt.
    if g.len() != ky_tu.len() {
        return s.into_owned();
    }
    let g: String = g.into_iter().collect();
    let cat = re!(
        r"\s*[,(]?\s*(?:đa đuoc|đuoc|đa) (?:sua đoi|bo sung|thay the|đinh chinh)|\s*[,(]\s*sua đoi, bo sung (?:tai|boi|theo|nam)|\s*(?:nhu sau|sau đay)\s*:"
    );
    match cat.find(&g) {
        Some(m) => ky_tu[..g[..m.start()].chars().count()].iter().collect(),
        None => s.into_owned(),
    }
}

/// Số hiệu văn bản đầu tiên trong câu, đứng sau tên loại văn bản. Trả về (đầu, cuối) theo byte.
fn so_dau(s: &str) -> Option<(usize, usize)> {
    let r = re!(
        r"(?i)(?:luật|pháp lệnh|nghị định|nghị quyết|nghị quyết liên tịch|quyết định|thông tư|thông tư liên tịch|thông tư liên bộ|chỉ thị)(?:\s+của\s+[^,;:/]{3,70}?|\s+[^,;:/\d]{3,110}?)??\s*(?:số\s*)?:?\s*(\d{1,5}[A-Za-z]?\s?[/-]\s?(?:(?:19|20)\d{2}\s?[/-]\s?)?[A-ZĐ][\p{L}\d]*(?:\s?[-/]\s?[A-ZĐ][\p{L}\d]*)*)"
    );
    r.captures(s)
        .and_then(|c| c.get(1))
        .map(|m| (m.start(), m.end()))
}

fn viec(g: &str) -> Viec {
    // Cụm động từ mở đầu câu.
    let dau = re!(r"^(?:(?:viec )?(?:sua đoi|sua|bo sung|thay the|thay|bai bo|huy bo|bo)\b(?:,| va| hoac|;)?\s*)+")
        .find(g)
        .map_or(0, |m| m.end());
    let (dong_tu, con) = g.split_at(dau);
    let bo_het = !re!(r"sua|bo sung|thay").is_match(dong_tu);
    if !bo_het {
        return Viec::Sua;
    }
    let ca = Regex::new(&format!(
        r"^(?:toan bô |hieu luc (?:cua )?|cac |mot so |mot |hai |ba |\d+ |\(\d+\) |[(]?[a-z]+[)] )*(?:van ban|{LOAI})\b"
    ));
    static CA: OnceLock<Regex> = OnceLock::new();
    let ca = CA.get_or_init(|| ca.expect("biểu thức chính quy viết sẵn"));
    if ca.is_match(con) {
        Viec::BoCa
    } else {
        Viec::BoMotPhan
    }
}

/// "Bãi bỏ Nghị định số A, trừ Điều 5": phần còn lại vẫn có hiệu lực.
fn tru_mot_phan(sau: &str) -> bool {
    re!(r"[,;]?\s*(?:tru|ngoai tru)\s+(?:cac\s+)?(?:quy đinh tai\s+)?(?:khoan|điem|đieu|chuong|muc|phu luc)\s+[\divxa-zđ]+")
        .find(&gap(sau))
        .is_some_and(|m| !gap(sau)[m.end()..].contains("nay"))
}

/// Đọc một câu. `ke`: việc của câu dẫn đứng trên, khi câu này là một dòng liệt kê.
fn doc_cau(cau: &str, ke: Option<Viec>) -> Option<Dich> {
    let s = lam_sach(cau);
    let g = gap(&s);
    let la_lenh = re_lenh().is_match(&g);
    let viec = if la_lenh { viec(&g) } else { ke? };
    // Văn bản được nêu ở câu dẫn hoặc dòng liệt kê; căn cứ, thủ tục nhắc kèm thì không tính.
    let het_ve = s.find(';').unwrap_or(s.len());
    let s = &s[..het_ve];
    let (truoc, so, sau) = match so_dau(s) {
        Some((a, b)) => (&s[..a], &s[a..b], &s[b..]),
        None => (s, "", ""),
    };
    // "Bổ sung hồ sơ theo quy định tại Nghị định số ...": văn bản chỉ là căn cứ.
    if re!(r"\b(?:theo (?:quy đinh|huong dan|yeu cau|mau)|can cu (?:quy đinh|vao)|đe |phu hop|thuc hien (?:theo|quy đinh)|bang (?:nghi|thong|quyet))")
        .is_match(&gap(truoc))
    {
        return None;
    }
    let mut viec = viec;
    if viec == Viec::BoCa && (tru_mot_phan(cau) || re!(r"\bmot phan\b").is_match(&gap(truoc))) {
        viec = Viec::BoMotPhan;
    }
    Some(Dich {
        viec,
        so: so.split_whitespace().collect::<String>().replace('Ð', "Đ"),
        truoc: truoc.to_string(),
        sau: sau.to_string(),
    })
}

/// Câu dẫn của một danh sách ("Bãi bỏ các văn bản sau đây:"), không tự nêu văn bản nào.
fn cau_dan(cau: &str, la_ten: bool) -> Option<Viec> {
    let g = gap(cau);
    if !re_lenh().is_match(&g) {
        return None;
    }
    let mo = g.trim_end().ends_with(':') || g.contains("sau đay") || g.contains("bao gom");
    let nhac =
        re!(r"\b(?:van ban|nghi đinh|thong tu|quyet đinh|chi thi|nghi quyet|luat|phap lenh)\b")
            .is_match(&g);
    if !nhac || !(mo || la_ten) {
        return None;
    }
    let v = viec(&g);
    Some(if v == Viec::BoCa && re!(r"\bmot phan\b").is_match(&g) {
        Viec::BoMotPhan
    } else {
        v
    })
}

fn mo_loai(g: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(&format!(r"^(?:cac )?{LOAI}\b")).expect("biểu thức chính quy viết sẵn")
    })
    .is_match(g)
}

/// Mọi văn bản bị `cau_truc` sửa đổi hoặc bãi bỏ, theo thứ tự xuất hiện (có thể lặp).
pub fn doc(cau_truc: &[Node]) -> Vec<Dich> {
    let mut out = Vec::new();
    for n in cau_truc {
        // Phụ lục, phần cuối: biểu mẫu, danh mục, không có câu lệnh.
        if !matches!(
            n.kind,
            Kind::Dieu | Kind::Chuong | Kind::Muc | Kind::Phan | Kind::MoDau
        ) {
            continue;
        }
        let mut ke: Option<Viec> = None;
        let ten = bo_dau_dong(&n.tieu_de);
        if !ten.is_empty() {
            match doc_cau(ten, None) {
                Some(d) if !d.so.is_empty() => out.push(d),
                d => {
                    ke = cau_dan(ten, true).filter(|v| *v != Viec::Sua);
                    out.extend(d);
                }
            }
        }
        let mut trong_trich = false;
        for goc in &n.noi_dung {
            let mo = goc.matches('“').count();
            let dong = goc.matches('”').count();
            let dang_trich = trong_trich;
            if mo > dong {
                trong_trich = true;
            } else if dong > mo {
                trong_trich = false;
            }
            if dang_trich || goc.starts_with(['“', '"', '|']) {
                continue;
            }
            // Phần mở đầu chỉ có tên văn bản là đáng đọc; "Căn cứ", "Theo đề nghị" không mở bằng động từ.
            let l = bo_dau_dong(goc);
            let g = gap(l);
            if re_lenh().is_match(&g) {
                let d = doc_cau(l, None);
                let co_so = d.as_ref().is_some_and(|d| !d.so.is_empty());
                if !co_so {
                    if let Some(v) = cau_dan(l, false) {
                        ke = (v != Viec::Sua).then_some(v);
                    }
                }
                out.extend(d);
            } else if let Some(v) = ke {
                if mo_loai(&g) {
                    out.extend(doc_cau(l, Some(v)).filter(|d| !d.so.is_empty()));
                } else if l.len() < goc.trim_start().len()
                    && !goc.trim_start().starts_with(['-', '+'])
                    && goc.trim_start().starts_with(|c: char| c.is_ascii_digit())
                {
                    // "2. Các Bộ trưởng ... chịu trách nhiệm": hết danh sách.
                    ke = None;
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dieu(ten: &str, dong: &[&str]) -> Node {
        serde_json::from_value(serde_json::json!({
            "kind": "dieu", "so": "1", "tieu_de": ten, "noi_dung": dong,
        }))
        .unwrap()
    }

    fn chay(ten: &str, dong: &[&str]) -> Vec<(Viec, String)> {
        doc(&[dieu(ten, dong)])
            .into_iter()
            .map(|d| {
                let x = if d.so.is_empty() { d.truoc } else { d.so };
                (d.viec, x)
            })
            .collect()
    }

    #[test]
    fn ten_dieu_neu_luat_bi_sua() {
        assert_eq!(
            chay(
                "Sửa đổi, bổ sung một số điều của Luật Cảnh vệ",
                &[
                    "1. Sửa đổi, bổ sung khoản 2 Điều 5 như sau:",
                    "“2. Theo Luật số 1/2020/QH14.”"
                ]
            )[0],
            (
                Viec::Sua,
                "Sửa đổi, bổ sung một số điều của Luật Cảnh vệ".into()
            )
        );
        // Các lần sửa trước được kể kèm không phải văn bản bị sửa.
        assert_eq!(
            chay("Sửa đổi, bổ sung, bãi bỏ một số điều của Luật Xây dựng số 50/2014/QH13 đã được sửa đổi, bổ sung một số điều theo Luật số 03/2016/QH14", &[]),
            [(Viec::Sua, "50/2014/QH13".into())]
        );
        assert_eq!(
            chay("Sửa đổi, bổ sung một số điều của Quy chế hoạt động ứng phó sự cố tràn dầu ban hành kèm theo Quyết định số 02/2013/QĐ-TTg ngày 14 tháng 01 năm 2013", &[]),
            [(Viec::Sua, "02/2013/QĐ-TTg".into())]
        );
        assert_eq!(
            chay("", &["Sửa đổi, bổ sung một số điều của Thông tư số 18/2020/TT- BTC ngày 31/3/2020 của Bộ trưởng Bộ Tài chính"]),
            [(Viec::Sua, "18/2020/TT-BTC".into())]
        );
    }

    #[test]
    fn danh_sach_bai_bo() {
        assert_eq!(
            chay(
                "Bãi bỏ toàn bộ các nghị định",
                &[
                    "Bãi bỏ toàn bộ các nghị định sau đây:",
                    "1. Nghị định số 35/2005/NĐ-CP ngày 17 tháng 3 năm 2005 của Chính phủ về việc xử lý kỷ luật cán bộ, công chức.",
                    "2. Nghị định số 119/2010/NĐ-CP ngày 30 tháng 12 năm 2010 sửa đổi, bổ sung một số điều của Nghị định số 105/2006/NĐ-CP.",
                ]
            )
            .into_iter()
            .filter(|x| x.1.contains('/'))
            .collect::<Vec<_>>(),
            [
                (Viec::BoCa, "35/2005/NĐ-CP".into()),
                (Viec::BoCa, "119/2010/NĐ-CP".into())
            ]
        );
        assert_eq!(
            chay("Bãi bỏ một phần các nghị định", &["1. Bãi bỏ khoản 1 Điều 12 Nghị định số 65/2017/NĐ-CP ngày 19 tháng 5 năm 2017."])
                .last(),
            Some(&(Viec::BoMotPhan, "65/2017/NĐ-CP".into()))
        );
        // Bãi bỏ một phần, nêu ngay trong câu; và cả văn bản nhưng trừ vài điều.
        assert_eq!(
            chay(
                "",
                &[
                    "2. Bãi bỏ một phần Nghị định số 59/2006/NĐ-CP như sau:",
                    "a) Bãi bỏ điểm b khoản 1 Điều 4."
                ]
            )[0],
            (Viec::BoMotPhan, "59/2006/NĐ-CP".into())
        );
        assert_eq!(
            chay(
                "",
                &["1. Bãi bỏ Thông tư số 12/2010/TT-BYT ngày 29 tháng 4 năm 2010, trừ Điều 5."]
            ),
            [(Viec::BoMotPhan, "12/2010/TT-BYT".into())]
        );
        // Hết danh sách thì khoản sau không thuộc câu dẫn.
        assert_eq!(
            chay(
                "",
                &[
                    "1. Bãi bỏ các văn bản sau đây:",
                    "a) Quyết định số 41/1998/QĐ-TTg ngày 20 tháng 02 năm 1998;",
                    "2. Các cơ quan sau chịu trách nhiệm:",
                    "a) Quyết định số 42/1998/QĐ-TTg tiếp tục áp dụng;",
                ]
            )
            .into_iter()
            .filter(|x| x.1.contains('/'))
            .count(),
            1
        );
    }

    #[test]
    fn khong_nhan_nham() {
        // Văn bản chỉ là căn cứ; chữ trong ngoặc kép; câu không phải lệnh.
        for (t, d) in [
            (
                "",
                "1. Bổ sung hồ sơ theo quy định tại Nghị định số 15/2021/NĐ-CP.",
            ),
            (
                "",
                "Bổ sung nội dung theo quy định tại Thông tư số 15/2021/TT-BTC.",
            ),
            (
                "Phạm vi điều chỉnh",
                "Nghị định số 15/2021/NĐ-CP tiếp tục có hiệu lực.",
            ),
        ] {
            assert!(
                chay(t, &[d])
                    .iter()
                    .all(|x| !x.1.contains('/') || x.1.contains(' ')),
                "{d}"
            );
        }
        // "Bộ luật" không phải động từ "bỏ".
        assert!(chay("", &["Bộ luật Dân sự số 91/2015/QH13 được áp dụng."]).is_empty());
        assert_eq!(
            chay(
                "",
                &["Bãi bỏ một phần nội dung của Bộ luật số 9/2015/QH13; bãi bỏ toàn bộ."]
            ),
            [(Viec::BoMotPhan, "9/2015/QH13".into())]
        );
        assert!(chay("", &["“1. Sửa đổi Luật số 1/2020/QH14”"]).is_empty());
        assert_eq!(
            chay("", &["Thay thế cụm từ “theo Nghị định số 1/2010/NĐ-CP” bằng cụm từ “khác” tại Điều 5 Thông tư số 9/2015/TT-BTC."]),
            [(Viec::Sua, "9/2015/TT-BTC".into())]
        );
    }
}
