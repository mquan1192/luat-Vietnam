---
id: lam-them
tieu_de: Tính tiền làm thêm giờ
khop: tính tiền làm thêm giờ|tính lương làm thêm giờ|tính tiền tăng ca|tính lương tăng ca|công cụ tính làm thêm giờ
khop: làm thêm giờ|tăng ca|làm đêm|làm ban đêm + tính|bao nhiêu tiền|mấy phần trăm|bao nhiêu phần trăm
tru: công chức|viên chức|cán bộ|giáo viên|dạy thêm|xử phạt|mức phạt
can_cu: congbao-30232 98,106,107 | 47ef522c601c
can_cu: congbao-32732 55,56,57 | 54c3950eb24b
can_cu: congbao-469959 26 | 7a595882f655
da_xem: 52/2026/QH16, 35/2022/NĐ-CP, 10/2024/NĐ-CP, 124/2025/QH15, 71/2025/QH15
kiem_ngay: 23/12/2026
---

Công thức ở `src/tinh/lam_them.rs`. Căn cứ dùng cho từng phần:

- Tỷ lệ 150%, 200%, 300%, làm đêm thêm 30%, làm thêm ban đêm thêm 20%: Điều 98 Bộ luật Lao động; công thức chi tiết: Điều 55, 56, 57 Nghị định 145/2020/NĐ-CP.
- 210% khi đã làm thêm ban ngày trong cùng ngày thường: khoản 1 Điều 57 Nghị định 145/2020/NĐ-CP.
- Giờ ban đêm: Điều 106. Mức 40 giờ mỗi tháng, 200 và 300 giờ mỗi năm: Điều 107.
- Miễn thuế thu nhập cá nhân: Điều 26 Nghị định 253/2026/NĐ-CP.

Đã xem văn bản sửa đổi: Luật 52/2026/QH16 thêm ngày nghỉ lễ ở Điều 112, không đổi Điều 98, 106, 107.

Chưa tính: lương theo sản phẩm, mức cao hơn luật do hai bên thỏa thuận.
