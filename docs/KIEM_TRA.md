# Kiểm tra độ đầy đủ của kho

Sinh tự động bởi `luat build` (module `src/kiem.rs`). Không sửa tay.

Đã kiểm 1.275 văn bản: **0 lỗi**, 52 cảnh báo. CI chạy `luat kiem-tra` và báo đỏ khi có lỗi.

| Mục | Mức | Số văn bản |
|---|---|---|
| Thiếu phần file nguồn (văn bản chia nhiều số Công báo) | Lỗi | 0 |
| Còn dòng "Xem tiếp Công báo": nội dung chưa ghép đủ | Lỗi | 0 |
| Có nội dung nhưng không tách được điều | Lỗi | 0 |
| Số điều nhảy cóc | Cảnh báo | 19 |
| Không bắt đầu từ Điều 1 | Cảnh báo | 4 |
| Không thấy câu kết "... thông qua" | Cảnh báo | 13 |
| File nguồn chỉ có trang bìa / lệnh công bố | Cảnh báo | 16 |
| Chưa có toàn văn | Cảnh báo | 0 |

## Số điều nhảy cóc

- [16/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/16-vbhn-vpqh-2013.md) (congbao-1032): thiếu Điều 62–63, thiếu Điều 80
- [102/2016/QH13](../kb/luat/van-ban/luat/102-2016-qh13.md) (congbao-19611): thiếu Điều 5, thiếu Điều 102
- [103/2016/QH13](../kb/luat/van-ban/luat/103-2016-qh13.md) (congbao-19612): thiếu Điều 13
- [27/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/27-vbhn-vpqh-2023.md) (congbao-40485): thiếu Điều 76
- [30/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/30-vbhn-vpqh-2024.md) (congbao-42972): thiếu Điều 3
- [111/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/111-vbhn-vpqh-2026.md) (congbao-469594): thiếu Điều 5
- [56/2010/QH12](../kb/luat/van-ban/luat/56-2010-qh12.md) (congbao-53): thiếu Điều 53
- [.](../kb/luat/van-ban/hien-phap/-2013.md) (vanban-171264): thiếu Điều 3–4
- [45/2019/QH14](../kb/luat/van-ban/luat/45-2019-qh14.md) (vanban-198540): thiếu Điều 49
- [54/2019/QH14](../kb/luat/van-ban/luat/54-2019-qh14.md) (vanban-198541): thiếu Điều 3–4, thiếu Điều 25, thiếu Điều 36, thiếu Điều 89, thiếu Điều 101, thiếu Điều 114
- [53/2019/QH14](../kb/luat/van-ban/luat/53-2019-qh14.md) (vanban-198549): thiếu Điều 7–8, thiếu Điều 10–11, thiếu Điều 27, thiếu Điều 39
- [48/2019/QH14](../kb/luat/van-ban/luat/48-2019-qh14.md) (vanban-198550): thiếu Điều 43
- [35/2018/QH14](../kb/luat/van-ban/luat/35-2018-qh14.md) (vanban-206103): thiếu Điều 11
- [77/2006/QH11](../kb/luat/van-ban/luat/77-2006-qh11.md) (vanban-30036): thiếu Điều 18
- [07/1997/QHX](../kb/luat/van-ban/luat/07-1997-qhx.md) (vanban-3327): thiếu Điều 10, thiếu Điều 106
- [07/1997/QH](../kb/luat/van-ban/luat/07-1997-qh.md) (vanban-3342): thiếu Điều 106
- [08/1998/QH](../kb/luat/van-ban/luat/08-1998-qh.md) (vanban-5604): thiếu Điều 48
- [16/1999/QH10](../kb/luat/van-ban/luat/16-1999-qh10.md) (vanban-7231): thiếu Điều 15, thiếu Điều 47
- [40/2009/QH12](../kb/luat/van-ban/luat/40-2009-qh12.md) (vanban-92348): thiếu Điều 36

## Không bắt đầu từ Điều 1

- [03/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/03-vbhn-vpqh-2016.md) (congbao-19602): điều đầu tiên là Điều 4
- [53/2019/QH14](../kb/luat/van-ban/luat/53-2019-qh14.md) (vanban-198549): điều đầu tiên là Điều 3
- [48/2019/QH14](../kb/luat/van-ban/luat/48-2019-qh14.md) (vanban-198550): điều đầu tiên là Điều 2
- [67/2020/QH14](../kb/luat/van-ban/luat/67-2020-qh14.md) (vanban-202608): điều đầu tiên là Điều 2

