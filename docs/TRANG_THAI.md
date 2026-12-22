# Trạng thái

Trang này ghi tính năng nào đã phát hành, tính năng nào mới gộp vào `main`, và các số đo trong README lấy từ đâu. Đo ngày 22/12/2026. Khi gắn tag bản mới, cập nhật trang này cùng bảng "Trạng thái" và cột "Kết quả đo được" của [README](../README.md).

## Tính năng theo bản

| Tính năng | v0.1.9 | `main` |
|---|:---:|:---:|
| Tìm theo từ, bộ lọc, trang văn bản, Phiếu nguồn, Sổ ghi | ✅ | ✅ |
| Tìm theo nghĩa, nhãn cho biết lượt tìm có dùng AI | ✅ | ✅ |
| Thêm dấu cho câu gõ không dấu | | ✅ |
| Khối "AI chọn", hàng chờ cho nhiều người dùng | | ✅ |
| 11 thẻ trả lời soạn sẵn (công thức, bảng tổng hợp) | | ✅ |
| AI đọc kỹ bằng mô hình lớn; hỏi bằng tiếng Anh, tiếng Nhật | | ✅ |
| Giao diện tiếng Anh, tiếng Nhật; bản dịch tham khảo 76 điều hay tra | | ✅ |
| Sơ đồ quan hệ giữa các văn bản | | ✅ |
| Văn bản mới 3 tháng theo tám nhóm | | ✅ |
| Án lệ, tình trạng hiệu lực và văn bản thiếu từ bản sao vbpl.vn | | ✅ |
| Mục Quốc tế: danh mục 1.923 điều ước, đọc và tìm trong toàn văn | | Có trang; toàn văn mới có ở một phần nhóm ưu tiên |
| Luật Nhật cho người Việt | | Có trang đọc và ô tìm riêng |
| Tra mức phạt giao thông theo lỗi và loại xe | | ✅ |
| Tra biển báo, vạch kẻ đường bằng hình | | ✅ |
| Tra trong bảng, tới từng dòng | | ✅ |
| Trang Tra bảng: lương tối thiểu theo xã phường, thuế, hóa chất, phòng cháy | | ✅ |
| Công cụ tính: lương hưu, thuế thu nhập cá nhân, trợ cấp thôi việc | | ✅ |
| Ảnh trang gốc cho bảng trong bản scan | | ✅ |
| "Thay đổi gì?": điều cũ đặt cạnh điều mới, cho luật và nghị định | | ✅ |
| Cảnh báo khi hỏng (lượt thu lỗi, dữ liệu cũ, trang hay AI ngừng), trang `/trang-thai` | | ✅ |

## Số văn bản

Kho gồm hai phần: phần nằm trong git (`data/catalog.json`) và gói thông tư, quyết định phát hành riêng (`luat-du-lieu-goi.tar.gz`). Trang web gộp cả hai.

| Nơi | Trong git | Trong gói | Tổng văn bản | Tổng điều | Dữ liệu đến |
|---|---:|---:|---:|---:|---|
| Trang đang mở, đọc ở trang chủ | | | 18.515 | 315.705 | 13/12/2026 |
| v0.1.9 | 8.214 | 11.891 | 20.105 | 341.331 | 19/12/2026 |
| `main` cùng gói của bản phát hành `du-lieu` | 10.026 | 11.898 | 21.924 | 350.391 | 19/12/2026 |

Lần dựng kho trong [PR 25](https://github.com/mquan1192/luat-Vietnam/pull/25) ra 26.672 văn bản, vì gói dựng lúc đó có 16.646 văn bản. Gói này chưa được phát hành nên README không dùng con số trên.

## Số đo máy tìm

Đo ngày 22/12/2026 trên `main` ở commit `c9ec92982`, kho 21.924 văn bản, máy thử 4 nhân, mô hình chạy tại chỗ. Bộ câu hỏi và lệnh đo ở [`tests/do-tim`](../tests/do-tim/README.md).

| Phép đo | Kết quả |
|---|---|
| Văn bản đúng trong 3 kết quả đầu, có tìm theo nghĩa | 95/115 câu |
| Văn bản đúng trong 3 kết quả đầu, tắt tìm theo nghĩa (`LUAT_NGHIA=0`) | 77/115 câu |
| Câu không dấu: điều đúng trong 3 điều đầu, có bảng thêm dấu | 56/111 câu |
| Câu không dấu: điều đúng trong 3 điều đầu, chưa có bảng thêm dấu | 6/111 câu |
| Khối "AI chọn" có điều đúng, mô hình nhỏ | 73/115 câu, trung vị 1,3 giây mỗi câu |

Với mô hình lớn, khối "AI chọn" có điều đúng ở 87/115 câu; hỏi bằng tiếng Anh thì 18/30 câu, tiếng Nhật 17/30 câu. Thông số trộn được chọn trên chính 115 câu này nên với câu mới mức tăng có thể thấp hơn. Các số này lấy từ [PR 40](https://github.com/mquan1192/luat-Vietnam/pull/40).

Số đo 40 người dùng cùng lúc lấy từ [PR 27](https://github.com/mquan1192/luat-Vietnam/pull/27), đo cùng ngày với `LUAT_THREADS=2`: mở văn bản trung vị 1.793 ms trước khi có hàng chờ và 6 ms sau đó; khối AI (mô hình nhỏ) chờ trung vị 34 giây. Với mô hình lớn, PR 40 đo 40 người hỏi liên tục: mở văn bản trung vị 7 ms, AI trung vị 28 giây.

## Việc phải làm trước khi phát hành bản sau

- Chạy workflow `cap-nhat` đợt `tuan` để gói `du-lieu` có văn bản mới từ bản sao vbpl.vn.
- Tính lại kho vectơ rồi ghim hai file dữ liệu mới trong [`deploy/goi-nen.txt`](../deploy/goi-nen.txt); file này còn ghim gói và kho vectơ của v0.1.8.
- Đưa gói mô hình đọc kỹ `luat-doc-ky.tar` lên R2 và ghim trong `deploy/goi-nen.txt`; cài dịch vụ bằng `deploy/cai-doc-ky.sh`.
- Chạy lại `deploy/tai-mo-hinh.sh` trên máy chủ để có mô hình của khối "AI chọn".
