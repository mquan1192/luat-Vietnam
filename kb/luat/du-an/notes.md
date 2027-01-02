# luat/du-an: quyết định và điểm còn mở

Trang viết tay, ghi điều mã nguồn không tự nói ra. Sửa qua PR; `luat build` không đụng tới.

## Thứ tự ưu tiên nguồn

- Mã và dữ liệu trong repo > `docs/` > trang KB. Trang KB lệch với repo thì repo đúng, và phải sửa KB.
- Nguồn văn bản pháp luật: xem `../van-ban/notes.md`.

## Quyết định (mới nhất ở trên)

- 2027-01-02 · User (thẻ quyết định, 2027-01-02) · Mỗi thứ Hai và thứ Năm Claude soát thẻ trả lời theo văn bản mới. Chữ trên thẻ không đổi, chỉ xác nhận lại căn cứ (`can_cu`, `da_xem`, `moc`, `kiem_ngay`) thì tự đưa lên; đổi chữ, đổi số hay thêm thẻ thì chờ chủ dự án duyệt → `docs/WEB.md`
- 2027-01-01 · User (chat, 2027-01-01) · Merge PR 114 (đầu trang chung), phát hành v0.1.23 rồi đưa vào hàng chờ deploy, cài chung đợt header của các trang QHome → `topics/phat-hanh-va-deploy.md`
- 2027-01-01 · User (chat ở project QHome-Network, 2027-01-01) · Đầu trang theo mẫu chung của các trang QHome: đủ chỗ thì bày sẵn nút, hẹp thì gom vào Cài đặt; menu rê chuột là mở; nút tài khoản hiện ở mọi cỡ màn → `docs/WEB.md`, `topics/giao-dien.md`
- 2027-01-01 · User (chat ở project QHome-Network, 2027-01-01) · Icon QLaw đổi sang khuôn chữ Q chung (nền đỏ rượu, cán cân trắng, hai đĩa vàng), cả logo động; phát hành v0.1.22 rồi đưa vào hàng chờ deploy. Nét vẽ gốc ở `qhome-network` `logo/qlaw/`, không vẽ lại ở repo này → `docs/WEB.md`
- 2026-12-31 · User (chat, 2026-12-31) · Gom PR 105, 106, 107 thành v0.1.21, kiểm đạt hết thì đưa vào hàng chờ deploy; đăng nhập vẫn tắt → `topics/phat-hanh-va-deploy.md`
- 2026-12-30 · User (chat, 2026-12-30) · Merge PR 102 và PR 103, phát hành v0.1.20 rồi đưa vào hàng chờ deploy; đăng nhập vẫn tắt → `topics/phat-hanh-va-deploy.md`
- 2026-12-30 · User (chat, 2026-12-30) · Sửa toàn bộ 32 mục của báo cáo audit bản 0.1.19 (giao diện, màu, chuyển động, dữ liệu, KB) → `topics/giao-dien.md`, `topics/thu-thap-du-lieu.md`
- 2026-12-29 · User (chat, 2026-12-29) · Icon QLaw đổi sang nền đỏ son mới theo bảng màu chung các trang QHome, hình giữ nguyên; phát hành v0.1.19. Merge phần còn mở nếu ổn và cần thiết (PR 94, PR 96) rồi deploy luôn → `docs/WEB.md`, `topics/phat-hanh-va-deploy.md`
- 2026-12-26 · User (chat, 2026-12-26) · Merge trang chủ gọn (PR 91), trang tính (PR 90), bố cục màn 150% (PR 92), gộp dữ liệu 26/12 (PR 89), phát hành v0.1.18 và cài luôn nếu ổn → `topics/phat-hanh-va-deploy.md`
- 2026-12-26 · User (chat, 2026-12-26) · Trang chủ gọn: ô tìm to, bản đồ bên phải, bốn khối gom vào một hàng thẻ; phần tổng quan chuyển sang trang Tổng hợp, mở từ menu "Văn bản" → `docs/WEB.md`
- 2026-12-25 · User (chat, 2026-12-25) · Merge PR 87 (làm lại trang tính thuế và chú thích cho chín công cụ), phát hành v0.1.17 và cài luôn → `topics/phat-hanh-va-deploy.md`
- 2026-12-25 · User (chat, 2026-12-25) · Trang kết quả tìm: đầu mục đỏ thẫm trong và mỏng, làm hết danh sách mong muốn về giao diện, phát hành v0.1.16 và cài luôn → `topics/phat-hanh-va-deploy.md`
- 2026-12-25 · User (chat, 2026-12-25) · Nấc Auto luôn theo giờ mặt trời, kể cả khi Chrome ép tối. Merge PR 83, phát hành v0.1.15 và cài luôn lên máy chủ → `topics/phat-hanh-va-deploy.md`
- 2026-12-24 · User (chat, 2026-12-24) · Web luôn có giao diện sáng và tối; nút chuyển có ba nấc: tự đổi theo mặt trời, sáng, tối. Merge PR 80, phát hành v0.1.14 và đưa vào hàng chờ deploy → `topics/phat-hanh-va-deploy.md`
- 2026-12-24 · User (chat, 2026-12-24) · Chốt bản v0.1.13 và cho deploy, báo qua hàng chờ của QHome Network → `topics/phat-hanh-va-deploy.md`
- 2026-12-24 · User (chat, 2026-12-24) · Soạn tiếp câu hỏi đời thường cho các luật ngoài tám luật đã làm, làm hai nhóm trong một lần (39 luật hay hỏi, rồi 30 luật ít hỏi hơn và 16 nghị định); đo riêng từng nhóm → `docs/TRANG_THAI.md`
- 2026-12-23 · User (chat, 2026-12-23) · Sau bản 0.1.11 làm ba việc cho tìm kiếm: phân loại câu "AI chọn" trượt, máy soạn câu hỏi cho từng điều của nhóm luật hay tra, đo thử mô hình hiểu nghĩa chuyên luật trên máy thử. Huấn luyện thêm mô hình để sau. RAM của máy AI ở nhà không tăng được → `docs/TRANG_THAI.md`
- 2026-12-23 · User (chat, 2026-12-23) · Merge toàn bộ PR của đợt, chốt bản v0.1.11, dự tính deploy trong ngày → `topics/phat-hanh-va-deploy.md`
- 2026-12-23 · User (chat, 2026-12-23) · Mọi thẻ trả lời nhanh có câu lưu ý ở đầu: do AI tổng hợp, phải kiểm lại bằng điều luật được dẫn.
- 2026-12-23 · User (chat, 2026-12-23) · Soạn đủ 50 thẻ trả lời mới, duyệt theo 5 lô; thẻ chưa duyệt để `ban-nhap`, không hiện công khai → `luu-tru/ke-hoach-dot-2026-12-23.md`
- 2026-12-23 · User (chat, 2026-12-23) · Đợt mới gom vào một bản phát hành, hỏi trước khi deploy → `luu-tru/ke-hoach-dot-2026-12-23.md`
- 2026-12-23 · User (chat, 2026-12-23) · Phản hồi của người dùng không tự đổi kết quả hay tự sinh thẻ; phải lọc, kiểm lại và duyệt → `luu-tru/ke-hoach-dot-2026-12-23.md`, `topics/may-tim.md`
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

