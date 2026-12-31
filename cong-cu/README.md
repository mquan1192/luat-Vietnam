# Công cụ ngoài bản phát hành

Hai gói Rust riêng, cùng `Cargo.lock` với `luat` nhưng không vào `luat` và `luat-web`.

| Gói | Việc | Chạy bởi |
|---|---|---|
| `canh-bao` | Canh trang, dữ liệu, AI; mở và đóng issue | Workflow `canh-bao`, xem [docs/VAN_HANH.md](../docs/VAN_HANH.md) |
| `cong-cu` (thư mục `kho/`) | Các lệnh dưới đây | Tay, từ gốc repo |

```bash
cargo run --release -p cong-cu -- <lệnh> --help
```

| Lệnh | Việc | Cần thêm |
|---|---|---|
| `anh-bang` | Cắt ảnh trang có bảng trong bản scan vào `data/anh-bang/` | poppler |
| `bien-bao` | Tách biển báo từ bản Word của QCVN 41:2024/BGTVT vào `data/giao-thong/` | LibreOffice, poppler |
| `sua-dau` | Khôi phục dấu bị đổi phông nhầm trong bản đã trích | |
| `logo` | Chép bộ icon QLaw từ bộ logo chung, dựng logo đầu trang, ghép ảnh chia sẻ | Bản clone `qhome-network` |
| `do-tim`, `do-ai` | Chấm máy tìm, xem [tests/do-tim](../tests/do-tim/README.md) | `luat-web` đang chạy |

Build và test hai gói này bằng lệnh có `-p`, không dùng `--workspace`: `cong-cu` bật `preserve_order` của `serde_json`, gộp chung thì `luat` cũng bị bật theo.
