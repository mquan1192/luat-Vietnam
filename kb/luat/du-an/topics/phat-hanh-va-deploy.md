---
type: topic
owner: chủ dự án
verified: 2026-12-31
---
# Phát hành và deploy

## Hiện trạng

- Bản phát hành mới nhất: v0.1.23 (01/01/2027). Trang công khai: `law.qhome.cloud` (tên cũ `qlaw.qhome.cloud` chuyển hướng sang). `docs/TRANG_THAI.md`
- v0.1.18 gồm PR 91 (trang chủ), PR 90 (trang tính), PR 92 (bố cục màn 150%) và PR 89 (dữ liệu 26/12/2026); đã cài ngày 26/12/2026. v0.1.19 (icon nền đỏ son, dữ liệu 29/12/2026) đã cài ngày 29/12/2026. v0.1.20 gồm PR 103 (sửa theo audit) và PR 102 (đăng nhập, sổ ghi theo tài khoản, mặc định tắt), không cài riêng. v0.1.21 gồm thêm PR 105 (thẻ trả lời), PR 106 (Safari, Firefox), PR 107 (rà kho văn bản); đã cài ngày 31/12/2026, đăng nhập bật ngày 01/01/2027. v0.1.22 chỉ đổi icon sang khuôn chữ Q; đã cài ngày 01/01/2027. v0.1.23 gồm PR 114 (đầu trang chung, `qid-client` 0.3.0); chờ cài (OPEN-004). `docs/TRANG_THAI.md`

## Cách làm

- Phát hành theo tag, workflow `release`; cách cài, quay về bản cũ, bố trí thư mục: `docs/VAN_HANH.md`.
- File lớn (gói dữ liệu, kho vectơ, mô hình đọc kỹ) không nằm trong git, ghim bằng SHA-256 ở `deploy/goi-nen.txt`.
- Cảnh báo khi hỏng và trang `/trang-thai`: `docs/VAN_HANH.md`, `.github/workflows/canh-bao.yml`.
- Deploy chỉ sau khi chủ dự án chốt. User (chat, 2026-12-23)

## Khi ra bản sau

- Chạy `luat nhung` cho điều đổi chữ và dựng lại gói Thông tư, Quyết định, vì phần khôi phục dấu chỉ vào gói khi dựng lại. `src/sua_ocr.rs`
- Sửa văn bản nằm trong gói mà không dựng lại được trên Actions: `deploy/goi-sua.tar.gz` và ô `sua_goi` của workflow `cap-nhat`, xem `docs/VAN_HANH.md`.
- Cập nhật `docs/TRANG_THAI.md` cùng bảng trạng thái của `README.md`.
- Máy đã có kho vectơ cũ thì script cài giữ nguyên; muốn dùng kho mới phải cất kho cũ trước. `docs/VAN_HANH.md`
- Máy chạy cần glibc từ 2.39. `docs/VAN_HANH.md`
