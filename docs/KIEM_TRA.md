# Kiểm tra độ đầy đủ của kho

Sinh tự động bởi `luat build` (module `src/kiem.rs`). Không sửa tay.

Đã kiểm 10.073 văn bản: **0 lỗi**, 298 cảnh báo. CI chạy `luat kiem-tra` và báo đỏ khi có lỗi.

| Mục | Mức | Số văn bản |
|---|---|---|
| Thiếu phần file nguồn (văn bản chia nhiều số Công báo) | Lỗi | 1 |
| Còn dòng "Xem tiếp Công báo": nội dung chưa ghép đủ | Lỗi | 0 |
| Có nội dung nhưng không tách được điều | Lỗi | 0 |
| Số điều nhảy cóc | Cảnh báo | 68 |
| Không bắt đầu từ Điều 1 | Cảnh báo | 44 |
| Không thấy câu kết "... thông qua" | Cảnh báo | 20 |
| File nguồn chỉ có trang bìa / lệnh công bố | Cảnh báo | 163 |
| Chưa có toàn văn | Cảnh báo | 2 |

## Thiếu phần file nguồn (văn bản chia nhiều số Công báo)

- [236/2025/NĐ-CP](../kb/luat/van-ban/nghi-dinh/236-2025-nd-cp.md) (congbao-46114): THIẾU PHẦN: nguồn chia văn bản thành 3 file, mới có 2 file trên máy; nội dung dưới đây chưa đủ (chạy `luat bo-sung-pdf`). Nguồn chỉ có bản .doc (Word 97); nội dung trích từ bản chuyển sang .docx bằng LibreOffice. (đã chấp nhận: Phần Công báo số 1325 + 1326 trả HTTP 500 ở cả bản .doc và .pdf khi tải ngày 13/12/2026; thử lại bằng `luat bo-sung-pdf`, có file thì xóa dòng này.)

## Số điều nhảy cóc

