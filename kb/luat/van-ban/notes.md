# luat/van-ban: ghi chú

## Ưu tiên nguồn

- Bản gốc `.docx` / `.pdf` của nguồn > thuộc tính trên trang nguồn > nội dung trích tự động trong KB.
- Nguồn chính thống của Nhà nước: Công báo (congbao.chinhphu.vn), CSDL quốc gia về pháp luật (vbpl.vn), Bộ pháp điển (phapdien.moj.gov.vn). Không dùng trang thương mại.

## Quyết định (mới nhất trước)

- 13/12/2026 · Chốt Rust cho cả công cụ thu thập và web sau này (axum + Tantivy), một file chạy, deploy systemd trên máy nhà.
- 13/12/2026 · Nguồn đầu tiên: Công báo, loại Luật và Văn bản hợp nhất `vbhn-vpqh`. Chỉ lưu `.docx` gốc, PDF ghi URL.
- 13/12/2026 · Bản gốc (docx/doc/pdf) giữ trên máy thu thập, không đưa lên git; git giữ meta.json (sha256) và phần đã trích.
- 13/12/2026 · Giới hạn thu thập 1 yêu cầu/giây; không vượt lớp chống bot.

## Điểm còn mở

- **OPEN-1** · Trạng thái: mở · Ảnh hưởng: nguồn vbpl.vn · Nguồn: `docs/NGUON.md` · vbpl.vn chặn truy cập tự động; cần API chính thức hoặc thử từ IP Việt Nam.
- **OPEN-2** · Trạng thái: mở · Ảnh hưởng: tình trạng hiệu lực · Nguồn: `docs/NGUON.md` · Công báo chỉ có ngày hiệu lực ban đầu, chưa có thông tin hết hiệu lực / bị sửa đổi.
- **OPEN-3** · Trạng thái: mở · Ảnh hưởng: văn bản trích từ PDF · Nguồn: `docs/NGUON.md` · Số chú thích có thể dính vào số điều; cần đối chiếu bản gốc khi trích dẫn.
