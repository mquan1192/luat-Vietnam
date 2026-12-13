# Kế hoạch

## Giai đoạn 1: thu thập và KB (đang làm)

- [x] Công cụ `luat` bằng Rust: thu thập Công báo, lưu bản gốc + nguồn, tách điều, dựng KB.
- [x] Ghi mốc "tổng hợp đến ngày" trung thực theo từng loại văn bản.
- [x] Cài gói `kb` (ai-skills 2.3.1) để tra cứu bằng `/kb-search`.
- [ ] Mở rộng loại: Nghị định, Thông tư, Nghị quyết (chạy `--loai`, dung lượng repo tăng đáng kể).
- [ ] Nguồn vbpl.vn khi có đường truy cập hợp lệ (xem `docs/NGUON.md`).
- [ ] Thu thêm Văn bản hợp nhất của các Bộ (bỏ `--chi-gom`).
- [ ] Cải thiện trích PDF: tách số chú thích dính vào số điều.
- [ ] Cập nhật định kỳ trên máy nhà bằng systemd timer (`deploy/`).

## Giai đoạn 2: web tra cứu (đã có bản đầu)

- [x] `luat-web`: tìm kiếm Tantivy (có dấu / không dấu), lọc loại / năm, danh mục, trang văn bản, trang tổng hợp.
- [x] Mẫu systemd, link bản gốc cấu hình được (R2).
- [ ] Triển khai lên máy nhà, reverse proxy `qhome.cloud/luat/`.
- [ ] Tình trạng hiệu lực (cần nguồn vbpl.vn), liên kết giữa văn bản sửa đổi và văn bản gốc.
- [ ] Lọc theo cơ quan ban hành, sắp xếp theo ngày.

Thiết kế ban đầu:

Mục tiêu: nhẹ, nhiều người dùng cùng lúc trên máy nhà ít RAM, giao diện dễ đọc.

| Thành phần | Lựa chọn | Lý do |
|---|---|---|
| Máy chủ | Rust, `axum` + `tokio` | Không có GC, RAM thấp và ổn định; một file chạy |
| Tìm kiếm | `tantivy` (full-text), chỉ mục dựng sẵn từ `data/` | Lọc theo loại, cơ quan, năm, hiệu lực; tìm tới từng điều |
| Giao diện | HTML dựng ở máy chủ (hàm Rust, không dùng thư viện template), CSS gọn, không JS | Tải nhanh trên điện thoại; không cần khung JS |
| Triển khai | systemd, `/opt/luat/releases/<bản>` để quay về, theo mẫu repo khao-huyen-kinh; đường dẫn dự kiến `qhome.cloud/luat/` | Giống quy trình đang dùng |

Trang dự kiến: tìm kiếm (ô tìm + bộ lọc), danh sách theo loại / cơ quan / năm, trang văn bản (mục lục điều bên trái, toàn văn, nguồn và bản gốc), trang "Tổng hợp đến ngày".
