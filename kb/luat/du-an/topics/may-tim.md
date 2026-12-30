---
type: topic
owner: chủ dự án
verified: 2026-12-30
---
# Máy tìm và khối AI

## Các lớp

| Lớp | Việc | Mã |
|---|---|---|
| Tìm theo từ | Tantivy, tới từng điều | `src/web/search.rs` |
| Thêm dấu | Khôi phục dấu cho câu gõ không dấu theo thống kê cặp âm tiết | `src/web/them_dau.rs` |
| Tìm theo nghĩa | `multilingual-e5-small` (ONNX 8 bit, CPU), trộn hạng với tìm theo từ | `src/nghia.rs` |
| AI chọn | Mô hình đọc kỹ chọn 3 điều, có đường lùi về mô hình nhỏ | `src/web/ai_chon.rs`, `src/web/hang_cho.rs` |
| Nhớ kết quả AI | Trong bộ nhớ, tự xóa khi máy chủ chạy lại; tính sẵn câu hay hỏi lúc AI rảnh | `src/web/luot_ai.rs`, `src/web/viec_nen.rs` |
| Gợi ý khi gõ, nhận ý định | Dẫn tới thẻ, công cụ, bảng, câu có sẵn đáp án | `src/web/y_dinh.rs` |
| Câu tìm trượt, báo sai | Nhật ký có trần, ngưỡng 3 lượt trong 2 ngày, máy kiểm lại | `src/web/nhat_ky.rs`, `src/web/phan_hoi.rs` |
| Câu hỏi gắn sẵn | 5.181 câu đời thường gắn vào 3.819 điều; câu người dùng gõ gần giống thì điều đó được đẩy lên | `data/cau-hoi.txt`, `luat cau-hoi` |
| Thẻ trả lời soạn sẵn | 61 thẻ; thẻ có căn cứ bị văn bản mới tác động thì tự ẩn tới khi soát lại | `data/tra-loi/`, `src/web/tra_loi.rs` |

Chi tiết cách tìm: `docs/WEB.md`. Số đo của bản đã phát hành và của main: `docs/TRANG_THAI.md`. Cách đo: `tests/do-tim/README.md`.

## Quy tắc đã chốt

- Ưu tiên đúng hơn nhanh; kết quả thường hiện trước, khối AI nạp sau. User (chat, 2026-12-21)
- Tìm tên luật: luật đang có hiệu lực đứng trước luật mới ban hành chưa có hiệu lực; luật sắp bị thay có nhãn. `docs/TRANG_THAI.md`
- Lượt báo "Kết quả này sai?" chỉ để người xem lại: không tự đổi kết quả, không tự sinh thẻ. Danh sách nằm trên máy chủ, không đưa nguyên văn lên GitHub. User (chat, 2026-12-23), `docs/WEB.md`
- Sau mỗi lượt thu đêm phải soát căn cứ của thẻ; nhắc trước 30 ngày khi có mốc hiệu lực mới, mỗi quý soát toàn bộ. User (chat, 2026-12-23), `luat tra-loi`
- Câu tìm trùng tên hoặc số hiệu một văn bản: dòng mở thẳng văn bản đứng đầu, sơ đồ quan hệ gập lại. `docs/WEB.md`

## Bẫy khi sửa và đo

- Máy vừa dựng chỉ mục phải chờ log "Bảng thêm dấu" rồi mới đo câu không dấu. `tests/do-tim/README.md`
- Bộ câu hỏi `d` giữ riêng để kiểm, không dùng để chỉnh điểm. `tests/do-tim/README.md`
- Thông số trộn chọn trên chính bộ câu đo, nên với câu mới kết quả có thể thấp hơn. `docs/TRANG_THAI.md`
