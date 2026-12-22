# Giao diện tiếng Anh, tiếng Nhật

## Cách hoạt động

- Hàm dựng trang chỉ viết tiếng Việt. Yêu cầu tới `/en/...` hoặc `/ja/...` được dựng như trang gốc, rồi `src/web/da_ngu.rs` dịch HTML theo từ điển và gắn tiền tố ngôn ngữ vào liên kết trong trang.
- Từ điển nằm ở `src/web/dich/*.txt`, tách theo phần của trang. `js.txt` dành riêng cho `app.js`.
- Nội dung luật giữ nguyên tiếng Việt; một số điều có bản dịch tham khảo đặt cạnh, xem [BAN_DICH.md](BAN_DICH.md). Câu chưa có trong từ điển cũng hiện tiếng Việt, trang không hỏng.
- Trang văn bản và trang kết quả tìm ở bản Anh, Nhật trỏ `canonical` về bản tiếng Việt. Các trang mà phần lớn nội dung là giao diện (trang chủ, danh mục, tổng hợp, hướng dẫn, thay đổi gì, mức phạt, biển báo) có `hreflang` riêng.

## Thêm chuỗi mới

1. Viết trang bằng tiếng Việt như thường.
2. Thêm mỗi câu một mục vào file từ điển của phần đó, các mục cách nhau một dòng trống:

   ```
   Tra {1} biển báo trong <a>quy chuẩn</a>
   en: Look up {1} signs in the <a>regulation</a>
   ja: <a>規準</a>の標識{1}件を検索
   ```

3. Lưu trang đã dựng ra file rồi soát câu còn thiếu: `luat soat-dich trang.html`. Kết quả trống là đủ.

| Cách viết | Ý nghĩa |
|---|---|
| `{1}` | Chỗ thay đổi, được dịch tiếp. Phải là số, mã, hoặc chữ có trong từ điển; không thì cả câu coi như chưa dịch |
| `{?1}` | Dịch nếu từ điển có, không có thì giữ nguyên (tên văn bản) |
| `{=1}` | Giữ nguyên (từ khóa người dùng gõ, tên riêng) |
| `<a>`, `<b>` | Thẻ viết trần, không ghi thuộc tính. Đổi thứ tự hai thẻ cùng tên thì ghi `<a2>` cho thẻ thứ hai |
| `en: =` | Bản dịch giống câu tiếng Việt |
| `# ` đầu dòng | Ghi chú |

Ngày, số, "khoản 2 Điều 5", "Nghị định 168/2024/NĐ-CP" và danh sách nối bằng dấu phẩy được đổi tự động, không cần mục riêng. Một câu chỉ xuất hiện một lần trong toàn bộ từ điển (trừ `js.txt`).

## Đánh dấu nội dung

| Thuộc tính | Dùng cho |
|---|---|
| `lang="vi"`, `lang="ja"` | Nội dung luật, trích đoạn. Không dịch; liên kết và nút bên trong vẫn được xử lý |
| `translate="no"` | Chữ người dùng gõ, tên file, mã |
| `data-ten` | Tên văn bản, tên điều, tên biển báo: có trong từ điển thì dịch, không có thì giữ nguyên và không báo thiếu |
| `data-dich` | Câu giao diện nằm trong vùng `lang="vi"` |

Trong `app.js`, mọi chữ hiện ra đi qua `T('câu', giá trị)` và có mục tương ứng trong `js.txt`.

## Kiểm thử

- `cargo test` báo lỗi khi từ điển sai dạng, lặp câu, lệch chỗ trống hoặc thẻ, khi `app.js` có câu chưa có trong `js.txt`, và khi một trang chính ở `tests/web.rs` (test `giao_dien_en_ja`) còn câu chưa dịch.
- Bản dịch giao diện do máy soạn, chưa có người bản ngữ soát.
