# Kiểm tra độ đầy đủ của kho

Sinh tự động bởi `luat build` (module `src/kiem.rs`). Không sửa tay.

Đã kiểm 10.067 văn bản: **0 lỗi**, 165 cảnh báo. CI chạy `luat kiem-tra` và báo đỏ khi có lỗi.

| Mục | Mức | Số văn bản |
|---|---|---|
| Thiếu phần file nguồn (văn bản chia nhiều số Công báo) | Lỗi | 0 |
| Còn dòng "Xem tiếp Công báo": nội dung chưa ghép đủ | Lỗi | 0 |
| Có nội dung nhưng không tách được điều | Lỗi | 0 |
| Số điều nhảy cóc | Cảnh báo | 32 |
| Không bắt đầu từ Điều 1 | Cảnh báo | 49 |
| Không thấy câu kết "... thông qua" | Cảnh báo | 11 |
| File nguồn chỉ có trang bìa / lệnh công bố | Cảnh báo | 67 |
| Chưa có toàn văn | Cảnh báo | 6 |

## Số điều nhảy cóc

- [16/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/16-vbhn-vpqh-2013.md) (congbao-1032): thiếu Điều 62–63, thiếu Điều 80
- [973/2015/UBTVQH13](../kb/luat/van-ban/nghi-quyet/973-2015-ubtvqh13.md) (congbao-15901): thiếu Điều 3–4
- [1075/2015/UBTVQH13](../kb/luat/van-ban/nghi-quyet/1075-2015-ubtvqh13.md) (congbao-18487): thiếu Điều 73
- [102/2016/QH13](../kb/luat/van-ban/luat/102-2016-qh13.md) (congbao-19611): thiếu Điều 5
- [10/VBHN-BTC](../kb/luat/van-ban/van-ban-hop-nhat/10-vbhn-btc-2016.md) (congbao-20400): thiếu Điều 23
- [46/VBHN-NHNN](../kb/luat/van-ban/van-ban-hop-nhat/46-vbhn-nhnn-2016.md) (congbao-21366): thiếu Điều 31
- [867/NQ-UBTVQH14](../kb/luat/van-ban/nghi-quyet/867-nq-ubtvqh14-2020.md) (congbao-30673): thiếu Điều 4
- [65/2020/NĐ-CP](../kb/luat/van-ban/nghi-dinh/65-2020-nd-cp.md) (congbao-31485): thiếu Điều 20
- [126/2020/NĐ-CP](../kb/luat/van-ban/nghi-dinh/126-2020-nd-cp.md) (congbao-32310): thiếu Điều 21
- [30/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/30-vbhn-vpqh-2024.md) (congbao-42972): thiếu Điều 3
- [43/2026/NĐ-CP](../kb/luat/van-ban/nghi-dinh/43-2026-nd-cp.md) (congbao-468876): thiếu Điều 30
- [208/2026/NĐ-CP](../kb/luat/van-ban/nghi-dinh/208-2026-nd-cp.md) (congbao-469770): thiếu Điều 12–13, thiếu Điều 44
- [56/2010/QH12](../kb/luat/van-ban/luat/56-2010-qh12.md) (congbao-53): thiếu Điều 53
- [51/2002/NĐ-CP](../kb/luat/van-ban/nghi-dinh/51-2002-nd-cp.md) (vanban-10533): thiếu Điều 23
- [](../kb/luat/van-ban/hien-phap/vanban-171264.md) (vanban-171264): thiếu Điều 3–4
- [37/2026/QH16](../kb/luat/van-ban/nghi-quyet/37-2026-qh16.md) (vanban-219326): thiếu Điều 8
- [46/2026/QH16](../kb/luat/van-ban/nghi-quyet/46-2026-qh16.md) (vanban-219332): thiếu Điều 5
- [47/2026/QH16](../kb/luat/van-ban/luat/47-2026-qh16.md) (vanban-220660): thiếu Điều 58, thiếu Điều 68
- [458/2026/NĐ-CP](../kb/luat/van-ban/nghi-dinh/458-2026-nd-cp.md) (vanban-220917): thiếu Điều 4
- [151/TTg](../kb/luat/van-ban/nghi-dinh/151-ttg-1959.md) (vanban-2478): thiếu Điều 2
- [46/CP](../kb/luat/van-ban/nghi-dinh/46-cp-1995.md) (vanban-2672): thiếu Điều 39
- [42/CP](../kb/luat/van-ban/nghi-dinh/42-cp-1995.md) (vanban-2691): thiếu Điều 34
- [28/CP](../kb/luat/van-ban/nghi-dinh/28-cp-1995.md) (vanban-3018): thiếu Điều 46
- [27/CP](../kb/luat/van-ban/nghi-dinh/27-cp-1996.md) (vanban-3143): thiếu Điều 19
- [56/2007/NQ-CP](../kb/luat/van-ban/nghi-quyet/56-2007-nq-cp.md) (vanban-48015): thiếu Điều 2
- [08/1998/QH](../kb/luat/van-ban/luat/08-1998-qh.md) (vanban-5604): thiếu Điều 48
- [11/2008/NQ-CP](../kb/luat/van-ban/nghi-quyet/11-2008-nq-cp.md) (vanban-64961): thiếu Điều 2
- [12/CP](../kb/luat/van-ban/nghi-dinh/12-cp-1997.md) (vanban-6666): thiếu Điều 20
- [51/CP](../kb/luat/van-ban/nghi-dinh/51-cp-1997.md) (vanban-6889): thiếu Điều 17
- [40/2009/QH12](../kb/luat/van-ban/luat/40-2009-qh12.md) (vanban-92348): thiếu Điều 36
- [05/2010/NĐ-CP](../kb/luat/van-ban/nghi-dinh/05-2010-nd-cp.md) (vanban-92824): thiếu Điều 5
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
- [1870/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1870-nq-ubtvqh15-2025.md) (congbao-46498): điều đầu tiên là Điều 2
- [1882/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1882-nq-ubtvqh15-2025.md) (congbao-46561): điều đầu tiên là Điều 2
- [242/2025/QH15](../kb/luat/van-ban/nghi-quyet/242-2025-qh15.md) (congbao-46579): điều đầu tiên là Điều 2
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
- [53/2026/QH16](../kb/luat/van-ban/nghi-quyet/53-2026-qh16.md) (vanban-220462): điều đầu tiên là Điều 2
- [57/2026/QH16](../kb/luat/van-ban/nghi-quyet/57-2026-qh16.md) (vanban-220523): điều đầu tiên là Điều 2
- [54/2026/NQ-CP](../kb/luat/van-ban/nghi-quyet/54-2026-nq-cp.md) (vanban-221009): điều đầu tiên là Điều 2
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
- [37/2026/QH16](../kb/luat/van-ban/luat/37-2026-qh16.md) (vanban-220650): không thấy câu "... thông qua ngày ..." (Điều cuối: 47)
- [39/2026/QH16](../kb/luat/van-ban/luat/39-2026-qh16.md) (vanban-220652): không thấy câu "... thông qua ngày ..." (Điều cuối: 28)
- [48/2026/QH16](../kb/luat/van-ban/luat/48-2026-qh16.md) (vanban-220661): không thấy câu "... thông qua ngày ..." (Điều cuối: 63)
- [54/2026/QH16](../kb/luat/van-ban/luat/54-2026-qh16.md) (vanban-220667): không thấy câu "... thông qua ngày ..." (Điều cuối: 8)
- [55/2026/QH16](../kb/luat/van-ban/luat/55-2026-qh16.md) (vanban-220669): không thấy câu "... thông qua ngày ..." (Điều cuối: 1)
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
- [1346/BCA-C61](../kb/luat/van-ban/dinh-chinh/1346-bca-c61-2013.md) (congbao-4072): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1275/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1275-nq-ubtvqh15-2024.md) (congbao-43205): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1290/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1290-nq-ubtvqh15-2024.md) (congbao-43218): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [739/BCT-CNN](../kb/luat/van-ban/cong-van/739-bct-cnn-2014.md) (congbao-4353): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn. Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn.
- [1546/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1546-nq-ubtvqh15-2025.md) (congbao-44480): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1547/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1547-nq-ubtvqh15-2025.md) (congbao-44481): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1548/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1548-nq-ubtvqh15-2025.md) (congbao-44488): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1549/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1549-nq-ubtvqh15-2025.md) (congbao-44489): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1615/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1615-nq-ubtvqh15-2025.md) (congbao-44868): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1618/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1618-nq-ubtvqh15-2025.md) (congbao-44869): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1696/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1696-nq-ubtvqh15-2025.md) (congbao-45235): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1773/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1773-nq-ubtvqh15-2025.md) (congbao-45742): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1776/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1776-nq-ubtvqh15-2025.md) (congbao-45743): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1777/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1777-nq-ubtvqh15-2025.md) (congbao-45744): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1801/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1801-nq-ubtvqh15-2025.md) (congbao-46057): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1873/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1873-nq-ubtvqh15-2025.md) (congbao-46505): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1902/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1902-nq-ubtvqh15.md) (congbao-46699): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1903/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1903-nq-ubtvqh15.md) (congbao-46700): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1909/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1909-nq-ubtvqh15.md) (congbao-46701): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1910/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1910-nq-ubtvqh15.md) (congbao-46702): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1911/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1911-nq-ubtvqh15.md) (congbao-46703): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1912/NQ-UBTVQH15](../kb/luat/van-ban/nghi-quyet/1912-nq-ubtvqh15.md) (congbao-46704): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [312/NQ-UBTVQH16](../kb/luat/van-ban/nghi-quyet/312-nq-ubtvqh16-2026.md) (congbao-470270): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [32/2026/QH16](../kb/luat/van-ban/nghi-quyet/32-2026-qh16.md) (congbao-470275): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [33/2026/QH16](../kb/luat/van-ban/nghi-quyet/33-2026-qh16.md) (congbao-470276): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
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

