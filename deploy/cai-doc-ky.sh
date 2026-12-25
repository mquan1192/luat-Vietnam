#!/usr/bin/env bash
# Cài dịch vụ đọc kỹ (khối "AI chọn") lên máy AI: file chạy, mô hình và đơn vị systemd. Máy này
# không cần kho văn bản, chỉ mục hay mô hình khác. Chạy lại để lên bản mới.
#
#   sudo deploy/cai-doc-ky.sh v0.1.15
#
# Lấy từ bản phát hành (hoặc LUAT_RELEASE_BASE): luat-x86_64-linux.tar.gz và luat-doc-ky.tar, kèm
# file .sha256. Đặt vào $LUAT_HOME/releases/<tag>, $LUAT_VAR/mo-hinh và /etc/systemd/system.
# Yêu cầu: Linux x86_64, glibc >= 2.39 (Debian 13, Ubuntu 24.04 trở lên), curl, tar, sha256sum; đĩa trống khoảng 1,3 GB lúc cài.
set -euo pipefail
TAG="${1:?Cách dùng: $0 <tag>}"
case "$TAG" in v[0-9]*) ;; *) echo "Tên bản không hợp lệ: $TAG" >&2; exit 2 ;; esac
HOME_DIR="${LUAT_HOME:-/opt/qlaw}"
VAR_DIR="${LUAT_VAR:-/var/lib/qlaw}"
SLUG="${LUAT_GITHUB:-mquan1192/luat-Vietnam}"
BASE="${LUAT_RELEASE_BASE:-https://github.com/$SLUG/releases/download/$TAG}"
UNIT_DIR="${LUAT_UNIT_DIR:-/etc/systemd/system}"
TU="$(cd "$(dirname "$0")" && pwd)"
[ "$(uname -s)-$(uname -m)" = "Linux-x86_64" ] || { echo "Chỉ có gói cho Linux x86_64." >&2; exit 1; }
[ -f "$TU/luat-doc-ky.service" ] || { echo "Thiếu $TU/luat-doc-ky.service" >&2; exit 1; }

# Tạm nằm cạnh nơi đặt mô hình: /tmp của máy nhỏ thường ở trong RAM.
mkdir -p "$VAR_DIR/mo-hinh"
TMP="$(mktemp -d "$VAR_DIR/cai.XXXXXX")"
trap 'rm -rf -- "$TMP"' EXIT
tai() { # <tên file>: tải vào $TMP, so SHA-256
  echo "Tải $BASE/$1"
  curl -fsSL --retry 3 -o "$TMP/$1.sha256" "$BASE/$1.sha256"
  curl -fsSL --retry 3 -o "$TMP/$1" "$BASE/$1"
  (cd "$TMP" && sha256sum -c "$1.sha256")
}

tai luat-x86_64-linux.tar.gz
tar -C "$TMP" -xzf "$TMP/luat-x86_64-linux.tar.gz"
# File chạy build trên Debian 13. Máy quá cũ thì dừng ở đây, bản đang chạy còn nguyên.
"$TMP/luat-x86_64-linux/luat" --version >/dev/null || { echo "Máy này không chạy được bản vừa tải, cần glibc từ 2.39 (Debian 13, Ubuntu 24.04 trở lên)." >&2; exit 1; }
[ "$(cat "$TMP/luat-x86_64-linux/VERSION")" = "$TAG" ] || { echo "Gói không phải bản $TAG" >&2; exit 1; }
mkdir -p "$HOME_DIR/releases/$TAG"
install -m 0755 "$TMP/luat-x86_64-linux/luat-web" "$HOME_DIR/releases/$TAG/luat-web"

# Mô hình chỉ tải lại khi mã của gói đổi.
DAU="$VAR_DIR/mo-hinh/doc-ky/GOI.sha256"
curl -fsSL --retry 3 -o "$TMP/ma" "$BASE/luat-doc-ky.tar.sha256"
if [ -f "$DAU" ] && cmp -s "$TMP/ma" "$DAU"; then
  echo "Mô hình đọc kỹ: đã có"
else
  tai luat-doc-ky.tar
  mkdir "$TMP/mo"
  tar -C "$TMP/mo" --no-same-owner -xf "$TMP/luat-doc-ky.tar"
  rm -f "$TMP/luat-doc-ky.tar"
  for f in doc-ky/model.onnx doc-ky/tokenizer.json libonnxruntime.so; do
    [ -f "$TMP/mo/$f" ] || { echo "Gói mô hình thiếu $f" >&2; exit 1; }
  done
  cp "$TMP/ma" "$TMP/mo/doc-ky/GOI.sha256"
  chmod -R a+rX "$TMP/mo"
  mv -f "$TMP/mo/libonnxruntime.so" "$VAR_DIR/mo-hinh/libonnxruntime.so"
  rm -rf "$VAR_DIR/mo-hinh/doc-ky"
  mv -T "$TMP/mo/doc-ky" "$VAR_DIR/mo-hinh/doc-ky"
fi
ln -sfn "$HOME_DIR/releases/$TAG" "$HOME_DIR/current.moi"
mv -T "$HOME_DIR/current.moi" "$HOME_DIR/current"

id -u luat >/dev/null 2>&1 || useradd --system --no-create-home --shell /usr/sbin/nologin luat
install -m 0644 "$TU/luat-doc-ky.service" "$UNIT_DIR/luat-doc-ky.service"
if [ -d /run/systemd/system ]; then
  systemctl daemon-reload
  systemctl enable luat-doc-ky.service
  systemctl restart luat-doc-ky.service
  for _ in $(seq 1 60); do
    if curl -fsS -o /dev/null http://127.0.0.1:8102/healthz 2>/dev/null; then
      echo "Dịch vụ đọc kỹ đang chạy ở 127.0.0.1:8102 (bản $TAG)"
      exit 0
    fi
    sleep 1
  done
  echo "Dịch vụ chưa trả lời sau 60 giây; xem: journalctl -u luat-doc-ky -n 50" >&2
  exit 1
fi
echo "Đã đặt file; máy này không chạy systemd nên chưa khởi động dịch vụ."
