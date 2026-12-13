#!/usr/bin/env bash
# Cập nhật kho trên máy nhà: thu văn bản mới, dựng KB, commit và đẩy lên nhánh dữ liệu.
# Yêu cầu: repo đã clone tại $LUAT_REPO, git có quyền push (deploy key / token của máy nhà).
set -euo pipefail
REPO="${LUAT_REPO:-/opt/luat/repo}"
BRANCH="${LUAT_BRANCH:-du-lieu/cap-nhat}"
cd "$REPO"
git fetch origin main
git checkout -B "$BRANCH" origin/main
cargo build --release --quiet --bin luat
./target/release/luat crawl --loai luat || rc=$?
./target/release/luat crawl --loai van-ban-hop-nhat --chi-gom vbhn-vpqh || rc=$?
if git status --porcelain raw data kb | grep -q .; then
  git add raw data kb
  git commit -m "Cập nhật dữ liệu $(TZ=Asia/Ho_Chi_Minh date +%d/%m/%Y)"
  git push -u origin "$BRANCH"
fi
# Có cấu hình R2 thì đẩy bản gốc mới lên (xem deploy/r2-dong-bo.sh).
if [ -n "${LUAT_R2_REMOTE:-}" ]; then
  LUAT_REPO="$REPO" "$REPO/deploy/r2-dong-bo.sh" || rc=$?
fi
exit "${rc:-0}"
