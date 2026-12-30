---
id: thue-tncn
tieu_de: Tính thuế thu nhập cá nhân từ tiền lương
khop: tính thuế thu nhập cá nhân|tính thuế tncn|công cụ tính thuế|lương gross|lương net
tru: bán nhà|nhà đất|chuyển nhượng|bất động sản|chứng khoán|cổ phần|trúng thưởng|thừa kế|quà tặng|hộ kinh doanh|cho thuê|không cư trú
can_cu: congbao-468671 8,9,10,11,29 | dd27061306ba
can_cu: congbao-469959 8,26,46,49,51 | 756fd19e3af8
can_cu: congbao-42576 31,33,141 | db277bd12d40
can_cu: congbao-45593 6 | 8e9b10e6e6ab
can_cu: congbao-468724 4 | 9354039a16a3
can_cu: congbao-45562 34 | 6a4506ccdc82
can_cu: congbao-469550 3 | 0a54dac95368
da_xem: 09/2026/QH16, 53/2026/QH16, 52/2026/QH16, 33/2026/QH16, 142/2025/QH15, 73/2025/QH15
kiem_ngay: 22/12/2026
---

Công thức ở `thue_tncn`, `bao_hiem` trong `src/tinh.rs`. Căn cứ dùng cho từng phần:

- Biểu thuế, giảm trừ gia cảnh: Điều 9, Điều 10 Luật Thuế thu nhập cá nhân; áp dụng từ kỳ tính thuế 2026 (Điều 29).
- Mức trừ tối đa cho hưu trí, bảo hiểm nhân thọ: Điều 46; y tế, giáo dục, từ thiện: Điều 49 Nghị định 253/2026/NĐ-CP. Các khoản ở Điều 49 chỉ trừ khi cá nhân tự quyết toán (khoản 3 Điều 51).
- Lương thực nhận quy đổi ngược ra thu nhập chịu thuế (`tu_thuc_nhan`): khoản 4 Điều 46 Nghị định 253/2026/NĐ-CP. Người dùng nhập số về tài khoản, tức sau cả bảo hiểm, nên cộng lại tiền bảo hiểm rồi mới trừ các khoản giảm trừ.
- Khoản không tính thuế người dùng tự nhập: tiền làm đêm, làm thêm giờ (khoản 1 Điều 26), tiền ăn ca tới 1,2 triệu đồng mỗi tháng (điểm g khoản 2 Điều 8, áp dụng từ 01/07/2026).
- Bảo hiểm xã hội 8%: Điều 33; mức trần, mức sàn: Điều 31 Luật BHXH. Bảo hiểm y tế 1,5%: Điều 6 Nghị định 188/2025/NĐ-CP. Bảo hiểm thất nghiệp 1%: Điều 4 Nghị định 374/2025/NĐ-CP, mức trần: Điều 34 Luật Việc làm.
- Lương tối thiểu vùng đọc từ nghị định trong kho (`src/web/luong_vung.rs`), tự đổi theo ngày.

Đã xem văn bản sửa đổi: Luật 09/2026/QH16 chỉ đổi phần thu nhập kinh doanh.

Chưa tính: cá nhân không cư trú, nhà ở do người sử dụng lao động trả.
