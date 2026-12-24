# luat/du-an: quyết định và điểm còn mở

Trang viết tay, ghi điều mã nguồn không tự nói ra. Sửa qua PR; `luat build` không đụng tới.

## Thứ tự ưu tiên nguồn

- Mã và dữ liệu trong repo > `docs/` > trang KB. Trang KB lệch với repo thì repo đúng, và phải sửa KB.
- Nguồn văn bản pháp luật: xem `../van-ban/notes.md`.

## Quyết định (mới nhất ở trên)

- 2026-12-24 · User (chat, 2026-12-24) · Soạn tiếp câu hỏi đời thường cho các luật ngoài tám luật đã làm, làm hai nhóm trong một lần (39 luật hay hỏi, rồi 30 luật ít hỏi hơn và 16 nghị định); đo riêng từng nhóm → `docs/TRANG_THAI.md`
- 2026-12-23 · User (chat, 2026-12-23) · Sau bản 0.1.11 làm ba việc cho tìm kiếm: phân loại câu "AI chọn" trượt, máy soạn câu hỏi cho từng điều của nhóm luật hay tra, đo thử mô hình hiểu nghĩa chuyên luật trên máy thử. Huấn luyện thêm mô hình để sau. RAM của máy AI ở nhà không tăng được → `docs/TRANG_THAI.md`
- 2026-12-23 · User (chat, 2026-12-23) · Merge toàn bộ PR của đợt, chốt bản v0.1.11, dự tính deploy trong ngày → `topics/phat-hanh-va-deploy.md`
- 2026-12-23 · User (chat, 2026-12-23) · Mọi thẻ trả lời nhanh có câu lưu ý ở đầu: do AI tổng hợp, phải kiểm lại bằng điều luật được dẫn.
- 2026-12-23 · User (chat, 2026-12-23) · Soạn đủ 50 thẻ trả lời mới, duyệt theo 5 lô; thẻ chưa duyệt để `ban-nhap`, không hiện công khai → `topics/ke-hoach-dot-2026-12-23.md`
- 2026-12-23 · User (chat, 2026-12-23) · Đợt mới gom vào một bản phát hành, hỏi trước khi deploy → `topics/ke-hoach-dot-2026-12-23.md`
- 2026-12-23 · User (chat, 2026-12-23) · Phản hồi của người dùng không tự đổi kết quả hay tự sinh thẻ; phải lọc, kiểm lại và duyệt → `topics/ke-hoach-dot-2026-12-23.md`, `topics/may-tim.md`
- 2026-12-23 · User (chat, 2026-12-23) · Trang Về QLaw không có mục riêng về điểm yếu; cột so sánh ghi "Trang khác", không nêu tên trang nào.
- 2026-12-23 · User (chat, 2026-12-23) · Chuyển công cụ Python sang Rust; thu thập và build theo Debian 13; dùng bản phần mềm mới nhất, không hạ phiên bản → `topics/thu-thap-du-lieu.md`
- 2026-12-23 · User (chat, 2026-12-23) · Sửa toàn bộ mục trong báo cáo audit; luật đang có hiệu lực xếp trước luật chưa có hiệu lực → `topics/may-tim.md`
- 2026-12-22 · User (chat, 2026-12-22) · Duyệt phát hành v0.1.10 và deploy, tên miền `qlaw.qhome.cloud` → `topics/phat-hanh-va-deploy.md`
- 2026-12-22 · User (chat, 2026-12-22) · Đợt lớn được chia nhiều PR, merge dần, chỉ deploy một lần ở cuối.
- 2026-12-21 · User (chat, 2026-12-21) · Kết quả nhanh và phần AI tách nhau: khối AI đặt trên, nạp sau; chậm mà đúng vẫn chấp nhận → `topics/may-tim.md`
- 2026-12-20 · User (chat, 2026-12-20) · QLaw dùng subdomain riêng; dịch vụ AI dùng chung giữa các trang → `topics/phat-hanh-va-deploy.md`
- 2026-12-17 · User (chat, 2026-12-17) · Tên hiển thị là QLaw, icon cán cân theo nét QHome.
- 2026-12-14 · User (chat, 2026-12-14) · Thông tư, Quyết định phát hành qua GitHub Releases, không để trong git; giữ mọi thứ trong gói miễn phí (GitHub, Cloudflare R2) → `topics/thu-thap-du-lieu.md`
- 2026-12-13 · User (chat, 2026-12-13) · Viết bằng Rust (axum, Tantivy); xem `../van-ban/notes.md`.

## Điểm còn mở

- **OPEN-004** · Trạng thái: mở · Ảnh hưởng: bản phát hành · Nguồn: `docs/TRANG_THAI.md` · v0.1.11 gom PR 59 đến 68, chưa deploy.
- **OPEN-005** · Trạng thái: mở · Ảnh hưởng: dữ liệu · Nguồn: `docs/TRANG_THAI.md` · 77 văn bản hợp nhất chưa tìm được văn bản gốc; vài điều ước nhận dạng chữ còn kém.
- **OPEN-006** · Trạng thái: mở · Ảnh hưởng: khối "AI chọn" · Nguồn: `docs/TRANG_THAI.md` · Chưa đo trên máy chủ thật.
- **OPEN-007** · Trạng thái: mở · Ảnh hưởng: lượt thu đêm · Nguồn: User (chat, 2026-12-23), `.github/workflows/cap-nhat.yml` · Lượt theo lịch ngày 22/12/2026 (UTC) hỏng do phiên bản Python; đã sửa ở PR 60 và chạy thử đạt, chờ lượt theo lịch kế tiếp xác nhận.
- **OPEN-008** · Trạng thái: mở · Ảnh hưởng: câu hỏi gắn sẵn · Nguồn: `docs/TRANG_THAI.md` · 1.414 câu do máy soạn (23/12/2026) và 3.135 câu soạn thêm cho 85 văn bản (24/12/2026) đã qua máy kiểm, chưa có người duyệt từng câu; bộ đo 95 câu đời thường không còn kín hẳn, cần bộ câu mới để có số sạch.
