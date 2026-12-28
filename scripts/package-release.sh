#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OS_NAME="$(uname -s)"
ARCH="$(uname -m)"

case "$OS_NAME $ARCH" in
  "Linux x86_64")
    TARGET="linux-x86_64"
    IS_LINUX=1
    ;;
  "Linux aarch64")
    TARGET="linux-aarch64"
    IS_LINUX=1
    ;;
  "Darwin arm64")
    TARGET="macos-arm64"
    IS_LINUX=0
    ;;
  *)
    echo "error: unsupported host '$OS_NAME $ARCH' (expected Linux x86_64/aarch64 or Darwin arm64)" >&2
    exit 1
    ;;
esac

TAG=""
OUT_DIR="$ROOT_DIR/.tmp/release"
SKIP_BUILD=0
SKIP_APPIMAGE=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --tag)
      TAG="$2"
      shift 2
      ;;
    --out-dir)
      OUT_DIR="$2"
      shift 2
      ;;
    --skip-build)
      SKIP_BUILD=1
      shift
      ;;
    --skip-appimage)
      SKIP_APPIMAGE=1
      shift
      ;;
    -h|--help)
      cat <<'EOF'
Usage: scripts/package-release.sh --tag vX.Y.Z [--out-dir DIR] [--skip-build] [--skip-appimage]

Builds and packages verified Linux (x86_64/aarch64) or macOS (arm64) release artifacts:
  - vixen-<tag>-<target>.tar.gz       (3-binary tarball + icons + LICENSE)
  - Vixen-<tag>-<target>.AppImage     (Linux only, unless --skip-appimage)
  - SHA256SUMS-<target>.txt           (per-target checksum manifest)

Enforces minimal dynamic link invariants (Linux: libc/libm only; macOS: Apple
system libraries/frameworks only) and runs CLI, conformance, multi-process
isolation, and headless screenshot smoke checks before packaging.
EOF
      exit 0
      ;;
    *)
      echo "error: unknown option '$1'" >&2
      exit 1
      ;;
  esac
done

if [[ -z "$TAG" ]]; then
  TAG="$(git -C "$ROOT_DIR" describe --tags --exact-match 2>/dev/null || echo "v0.0.0-dev")"
fi
if ! [[ "$TAG" =~ ^[0-9A-Za-z][0-9A-Za-z.+_-]{0,127}$ ]]; then
  echo "error: invalid release tag '$TAG'" >&2
  exit 1
fi

if [[ "$SKIP_BUILD" -eq 0 ]]; then
  echo "==> Building Vixen release binaries ($TARGET)..."
  RELEASE_BUILD_FLAGS=(--release --lto thin)
  if command -v ld.lld >/dev/null 2>&1; then
    export BLOOD_DIRECT_LD="${BLOOD_DIRECT_LD:-1}"
  else
    echo "==> ld.lld not found on PATH; falling back to --release --lto off" >&2
    RELEASE_BUILD_FLAGS=(--release --lto off)
    export BLOOD_DIRECT_LD="${BLOOD_DIRECT_LD:-0}"
  fi
  (
    cd "$ROOT_DIR"
    mkdir -p .tmp
    blood build "${RELEASE_BUILD_FLAGS[@]}" vixen_net.main -o .tmp/vixen-net
    blood build "${RELEASE_BUILD_FLAGS[@]}" vixen_tab.main -o .tmp/vixen-tab
    blood build "${RELEASE_BUILD_FLAGS[@]}" vixen.main -o .tmp/vixen
  )
fi

for bin in vixen vixen-net vixen-tab; do
  if [[ ! -x "$ROOT_DIR/.tmp/$bin" ]]; then
    echo "error: missing built executable $ROOT_DIR/.tmp/$bin" >&2
    exit 1
  fi
done

if [[ "$IS_LINUX" -eq 1 ]]; then
  check_ldd_allowed() {
    local bin_path="$1"
    local allowed_re="$2"
    local ldd_out
    ldd_out="$(ldd "$bin_path")"
    while IFS= read -r line; do
      [[ -z "$line" ]] && continue
      local lib
      lib="$(printf '%s\n' "$line" | awk '{print $1}')"
      if ! grep -Eq "$allowed_re" <<<"$lib"; then
        echo "error: unexpected dynamic dependency '$lib' in $bin_path" >&2
        echo "$ldd_out" >&2
        exit 1
      fi
    done <<<"$ldd_out"
  }

  echo "==> Verifying minimal Linux dynamic link dependencies..."
  check_ldd_allowed "$ROOT_DIR/.tmp/vixen" '^(linux-vdso\.so\.1|libc\.so\.6|libm\.so\.6|/lib[^[:space:]]*/ld-linux.*)$'
  check_ldd_allowed "$ROOT_DIR/.tmp/vixen-tab" '^(linux-vdso\.so\.1|libc\.so\.6|libm\.so\.6|/lib[^[:space:]]*/ld-linux.*)$'
  check_ldd_allowed "$ROOT_DIR/.tmp/vixen-net" '^(linux-vdso\.so\.1|libc\.so\.6|libm\.so\.6|/lib[^[:space:]]*/ld-linux.*)$'
