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
# Phần luật hiện khoảng 2 GB: một lần đồng bộ đầy đủ dùng vài nghìn lượt ghi.
set -euo pipefail
REPO="${LUAT_REPO:-/var/lib/qlaw/repo}"
REMOTE="${LUAT_R2_REMOTE:-r2:luat-goc}"
cd "$REPO"
# Giữ trong gói free (anh Quân chốt 13/12/2026): chỉ đẩy bản gốc của luật, bộ luật, hiến pháp,
# pháp lệnh, văn bản hợp nhất. Văn bản dưới luật dùng link nguồn chính thống (đã lưu sha256 trong
# meta.json); muốn đẩy thêm văn bản nào thì ghi id vào deploy/r2-them.txt (mỗi dòng "congbao/12345").
# raw/nhap/ (file anh tự tải từ trang thương mại) không đưa lên R2 công khai.
LIST="$(mktemp)"
trap 'rm -f "$LIST"' EXIT
python3 - "$LIST" <<'PY'
import json, os, sys
CHINH = {"Luật", "Bộ luật", "Hiến pháp", "Pháp lệnh", "Văn bản hợp nhất"}
ids = {d["id"].replace("-", "/", 1) for d in json.load(open("data/catalog.json"))["van_ban"] if d["loai"] in CHINH}
if os.path.exists("deploy/r2-them.txt"):
    ids |= {l.strip() for l in open("deploy/r2-them.txt", encoding="utf-8") if l.strip() and not l.startswith("#")}
out = []
for i in sorted(ids):
    if i.startswith("nhap/"):
        continue
    m = f"raw/{i}/meta.json"
    if not os.path.exists(m):
        continue
    for f in json.load(open(m, encoding="utf-8")).get("files", []):
        p = f.get("path")
        if p and os.path.exists(p) and p.lower().endswith((".docx", ".doc", ".pdf", ".rtf")):
            out.append(p[len("raw/"):])
open(sys.argv[1], "w", encoding="utf-8").write("\n".join(out) + "\n")
print(f"{len(out)} file, {sum(os.path.getsize('raw/' + p) for p in out) / 1e9:.2f} GB", file=sys.stderr)
PY
# --checksum: so theo nội dung, chỉ đẩy file mới / đổi (tiết kiệm lượt ghi Class A).
rclone copy raw "$REMOTE/raw" --files-from "$LIST" \
  --checksum --transfers 4 --s3-no-check-bucket --stats-one-line -v
