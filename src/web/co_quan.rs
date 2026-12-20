//! Tên cơ quan ban hành cho bộ lọc của trang tìm. Nguồn ghi tên không thống nhất ("CHÍNH PHỦ",
//! "Chính phủ"), và văn bản liên tịch ghi nhiều cơ quan nối bằng " - " trong khi tên một bộ cũng có
//! " - " ("Bộ Lao động - Thương binh và Xã hội"). Nhận theo bảng tên đã biết, tên dài xét trước.

use std::sync::OnceLock;
use unicode_normalization::UnicodeNormalization;

/// (tên in hoa trong nguồn, tên hiển thị). Nhiều cách viết có thể chung một tên hiển thị.
const BANG: &[(&str, &str)] = &[
    ("QUỐC HỘI", "Quốc hội"),
    ("ỦY BAN THƯỜNG VỤ QUỐC HỘI", "Ủy ban Thường vụ Quốc hội"),
    ("UỶ BAN THƯỜNG VỤ QUỐC HỘI", "Ủy ban Thường vụ Quốc hội"),
    ("VĂN PHÒNG QUỐC HỘI", "Văn phòng Quốc hội"),
    ("CHỦ TỊCH NƯỚC", "Chủ tịch nước"),
    ("CHÍNH PHỦ", "Chính phủ"),
    ("HỘI ĐỒNG CHÍNH PHỦ", "Chính phủ"),
    ("HỘI ĐỒNG BỘ TRƯỞNG", "Chính phủ"),
    ("THỦ TƯỚNG CHÍNH PHỦ", "Thủ tướng Chính phủ"),
    ("VĂN PHÒNG CHÍNH PHỦ", "Văn phòng Chính phủ"),
    ("THANH TRA CHÍNH PHỦ", "Thanh tra Chính phủ"),
    ("BỘ TÀI CHÍNH", "Bộ Tài chính"),
    ("BỘ GIAO THÔNG VẬN TẢI", "Bộ Giao thông vận tải"),
    ("BỘ CÔNG THƯƠNG", "Bộ Công Thương"),
    ("BỘ THƯƠNG MẠI", "Bộ Công Thương"),
    ("BỘ CÔNG NGHIỆP", "Bộ Công Thương"),
    ("NGÂN HÀNG NHÀ NƯỚC", "Ngân hàng Nhà nước"),
    ("BỘ GIÁO DỤC VÀ ĐÀO TẠO", "Bộ Giáo dục và Đào tạo"),
    (
        "BỘ NÔNG NGHIỆP VÀ PHÁT TRIỂN NÔNG THÔN",
        "Bộ Nông nghiệp và Phát triển nông thôn",
    ),
    (
        "BỘ NÔNG NGHIỆP VÀ MÔI TRƯỜNG",
        "Bộ Nông nghiệp và Môi trường",
    ),
    ("BỘ TÀI NGUYÊN VÀ MÔI TRƯỜNG", "Bộ Tài nguyên và Môi trường"),
    (
        "BỘ LAO ĐỘNG - THƯƠNG BINH VÀ XÃ HỘI",
        "Bộ Lao động - Thương binh và Xã hội",
    ),
    (
        "BỘ LAO ĐỘNG, THƯƠNG BINH VÀ XÃ HỘI",
        "Bộ Lao động - Thương binh và Xã hội",
    ),
    (
        "BỘ THÔNG TIN VÀ TRUYỀN THÔNG",
        "Bộ Thông tin và Truyền thông",
    ),
    ("BỘ BƯU CHÍNH, VIỄN THÔNG", "Bộ Thông tin và Truyền thông"),
    ("BỘ KHOA HỌC VÀ CÔNG NGHỆ", "Bộ Khoa học và Công nghệ"),
    ("BỘ XÂY DỰNG", "Bộ Xây dựng"),
    ("BỘ Y TẾ", "Bộ Y tế"),
    ("BỘ QUỐC PHÒNG", "Bộ Quốc phòng"),
    ("BỘ CÔNG AN", "Bộ Công an"),
    (
        "BỘ VĂN HÓA, THỂ THAO VÀ DU LỊCH",
        "Bộ Văn hóa, Thể thao và Du lịch",
    ),
    (
        "BỘ VĂN HOÁ, THỂ THAO VÀ DU LỊCH",
        "Bộ Văn hóa, Thể thao và Du lịch",
    ),
    ("BỘ VĂN HÓA - THÔNG TIN", "Bộ Văn hóa, Thể thao và Du lịch"),
    ("BỘ TƯ PHÁP", "Bộ Tư pháp"),
    ("BỘ NỘI VỤ", "Bộ Nội vụ"),
    ("BỘ KẾ HOẠCH VÀ ĐẦU TƯ", "Bộ Kế hoạch và Đầu tư"),
    ("BỘ NGOẠI GIAO", "Bộ Ngoại giao"),
    ("BỘ DÂN TỘC VÀ TÔN GIÁO", "Bộ Dân tộc và Tôn giáo"),
    ("ỦY BAN DÂN TỘC", "Ủy ban Dân tộc"),
    ("UỶ BAN DÂN TỘC", "Ủy ban Dân tộc"),
    ("TÒA ÁN NHÂN DÂN TỐI CAO", "Tòa án nhân dân tối cao"),
    ("TOÀ ÁN NHÂN DÂN TỐI CAO", "Tòa án nhân dân tối cao"),
    (
        "VIỆN KIỂM SÁT NHÂN DÂN TỐI CAO",
        "Viện kiểm sát nhân dân tối cao",
    ),
    ("KIỂM TOÁN NHÀ NƯỚC", "Kiểm toán nhà nước"),
    ("BẢO HIỂM XÃ HỘI VIỆT NAM", "Bảo hiểm xã hội Việt Nam"),
    (
        "TỔNG LIÊN ĐOÀN LAO ĐỘNG VIỆT NAM",
        "Tổng Liên đoàn Lao động Việt Nam",
    ),
];

