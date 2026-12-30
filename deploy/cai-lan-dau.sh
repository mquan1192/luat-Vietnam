#!/usr/bin/env bash
# Chuẩn bị một máy mới cho QLaw theo hợp đồng trang của QHome (repo qhome-network,
# contracts/site.md). Chạy một lần bằng root; chạy lại không hỏng gì, việc nào xong rồi thì bỏ qua.
#
#   sudo deploy/cai-lan-dau.sh
#   hoặc, trên máy chưa có gì (thay <tag> bằng bản cần cài):
#   curl -fsSL -o cai-lan-dau.sh https://raw.githubusercontent.com/mquan1192/luat-Vietnam/<tag>/deploy/cai-lan-dau.sh
#   sudo bash cai-lan-dau.sh
#
# Việc làm:
#   1. Tạo user hệ thống `luat` (không đăng nhập được).
#   2. Tạo /opt/qlaw/releases (file chạy, chỉ đọc lúc chạy) và /var/lib/qlaw/{index,mo-hinh}.
#      Dịch vụ chỉ ghi vào /var/lib/qlaw/index và so-ghi (systemd tạo so-ghi lúc chạy).
#   3. Clone repo dữ liệu (nhánh main, chỉ commit mới nhất) vào /var/lib/qlaw/repo.
#   4. Cài unit luat-web.service và bật khởi động cùng máy. Chưa chạy dịch vụ: bước sau là
#      deploy/cai-ban-phat-hanh.sh (cài file chạy, gói Thông tư, Quyết định, rồi khởi động).
# Không đụng tới /etc/qhome và drop-in qhome.conf: phần đó của qhome-network.
#
# Biến: LUAT_HOME (/opt/qlaw), LUAT_VAR (/var/lib/qlaw), LUAT_GITHUB (mquan1192/luat-Vietnam),
# LUAT_USER (luat). LUAT_KHONG_CLONE=1 bỏ bước 3 (máy không ra được GitHub: tự chép repo vào).
set -euo pipefail
[ "$(id -u)" = 0 ] || { echo "Cần chạy bằng root (sudo)." >&2; exit 1; }
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_SLUG="${LUAT_GITHUB:-mquan1192/luat-Vietnam}"
HOME_DIR="${LUAT_HOME:-/opt/qlaw}"
VAR_DIR="${LUAT_VAR:-/var/lib/qlaw}"
NGUOI="${LUAT_USER:-luat}"
UNIT="luat-web.service"

if id "$NGUOI" >/dev/null 2>&1; then
  echo "Đã có user $NGUOI"
else
  useradd --system --no-create-home --home-dir /nonexistent --shell /usr/sbin/nologin "$NGUOI"
  echo "Đã tạo user $NGUOI"
fi

install -d -m 755 "$HOME_DIR" "$HOME_DIR/releases" "$VAR_DIR" "$VAR_DIR/mo-hinh"
install -d -m 755 -o "$NGUOI" -g "$NGUOI" "$VAR_DIR/index"

if [ -d "$VAR_DIR/repo/.git" ]; then
  echo "Đã có repo dữ liệu ở $VAR_DIR/repo"
elif [ -n "${LUAT_KHONG_CLONE:-}" ]; then
  echo "Bỏ qua clone; cần tự chép repo dữ liệu vào $VAR_DIR/repo trước khi cài bản phát hành." >&2
else
  command -v git >/dev/null || { echo "Thiếu git (apt install git)." >&2; exit 1; }
  [ ! -e "$VAR_DIR/repo" ] || { echo "$VAR_DIR/repo đã có nhưng không phải repo git; xem lại rồi chạy lại." >&2; exit 1; }
  echo "Clone https://github.com/$REPO_SLUG vào $VAR_DIR/repo"
  git clone -q --depth 1 --branch main "https://github.com/$REPO_SLUG" "$VAR_DIR/repo"
  echo "Dữ liệu: $(git -C "$VAR_DIR/repo" log -1 --format='%h %cd' --date=short)"
fi

# Unit lấy cạnh script này; chạy script tải rời (không kèm unit) thì lấy trong repo vừa clone.
UNIT_SRC="$DIR/$UNIT"
[ -f "$UNIT_SRC" ] || UNIT_SRC="$VAR_DIR/repo/deploy/$UNIT"
if [ -d /run/systemd/system ]; then
  [ -f "$UNIT_SRC" ] || { echo "Không thấy $UNIT cạnh script và trong $VAR_DIR/repo/deploy" >&2; exit 1; }
  install -m 644 "$UNIT_SRC" "/etc/systemd/system/$UNIT"
  systemctl daemon-reload
  systemctl enable "$UNIT" >/dev/null 2>&1 || true
  echo "Đã cài /etc/systemd/system/$UNIT (chưa chạy)"
else
  echo "Máy không có systemd; bỏ qua bước cài unit." >&2
fi
echo "Xong. Bước tiếp: drop-in qhome.conf và /etc/qhome/sites.env (qhome-network), rồi deploy/cai-ban-phat-hanh.sh."
