#!/usr/bin/env bash
# Cài file chạy đã build sẵn từ GitHub Releases lên máy chủ (không cần cài Rust).
# Máy mới: chạy deploy/cai-lan-dau.sh trước (tạo user, thư mục, repo dữ liệu, unit).
#
#   sudo deploy/cai-ban-phat-hanh.sh           # bản phát hành mới nhất
#   sudo deploy/cai-ban-phat-hanh.sh v0.3.0    # một bản cụ thể
#   sudo deploy/cai-ban-phat-hanh.sh --ve v0.2.0   # quay về bản đã cài trước đó, không tải lại
#
# Việc làm: tải gói, so SHA-256, giải nén vào $LUAT_HOME/releases/<tag>/, trỏ $LUAT_HOME/current
# sang bản đó rồi khởi động lại luat-web. Các bản cũ được giữ để quay về.
# Thư mục: LUAT_HOME (mặc định /opt/qlaw: releases/, current) và LUAT_VAR (mặc định /var/lib/qlaw:
# repo/ dữ liệu, index/, mo-hinh/). Máy cài kiểu cũ: LUAT_HOME=/opt/luat LUAT_VAR=/opt/luat.
# Yêu cầu: Linux x86_64, glibc >= 2.39 (Debian 13, Ubuntu 24.04 trở lên), curl, tar, sha256sum.
set -euo pipefail

REPO_SLUG="${LUAT_GITHUB:-mquan1192/luat-Vietnam}"
HOME_DIR="${LUAT_HOME:-/opt/qlaw}"
VAR_DIR="${LUAT_VAR:-/var/lib/qlaw}"
SERVICE="${LUAT_SERVICE:-luat-web.service}"
ASSET="luat-x86_64-linux"

doi_ban() {
  local tag="$1" dir="$HOME_DIR/releases/$1"
  [ -x "$dir/luat-web" ] || { echo "Chưa có bản $tag trong $HOME_DIR/releases" >&2; exit 1; }
  ln -sfn "$dir" "$HOME_DIR/current.moi"
  mv -T "$HOME_DIR/current.moi" "$HOME_DIR/current"
  echo "Đang dùng bản $tag ($dir)"
  if command -v systemctl >/dev/null && systemctl list-unit-files "$SERVICE" >/dev/null 2>&1; then
    systemctl try-restart "$SERVICE" && echo "Đã khởi động lại $SERVICE"
  fi
}

if [ "${1:-}" = "--ve" ]; then
  [ -n "${2:-}" ] || { echo "Cách dùng: $0 --ve <tag>" >&2; exit 2; }
  doi_ban "$2"
  exit 0
fi

[ "$(uname -s)-$(uname -m)" = "Linux-x86_64" ] || { echo "Gói build sẵn chỉ có cho Linux x86_64; máy này là $(uname -s)-$(uname -m). Hãy build tại chỗ bằng cargo." >&2; exit 1; }

TAG="${1:-}"
if [ -n "${LUAT_RELEASE_BASE:-}" ]; then
  # Nguồn khác (máy chủ nội bộ, thư mục đã tải sẵn qua http) thay cho GitHub.
  BASE="$LUAT_RELEASE_BASE"
elif [ -n "$TAG" ]; then
  BASE="https://github.com/$REPO_SLUG/releases/download/$TAG"
else
  BASE="https://github.com/$REPO_SLUG/releases/latest/download"
fi

TMP="$(mktemp -d)"
trap 'rm -rf -- "$TMP"' EXIT
echo "Tải $BASE/$ASSET.tar.gz"
curl -fsSL --retry 3 -o "$TMP/$ASSET.tar.gz" "$BASE/$ASSET.tar.gz"
curl -fsSL --retry 3 -o "$TMP/$ASSET.tar.gz.sha256" "$BASE/$ASSET.tar.gz.sha256"
(cd "$TMP" && sha256sum -c "$ASSET.tar.gz.sha256")
tar -C "$TMP" -xzf "$TMP/$ASSET.tar.gz"
# File chạy build trên Debian 13. Máy quá cũ thì dừng ở đây, bản đang chạy còn nguyên.
"$TMP/$ASSET/luat" --version >/dev/null || { echo "Máy này không chạy được bản vừa tải, cần glibc từ 2.39 (Debian 13, Ubuntu 24.04 trở lên)." >&2; exit 1; }