## Không thấy câu kết "... thông qua"

- [68/LCT/HĐNN8](../kb/luat/van-ban/hien-phap/68-lct-hdnn8-1992.md) (vanban-1671): không thấy câu "... thông qua ngày ..." (Điều cuối: 147)
- [12/2017/QH14](../kb/luat/van-ban/luat/12-2017-qh14.md) (vanban-190507): không thấy câu "... thông qua ngày ..." (Điều cuối: 3)
- [45/2019/QH14](../kb/luat/van-ban/luat/45-2019-qh14.md) (vanban-198540): không thấy câu "... thông qua ngày ..." (Điều cuối: 220)
- [55/2019/QH14](../kb/luat/van-ban/luat/55-2019-qh14.md) (vanban-198542): không thấy câu "... thông qua ngày ..." (Điều cuối: 3)
- [47/2019/QH14](../kb/luat/van-ban/luat/47-2019-qh14.md) (vanban-198544): không thấy câu "... thông qua ngày ..." (Điều cuối: 4)
- [51/2019/QH14](../kb/luat/van-ban/luat/51-2019-qh14.md) (vanban-198545): không thấy câu "... thông qua ngày ..." (Điều cuối: 2)
- [46/2019/QH14](../kb/luat/van-ban/luat/46-2019-qh14.md) (vanban-198547): không thấy câu "... thông qua ngày ..." (Điều cuối: 52)
- [53/2019/QH14](../kb/luat/van-ban/luat/53-2019-qh14.md) (vanban-198549): không thấy câu "... thông qua ngày ..." (Điều cuối: 41)
- [48/2019/QH14](../kb/luat/van-ban/luat/48-2019-qh14.md) (vanban-198550): không thấy câu "... thông qua ngày ..." (Điều cuối: 50)
- [67/2020/QH14](../kb/luat/van-ban/luat/67-2020-qh14.md) (vanban-202608): không thấy câu "... thông qua ngày ..." (Điều cuối: 2)
- [71/2020/QH14](../kb/luat/van-ban/luat/71-2020-qh14.md) (vanban-202612): không thấy câu "... thông qua ngày ..." (Điều cuối: 2)
- [81/2025/QH15](../kb/luat/van-ban/luat/81-2025-qh15.md) (vanban-214577): không thấy câu "... thông qua ngày ..." (Điều cuối: 3)
- [92/2025/QH15](../kb/luat/van-ban/luat/92-2025-qh15.md) (vanban-214589): không thấy câu "... thông qua ngày ..." (Điều cuối: 27)

## File nguồn chỉ có trang bìa / lệnh công bố

- [10/2016/L-CTN](../kb/luat/van-ban/lenh/10-2016-l-ctn.md) (congbao-19933): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [144/2016/QH13](../kb/luat/van-ban/nghi-quyet/144-2016-qh13.md) (congbao-19934): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [24/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/24-vbhn-vpqh-2018.md) (congbao-28156): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [26/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/26-vbhn-vpqh-2018.md) (congbao-28157): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [30/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/30-vbhn-vpqh-2018.md) (congbao-28160): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [32/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/32-vbhn-vpqh-2018.md) (congbao-28161): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [33/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/33-vbhn-vpqh-2018.md) (congbao-28187): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [35/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/35-vbhn-vpqh-2018.md) (congbao-28188): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [37/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/37-vbhn-vpqh-2018.md) (congbao-28192): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [40/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/40-vbhn-vpqh-2018.md) (congbao-28193): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [42/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/42-vbhn-vpqh-2018.md) (congbao-28198): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [44/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/44-vbhn-vpqh-2018.md) (congbao-28202): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [45/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/45-vbhn-vpqh-2018.md) (congbao-28203): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [47/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/47-vbhn-vpqh-2018.md) (congbao-28204): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [53/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/53-vbhn-vpqh-2018.md) (congbao-28209): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [37/CT-TTg](../kb/luat/van-ban/chi-thi/37-ct-ttg-2014.md) (congbao-3701): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
