#!/usr/bin/env bash
# Đẩy bản gốc (raw/**/*.docx|doc|pdf) lên Cloudflare R2, giữ nguyên đường dẫn trong repo.
# Khóa trên R2 = đường dẫn trong repo, vd. raw/congbao/470458/2026_519_24-2026-QH16.docx,
# nên link tải = $LUAT_GOC_BASE/<đường dẫn> và khớp với meta.json (sha256).
#
# Chuẩn bị một lần (rclone >= 1.60):
#   rclone config create r2 s3 provider=Cloudflare access_key_id=<KEY> secret_access_key=<SECRET> \
#     endpoint=https://<ACCOUNT_ID>.r2.cloudflarestorage.com acl=private
#   Tạo bucket "luat-goc", gắn tên miền riêng (đã chốt: vanban-luat.qhome.cloud) trong Cloudflare: R2 > bucket > Settings > Custom Domains.
#
# Gói free R2: 10 GB lưu trữ, 1 triệu Class A (ghi), 10 triệu Class B (đọc) mỗi tháng, không tính băng thông.
# Kho hiện ~1,3 GB, ~1.700 file: một lần đồng bộ đầy đủ dùng ~1.700 lượt ghi.
set -euo pipefail
REPO="${LUAT_REPO:-/opt/luat/repo}"
REMOTE="${LUAT_R2_REMOTE:-r2:luat-goc}"
cd "$REPO"
# --checksum: so theo nội dung, chỉ đẩy file mới / đổi (tiết kiệm lượt ghi Class A).
# raw/nhap/ (file anh tự tải từ trang thương mại) không đưa lên R2 công khai.
rclone copy raw "$REMOTE/raw" \
  --filter "- nhap/**" --filter "+ *.docx" --filter "+ *.doc" --filter "+ *.pdf" --filter "+ *.rtf" --filter "- *" \
  --checksum --transfers 4 --s3-no-check-bucket --stats-one-line -v