- [16/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/16-vbhn-vpqh-2013.md) (congbao-1032): thiếu Điều 62–63, thiếu Điều 80
- [973/2015/UBTVQH13](../kb/luat/van-ban/nghi-quyet/973-2015-ubtvqh13.md) (congbao-15901): thiếu Điều 3–4
- [83/2015/NĐ-CP](../kb/luat/van-ban/nghi-dinh/83-2015-nd-cp.md) (congbao-17613): thiếu Điều 17
- [1075/2015/UBTVQH13](../kb/luat/van-ban/nghi-quyet/1075-2015-ubtvqh13.md) (congbao-18487): thiếu Điều 73
- [102/2016/QH13](../kb/luat/van-ban/luat/102-2016-qh13.md) (congbao-19611): thiếu Điều 5, thiếu Điều 102
- [103/2016/QH13](../kb/luat/van-ban/luat/103-2016-qh13.md) (congbao-19612): thiếu Điều 13
- [10/VBHN-BTC](../kb/luat/van-ban/van-ban-hop-nhat/10-vbhn-btc-2016.md) (congbao-20400): thiếu Điều 23
- [46/VBHN-NHNN](../kb/luat/van-ban/van-ban-hop-nhat/46-vbhn-nhnn-2016.md) (congbao-21366): thiếu Điều 31–32
- [326/2016/UBTVQH14](../kb/luat/van-ban/nghi-quyet/326-2016-ubtvqh14.md) (congbao-22191): thiếu Điều 31
- [53/2013/NĐ-CP](../kb/luat/van-ban/nghi-dinh/53-2013-nd-cp.md) (congbao-2540): thiếu Điều 9, thiếu Điều 12, thiếu Điều 20, thiếu Điều 23, thiếu Điều 25, thiếu Điều 34
- [867/NQ-UBTVQH14](../kb/luat/van-ban/nghi-quyet/867-nq-ubtvqh14-2020.md) (congbao-30673): thiếu Điều 4
- [65/2020/NĐ-CP](../kb/luat/van-ban/nghi-dinh/65-2020-nd-cp.md) (congbao-31485): thiếu Điều 20
- [126/2020/NĐ-CP](../kb/luat/van-ban/nghi-dinh/126-2020-nd-cp.md) (congbao-32310): thiếu Điều 21
- [04/2022/NĐ-CP](../kb/luat/van-ban/nghi-dinh/04-2022-nd-cp.md) (congbao-36540): thiếu Điều 3–4
- [30/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/30-vbhn-vpqh-2024.md) (congbao-42972): thiếu Điều 3
- [213/2025/NĐ-CP](../kb/luat/van-ban/nghi-dinh/213-2025-nd-cp.md) (congbao-45728): thiếu Điều 15
- [41/2026/NĐ-CP](../kb/luat/van-ban/nghi-dinh/41-2026-nd-cp.md) (congbao-468858): thiếu Điều 6
- [43/2026/NĐ-CP](../kb/luat/van-ban/nghi-dinh/43-2026-nd-cp.md) (congbao-468876): thiếu Điều 30
- [111/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/111-vbhn-vpqh-2026.md) (congbao-469594): thiếu Điều 5
- [208/2026/NĐ-CP](../kb/luat/van-ban/nghi-dinh/208-2026-nd-cp.md) (congbao-469770): thiếu Điều 12–13, thiếu Điều 44
- [435/2026/NĐ-CP](../kb/luat/van-ban/nghi-dinh/435-2026-nd-cp.md) (congbao-472098): thiếu Điều 3
- [56/2010/QH12](../kb/luat/van-ban/luat/56-2010-qh12.md) (congbao-53): thiếu Điều 53
- [51/2002/NĐ-CP](../kb/luat/van-ban/nghi-dinh/51-2002-nd-cp.md) (vanban-10533): thiếu Điều 23
- [56/2002/NĐ-CP](../kb/luat/van-ban/nghi-dinh/56-2002-nd-cp.md) (vanban-10589): thiếu Điều 17
- [58/2003/NĐ-CP](../kb/luat/van-ban/nghi-dinh/58-2003-nd-cp.md) (vanban-11892): thiếu Điều 19
- [70/2003/NĐ-CP](../kb/luat/van-ban/nghi-dinh/70-2003-nd-cp.md) (vanban-12008): thiếu Điều 3
- [117/2003/NĐ-CP](../kb/luat/van-ban/nghi-dinh/117-2003-nd-cp.md) (vanban-12268): thiếu Điều 34
- [118/2003/NĐ-CP](../kb/luat/van-ban/nghi-dinh/118-2003-nd-cp.md) (vanban-12281): thiếu Điều 3
- [135/2003/NĐ-CP](../kb/luat/van-ban/nghi-dinh/135-2003-nd-cp.md) (vanban-12362): thiếu Điều 2
- [159/2004/NĐ-CP](../kb/luat/van-ban/nghi-dinh/159-2004-nd-cp.md) (vanban-13292): thiếu Điều 26
- [93/CP](../kb/luat/van-ban/nghi-dinh/93-cp-1993.md) (vanban-14083): thiếu Điều 18
- [128/2005/NĐ-CP](../kb/luat/van-ban/nghi-dinh/128-2005-nd-cp.md) (vanban-14925): thiếu Điều 8
- [.](../kb/luat/van-ban/hien-phap/-2013.md) (vanban-171264): thiếu Điều 3–4
- [37/2026/QH16](../kb/luat/van-ban/nghi-quyet/37-2026-qh16.md) (vanban-219326): thiếu Điều 8
- [46/2026/QH16](../kb/luat/van-ban/nghi-quyet/46-2026-qh16.md) (vanban-219332): thiếu Điều 5
- [40/2026/QH16](../kb/luat/van-ban/luat/40-2026-qh16.md) (vanban-220653): thiếu Điều 86, thiếu Điều 88
- [47/2026/QH16](../kb/luat/van-ban/luat/47-2026-qh16.md) (vanban-220660): thiếu Điều 58, thiếu Điều 68
- [48/2026/QH16](../kb/luat/van-ban/luat/48-2026-qh16.md) (vanban-220661): thiếu Điều 15, thiếu Điều 26, thiếu Điều 48, thiếu Điều 59
- [50/2026/QH16](../kb/luat/van-ban/luat/50-2026-qh16.md) (vanban-220663): thiếu Điều 18, thiếu Điều 23, thiếu Điều 28, thiếu Điều 40–41, thiếu Điều 66, thiếu Điều 72, thiếu Điều 77, thiếu Điều 87, thiếu Điều 90, thiếu Điều 97, thiếu Điều 99, thiếu Điều 122, thiếu Điều 139, thiếu Điều 147, thiếu Điều 150, thiếu Điều 152, thiếu Điều 156, thiếu Điều 159–160, thiếu Điều 167, thiếu Điều 179, thiếu Điều 185–186, thiếu Điều 188, thiếu Điều 192, thiếu Điều 194, thiếu Điều 199, thiếu Điều 201, thiếu Điều 209–210, thiếu Điều 213, thiếu Điều 216, thiếu Điều 221, thiếu Điều 223, thiếu Điều 227–228, thiếu Điều 235, thiếu Điều 239–240, thiếu Điều 251, thiếu Điều 262
- [519/TTg](../kb/luat/van-ban/nghi-dinh/519-ttg-1957.md) (vanban-2428): thiếu Điều 15
- [151/TTg](../kb/luat/van-ban/nghi-dinh/151-ttg-1959.md) (vanban-2478): thiếu Điều 2
- [389/TTg](../kb/luat/van-ban/nghi-dinh/389-ttg-1959.md) (vanban-2485): thiếu Điều 10
- [46/CP](../kb/luat/van-ban/nghi-dinh/46-cp-1995.md) (vanban-2672): thiếu Điều 39
- [42/CP](../kb/luat/van-ban/nghi-dinh/42-cp-1995.md) (vanban-2691): thiếu Điều 34
- [77/2006/QH11](../kb/luat/van-ban/luat/77-2006-qh11.md) (vanban-30036): thiếu Điều 18
- [28/CP](../kb/luat/van-ban/nghi-dinh/28-cp-1995.md) (vanban-3018): thiếu Điều 46
- [03/CP](../kb/luat/van-ban/nghi-dinh/03-cp-1996.md) (vanban-3129): thiếu Điều 21
- [09/CP](../kb/luat/van-ban/nghi-dinh/09-cp-1996.md) (vanban-3131): thiếu Điều 14
- [20/CP](../kb/luat/van-ban/nghi-dinh/20-cp-1996.md) (vanban-3136): thiếu Điều 27
- [27/CP](../kb/luat/van-ban/nghi-dinh/27-cp-1996.md) (vanban-3143): thiếu Điều 19
- [56/CP](../kb/luat/van-ban/nghi-dinh/56-cp-1996.md) (vanban-3258): thiếu Điều 7
- [07/1997/QHX](../kb/luat/van-ban/luat/07-1997-qhx.md) (vanban-3327): thiếu Điều 10, thiếu Điều 106
- [07/1997/QH](../kb/luat/van-ban/luat/07-1997-qh.md) (vanban-3342): thiếu Điều 106
- [126/2007/NĐ-CP](../kb/luat/van-ban/nghi-dinh/126-2007-nd-cp.md) (vanban-34839): thiếu Điều 16
- [56/2007/NQ-CP](../kb/luat/van-ban/nghi-quyet/56-2007-nq-cp.md) (vanban-48015): thiếu Điều 2
- [08/1998/QH](../kb/luat/van-ban/luat/08-1998-qh.md) (vanban-5604): thiếu Điều 48
- [50/2008/NĐ-CP](../kb/luat/van-ban/nghi-dinh/50-2008-nd-cp.md) (vanban-63878): thiếu Điều 15
- [11/2008/NQ-CP](../kb/luat/van-ban/nghi-quyet/11-2008-nq-cp.md) (vanban-64961): thiếu Điều 2
- [12/CP](../kb/luat/van-ban/nghi-dinh/12-cp-1997.md) (vanban-6666): thiếu Điều 20
- [55/CP](../kb/luat/van-ban/nghi-dinh/55-cp-1996.md) (vanban-6875): thiếu Điều 3
- [51/CP](../kb/luat/van-ban/nghi-dinh/51-cp-1997.md) (vanban-6889): thiếu Điều 17
- [16/1999/QH10](../kb/luat/van-ban/luat/16-1999-qh10.md) (vanban-7231): thiếu Điều 15
- [40/2009/QH12](../kb/luat/van-ban/luat/40-2009-qh12.md) (vanban-92348): thiếu Điều 36
- [05/2010/NĐ-CP](../kb/luat/van-ban/nghi-dinh/05-2010-nd-cp.md) (vanban-92824): thiếu Điều 5
- [64/2001/NĐ-CP](../kb/luat/van-ban/nghi-dinh/64-2001-nd-cp.md) (vanban-9738): thiếu Điều 17
- [193-CP](../kb/luat/van-ban/nghi-dinh/193-cp-1994-vbpl-10185.md) (vbpl-10185): thiếu Điều 3
- [127/2024/NĐ-CP](../kb/luat/van-ban/nghi-dinh/127-2024-nd-cp.md) (vbpl-170381): thiếu Điều 2–3
- [Không số](../kb/luat/van-ban/luat/khong-so-1989.md) (vbpl-25506): thiếu Điều 32

