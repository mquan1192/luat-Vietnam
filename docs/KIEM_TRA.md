# Kiểm tra độ đầy đủ của kho

Sinh tự động bởi `luat build` (module `src/kiem.rs`). Không sửa tay.

Đã kiểm 6.060 văn bản: **0 lỗi**, 165 cảnh báo. CI chạy `luat kiem-tra` và báo đỏ khi có lỗi.

| Mục | Mức | Số văn bản |
|---|---|---|
| Thiếu phần file nguồn (văn bản chia nhiều số Công báo) | Lỗi | 1 |
| Còn dòng "Xem tiếp Công báo": nội dung chưa ghép đủ | Lỗi | 0 |
| Có nội dung nhưng không tách được điều | Lỗi | 0 |
| Số điều nhảy cóc | Cảnh báo | 66 |
| Không bắt đầu từ Điều 1 | Cảnh báo | 19 |
| Không thấy câu kết "... thông qua" | Cảnh báo | 13 |
| File nguồn chỉ có trang bìa / lệnh công bố | Cảnh báo | 51 |
| Chưa có toàn văn | Cảnh báo | 15 |

## Thiếu phần file nguồn (văn bản chia nhiều số Công báo)

- [236/2025/NĐ-CP](../kb/luat/van-ban/nghi-dinh/236-2025-nd-cp.md) (congbao-46114): THIẾU PHẦN: nguồn chia văn bản thành 3 file, mới có 2 file trên máy; nội dung dưới đây chưa đủ (chạy `luat bo-sung-pdf`). Nguồn chỉ có bản .doc (Word 97); nội dung trích từ bản chuyển sang .docx bằng LibreOffice. (đã chấp nhận: Phần Công báo số 1325 + 1326 trả HTTP 500 ở cả bản .doc và .pdf khi tải ngày 13/12/2026; thử lại bằng `luat bo-sung-pdf`, có file thì xóa dòng này.)

## Số điều nhảy cóc

