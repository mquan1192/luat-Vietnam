//! Chú thích của từng ô nhập ở các công cụ tính: ô đó điền gì và một ví dụ. Hiện khi rê chuột, chạm
//! hoặc đưa tiêu điểm vào chữ i cạnh tên ô.

/// (công cụ, mã ô, cách điền, ví dụ).
type Dong = (&'static str, &'static str, &'static str, &'static str);

const CHU: &[Dong] = &[
    // Lương hưu
    (
        "luong-huu",
        "gioi",
        "Tuổi nghỉ hưu và tỷ lệ hưởng của nam và nữ khác nhau. Chọn theo giấy tờ tùy thân.",
        "Chị Lan chọn Nữ.",
    ),
    (
        "luong-huu",
        "ts",
        "Chọn tháng và ghi đủ bốn chữ số của năm sinh, theo sổ bảo hiểm xã hội.",
        "Sinh ngày 12/03/1966: chọn tháng 3, ghi năm 1966.",
    ),
    (
        "luong-huu",
        "dn",
        "Ghi số năm ở ô đầu, số tháng lẻ ở ô sau. Xem trên sổ bảo hiểm xã hội hoặc ứng dụng VssID, rồi cộng phần sẽ đóng tới lúc nghỉ.",
        "Đã đóng 30 năm 4 tháng, còn đóng thêm 2 năm: ghi 32 năm 4 tháng.",
    ),
    (
        "luong-huu",
        "bq",
        "Không phải lương tháng cuối. Đây là mức bình quân của cả quá trình đóng, cơ quan bảo hiểm xã hội tính giúp khi hỏi.",
        "Bình quân mỗi tháng 10 triệu đồng: ghi 10.000.000.",
    ),
    (
        "luong-huu",
        "dien",
        "Chọn Bình thường nếu không làm nghề nặng nhọc, độc hại và không có kết luận giám định suy giảm khả năng lao động.",
        "Có 16 năm làm nghề trong danh mục nặng nhọc: chọn mục thứ hai.",
    ),
    (
        "luong-huu",
        "nt",
        "Tháng làm việc cuối cùng trước khi nghỉ hưu. Có thể để trống.",
        "Muốn nghỉ hết tháng 12/2028: chọn tháng 12, ghi năm 2028.",
    ),
    // Thuế thu nhập cá nhân, theo tháng
    (
        "thue-tncn",
        "co",
        "Chọn con số dễ tìm nhất trên phiếu lương, hợp đồng hoặc tài khoản ngân hàng. Trang tự quy đổi ra thu nhập chịu thuế.",
        "Chỉ nhớ mỗi tháng tài khoản nhận 25 triệu đồng: chọn Lương thực nhận.",
    ),
    (
        "thue-tncn",
        "tg",
        "Dòng tổng thu nhập trên phiếu lương, gồm lương, phụ cấp, thưởng, tiền làm thêm giờ và tiền ăn.",
        "Lương 20 triệu đồng, làm thêm giờ 3 triệu đồng, tiền ăn 1 triệu đồng: ghi 24.000.000.",
    ),
    (
        "thue-tncn",
        "mt",
        "Tiền làm thêm giờ, làm đêm trả đúng mức luật định và tiền ăn ca, tối đa 1.200.000 đồng mỗi tháng.",
        "Làm thêm giờ 3 triệu đồng, tiền ăn 1 triệu đồng: ghi 4.000.000.",
    ),
    (
        "thue-tncn",
        "lb",
        "Xem ở hợp đồng lao động, ứng dụng VssID, hoặc lấy tiền bảo hiểm xã hội bị trừ mỗi tháng chia cho 8%.",
        "Phiếu lương trừ 1.600.000 đồng bảo hiểm xã hội: 1.600.000 ÷ 8%, ghi 20.000.000.",
    ),
    (
        "thue-tncn",
        "pc",
        "Các khoản chịu thuế trong tháng nhưng không đóng bảo hiểm, như thưởng, hoa hồng.",
        "Thưởng doanh số 5 triệu đồng: ghi 5.000.000.",
    ),
    (
        "thue-tncn",
        "nh",
        "Số tiền công ty chuyển vào tài khoản mỗi tháng, còn gọi là lương net. Đã tạm ứng thì cộng lại phần tạm ứng.",
        "Tài khoản nhận 25 triệu đồng, trước đó đã ứng 2 triệu đồng: ghi 27.000.000.",
    ),
    (
        "thue-tncn",
        "tn",
        "Tổng lương, phụ cấp, thưởng chịu thuế trong tháng, còn gọi là lương gross. Lấy ở phiếu lương, trước khi trừ bảo hiểm và thuế.",
        "Lương 28 triệu đồng, phụ cấp chịu thuế 2 triệu đồng: ghi 30.000.000.",
    ),
    (
        "thue-tncn",
        "pt",
        "Số người anh chị đã đăng ký giảm trừ: con dưới 18 tuổi, con đang học, cha mẹ hết tuổi lao động không có hoặc có ít thu nhập.",
        "Nuôi hai con nhỏ, vợ hoặc chồng không đăng ký hai con đó: ghi 2.",
    ),
    (
        "thue-tncn",
        "ld",
        "Mức lương ghi ở phần đóng bảo hiểm trong hợp đồng. Nhiều nơi đóng theo mức thấp hơn tổng thu nhập.",
        "Thu nhập 30 triệu đồng nhưng đóng bảo hiểm trên 20 triệu đồng: ghi 20.000.000.",
    ),
    (
        "thue-tncn",
        "vung",
        "Vùng của nơi làm việc, dùng để tính mức trần bảo hiểm thất nghiệp. Lương dưới 74 triệu đồng thì chọn vùng nào kết quả cũng như nhau.",
        "Làm việc ở trung tâm Hà Nội hoặc TP.HCM: chọn Vùng I.",
    ),
    (
        "thue-tncn",
        "hn",
        "Tổng số tiền đóng trong tháng cho hưu trí bổ sung, hưu trí tự nguyện, bảo hiểm nhân thọ, gồm cả phần công ty đóng thay.",
        "Phí bảo hiểm nhân thọ 24 triệu đồng một năm: ghi 2.000.000.",
    ),
    // Thuế thu nhập cá nhân, cả năm
    (
        "thue-tncn-nam",
        "tn",
        "Cộng thu nhập chịu thuế của cả 12 tháng, gồm thưởng tết. Lấy ở chứng từ khấu trừ thuế do công ty cấp.",
        "Mỗi tháng 30 triệu đồng, thưởng tết 40 triệu đồng: ghi 400.000.000.",
    ),
    (
        "thue-tncn-nam",
        "bh",
        "Phần trừ vào lương của anh chị, thường bằng 10,5% lương đóng bảo hiểm. Không tính phần công ty đóng.",
        "Lương đóng bảo hiểm 20 triệu đồng: 10,5% × 20.000.000 × 12 tháng, ghi 25.200.000.",
    ),
    (
        "thue-tncn-nam",
        "pt",
        "Lấy số tháng được giảm trừ của từng người rồi cộng lại. Con sinh trong năm tính từ tháng sinh.",
        "Một con cả năm là 12 tháng, một con sinh tháng 10 là 3 tháng: ghi 15.",
    ),
    (
        "thue-tncn-nam",
        "hn",
        "Tổng số tiền đóng cả năm cho hưu trí bổ sung, hưu trí tự nguyện, bảo hiểm nhân thọ, gồm cả phần công ty đóng thay.",
        "Phí bảo hiểm nhân thọ 24 triệu đồng một năm: ghi 24.000.000.",
    ),
    (
        "thue-tncn-nam",
        "yt",
        "Cộng tiền trên các hóa đơn khám, chữa bệnh trong nước, thuộc danh mục bảo hiểm y tế. Không tính phần bảo hiểm đã chi trả.",
        "Hóa đơn 12 triệu đồng, bảo hiểm trả 4 triệu đồng: ghi 8.000.000.",
    ),
    (
        "thue-tncn-nam",
        "gd",
        "Cộng tiền trên các hóa đơn học phí, đào tạo ở cơ sở trong nước. Không tính phần đã có nơi khác chi trả.",
        "Học phí của con 2 triệu đồng mỗi tháng trong 10 tháng: ghi 20.000.000.",
    ),
    (
        "thue-tncn-nam",
        "tt",
        "Số tiền ghi trên chứng từ của tổ chức, quỹ nhận đóng góp. Tiền cho tặng riêng cá nhân thì không tính.",
        "Ủng hộ quỹ khuyến học 5 triệu đồng, có phiếu thu: ghi 5.000.000.",
    ),
    // Làm thêm giờ
    (
        "lam-them",
        "luong",
        "Lấy ở phiếu lương của tháng có làm thêm, sau khi bỏ các khoản không tính.",
        "Lương 10 triệu đồng, phụ cấp chức vụ 400 nghìn đồng, ăn ca 700 nghìn đồng: ghi 10.400.000.",
    ),
    (
        "lam-them",
        "gc",
        "Số giờ phải làm trong tháng theo lịch của công ty, chưa kể giờ làm thêm.",
        "Tháng có 22 ngày công, mỗi ngày 8 giờ: ghi 176.",
    ),
    (
        "lam-them",
        "tn",
        "Cộng số giờ làm thêm của các ngày thường trong tháng, tách ban ngày và ban đêm. Giờ lẻ ghi bằng dấu phẩy.",
        "Năm buổi, mỗi buổi 2 giờ 30 phút, xong trước 22 giờ: ghi 12,5 ở ô ban ngày.",
    ),
    (
        "lam-them",
        "truoc",
        "Đánh dấu khi cùng một ngày đã làm thêm trước 22 giờ rồi làm tiếp sau 22 giờ. Khi đó giờ đêm được trả cao hơn.",
        "Làm thêm từ 18 giờ đến 24 giờ: đánh dấu.",
    ),
    (
        "lam-them",
        "nn",
        "Cộng số giờ làm vào ngày nghỉ hằng tuần của anh chị, thường là chủ nhật.",
        "Làm một chủ nhật, 8 giờ ban ngày: ghi 8 ở ô ban ngày.",
    ),
    (
        "lam-them",
        "ln",
        "Cộng số giờ làm vào ngày lễ, tết được nghỉ hưởng nguyên lương.",
        "Làm ngày 02/9 từ 8 giờ đến 12 giờ: ghi 4 ở ô ban ngày.",
    ),
    (
        "lam-them",
        "dc",
        "Dành cho người làm ca đêm: số giờ trong ca chính rơi vào khoảng 22 giờ đến 6 giờ.",
        "Năm ca đêm, mỗi ca có 7 giờ sau 22 giờ: ghi 35.",
    ),
    // Trợ cấp thất nghiệp
    (
        "that-nghiep",
        "ly",
        "Xem lý do ghi ở quyết định thôi việc hoặc thông báo chấm dứt hợp đồng.",
        "Hết hạn hợp đồng một năm và không ký tiếp: chọn mục đầu.",
    ),
    (
        "that-nghiep",
        "dn",
        "Ghi số năm ở ô đầu, số tháng lẻ ở ô sau. Đã từng hưởng trợ cấp thì chỉ tính từ sau lần hưởng đó.",
        "Đóng từ tháng 1/2021 đến hết tháng 5/2026, chưa hưởng lần nào: ghi 5 năm 5 tháng.",
    ),
    (
        "that-nghiep",
        "bq",
        "Cộng mức lương đóng bảo hiểm thất nghiệp của 6 tháng rồi chia 6.",
        "Ba tháng đóng ở mức 9 triệu đồng, ba tháng ở mức 11 triệu đồng: ghi 10.000.000.",
    ),
    (
        "that-nghiep",
        "vung",
        "Vùng của nơi làm việc cuối cùng, không phải nơi ở.",
        "Làm việc ở trung tâm Hà Nội hoặc TP.HCM: chọn Vùng I.",
    ),
    (
        "that-nghiep",
        "tc",
        "Tháng cuối cùng có đóng bảo hiểm thất nghiệp trên sổ. Có thể để trống.",
        "Nghỉ việc cuối tháng 11/2026: chọn tháng 11, ghi năm 2026.",
    ),
    // Trợ cấp thôi việc
    (
        "thoi-viec",
        "ly",
        "Xem lý do ghi ở quyết định thôi việc hoặc thông báo chấm dứt hợp đồng.",
        "Công ty giải thể phòng ban và cho nghỉ: chọn mục thứ hai.",
    ),
    (
        "thoi-viec",
        "ln",
        "Tính từ ngày bắt đầu làm tới ngày nghỉ. Ghi số năm ở ô đầu, số tháng lẻ ở ô sau.",
        "Vào làm tháng 8/2010, nghỉ hết tháng 11/2026: ghi 16 năm 4 tháng.",
    ),
    (
        "thoi-viec",
        "bn",
        "Chỉ tính thời gian đóng ở công ty này. Xem trên sổ bảo hiểm xã hội.",
        "Công ty đóng bảo hiểm thất nghiệp 10 năm: ghi 10 năm, ô tháng để trống.",
    ),
    (
        "thoi-viec",
        "tn",
        "Thời gian công ty này đã trả trợ cấp thôi việc hoặc mất việc trước đây.",
        "Năm 2015 đã nhận trợ cấp cho 3 năm đầu: ghi 3 năm.",
    ),
    (
        "thoi-viec",
        "luong",
        "Cộng tiền lương theo hợp đồng của 6 tháng rồi chia 6. Gồm mức lương, phụ cấp và khoản bổ sung trả đều mỗi kỳ.",
        "Ba tháng 11 triệu đồng, ba tháng 13 triệu đồng: ghi 12.000.000.",
    ),
    (
        "thoi-viec",
        "huu",
        "Đánh dấu khi đã đủ tuổi nghỉ hưu và đủ số năm đóng bảo hiểm xã hội.",
        "Đủ tuổi nghỉ hưu, đã đóng 20 năm: đánh dấu.",
    ),
    // Thai sản
    (
        "thai-san",
        "dk",
        "Đếm số tháng mẹ có đóng bảo hiểm xã hội trong khoảng thời gian trước tháng sinh.",
        "Sinh tháng 12, đã đóng liên tục từ tháng 3: chọn mục đầu.",
    ),
    (
        "thai-san",
        "ts",
        "Chọn tháng và ghi năm con sinh. Mức hưởng phụ thuộc quy định áp dụng tại thời điểm này.",
        "Dự sinh ngày 05/02/2027: chọn tháng 2, ghi năm 2027.",
    ),
    (
        "thai-san",
        "con",
        "Số con sinh ra trong lần sinh này, không tính con đã có trước.",
        "Sinh đôi: ghi 2.",
    ),
    (
        "thai-san",
        "hai",
        "Đánh dấu khi đây là lần sinh con thứ hai. Từ 01/07/2026, lần sinh này được nghỉ dài hơn.",
        "Đã có một con 3 tuổi, nay sinh thêm một con: đánh dấu.",
    ),
    (
        "thai-san",
        "pt",
        "Đánh dấu khi sinh mổ. Xem ở giấy ra viện.",
        "Sinh mổ theo chỉ định của bác sĩ: đánh dấu.",
    ),
    (
        "thai-san",
        "non",
        "Đánh dấu khi con sinh trước tuần thai thứ 32. Xem ở giấy ra viện.",
        "Sinh ở tuần thai thứ 30: đánh dấu.",
    ),
    (
        "thai-san",
        "mot",
        "Đánh dấu khi chỉ chồng đủ điều kiện, để tính thêm trợ cấp một lần cho mỗi con.",
        "Vợ làm nội trợ, chồng đóng bảo hiểm xã hội đều: đánh dấu.",
    ),
    (
        "thai-san",
        "bq",
        "Cộng mức lương đóng bảo hiểm xã hội của các tháng đó rồi chia cho số tháng.",
        "Sáu tháng đều đóng ở mức 10 triệu đồng: ghi 10.000.000.",
    ),
    // Nhà đất
    (
        "nha-dat",
        "gia",
        "Giá mua bán ghi trong hợp đồng công chứng. Ghi thấp hơn giá thật là khai sai thuế.",
        "Mua bán căn hộ 3 tỷ đồng: ghi 3.000.000.000.",
    ),
    (
        "nha-dat",
        "bang",
        "Lấy giá mỗi mét vuông ở bảng giá đất của tỉnh nhân diện tích, cộng giá trị nhà nếu có.",
        "Đất 60 m², bảng giá 30 triệu đồng mỗi mét vuông: ghi 1.800.000.000.",
    ),
    (
        "nha-dat",
        "co",
        "Chọn theo thứ được mua bán, ghi ở giấy chứng nhận.",
        "Mua lô đất trống: chọn Chỉ có đất.",
    ),
    (
        "nha-dat",
        "mien",
        "Hai trường hợp miễn thuế hay gặp. Không chắc thì chọn Không để biết mức cao nhất.",
        "Mẹ bán nhà cho con ruột: chọn mục thứ hai.",
    ),
    (
        "nha-dat",
        "than",
        "Quan hệ giữa người cho hoặc người để lại di sản với người nhận.",
        "Cha tặng đất cho con gái: chọn mục đầu.",
    ),
    // Hộ kinh doanh, cho thuê
    (
        "ho-kinh-doanh",
        "nam",
        "Chọn năm có doanh thu cần tính. Từ năm 2027, doanh thu đến 10 tỷ đồng được chọn tính thuế theo doanh thu; năm 2026 chỉ đến 3 tỷ đồng.",
        "Tính cho tiền bán hàng của năm 2027: chọn 2027.",
    ),
    (
        "ho-kinh-doanh",
        "hh",
        "Tổng tiền bán hàng cả năm, chưa trừ tiền vốn. Gồm cả bán tại chỗ và bán trên mạng.",
        "Mỗi tháng bán 150 triệu đồng: ghi 1.800.000.000.",
    ),
    (
        "ho-kinh-doanh",
        "dv",
        "Tổng tiền công, tiền dịch vụ thu của khách cả năm, chưa trừ chi phí.",
        "Tiệm tóc thu 60 triệu đồng mỗi tháng: ghi 720.000.000.",
    ),
    (
        "ho-kinh-doanh",
        "sx",
        "Tổng tiền thu cả năm của quán ăn, xưởng sản xuất, xe chở khách, chở hàng.",
        "Quán phở thu 5 triệu đồng mỗi ngày, bán 300 ngày: ghi 1.500.000.000.",
    ),
    (
        "ho-kinh-doanh",
        "so",
        "Tổng tiền thu cả năm từ nội dung số hoặc cho thuê tài sản không phải nhà đất.",
        "Kênh video thu 100 triệu đồng mỗi tháng: ghi 1.200.000.000.",
    ),
    (
        "ho-kinh-doanh",
        "kh",
        "Doanh thu cả năm của việc kinh doanh không thuộc bốn ô trên. Không có thì để trống.",
        "Thu thêm 200 triệu đồng từ hoạt động khác: ghi 200.000.000.",
    ),
    (
        "ho-kinh-doanh",
        "cp",
        "Tiền nhập hàng, thuê mặt bằng, lương nhân viên, điện nước trong năm.",
        "Nhập hàng 1,5 tỷ đồng, thuê mặt bằng 240 triệu đồng: ghi 1.740.000.000.",
    ),
    (
        "ho-kinh-doanh",
        "giam",
        "Phần lớn hàng hóa, dịch vụ được giảm. Viễn thông, tài chính, ngân hàng, bất động sản, kim loại, khoáng sản và hàng chịu thuế tiêu thụ đặc biệt thì không; riêng than và xăng vẫn được giảm.",
        "Bán quần áo trong năm 2026: đánh dấu.",
    ),
    (
        "ho-kinh-doanh",
        "tt",
        "Ghi tổng tiền thuê nhận trong năm, kể cả tiền khách trả trước cho năm đó.",
        "Cho thuê hai căn, mỗi căn 50 triệu đồng một tháng: ghi 1.200.000.000.",
    ),
    // Án phí
    (
        "an-phi",
        "loai",
        "Chọn theo điều đang tranh chấp. Mỗi loại có bảng mức án phí riêng.",
        "Đòi bạn trả khoản vay 500 triệu đồng: chọn Dân sự.",
    ),
    (
        "an-phi",
        "gia",
        "Tổng số tiền hoặc giá trị tài sản mà hai bên đang tranh chấp.",
        "Đòi nợ gốc 450 triệu đồng và lãi 50 triệu đồng: ghi 500.000.000.",
    ),
    (
        "an-phi",
        "duoc",
        "Phần yêu cầu của nguyên đơn mà Tòa án đồng ý. Chưa xử thì ghi số dự đoán để xem trước.",
        "Đòi 500 triệu đồng, Tòa án buộc trả 300 triệu đồng: ghi 300.000.000.",
    ),
    (
        "an-phi",
        "rg",
        "Đánh dấu khi Tòa án đã có quyết định giải quyết vụ án theo thủ tục rút gọn.",
        "Vụ đòi nợ có giấy vay rõ ràng, Tòa án ra quyết định rút gọn: đánh dấu.",
    ),
];

/// Cách điền và ví dụ của một ô.
pub(super) fn cua(khoa: &str, k: &str) -> Option<(&'static str, &'static str)> {
    CHU.iter()
        .find(|c| c.0 == khoa && c.1 == k)
        .map(|c| (c.2, c.3))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn khong_trung_o() {
        for (i, a) in CHU.iter().enumerate() {
            assert!(
                !CHU[..i].iter().any(|b| (a.0, a.1) == (b.0, b.1)),
                "{} {}",
                a.0,
                a.1
            );
        }
    }
}
