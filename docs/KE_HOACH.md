# Kế hoạch

Trang này giữ mục tiêu ban đầu. Tính năng nào nằm ở bản nào, số đo và việc còn lại xem [TRANG_THAI.md](TRANG_THAI.md).

## Giai đoạn 1: thu thập và KB

- [x] Công cụ `luat` bằng Rust: thu thập Công báo, lưu bản gốc + nguồn, tách điều, dựng KB.
- [x] Ghi mốc "tổng hợp đến ngày" trung thực theo từng loại văn bản.
- [x] Cài bộ Q Kit để tra cứu bằng skill `kb-search`.
- [x] Mở rộng loại: Nghị định, Nghị quyết trong git; Thông tư, Quyết định ở gói dữ liệu phát hành riêng.
- [x] Án lệ, tình trạng hiệu lực và văn bản thiếu từ bản sao vbpl.vn (xem `docs/NGUON.md`).
- [ ] Thu thêm Văn bản hợp nhất của các Bộ (bỏ `--chi-gom`).
- [ ] Cải thiện trích PDF: tách số chú thích dính vào số điều.
- [x] Cập nhật định kỳ: GitHub Actions thu văn bản, máy nhà kéo dữ liệu bằng systemd timer (`deploy/`).

## Giai đoạn 2: web tra cứu (đã có bản đầu)

- [x] `luat-web`: tìm kiếm Tantivy (có dấu / không dấu), lọc loại / năm, danh mục, trang văn bản, trang tổng hợp.
- [x] Mẫu systemd, link bản gốc cấu hình được (R2).
- [x] Triển khai lên máy nhà, tên miền riêng `law.qhome.cloud` (tên cũ `qlaw.qhome.cloud` chuyển hướng sang).
- [x] Tình trạng hiệu lực, liên kết giữa văn bản sửa đổi và văn bản gốc.
- [x] Lọc theo cơ quan ban hành, sắp xếp theo ngày.

Thiết kế ban đầu:

Mục tiêu: nhẹ, nhiều người dùng cùng lúc trên máy nhà ít RAM, giao diện dễ đọc.

| Thành phần | Lựa chọn | Lý do |
|---|---|---|
| Máy chủ | Rust, `axum` + `tokio` | Không có GC, RAM thấp và ổn định; một file chạy |
| Tìm kiếm | `tantivy` (full-text), chỉ mục dựng sẵn từ `data/` | Lọc theo loại, cơ quan, năm, hiệu lực; tìm tới từng điều |
| Giao diện | HTML dựng ở máy chủ (hàm Rust, không dùng thư viện template), CSS gọn, không JS | Tải nhanh trên điện thoại; không cần khung JS |
| Triển khai | systemd, `/opt/qlaw/releases/<bản>` để quay về, theo mẫu repo khao-huyen-kinh | Giống quy trình đang dùng |

Trang dự kiến: tìm kiếm (ô tìm + bộ lọc), danh sách theo loại / cơ quan / năm, trang văn bản (mục lục điều bên trái, toàn văn, nguồn và bản gốc), trang "Tổng hợp đến ngày".