- [16/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/16-vbhn-vpqh-2013.md) (congbao-1032): thiếu Điều 62–63, thiếu Điều 80
- [51/2015/TT-BTC](../kb/luat/van-ban/thong-tu/51-2015-tt-btc.md) (congbao-11193): thiếu Điều 15
- [18/2014/TT-BCT](../kb/luat/van-ban/thong-tu/18-2014-tt-bct.md) (congbao-11383): thiếu Điều 4, thiếu Điều 6, thiếu Điều 8, thiếu Điều 11, thiếu Điều 14, thiếu Điều 16
- [98/2011/NĐ-CP](../kb/luat/van-ban/nghi-dinh/98-2011-nd-cp.md) (congbao-1573): thiếu Điều 2, thiếu Điều 6
- [147/2013/NĐ-CP](../kb/luat/van-ban/nghi-dinh/147-2013-nd-cp.md) (congbao-1704): thiếu Điều 28
- [83/2015/NĐ-CP](../kb/luat/van-ban/nghi-dinh/83-2015-nd-cp.md) (congbao-17613): thiếu Điều 17
- [14/2016/TT-BTC](../kb/luat/van-ban/thong-tu/14-2016-tt-btc.md) (congbao-19113): thiếu Điều 5
- [102/2016/QH13](../kb/luat/van-ban/luat/102-2016-qh13.md) (congbao-19611): thiếu Điều 5, thiếu Điều 102
- [103/2016/QH13](../kb/luat/van-ban/luat/103-2016-qh13.md) (congbao-19612): thiếu Điều 13
- [10/VBHN-BTC](../kb/luat/van-ban/van-ban-hop-nhat/10-vbhn-btc-2016.md) (congbao-20400): thiếu Điều 23
- [97/2016/TT-BTC](../kb/luat/van-ban/thong-tu/97-2016-tt-btc.md) (congbao-20555): thiếu Điều 3–4
- [169/2016/TT-BTC](../kb/luat/van-ban/thong-tu/169-2016-tt-btc.md) (congbao-21527): thiếu Điều 2
- [307/2016/TT-BTC](../kb/luat/van-ban/thong-tu/307-2016-tt-btc.md) (congbao-21671): thiếu Điều 4
- [65/2020/NĐ-CP](../kb/luat/van-ban/nghi-dinh/65-2020-nd-cp.md) (congbao-31485): thiếu Điều 20
- [125/2020/NĐ-CP](../kb/luat/van-ban/nghi-dinh/125-2020-nd-cp.md) (congbao-32305): thiếu Điều 29
- [126/2020/NĐ-CP](../kb/luat/van-ban/nghi-dinh/126-2020-nd-cp.md) (congbao-32310): thiếu Điều 21
- [148/2020/NĐ-CP](../kb/luat/van-ban/nghi-dinh/148-2020-nd-cp.md) (congbao-32748): thiếu Điều 2
- [03/2022/NĐ-CP](../kb/luat/van-ban/nghi-dinh/03-2022-nd-cp.md) (congbao-36535): thiếu Điều 38
- [04/2022/NĐ-CP](../kb/luat/van-ban/nghi-dinh/04-2022-nd-cp.md) (congbao-36540): thiếu Điều 3–4
- [07/2022/NĐ-CP](../kb/luat/van-ban/nghi-dinh/07-2022-nd-cp.md) (congbao-36624): thiếu Điều 4
- [27/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/27-vbhn-vpqh-2023.md) (congbao-40485): thiếu Điều 76
- [30/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/30-vbhn-vpqh-2024.md) (congbao-42972): thiếu Điều 3
- [213/2025/NĐ-CP](../kb/luat/van-ban/nghi-dinh/213-2025-nd-cp.md) (congbao-45728): thiếu Điều 15
- [41/2026/NĐ-CP](../kb/luat/van-ban/nghi-dinh/41-2026-nd-cp.md) (congbao-468858): thiếu Điều 6
- [43/2026/NĐ-CP](../kb/luat/van-ban/nghi-dinh/43-2026-nd-cp.md) (congbao-468876): thiếu Điều 30
- [111/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/111-vbhn-vpqh-2026.md) (congbao-469594): thiếu Điều 5
- [208/2026/NĐ-CP](../kb/luat/van-ban/nghi-dinh/208-2026-nd-cp.md) (congbao-469770): thiếu Điều 12–13, thiếu Điều 44
- [56/2010/QH12](../kb/luat/van-ban/luat/56-2010-qh12.md) (congbao-53): thiếu Điều 53
- [66/2013/QĐ-TTg](../kb/luat/van-ban/quyet-dinh/66-2013-qd-ttg.md) (congbao-9531): thiếu Điều 5
- [51/2002/NĐ-CP](../kb/luat/van-ban/nghi-dinh/51-2002-nd-cp.md) (vanban-10533): thiếu Điều 23
- [56/2002/NĐ-CP](../kb/luat/van-ban/nghi-dinh/56-2002-nd-cp.md) (vanban-10589): thiếu Điều 17
- [58/2003/NĐ-CP](../kb/luat/van-ban/nghi-dinh/58-2003-nd-cp.md) (vanban-11892): thiếu Điều 19
- [70/2003/NĐ-CP](../kb/luat/van-ban/nghi-dinh/70-2003-nd-cp.md) (vanban-12008): thiếu Điều 3
- [117/2003/NĐ-CP](../kb/luat/van-ban/nghi-dinh/117-2003-nd-cp.md) (vanban-12268): thiếu Điều 34
- [118/2003/NĐ-CP](../kb/luat/van-ban/nghi-dinh/118-2003-nd-cp.md) (vanban-12281): thiếu Điều 3
- [135/2003/NĐ-CP](../kb/luat/van-ban/nghi-dinh/135-2003-nd-cp.md) (vanban-12362): thiếu Điều 2
- [93/CP](../kb/luat/van-ban/nghi-dinh/93-cp-1993.md) (vanban-14083): thiếu Điều 18
- [106/2005/NĐ-CP](../kb/luat/van-ban/nghi-dinh/106-2005-nd-cp.md) (vanban-14834): thiếu Điều 12
- [128/2005/NĐ-CP](../kb/luat/van-ban/nghi-dinh/128-2005-nd-cp.md) (vanban-14925): thiếu Điều 8
- [.](../kb/luat/van-ban/hien-phap/-2013.md) (vanban-171264): thiếu Điều 3–4
- [45/2019/QH14](../kb/luat/van-ban/luat/45-2019-qh14.md) (vanban-198540): thiếu Điều 49
- [54/2019/QH14](../kb/luat/van-ban/luat/54-2019-qh14.md) (vanban-198541): thiếu Điều 3–4, thiếu Điều 25, thiếu Điều 36, thiếu Điều 89, thiếu Điều 101, thiếu Điều 114
- [53/2019/QH14](../kb/luat/van-ban/luat/53-2019-qh14.md) (vanban-198549): thiếu Điều 7–8, thiếu Điều 10–11, thiếu Điều 27, thiếu Điều 39
- [48/2019/QH14](../kb/luat/van-ban/luat/48-2019-qh14.md) (vanban-198550): thiếu Điều 43
- [35/2018/QH14](../kb/luat/van-ban/luat/35-2018-qh14.md) (vanban-206103): thiếu Điều 11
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
- [08/1998/QH](../kb/luat/van-ban/luat/08-1998-qh.md) (vanban-5604): thiếu Điều 48
- [12/CP](../kb/luat/van-ban/nghi-dinh/12-cp-1997.md) (vanban-6666): thiếu Điều 20
- [55/CP](../kb/luat/van-ban/nghi-dinh/55-cp-1996.md) (vanban-6875): thiếu Điều 3
- [51/CP](../kb/luat/van-ban/nghi-dinh/51-cp-1997.md) (vanban-6889): thiếu Điều 17
- [16/1999/QH10](../kb/luat/van-ban/luat/16-1999-qh10.md) (vanban-7231): thiếu Điều 15, thiếu Điều 47
- [40/2009/QH12](../kb/luat/van-ban/luat/40-2009-qh12.md) (vanban-92348): thiếu Điều 36
- [64/2001/NĐ-CP](../kb/luat/van-ban/nghi-dinh/64-2001-nd-cp.md) (vanban-9738): thiếu Điều 17