- **OPEN-004** · Trạng thái: mở · Ảnh hưởng: bản phát hành · Nguồn: `docs/TRANG_THAI.md` · v0.1.22 (icon chữ Q) đã cài ngày 01/01/2027. v0.1.23 (đầu trang chung, bỏ nháy đăng nhập) chờ cài; đăng nhập và nút Đăng nhập đã bật ngày 01/01/2027, bản sau giữ nguyên cấu hình này.
- **OPEN-005** · Trạng thái: mở · Ảnh hưởng: dữ liệu · Nguồn: `docs/TRANG_THAI.md` · 77 văn bản hợp nhất chưa tìm được văn bản gốc; vài điều ước nhận dạng chữ còn kém.
- **OPEN-006** · Trạng thái: mở · Ảnh hưởng: khối "AI chọn" · Nguồn: báo cáo cài v0.1.12 và v0.1.13, 24/12/2026 · Trên máy chủ thật mỗi bản mới đo một câu: lần đầu 7,8 giây (v0.1.12) và 10,4 giây (v0.1.13, câu khác), hỏi lại 0,01 giây; chưa đo cả bộ câu.
- **OPEN-008** · Trạng thái: mở · Ảnh hưởng: câu hỏi gắn sẵn · Nguồn: `docs/TRANG_THAI.md` · 1.414 câu do máy soạn (23/12/2026) và 3.135 câu soạn thêm cho 85 văn bản (24/12/2026) đã qua máy kiểm, chưa có người duyệt từng câu; bộ đo 95 câu đời thường không còn kín hẳn, cần bộ câu mới để có số sạch.

## Điểm đã đóng

- **OPEN-007** · Trạng thái: đóng 24/12/2026 · Ảnh hưởng: lượt thu đêm · Nguồn: PR 74 · Lượt theo lịch rạng sáng 24/12/2026 chạy đạt sau khi sửa ở PR 60.
