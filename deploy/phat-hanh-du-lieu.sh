#!/usr/bin/env bash
# Bảo đảm bản phát hành <tag> có đủ các file dữ liệu không nằm trong git, để một máy mới cài được
# chỉ bằng deploy/cai-lan-dau.sh và deploy/cai-ban-phat-hanh.sh <tag>:
#   luat-du-lieu-goi.tar.gz   gói Thông tư, Quyết định (goi/)
#   luat-kho-vecto.tar        kho vectơ tìm theo nghĩa tính sẵn (<chỉ mục>/nghia)
# và mô hình đọc kỹ của khối "AI chọn" cho máy AI (deploy/cai-doc-ky.sh), khi goi-nen.txt có ghim:
#   luat-doc-ky.tar           doc-ky/model.onnx, doc-ky/tokenizer.json, libonnxruntime.so
# Workflow release gọi script này sau khi đưa file chạy lên. Cần gh đã đăng nhập (GH_TOKEN).
#
#   deploy/phat-hanh-du-lieu.sh v0.3.0
#
# Hai trường hợp, theo deploy/goi-nen.txt:
#   a. Dòng "ban" của goi-nen.txt đúng bằng <tag>: file của bản này được ghim bằng SHA-256 ghi ở
#      đó. Bản phát hành đã có file đúng mã thì thôi. Chưa có (hoặc đang có file khác mã) thì lấy
#      từ kho R2 (thư mục ở dòng "r2", cần lệnh aws và bốn biến R2_ACCOUNT_ID, R2_ACCESS_KEY_ID,
#      R2_SECRET_ACCESS_KEY, R2_BUCKET), hoặc từ địa chỉ công khai ở dòng "url". Không lấy file
#      của bản phát hành khác thay vào.
#   b. Tag khác: bản phát hành đã có file thì thôi; chưa có thì chép từ bản phát hành "du-lieu"
#      (workflow cap-nhat), rồi các bản phát hành khác, mới trước.
# Không nguồn nào có thì báo và bỏ qua file đó: máy cài sẽ giữ dữ liệu đang có. Riêng khi đã có
# khóa R2 mà vẫn không lấy được file ghim thì thoát 1.
set -euo pipefail
TAG="${1:?Cách dùng: $0 <tag>}"
ROOT="${LUAT_REPO:-$(cd "$(dirname "$0")/.." && pwd)}"
REPO="${GH_REPO:-${GITHUB_REPOSITORY:?Cần GH_REPO hoặc GITHUB_REPOSITORY}}"
export GH_REPO="$REPO"
KE="$ROOT/deploy/goi-nen.txt"
TMP="$(mktemp -d)"
trap 'rm -rf -- "$TMP"' EXIT

ke() { # <khóa>: giá trị của dòng "<khóa> <giá trị>" trong goi-nen.txt, rỗng nếu không có
  [ -f "$KE" ] || return 0
  awk -v k="$1" '$1==k{print $2; exit}' "$KE"
}

co_tren() { # <tag> <tên file>: bản phát hành <tag> có file này không
  gh release view "$1" --json assets --jq '.assets[].name' 2>/dev/null | grep -qxF "$2"
}

ma_tren() { # <tag> <tên file>: SHA-256 ghi trong <tên file>.sha256 của bản phát hành, rỗng nếu không có
  co_tren "$1" "$2" && co_tren "$1" "$2.sha256" || return 0
  rm -rf "$TMP/ma"
  mkdir -p "$TMP/ma"
  gh release download "$1" -p "$2.sha256" -D "$TMP/ma" 2>/dev/null || return 0
  cut -d' ' -f1 "$TMP/ma/$2.sha256"
}

dung_ma() { # <tên file> <mã>: $TMP/<tên file> có đúng SHA-256 không
  echo "$2  $TMP/$1" | sha256sum -c --status
}

co_khoa_r2() {
  [ -n "${R2_ACCOUNT_ID:-}" ] && [ -n "${R2_ACCESS_KEY_ID:-}" ] && [ -n "${R2_SECRET_ACCESS_KEY:-}" ] && [ -n "${R2_BUCKET:-}" ]
}

tu_r2() { # <tên file> <mã>: tải từ kho R2 vào $TMP/<tên file>; 0 nếu được và đúng mã
  local ten="$1" ma="$2" thu_muc
  thu_muc="$(ke r2)"
  [ -n "$thu_muc" ] || return 1
  co_khoa_r2 || { echo "Chưa có khóa R2 trong môi trường; không lấy $ten từ R2." >&2; return 1; }
  command -v aws >/dev/null || { echo "Thiếu lệnh aws; không lấy $ten từ R2." >&2; return 1; }
  if ! AWS_ACCESS_KEY_ID="$R2_ACCESS_KEY_ID" AWS_SECRET_ACCESS_KEY="$R2_SECRET_ACCESS_KEY" \
    AWS_DEFAULT_REGION=auto AWS_EC2_METADATA_DISABLED=true AWS_PAGER="" \
    AWS_REQUEST_CHECKSUM_CALCULATION=when_required AWS_RESPONSE_CHECKSUM_VALIDATION=when_required \
    aws --endpoint-url "https://$R2_ACCOUNT_ID.r2.cloudflarestorage.com" s3 cp --only-show-errors \
    "s3://$R2_BUCKET/${thu_muc%/}/$ten" "$TMP/$ten" </dev/null; then
    echo "Không tải được ${thu_muc%/}/$ten từ R2." >&2
    rm -f "$TMP/$ten"
    return 1
  fi
  dung_ma "$ten" "$ma" || { echo "File ${thu_muc%/}/$ten trên R2 sai SHA-256." >&2; rm -f "$TMP/$ten"; return 1; }
  echo "Lấy $ten từ R2 (${thu_muc%/}/)"
}