- [525/TTg](../kb/luat/van-ban/chi-thi/525-ttg-1993.md) (vbpl-10644): File của nguồn chứa nhầm nội dung của văn bản khác nên không hiện ở đây; đối chiếu bản gốc tại nguồn.
- [02/2020/NQ-HĐTP](../kb/luat/van-ban/nghi-quyet/02-2020-nq-hdtp.md) (vbpl-147587): File của nguồn chứa nhầm nội dung của văn bản khác nên không hiện ở đây; đối chiếu bản gốc tại nguồn.
- [03/2003/CT-TTg](../kb/luat/van-ban/chi-thi/03-2003-ct-ttg.md) (vbpl-21669): File của nguồn chứa nhầm nội dung của văn bản khác nên không hiện ở đây; đối chiếu bản gốc tại nguồn.
- [28/2001/CT-TTg](../kb/luat/van-ban/chi-thi/28-2001-ct-ttg.md) (vbpl-22947): File của nguồn chứa nhầm nội dung của văn bản khác nên không hiện ở đây; đối chiếu bản gốc tại nguồn.
- [34/2002/CT-BVHTT](../kb/luat/van-ban/chi-thi/34-2002-ct-bvhtt.md) (vbpl-80491): File của nguồn chứa nhầm nội dung của văn bản khác nên không hiện ở đây; đối chiếu bản gốc tại nguồn.
- [619-TTg](../kb/luat/van-ban/chi-thi/619-ttg-1996.md) (vbpl-9095): File của nguồn chứa nhầm nội dung của văn bản khác nên không hiện ở đây; đối chiếu bản gốc tại nguồn.
