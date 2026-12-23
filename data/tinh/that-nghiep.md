---
id: that-nghiep
tieu_de: Tính trợ cấp thất nghiệp
khop: tính trợ cấp thất nghiệp|tính bảo hiểm thất nghiệp|tính tiền thất nghiệp|công cụ tính thất nghiệp
tru: cán bộ|công chức|xử phạt|mức đóng
can_cu: congbao-45562 38,39,40,41 | 76e344433b44
can_cu: congbao-468724 8 | 4d1c6c9f0876
can_cu: congbao-469959 8 | cac9d7d83b37
da_xem: 52/2026/QH16
kiem_ngay: 23/12/2026
---

Công thức ở `src/tinh/that_nghiep.rs`. Căn cứ dùng cho từng phần:

- Điều kiện hưởng, trường hợp không được hưởng: Điều 38 Luật Việc làm.
- Mức 60%, trần 5 lần lương tối thiểu tháng theo vùng của tháng đóng cuối, số tháng hưởng, ngày bắt đầu: Điều 39.
- Thời gian đóng được bảo lưu, phần trên 144 tháng không bảo lưu: khoản 1 Điều 8 Nghị định 374/2025/NĐ-CP.
- Tìm việc hằng tháng, tạm dừng hưởng: Điều 40, Điều 41.
- Lương tối thiểu vùng đọc từ nghị định trong kho (`src/web/luong_vung.rs`), tự đổi theo tháng đóng cuối.

Đã xem văn bản sửa đổi: Luật 52/2026/QH16 chỉ đổi Điều 27, Điều 28 Luật Việc làm.

Chưa tính: tạm dừng, chấm dứt hưởng, thời gian đóng bổ sung sau khi đã hưởng.
