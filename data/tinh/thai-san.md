---
id: thai-san
tieu_de: Tính tiền thai sản
khop: tính tiền thai sản|tính chế độ thai sản|tính trợ cấp thai sản|tính bảo hiểm thai sản|công cụ tính thai sản
khop: thai sản|sinh con|vợ sinh + tính tiền|bao nhiêu tiền|được bao nhiêu
tru: con nuôi|mang thai hộ|sảy thai|phá thai|tự nguyện|quân nhân|công an|xử phạt
can_cu: congbao-42576 50,51,53,58,59,60,141 | 61afcf8f3d3f
can_cu: congbao-30232 139 | 670d14d39265
can_cu: congbao-468675 14 | ad95f355dcb8
can_cu: congbao-469560 2,3 | ac8c908a5de3
can_cu: congbao-469550 3 | 0a54dac95368
can_cu: vbpl-179089 8,10 | 41f1d7c138e6
da_xem: 53/2026/QH16, 52/2026/QH16, 124/2025/QH15, 142/2025/QH15, 71/2025/QH15, 73/2025/QH15
kiem_ngay: 23/12/2026
---

Công thức ở `src/tinh/thai_san.rs`. Căn cứ dùng cho từng phần:

- Điều kiện đóng: Điều 50 Luật BHXH. Mức hưởng một tháng, một ngày: Điều 59. Trợ cấp một lần: Điều 58. Khám thai: Điều 51. Dưỡng sức: Điều 60.
- Thời gian nghỉ của mẹ: khoản 1 Điều 139 Bộ luật Lao động; của chồng: khoản 2, khoản 3 Điều 53 Luật BHXH.
- Con thứ hai, mẹ nghỉ 7 tháng, chồng nghỉ 10 ngày làm việc từ 01/07/2026: khoản 1 Điều 14 Luật Dân số, Điều 2 Nghị định 168/2026/NĐ-CP. Hỗ trợ ngoài bảo hiểm: Điều 3 nghị định này.
- Bình quân tiền lương khi sinh trước hoặc từ ngày 15: khoản 2 Điều 8 Thông tư 12/2025/TT-BNV. Mức trợ cấp không tính lại khi mức tham chiếu tăng: Điều 10 thông tư này.
- Mức tham chiếu: khoản 13 Điều 141 Luật BHXH, bằng lương cơ sở, ở `muc_tham_chieu` trong `src/tinh.rs`.

Đã xem văn bản sửa đổi: Luật 53/2026/QH16 đổi khoản 2 Điều 60 về bên quyết định ngày nghỉ dưỡng sức, không đổi số ngày tối đa và mức hưởng; Luật 52/2026/QH16 không đổi Điều 139.

Điểm luật chưa nói rõ: sinh đôi ở lần sinh con thứ hai. Công cụ lấy mức cao hơn và ghi rõ trên trang.

Chưa tính: sảy thai, nhận con nuôi, mang thai hộ, mẹ hoặc con chết sau sinh, bảo hiểm xã hội tự nguyện.