/// Tên hiển thị của các cơ quan ghi trong `s` (theo thứ tự xuất hiện trong bảng, không lặp).
/// Trống nếu không nhận ra cơ quan nào.
pub fn chuan(s: &str) -> Vec<&'static str> {
    static THEO_DO_DAI: OnceLock<Vec<(&'static str, &'static str)>> = OnceLock::new();
    let bang = THEO_DO_DAI.get_or_init(|| {
        let mut v = BANG.to_vec();
        v.sort_by_key(|x| std::cmp::Reverse(x.0.chars().count()));
        v
    });
    let mut con: String = s.nfc().collect::<String>().to_uppercase();
    let mut out: Vec<&'static str> = Vec::new();
    for (ten, hien) in bang {
        if con.contains(ten) {
            // Xóa phần đã nhận để tên ngắn hơn nằm trong nó ("CHÍNH PHỦ" trong "THỦ TƯỚNG CHÍNH PHỦ")
            // không bị tính thêm.
            con = con.replace(ten, " ");
            if !out.contains(hien) {
                out.push(hien);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::chuan;

    #[test]
    fn nhan_ten_co_quan() {
        assert_eq!(chuan("CHÍNH PHỦ"), ["Chính phủ"]);
        assert_eq!(chuan("Chính phủ"), ["Chính phủ"]);
        assert_eq!(chuan("THỦ TƯỚNG CHÍNH PHỦ"), ["Thủ tướng Chính phủ"]);
        assert_eq!(
            chuan("VĂN BẢN HỢP NHẤT - VĂN PHÒNG QUỐC HỘI"),
            ["Văn phòng Quốc hội"]
        );
        assert_eq!(chuan("NGÂN HÀNG NHÀ NƯỚC VIỆT NAM"), ["Ngân hàng Nhà nước"]);
        let lt = chuan("BỘ TÀI CHÍNH - BỘ LAO ĐỘNG - THƯƠNG BINH VÀ XÃ HỘI");
        assert_eq!(lt.len(), 2);
        assert!(lt.contains(&"Bộ Tài chính"));
        assert!(lt.contains(&"Bộ Lao động - Thương binh và Xã hội"));
        assert_eq!(
            chuan("HỘI ĐỒNG THẨM PHÁN TÒA ÁN NHÂN DÂN TỐI CAO"),
            ["Tòa án nhân dân tối cao"]
        );
        assert!(chuan("").is_empty());
        assert!(chuan("VĂN BẢN HỢP NHẤT").is_empty());
    }
}