## Không bắt đầu từ Điều 1

- [2224/BYT-TCDS](../kb/luat/van-ban/cong-van/2224-byt-tcds-2011.md) (congbao-10279): điều đầu tiên là Điều 4
- [92/2015/QH13](../kb/luat/van-ban/nghi-quyet/92-2015-qh13.md) (congbao-13900): điều đầu tiên là Điều 2
- [95/2015/QH13](../kb/luat/van-ban/nghi-quyet/95-2015-qh13.md) (congbao-14844): điều đầu tiên là Điều 2
- [91/2015/QH13](../kb/luat/van-ban/nghi-quyet/91-2015-qh13.md) (congbao-14952): điều đầu tiên là Điều 2
- [111/2015/QH13](../kb/luat/van-ban/nghi-quyet/111-2015-qh13.md) (congbao-18257): điều đầu tiên là Điều 2
- [03/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/03-vbhn-vpqh-2016.md) (congbao-19602): điều đầu tiên là Điều 4
- [03/VBHN-BCT](../kb/luat/van-ban/van-ban-hop-nhat/03-vbhn-bct-2016.md) (congbao-19969): điều đầu tiên là Điều 5
- [04/VBHN-BCT](../kb/luat/van-ban/van-ban-hop-nhat/04-vbhn-bct-2016.md) (congbao-19971): điều đầu tiên là Điều 5
- [09/VBHN-BCT](../kb/luat/van-ban/van-ban-hop-nhat/09-vbhn-bct-2016.md) (congbao-19978): điều đầu tiên là Điều 4
- [11/VBHN-BCT](../kb/luat/van-ban/van-ban-hop-nhat/11-vbhn-bct-2016.md) (congbao-19980): điều đầu tiên là Điều 5
- [30/VBHN-NHNN](../kb/luat/van-ban/van-ban-hop-nhat/30-vbhn-nhnn-2016.md) (congbao-20330): điều đầu tiên là Điều 3
- [35/VBHN-NHNN](../kb/luat/van-ban/van-ban-hop-nhat/35-vbhn-nhnn-2016.md) (congbao-20363): điều đầu tiên là Điều 3
- [36/VBHN-NHNN](../kb/luat/van-ban/van-ban-hop-nhat/36-vbhn-nhnn-2016.md) (congbao-20374): điều đầu tiên là Điều 4
- [40/VBHN-NHNN](../kb/luat/van-ban/van-ban-hop-nhat/40-vbhn-nhnn-2016.md) (congbao-20420): điều đầu tiên là Điều 4
- [41/VBHN-NHNN](../kb/luat/van-ban/van-ban-hop-nhat/41-vbhn-nhnn-2016.md) (congbao-20422): điều đầu tiên là Điều 4
- [13/VBHN-BCT](../kb/luat/van-ban/van-ban-hop-nhat/13-vbhn-bct-2016.md) (congbao-20581): điều đầu tiên là Điều 3
- [03/VBHN-BCA](../kb/luat/van-ban/van-ban-hop-nhat/03-vbhn-bca-2016.md) (congbao-20599): điều đầu tiên là Điều 5
- [14/2016/QH14](../kb/luat/van-ban/nghi-quyet/14-2016-qh14.md) (congbao-20642): điều đầu tiên là Điều 3
- [13/VBHN-BTC](../kb/luat/van-ban/van-ban-hop-nhat/13-vbhn-btc-2016.md) (congbao-20795): điều đầu tiên là Điều 5
- [45/VBHN-NHNN](../kb/luat/van-ban/van-ban-hop-nhat/45-vbhn-nhnn-2016.md) (congbao-21163): điều đầu tiên là Điều 3
- [16/VBHN-BTC](../kb/luat/van-ban/van-ban-hop-nhat/16-vbhn-btc-2016.md) (congbao-21253): điều đầu tiên là Điều 3
- [13/VBHN-BNNPTNT](../kb/luat/van-ban/van-ban-hop-nhat/13-vbhn-bnnptnt-2016.md) (congbao-21364): điều đầu tiên là Điều 4
- [47/VBHN-NHNN](../kb/luat/van-ban/van-ban-hop-nhat/47-vbhn-nhnn-2016.md) (congbao-21369): điều đầu tiên là Điều 4
- [49/VBHN-NHNN](../kb/luat/van-ban/van-ban-hop-nhat/49-vbhn-nhnn-2016.md) (congbao-21384): điều đầu tiên là Điều 3
- [32/2016/QH14](../kb/luat/van-ban/nghi-quyet/32-2016-qh14.md) (congbao-21830): điều đầu tiên là Điều 2
- [333/2017/UBTVQH14](../kb/luat/van-ban/nghi-quyet/333-2017-ubtvqh14.md) (congbao-22219): điều đầu tiên là Điều 2
- [53/2013/NĐ-CP](../kb/luat/van-ban/nghi-dinh/53-2013-nd-cp.md) (congbao-2540): điều đầu tiên là Điều 2
- [132/2025/NĐ-CP](../kb/luat/van-ban/nghi-dinh/132-2025-nd-cp.md) (congbao-45068): điều đầu tiên là Điều 3
- [325/2025/NĐ-CP](../kb/luat/van-ban/nghi-dinh/325-2025-nd-cp.md) (congbao-46867): điều đầu tiên là Điều 2
- [66.23/2026/NQ-CP](../kb/luat/van-ban/nghi-quyet/66-23-2026-nq-cp.md) (congbao-470173): điều đầu tiên là Điều 3
- [1605/TTg-KGVX](../kb/luat/van-ban/cong-van/1605-ttg-kgvx-2013.md) (congbao-8680): điều đầu tiên là Điều 4
- [30/2003/NĐ-CP](../kb/luat/van-ban/nghi-dinh/30-2003-nd-cp.md) (vanban-11744): điều đầu tiên là Điều 2
- [100/2004/NĐ-CP](../kb/luat/van-ban/nghi-dinh/100-2004-nd-cp.md) (vanban-12674): điều đầu tiên là Điều 2
- [88/NĐ-CP](../kb/luat/van-ban/nghi-dinh/88-nd-cp-2006.md) (vanban-15698): điều đầu tiên là Điều 2
- [99/2006/NĐ-CP](../kb/luat/van-ban/nghi-dinh/99-2006-nd-cp.md) (vanban-15935): điều đầu tiên là Điều 2
- [564/2018/UBTVQH14](../kb/luat/van-ban/nghi-quyet/564-2018-ubtvqh14.md) (vanban-194794): điều đầu tiên là Điều 2
- [255/2025/QH15](../kb/luat/van-ban/nghi-quyet/255-2025-qh15.md) (vanban-216740): điều đầu tiên là Điều 2
- [256/2025/QH15](../kb/luat/van-ban/nghi-quyet/256-2025-qh15.md) (vanban-216741): điều đầu tiên là Điều 2
- [57/2026/QH16](../kb/luat/van-ban/luat/57-2026-qh16.md) (vanban-220523): điều đầu tiên là Điều 2
- [10/CP](../kb/luat/van-ban/nghi-dinh/10-cp-1996.md) (vanban-3135): điều đầu tiên là Điều 7
- [55/CP](../kb/luat/van-ban/nghi-dinh/55-cp-1996.md) (vanban-6875): điều đầu tiên là Điều 2
- [12/2001/NĐ-CP](../kb/luat/van-ban/nghi-dinh/12-2001-nd-cp.md) (vanban-8771): điều đầu tiên là Điều 2
- [08/NĐ-CP](../kb/luat/van-ban/nghi-dinh/08-nd-cp-2007.md) (vbpl-13683): điều đầu tiên là Điều 2
- [131/2002/NQ-UBTVQH10](../kb/luat/van-ban/nghi-quyet/131-2002-nq-ubtvqh10.md) (vbpl-21952): điều đầu tiên là Điều 2

