---
id: thoi-viec
tieu_de: Tính trợ cấp thôi việc, mất việc làm
khop: tính trợ cấp thôi việc|tính trợ cấp mất việc|tính trợ cấp nghỉ việc
tru: thất nghiệp|công chức|viên chức|cán bộ
can_cu: congbao-30232 34,36,40,42,43,46,47,48,125,169 | ec376d875e8f
can_cu: congbao-32732 8 | d3829df85c72
can_cu: congbao-469959 8 | cac9d7d83b37
da_xem: 52/2026/QH16, 35/2022/NĐ-CP, 10/2024/NĐ-CP, 124/2025/QH15, 71/2025/QH15
kiem_ngay: 22/12/2026
---

Công thức ở `tro_cap` trong `src/tinh.rs`. Căn cứ dùng cho từng phần:

- Điều kiện, mức hưởng: Điều 46 (thôi việc), Điều 47 (mất việc làm) Bộ luật Lao động.
- Thời gian tính trợ cấp, làm tròn tháng lẻ, mức tối thiểu 2 tháng lương: Điều 8 Nghị định 145/2020/NĐ-CP.
- Hạn thanh toán: Điều 48 Bộ luật Lao động.
- Miễn thuế thu nhập cá nhân: khoản 3 Điều 8 Nghị định 253/2026/NĐ-CP.

Đã xem văn bản sửa đổi: Luật 52/2026/QH16 không đổi Điều 46, 47, 48.

Chưa tính: thời gian làm việc ở khu vực nhà nước trước năm 1995, trợ cấp sau khi doanh nghiệp chia tách, sáp nhập.
