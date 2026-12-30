//! Trang "Về QLaw": kể bằng lời dễ hiểu kho có gì, máy tìm chạy ra sao và khác gì trang tìm luật khác.
//!
//! Số văn bản, số điều, số điều ước và ngày dữ liệu lấy từ kho đang mở. Số đo máy tìm là hằng số
//! bên dưới, chép từ bảng "Số đo máy tìm" của docs/TRANG_THAI.md. Không ghi tên máy, tên mô hình
//! nội bộ hay địa chỉ mạng ở đây.

use std::fmt::Write;

use super::html::{
    esc, layout, Page, ICON_CAN, ICON_DIA_CAU, ICON_KHIEN, ICON_LICH, ICON_VB, REPO,
};
use super::{ban_dich, bien_bao, giao_thong, tinh, tra_bang, App};
use crate::build::{fmt_num, vn_datetime};

pub const DUONG: &str = "/ve-qlaw";

/// Ngày đo và bản được đo. Đổi bảng trong docs/TRANG_THAI.md thì đổi các hằng số này; test
/// `ve_qlaw_khop_so_do` báo khi hai nơi lệch nhau.
pub const NGAY_DO: &str = "24/12/2026";
pub const BAN_DO: &str = "0.1.13";
/// Số câu của bộ câu hỏi có đáp án, và của phần gõ không dấu.
pub const SO_CAU: u32 = 115;
pub const SO_CAU_KHONG_DAU: u32 = 111;
/// Văn bản đúng trong 3 kết quả đầu: có và không có tìm theo nghĩa.
pub const VB_DUNG: u32 = 108;
pub const VB_DUNG_TAT_NGHIA: u32 = 83;
/// Điều đúng trong 3 điều đầu của danh sách thường.
pub const DIEU_DUNG: u32 = 83;
pub const KHONG_DAU_DUNG: u32 = 99;
/// Khối "AI chọn": có điều đúng, và điều đúng đứng đầu.
pub const AI_DUNG: u32 = 104;
pub const AI_DUNG_DAU: u32 = 86;
/// Hỏi bằng tiếng Anh, tiếng Nhật: số câu đúng trên `SO_CAU_NGOAI`, đo ở bản `BAN_DO_NGOAI`.
pub const BAN_DO_NGOAI: &str = "0.1.11";
pub const AI_DUNG_EN: u32 = 18;
pub const AI_DUNG_JA: u32 = 16;
pub const SO_CAU_NGOAI: u32 = 30;

