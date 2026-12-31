---
id: an-phi
tieu_de: Tính án phí
khop: tính án phí|tính tạm ứng án phí|công cụ tính án phí
khop: án phí + bao nhiêu|mức|tạm ứng
tru: hình sự|xử phạt
can_cu: vbpl-126526 6,7,12,17,26,27,29,32,34 | a79c291ac677
can_cu: congbao-18411 146,147,195 | 4692e5413466
da_xem: 85/2025/QH15, 45/2019/QH14, 13/2022/QH15, 19/2023/QH15, 34/2024/QH15, 46/2024/QH15, 142/2025/QH15
kiem_ngay: 23/12/2026
---

Công thức ở `src/tinh/an_phi.rs`. Căn cứ dùng cho từng phần:

- Mức án phí: Điều 6 Nghị quyết 326/2016/UBTVQH14 và mục A Danh mục án phí, lệ phí Tòa án kèm theo. Danh mục nằm ở phụ lục nên máy không soát được bằng mã ở trên: khi nghị quyết bị sửa phải đối chiếu lại bảng bậc trong `Loai::bac`.
- Tạm ứng: Điều 7. Thủ tục rút gọn giảm 50%: khoản 2 Điều 6, khoản 4 Điều 7.
- Bên phải chịu: Điều 26 (dân sự), khoản 5 Điều 27 (ly hôn), khoản 7 Điều 27 (chia tài sản), Điều 32 (hành chính). Phúc thẩm: Điều 29, Điều 34.
- Miễn: Điều 12. Thời hạn nộp tạm ứng: Điều 195 Bộ luật Tố tụng dân sự, khoản 2 Điều 17 nghị quyết.

Bản Công báo congbao-22191 của nghị quyết hỏng chữ ở bảng mức án phí nên dẫn vbpl-126526.

Đã xem văn bản sửa đổi: Luật 85/2025/QH15 không đổi Điều 146, 147, 195 Bộ luật Tố tụng dân sự.

Chưa tính: phản tố, yêu cầu độc lập, vụ có nhiều nguyên đơn hoặc bị đơn, án phí hình sự, lệ phí việc dân sự.
