# luat: kho văn bản pháp luật

| Phần | Thư mục | Nội dung |
|---|---|---|
| van-ban | `van-ban/` | Một trang cho mỗi văn bản (Luật, Văn bản hợp nhất...), tách tới Điều |
| du-an | `du-an/` | Ghi chép dự án: quyết định, điểm còn mở, máy tìm, dữ liệu, phát hành |

- Trang văn bản, `van-ban/INDEX.md`, `van-ban/TONG-HOP.md`, `van-ban/_sources.md` do `luat build` sinh từ `raw/`; không sửa tay.
- `van-ban/notes.md` viết tay: quyết định, ưu tiên nguồn, điểm còn mở.
- Bản gốc: `raw/<nguồn>/<mã>/` (chỉ đọc). Dữ liệu máy đọc: `data/`.
