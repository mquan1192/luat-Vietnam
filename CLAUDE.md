# luat-Vietnam: quy tắc cho Claude

Dùng bộ Q Kit 4.0.0 (repo `mquan1192/ai-skills`). Skill nằm ở `.claude/skills/`, chương trình `q` ở `.claude/qkit/bin/q` (hook mở phiên tự tải và kiểm SHA-256, không commit).

- Code Rust: skill `code-rust`; soát thay đổi: `review-code`. Kiểm trước khi merge: `cargo fmt --check`, `cargo clippy`, `cargo test`.
- Giao diện: skill `design-web`; gợi ý lỗi tĩnh bằng `q design ui-lint src/web/style.css`.
- Câu chữ trên trang, README, `docs/`: skill `writing-style-check`; chuỗi Anh, Nhật ở `src/web/dich/` theo `docs/NGON_NGU.md`.
- Tra văn bản trong `kb/`: skill `kb-search`, lệnh `q kb search "<từ khóa>" --top 5`. Chỉ mục của kho này lớn (khoảng 5,6 GB, dựng khoảng 10 phút) nên không tự dựng khi mở phiên; cần thì chạy `q kb build`. Tra nhanh một chuỗi thì dùng `rg` trong `kb/`.
- `kb/` và `docs/KIEM_TRA.md` do `luat build` sinh ra: sửa ở `raw/`, `data/` hoặc mã nguồn rồi dựng lại, không sửa tay.