macro_rules! ic {
    ($body:literal) => {
        concat!(
            r#"<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">"#,
            $body,
            "</svg>"
        )
    };
}
const ICON_SACH: &str =
    ic!(r#"<path d="M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3zM9 9h6M9 13h6"/>"#);
const ICON_QUET: &str = ic!(r#"<path d="M4 8V5h3M17 5h3v3M20 16v3h-3M7 19H4v-3M7 12h10"/>"#);
const ICON_NOI: &str = ic!(
    r#"<circle cx="6" cy="6" r="2.5"/><circle cx="18" cy="12" r="2.5"/><circle cx="6" cy="18" r="2.5"/><path d="M8.3 7.2 15.7 10.800M15.7 13.2 8.3 16.800"/>"#
);
const ICON_KHOA: &str =
    ic!(r#"<rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>"#);

/// Vòng năm chặng ở đầu trang. Chữ trên vòng lặp lại tên năm chặng bên dưới nên ẩn với trình đọc màn hình.
const VONG: &str = r#"<div class="ve-vong" role="img" aria-label="Năm chặng của một lượt tìm: thêm dấu, tìm theo từ, tìm theo nghĩa, AI đọc kỹ, trả về kèm nguồn">
<svg viewBox="0 0 460 460" aria-hidden="true">
<circle class="r2" cx="230" cy="230" r="208"/>
<circle class="r1" cx="230" cy="230" r="170" pathLength="1" transform="rotate(-90 230 230)"/>
<circle class="tam" cx="230" cy="230" r="54"/>
<g class="vcan" transform="translate(194 194) scale(3)"><path d="M12 5v15M8 20h8"/><circle cx="12" cy="4" r="1"/><path d="M5 7h14"/><path d="M5 7 2.5 13h5zM2.5 13a2.5 2.5 0 0 0 5 0"/><path d="M19 7l-2.5 6h5zM16.5 13a2.5 2.5 0 0 0 5 0"/></g>
<g class="hat"><circle cx="230" cy="60" r="5"/><circle cx="212" cy="61" r="3" opacity=".55"/><circle cx="196" cy="63.500" r="2" opacity=".3"/></g>
<g class="nut"><circle cx="230" cy="60" r="15"/><text x="230" y="60">1</text></g>
<g class="nut"><circle cx="391.7" cy="177.500" r="15"/><text x="391.7" y="177.500">2</text></g>
<g class="nut"><circle cx="329.9" cy="367.500" r="15"/><text x="329.9" y="367.500">3</text></g>
<g class="nut"><circle cx="130.1" cy="367.500" r="15"/><text x="130.1" y="367.500">4</text></g>
<g class="nut"><circle cx="68.3" cy="177.500" r="15"/><text x="68.3" y="177.500">5</text></g>
</svg>
<ol aria-hidden="true"><li style="left:50%;top:23.500%">Thêm dấu</li><li style="left:74.500%;top:42%">Tìm theo từ</li><li style="left:66%;top:71%">Tìm theo nghĩa</li><li style="left:33%;top:71%">AI đọc kỹ</li><li style="left:25.500%;top:42%">Kèm nguồn</li></ol>
</div>"#;

/// Hình minh họa "tìm theo nghĩa": câu hỏi nằm gần một nhóm điều cùng ý.
const HINH_NGHIA: &str = r#"<svg class="ve-nghia" viewBox="0 0 360 200" role="img" aria-label="Câu hỏi nằm gần một nhóm điều luật cùng nghĩa">
<g class="nd"><circle cx="34" cy="40" r="4"/><circle cx="62" cy="72" r="4"/><circle cx="48" cy="130" r="4"/><circle cx="92" cy="162" r="4"/><circle cx="118" cy="38" r="4"/><circle cx="140" cy="96" r="4"/><circle cx="158" cy="168" r="4"/><circle cx="96" cy="104" r="4"/><circle cx="312" cy="36" r="4"/><circle cx="336" cy="88" r="4"/><circle cx="300" cy="164" r="4"/><circle cx="330" cy="140" r="4"/><circle cx="188" cy="30" r="4"/><circle cx="24" cy="176" r="4"/><circle cx="270" cy="24" r="4"/></g>
<g class="nl"><path pathLength="1" d="M236 104 216 78"/><path pathLength="1" d="M236 104 262 76"/><path pathLength="1" d="M236 104 270 122"/><path pathLength="1" d="M236 104 214 134"/><path pathLength="1" d="M236 104 244 146"/></g>
<g class="ng"><circle cx="216" cy="78" r="5"/><circle cx="262" cy="76" r="5"/><circle cx="270" cy="122" r="5"/><circle cx="214" cy="134" r="5"/><circle cx="244" cy="146" r="5"/></g>
<circle class="nh2" cx="236" cy="104" r="7"/>
</svg>"#;

/// Phần trăm (một chữ số lẻ) cho thanh dưới mỗi số đo.
fn phan_tram(dung: u32, tong: u32) -> String {
    format!("{:.1}", f64::from(dung) * 100.0 / f64::from(tong.max(1)))
}

/// Một ô số đo: số lớn, mẫu số, lời giải thích và thanh tỷ lệ.
fn o_do(s: &mut String, dung: u32, tong: u32, loi: &str) {
    let _ = write!(
        s,
        r#"<li><div class="ve-so num">{dung}<small>trên {tong} câu</small></div><p>{loi}</p><i style="--w:{}%"></i></li>"#,
        phan_tram(dung, tong)
    );
}

/// Một chặng trong khung năm chặng: lời giải thích bên trái, ví dụ bên phải.
fn chang(s: &mut String, n: u8, tieu_de: &str, loi: &str, nhan: &str, mau: &str) {
    let _ = write!(
        s,
        r#"<div class="ve-pane" id="chang-{n}"><div><h3>{tieu_de}</h3>{loi}</div><div class="ve-mau"><span class="nh">{nhan}</span>{mau}</div></div>"#
    );
}

pub fn trang(app: &App) -> String {
    let b = &app.base;
    let asof = app
        .as_of
        .map(|t| vn_datetime(&t).split(' ').next().unwrap_or("").to_string())
        .unwrap_or_else(|| "chưa xác định".into());
    let nvb = fmt_num(app.catalog.len());
    let nd = fmt_num(app.catalog.iter().map(|c| c.so_dieu).sum());
    let ndu = fmt_num(app.quoc_te.len());

    let hero = format!(
        r##"<section class="hero ve-hero"><div class="wrap"><div class="ht">
<p class="ve-eye">Về QLaw</p>
<h1><span>Hỏi bằng lời thường.</span><span>Tìm ra điều luật liên quan.</span></h1>
<p class="lede">QLaw là trang tra cứu văn bản pháp luật Việt Nam do một cá nhân làm: miễn phí, không cần tài khoản, không quảng cáo. Trang này cho biết kho có gì, máy tìm chạy ra sao và khác gì so với các trang tìm luật khác.</p>
<p class="ve-cta"><a class="a1" href="#nam-chang">Xem máy tìm chạy thế nào</a><a class="a2" href="#so-sanh">So với trang khác</a></p>
<ul class="asof num"><li>{ICON_VB}<b>{nvb}</b>văn bản</li><li>{ICON_CAN}<b>{nd}</b>điều đã tách</li><li>{ICON_DIA_CAU}<b>{ndu}</b>điều ước quốc tế</li><li>{ICON_LICH}<b>{asof}</b>dữ liệu tổng hợp đến ngày</li></ul>
</div><div class="vis">{VONG}</div></div></section>"##
    );

    let mut s = String::with_capacity(24 * 1024);
    s.push_str(
        r##"<div class="ve-body"><nav class="ve-toc" aria-label="Trên trang này"><p>Trên trang này</p><a href="#nam-chang">Năm chặng của một câu hỏi</a><a href="#kho">Kho được dựng thế nào</a><a href="#so-do">Đo được bao nhiêu</a><a href="#so-sanh">So với trang khác</a><a href="#con-gi">Ngoài tìm kiếm còn gì</a><a href="#loi-dan">Lời dặn</a></nav><div>
<section class="ve-sec" id="nam-chang"><h2>Một câu hỏi đi qua năm chặng</h2>
<p class="ve-sub">Lấy ví dụ một câu gõ vội, không dấu, hỏi về việc bị công ty nợ lương. Mỗi chặng dưới đây cho thấy máy làm gì với câu này.</p>
<div class="ve-chang"><ol class="ve-tabs">
<li><a href="#chang-1"><b>1</b><span>Thêm dấu</span><small>hiểu cả chữ viết tắt</small></a></li>
<li><a href="#chang-2"><b>2</b><span>Tìm theo từ</span><small>khớp từng chữ, rất nhanh</small></a></li>
<li><a href="#chang-3"><b>3</b><span>Tìm theo nghĩa</span><small>khác chữ vẫn ra</small></a></li>
<li><a href="#chang-4"><b>4</b><span>AI đọc kỹ</span><small>chọn các điều hợp nhất</small></a></li>
<li><a href="#chang-5"><b>5</b><span>Trả về kèm nguồn</span><small>ai cũng kiểm lại được</small></a></li>
</ol>"##,
    );
    chang(
        &mut s,
        1,
        "Thêm dấu cho câu gõ vội",
        &format!(
            r#"<p>Nhiều người gõ không dấu, nhất là trên điện thoại. Máy thêm dấu trước khi tìm, dựa trên thống kê các cặp chữ hay đi liền nhau trong chính kho luật. Chữ viết tắt quen như “tncn”, “bhxh” cũng được viết đủ ra.</p><p>Trang luôn ghi rõ “Đã thêm dấu” kèm câu đã sửa, để người tìm biết máy hiểu câu thế nào.</p><ul class="kt"><li><b>Kỹ thuật</b> bảng thống kê cặp âm tiết dựng từ kho</li><li><b>Đo được</b> {KHONG_DAU_DUNG}/{SO_CAU_KHONG_DAU} câu không dấu ra đúng văn bản</li></ul>"#
        ),
        "Ví dụ",
        r#"<div class="ve-go" translate="no"><div class="o">bi cong ty no luong thi lam gi</div><span class="mt" aria-hidden="true">↓</span><div class="o">b<mark>ị</mark> c<mark>ô</mark>ng ty n<mark>ợ</mark> l<mark>ươ</mark>ng th<mark>ì</mark> l<mark>à</mark>m g<mark>ì</mark></div><div class="o">thue tncn → thu<mark>ế</mark> <mark>thu nhập cá nhân</mark></div></div>"#,
    );
    chang(
        &mut s,
        2,
        "Tìm theo từ: khớp từng chữ trong mọi điều",
        r#"<p>Kho được tách sẵn thành từng điều, nên máy so câu hỏi với từng điều chứ không chỉ với tên văn bản. Từ đứng liền nhau đúng thứ tự, từ nằm ngay trong tên điều và văn bản còn hiệu lực được xếp trên.</p><p>Cách nói đời thường được tìm thêm theo cách viết của luật. Từ chỉ để hỏi như “làm gì”, “thế nào” thì không bắt buộc phải có.</p><ul class="kt"><li><b>Kỹ thuật</b> Tantivy, thư viện tìm toàn văn viết bằng Rust</li><li><b>Đo được</b> một lượt tìm khoảng 0,2 giây</li></ul>"#,
        "Máy tìm những gì",
        r#"<div class="ve-chip" translate="no"><span class="cq">công ty nợ lương</span><span class="cp">kỳ hạn trả lương</span><span class="cp">nguyên tắc trả lương</span><span class="cp">trả lương đúng hạn</span><span class="cx">thì</span><span class="cx">làm gì</span></div><p class="ve-ghi">Viền đỏ là chữ người tìm gõ. Viền vàng là cách viết trong văn bản mà máy tìm thêm. Chữ gạch là từ hỏi, không bắt buộc.</p>"#,
    );
    chang(
        &mut s,
        3,
        "Tìm theo nghĩa: khác chữ vẫn ra",
        &format!(
            r#"<p>Câu hỏi thường ngày hay dùng từ khác với từ trong luật. Một mô hình AI nhỏ đổi mỗi điều luật và mỗi câu hỏi thành một dãy 384 con số nói lên ý của nó. Câu nào gần nghĩa thì dãy số gần nhau.</p><p>Nhờ vậy câu như “bị công ty đuổi việc vô cớ” hay “hàng xóm lấn đất” vẫn ra điều luật viết bằng chữ khác hẳn. Kết quả theo nghĩa được trộn với kết quả theo từ.</p><p>Kho còn có hơn 5.000 câu hỏi thường gặp gắn sẵn vào điều luật, phần lớn do máy soạn. Câu đang hỏi gần giống câu nào thì điều gắn với câu đó được xét trước.</p><ul class="kt"><li><b>Kỹ thuật</b> mô hình nhúng đa ngữ, chạy bằng CPU</li><li><b>Đo được</b> đúng văn bản tăng từ {VB_DUNG_TAT_NGHIA} lên {VB_DUNG} trên {SO_CAU} câu</li></ul>"#
        ),
        "Hình dung: mỗi chấm là một điều luật, chấm đỏ là câu hỏi",
        HINH_NGHIA,
    );
    chang(
        &mut s,
        4,
        "AI đọc kỹ và chọn các điều hợp nhất",
        &format!(
            r#"<p>Một mô hình lớn hơn đọc lại khoảng 30 điều đứng đầu và tối đa 10 điều có câu hỏi gắn sẵn gần nghĩa, chấm từng điều với câu hỏi rồi đưa các điều hợp nhất lên khối “AI chọn” ở đầu trang. Việc này mất vài giây nên trang hiện kết quả nhanh trước, khối AI điền vào sau.</p><p><b>AI ở bước này chỉ sắp xếp các điều có sẵn trong kho, không tự viết câu trả lời.</b> Vì vậy nó không bịa ra điều luật. Đổi lại, người tìm phải tự đọc điều được chọn.</p><p>Riêng một số câu hay gặp có thẻ “Trả lời nhanh”. Thẻ do AI tổng hợp từ trước, chủ trang duyệt rồi mới đăng, luôn dẫn điều luật để kiểm lại. Luật làm căn cứ thay đổi thì thẻ tạm ẩn tới khi soát xong.</p><ul class="kt"><li><b>Kỹ thuật</b> mô hình xếp lại (reranker) cho tiếng Việt</li><li><b>Đo được</b> có điều đúng ở {AI_DUNG}/{SO_CAU} câu, đứng đầu ở {AI_DUNG_DAU} câu</li></ul>"#
        ),
        "Minh họa cách chấm điểm",
        r#"<ol class="ve-diem" lang="vi"><li class="c" style="--w:96%"><span>Điều 97. Kỳ hạn trả lương</span><i></i></li><li class="c" style="--w:91%"><span>Điều 94. Nguyên tắc trả lương</span><i></i></li><li class="c" style="--w:84%"><span>Điều 35. Quyền đơn phương chấm dứt hợp đồng</span><i></i></li><li style="--w:41%"><span>Điều 96. Hình thức trả lương</span><i></i></li><li style="--w:22%"><span>Điều 102. Khấu trừ tiền lương</span><i></i></li></ol>"#,
    );
    chang(
        &mut s,
        5,
        "Trả về đúng điều, kèm nguồn để kiểm",
        r#"<p>Mỗi kết quả dẫn thẳng tới điều, khoản trong văn bản, ghi tình trạng hiệu lực và văn bản nào đã sửa, thay nó.</p><p>Mỗi văn bản có một Phiếu nguồn: lấy từ trang nào, tải ngày nào, kèm mã SHA-256 của file gốc. Mã này như dấu vân tay của file: ai tải bản gốc về cũng tính lại được và so xem QLaw có giữ đúng bản đó không.</p><ul class="kt"><li><b>Kỹ thuật</b> giữ file gốc, mã băm SHA-256</li><li><b>Nguồn</b> Công báo, Hệ thống văn bản Chính phủ, CSDL quốc gia về pháp luật</li></ul>"#,
        "Một kết quả trông thế này",
        r#"<div class="ve-kq"><h4 lang="vi">Điều 97. Kỳ hạn trả lương</h4><p><span lang="vi">Bộ luật Lao động 45/2019/QH14</span><span class="ve-tt">Còn hiệu lực</span></p><div class="ve-trich" lang="vi">4. Trường hợp vì lý do bất khả kháng mà người sử dụng lao động đã tìm mọi biện pháp khắc phục nhưng không thể trả lương đúng hạn thì không được chậm quá 30 ngày; ...</div><dl><dt>Nguồn</dt><dd>Công báo điện tử</dd><dt>Mã đối chiếu</dt><dd>SHA-256 của file gốc</dd></dl></div>"#,
    );
    s.push_str("</div></section>\n");

    // Kho.
    let rieng_tu = if app.nhat_ky.duong().is_some() {
        " Câu tìm không ra kết quả được ghi lại để sửa máy tìm, không kèm địa chỉ IP."
    } else {
        ""
    };
    let so_ghi = if app.tai_khoan.is_some() {
        "Tra cứu không cần tài khoản, không quảng cáo. Khách thì sổ ghi nằm trong trình duyệt; đăng nhập thì sổ nằm trên máy chủ của trang, tải về và xóa hết được."
    } else {
        "Không tài khoản, không quảng cáo. Sổ ghi nằm trong trình duyệt của người dùng."
    };
    let _ = write!(
        s,
        r#"<section class="ve-sec" id="kho"><h2>Kho được dựng thế nào</h2>
<p class="ve-sub">Trước khi có câu hỏi nào, văn bản đã đi qua mấy bước này.</p>
<div class="ve-grid">
<article class="ve-card">{ICON_VB}<h3>Tự thu văn bản mới mỗi đêm</h3><p>Mỗi đêm chương trình tự ghé Công báo và Hệ thống văn bản Chính phủ. Mỗi tuần ghé thêm bản sao công khai của CSDL quốc gia về pháp luật, cổng điều ước của Bộ Ngoại giao và trang án lệ của Tòa án nhân dân tối cao. Trang nào chặn máy tự động thì không vượt.</p></article>
<article class="ve-card">{ICON_KHIEN}<h3>Giữ nguyên bản gốc</h3><p>File Word, PDF tải về được giữ nguyên, ghi <b>ngày tải</b> và <b>mã SHA-256</b>. Chữ trên trang là trích từ file đó, không gõ lại bằng tay.</p></article>
<article class="ve-card">{ICON_SACH}<h3>Tách tới từng điều, khoản</h3><p>Mỗi văn bản được tách theo chương, mục, điều, khoản, điểm. Nhờ vậy tìm ra đúng điều và gửi được đường dẫn tới đúng khoản. Bảng biểu giữ dạng bảng, tra được theo dòng.</p></article>
<article class="ve-card">{ICON_QUET}<h3>Bản scan thì đọc bằng máy, có cảnh báo</h3><p>Văn bản chỉ có bản chụp được nhận dạng chữ (OCR). Trang ghi rõ đây là chữ máy đọc, có thể sai, và kèm ảnh trang gốc cho các bảng.</p></article>
<article class="ve-card">{ICON_NOI}<h3>Nối các văn bản với nhau</h3><p>Luật nào sửa, thay, hướng dẫn luật nào đều được nối lại. Từ đó có nhãn <b>còn hiệu lực</b>, <b>hết hiệu lực</b>, sơ đồ quan hệ và trang “Thay đổi gì?” đặt điều cũ cạnh điều mới.</p></article>
<article class="ve-card">{ICON_KHOA}<h3>Không theo dõi người dùng</h3><p>{so_ghi} Câu hỏi được xử lý trên máy chủ của trang, <b>không gửi cho dịch vụ AI bên ngoài</b>.{rieng_tu}</p></article>
</div>
<dl class="ve-may">
<div><dt>Rust<small>ngôn ngữ lập trình</small></dt><dd>Cả trang là một chương trình duy nhất, ít tốn bộ nhớ, chạy bền trên máy nhỏ.</dd></div>
<div><dt>Tantivy<small>máy tìm theo từ</small></dt><dd>Làm mục lục cho mọi điều để tìm trong vài phần mười giây.</dd></div>
<div><dt>Mô hình nhúng<small>tìm theo nghĩa</small></dt><dd>Đổi câu chữ thành dãy số để so nghĩa. Chạy bằng CPU, không cần card đồ họa.</dd></div>
<div><dt>Mô hình xếp lại<small>AI đọc kỹ</small></dt><dd>Đọc từng điều cùng câu hỏi và cho điểm. Chậm hơn nên có hàng chờ riêng.</dd></div>
<div><dt>HTML dựng ở máy chủ<small>giao diện</small></dt><dd>Trang nhẹ, mở nhanh trên điện thoại, tắt JavaScript vẫn đọc và tìm được.</dd></div>
<div><dt>Mã nguồn mở<small>Apache-2.0</small></dt><dd>Toàn bộ mã và cách đo nằm trên <a href="{REPO}" rel="noopener">GitHub</a>, ai cũng xem và kiểm lại được.</dd></div>
</dl></section>
"#
    );

    // Số đo.
    let _ = write!(
        s,
        r#"<section class="ve-sec" id="so-do"><h2>Đo được bao nhiêu</h2>
<p class="ve-sub">Số đo ngày {NGAY_DO} trên bản {BAN_DO}, với bộ câu hỏi có sẵn đáp án.</p><ul class="ve-do">"#
    );
    o_do(
        &mut s,
        VB_DUNG,
        SO_CAU,
        "Văn bản đúng nằm trong 3 kết quả đầu.",
    );
    o_do(
        &mut s,
        AI_DUNG,
        SO_CAU,
        "Khối “AI chọn” đưa được điều đúng vào các điều được chọn.",
    );
    o_do(
        &mut s,
        KHONG_DAU_DUNG,
        SO_CAU_KHONG_DAU,
        "Câu gõ không dấu vẫn ra đúng văn bản.",
    );
    o_do(
        &mut s,
        AI_DUNG_EN,
        SO_CAU_NGOAI,
        &format!("Hỏi bằng tiếng Anh, AI chọn được điều đúng. Tiếng Nhật: {AI_DUNG_JA} trên {SO_CAU_NGOAI}. Hai số này đo ở bản {BAN_DO_NGOAI}."),
    );
    o_do(
        &mut s,
        DIEU_DUNG,
        SO_CAU,
        &format!("Khi chưa có AI chọn: điều đúng nằm trong 3 điều đầu của danh sách thường. AI chọn nâng con số này lên {AI_DUNG}."),
    );
    s.push_str(
        r#"<li><div class="ve-so num">0,2<small>giây</small></div><p>Thời gian một lượt tìm (trung vị). Khối AI hiện sau đó khoảng 3 đến 8 giây.</p></li></ul>
<p class="ve-chu">Các thông số của máy tìm được chỉnh trên chính bộ câu này, nên với câu hỏi mới kết quả có thể thấp hơn. Bộ câu hỏi và lệnh đo nằm trong mã nguồn.</p></section>
"#,
    );

    // So sánh. Cột thứ ba chỉ ghi "Trang khác", không nêu tên trang nào (chủ dự án quyết ngày 23/12/2026).
    let _ = write!(
        s,
        r#"<section class="ve-sec" id="so-sanh"><h2>So với các trang tìm luật khác</h2>
<p class="ve-sub">QLaw không thay được cổng của Nhà nước hay các trang lớn. Nó làm kỹ một việc: từ câu hỏi đời thường ra đúng điều luật, kèm nguồn kiểm được.</p>
<table class="ve-ss">
<thead><tr><th scope="col"><span class="vh">Tiêu chí</span></th><th scope="col" class="ql" translate="no">QLaw</th><th scope="col">Cổng của Nhà nước<small>vbpl.vn, Cổng Pháp luật quốc gia</small></th><th scope="col">Trang khác</th></tr></thead>
<tbody>
<tr><th scope="row">Giá trị pháp lý</th><td class="ql" data-c="QLaw">Không có. Trang cá nhân, chỉ để tra, cần đối chiếu bản gốc.</td><td data-c="Cổng của Nhà nước"><span class="hon">Nguồn chính thức.</span></td><td data-c="Trang khác">Không chính thức.</td></tr>
<tr><th scope="row">Phí và tài khoản</th><td class="ql" data-c="QLaw"><span class="hon">Miễn phí toàn bộ, không cần tài khoản.</span></td><td data-c="Cổng của Nhà nước">Tra cứu miễn phí.</td><td data-c="Trang khác">Thường có gói trả phí cho các mục như tra hiệu lực, văn bản liên quan, lược đồ, tải file.</td></tr>
<tr><th scope="row">Cách tìm</th><td class="ql" data-c="QLaw"><span class="hon">Theo từ, theo nghĩa, gõ không dấu, hỏi cả câu.</span> Trả về nguyên văn từng điều.</td><td data-c="Cổng của Nhà nước">vbpl.vn tìm theo từ trong toàn văn, tiêu đề, số ký hiệu; có tìm nâng cao.<sup>1</sup></td><td data-c="Trang khác">Tìm theo từ. Một số trang có thêm trợ lý AI hỏi đáp.</td></tr>
<tr><th scope="row">AI làm gì</th><td class="ql" data-c="QLaw">Chọn và xếp điều có sẵn, <span class="hon">không viết câu trả lời lúc người dùng hỏi.</span> Một số câu hay gặp có thẻ trả lời soạn trước, đã duyệt, kèm điều luật.</td><td data-c="Cổng của Nhà nước và trang khác" colspan="2">Một số nơi có trợ lý AI viết sẵn câu trả lời.<sup>2</sup> <span class="hon">Tiện hơn</span>, nhưng câu trả lời do máy viết nên vẫn cần kiểm lại với văn bản.</td></tr>
<tr><th scope="row">Kiểm nguồn</th><td class="ql" data-c="QLaw"><span class="hon">Phiếu nguồn cho từng văn bản: nơi lấy, ngày tải, mã SHA-256 của file gốc.</span></td><td data-c="Cổng của Nhà nước">Chính là nguồn gốc.</td><td data-c="Trang khác">Tùy trang.</td></tr>
<tr><th scope="row">Kho văn bản</th><td class="ql" data-c="QLaw">{nvb} văn bản của trung ương và {ndu} điều ước. Chưa có văn bản của tỉnh, thành phố; công văn rất ít.</td><td data-c="Cổng của Nhà nước"><span class="hon">Kho của Nhà nước, là nơi QLaw lấy dữ liệu.</span></td><td data-c="Trang khác"><span class="hon">Thường lớn hơn nhiều lần</span>, có công văn, bản tiếng Anh, bài phân tích.</td></tr>
<tr><th scope="row">Người hỗ trợ</th><td class="ql" data-c="QLaw">Không có. Một người làm.</td><td data-c="Cổng của Nhà nước">Có kênh tiếp nhận phản ánh, kiến nghị.<sup>2</sup></td><td data-c="Trang khác"><span class="hon">Một số gói trả phí có kèm luật sư tư vấn.</span></td></tr>
</tbody></table>
<p class="ve-nguon">Nguồn so sánh, xem ngày 23/12/2026. <sup>1</sup> Trang chủ <a href="https://vbpl.vn/" rel="noopener">vbpl.vn</a>. <sup>2</sup> Bài <a href="https://doanhnhan.baophapluat.vn/huong-dan-su-dung-cong-phap-luat-quoc-gia-83414.html" rel="noopener">hướng dẫn sử dụng Cổng Pháp luật quốc gia</a> của Báo Pháp luật Việt Nam (03/06/2025). Cột “Trang khác” là nhận xét chung, không nói về một trang cụ thể.</p></section>
"#
    );

    // Các công cụ khác: chỉ dẫn tới phần kho này đang có.
    s.push_str(
        r#"<section class="ve-sec" id="con-gi"><h2>Ngoài tìm kiếm còn gì</h2>
<p class="ve-sub">Các công cụ nhỏ dựng trên cùng một kho, đều dẫn về điều luật làm căn cứ.</p><div class="tinh-l">"#,
    );
    let mut o = |co: bool, duong: &str, ten: &str, loi: &str| {
        if co {
            let _ = write!(
                s,
                r#"<a href="{b}{duong}"><b>{ten}</b><small>{loi}</small></a>"#
            );
        }
    };
    o(
        true,
        "/thay-doi",
        "Thay đổi gì?",
        "điều cũ đặt cạnh điều mới",
    );
    o(
        app.muc_phat.is_some(),
        giao_thong::DUONG,
        "Mức phạt giao thông",
        "theo lỗi và loại xe",
    );
    o(
        app.bien_bao.is_some(),
        bien_bao::DUONG,
        "Biển báo, vạch kẻ đường",
        "tra bằng hình",
    );
    o(
        true,
        tra_bang::DUONG,
        "Tra bảng",
        "lương tối thiểu, thuế suất, hóa chất",
    );
    o(
        true,
        tinh::DUONG,
        "Công cụ tính",
        "lương hưu, thuế, làm thêm giờ, thai sản, nhà đất",
    );
    o(
        true,
        "/quoc-te",
        "Luật quốc tế",
        "điều ước Việt Nam tham gia",
    );
    o(
        app.nhat.is_some(),
        "/luat-nhat",
        "Luật Nhật cho người Việt",
        "lao động, cư trú, bảo hiểm",
    );
    o(
        !app.ban_dich.is_empty(),
        ban_dich::DUONG,
        "English, 日本語",
        "giao diện và bản dịch tham khảo",
    );
    o(true, "/tong-hop", "Tổng hợp", "kho có gì, mới thêm gì");
    o(
        true,
        "/huong-dan",
        "Hướng dẫn sử dụng",
        "tìm, đọc, kiểm nguồn, Sổ ghi",
    );
    let _ = write!(
        s,
        r#"</div></section>
<section class="ve-sec" id="loi-dan"><div class="ve-loi"><div><h2>Dùng QLaw để tìm cho nhanh, dùng bản gốc để làm căn cứ</h2><p>QLaw là trang tra cứu cá nhân, không phải cổng thông tin của Nhà nước và không thay cho luật sư. Nội dung được trích tự động. Khi cần căn cứ pháp lý, hãy mở Phiếu nguồn và đối chiếu với bản gốc.</p></div>
<form action="{b}/tim" method="get" role="search" aria-label="Thử tìm một câu"><input type="search" name="q" required placeholder="Thử hỏi: {vd}" aria-label="Câu hỏi" autocomplete="off"><button>Tìm</button></form></div></section>
</div></div>"#,
        vd = esc("nghỉ thai sản được bao nhiêu tháng")
    );

    layout(
        app,
        Page {
            title: "Về QLaw",
            q: "",
            cur: "ve-qlaw",
            hero: Some(hero),
            body: s,
            desc: "QLaw tìm điều luật thế nào, kho được dựng ra sao, đo được bao nhiêu và khác gì so với các trang tìm luật khác.".into(),
            canon: Some(DUONG.into()),
        },
    )
}
