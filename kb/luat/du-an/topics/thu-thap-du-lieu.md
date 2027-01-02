---
type: topic
owner: chủ dự án
verified: 2026-12-30
---
# Thu thập và dựng dữ liệu

## Ở đâu

| Cần | Xem |
|---|---|
| Nguồn đang dùng, nguồn chặn | `docs/NGUON.md` |
| Lệnh thu và dựng kho | `docs/THU_THAP.md` |
| Dữ liệu đến ngày nào, theo loại | `../../van-ban/TONG-HOP.md` |
| Lịch thu tự động | `.github/workflows/cap-nhat.yml` |

## Cách chạy

- `cap-nhat` chạy hằng đêm (lịch 14:47 UTC, GitHub hay trễ), Chủ nhật chạy đợt tuần; kết quả vào một PR dữ liệu. Chạy tay trên nhánh khác main là chạy thử, không lưu. `.github/workflows/cap-nhat.yml`
- Tự gộp PR dữ liệu chỉ khi biến `LUAT_TU_GOP` là 1; workflow ghi mặc định tắt. Trước khi gộp, workflow chạy `cargo test` trên dữ liệu mới; hỏng thì PR để mở. `.github/workflows/cap-nhat.yml`
- Gói Thông tư, Quyết định nằm ở bản phát hành `du-lieu`, là nền cho lượt thu sau. `.github/workflows/cap-nhat.yml`
- Công cụ chạy khi cần nằm trong `cong-cu/` (Rust). `cong-cu/README.md`

## Giới hạn và bẫy

- Từ cuối tháng 12/2026 Công báo phát file ở `congbaocdn.chinhphu.vn`; máy chủ cũ `g7.cdnchinhphu.vn` trả lỗi 503. Bộ đọc nhận cả hai; `luat bo-sung-pdf` đọc lại trang để lấy địa chỉ mới. `src/congbao.rs`
- Nghị định, thông tư nhắc tên luật trong trích yếu là hướng dẫn luật đó, không phải sửa luật; văn bản cấp dưới không được ghi là sửa, bãi bỏ văn bản cấp trên. `src/quan_he.rs`
- Nguồn chặn truy cập tự động thì không vượt. `docs/NGUON.md`
- Tình trạng hiệu lực lấy từ bản sao vbpl.vn có chỗ sai; kho có quy tắc không theo khi văn bản còn được sửa đổi. `docs/NGUON.md`
- `kb/luat/van-ban/` và `docs/KIEM_TRA.md` do `luat build` sinh, không sửa tay. `docs/THU_THAP.md`
- `kb/VERSION` cũng do `luat build` ghi theo mốc dữ liệu; sửa tay thì bước so `git diff` sau build sẽ lệch. `src/build.rs`