else
  check_otool_allowed() {
    local bin_path="$1"
    local otool_out
    otool_out="$(otool -L "$bin_path" | tail -n +2)"
    while IFS= read -r line; do
      [[ -z "$line" ]] && continue
      local lib
      lib="$(printf '%s\n' "$line" | awk '{print $1}')"
      if ! grep -Eq '^(/usr/lib/|/System/Library/Frameworks/)' <<<"$lib"; then
        echo "error: unexpected non-system macOS dylib '$lib' in $bin_path" >&2
        echo "$otool_out" >&2
        exit 1
      fi
    done <<<"$otool_out"
  }

  echo "==> Verifying Apple-system-only macOS link dependencies and ad-hoc signing..."
  for bin in vixen vixen-net vixen-tab; do
    check_otool_allowed "$ROOT_DIR/.tmp/$bin"
    if command -v codesign >/dev/null 2>&1; then
      codesign --force --sign - "$ROOT_DIR/.tmp/$bin"
    fi
  done
fi

echo "==> Running release binary smoke checks..."
"$ROOT_DIR/.tmp/vixen" --version
"$ROOT_DIR/.tmp/vixen" --conformance json | jq -e '.pass_percent == 100 and .total_passed == .total_tests' >/dev/null
"$ROOT_DIR/.tmp/vixen" --processes json | jq -e '([.records[] | select(.role == "vixen-tab") | .pid] | unique | length) >= 2 and ([.records[] | select(.role == "vixen-net")] | length) == 1' >/dev/null
"$ROOT_DIR/.tmp/vixen" --isolated text "$ROOT_DIR/corpus/script.html" | grep -F 'sum(1..10) = 55' >/dev/null
"$ROOT_DIR/.tmp/vixen" --isolated paint vixen://canvas-demo | grep -F '"canvas_draw"' >/dev/null

SHOT_TMP="$(mktemp "${TMPDIR:-/tmp}/vixen-shot.XXXXXX")"
SHOT_PNG="${SHOT_TMP}.png"
rm -f "$SHOT_TMP"
trap 'rm -f "$SHOT_PNG"' EXIT
"$ROOT_DIR/.tmp/vixen" --screenshot "$SHOT_PNG" vixen://welcome >/dev/null
[[ -s "$SHOT_PNG" ]] || { echo "error: headless screenshot produced empty file" >&2; exit 1; }
rm -f "$SHOT_PNG"

STAGE="$ROOT_DIR/.tmp/release-stage"
rm -rf "$STAGE"
mkdir -p "$STAGE" "$OUT_DIR"

install -m 0755 "$ROOT_DIR/.tmp/vixen" "$STAGE/vixen"
install -m 0755 "$ROOT_DIR/.tmp/vixen-net" "$STAGE/vixen-net"
install -m 0755 "$ROOT_DIR/.tmp/vixen-tab" "$STAGE/vixen-tab"
install -m 0644 "$ROOT_DIR/assets/vixen.svg" "$STAGE/vixen.svg"
install -m 0644 "$ROOT_DIR/LICENSE" "$STAGE/LICENSE"

ARCHIVE_MEMBERS=(LICENSE vixen vixen-net vixen-tab vixen.svg)
if command -v rsvg-convert >/dev/null 2>&1; then
  rsvg-convert -w 256 -h 256 "$ROOT_DIR/assets/vixen.svg" -o "$STAGE/vixen.png"
  chmod 0644 "$STAGE/vixen.png"
  ARCHIVE_MEMBERS+=(vixen.png)
elif command -v magick >/dev/null 2>&1; then
  magick -background none "$ROOT_DIR/assets/vixen.svg" -resize 256x256 "$STAGE/vixen.png"
  chmod 0644 "$STAGE/vixen.png"
  ARCHIVE_MEMBERS+=(vixen.png)
elif [[ "$IS_LINUX" -eq 1 ]]; then
  echo "error: need 'rsvg-convert' or 'magick' to render vixen.png on Linux" >&2
  exit 1
fi

TARBALL="$OUT_DIR/vixen-${TAG}-${TARGET}.tar.gz"
rm -f "$TARBALL"
echo "==> Packing release archive: $TARBALL"
if grep -qi 'gnu tar' < <(tar --version 2>/dev/null || true); then
  tar --owner=0 --group=0 --numeric-owner -czf "$TARBALL" -C "$STAGE" "${ARCHIVE_MEMBERS[@]}"
else
  COPYFILE_DISABLE=1 tar -czf "$TARBALL" -C "$STAGE" "${ARCHIVE_MEMBERS[@]}"
fi

sum_files=("vixen-${TAG}-${TARGET}.tar.gz")
if [[ "$IS_LINUX" -eq 1 && "$SKIP_APPIMAGE" -eq 0 ]]; then
  APPIMAGE="$OUT_DIR/Vixen-${TAG}-${TARGET}.AppImage"
  bash "$ROOT_DIR/scripts/build-appimage.sh" --skip-build -o "$APPIMAGE"
  sum_files+=("Vixen-${TAG}-${TARGET}.AppImage")
fi

(
  cd "$OUT_DIR"
  if command -v sha256sum >/dev/null 2>&1; then
    LC_ALL=C sha256sum "${sum_files[@]}" >"SHA256SUMS-${TARGET}.txt"
  else
    LC_ALL=C shasum -a 256 "${sum_files[@]}" >"SHA256SUMS-${TARGET}.txt"
  fi
)

echo "==> Packaged release artifacts in $OUT_DIR:"
ls -lh "$OUT_DIR"
