#!/usr/bin/env bash
# Đóng gói thư mục goi/ (Thông tư, Quyết định; không nằm trong git) để đưa lên GitHub Releases.
#
#   deploy/dong-goi-du-lieu.sh            # tạo dist/luat-du-lieu-goi.tar.gz và .sha256
#   deploy/dong-goi-du-lieu.sh v0.1.3     # tạo rồi tải lên bản phát hành v0.1.3 (cần gh đã đăng nhập)
#
# Chạy sau `luat build` trên máy có bản gốc (máy thu thập). Gói gồm data/, kb/, docs/ của goi/.
set -euo pipefail
ROOT="${LUAT_REPO:-$(cd "$(dirname "$0")/.." && pwd)}"
GOI="$ROOT/goi"
ASSET="luat-du-lieu-goi"
DIST="$ROOT/dist"
[ -f "$GOI/data/catalog.json" ] || { echo "Chưa có $GOI/data/catalog.json: chạy luat build trên máy có bản gốc trước." >&2; exit 1; }
mkdir -p "$DIST"
# Ghi kèm mốc dữ liệu để máy cài biết gói dựng từ commit nào.
git -C "$ROOT" log -1 --format='%H %cI' > "$GOI/NGUON"
tar -C "$GOI" --sort=name --owner=0 --group=0 --numeric-owner -czf "$DIST/$ASSET.tar.gz" NGUON data kb docs
(cd "$DIST" && sha256sum "$ASSET.tar.gz" > "$ASSET.tar.gz.sha256")
ls -l "$DIST/$ASSET.tar.gz"
if [ -n "${1:-}" ]; then
  gh release upload "$1" "$DIST/$ASSET.tar.gz" "$DIST/$ASSET.tar.gz.sha256" --clobber
fi