## Không thấy câu kết "... thông qua"

- [68/LCT/HĐNN8](../kb/luat/van-ban/hien-phap/68-lct-hdnn8-1992.md) (vanban-1671): không thấy câu "... thông qua ngày ..." (Điều cuối: 147)
- [12/2017/QH14](../kb/luat/van-ban/luat/12-2017-qh14.md) (vanban-190507): không thấy câu "... thông qua ngày ..." (Điều cuối: 3)
- [81/2025/QH15](../kb/luat/van-ban/luat/81-2025-qh15.md) (vanban-214577): không thấy câu "... thông qua ngày ..." (Điều cuối: 3)
- [92/2025/QH15](../kb/luat/van-ban/luat/92-2025-qh15.md) (vanban-214589): không thấy câu "... thông qua ngày ..." (Điều cuối: 27)
- [62/2026/QH16](../kb/luat/van-ban/luat/62-2026-qh16.md) (vanban-220405): không thấy câu "... thông qua ngày ..." (Điều cuối: 3)
- [57/2026/QH16](../kb/luat/van-ban/luat/57-2026-qh16.md) (vanban-220523): không thấy câu "... thông qua ngày ..." (Điều cuối: 5)
- [31/2026/QH16](../kb/luat/van-ban/luat/31-2026-qh16.md) (vanban-220643): không thấy câu "... thông qua ngày ..." (Điều cuối: 31)
- [34/2026/QH16](../kb/luat/van-ban/luat/34-2026-qh16.md) (vanban-220646): không thấy câu "... thông qua ngày ..." (Điều cuối: 3)
- [37/2026/QH16](../kb/luat/van-ban/luat/37-2026-qh16.md) (vanban-220650): không thấy câu "... thông qua ngày ..." (Điều cuối: 47)
- [39/2026/QH16](../kb/luat/van-ban/luat/39-2026-qh16.md) (vanban-220652): không thấy câu "... thông qua ngày ..." (Điều cuối: 28)
- [40/2026/QH16](../kb/luat/van-ban/luat/40-2026-qh16.md) (vanban-220653): không thấy câu "... thông qua ngày ..." (Điều cuối: 131)
- [42/2026/QH16](../kb/luat/van-ban/luat/42-2026-qh16.md) (vanban-220655): không thấy câu "... thông qua ngày ..." (Điều cuối: 4)
- [43/2026/QH16](../kb/luat/van-ban/luat/43-2026-qh16.md) (vanban-220656): không thấy câu "... thông qua ngày ..." (Điều cuối: 45)
- [48/2026/QH16](../kb/luat/van-ban/luat/48-2026-qh16.md) (vanban-220661): không thấy câu "... thông qua ngày ..." (Điều cuối: 63)
- [49/2026/QH16](../kb/luat/van-ban/luat/49-2026-qh16.md) (vanban-220662): không thấy câu "... thông qua ngày ..." (Điều cuối: 33)
- [54/2026/QH16](../kb/luat/van-ban/luat/54-2026-qh16.md) (vanban-220667): không thấy câu "... thông qua ngày ..." (Điều cuối: 8)
- [55/2026/QH16](../kb/luat/van-ban/luat/55-2026-qh16.md) (vanban-220669): không thấy câu "... thông qua ngày ..." (Điều cuối: 1)
- [60/2026/QH16](../kb/luat/van-ban/luat/60-2026-qh16.md) (vanban-220674): không thấy câu "... thông qua ngày ..." (Điều cuối: 59)
- [101-SL/L003](../kb/luat/van-ban/luat/101-sl-l003-1957.md) (vbpl-1032): không thấy câu "... thông qua ngày ..." (Điều cuối: 10)
- [Không số](../kb/luat/van-ban/luat/khong-so-1953.md) (vbpl-1105): không thấy câu "... thông qua ngày ..." (Điều cuối: 38)

