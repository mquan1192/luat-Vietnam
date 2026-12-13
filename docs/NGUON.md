# Nguồn dữ liệu

Kiểm tra truy cập ngày 13/12/2026 từ môi trường thu thập (máy chủ đám mây, ngoài Việt Nam).

| Nguồn | Vai trò | Kết quả kiểm tra | Cách dùng |
|---|---|---|---|
| Công báo, <https://congbao.chinhphu.vn> | Văn bản đăng công báo, có file `.docx` và `.pdf` gốc; có loại "Văn bản hợp nhất" | HTTP 200, `robots.txt` cho phép mọi đường dẫn | Nguồn chính hiện tại |
| CSDL quốc gia về pháp luật, <https://vbpl.vn> | Nguồn đầy đủ nhất, có tình trạng hiệu lực, cấu trúc tới điều / khoản / điểm; vận hành bản mới từ 23/4/2026 | HTTP 403 kèm trang kiểm tra JavaScript chống bot | Chưa dùng |
| Bộ pháp điển, <https://phapdien.moj.gov.vn> | Pháp điển theo chủ đề | Máy chủ ngắt kết nối (connection reset) | Chưa dùng |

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
