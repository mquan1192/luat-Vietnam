---
id: luong-huu
tieu_de: Tính lương hưu
khop: tính lương hưu|công cụ tính lương hưu
khop: tuổi nghỉ hưu + tính|sinh năm|bao giờ|khi nào|năm nào
tru: quân nhân|sĩ quan|công an|tuất|trợ cấp hưu trí xã hội
can_cu: congbao-42576 2,5,33,64,65,66,68,69,72,141 | 4bb752291432
can_cu: congbao-45240 13 | b9a66e8d4276
can_cu: congbao-32525 3,4,5 | 5eebc6476910
can_cu: congbao-30232 169 | d4c06eea20c5
can_cu: congbao-469550 3 | 0a54dac95368
da_xem: 53/2026/QH16, 52/2026/QH16, 158/2025/NĐ-CP, 424/2026/NĐ-CP, 124/2025/QH15, 142/2025/QH15, 71/2025/QH15, 73/2025/QH15
kiem_ngay: 22/12/2026
---

Công thức ở `luong_huu` trong `src/tinh.rs`. Căn cứ dùng cho từng phần:

- Tuổi nghỉ hưu theo năm: Điều 4, Điều 5 Nghị định 135/2020/NĐ-CP; kiểm bằng Phụ lục I, II của nghị định trong test.
- Làm tròn tháng lẻ khi tính mức hưởng: khoản 6 Điều 5 Luật BHXH.
- Số năm đóng tối thiểu, diện được nghỉ sớm: Điều 64, Điều 65. Tỷ lệ hưởng, mức giảm: Điều 66.
- Mức tham chiếu: khoản 13 Điều 141 Luật BHXH, bằng lương cơ sở. Lương cơ sở đổi thì thêm mốc vào `muc_tham_chieu`.
- Thời điểm nhận lương hưu: Điều 69 Luật BHXH, khoản 1 Điều 3 Nghị định 135/2020/NĐ-CP.
- Trợ cấp một lần: Điều 68, Điều 14 Thông tư 12/2025/TT-BNV (văn bản này chưa có trong kho).

Đã xem văn bản sửa đổi: Luật 53/2026/QH16 (hiệu lực 01/03/2027) sửa khoản 2 Điều 68 về tháng lẻ, công thức đã theo cách này; không đổi Điều 66. Nghị định 424/2026/NĐ-CP chỉ bỏ khoản 2 Điều 43 Nghị định 158/2025/NĐ-CP.

Chưa tính: người vừa làm việc nặng nhọc vừa suy giảm khả năng lao động, lực lượng vũ trang, người có thời gian đóng theo điều ước quốc tế, mức bình quân tiền lương từ lịch sử đóng.
