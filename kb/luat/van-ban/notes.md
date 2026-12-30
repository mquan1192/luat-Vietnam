# luat/van-ban: ghi chú

## Ưu tiên nguồn

- Bản gốc `.docx` / `.pdf` của nguồn > thuộc tính trên trang nguồn > nội dung trích tự động trong KB.
- Nguồn chính thống của Nhà nước: Công báo (congbao.chinhphu.vn), CSDL quốc gia về pháp luật (vbpl.vn), Bộ pháp điển (phapdien.moj.gov.vn). Không dùng trang thương mại.
- Danh sách nguồn đang dùng và nguồn chặn hiện nay: `docs/NGUON.md`. Quyết định sau 13/12/2026: `../du-an/notes.md`.

## Quyết định (mới nhất trước)

- 13/12/2026 · Chốt Rust cho cả công cụ thu thập và web sau này (axum + Tantivy), một file chạy, deploy systemd trên máy nhà.
- 13/12/2026 · Nguồn đầu tiên: Công báo, loại Luật và Văn bản hợp nhất `vbhn-vpqh`. Chỉ lưu `.docx` gốc, PDF ghi URL.
- 13/12/2026 · Bản gốc (docx/doc/pdf) giữ trên máy thu thập, không đưa lên git; git giữ meta.json (sha256) và phần đã trích.
- 13/12/2026 · Giới hạn thu thập 1 yêu cầu/giây; không vượt lớp chống bot.

## Điểm còn mở

- **OPEN-1** · Trạng thái: mở · Ảnh hưởng: nguồn vbpl.vn · Nguồn: `docs/NGUON.md` · vbpl.vn chặn truy cập tự động; cần API chính thức hoặc thử từ IP Việt Nam.
- **OPEN-3** · Trạng thái: mở · Ảnh hưởng: văn bản trích từ PDF · Nguồn: `docs/NGUON.md` · Số chú thích có thể dính vào số điều; cần đối chiếu bản gốc khi trích dẫn.

## Điểm đã đóng

- **OPEN-2** · Trạng thái: đóng · Ảnh hưởng: tình trạng hiệu lực · Nguồn: `docs/NGUON.md` · Đã lấy tình trạng từ bản sao công khai của vbpl.vn (`luat vbpl`), cộng với suy ra từ điều khoản thi hành; bản sao không cập nhật hằng ngày.
