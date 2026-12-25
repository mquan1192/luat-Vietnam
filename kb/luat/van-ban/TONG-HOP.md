# Tổng hợp kho văn bản

_Trang sinh tự động bởi `luat build`; không sửa tay._

**Dữ liệu tổng hợp đến ngày 25/12/2026.**

Nghĩa là: các loại văn bản liệt kê dưới đây đã được đối chiếu với nguồn lúc 25/12/2026 06:22 (giờ VN); văn bản đăng sau thời điểm này chưa có trong kho.

- Văn bản ban hành gần nhất trong kho: 23/12/2026
- Văn bản ban hành sớm nhất trong kho: 01/10/1945
- Tổng số văn bản: 10.098
- Tổng số điều đã tách: 213.917
- Văn bản chưa có toàn văn (chỉ có thuộc tính + nguồn): 164

## Trạng thái theo nguồn và loại

| Nguồn | Loại | Đã thu đủ tới | Lần chạy gần nhất | Số văn bản |
|---|---|---|---|---|
| anle | Án lệ | chưa đủ | 22/12/2026 08:18 (giờ VN) | 90 |
| congbao | Chỉ thị | 25/12/2026 06:23 (giờ VN) | 25/12/2026 06:23 (giờ VN) | 1003 |
| congbao | Hiến pháp | 25/12/2026 06:22 (giờ VN) | 25/12/2026 06:22 (giờ VN) | 2 |
| congbao | Luật | 25/12/2026 06:22 (giờ VN) | 25/12/2026 06:22 (giờ VN) | 620 |
| congbao | Nghị định | 25/12/2026 06:22 (giờ VN) | 25/12/2026 06:22 (giờ VN) | 4728 |
| congbao | Nghị quyết | 25/12/2026 06:22 (giờ VN) | 25/12/2026 06:22 (giờ VN) | 2791 |
| congbao | Nghị quyết liên tịch | 25/12/2026 06:22 (giờ VN) | 25/12/2026 06:22 (giờ VN) | 29 |
| congbao | Pháp lệnh | 25/12/2026 06:22 (giờ VN) | 25/12/2026 06:22 (giờ VN) | 59 |
| congbao | Quyết định | chưa đủ | 25/12/2026 06:23 (giờ VN) | 3 |
| congbao | Thông tư | 25/12/2026 06:23 (giờ VN) | 25/12/2026 06:23 (giờ VN) | 9 |
| congbao | Thông tư liên tịch | 25/12/2026 06:23 (giờ VN) | 25/12/2026 06:23 (giờ VN) | 0 |
| congbao | Văn bản hợp nhất (chỉ `vbhn-vpqh`) | 25/12/2026 06:23 (giờ VN) | 25/12/2026 06:23 (giờ VN) | 612 |
| dieu-uoc | Điều ước quốc tế | chưa đủ | 22/12/2026 08:08 (giờ VN) | 0 |
| vanban | Chính phủ | chưa đủ | 25/12/2026 06:24 (giờ VN) | 0 |
| vanban | Chính phủ | 25/12/2026 06:24 (giờ VN) | 20/12/2026 06:57 (giờ VN) | 0 |
| vanban | Hội đồng Chính phủ | 25/12/2026 06:24 (giờ VN) | 14/12/2026 02:40 (giờ VN) | 0 |
| vanban | Mọi cơ quan trung ương | chưa đủ | 25/12/2026 06:24 (giờ VN) | 0 |
| vanban | Quốc hội | 25/12/2026 06:24 (giờ VN) | 25/12/2026 06:24 (giờ VN) | 0 |
| vanban | Thủ tướng Chính phủ | chưa đủ | 25/12/2026 06:24 (giờ VN) | 0 |
| vanban | Ủy ban Thường vụ Quốc hội | chưa đủ | 25/12/2026 06:24 (giờ VN) | 0 |

## Nguồn dữ liệu

- Công báo nước CHXHCN Việt Nam: <https://congbao.chinhphu.vn> (văn bản đăng công báo, kèm bản .docx/.pdf).
- Hệ thống văn bản Chính phủ: <https://vanban.chinhphu.vn> (bổ sung luật Công báo không có; file PDF, bản scan được nhận dạng chữ bằng OCR).
- Cơ sở dữ liệu quốc gia về pháp luật (vbpl.vn), qua bản sao công khai `th1nhng0/vietnamese-legal-documents` trên Hugging Face (CC BY 4.0): tình trạng hiệu lực và toàn văn của văn bản hai nguồn trên không có.
- Trang tin điện tử về án lệ, Tòa án nhân dân tối cao: <https://anle.toaan.gov.vn>.
- Cơ sở dữ liệu Điều ước quốc tế, Bộ Ngoại giao: <https://treaty.mofa.gov.vn> (danh mục ở [dieu-uoc/INDEX.md](dieu-uoc/INDEX.md)).
- Bản gốc lưu trong `raw/`, mỗi văn bản có `meta.json` ghi URL, thời điểm tải và sha256.
