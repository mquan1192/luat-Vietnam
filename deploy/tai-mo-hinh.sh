#!/usr/bin/env bash
# Tải mô hình cho tìm theo nghĩa về máy nhà. Chạy một lần; chạy lại chỉ tải file còn thiếu hoặc
# sai mã SHA-256.
#
#   sudo deploy/tai-mo-hinh.sh
#
# Tải ba file sau vào $LUAT_MO_HINH (mặc định $LUAT_VAR/mo-hinh, tức /var/lib/qlaw/mo-hinh):
#   model_quantized.onnx  mô hình multilingual-e5-small, bản ONNX lượng tử hóa 8 bit (118 MB)
#   tokenizer.json        bộ tách từ của mô hình (17 MB)
#   libonnxruntime.so     ONNX Runtime 1.29.0 cho Linux x86_64 (28 MB), lấy từ gói wheel trên PyPI
# và hai file của mô hình xếp lại (khối "AI chọn") vào thư mục con xep-lai/:
#   model.onnx            mô hình mmarco-mMiniLMv2-L12-H384-v1, bản ONNX 8 bit (119 MB)
#   tokenizer.json        bộ tách từ của mô hình đó
# Thiếu hai file này thì trang chạy như cũ, không có khối "AI chọn".
# Mô hình gốc intfloat/multilingual-e5-small phát hành theo giấy phép MIT; bản ONNX do Xenova
# chuyển đổi. Mô hình xếp lại của cross-encoder theo giấy phép Apache-2.0. ONNX Runtime theo giấy phép MIT. Địa chỉ ghim theo phiên bản và mã SHA-256 bên dưới:
# đổi phiên bản thì đổi cả hai, rồi chạy lại `luat nhung` (kho vectơ phải tính bằng đúng mô hình
# mà luat-web dùng).
#
# Sau khi tải: `luat nhung` dựng kho vectơ (deploy/luat-keo-du-lieu.sh tự chạy bước này khi thấy
# thư mục mô hình), rồi khởi động lại luat-web.
set -euo pipefail
VAR_DIR="${LUAT_VAR:-/var/lib/qlaw}"
DICH="${LUAT_MO_HINH:-$VAR_DIR/mo-hinh}"
HF="https://huggingface.co/Xenova/multilingual-e5-small/resolve/761b726dd34fb83930e26aab4e9ac3899aa1fa78"
XL="https://huggingface.co/cross-encoder/mmarco-mMiniLMv2-L12-H384-v1/resolve/1427fd652930e4ba29e8149678df786c240d8825"
WHL="https://files.pythonhosted.org/packages/83/2c/d8eb945d2a372149df9705a8d5c8d7c6c46c987c5446dbcea9e1ea7f6556/onnxruntime-1.29.0-cp313-cp313-manylinux_2_28_x86_64.whl"
WHL_SHA="e2128f31f449e922c62dbe5d8b6b7b079f0bcaf2d56a102fa203cb6e5bb5ab19"
SO_TRONG_WHL="onnxruntime/capi/libonnxruntime.so.1.29.0"

[ "$(uname -s)-$(uname -m)" = "Linux-x86_64" ] || {
  echo "Script này chỉ có sẵn ONNX Runtime cho Linux x86_64 (máy này: $(uname -s) $(uname -m))." >&2
  exit 1
}
for c in curl sha256sum; do
  command -v "$c" >/dev/null || { echo "Thiếu lệnh $c" >&2; exit 1; }
done

mkdir -p "$DICH/xep-lai"
TMP="$(mktemp -d)"
trap 'rm -rf -- "$TMP"' EXIT
mkdir "$TMP/xep-lai"

dung_sha() { # dung_sha <file> <sha256>
  [ -f "$1" ] && [ "$(sha256sum "$1" | cut -d' ' -f1)" = "$2" ]
}

tai() { # tai <tên file đích> <url> <sha256>
  local ten="$1" url="$2" sha="$3"
  if dung_sha "$DICH/$ten" "$sha"; then
    echo "Đã có $ten"
    return
  fi
  echo "Tải $ten"
  curl -fL --retry 3 --progress-bar -o "$TMP/$ten" "$url"
  dung_sha "$TMP/$ten" "$sha" || { echo "Sai mã SHA-256: $ten" >&2; exit 1; }
  mv -f "$TMP/$ten" "$DICH/$ten"
}

tai model_quantized.onnx "$HF/onnx/model_quantized.onnx" \
  f80102d3f2a1229f387d3c81909990d8945513e347b0eab049f7de3c6f98c193
tai tokenizer.json "$HF/tokenizer.json" \
  0b44a9d7b51c3c62626640cda0e2c2f70fdacdc25bbbd68038369d14ebdf4c39

tai xep-lai/model.onnx "$XL/onnx/model_quint8_avx2.onnx" \
  6c2513767fb63d008a4377bef7a7a3555433d9436342bb53e35a3a72ffc52d4b
tai xep-lai/tokenizer.json "$XL/tokenizer.json" \
  62c24cdc13d4c9952d63718d6c9fa4c287974249e16b7ade6d5a85e7bbb75626

SO_SHA="8902e52a04bf6bf26f1613746811d6194f9c97ce7a6a7a28452b48522d3bd8d0"
if dung_sha "$DICH/libonnxruntime.so" "$SO_SHA"; then
  echo "Đã có libonnxruntime.so"
else
  echo "Tải ONNX Runtime 1.29.0 (gói wheel trên PyPI)"
  curl -fL --retry 3 --progress-bar -o "$TMP/ort.whl" "$WHL"
  dung_sha "$TMP/ort.whl" "$WHL_SHA" || { echo "Sai mã SHA-256: gói wheel onnxruntime" >&2; exit 1; }
  # Wheel là file zip: lấy riêng thư viện, bằng unzip hoặc python3 (cái nào máy có).
  if command -v unzip >/dev/null; then
    unzip -p "$TMP/ort.whl" "$SO_TRONG_WHL" > "$TMP/libonnxruntime.so"
  elif command -v python3 >/dev/null; then
    python3 -I - "$TMP/ort.whl" "$SO_TRONG_WHL" "$TMP/libonnxruntime.so" <<'PY'
import sys, zipfile
with zipfile.ZipFile(sys.argv[1]) as z, open(sys.argv[3], "wb") as out:
    out.write(z.read(sys.argv[2]))
PY
  else
    echo "Cần unzip hoặc python3 để giải nén gói wheel (apt install unzip)." >&2
    exit 1
  fi
  dung_sha "$TMP/libonnxruntime.so" "$SO_SHA" || { echo "Sai mã SHA-256: libonnxruntime.so" >&2; exit 1; }
  mv -f "$TMP/libonnxruntime.so" "$DICH/libonnxruntime.so"
fi

chmod 644 "$DICH/model_quantized.onnx" "$DICH/tokenizer.json" "$DICH/xep-lai/model.onnx" "$DICH/xep-lai/tokenizer.json"
chmod 755 "$DICH/xep-lai"
chmod 755 "$DICH/libonnxruntime.so"
# Thư mục thuộc cùng chủ với thư mục chứa nó; quyền 644/755 ở trên để dịch vụ (người dùng luat)
# đọc được mà không ghi được.
if [ "$(id -u)" = 0 ]; then
  chown -R --reference="$(dirname "$DICH")" "$DICH" 2>/dev/null || true
fi
chmod 755 "$DICH"
echo "Xong: $DICH ($(du -sh "$DICH" | cut -f1)). Bước tiếp: chạy deploy/luat-keo-du-lieu.sh (tính kho vectơ bằng luat-web --nhung) rồi khởi động lại luat-web."
