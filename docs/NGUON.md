# Nguồn dữ liệu

Kiểm tra truy cập ngày 13/12/2026 từ môi trường thu thập (máy chủ đám mây, ngoài Việt Nam).

| Nguồn | Vai trò | Kết quả kiểm tra | Cách dùng |
|---|---|---|---|
| Công báo, <https://congbao.chinhphu.vn> | Văn bản đăng công báo, có file `.docx` và `.pdf` gốc; có loại "Văn bản hợp nhất" | HTTP 200, `robots.txt` cho phép mọi đường dẫn | Nguồn chính hiện tại |
| CSDL quốc gia về pháp luật, <https://vbpl.vn> | Nguồn đầy đủ nhất, có tình trạng hiệu lực, cấu trúc tới điều / khoản / điểm; vận hành bản mới từ 23/4/2026 | HTTP 403 kèm trang kiểm tra JavaScript chống bot | Chưa dùng |
| Bộ pháp điển, <https://phapdien.moj.gov.vn> | Pháp điển theo chủ đề | Máy chủ ngắt kết nối (connection reset) | Chưa dùng |

## Độ phủ của Công báo (ghi nhận 13/12/2026)

Danh sách loại "Luật" trên Công báo đã đi hết (435 văn bản) nhưng thiếu nhiều năm: 2018 có 7 luật, 2019 có 7, 2021 không có. `luat thieu` cho thấy 181 số hiệu luật được viện dẫn mà kho chưa có, ví dụ 35/2018/QH14 (120 văn bản nhắc tới). Vậy Công báo không đủ làm nguồn duy nhất.

Nguồn bổ sung: Hệ thống văn bản Chính phủ, <https://vanban.chinhphu.vn> (Công báo cũng liên kết tới). Kiểm ngày 13/12/2026: HTTP 200, `robots.txt` cho phép mọi đường dẫn.

Ghi nhận khi đọc (bộ đọc `luat vanban`):

- Danh sách văn bản quy phạm: `/he-thong-van-ban?classid=1&mode=1`, trang ASP.NET. Lọc cơ quan (Quốc hội mã 1, UBTVQH 163, Chủ tịch nước 169) và năm bằng POST kèm `__VIEWSTATE`; sang trang bằng `__doPostBack(grvDocument, Page$N)`, 50 dòng mỗi trang dù chọn 500.
- Trang văn bản: `/?pageid=27160&docid=<mã>&classid=1`, thuộc tính trong bảng `div.Content` (Số ký hiệu, Ngày ban hành dạng dd-mm-yyyy, Ngày có hiệu lực, Loại, Cơ quan, Người ký, Trích yếu), file ở `.rp-file a.view-file` (datafiles.chinhphu.vn).
- File: PDF (văn bản gần đây có lớp chữ; năm 2018–2021 nhiều bản là scan), văn bản cũ là `.doc` hoặc `.rtf`.
- Lần thu 13/12/2026: luật của Quốc hội 1992–2026, 228 văn bản mới (352 số hiệu đã có từ Công báo được bỏ qua), 0 lỗi, khoảng 620 yêu cầu HTTP. 32 file PDF scan được OCR. Trích yếu ghi "Bộ Luật" viết hoa chữ L, bộ lọc so không phân biệt hoa thường.
- Chất lượng OCR: đúng phần lớn chữ, sai rải rác dấu và số (vd. "QH!2" thay "QH12"); Bộ luật Lao động 45/2019/QH14 tách được 216/220 điều. Trang KB của văn bản OCR có cảnh báo.

## Hướng xử lý vbpl.vn

Không viết mã để vượt lớp chống bot. Hai hướng hợp lệ, theo thứ tự đề xuất:

1. Xin dùng API chính thức. Bộ Tư pháp có công bố tài liệu "Phương án trích xuất và mô tả API CSDLQG" (phụ lục kèm văn bản chỉ đạo điều hành trên moj.gov.vn). Cần liên hệ Bộ Tư pháp để biết điều kiện cấp quyền.
2. Thử chạy thu thập từ máy nhà (địa chỉ IP Việt Nam). Nếu vbpl.vn trả trang bình thường cho yêu cầu tự động thì thêm bộ đọc `vbpl` theo cùng khung với `congbao`; nếu vẫn gặp trang kiểm tra thì dừng, quay lại hướng 1.

Khi có vbpl.vn, dữ liệu "tình trạng hiệu lực" (còn / hết hiệu lực, bị sửa đổi bởi văn bản nào) sẽ bổ sung cho Công báo, vốn chỉ có ngày hiệu lực ban đầu.

## Ghi nhận khi đọc Công báo

- Trang danh sách: `/van-ban-dang-cong-bao/<loại>.htm`, trang tiếp theo `/<loại>/trang-N.htm`; tổng số trang nằm trong biến `totalPageSodo`.
- Trang văn bản: thuộc tính trong khối `.popup__detail--thuoctinh` (Loại, Số ký hiệu, Cơ quan, Ngày ban hành, Trích yếu, Người ký, Ngày hiệu lực, Công báo số).
- Toàn văn không có trong HTML; nằm trong file `.docx` / `.pdf` qua `g7.cdnchinhphu.vn/api/download/stream`.
- File `.docx` của Công báo dùng dấu `\` trong tên mục zip (`word\document.xml`); bộ đọc đã xử lý.
- Văn bản trước khoảng năm 2020 thường chỉ có `.doc` (Word 97) hoặc chỉ có `.pdf`. Một số file `.doc` chứa ảnh scan, nặng tới gần 200 MB.
- Một số file của nguồn chỉ có trang đầu hoặc lệnh công bố, không có toàn văn; trang KB ghi chú để đối chiếu PDF.
- Một file đính kèm trả HTTP 404 (Văn bản hợp nhất 03/VBHN-VPQH năm 2023); công cụ ghi URL và giữ văn bản, không bỏ cả văn bản.

## Chất lượng trích toàn văn (lần thu 13/12/2026)

| Đường trích | Số văn bản | Ghi chú |
|---|---|---|
| `.docx` gốc hoặc `.doc` chuyển qua LibreOffice | 731 có điều | Tốt nhất; đọc cả đánh số tự động của Word |
| PDF qua `pdftotext` | 268 có điều | Có thể dính số chú thích vào số điều / khoản (vd. "Điều 2423" là Điều 24 + chú thích 23) |
| Chưa có toàn văn | 38 | File nguồn chỉ có trang đầu hoặc PDF scan ảnh |

