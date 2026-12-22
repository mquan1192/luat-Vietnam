# Bộ đo máy tìm

Chạy `luat-web` với kho đầy đủ, rồi chấm. Hai địa chỉ cách nhau dấu phẩy thì `do_ai.py` chạy song song trên hai server.

```bash
cd tests/do-tim
python3 -I do_tim.py http://127.0.0.1:8080 nhan-dieu.tsv a.tsv b.tsv c.tsv d.tsv
python3 -I do_tim.py http://127.0.0.1:8080 khong-dau/nhan-dieu.tsv khong-dau/kd-*.tsv
python3 -I do_ai.py http://127.0.0.1:8080 nhan-dieu.tsv a.tsv b.tsv c.tsv d.tsv
```

- `a.tsv` đến `d.tsv`: câu hỏi và số hiệu văn bản đúng (`-` là kho không có đáp án). Bộ `d` giữ riêng để kiểm, không dùng để chỉnh điểm.
- `nhan-dieu.tsv`: tên điều đúng của từng câu; dấu `*` cuối dòng là nhãn chưa chắc.
- `khong-dau/`: các câu trên bỏ hết dấu.
- `do_tim.py` chấm trang `/tim` ở cấp văn bản và cấp điều; `do_ai.py` chấm 3 điều của khối "AI chọn".

Số đo của từng bản nằm ở [`docs/TRANG_THAI.md`](../../docs/TRANG_THAI.md). Máy vừa dựng chỉ mục thì chờ log ghi "Bảng thêm dấu" (khoảng 4 phút) rồi hãy đo, nếu không các câu không dấu sẽ thấp.
