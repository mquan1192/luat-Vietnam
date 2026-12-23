# Bộ đo máy tìm

Chạy `luat-web` với kho đầy đủ, rồi chấm. Hai địa chỉ cách nhau dấu phẩy thì `do-ai` chạy song song trên hai server.

```bash
cargo build --release -p cong-cu
cd tests/do-tim
../../target/release/cong-cu do-tim http://127.0.0.1:8080 nhan-dieu.tsv a.tsv b.tsv c.tsv d.tsv
../../target/release/cong-cu do-tim http://127.0.0.1:8080 khong-dau/nhan-dieu.tsv khong-dau/kd-*.tsv
../../target/release/cong-cu do-ai http://127.0.0.1:8080 nhan-dieu.tsv a.tsv b.tsv c.tsv d.tsv
```

- `a.tsv` đến `d.tsv`: câu hỏi và số hiệu văn bản đúng (`-` là kho không có đáp án). Bộ `d` giữ riêng để kiểm, không dùng để chỉnh điểm.
- `nhan-dieu.tsv`: tên điều đúng của từng câu; dấu `*` cuối dòng là nhãn chưa chắc.
- `khong-dau/`: các câu trên bỏ hết dấu.
- `doi-thuong/`: 95 câu hỏi đời thường, xem mục dưới.
- `do-tim` chấm trang `/tim` ở cấp văn bản và cấp điều; `do-ai` chấm 3 điều của khối "AI chọn". `--ra <file>` ghi kết quả từng câu; `do-ai --dich ngon-ngu.tsv --tieng en` hỏi bằng tiếng Anh, `ja` là tiếng Nhật.

Số đo của từng bản nằm ở [`docs/TRANG_THAI.md`](../../docs/TRANG_THAI.md). Máy vừa dựng chỉ mục thì chờ log ghi "Bảng thêm dấu" (khoảng 4 phút) rồi hãy đo, nếu không các câu không dấu sẽ thấp.

## Bộ câu hỏi đời thường

`doi-thuong/` để biết câu người dân hỏi thật được trả lời tới đâu. Không dùng bộ này để chỉnh máy tìm, từ điển hay `data/cau-hoi.txt`: chỉnh theo nó thì điểm cao lên mà người dùng không được lợi.

```bash
cd tests/do-tim/doi-thuong
../../../target/release/cong-cu do-tim http://127.0.0.1:8080 nhan-dieu.tsv co-gan.tsv chua-gan.tsv
../../../target/release/cong-cu do-ai http://127.0.0.1:8080 nhan-dieu.tsv co-gan.tsv chua-gan.tsv
```

- Nguồn: tiêu đề câu hỏi bạn đọc ở mục pháp luật của VnExpress, Tuổi Trẻ và vài trang hỏi đáp, lấy ngày 23/12/2026 qua kết quả tìm kiếm, rút gọn chữ. Bỏ tin tức, bài khuyên và câu trùng với bộ `a` đến `d`.
- Nhãn: tra trong kho điều đang có hiệu lực trả lời câu hỏi, không chép điều luật mà bài báo dẫn. Một câu có thể có vài điều đúng. Nhãn chưa có luật sư xem.
- `co-gan.tsv` (73 câu): ít nhất một điều đúng đã có câu gắn sẵn trong `data/cau-hoi.txt` lúc soạn bộ này. `chua-gan.tsv` (22 câu): không điều đúng nào được gắn. Đọc riêng hai số để thấy phần lợi từ câu gắn sẵn.
- `data/cau-hoi.txt` được commit trước khi lấy bộ câu này, và bộ câu này được commit trước khi đo lần đầu.
- Từ 23/12/2026 bộ này không còn kín hẳn: khi phân loại 39 câu mà khối "AI chọn" trượt, người soạn đợt câu gắn sẵn thứ hai đã đọc các câu đó. Không câu nào của bộ được chép vào `data/cau-hoi.txt`, nhưng số đo sau ngày này nên đọc là mức trên. Nhãn "đã gắn" của `co-gan.tsv` và `chua-gan.tsv` là theo `data/cau-hoi.txt` lúc soạn bộ.
