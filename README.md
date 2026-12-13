# Luật Việt Nam: kho tra cứu văn bản pháp luật

Kho này thu thập văn bản pháp luật từ nguồn chính thống của Nhà nước, lưu bản gốc kèm nguồn, rồi tổng hợp thành bộ KB (Markdown) để tra cứu tới từng điều. Giai đoạn sau sẽ có web tra cứu chạy trên máy chủ nhà.

Ngày tổng hợp dữ liệu: xem [`kb/luat/van-ban/TONG-HOP.md`](kb/luat/van-ban/TONG-HOP.md) (trang này ghi rõ dữ liệu đã đối chiếu với nguồn đến ngày nào, theo từng loại văn bản).

## Phạm vi hiện tại

| Hạng mục | Trạng thái |
|---|---|
| Nguồn Công báo (congbao.chinhphu.vn) | Đang dùng. Thu Luật và Văn bản hợp nhất của Văn phòng Quốc hội (`vbhn-vpqh`). Các loại khác bật bằng `--loai`. |
| Nguồn CSDL quốc gia về pháp luật (vbpl.vn) | Chưa dùng được: trang có lớp kiểm tra chống bot, chặn truy cập tự động. Hướng xử lý ở [docs/NGUON.md](docs/NGUON.md). |
| Nguồn Bộ pháp điển (phapdien.moj.gov.vn) | Chưa dùng được: máy chủ ngắt kết nối từ môi trường thu thập. |
| Bộ KB | `kb/luat/van-ban/`, một trang cho mỗi văn bản, tách Phần / Chương / Mục / Điều. |
| Web tra cứu | Giai đoạn 2: Rust (axum + Tantivy), HTML dựng sẵn ở máy chủ. Xem [docs/KE_HOACH.md](docs/KE_HOACH.md). |

## Cấu trúc thư mục

| Thư mục | Nội dung |
|---|---|
| `src/` | Mã Rust của công cụ `luat` (thu thập, trích docx, tách điều, dựng KB) |
| `raw/congbao/<mã>/` | Bản gốc `.docx` tải từ nguồn và `meta.json` (URL trang, URL file, thời điểm tải, sha256) |
| `data/van-ban/*.json` | Dữ liệu đã tách cấu trúc, dùng cho web sau này |
| `data/catalog.json` | Danh mục gọn (không kèm toàn văn) và mốc `tong_hop_den` |
| `data/manifest.json` | Trạng thái thu thập theo nguồn và loại văn bản |
| `kb/` | Bộ KB theo gói `kb` của ai-skills: `INDEX.md`, `TONG-HOP.md`, `_sources.md`, trang từng văn bản |
| `.qkb/`, `kb.config.json`, `.claude/` | Công cụ chỉ mục và skill tra KB (gói `kb` 2.3.1) |
| `deploy/` | Mẫu systemd để chạy cập nhật định kỳ trên máy nhà |

PDF không lưu mặc định để repo gọn; `meta.json` vẫn ghi URL PDF. Cần lưu cả PDF thì chạy với `--pdf`.

## Cách chạy

Yêu cầu: Rust 1.80 trở lên (cài qua <https://rustup.rs>).

```bash
cargo build --release

# Thu văn bản mới (mặc định: Luật), rồi dựng lại KB
./target/release/luat crawl

# Luật, pháp lệnh hợp nhất của Văn phòng Quốc hội
./target/release/luat crawl --loai van-ban-hop-nhat --chi-gom vbhn-vpqh

# Thêm loại khác: xem danh sách
./target/release/luat loai
./target/release/luat crawl --loai nghi-dinh,thong-tu

# Chỉ dựng lại data/ và kb/ từ raw/ (không cần mạng)
./target/release/luat build
```

Quy tắc thu thập:

- Tối đa 1 yêu cầu mỗi giây (`--delay-ms`, không cho đặt dưới 1000).
- Lỗi mạng, HTTP 429 / 5xx: thử lại 4 lần, giãn cách 2, 4, 8, 16 giây. HTTP 4xx khác: bỏ qua văn bản đó, ghi vào nhật ký lỗi, không tìm cách vượt chặn.
- Chạy tăng dần: một loại đã thu đủ một lần thì lần sau dừng ở trang danh sách đầu tiên không còn văn bản mới. `--full` để đi lại toàn bộ.
- Văn bản chỉ được coi là đã tải khi có `meta.json`; lần chạy bị ngắt giữa chừng sẽ tải lại văn bản dở.

## "Tổng hợp đến ngày" được tính thế nào

Mỗi loại văn bản ghi `checked_at` vào `data/manifest.json` khi lần chạy đi tới phần dữ liệu đã có (hoặc hết danh sách) mà không có lỗi. Mốc "tổng hợp đến ngày" của cả kho là `checked_at` sớm nhất trong các loại đã thu. Lần chạy dừng sớm vì `--limit`, `--max-pages` hay lỗi chỉ cập nhật "lần chạy gần nhất", không đẩy mốc này lên.

## Tra cứu KB

Trong Claude Code: `/kb-search <câu hỏi>`. Bằng dòng lệnh:

```bash
python -E -s -B .qkb/engine/scripts/qkb.py build      # lần đầu
python -E -s -B .qkb/engine/scripts/qkb.py update     # sau mỗi lần luat build
python -E -s -B .qkb/engine/scripts/qkb.py search "chuyển tiếp hợp đồng" --top 5
```

Chỉ mục ở `.qkb/cache/`, không commit.

## Lưu ý pháp lý

Nội dung trong `kb/` và `data/` trích tự động từ file của nguồn, có thể sai ở chỗ trình bày (bảng, chú thích). Khi cần căn cứ pháp lý, đối chiếu bản gốc trong `raw/` hoặc theo URL nguồn ghi ở mỗi trang.

## Kiểm tra trước khi merge

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
./target/release/luat build && git diff --exit-code kb data   # KB khớp với raw/
```
