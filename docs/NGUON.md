# Nguồn dữ liệu

Trang này liệt kê các nguồn văn bản pháp luật công khai đã thử và cách kho dùng từng nguồn. Lần kiểm gần nhất là 22/12/2026, từ máy chủ đám mây ngoài Việt Nam, với công cụ tự giới thiệu là `luat-kb-crawler`. Nguồn nào chặn yêu cầu tự động thì kho không tìm cách vượt.

## Nguồn đang dùng

| Nguồn | Lấy gì | Lệnh | Nhịp |
|---|---|---|---|
| Công báo, <https://congbao.chinhphu.vn> | Văn bản quy phạm có file `.docx`, `.pdf`; văn bản hợp nhất của Văn phòng Quốc hội | `luat crawl` | Hằng ngày |
| Hệ thống văn bản Chính phủ, <https://vanban.chinhphu.vn> | Văn bản của Quốc hội, Chính phủ, Thủ tướng, bộ, ngành; đăng sớm hơn Công báo khoảng hai tuần | `luat vanban` | Hằng ngày |
| Hệ thống văn bản Chính phủ, mục chỉ đạo điều hành | Số hiệu, ngày, trích yếu, liên kết của công điện, thông báo, quyết định cá biệt | `luat dieu-hanh` | Hằng ngày |
| CSDL quốc gia về pháp luật (vbpl.vn), qua bản sao công khai [th1nhng0/vietnamese-legal-documents](https://huggingface.co/datasets/th1nhng0/vietnamese-legal-documents) | Tình trạng hiệu lực; toàn văn của văn bản trung ương mà hai nguồn trên không có | `luat vbpl` | Chủ nhật, khi bản sao đổi |
| Trang án lệ của Tòa án nhân dân tối cao, <https://anle.toaan.gov.vn> | Toàn bộ án lệ, trạng thái áp dụng | `luat an-le` | Chủ nhật |
| CSDL Điều ước quốc tế, <https://treaty.mofa.gov.vn> | Danh mục điều ước đa phương, song phương: ngày ký, ngày hiệu lực, tình trạng, liên kết; toàn văn (phần lớn là bản scan, có bản chỉ tiếng Anh) của nhóm ưu tiên: đa phương và song phương về thuế, tương trợ tư pháp, lao động, đầu tư, thương mại, thị thực... | `luat dieu-uoc --tai` | Chủ nhật |
| e-Gov 法令検索 (Cơ quan Số Nhật Bản), <https://laws.e-gov.go.jp> | Nguyên văn luật Nhật Bản, kho riêng, xem [LUAT_NHAT.md](LUAT_NHAT.md) | `luat nhat` | Chủ nhật |

## Nguồn vào được, chưa dùng

Các trang dưới đây trả lời bình thường. Phần lớn văn bản quy phạm của bộ, ngành đã có trong Công báo và vanban.chinhphu.vn; lợi ích thêm nằm ở văn bản hợp nhất, công văn hướng dẫn và văn bản địa phương.

| Nguồn | Có thể lấy | Lưu ý |
|---|---|---|
| Công báo, mục Văn bản hợp nhất | Văn bản hợp nhất của bộ, ngành (317 trang danh sách; kho mới lấy của Văn phòng Quốc hội) | Dùng ngay `luat crawl`, bỏ `--chi-gom` |
| Công báo TP. Hồ Chí Minh, <https://congbao.hochiminhcity.gov.vn> | Văn bản của HĐND, UBND thành phố | Cần thêm bộ đọc; mở phạm vi sang địa phương |
| Bộ Công Thương, Bộ Công an, Bộ Nông nghiệp và Môi trường, Bộ Khoa học và Công nghệ, Bộ Văn hóa, Thể thao và Du lịch, Bộ Xây dựng, Bộ Tư pháp, Ngân hàng Nhà nước | Văn bản và công văn hướng dẫn của ngành | `robots.txt` của moit.gov.vn cấm `/content/download/`, của mst.gov.vn cấm `/api/`, `/ajax/` |
| Tư liệu văn kiện Đảng, <https://tulieuvankien.dangcongsan.vn> | Danh mục văn bản của Đảng | `robots.txt` cấm tải file văn bản |
| Xây dựng chính sách, <https://xaydungchinhsach.chinhphu.vn> | Bài giải thích chính sách | Không phải văn bản quy phạm |

## Nguồn chặn hoặc không trả lời

| Nguồn | Kết quả 22/12/2026 |
|---|---|
| vbpl.vn; mục danh sách văn bản của phapluat.gov.vn; vksndtc.gov.vn | HTTP 403 |
| quochoi.vn, duthaoonline.quochoi.vn | Trang kiểm tra trình duyệt bằng JavaScript |
| gdt.gov.vn (Cục Thuế) | "Request Rejected" |
| phapdien.moj.gov.vn, congbobanan.toaan.gov.vn, dichvucong.gov.vn, moet.gov.vn, moh.gov.vn, moha.gov.vn, baohiemxahoi.gov.vn, customs.gov.vn, congbao.hanoi.gov.vn, vanban.hanoi.gov.vn | Máy chủ ngắt kết nối |
| csdl.dichvucong.gov.vn, thutuc.dichvucong.gov.vn | HTTP 503 |
| data.gov.vn, vanban.hochiminhcity.gov.vn | HTTP 502 |
| thuvienphapluat.vn | Chặn yêu cầu tự động. Chỉ nhập file người dùng tự tải (`luat nhap`) |

Nhóm ngắt kết nối có thể chỉ chặn địa chỉ ngoài Việt Nam. (Giả định cần xác nhận: thử lại từ máy nhà.)

## Bản sao vbpl.vn

Bộ dữ liệu do Thịnh Ngô tổng hợp từ vbpl.vn, giấy phép CC BY 4.0, bản đang dùng ghi trong `data/vbpl/nguon.json`. `luat vbpl` tải các tệp parquet đã công bố, không truy cập vbpl.vn.

- **Tình trạng hiệu lực** (`data/vbpl/tinh-trang.tsv`): khớp với kho theo số hiệu và ngày ban hành. vbpl.vn ghi "Hết hiệu lực toàn bộ" thì `luat build` ghi văn bản là hết hiệu lực. Nếu kho thấy văn bản đã bị thay thế mà vbpl.vn còn ghi "Còn hiệu lực" thì giữ kết quả của kho, vì văn bản thay thế có thể ra sau ngày chụp. vbpl.vn cũng có chỗ ghi sai, ví dụ Luật Bảo hiểm xã hội 41/2024/QH15 bị ghi hết hiệu lực từ 01/01/2026 dù còn được sửa đổi cuối năm 2026; văn bản được sửa đổi hoặc được hợp nhất sau ngày "hết hiệu lực" thì kho không theo vbpl.vn. Văn bản hợp nhất không có hiệu lực riêng: kho lấy tình trạng của văn bản gốc nêu ở câu đầu bản hợp nhất (`src/tinh_trang.rs`). Trang KB ghi riêng tình trạng của vbpl.vn kèm ngày chụp.
- **Toàn văn** (`raw/vbpl/`): chỉ nạp văn bản trung ương còn hiệu lực mà kho chưa có, hoặc kho có số hiệu nhưng chưa có nội dung. Bỏ văn bản quá ngắn, sai bảng mã hoặc nhảy số điều. Nhiều văn bản thiếu phụ lục đính kèm, nên trang KB có ghi chú đối chiếu bản gốc.
- **Quyết định** còn hiệu lực (khoảng 4.800 văn bản) chưa nạp để giữ bộ nhớ của máy nhà trong hạn mức. Cần thì chạy `luat vbpl --ep --loai "Quyết định"`.

Bản sao không cập nhật hằng ngày, vì vậy tình trạng của văn bản mới dựa vào điều khoản thi hành mà kho tự đọc. API chính thức của Bộ Tư pháp vẫn là hướng tốt nhất: Bộ có công bố tài liệu [mô tả API CSDLQG](https://www.moj.gov.vn/qt/tintuc/Lists/ChiDaoDieuHanh/Attachments/1931/PL%2001%20Phuong%20an%20trich%20xuat%20va%20mo%20ta%20API%20CSDLQG.doc), điều kiện cấp quyền hiện nay chưa rõ, cần hỏi Bộ.

## Độ phủ của Công báo (ghi nhận 13/12/2026)

Danh sách loại "Luật" trên Công báo đã đi hết (435 văn bản) nhưng thiếu nhiều năm: 2018 có 7 luật, 2019 có 7, 2021 không có. `luat thieu` cho thấy 181 số hiệu luật được viện dẫn mà kho chưa có, ví dụ 35/2018/QH14 (120 văn bản nhắc tới). Vậy Công báo không đủ làm nguồn duy nhất.

Nguồn bổ sung: Hệ thống văn bản Chính phủ, <https://vanban.chinhphu.vn> (Công báo cũng liên kết tới). Kiểm ngày 13/12/2026: HTTP 200, `robots.txt` cho phép mọi đường dẫn.

Ghi nhận khi đọc (bộ đọc `luat vanban`):

- Danh sách văn bản quy phạm: `/he-thong-van-ban?classid=1&mode=1`, trang ASP.NET. Lọc cơ quan (Quốc hội mã 1, UBTVQH 163, Chủ tịch nước 169) và năm bằng POST kèm `__VIEWSTATE`; sang trang bằng `__doPostBack(grvDocument, Page$N)`, 50 dòng mỗi trang dù chọn 500.
- Trang văn bản: `/?pageid=27160&docid=<mã>&classid=1`, thuộc tính trong bảng `div.Content` (Số ký hiệu, Ngày ban hành dạng dd-mm-yyyy, Ngày có hiệu lực, Loại, Cơ quan, Người ký, Trích yếu), file ở `.rp-file a.view-file` (datafiles.chinhphu.vn).
- File: PDF (văn bản gần đây có lớp chữ; năm 2018–2021 nhiều bản là scan), văn bản cũ là `.doc` hoặc `.rtf`.
- Lần thu 13/12/2026: luật của Quốc hội 1992–2026, 228 văn bản mới (352 số hiệu đã có từ Công báo được bỏ qua), 0 lỗi, khoảng 620 yêu cầu HTTP. 32 file PDF scan được OCR. Trích yếu ghi "Bộ Luật" viết hoa chữ L, bộ lọc so không phân biệt hoa thường.
- Chất lượng OCR: đúng phần lớn chữ, sai rải rác dấu và số (vd. "QH!2" thay "QH12"); Bộ luật Lao động 45/2019/QH14 tách được 216/220 điều. Trang KB của văn bản OCR có cảnh báo.

## Ghi nhận khi đọc Công báo

- Trang danh sách: `/van-ban-dang-cong-bao/<loại>.htm`, trang tiếp theo `/<loại>/trang-N.htm`; tổng số trang nằm trong biến `totalPageSodo`.
- Trang văn bản: thuộc tính trong khối `.popup__detail--thuoctinh` (Loại, Số ký hiệu, Cơ quan, Ngày ban hành, Trích yếu, Người ký, Ngày hiệu lực, Công báo số).
- Toàn văn không có trong HTML; nằm trong file `.docx` / `.pdf`. Kiểm ngày 30/12/2026: trang dẫn tới `congbaocdn.chinhphu.vn`, tên file ở thuộc tính `data-file`; địa chỉ cũ `g7.cdnchinhphu.vn/api/download/stream` trả HTTP 503. Văn bản thu ngày 29 và 30/12/2026 bị thiếu file vì vậy, `luat bo-sung-pdf` đọc lại trang và lấy bù (tự chạy trong đợt Chủ nhật).
- File `.docx` của Công báo dùng dấu `\` trong tên mục zip (`word\document.xml`); bộ đọc đã xử lý.
- Văn bản trước khoảng năm 2020 thường chỉ có `.doc` (Word 97) hoặc chỉ có `.pdf`. Một số file `.doc` chứa ảnh scan, nặng tới gần 200 MB.
- Một số file của nguồn chỉ có trang đầu hoặc lệnh công bố, không có toàn văn; trang KB ghi chú để đối chiếu PDF.
- Một file đính kèm trả HTTP 404 (Văn bản hợp nhất 03/VBHN-VPQH năm 2023); công cụ ghi URL và giữ văn bản, không bỏ cả văn bản.

## Ghi nhận khi đọc CSDL Điều ước quốc tế

- Danh mục có những file mà máy chủ trả HTTP 404. Lượt Chủ nhật 27/12/2026 gặp 8 file: NB578, NB791, NB892, NB981, HB1399, HB4441, HB4588, HB5493. Công cụ ghi vào log "nguồn không còn file", tuần sau thử lại, không tính là lượt thu hỏng.
- Máy chủ gửi khoảng 0,5 MB/giây; file HB5784 nặng 66 MB nên mỗi file được chờ tối đa 10 phút.

## Chất lượng trích toàn văn (lần thu 13/12/2026)

| Đường trích | Số văn bản | Ghi chú |
|---|---|---|
| `.docx` gốc hoặc `.doc` chuyển qua LibreOffice | 731 có điều | Tốt nhất; đọc cả đánh số tự động của Word |
| PDF qua `pdftotext` | 268 có điều | Có thể dính số chú thích vào số điều / khoản (vd. "Điều 2423" là Điều 24 + chú thích 23) |
| Chưa có toàn văn | 38 | File nguồn chỉ có trang đầu hoặc PDF scan ảnh |

