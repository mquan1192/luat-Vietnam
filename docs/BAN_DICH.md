# Bản dịch tham khảo tiếng Anh, tiếng Nhật của luật Việt Nam

Dành cho các điều người nước ngoài ở Việt Nam hay cần, thuộc bốn nhóm: lao động, cư trú, doanh nghiệp, thuế. Tiếng Việt là bản gốc. Bản dịch do máy soạn, chưa có người có chuyên môn soát, nên trang luôn ghi lưu ý này.

## Hiện ở đâu

- `/en/ban-dich`, `/ja/ban-dich`: danh sách luật và điều đã dịch, có lối vào ở trang chủ bản Anh, Nhật.
- `/en/van-ban/<mã>`, `/ja/van-ban/<mã>`: đoạn dịch đứng cạnh nguyên văn (điện thoại: đứng trên nguyên văn). Điều chưa dịch chỉ có tiếng Việt.
- Bản tiếng Việt của trang văn bản không đổi.

## Dữ liệu

Mỗi văn bản một file `data/ban-dich/<mã văn bản>.txt`:

```
// ghi chú
= nhom lao-dong
= e Labour Code
= j 労働法典

@ 24
#e Probation
#j 試用
!e lưu ý riêng của điều, không bắt buộc
!j 条に固有の注意書き(任意)
1e dòng thứ nhất của điều
1j 第1行
```

- Nhóm: `lao-dong`, `cu-tru`, `doanh-nghiep`, `thue`.
- Số dòng là thứ tự trong `noi_dung` của điều ở `data/van-ban/<mã>.json`. Không ghi "1.", "a)" ở đầu dòng, trang tự thêm theo nguyên văn. Dòng bảng giữ nguyên số ô `|`.
- `!e`, `!j`: dùng khi luật sau đã sửa hoặc sắp sửa điều này mà nguyên văn trong kho chưa có.

## Thêm hoặc sửa bản dịch

1. Kiểm điều đó có bị luật sau sửa chưa. Đã sửa nhiều thì chọn văn bản hợp nhất hoặc bỏ qua; sửa ít thì ghi `!e`, `!j`.
2. Viết bản dịch, rồi chạy `luat ban-dich --ghi-dau` để ghi dấu nguyên văn vào dòng `@`.
3. `luat ban-dich` phải báo 0 lỗi: đủ dòng, đủ số, đúng số ô bảng ở cả hai thứ tiếng. `cargo test` cũng kiểm việc này.

Nguyên văn trong kho đổi thì dấu lệch: trang tự báo bản dịch có thể đã cũ và lệnh trên liệt kê điều cần dịch lại. Dịch lại xong, xóa dấu ở dòng `@` rồi chạy lại `--ghi-dau`.

## Thuật ngữ

| Tiếng Việt | Tiếng Anh | Tiếng Nhật |
|---|---|---|
| người lao động | employee | 労働者 |
| người sử dụng lao động | employer | 使用者 |
| giấy phép lao động | work permit | 労働許可証 |
| khoản, điểm | clause, point | 第n項, a号 |
| thành viên góp vốn | member | 社員 |
| vốn điều lệ | charter capital | 定款資本 |
| cơ sở thường trú | permanent establishment | 恒久的施設 |
| mã số thuế | tax code | 税務コード |
