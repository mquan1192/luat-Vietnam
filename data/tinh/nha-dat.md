---
id: nha-dat
tieu_de: Tính thuế, phí nhà đất
khop: tính thuế nhà đất|tính thuế bán nhà|tính thuế mua bán nhà|tính thuế chuyển nhượng|tính lệ phí trước bạ|tính phí công chứng|tính phí sang tên|công cụ tính thuế nhà đất
khop: nhà đất|bán nhà|bán đất|mua nhà|mua đất|sang tên + thuế phí|bao nhiêu tiền|phí công chứng|lệ phí trước bạ
tru: ô tô|xe máy|cho thuê|phi nông nghiệp|chứng khoán|xử phạt|doanh nghiệp
can_cu: congbao-468671 4,14,18 | 9e2bbe2bb1ef
can_cu: congbao-469959 18,19,57,61 | 40d9e5e485cd
can_cu: congbao-36658 7,8,10 | bfeb7f69890d
can_cu: congbao-45318 1 | 23116ddb2056
can_cu: congbao-21566 4 | 062031f504da
da_xem: 09/2026/QH16, 175/2025/NĐ-CP, 202/2026/NĐ-CP, 51/2025/NĐ-CP, 111/2017/TT-BTC, 33/2026/QH16
kiem_ngay: 23/12/2026
---

Công thức ở `src/tinh/nha_dat.rs`. Căn cứ dùng cho từng phần:

- Thuế thu nhập cá nhân khi bán 2%: Điều 14 Luật Thuế thu nhập cá nhân; giá tính thuế: Điều 57 Nghị định 253/2026/NĐ-CP. Khi nhận tặng cho, thừa kế 10% phần trên 20 triệu đồng: Điều 18 luật, Điều 61 nghị định.
- Miễn thuế: khoản 1, khoản 2 Điều 4 luật; Điều 18, Điều 19 nghị định.
- Lệ phí trước bạ 0,5%, tối đa 500 triệu đồng: Điều 8 Nghị định 10/2022/NĐ-CP; giá tính: Điều 7 và Điều 1 Nghị định 175/2025/NĐ-CP; miễn khi tặng cho, thừa kế giữa người thân: khoản 10 Điều 10.
- Phí công chứng theo bậc: khoản 2 Điều 4 Thông tư 257/2016/TT-BTC.

Đã xem văn bản sửa đổi: Luật 09/2026/QH16 chỉ đổi phần thu nhập kinh doanh; Thông tư 111/2017/TT-BTC chỉ đổi phí công chứng hợp đồng bán đấu giá; Nghị định 51/2025/NĐ-CP chỉ đổi lệ phí trước bạ ô tô điện.

Chưa tính: phí thẩm định hồ sơ và lệ phí cấp giấy chứng nhận do từng tỉnh quy định, thù lao công chứng, tiền sử dụng đất, hệ số điều chỉnh giá đất.