VER="$(cat "$TMP/$ASSET/VERSION")"
case "$VER" in
  v[0-9A-Za-z.-]*) ;;
  *) echo "Tên bản không hợp lệ trong gói: $VER" >&2; exit 1 ;;
esac
DEST="$HOME_DIR/releases/$VER"
mkdir -p "$DEST"
install -m 0755 "$TMP/$ASSET/luat" "$TMP/$ASSET/luat-web" "$DEST/"
install -m 0644 "$TMP/$ASSET/VERSION" "$DEST/"

# Dữ liệu (data/, kb/) không nằm trong gói mà ở repo $LUAT_DATA: kéo bản main mới nhất để web có
# đủ văn bản của bản phát hành. Bỏ qua khi repo có thay đổi chưa commit; LUAT_KHONG_KEO_DU_LIEU=1 để tắt.
DATA_REPO="${LUAT_DATA:-$VAR_DIR/repo}"
if [ -z "${LUAT_KHONG_KEO_DU_LIEU:-}" ] && [ -d "$DATA_REPO/.git" ]; then
  # Chạy git bằng chủ của repo để file mới không thuộc root (dịch vụ cập nhật chạy bằng user đó).
  OWNER="$(stat -c %U "$DATA_REPO")"
  g() {
    if [ "$(id -un)" = "$OWNER" ]; then git -C "$DATA_REPO" "$@"; else runuser -u "$OWNER" -- git -C "$DATA_REPO" "$@"; fi
  }
  if [ -n "$(g status --porcelain -- data kb raw)" ]; then
    echo "Bỏ qua cập nhật dữ liệu: $DATA_REPO có thay đổi chưa commit" >&2
  else
    if g fetch -q origin main && g checkout -q -B main origin/main; then
      echo "Dữ liệu: $(g log -1 --format='%h %cd' --date=short)"
    else
      echo "Không kéo được dữ liệu mới; web vẫn chạy với dữ liệu cũ" >&2
    fi
  fi
fi

# Hai file dữ liệu không nằm trong git (gói Thông tư, Quyết định và kho vectơ) lấy từ cùng bản
# phát hành. Bản phát hành không kèm thì lấy ở địa chỉ dự phòng: LUAT_DU_LIEU_BASE, hoặc dòng "url"
# của deploy/goi-nen.txt trong repo dữ liệu (nếu có); khi đó so thêm SHA-256 ghi trong goi-nen.txt.
KE="$DATA_REPO/deploy/goi-nen.txt"
tai_du_lieu() { # <tên file>: tải vào $TMP/<tên file>, đã kiểm SHA-256; 1 nếu không nơi nào có
  local ten="$1" goc sha
  goc="$BASE"
  if ! curl -fsSL --retry 3 -o "$TMP/$ten.sha256" "$goc/$ten.sha256" 2>/dev/null; then
    goc="${LUAT_DU_LIEU_BASE:-}"
    if [ -z "$goc" ] && [ -f "$KE" ]; then goc="$(awk '$1=="url"{print $2; exit}' "$KE")"; fi
    [ -n "$goc" ] || return 1
    goc="${goc%/}"
    curl -fsSL --retry 3 -o "$TMP/$ten.sha256" "$goc/$ten.sha256" 2>/dev/null || return 1
    if [ -z "${LUAT_DU_LIEU_BASE:-}" ]; then
      sha="$(awk -v t="$ten" '$1==t{print $2; exit}' "$KE")"
      if [ -z "$sha" ] || [ "$sha" != "$(cut -d' ' -f1 "$TMP/$ten.sha256")" ]; then
        echo "Mã SHA-256 của $goc/$ten không khớp deploy/goi-nen.txt" >&2
        exit 1
      fi
    fi
  fi
  echo "Tải $goc/$ten"
  curl -fsSL --retry 3 -o "$TMP/$ten" "$goc/$ten" || { echo "Không tải được $goc/$ten" >&2; exit 1; }
  (cd "$TMP" && sha256sum -c "$ten.sha256") || { echo "File $ten sai SHA-256" >&2; exit 1; }
}

