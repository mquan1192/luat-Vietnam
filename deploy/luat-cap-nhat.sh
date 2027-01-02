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
# Đợt chạy (LUAT_DOT):
#   ngay    nguồn đổi hằng ngày: Công báo, vanban.chinhphu.vn, chỉ đạo điều hành (mặc định)
#   tuan    như "ngay", thêm nguồn đổi chậm và việc bù: án lệ, điều ước quốc tế, tình trạng hiệu lực và
#           văn bản thiếu từ bản sao vbpl.vn, tra lại văn bản chưa có toàn văn, OCR phần tồn
#   an-le | dieu-uoc | vbpl | ocr    chỉ chạy một việc
#   tu-dong "tuan" vào Chủ nhật (giờ Việt Nam, tính từ 21 giờ tối thứ Bảy), các ngày khác "ngay"
DOT="${LUAT_DOT:-ngay}"
if [ "$DOT" = tu-dong ]; then
  # Cộng 3 giờ: lượt đặt lịch 21:47 tính cho ngày hôm sau, dù GitHub chạy đúng giờ hay trễ qua nửa đêm.
  if [ "$(TZ=Asia/Ho_Chi_Minh date -d '3 hours' +%u)" = 7 ]; then DOT=tuan; else DOT=ngay; fi
fi
case "$DOT" in
  ngay | tuan | an-le | dieu-uoc | vbpl | ocr) echo "Đợt chạy: $DOT" ;;
  *) echo "LUAT_DOT không hợp lệ: $DOT" >&2; exit 2 ;;
esac
la() { case " $* " in *" $DOT "*) return 0 ;; *) return 1 ;; esac; }
if la ngay tuan; then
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
fi
if la tuan an-le; then
  "$LUAT_BIN" an-le || rc=$?
fi
if la tuan dieu-uoc; then
  # Danh mục mới, rồi tải toàn văn những điều ước kho chưa có, mỗi đợt một ít (máy chủ nguồn chậm).
  "$LUAT_BIN" dieu-uoc --tai --limit "${LUAT_DIEU_UOC:-40}" || rc=$?
fi
if la tuan; then
  # Luật Nhật (e-Gov): nguyên văn đổi thì trang tự báo bản dịch cũ, xem docs/LUAT_NHAT.md.
  "$LUAT_BIN" nhat || rc=$?
fi
if la tuan vbpl; then
  # Bản sao công khai của vbpl.vn: tình trạng hiệu lực và văn bản kho chưa có.
  "$LUAT_BIN" vbpl || rc=$?
fi
if la tuan; then
  # Nguồn hay đăng trang bìa trước, toàn văn sau: tra lại văn bản năm nay chưa có toàn văn.
  "$LUAT_BIN" vanban-bu --nam "$(TZ=Asia/Ho_Chi_Minh date +%Y)" --limit "${LUAT_BU:-100}" || rc=$?
fi
if la tuan; then
  # Công báo đăng trang trước, file tải được sau (hoặc đổi máy chủ chứa file): lấy file còn thiếu của năm nay.
  "$LUAT_BIN" bo-sung-pdf --nam "$(TZ=Asia/Ho_Chi_Minh date +%Y)" --no-build || rc=$?
fi
if la tuan ocr; then
  # Phần tồn đang chờ nhận dạng chữ hoặc chuyển Word, mỗi đợt một ít để không quá giờ.
  "$LUAT_BIN" tai-goc --limit "${LUAT_OCR_TON:-60}" || rc=$?
fi
# Chuyển .doc/.rtf và nhận dạng chữ PDF scan nếu máy có công cụ; thiếu thì văn bản vẫn vào kho,
# kèm ghi chú "chưa chuyển đổi" / "chưa nhận dạng chữ" (bù sau bằng `luat tai-goc`).
if command -v soffice >/dev/null 2>&1 || command -v libreoffice >/dev/null 2>&1; then
  "$LUAT_BIN" chuyen-doc --no-build || rc=$?
fi
if command -v tesseract >/dev/null 2>&1 && tesseract --list-langs 2>/dev/null | grep -qx vie; then
  "$LUAT_BIN" ocr --no-build || rc=$?
fi
"$LUAT_BIN" build || rc=$?
# Bảng mức phạt giao thông: lập lại khi nghị định trong kho đổi. Không đọc được thì giữ bảng cũ,
# trang tự cảnh báo; không làm hỏng lượt cập nhật.
"$LUAT_BIN" muc-phat || echo "Bảng mức phạt giao thông chưa lập lại được, cần soát src/muc_phat.rs." >&2
if la tuan; then
  "$LUAT_BIN" thieu || rc=$?
fi
if [ -z "${LUAT_KHONG_GIT:-}" ] && git status --porcelain raw data kb docs/KIEM_TRA.md docs/CAN_BO_SUNG.md | grep -q .; then
  git add raw data kb docs/KIEM_TRA.md docs/CAN_BO_SUNG.md
  git commit -m "Cập nhật dữ liệu $(TZ=Asia/Ho_Chi_Minh date +%d/%m/%Y)"
  git push -u origin "$BRANCH"
fi
# Có cấu hình R2 thì đẩy bản gốc mới lên (xem deploy/r2-dong-bo.sh).
if [ -n "${LUAT_R2_REMOTE:-}" ]; then
  LUAT_REPO="$REPO" LUAT_BIN="$LUAT_BIN" "$REPO/deploy/r2-dong-bo.sh" || rc=$?
fi
exit "${rc:-0}"
