# Tổng hợp kho văn bản

_Trang sinh tự động bởi `luat build`; không sửa tay._

**Dữ liệu tổng hợp đến ngày 13/12/2026.**

Nghĩa là: các loại văn bản liệt kê dưới đây đã được đối chiếu với nguồn lúc 13/12/2026 12:23 (giờ VN); văn bản đăng sau thời điểm này chưa có trong kho.

- Văn bản ban hành gần nhất trong kho: 30/11/2026
- Văn bản ban hành sớm nhất trong kho: 01/01/1955
- Tổng số văn bản: 7.385
- Tổng số điều đã tách: 184.100
- Văn bản chưa có toàn văn (chỉ có thuộc tính + nguồn): 228

## Trạng thái theo nguồn và loại

| Nguồn | Loại | Đã thu đủ tới | Lần chạy gần nhất | Số văn bản |
|---|---|---|---|---|
| congbao | Chỉ thị | 14/12/2026 07:16 (giờ VN) | 14/12/2026 07:16 (giờ VN) | 274 |
| congbao | Luật | 13/12/2026 12:23 (giờ VN) | 13/12/2026 12:23 (giờ VN) | 574 |
| congbao | Nghị định | 13/12/2026 21:06 (giờ VN) | 13/12/2026 21:06 (giờ VN) | 3644 |
| congbao | Nghị quyết | 14/12/2026 05:36 (giờ VN) | 14/12/2026 05:36 (giờ VN) | 2154 |
| congbao | Nghị quyết liên tịch | 14/12/2026 07:15 (giờ VN) | 14/12/2026 07:15 (giờ VN) | 5 |
| congbao | Thông tư | 14/12/2026 21:09 (giờ VN) | 14/12/2026 21:09 (giờ VN) | 8 |
| congbao | Thông tư liên tịch | 14/12/2026 21:47 (giờ VN) | 14/12/2026 21:47 (giờ VN) | 0 |
| congbao | Văn bản hợp nhất (chỉ `vbhn-vpqh`) | 13/12/2026 13:25 (giờ VN) | 13/12/2026 13:25 (giờ VN) | 612 |
| vanban | Chính phủ | 14/12/2026 01:59 (giờ VN) | 14/12/2026 01:59 (giờ VN) | 0 |
| vanban | Hội đồng Chính phủ | 14/12/2026 02:40 (giờ VN) | 14/12/2026 02:40 (giờ VN) | 0 |
| vanban | Quốc hội | 13/12/2026 18:33 (giờ VN) | 13/12/2026 18:33 (giờ VN) | 0 |

## Nguồn dữ liệu

- Công báo nước CHXHCN Việt Nam: <https://congbao.chinhphu.vn> (văn bản đăng công báo, kèm bản .docx/.pdf).
- Hệ thống văn bản Chính phủ: <https://vanban.chinhphu.vn> (bổ sung luật Công báo không có; file PDF, bản scan được nhận dạng chữ bằng OCR).
- Bản gốc lưu trong `raw/`, mỗi văn bản có `meta.json` ghi URL, thời điểm tải và sha256.
