//! Gỡ dòng nối giữa hai số Công báo còn sót trong văn bản đã tách điều.
//!
//! Văn bản dài được Công báo in làm nhiều số, cuối số trước ghi "(Xem tiếp Công báo số a + b)", đầu số
//! sau ghi "(Tiếp theo Công báo số c + d)". `build::prepare` gỡ khi trích từ file gốc; ở đây gỡ cho
//! bản trích đã lưu, khi máy không có file gốc, và cho dòng chỉ nhận ra sau khi khôi phục dấu chữ.

use crate::structure::Node;
use regex::Regex;
use std::sync::OnceLock;

/// Số đoạn ngay sau dòng nối còn xét xem có phải khung in của Công báo không.
const KHUNG_TOI_DA: usize = 12;

fn re_noi() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    // Bản scan hay đọc sai: "Tiêp", "sô", "[II + 112)", "89 + 00}". Bắt buộc có số Công báo và ngoặc đóng.
    R.get_or_init(|| {
        Regex::new(
            r"(?i)\(?\s*(?:(xem\s+ti[eêếệ]{1,2}p(?:\s+theo)?)|ti[eêếệ]{1,2}p\s+theo)\s+c[oôộ]ng\s+b[aáả]o\s+s[oôốụ]\s*(?:[\dl]+|[^\s+()]{1,5}\s*\+\s*[^\s+()]{1,5}?)\s*[)}\]]",
        )
        .unwrap()
    })
}

/// Khung in cuối số trước và đầu số sau: nhà xuất bản, địa chỉ, tên mục của Công báo.
fn la_khung(s: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        Regex::new(
            r"(?i)^\s*(?:văn phòng chính phủ xuất bản\s*$|địa chỉ:\s*$|.*số 1, hoàng hoa thám|080\.\d+\s*$|- (?:nội dung|phát hành): 080\.|congbao@chinhphu\.vn|(?:website:\s*)?http://congbao\.chinhphu\.vn|xí nghiệp bản đồ|(?:phần )?văn bản quy phạm pháp luật\b)",
        )
        .unwrap()
    });
    s.chars().count() <= 200 && r.is_match(s)
}

/// Gỡ dòng nối và khung in liền sau nó. Dòng "Xem tiếp" mà phía sau không còn nội dung thì giữ: văn bản
/// thiếu phần sau, `kiem` phải báo.
pub fn go(cay: &mut [Node]) {
    let r = re_noi();
    let cuoi = cay
        .iter()
        .rposition(|n| !n.tieu_de.is_empty() || !n.noi_dung.is_empty());
    for (i, n) in cay.iter_mut().enumerate() {
        if r.is_match(&n.tieu_de) {
            n.tieu_de = bo_cum(r, &n.tieu_de);
        }
        if !n.noi_dung.iter().any(|p| r.is_match(p)) {
            continue;
        }
        let cu = std::mem::take(&mut n.noi_dung);
        let het = |j: usize| cuoi == Some(i) && cu[j + 1..].iter().all(|p| la_khung(p));
        let mut j = 0;
        while j < cu.len() {
            let p = &cu[j];
            let xem = r.captures_iter(p).any(|c| c.get(1).is_some());
            if !r.is_match(p) || (xem && het(j)) {
                n.noi_dung.push(p.clone());
                j += 1;
                continue;
            }
            let con = bo_cum(r, p);
            if con.chars().any(char::is_alphanumeric) {
                n.noi_dung.push(con);
            }
            j += 1;
            if xem {
                j += cu[j..]
                    .iter()
                    .take(KHUNG_TOI_DA)
                    .take_while(|p| la_khung(p))
                    .count();
            }
        }
    }
}

fn bo_cum(r: &Regex, s: &str) -> String {
    let s = r.replace_all(s, " ");
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structure::Kind;

    fn node(p: &[&str]) -> Node {
        let mut n = Node::new(Kind::PhuLuc, "", "", "");
        n.noi_dung = p.iter().map(|s| s.to_string()).collect();
        n
    }

    #[test]
    fn go_dong_noi_va_khung_in() {
        let mut c = [node(&[
            "Ông Trần Văn A Kỹ sư Ủy viên (Xem tiếp Công báo số 675 + 676)",
            "VĂN PHÒNG CHÍNH PHỦ XUẤT BẢN",
            "Địa chỉ:",
            "Số 1, Hoàng Hoa Thám, Ba Đình, Hà Nội Điện thoại: 080.44946 Fax:",
            "080.44517",
            "http://congbao.chinhphu.vn In tại:",
            "PHẦN VĂN BẢN QUY PHẠM PHÁP LUẬT BỘ XÂY DỰNG",
            "DANH MỤC THIẾT BỊ",
            "Biểu thuế (Tiệp theo Công báo sô 41 + 42) Chương 21",
            "(Tiếp theo Công báo số 1 + 2)",
            "(Tiêp theo Công báo sô [II + 112) Thuế suất",
        ])];
        go(&mut c);
        assert_eq!(
            c[0].noi_dung,
            [
                "Ông Trần Văn A Kỹ sư Ủy viên",
                "DANH MỤC THIẾT BỊ",
                "Biểu thuế Chương 21",
                "Thuế suất"
            ]
        );
    }

    #[test]
    fn giu_dong_noi_khi_thieu_phan_sau() {
        let p = ["Điểm a", "(Xem tiếp Công báo số 9 + 10)", "Địa chỉ:"];
        let mut c = [node(&p)];
        go(&mut c);
        assert_eq!(c[0].noi_dung, p);
    }

    #[test]
    fn khong_dung_vao_cau_thuong() {
        let p = [
            "Đăng Công báo số 12; xem tiếp Công báo sau.",
            "Văn bản quy định",
        ];
        let mut c = [node(&p)];
        go(&mut c);
        assert_eq!(c[0].noi_dung, p);
    }
}