## Không bắt đầu từ Điều 1

- [03/VBHN-VPQH](../kb/luat/van-ban/van-ban-hop-nhat/03-vbhn-vpqh-2016.md) (congbao-19602): điều đầu tiên là Điều 4
- [03/VBHN-BCT](../kb/luat/van-ban/van-ban-hop-nhat/03-vbhn-bct-2016.md) (congbao-19969): điều đầu tiên là Điều 5
- [03/VBHN-BCA](../kb/luat/van-ban/van-ban-hop-nhat/03-vbhn-bca-2016.md) (congbao-20599): điều đầu tiên là Điều 5
- [16/VBHN-BTC](../kb/luat/van-ban/van-ban-hop-nhat/16-vbhn-btc-2016.md) (congbao-21253): điều đầu tiên là Điều 3
- [26/2019/NĐ-CP](../kb/luat/van-ban/nghi-dinh/26-2019-nd-cp.md) (congbao-28727): điều đầu tiên là Điều 6
- [02/2024/NĐ-CP](../kb/luat/van-ban/nghi-dinh/02-2024-nd-cp.md) (congbao-41039): điều đầu tiên là Điều 4
- [132/2025/NĐ-CP](../kb/luat/van-ban/nghi-dinh/132-2025-nd-cp.md) (congbao-45068): điều đầu tiên là Điều 3
- [186/2025/NĐ-CP](../kb/luat/van-ban/nghi-dinh/186-2025-nd-cp.md) (congbao-45548): điều đầu tiên là Điều 18
- [325/2025/NĐ-CP](../kb/luat/van-ban/nghi-dinh/325-2025-nd-cp.md) (congbao-46867): điều đầu tiên là Điều 2
- [1605/TTg-KGVX](../kb/luat/van-ban/khac/1605-ttg-kgvx-2013.md) (congbao-8680): điều đầu tiên là Điều 4
- [30/2003/NĐ-CP](../kb/luat/van-ban/nghi-dinh/30-2003-nd-cp.md) (vanban-11744): điều đầu tiên là Điều 2
- [100/2004/NĐ-CP](../kb/luat/van-ban/nghi-dinh/100-2004-nd-cp.md) (vanban-12674): điều đầu tiên là Điều 2
- [88/NĐ-CP](../kb/luat/van-ban/nghi-dinh/88-nd-cp-2006.md) (vanban-15698): điều đầu tiên là Điều 2
- [53/2019/QH14](../kb/luat/van-ban/luat/53-2019-qh14.md) (vanban-198549): điều đầu tiên là Điều 3
- [48/2019/QH14](../kb/luat/van-ban/luat/48-2019-qh14.md) (vanban-198550): điều đầu tiên là Điều 2
- [67/2020/QH14](../kb/luat/van-ban/luat/67-2020-qh14.md) (vanban-202608): điều đầu tiên là Điều 2
- [10/CP](../kb/luat/van-ban/nghi-dinh/10-cp-1996.md) (vanban-3135): điều đầu tiên là Điều 7
- [55/CP](../kb/luat/van-ban/nghi-dinh/55-cp-1996.md) (vanban-6875): điều đầu tiên là Điều 2
- [12/2001/NĐ-CP](../kb/luat/van-ban/nghi-dinh/12-2001-nd-cp.md) (vanban-8771): điều đầu tiên là Điều 2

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

