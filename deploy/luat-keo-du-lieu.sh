#!/usr/bin/env bash
# Kéo dữ liệu mới về máy nhà khi việc thu thập chạy trên GitHub Actions (workflow cap-nhat):
# kéo nhánh main của repo dữ liệu và gói Thông tư, Quyết định ở bản phát hành "du-lieu", rồi khởi
# động lại luat-web nếu có gì đổi. Không thu thập, không OCR, nên nhẹ và chạy được hằng ngày.
#
#   sudo deploy/luat-keo-du-lieu.sh
#
# Biến: LUAT_HOME (mặc định /opt/qlaw), LUAT_VAR (/var/lib/qlaw), LUAT_DATA (repo dữ liệu,
# $LUAT_VAR/repo), LUAT_GITHUB (mquan1192/luat-Vietnam), LUAT_THE_GOI (du-lieu), LUAT_SERVICE
# (luat-web.service), LUAT_MO_HINH ($LUAT_VAR/mo-hinh), LUAT_INDEX ($LUAT_VAR/index), LUAT_WEB_BIN
# ($LUAT_HOME/current/luat-web). Máy cài kiểu cũ: LUAT_HOME=/opt/luat LUAT_VAR=/opt/luat.
set -euo pipefail
REPO_SLUG="${LUAT_GITHUB:-mquan1192/luat-Vietnam}"
HOME_DIR="${LUAT_HOME:-/opt/qlaw}"
VAR_DIR="${LUAT_VAR:-/var/lib/qlaw}"
DATA_REPO="${LUAT_DATA:-$VAR_DIR/repo}"
SERVICE="${LUAT_SERVICE:-luat-web.service}"
BASE="https://github.com/$REPO_SLUG/releases/download/${LUAT_THE_GOI:-du-lieu}"
GOI_ASSET="luat-du-lieu-goi"
[ -d "$DATA_REPO/.git" ] || { echo "Không thấy repo dữ liệu ở $DATA_REPO" >&2; exit 1; }
doi=0

# Chạy git bằng chủ của repo để file mới không thuộc root.
OWNER="$(stat -c %U "$DATA_REPO")"
g() {
  if [ "$(id -un)" = "$OWNER" ]; then git -C "$DATA_REPO" "$@"; else runuser -u "$OWNER" -- git -C "$DATA_REPO" "$@"; fi
}
if [ -n "$(g status --porcelain -- data kb raw)" ]; then
  echo "Bỏ qua kéo main: $DATA_REPO có thay đổi chưa commit" >&2
else
  truoc="$(g rev-parse HEAD)"
  if g fetch -q origin main && g checkout -q -B main origin/main; then
    if [ "$(g rev-parse HEAD)" != "$truoc" ]; then
      doi=1
      echo "Dữ liệu: $(g log -1 --format='%h %cd' --date=short)"
    fi
  else
    echo "Không kéo được main; giữ dữ liệu hiện có" >&2
  fi
fi

# Gói chỉ tải lại khi mã SHA-256 trên bản phát hành khác với gói đang dùng.
TMP="$(mktemp -d)"
trap 'rm -rf -- "$TMP"' EXIT
if curl -fsSL --retry 3 -o "$TMP/$GOI_ASSET.tar.gz.sha256" "$BASE/$GOI_ASSET.tar.gz.sha256" 2>/dev/null; then
  moi="$(cut -d' ' -f1 "$TMP/$GOI_ASSET.tar.gz.sha256")"
  cu="$(cat "$DATA_REPO/goi/SHA256" 2>/dev/null || true)"
  if [ -n "$moi" ] && [ "$moi" != "$cu" ]; then
    echo "Tải $BASE/$GOI_ASSET.tar.gz"
    curl -fsSL --retry 3 -o "$TMP/$GOI_ASSET.tar.gz" "$BASE/$GOI_ASSET.tar.gz"
    (cd "$TMP" && sha256sum -c "$GOI_ASSET.tar.gz.sha256")
    rm -rf "$DATA_REPO/goi.moi"
    mkdir -p "$DATA_REPO/goi.moi"
    tar -C "$DATA_REPO/goi.moi" -xzf "$TMP/$GOI_ASSET.tar.gz"
    printf '%s\n' "$moi" > "$DATA_REPO/goi.moi/SHA256"
    chown -R --reference="$DATA_REPO" "$DATA_REPO/goi.moi"
    rm -rf "$DATA_REPO/goi.cu"
    [ -d "$DATA_REPO/goi" ] && mv -T "$DATA_REPO/goi" "$DATA_REPO/goi.cu"
    mv -T "$DATA_REPO/goi.moi" "$DATA_REPO/goi"
    rm -rf "$DATA_REPO/goi.cu"
    doi=1
    echo "Gói dữ liệu: $(cut -c1-12 "$DATA_REPO/goi/NGUON")"
  fi
else
  echo "Chưa có bản phát hành du-lieu (workflow cap-nhat chưa chạy lần nào); giữ gói hiện có."
fi

# Tìm theo nghĩa: máy đã có mô hình (deploy/tai-mo-hinh.sh) thì tính vectơ cho các điều mới hoặc
# đổi nội dung. Lần đầu tính cả kho, khoảng hai giờ với 2 luồng; các lần sau vài phút. Lỗi ở bước
# này không chặn việc cập nhật dữ liệu: web vẫn chạy, tìm theo từ như trước.
MO_HINH="${LUAT_MO_HINH:-$VAR_DIR/mo-hinh}"
INDEX="${LUAT_INDEX:-$VAR_DIR/index}"
# Dùng luat-web (--nhung) vì bản `luat` trong gói cài có thể dựng tĩnh, không nạp được ONNX Runtime.
LUAT_WEB_BIN="${LUAT_WEB_BIN:-$HOME_DIR/current/luat-web}"
KHO="$INDEX/nghia/kho.json"
if [ -f "$MO_HINH/model_quantized.onnx" ] && [ -x "$LUAT_WEB_BIN" ] && [ -d "$INDEX" ] \
  && { [ "$doi" = 1 ] || [ ! -f "$KHO" ]; }; then
  CHU_INDEX="$(stat -c %U "$INDEX")"
  truoc="$(stat -c %Y "$KHO" 2>/dev/null || echo 0)"
  nhung=("$LUAT_WEB_BIN" --data "$DATA_REPO" --index "$INDEX" --mo-hinh "$MO_HINH" --nhung)
  if [ "$(id -un)" != "$CHU_INDEX" ]; then nhung=(runuser -u "$CHU_INDEX" -- "${nhung[@]}"); fi
  if nice -n 10 "${nhung[@]}"; then
    [ "$(stat -c %Y "$KHO" 2>/dev/null || echo 0)" = "$truoc" ] || doi=1
  else
    echo "Không cập nhật được kho vectơ tìm theo nghĩa; giữ kho hiện có" >&2
  fi
fi

if [ "$doi" = 1 ] && command -v systemctl >/dev/null && systemctl list-unit-files "$SERVICE" >/dev/null 2>&1; then
  systemctl try-restart "$SERVICE" && echo "Đã khởi động lại $SERVICE"
fi
[ "$doi" = 1 ] || echo "Không có gì mới."
