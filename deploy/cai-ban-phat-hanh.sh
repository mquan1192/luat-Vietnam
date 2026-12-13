#!/usr/bin/env bash
# Cài file chạy đã build sẵn từ GitHub Releases lên máy nhà (không cần cài Rust).
#
#   sudo deploy/cai-ban-phat-hanh.sh           # bản phát hành mới nhất
#   sudo deploy/cai-ban-phat-hanh.sh v0.3.0    # một bản cụ thể
#   sudo deploy/cai-ban-phat-hanh.sh --ve v0.2.0   # quay về bản đã cài trước đó, không tải lại
#
# Việc làm: tải gói, so SHA-256, giải nén vào $LUAT_HOME/releases/<tag>/, trỏ $LUAT_HOME/current
# sang bản đó rồi khởi động lại luat-web. Các bản cũ được giữ để quay về.
# Yêu cầu: Linux x86_64, glibc >= 2.35 (Ubuntu 22.04, Debian 12 trở lên), curl, tar, sha256sum.
set -euo pipefail

REPO_SLUG="${LUAT_GITHUB:-mquan1192/luat-Vietnam}"
HOME_DIR="${LUAT_HOME:-/opt/luat}"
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

VER="$(cat "$TMP/$ASSET/VERSION")"
case "$VER" in
  v[0-9A-Za-z.-]*) ;;
  *) echo "Tên bản không hợp lệ trong gói: $VER" >&2; exit 1 ;;
esac
DEST="$HOME_DIR/releases/$VER"
mkdir -p "$DEST"
install -m 0755 "$TMP/$ASSET/luat" "$TMP/$ASSET/luat-web" "$DEST/"
install -m 0644 "$TMP/$ASSET/VERSION" "$DEST/"
doi_ban "$VER"
