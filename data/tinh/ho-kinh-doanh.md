---
id: ho-kinh-doanh
tieu_de: Tính thuế hộ kinh doanh, cho thuê nhà
khop: tính thuế hộ kinh doanh|tính thuế kinh doanh|tính thuế bán hàng|tính thuế cho thuê nhà|tính thuế cho thuê|công cụ tính thuế hộ kinh doanh
khop: hộ kinh doanh|cá nhân kinh doanh|cho thuê nhà|bán hàng online|bán hàng trên mạng + thuế|đóng thuế|nộp thuế
tru: môn bài|xử phạt|mức phạt|đăng ký|doanh nghiệp|công ty
can_cu: congbao-468671 7 | b3441a965426
can_cu: congbao-469047 3,4,5,6,8 | ec24dcbdb525
can_cu: congbao-469455 1 | 8511008199bc
can_cu: congbao-43576 12 | 12c01a2be236
can_cu: congbao-45374 1,2 | b3d5fa9b30b1
can_cu: congbao-470896 2 | 895c8d4c3485
can_cu: congbao-472129 3,4 | 878d231df20e
da_xem: 09/2026/QH16, 141/2026/NĐ-CP, 441/2026/NĐ-CP, 90/2025/QH15, 149/2025/QH15, 359/2025/NĐ-CP, 144/2026/NĐ-CP, 421/2026/NĐ-CP, 33/2026/QH16
kiem_ngay: 26/12/2026
---

Công thức ở `src/tinh/ho_kinh_doanh.rs`. Căn cứ dùng cho từng phần:

- Ngưỡng 1 tỷ đồng mỗi năm: Điều 3, Điều 4 Nghị định 68/2026/NĐ-CP, đã sửa ở khoản 1 Điều 1 Nghị định 141/2026/NĐ-CP (bản gốc ghi 500 triệu đồng).
- Tỷ lệ thuế giá trị gia tăng: khoản 2 Điều 12 Luật Thuế giá trị gia tăng. Giảm 20% tỷ lệ này đến hết 31/12/2026: Điều 1, Điều 2 Nghị định 174/2025/NĐ-CP. Có nghị định gia hạn thì sửa câu ghi chú trên trang.
- Thuế thu nhập cá nhân theo doanh thu, theo lợi nhuận, cho thuê bất động sản: khoản 2, 3, 4 Điều 7 Luật Thuế thu nhập cá nhân; trừ 1 tỷ đồng theo cách có lợi nhất: khoản 3, 4 Điều 4 Nghị định 68/2026/NĐ-CP.
- Từ kỳ tính thuế 2027, doanh thu đến 10 tỷ đồng (trước là 3 tỷ đồng) được chọn tính theo doanh thu: khoản 2 Điều 3, khoản 2 Điều 4 Luật 33/2026/QH16. Thuế suất theo lợi nhuận ở khoản 2 Điều 7 giữ nguyên, nên từ trên 3 tỷ đến 10 tỷ đồng vẫn là 17%. Nghị định 68/2026/NĐ-CP còn ghi mức 3 tỷ đồng; có nghị định sửa thì xem lại.
- Giảm 30% thuế thu nhập cá nhân cho năm 2026 và 2027, doanh thu không quá 10 tỷ đồng: Điều 2 Nghị định 398/2026/NĐ-CP. Từ kỳ tính thuế 2028 phải bỏ mức giảm này trong `giam_30`.

Đã xem văn bản sửa đổi: Luật 09/2026/QH16 giao Chính phủ quy định ngưỡng doanh thu; Nghị định 441/2026/NĐ-CP chỉ đổi phần thuế thu nhập doanh nghiệp; Luật 149/2025/QH15 bỏ khoản 3 Điều 12 về thuế khoán, không đổi tỷ lệ ở khoản 2; Luật 90/2025/QH15 và các Nghị định 359/2025, 144/2026, 421/2026 không đổi tỷ lệ này.

Chưa tính: người vừa kinh doanh vừa cho thuê, đại lý bảo hiểm, xổ số, đa cấp, vàng bạc, thuế tiêu thụ đặc biệt, phần sàn thương mại điện tử đã nộp thay.
