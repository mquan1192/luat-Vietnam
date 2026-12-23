---
type: topic
owner: chủ dự án
verified: 2026-12-23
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

- `cap-nhat` chạy hằng đêm (lịch 18:47 UTC, GitHub hay trễ), Chủ nhật chạy đợt tuần; kết quả vào một PR dữ liệu. Chạy tay trên nhánh khác main là chạy thử, không lưu. `.github/workflows/cap-nhat.yml`
- Tự gộp PR dữ liệu chỉ khi biến `LUAT_TU_GOP` là 1; workflow ghi mặc định tắt. `.github/workflows/cap-nhat.yml`
- Gói Thông tư, Quyết định nằm ở bản phát hành `du-lieu`, là nền cho lượt thu sau. `.github/workflows/cap-nhat.yml`
- Công cụ chạy khi cần nằm trong `cong-cu/` (Rust). `cong-cu/README.md`

## Giới hạn và bẫy

- Nguồn chặn truy cập tự động thì không vượt. `docs/NGUON.md`
- Tình trạng hiệu lực lấy từ bản sao vbpl.vn có chỗ sai; kho có quy tắc không theo khi văn bản còn được sửa đổi. `docs/NGUON.md`
- `kb/luat/van-ban/` và `docs/KIEM_TRA.md` do `luat build` sinh, không sửa tay. `docs/THU_THAP.md`
- `kb/VERSION` cũng do `luat build` ghi theo mốc dữ liệu; sửa tay thì bước so `git diff` sau build sẽ lệch. `src/build.rs`
