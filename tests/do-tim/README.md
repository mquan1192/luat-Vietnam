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
- `do-tim` chấm trang `/tim` ở cấp văn bản và cấp điều; `do-ai` chấm 3 điều của khối "AI chọn". `--ra <file>` ghi kết quả từng câu; `do-ai --dich ngon-ngu.tsv --tieng en` hỏi bằng tiếng Anh, `ja` là tiếng Nhật.

Số đo của từng bản nằm ở [`docs/TRANG_THAI.md`](../../docs/TRANG_THAI.md). Máy vừa dựng chỉ mục thì chờ log ghi "Bảng thêm dấu" (khoảng 4 phút) rồi hãy đo, nếu không các câu không dấu sẽ thấp.