- [12/CT-TTg](../kb/luat/van-ban/chi-thi/12-ct-ttg-2014.md) (congbao-10595): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [79/CP-KGVX](../kb/luat/van-ban/dinh-chinh/79-cp-kgvx-2011.md) (congbao-11146): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [230/CP-KGVX](../kb/luat/van-ban/cong-van/230-cp-kgvx-2015.md) (congbao-11849): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [20/CT-TTg](../kb/luat/van-ban/chi-thi/20-ct-ttg-2014.md) (congbao-12243): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [27/CT-TTg](../kb/luat/van-ban/chi-thi/27-ct-ttg-2014.md) (congbao-12578): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [32/CT-TTg](../kb/luat/van-ban/chi-thi/32-ct-ttg-2014.md) (congbao-14565): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [08/NQ-CP](../kb/luat/van-ban/nghi-quyet/08-nq-cp-2012.md) (congbao-15398): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [20/CT-TTg](../kb/luat/van-ban/chi-thi/20-ct-ttg-2015.md) (congbao-15647): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [24/CT-TTg](../kb/luat/van-ban/chi-thi/24-ct-ttg-2015.md) (congbao-16721): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [30/CT-TTg](../kb/luat/van-ban/chi-thi/30-ct-ttg-2015.md) (congbao-18163): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [10/NQ-CP](../kb/luat/van-ban/nghi-quyet/10-nq-cp-2016.md) (congbao-19048): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [86/CP-NC](../kb/luat/van-ban/cong-van/86-cp-nc-2016.md) (congbao-19355): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [11/CT-TTg](../kb/luat/van-ban/chi-thi/11-ct-ttg-2016.md) (congbao-19406): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [16/CT-TTg](../kb/luat/van-ban/chi-thi/16-ct-ttg-2016.md) (congbao-19660): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [64/2016/TT-BQP](../kb/luat/van-ban/thong-tu/64-2016-tt-bqp.md) (congbao-19720): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [10/2016/L-CTN](../kb/luat/van-ban/lenh/10-2016-l-ctn.md) (congbao-19933): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [144/2016/QH13](../kb/luat/van-ban/nghi-quyet/144-2016-qh13.md) (congbao-19934): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [54/NQ-CP](../kb/luat/van-ban/nghi-quyet/54-nq-cp-2016.md) (congbao-19998): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [28/2016/QH14](../kb/luat/van-ban/nghi-quyet/28-2016-qh14.md) (congbao-21522): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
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
- [09/2021/NĐ-CP](../kb/luat/van-ban/nghi-dinh/09-2021-nd-cp.md) (congbao-33226): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [98/2021/NĐ-CP](../kb/luat/van-ban/nghi-dinh/98-2021-nd-cp.md) (congbao-34803): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [122/2021/NĐ-CP](../kb/luat/van-ban/nghi-dinh/122-2021-nd-cp.md) (congbao-36412): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [142/2021/NĐ-CP](../kb/luat/van-ban/nghi-dinh/142-2021-nd-cp.md) (congbao-36488): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [135/2021/NĐ-CP](../kb/luat/van-ban/nghi-dinh/135-2021-nd-cp.md) (congbao-36493): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [143/2021/NĐ-CP](../kb/luat/van-ban/nghi-dinh/143-2021-nd-cp.md) (congbao-36494): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [19/2022/NĐ-CP](../kb/luat/van-ban/nghi-dinh/19-2022-nd-cp.md) (congbao-36837): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [37/CT-TTg](../kb/luat/van-ban/chi-thi/37-ct-ttg-2014.md) (congbao-3701): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [1346/BCA-C61](../kb/luat/van-ban/dinh-chinh/1346-bca-c61-2013.md) (congbao-4072): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [739/BCT-CNN](../kb/luat/van-ban/cong-van/739-bct-cnn-2014.md) (congbao-4353): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [327/2025/NĐ-CP](../kb/luat/van-ban/nghi-dinh/327-2025-nd-cp.md) (congbao-46868): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [54/2013/NĐ-CP](../kb/luat/van-ban/nghi-dinh/54-2013-nd-cp.md) (congbao-5464): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [15/CT-TTg](../kb/luat/van-ban/chi-thi/15-ct-ttg-2013.md) (congbao-6504): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [269/CĐ-TTg](../kb/luat/van-ban/cong-dien/269-cd-ttg-2015.md) (congbao-6897): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [16/CT-TTg](../kb/luat/van-ban/chi-thi/16-ct-ttg-2013.md) (congbao-7179): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [06/CT-TTg](../kb/luat/van-ban/chi-thi/06-ct-ttg-2014.md) (congbao-8062): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [51/2012/NĐ-CP](../kb/luat/van-ban/nghi-dinh/51-2012-nd-cp.md) (congbao-8174): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [09/CT-TTg](../kb/luat/van-ban/chi-thi/09-ct-ttg-2014.md) (congbao-9547): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.
- [532/TTg](../kb/luat/van-ban/nghi-dinh/532-ttg-1955.md) (vanban-1114): File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.

