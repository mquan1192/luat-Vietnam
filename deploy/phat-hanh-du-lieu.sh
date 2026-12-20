#!/usr/bin/env bash
# Bảo đảm bản phát hành <tag> có đủ hai file dữ liệu không nằm trong git, để một máy mới cài được
# chỉ bằng deploy/cai-lan-dau.sh và deploy/cai-ban-phat-hanh.sh <tag>:
#   luat-du-lieu-goi.tar.gz   gói Thông tư, Quyết định (goi/)
#   luat-kho-vecto.tar        kho vectơ tìm theo nghĩa tính sẵn (<chỉ mục>/nghia)
# Workflow release gọi script này sau khi đưa file chạy lên. Cần gh đã đăng nhập (GH_TOKEN).
#
#   deploy/phat-hanh-du-lieu.sh v0.3.0
#
# Với mỗi file: bản phát hành đã có thì thôi. Chưa có thì lấy theo thứ tự:
#   1. Địa chỉ công khai ở dòng "url" của deploy/goi-nen.txt (kho R2): tải <url>/<tên file> rồi
#      so SHA-256 ghi trong goi-nen.txt. Đây là đường đưa file lớn lên từ nơi không tải thẳng
#      lên Releases được.
#   2. Nhánh dữ liệu ở dòng "nhanh" của goi-nen.txt (nếu có và nhánh còn): file cắt thành các
#      phần <tên>.phan-NN dưới 50 MB, ghép lại rồi so SHA-256.
#   3. Bản phát hành "du-lieu" (workflow cap-nhat), rồi các bản phát hành khác, mới trước.
# Không nguồn nào có thì báo và bỏ qua file đó (không coi là lỗi): máy cài sẽ giữ dữ liệu đang có.
set -euo pipefail
TAG="${1:?Cách dùng: $0 <tag>}"
ROOT="${LUAT_REPO:-$(cd "$(dirname "$0")/.." && pwd)}"
REPO="${GH_REPO:-${GITHUB_REPOSITORY:?Cần GH_REPO hoặc GITHUB_REPOSITORY}}"
export GH_REPO="$REPO"
KE="$ROOT/deploy/goi-nen.txt"
TMP="$(mktemp -d)"
trap 'rm -rf -- "$TMP"' EXIT

co_tren() { # <tag> <tên file>: bản phát hành <tag> có file này không
  gh release view "$1" --json assets --jq '.assets[].name' 2>/dev/null | grep -qxF "$2"
}

tu_url() { # <tên file>: tải từ địa chỉ công khai trong goi-nen.txt vào $TMP/<tên file>; 0 nếu được
  local ten="$1" url sha
  [ -f "$KE" ] || return 1
  url="$(awk '$1=="url"{print $2; exit}' "$KE")"
  sha="$(awk -v t="$ten" '$1==t{print $2; exit}' "$KE")"
  [ -n "$url" ] && [ -n "$sha" ] || return 1
  url="${url%/}/$ten"
  if ! curl -fsSL --retry 3 -o "$TMP/$ten" "$url"; then
    echo "Không tải được $url" >&2
    rm -f "$TMP/$ten"
    return 1
  fi
  if ! echo "$sha  $TMP/$ten" | sha256sum -c --status; then
    echo "File $url sai SHA-256." >&2
    rm -f "$TMP/$ten"
    return 1
  fi
  echo "Lấy $ten từ $url"
}

tu_nhanh() { # <tên file>: ghép từ nhánh dữ liệu vào $TMP/<tên file>; 0 nếu được
  local ten="$1" nhanh sha
  [ -f "$KE" ] || return 1
  nhanh="$(awk '$1=="nhanh"{print $2; exit}' "$KE")"
  sha="$(awk -v t="$ten" '$1==t{print $2; exit}' "$KE")"
  [ -n "$nhanh" ] && [ -n "$sha" ] || return 1
  if [ ! -d "$TMP/nhanh" ]; then
    # GIT_XAC_THUC: header xác thực cho repo riêng tư (workflow truyền vào); repo công khai không cần.
    if ! git -C "$ROOT" ${GIT_XAC_THUC:+-c "http.extraheader=$GIT_XAC_THUC"} fetch -q --depth=1 origin "$nhanh" 2>/dev/null; then
      echo "Không lấy được nhánh dữ liệu $nhanh (có thể đã xóa)." >&2
      return 1
    fi
    mkdir -p "$TMP/nhanh"
    git -C "$ROOT" archive FETCH_HEAD | tar -x -C "$TMP/nhanh"
  fi
  ls "$TMP/nhanh/$ten".phan-* >/dev/null 2>&1 || return 1
  cat "$TMP/nhanh/$ten".phan-* > "$TMP/$ten"
  if ! echo "$sha  $TMP/$ten" | sha256sum -c --status; then
    echo "File $ten ghép từ nhánh $nhanh sai SHA-256." >&2
    rm -f "$TMP/$ten"
    return 1
  fi
  echo "Lấy $ten từ nhánh $nhanh"
}

tu_ban_khac() { # <tên file>: tải từ bản phát hành khác vào $TMP/<tên file>; 0 nếu được
  local ten="$1" t
  for t in du-lieu $(gh release list --limit 30 --json tagName --jq '.[].tagName' 2>/dev/null); do
    [ "$t" != "$TAG" ] || continue
    co_tren "$t" "$ten" || continue
    co_tren "$t" "$ten.sha256" || continue
    rm -rf "$TMP/tai"
    mkdir -p "$TMP/tai"
    gh release download "$t" -p "$ten" -p "$ten.sha256" -D "$TMP/tai"
    (cd "$TMP/tai" && sha256sum -c --status "$ten.sha256") || { echo "File $ten ở bản $t sai SHA-256, bỏ qua." >&2; continue; }
    mv "$TMP/tai/$ten" "$TMP/$ten"
    echo "Lấy $ten từ bản phát hành $t"
    return 0
  done
  return 1
}

for ten in luat-du-lieu-goi.tar.gz luat-kho-vecto.tar; do
  if co_tren "$TAG" "$ten" && co_tren "$TAG" "$ten.sha256"; then
    echo "Bản $TAG đã có $ten"
    continue
  fi
  if tu_url "$ten" || tu_nhanh "$ten" || tu_ban_khac "$ten"; then
    (cd "$TMP" && sha256sum "$ten" > "$ten.sha256")
    gh release upload "$TAG" "$TMP/$ten" "$TMP/$ten.sha256" --clobber
    echo "Đã đưa $ten lên bản $TAG"
    rm -f "$TMP/$ten" "$TMP/$ten.sha256"
  else
    echo "Không có nguồn cho $ten; bản $TAG không kèm file này." >&2
  fi
done
