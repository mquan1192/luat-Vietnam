# Luật Nhật Bản cho người Việt

Kho riêng gồm các luật Nhật Bản mà người Việt sống, làm việc ở Nhật hay cần: lao động; cư trú và visa; bảo hiểm, lương hưu, thuế; thực tập sinh và kỹ năng đặc định. Nguyên văn tiếng Nhật là căn cứ. Bản tiếng Việt là bản dịch tham khảo do kho tự soạn, không phải bản dịch chính thức của cơ quan nào.

## Tách khỏi luật Việt Nam

Dữ liệu nằm ở `data/nuoc-ngoai/jp/`, mỗi luật có trường `"nuoc": "JP"` (mã ISO 3166-1). Kho này không vào `data/van-ban/`, `data/catalog.json` hay chỉ mục của ô tìm luật Việt Nam. Văn bản không có trường `nuoc` là luật Việt Nam. Điều ước quốc tế mà Việt Nam là thành viên thuộc kho Việt Nam.

| Đường dẫn | Nội dung | Ai ghi |
|---|---|---|
| `danh-muc.json` | Luật cần lấy, chủ đề, tên tiếng Việt, tình huống | Viết tay |
| `luat/<khóa>.json` | Nguyên văn, mã phiên bản, ngày hiệu lực, các lần sửa đổi sắp thi hành | `luat nhat`, không sửa tay |
| `dich/<khóa>.txt` | Bản dịch tham khảo | Viết tay |

## Nguồn và điều khoản sử dụng (kiểm ngày 22/12/2026)

| Nguồn | Truy cập | Điều khoản | Cách dùng |
|---|---|---|---|
| e-Gov 法令検索, API v2 (`laws.e-gov.go.jp/api/2`) | API công khai, không cần khóa | [公共データ利用規約 1.0 (PDL1.0)](https://laws.e-gov.go.jp/terms/): được dùng lại và chỉnh sửa, phải ghi nguồn; bản đã chỉnh sửa phải ghi rõ là đã chỉnh sửa và không được trình bày như do nhà nước Nhật làm | Lấy nguyên văn, 1 yêu cầu/giây |
| Japanese Law Translation (Bộ Tư pháp Nhật) | Trang chủ mở được; `robots.txt` và trang điều khoản trả HTTP 403 cho công cụ tự động | Kết quả tìm kiếm cho thấy trang này cũng theo PDL1.0; chưa đọc được toàn văn điều khoản | Không tải dữ liệu, chỉ dẫn liên kết |

Bản tiếng Việt dịch thẳng từ nguyên văn tiếng Nhật, không dịch qua bản tiếng Anh.

## Phạm vi của nguyên văn

- Lấy điều khoản chính, bảng phụ lục và phụ tắc gốc (附則). Trợ cấp rút một lần cho người nước ngoài nằm ở phụ tắc: Điều 29 Luật Bảo hiểm lương hưu phúc lợi, Điều 9-3-2 Luật Lương hưu quốc dân.
- Không lấy phụ tắc của từng luật sửa đổi, chủ yếu là điều khoản chuyển tiếp.
- Luật Thuế thu nhập và Luật Thuế địa phương rất dài nên chỉ trích các điều khai trong `trich`.
- Luật Đào tạo lao động (育成就労法) dùng chung mã e-Gov với Luật Thực tập kỹ năng và thay luật này từ 01/04/2027. Kho giữ cả hai, bản mới lấy theo `tai_ngay`. Sau ngày 01/04/2027 cần bỏ mục Luật Thực tập kỹ năng, vì lúc đó bản đang hiệu lực của mã này đã là luật mới.

## Khóa điều và khóa dòng

| Khóa | Nghĩa |
|---|---|
| `36`, `36-2` | 第三十六条, 第三十六条の二 (Điều 36, Điều 36-2) |
| `f29` | Điều 29 của phụ tắc |
| `b1` | Bảng phụ lục 1 (別表第一) |
| `2`, `2.3`, `2.3.1` | Khoản 2 (項); điểm 3 khoản 2 (号); điểm con thứ nhất (イ) |
| `1.b1.2` | Khoản 1, bảng 1, hàng 2; các ô cách nhau bằng ` \| ` |

## Cách viết bản dịch

```text
~ 第一章　総則 = Chương I. Quy định chung
@ 36-2
# Tên điều bằng tiếng Việt
1: Nội dung khoản 1
1.1: Nội dung điểm 1 khoản 1
```

1. Mỗi điều đã dịch phải đủ mọi dòng của nguyên văn, không tóm tắt.
2. Chạy `luat nhat --ghi-dau` để ghi dấu của nguyên văn vào dòng `@`. Lần cập nhật sau, nguyên văn đổi thì dấu lệch và trang báo bản dịch đã cũ.
3. Chạy `luat nhat --soat`. Thiếu hoặc thừa dòng, sai số ô bảng là lỗi (mã thoát 2). Số có trong nguyên văn mà không thấy ở bản dịch được liệt kê để đọc lại.
4. Khi dịch lại một điều cũ, xóa dấu ở dòng `@` rồi làm lại bước 2.

## Trang web

| Đường dẫn | Nội dung |
|---|---|
| `/luat-nhat` | Bốn chủ đề, tình huống hay gặp, danh sách luật và số điều đã dịch |
| `/luat-nhat/<khóa>` | Các điều đã dịch, bản dịch cạnh nguyên văn; `?xem=het` hiện cả luật. Neo của điều là `#d-<khóa điều>` |
| `/luat-nhat/tim?q=` | Tìm riêng trong luật Nhật |

Câu tiếng Việt (có dấu hoặc không dấu) tìm trong các điều đã dịch. Câu có chữ Nhật tìm trong nguyên văn của mọi điều, kể cả điều chưa dịch. Cách nói quen dùng như "tăng ca", "nenkin", "visa" được đổi sang chữ dùng trong bản dịch theo bảng `DONG_NGHIA` ở `src/web/nhat.rs`.

Tình huống chỉ dẫn tới điều luật, không có câu trả lời soạn sẵn.