tu_url() { # <tên file> <mã>: tải từ địa chỉ công khai trong goi-nen.txt; 0 nếu được và đúng mã
  local ten="$1" ma="$2" url
  url="$(ke url)"
  [ -n "$url" ] || return 1
  url="${url%/}/$ten"
  if ! curl -fsSL --retry 3 -o "$TMP/$ten" "$url"; then
    echo "Không tải được $url" >&2
    rm -f "$TMP/$ten"
    return 1
  fi
  dung_ma "$ten" "$ma" || { echo "File $url sai SHA-256." >&2; rm -f "$TMP/$ten"; return 1; }
  echo "Lấy $ten từ $url"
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

dua_len() { # <tên file>: đưa $TMP/<tên file> kèm file .sha256 lên bản phát hành
  local ten="$1"
  (cd "$TMP" && sha256sum "$ten" > "$ten.sha256")
  gh release upload "$TAG" "$TMP/$ten" "$TMP/$ten.sha256" --clobber
  echo "Đã đưa $ten lên bản $TAG"
  rm -f "$TMP/$ten" "$TMP/$ten.sha256"
}

GHIM=""
THIEU=""
[ "$(ke ban)" = "$TAG" ] && GHIM=1

TEN=(luat-du-lieu-goi.tar.gz luat-kho-vecto.tar)
[ -z "$(ke luat-doc-ky.tar)" ] || TEN+=(luat-doc-ky.tar)
for ten in "${TEN[@]}"; do
  ma=""
  [ -z "$GHIM" ] || ma="$(ke "$ten")"
  if [ -n "$ma" ]; then
    if [ "$(ma_tren "$TAG" "$ten")" = "$ma" ]; then
      echo "Bản $TAG đã có $ten (đúng mã ghim)"
    elif tu_r2 "$ten" "$ma" || tu_url "$ten" "$ma"; then
      dua_len "$ten"
    else
      echo "Chưa lấy được $ten đúng mã ghim cho bản $TAG; bản phát hành chưa kèm file này." >&2
      THIEU=1
    fi
  elif co_tren "$TAG" "$ten" && co_tren "$TAG" "$ten.sha256"; then
    echo "Bản $TAG đã có $ten"
  elif tu_ban_khac "$ten"; then
    dua_len "$ten"
  else
    echo "Không có nguồn cho $ten; bản $TAG không kèm file này." >&2
  fi
done

# Máy nhà kéo gói mỗi ngày từ bản phát hành "du-lieu" (deploy/luat-keo-du-lieu.sh). Gói ghim của bản
# này mới hơn thì chép sang đó, nếu không lượt kéo đầu tiên sau khi cài sẽ đưa máy về gói cũ. Bản
# "du-lieu" đã được cập nhật sau khi <tag> phát hành (chạy lại job của một bản cũ) thì để nguyên.
dong_bo_du_lieu() {
  local ten=luat-du-lieu-goi.tar.gz ma phat_hanh cap_nhat
  ma="$(ke "$ten")"
  [ -n "$ma" ] && [ "$(ma_tren "$TAG" "$ten")" = "$ma" ] || return 0
  [ "$(ma_tren du-lieu "$ten")" != "$ma" ] || return 0
  cap_nhat="$(gh release view du-lieu --json assets --jq ".assets[] | select(.name == \"$ten\") | .updatedAt" 2>/dev/null)" || return 0
  phat_hanh="$(gh release view "$TAG" --json publishedAt --jq .publishedAt)"
  if [[ -n "$cap_nhat" && ! "$cap_nhat" < "$phat_hanh" ]]; then
    echo "Bản du-lieu có gói mới hơn bản $TAG, để nguyên."
    return 0
  fi
  gh release download "$TAG" -p "$ten" -D "$TMP" --clobber
  dung_ma "$ten" "$ma" || { echo "File $ten ở bản $TAG sai SHA-256." >&2; return 1; }
  (cd "$TMP" && sha256sum "$ten" > "$ten.sha256")
  gh release upload du-lieu "$TMP/$ten" "$TMP/$ten.sha256" --clobber
  echo "Đã chép $ten của bản $TAG sang bản du-lieu"
  rm -f "$TMP/$ten" "$TMP/$ten.sha256"
}
[ -z "$GHIM" ] || dong_bo_du_lieu

# Có khóa R2 mà vẫn thiếu file ghim: coi là lỗi, để job lấy từ R2 đỏ thay vì im lặng.
if [ -n "$THIEU" ] && co_khoa_r2; then exit 1; fi
