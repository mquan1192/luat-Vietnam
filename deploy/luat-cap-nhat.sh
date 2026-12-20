#!/usr/bin/env bash
# Cập nhật kho trên máy nhà: thu văn bản mới, dựng KB, commit và đẩy lên nhánh dữ liệu.
# Yêu cầu: repo đã clone tại $LUAT_REPO, git có quyền push (deploy key / token của máy nhà).
set -euo pipefail
REPO="${LUAT_REPO:-/var/lib/qlaw/repo}"
BRANCH="${LUAT_BRANCH:-du-lieu/cap-nhat}"
cd "$REPO"
# LUAT_KHONG_GIT=1: chỉ thu thập và dựng, không đổi nhánh, không commit (workflow cap-nhat của
# GitHub Actions tự lo phần git).
if [ -z "${LUAT_KHONG_GIT:-}" ]; then
  git fetch origin main
  git checkout -B "$BRANCH" origin/main
fi
# Ưu tiên file chạy build sẵn (deploy/cai-ban-phat-hanh.sh); không có thì build tại chỗ bằng cargo.
LUAT_BIN="${LUAT_BIN:-/opt/qlaw/current/luat}"
if [ ! -x "$LUAT_BIN" ]; then
  cargo build --release --quiet --bin luat
  LUAT_BIN=./target/release/luat
fi
# Công báo: mọi loại văn bản quy phạm. Mỗi loại chỉ đọc vài trang danh sách đầu (văn bản mới nằm
# ở đó), không đi hết lịch sử quyết định cá biệt. "hien-phap" hầu như không có văn bản mới nhưng
# vẫn phải đọc: ngày "tổng hợp đến" của kho là mốc cũ nhất trong các loại đã thu. Kho không theo
# dõi "lenh" (lệnh công bố luật: không có quy định để tra), nên manifest không có mục đó.
CB_LOAI="${LUAT_CB_LOAI:-hien-phap,luat,phap-lenh,nghi-quyet,nghi-quyet-lien-tich,nghi-dinh,quyet-dinh,chi-thi,thong-tu,thong-tu-lien-tich}"
"$LUAT_BIN" crawl --loai "$CB_LOAI" --max-pages "${LUAT_CB_TRANG:-5}" --no-build || rc=$?
"$LUAT_BIN" crawl --loai van-ban-hop-nhat --chi-gom vbhn-vpqh --no-build || rc=$?
# vanban.chinhphu.vn đăng sớm hơn Công báo khoảng hai tuần (thường là PDF scan). Lấy từ năm của
# 30 ngày trước để không sót văn bản cuối tháng 12.
TU_NAM="$(TZ=Asia/Ho_Chi_Minh date -d '30 days ago' +%Y)"
"$LUAT_BIN" vanban --co-quan quoc-hoi,ubtvqh,chinh-phu,thu-tuong,moi-co-quan \
  --tu-nam "$TU_NAM" --tat-ca --moi-nhat --no-build || rc=$?
# Văn bản chỉ đạo điều hành (công điện, thông báo, quyết định cá biệt): chỉ ghi số hiệu, ngày,
# trích yếu và liên kết nguồn vào data/dieu-hanh/, không tải file.
"$LUAT_BIN" dieu-hanh --tu-nam "$TU_NAM" --moi-nhat || rc=$?
# Chuyển .doc/.rtf và nhận dạng chữ PDF scan nếu máy có công cụ; thiếu thì văn bản vẫn vào kho,
# kèm ghi chú "chưa chuyển đổi" / "chưa nhận dạng chữ" (bù sau bằng `luat tai-goc`).
if command -v soffice >/dev/null 2>&1 || command -v libreoffice >/dev/null 2>&1; then
  "$LUAT_BIN" chuyen-doc --no-build || rc=$?
fi
if command -v tesseract >/dev/null 2>&1 && tesseract --list-langs 2>/dev/null | grep -qx vie; then
  "$LUAT_BIN" ocr --no-build || rc=$?
fi
"$LUAT_BIN" build || rc=$?
if [ -z "${LUAT_KHONG_GIT:-}" ] && git status --porcelain raw data kb docs/KIEM_TRA.md | grep -q .; then
  git add raw data kb docs/KIEM_TRA.md
  git commit -m "Cập nhật dữ liệu $(TZ=Asia/Ho_Chi_Minh date +%d/%m/%Y)"
  git push -u origin "$BRANCH"
fi
# Có cấu hình R2 thì đẩy bản gốc mới lên (xem deploy/r2-dong-bo.sh).
if [ -n "${LUAT_R2_REMOTE:-}" ]; then
  LUAT_REPO="$REPO" "$REPO/deploy/r2-dong-bo.sh" || rc=$?
fi
exit "${rc:-0}"
