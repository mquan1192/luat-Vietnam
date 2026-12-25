---
type: topic
owner: chủ dự án
verified: 2026-12-25
---
# Phát hành và deploy

## Hiện trạng

- Bản phát hành mới nhất: v0.1.17 (25/12/2026). Trang công khai: `qlaw.qhome.cloud`. `docs/TRANG_THAI.md`
- v0.1.17 gồm PR 87 (trang tính), dữ liệu như v0.1.16. v0.1.16 gồm PR 86 (trang kết quả tìm) và PR 85 (sáu văn bản mới). Cả hai chờ cài lên máy chủ (OPEN-004). `docs/TRANG_THAI.md`

## Cách làm

- Phát hành theo tag, workflow `release`; cách cài, quay về bản cũ, bố trí thư mục: `docs/VAN_HANH.md`.
- File lớn (gói dữ liệu, kho vectơ, mô hình đọc kỹ) không nằm trong git, ghim bằng SHA-256 ở `deploy/goi-nen.txt`.
- Cảnh báo khi hỏng và trang `/trang-thai`: `docs/VAN_HANH.md`, `.github/workflows/canh-bao.yml`.
- Deploy chỉ sau khi chủ dự án chốt. User (chat, 2026-12-23)

## Khi ra bản sau

- Chạy `luat nhung` cho điều đổi chữ và dựng lại gói Thông tư, Quyết định, vì phần khôi phục dấu chỉ vào gói khi dựng lại. `src/sua_ocr.rs`
- Cập nhật `docs/TRANG_THAI.md` cùng bảng trạng thái của `README.md`.
- Máy đã có kho vectơ cũ thì script cài giữ nguyên; muốn dùng kho mới phải cất kho cũ trước. `docs/VAN_HANH.md`
- Máy chạy cần glibc từ 2.39. `docs/VAN_HANH.md`