## File nguồn chỉ có trang bìa / lệnh công bố

- [79/CP-KGVX](../kb/luat/van-ban/dinh-chinh/79-cp-kgvx-2011.md) (congbao-11146): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [73/2014/QH13](../kb/luat/van-ban/nghi-quyet/73-2014-qh13.md) (congbao-11588): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [230/CP-KGVX](../kb/luat/van-ban/cong-van/230-cp-kgvx-2015.md) (congbao-11849): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [02/2011/QH13](../kb/luat/van-ban/nghi-quyet/02-2011-qh13.md) (congbao-11986): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [05/2011/QH13](../kb/luat/van-ban/nghi-quyet/05-2011-qh13.md) (congbao-11990): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [764/BYT-DP](../kb/luat/van-ban/dinh-chinh/764-byt-dp-2012.md) (congbao-15117): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [9013/BGDĐT-NGCBQLGD](../kb/luat/van-ban/cong-van/9013-bgddt-ngcbqlgd-2012.md) (congbao-1568): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [461/BYT-ATTP](../kb/luat/van-ban/cong-van/461-byt-attp-2013.md) (congbao-1632): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [7131/BYT-VPB1](../kb/luat/van-ban/cong-van/7131-byt-vpb1-2015.md) (congbao-17468): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn. Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn.
- [108/2015/QH13](../kb/luat/van-ban/nghi-quyet/108-2015-qh13.md) (congbao-18256): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1074/2015/UBTVQH13](../kb/luat/van-ban/nghi-quyet/1074-2015-ubtvqh13.md) (congbao-18357): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1083/2015/UBTVQH13](../kb/luat/van-ban/nghi-quyet/1083-2015-ubtvqh13.md) (congbao-18475): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1129/2016/UBTVQH13](../kb/luat/van-ban/nghi-quyet/1129-2016-ubtvqh13.md) (congbao-18822): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn. Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn.
- [86/CP-NC](../kb/luat/van-ban/cong-van/86-cp-nc-2016.md) (congbao-19355): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [119/2016/QH13](../kb/luat/van-ban/nghi-quyet/119-2016-qh13.md) (congbao-19455): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [120/2016/QH13](../kb/luat/van-ban/nghi-quyet/120-2016-qh13.md) (congbao-19456): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [121/2016/QH13](../kb/luat/van-ban/nghi-quyet/121-2016-qh13.md) (congbao-19457): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [122/2016/QH13](../kb/luat/van-ban/nghi-quyet/122-2016-qh13.md) (congbao-19458): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [123/2016/QH13](../kb/luat/van-ban/nghi-quyet/123-2016-qh13.md) (congbao-19459): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [124/2016/QH13](../kb/luat/van-ban/nghi-quyet/124-2016-qh13.md) (congbao-19460): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [125/2016/QH13](../kb/luat/van-ban/nghi-quyet/125-2016-qh13.md) (congbao-19461): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [132/2016/QH13](../kb/luat/van-ban/nghi-quyet/132-2016-qh13.md) (congbao-19473): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn. Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn.
- [133/2016/QH13](../kb/luat/van-ban/nghi-quyet/133-2016-qh13.md) (congbao-19474): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn. Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn.
- [136/2016/QH13](../kb/luat/van-ban/nghi-quyet/136-2016-qh13.md) (congbao-19475): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn. Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn.
- [137/2016/QH13](../kb/luat/van-ban/nghi-quyet/137-2016-qh13.md) (congbao-19476): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [139/2016/QH13](../kb/luat/van-ban/nghi-quyet/139-2016-qh13.md) (congbao-19524): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn. Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn.
- [140/2016/QH13](../kb/luat/van-ban/nghi-quyet/140-2016-qh13.md) (congbao-19525): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn. Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn.
- [141/2016/QH13](../kb/luat/van-ban/nghi-quyet/141-2016-qh13.md) (congbao-19526): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn. Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn.
- [143/2016/QH13](../kb/luat/van-ban/nghi-quyet/143-2016-qh13.md) (congbao-19528): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn. Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn.
- [135/2016/QH13](../kb/luat/van-ban/nghi-quyet/135-2016-qh13.md) (congbao-19547): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn. Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn.
- [10/2016/L-CTN](../kb/luat/van-ban/lenh/10-2016-l-ctn.md) (congbao-19933): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [437/NQ-UBTVQH14](../kb/luat/van-ban/nghi-quyet/437-nq-ubtvqh14-2017.md) (congbao-24996): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [01/2018/UBTVQH14](../kb/luat/van-ban/phap-lenh/01-2018-ubtvqh14.md) (congbao-27998): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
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
- [122/2021/NĐ-CP](../kb/luat/van-ban/nghi-dinh/122-2021-nd-cp.md) (congbao-36412): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [12/2021/UBTVQH15](../kb/luat/van-ban/nghi-quyet/12-2021-ubtvqh15.md) (congbao-36426): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [50/2022/QH15](../kb/luat/van-ban/nghi-quyet/50-2022-qh15.md) (congbao-37451): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [73/NQ-CP](../kb/luat/van-ban/nghi-quyet/73-nq-cp-2023.md) (congbao-39288): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [104/2023/QH15](../kb/luat/van-ban/nghi-quyet/104-2023-qh15.md) (congbao-40571): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [105/2023/QH15](../kb/luat/van-ban/nghi-quyet/105-2023-qh15.md) (congbao-40572): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1346/BCA-C61](../kb/luat/van-ban/dinh-chinh/1346-bca-c61-2013.md) (congbao-4072): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [40/CT-TTg](../kb/luat/van-ban/chi-thi/40-ct-ttg-2024.md) (congbao-43056): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [42/CT-TTg](../kb/luat/van-ban/chi-thi/42-ct-ttg-2024.md) (congbao-43184): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1275/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1275-nq-ubtvqh15-2024.md) (congbao-43205): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1290/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1290-nq-ubtvqh15-2024.md) (congbao-43218): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [739/BCT-CNN](../kb/luat/van-ban/cong-van/739-bct-cnn-2014.md) (congbao-4353): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn. Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn.
- [47/CT-TTg](../kb/luat/van-ban/chi-thi/47-ct-ttg-2024.md) (congbao-43656): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1337/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1337-nq-ubtvqh15-2024.md) (congbao-43675): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1338/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1338-nq-ubtvqh15-2024.md) (congbao-43683): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1339/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1339-nq-ubtvqh15-2024.md) (congbao-43704): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [11/NQ-CP](../kb/luat/van-ban/nghi-quyet/11-nq-cp-2025.md) (congbao-43899): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1364/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1364-nq-ubtvqh15-2025.md) (congbao-43979): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1546/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1546-nq-ubtvqh15-2025.md) (congbao-44480): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1547/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1547-nq-ubtvqh15-2025.md) (congbao-44481): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1548/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1548-nq-ubtvqh15-2025.md) (congbao-44488): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1549/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1549-nq-ubtvqh15-2025.md) (congbao-44489): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1592/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1592-nq-ubtvqh15-2025.md) (congbao-44768): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1593/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1593-nq-ubtvqh15-2025.md) (congbao-44769): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1605/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1605-nq-ubtvqh15-2025.md) (congbao-44770): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1615/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1615-nq-ubtvqh15-2025.md) (congbao-44868): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1618/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1618-nq-ubtvqh15-2025.md) (congbao-44869): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1619/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1619-nq-ubtvqh15-2025.md) (congbao-44870): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1635/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1635-nq-ubtvqh15-2025.md) (congbao-44871): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1639/NQ-UBTVQH5](../kb/luat/van-ban/nghi-quyet/1639-nq-ubtvqh5-2025.md) (congbao-44977): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1691/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1691-nq-ubtvqh15-2025.md) (congbao-45232): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1692/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1692-nq-ubtvqh15-2025.md) (congbao-45233): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1695/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1695-nq-ubtvqh15-2025.md) (congbao-45234): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1696/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1696-nq-ubtvqh15-2025.md) (congbao-45235): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [205/2025/QH15](../kb/luat/van-ban/nghi-quyet/205-2025-qh15.md) (congbao-45394): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [227/2025/QH15](../kb/luat/van-ban/nghi-quyet/227-2025-qh15.md) (congbao-45414): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1745/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1745-nq-ubtvqh15-2025.md) (congbao-45425): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1751/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1751-nq-ubtvqh15-2025.md) (congbao-45426): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1752/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1752-nq-ubtvqh15-2025.md) (congbao-45427): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [223/2025/QH15](../kb/luat/van-ban/nghi-quyet/223-2025-qh15.md) (congbao-45610): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1773/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1773-nq-ubtvqh15-2025.md) (congbao-45742): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1776/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1776-nq-ubtvqh15-2025.md) (congbao-45743): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1777/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1777-nq-ubtvqh15-2025.md) (congbao-45744): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [253/NQ-CP](../kb/luat/van-ban/nghi-quyet/253-nq-cp-2025.md) (congbao-45840): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1801/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1801-nq-ubtvqh15-2025.md) (congbao-46057): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1849/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1849-nq-ubtvqh15-2025.md) (congbao-46383): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1861/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1861-nq-ubtvqh15-2025.md) (congbao-46384): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1865/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1865-nq-ubtvqh15-2025.md) (congbao-46495): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1866/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1866-nq-ubtvqh15-2025.md) (congbao-46496): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1869/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1869-nq-ubtvqh15-2025.md) (congbao-46497): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1870/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1870-nq-ubtvqh15-2025.md) (congbao-46498): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1872/NQ-UBTVQH1](../kb/luat/van-ban/nghi-quyet/1872-nq-ubtvqh1-2025.md) (congbao-46499): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1873/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1873-nq-ubtvqh15-2025.md) (congbao-46505): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1875/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1875-nq-ubtvqh15-2025.md) (congbao-46511): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1876/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1876-nq-ubtvqh15-2025.md) (congbao-46512): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1877/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1877-nq-ubtvqh15-2025.md) (congbao-46513): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1878/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1878-nq-ubtvqh15-2025.md) (congbao-46514): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1879/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1879-nq-ubtvqh15-2025.md) (congbao-46515): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1880/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1880-nq-ubtvqh15-2025.md) (congbao-46516): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1874/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1874-nq-ubtvqh15-2025.md) (congbao-46519): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1881/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1881-nq-ubtvqh15-2025.md) (congbao-46560): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1882/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1882-nq-ubtvqh15-2025.md) (congbao-46561): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1887/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1887-nq-ubtvqh15-2025.md) (congbao-46562): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1888/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1888-nq-ubtvqh15-2025.md) (congbao-46563): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1889/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1889-nq-ubtvqh15-2025.md) (congbao-46564): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1890/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1890-nq-ubtvqh15-2025.md) (congbao-46565): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [241/2025/QH15](../kb/luat/van-ban/nghi-quyet/241-2025-qh15.md) (congbao-46578): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [242/2025/QH15](../kb/luat/van-ban/nghi-quyet/242-2025-qh15.md) (congbao-46579): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [243/2025/QH15](../kb/luat/van-ban/nghi-quyet/243-2025-qh15.md) (congbao-46580): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1891/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1891-nq-ubtvqh15-2025.md) (congbao-46587): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [245/2025/UBTVQH15](../kb/luat/van-ban/nghi-quyet/245-2025-ubtvqh15.md) (congbao-46663): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [246/2025/UBTVQH15](../kb/luat/van-ban/nghi-quyet/246-2025-ubtvqh15.md) (congbao-46664): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1905/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1905-nq-ubtvqh15.md) (congbao-46679): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1906/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1906-nq-ubtvqh15.md) (congbao-46680): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1907/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1907-nq-ubtvqh15.md) (congbao-46681): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1908/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1908-nq-ubtvqh15.md) (congbao-46682): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1902/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1902-nq-ubtvqh15.md) (congbao-46699): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1903/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1903-nq-ubtvqh15.md) (congbao-46700): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1909/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1909-nq-ubtvqh15.md) (congbao-46701): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1910/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1910-nq-ubtvqh15.md) (congbao-46702): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1911/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1911-nq-ubtvqh15.md) (congbao-46703): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1912/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1912-nq-ubtvqh15.md) (congbao-46704): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1894/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1894-nq-ubtvqh15-2025.md) (congbao-46746): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1923/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1923-nq-ubtvqh15.md) (congbao-46816): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1927/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1927-nq-ubtvqh15.md) (congbao-46817): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1928/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1928-nq-ubtvqh15.md) (congbao-46818): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1930/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1930-nq-ubtvqh15.md) (congbao-46819): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [99/NQ-CP](../kb/luat/van-ban/nghi-quyet/99-nq-cp-2026.md) (congbao-469343): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [13/CT-TTg](../kb/luat/van-ban/chi-thi/13-ct-ttg-2026.md) (congbao-469422): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [115/NQ-CP](../kb/luat/van-ban/nghi-quyet/115-nq-cp-2026.md) (congbao-469452): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [66.23/2026/NQ-CP](../kb/luat/van-ban/nghi-quyet/66-23-2026-nq-cp.md) (congbao-470173): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [66.24/2026/NQ-CP](../kb/luat/van-ban/nghi-quyet/66-24-2026-nq-cp.md) (congbao-470174): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [312/NQ-UBTVQH16](../kb/luat/van-ban/nghi-quyet/312-nq-ubtvqh16-2026.md) (congbao-470270): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [382/NQ-UBTVQH16](../kb/luat/van-ban/nghi-quyet/382-nq-ubtvqh16-2026.md) (congbao-470271): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [386/NQ-UBTVQH16](../kb/luat/van-ban/nghi-quyet/386-nq-ubtvqh16-2026.md) (congbao-470272): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [32/2026/QH16](../kb/luat/van-ban/nghi-quyet/32-2026-qh16.md) (congbao-470275): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [33/2026/QH16](../kb/luat/van-ban/nghi-quyet/33-2026-qh16.md) (congbao-470276): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [388/NQ-UBTVQH16](../kb/luat/van-ban/nghi-quyet/388-nq-ubtvqh16-2026.md) (congbao-470313): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [401/NQ-UBTVQH16](../kb/luat/van-ban/nghi-quyet/401-nq-ubtvqh16-2026.md) (congbao-470314): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [402/NQ-UBTVQH16](../kb/luat/van-ban/nghi-quyet/402-nq-ubtvqh16-2026.md) (congbao-470315): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [403/NQ-UBTVQH16](../kb/luat/van-ban/nghi-quyet/403-nq-ubtvqh16-2026.md) (congbao-470316): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [405/NQ-UBTVQH16](../kb/luat/van-ban/nghi-quyet/405-nq-ubtvqh16-2026.md) (congbao-470317): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [282/NQ-CP](../kb/luat/van-ban/nghi-quyet/282-nq-cp-2026.md) (congbao-470551): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [325/NQ-CP](../kb/luat/van-ban/nghi-quyet/325-nq-cp-2026.md) (congbao-470803): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [336/NQ-CP](../kb/luat/van-ban/nghi-quyet/336-nq-cp-2026.md) (congbao-470870): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [404/NQ-CP](../kb/luat/van-ban/nghi-quyet/404-nq-cp-2026.md) (congbao-471983): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [18029/BTC-CST](../kb/luat/van-ban/cong-van/18029-btc-cst-2012.md) (congbao-548): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [701/TTg-KTN](../kb/luat/van-ban/cong-van/701-ttg-ktn-2013.md) (congbao-5482): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn. Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn.
- [41/2013/QH13](../kb/luat/van-ban/nghi-quyet/41-2013-qh13.md) (congbao-5527): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [42/2013/QH13](../kb/luat/van-ban/nghi-quyet/42-2013-qh13.md) (congbao-5530): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [43/2013/QH13](../kb/luat/van-ban/nghi-quyet/43-2013-qh13.md) (congbao-5531): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [9231/BKH-QLĐT](../kb/luat/van-ban/cong-van/9231-bkh-qldt-2010.md) (congbao-6854): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [260/ĐC-TTg](../kb/luat/van-ban/dinh-chinh/260-dc-ttg-2011.md) (congbao-8136): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [722/BTTTT-VP](../kb/luat/van-ban/cong-van/722-btttt-vp-2015.md) (congbao-8749): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn. Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn.
- [4126/BTC-CST](../kb/luat/van-ban/cong-van/4126-btc-cst-2014.md) (congbao-9069): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [2103/BNN-VP](../kb/luat/van-ban/cong-van/2103-bnn-vp-2011.md) (congbao-9529): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn. Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn.
- [54/2007/NQ-CP](../kb/luat/van-ban/nghi-quyet/54-2007-nq-cp.md) (vanban-46117): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.

## Chưa có toàn văn

- [41/NQ-HĐBCQG](../kb/luat/van-ban/nghi-quyet/41-nq-hdbcqg-2016.md) (congbao-19024): Chưa có file gốc để trích toàn văn; xem bản gốc theo đường dẫn nguồn (chạy `luat bo-sung-pdf` để tải PDF).
- [228/2025/NĐ-CP](../kb/luat/van-ban/nghi-dinh/228-2025-nd-cp.md) (congbao-45973): Nguồn chỉ có bản .doc (Word 97), chưa tải hoặc chưa chuyển đổi; chạy `luat chuyen-doc` (cần LibreOffice).