# Gói Thông tư, Quyết định: giải nén vào $DATA_REPO/goi. Không nơi nào có gói thì giữ gói cũ.
# LUAT_KHONG_TAI_GOI=1 để tắt.
GOI_ASSET="luat-du-lieu-goi"
if [ -z "${LUAT_KHONG_TAI_GOI:-}" ] && [ -d "$DATA_REPO" ]; then
  if tai_du_lieu "$GOI_ASSET.tar.gz"; then
    rm -rf "$DATA_REPO/goi.moi"
    mkdir -p "$DATA_REPO/goi.moi"
    tar -C "$DATA_REPO/goi.moi" -xzf "$TMP/$GOI_ASSET.tar.gz"
    # luat-keo-du-lieu.sh so mã này với bản "du-lieu" để khỏi tải lại đúng gói vừa cài.
    cut -d' ' -f1 "$TMP/$GOI_ASSET.tar.gz.sha256" > "$DATA_REPO/goi.moi/SHA256"
    chown -R --reference="$DATA_REPO" "$DATA_REPO/goi.moi"
    rm -rf "$DATA_REPO/goi.cu"
    [ -d "$DATA_REPO/goi" ] && mv -T "$DATA_REPO/goi" "$DATA_REPO/goi.cu"
    mv -T "$DATA_REPO/goi.moi" "$DATA_REPO/goi"
    rm -rf "$DATA_REPO/goi.cu"
    echo "Gói dữ liệu: $(cut -c1-12 "$DATA_REPO/goi/NGUON")"
  else
    echo "Không có $GOI_ASSET.tar.gz ở bản phát hành và địa chỉ dự phòng; giữ gói dữ liệu hiện có (nếu có)."
  fi
fi
# Kho vectơ tìm theo nghĩa tính sẵn (luat-kho-vecto.tar, không nằm trong git): máy chưa có kho thì
# lấy về (cùng cách với gói ở trên), để không phải tính lại cả kho (khoảng hai giờ). Máy đã có kho thì giữ
# nguyên: điều mới do deploy/luat-keo-du-lieu.sh tính thêm. LUAT_KHONG_TAI_KHO=1 để tắt.
VT_ASSET="luat-kho-vecto"
INDEX="${LUAT_INDEX:-$VAR_DIR/index}"
if [ -z "${LUAT_KHONG_TAI_KHO:-}" ] && [ -d "$INDEX" ] && [ ! -f "$INDEX/nghia/kho.json" ]; then
  if tai_du_lieu "$VT_ASSET.tar"; then
    rm -rf "$INDEX/nghia.moi"
    mkdir -p "$INDEX/nghia.moi"
    tar -C "$INDEX/nghia.moi" --strip-components=1 -xf "$TMP/$VT_ASSET.tar"
    [ -f "$INDEX/nghia.moi/kho.json" ] || { echo "Gói $VT_ASSET.tar không có kho.json" >&2; exit 1; }
    chown -R --reference="$INDEX" "$INDEX/nghia.moi"
    rm -rf "$INDEX/nghia"
    mv -T "$INDEX/nghia.moi" "$INDEX/nghia"
    echo "Kho vectơ: đã đặt vào $INDEX/nghia"
  else
    echo "Không có $VT_ASSET.tar ở bản phát hành và địa chỉ dự phòng; kho vectơ sẽ do deploy/luat-keo-du-lieu.sh tính (cần mô hình)."
  fi
fi
doi_ban "$VER"