## Chưa có toàn văn

- [85/2014/NĐ-CP](../kb/luat/van-ban/nghi-dinh/85-2014-nd-cp.md) (congbao-13095): Chưa có file gốc để trích toàn văn; xem bản gốc theo đường dẫn nguồn (chạy `luat bo-sung-pdf` để tải PDF).
- [105/2016/TTLT-BQP-BCA-BLĐTBXH](../kb/luat/van-ban/thong-tu-lien-tich/105-2016-ttlt-bqp-bca-bldtbxh.md) (congbao-21358): Chưa có file gốc để trích toàn văn; xem bản gốc theo đường dẫn nguồn (chạy `luat bo-sung-pdf` để tải PDF).
- [39/2019/NĐ-CP](../kb/luat/van-ban/nghi-dinh/39-2019-nd-cp.md) (congbao-28964): Nguồn chỉ có bản .doc (Word 97), chưa tải hoặc chưa chuyển đổi; chạy `luat chuyen-doc` (cần LibreOffice).
- [64/2020/NĐ-CP](../kb/luat/van-ban/nghi-dinh/64-2020-nd-cp.md) (congbao-31495): Nguồn chỉ có bản .doc (Word 97), chưa tải hoặc chưa chuyển đổi; chạy `luat chuyen-doc` (cần LibreOffice).
- [148/2021/NĐ-CP](../kb/luat/van-ban/nghi-dinh/148-2021-nd-cp.md) (congbao-36528): Nguồn chỉ có bản .doc (Word 97), chưa tải hoặc chưa chuyển đổi; chạy `luat chuyen-doc` (cần LibreOffice).
- [204/2025/NĐ-CP](../kb/luat/van-ban/nghi-dinh/204-2025-nd-cp.md) (congbao-45614): Nguồn chỉ có bản .doc (Word 97), chưa tải hoặc chưa chuyển đổi; chạy `luat chuyen-doc` (cần LibreOffice).
- [228/2025/NĐ-CP](../kb/luat/van-ban/nghi-dinh/228-2025-nd-cp.md) (congbao-45973): Nguồn chỉ có bản .doc (Word 97), chưa tải hoặc chưa chuyển đổi; chạy `luat chuyen-doc` (cần LibreOffice).
- [243/2025/NĐ-CP](../kb/luat/van-ban/nghi-dinh/243-2025-nd-cp.md) (congbao-46228): Nguồn chỉ có bản .doc/.rtf, chưa chuyển đổi được; chạy `luat chuyen-doc` (cần LibreOffice).
- [286/2025/NĐ-CP](../kb/luat/van-ban/nghi-dinh/286-2025-nd-cp.md) (congbao-46545): Nguồn chỉ có bản .doc (Word 97), chưa tải hoặc chưa chuyển đổi; chạy `luat chuyen-doc` (cần LibreOffice).
- [63/2026/NĐ-CP](../kb/luat/van-ban/nghi-dinh/63-2026-nd-cp.md) (congbao-469037): Chưa có file gốc để trích toàn văn; xem bản gốc theo đường dẫn nguồn (chạy `luat bo-sung-pdf` để tải PDF).
- [262/2026/NĐ-CP](../kb/luat/van-ban/nghi-dinh/262-2026-nd-cp.md) (congbao-469923): Chưa có file gốc để trích toàn văn; xem bản gốc theo đường dẫn nguồn (chạy `luat bo-sung-pdf` để tải PDF).
- [85/2011/TT-BNNPTNT](../kb/luat/van-ban/thong-tu/85-2011-tt-bnnptnt.md) (congbao-6820): Chưa có file gốc để trích toàn văn; xem bản gốc theo đường dẫn nguồn (chạy `luat bo-sung-pdf` để tải PDF).
- [21/2002/NĐ-CP](../kb/luat/van-ban/nghi-dinh/21-2002-nd-cp.md) (vanban-10387): Nguồn chỉ có bản .doc/.rtf, chưa chuyển đổi được; chạy `luat chuyen-doc` (cần LibreOffice).
- [205/2004/NĐ-CP](../kb/luat/van-ban/nghi-dinh/205-2004-nd-cp.md) (vanban-13649): Nguồn chỉ có bản .doc/.rtf, chưa chuyển đổi được; chạy `luat chuyen-doc` (cần LibreOffice).
- [204/2004/NĐ-CP](../kb/luat/van-ban/nghi-dinh/204-2004-nd-cp.md) (vanban-13651): Nguồn chỉ có bản .doc/.rtf, chưa chuyển đổi được; chạy `luat chuyen-doc` (cần LibreOffice).
