---
type: topic
owner: chủ dự án
verified: 2027-01-01
---
# Giao diện: quy ước và bẫy

Mô tả từng phần của trang: `docs/WEB.md`, mục Giao diện. Trang này chỉ ghi quy ước phải giữ khi sửa.

## Quyết định của chủ dự án

- Bảng màu đỏ son và vàng, kính nhẹ; không thích mảng đỏ vàng chói. Nền tối là than ấm. User (chat, 2026-12-25)
- Không dùng vạch màu ở viền trái của khung. Chỉ giữ ở phần so điều cũ, mới và ở gợi ý đang chọn. User (chat, 2026-12-25)
- Sáng tối ở nấc tự động theo giờ mặt trời, không theo máy. User (chat, 2026-12-25)
- Thứ tự trang kết quả: cách tìm, Trả lời nhanh, AI chọn, Điều gần nghĩa nhất, Danh sách. User (chat, 2026-12-25)
- Màn 1920 x 1080 phóng 150% có khối CSS riêng ở cuối phần chính của `style.css`; sửa đầu trang phải xem lại màn này. User (chat, 2026-12-26)
- Đầu trang theo `contracts/header.md` của repo `qhome-network`; không tự đổi thứ tự nút, cách mở menu, hai file trong `src/web/qhome/`. User (chat ở QHome-Network, 2027-01-01)
- Bản đồ phải hiện đủ Hoàng Sa, Trường Sa.

## Quy ước

| Mục | Giá trị |
|---|---|
| Màu | Dùng biến ở đầu `style.css` (`--pri`, `--goldf`, `--ongold`, `--shadow`, `--backdrop`...), không viết mã màu trong luật CSS |
| Viền vàng dày | Chỉ cho ô tìm lớn ở trang chủ |
| Cỡ chữ | 12, 13, 14, 15, 16, 17, 18, 20, 22 px; tiêu đề lớn dùng `clamp()` |
| Bo góc | 3 hoặc 4 (nhãn), 6, 8 (nút, ô), 10, 12 (khung), 999 (viên thuốc) |
| Nhịp | Mở 180 ms, đóng 120 ms; chỉ đổi độ mờ và dịch 4 đến 6 px. Không chạy `width`, `height`, `left`, `padding` |
| Rê chuột | Hiệu ứng dịch, phóng nằm trong `@media(hover:hover)` |
| Đoạn văn | Rộng tối đa 74 đến 80 ký tự |
| Vùng bấm | Từ 24 px; nút chính từ 44 px |

## Bẫy khi sửa

- Thêm mục menu hoặc nút ở đầu trang: đo lại các mốc 1420, 1200, 760 px bằng cả ba ngôn ngữ, lúc là khách. Đọc số đo ngay sau khi đổi cỡ cửa sổ bằng Playwright có thể sai, chờ khoảng nửa giây.
- Chữ to dùng `zoom:1.15` cho `main`: CSS mới có `vh`, `vw` hoặc `--topH` trong `main` phải xem lại lúc bật A+.
- Phông: `QLaw Sans`, `QLaw Serif` là phông có sẵn trên máy đã co giãn cho khớp phông nhúng. Đổi phông nhúng thì đo lại `size-adjust`, nếu không trang giật khi tải.
- Nút do `app.js` bật được giữ chỗ bằng lớp `cho-js`, đặt ở `HEAD_JS`. Thêm nút như vậy phải thêm vào danh sách giữ chỗ ở đầu `style.css`.
- Tên lớp ngắn (`.ct`, `.kd`, `.mo`) đã dùng; tìm trong `style.css` trước khi đặt tên mới. `.stt-*`, `.lv*`, `.jr.c*` do mã ghép tên, đừng xóa vì tưởng thừa.
- Công cụ đo tương phản báo sai ở `.kd-h`: nền nằm ở lớp `::before`.
- Chuỗi giao diện mới phải có trong `src/web/dich/`, không thì test web đỏ.
- Script đặt cuối `<body>`, không dùng `defer`: WebKit (Safari) có thể chạy script `defer` khi CSS chưa nạp xong, `app.js` đo sai chiều cao đầu trang và mở thẳng một điều thì rơi sai chỗ. Thử trên WebKit 26.6 ngày 30/12/2026.
- Không viết `html:has(... [hidden])` hay `:has()` ở gốc trang dựa vào thuộc tính mà `app.js` đổi hàng loạt: WebKit tính lại cả trang sau mỗi lần đổi, văn bản 688 điều chậm thêm khoảng 1,5 giây.
