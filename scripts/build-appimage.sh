#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ARCH="$(uname -m)"
if [[ "$ARCH" != "x86_64" && "$ARCH" != "aarch64" ]]; then
  echo "error: unsupported architecture '$ARCH' (expected x86_64 or aarch64)" >&2
  exit 1
fi

INSTALL=0
SKIP_BUILD=0
OUT_PATH="$ROOT_DIR/.tmp/Vixen-${ARCH}.AppImage"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --install)
      INSTALL=1
      shift
      ;;
    --skip-build)
      SKIP_BUILD=1
      shift
      ;;
    -o|--output)
      OUT_PATH="$2"
      shift 2
      ;;
    -h|--help)
      cat <<'EOF'
Usage: scripts/build-appimage.sh [--install] [--skip-build] [-o PATH]

Builds a self-contained Linux AppImage bundling all three native Blood binaries
(vixen with pure-Blood OpenType font engine + pure-Blood 2D compositor +
zero-header Wayland wl_shm/xkbcommon host, vixen-net, and caps:[.Stdio]
vixen-tab) using the official FUSE3-native AppImage type2-runtime and SquashFS.

Zero external shared libraries are bundled or required at link time (links
solely against libc and libm; loads libwayland-client.so.0 and
libxkbcommon.so.0 dynamically via dlopen when opening a desktop window).

Options:
  --install      Also install to ~/Applications/Vixen.AppImage, symlink
                 ~/.local/bin/vixen, and install desktop entry + icons.
  --skip-build   Reuse existing .tmp/{vixen,vixen-net,vixen-tab} binaries.
  -o, --output   Output AppImage path (default: .tmp/Vixen-<arch>.AppImage).
EOF
      exit 0
      ;;
    *)
      echo "error: unknown option '$1'" >&2
      exit 1
      ;;
  esac
done

for tool in mksquashfs curl desktop-file-validate; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "error: required tool '$tool' not found on PATH" >&2
    exit 1
  fi
done

mkdir -p "$ROOT_DIR/.tmp/appimage"

if [[ "$SKIP_BUILD" -eq 0 ]]; then
  echo "==> Building vixen (pure-Blood fonts + Wayland wl_shm), vixen-net, and vixen-tab..."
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
    blood build "${RELEASE_BUILD_FLAGS[@]}" vixen_net.main -o .tmp/vixen-net
    blood build "${RELEASE_BUILD_FLAGS[@]}" vixen_tab.main -o .tmp/vixen-tab
    blood build "${RELEASE_BUILD_FLAGS[@]}" vixen.main -o .tmp/vixen
  )
fi

for bin in vixen vixen-net vixen-tab; do
  if [[ ! -x "$ROOT_DIR/.tmp/$bin" ]]; then
    echo "error: missing executable $ROOT_DIR/.tmp/$bin (run without --skip-build)" >&2
    exit 1
  fi
done

RUNTIME="$ROOT_DIR/.tmp/appimage/runtime-${ARCH}"
if [[ ! -s "$RUNTIME" ]]; then
  RUNTIME_URL="https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-${ARCH}"
  echo "==> Fetching official AppImage type2-runtime (${ARCH})..."
  curl -fsSL "$RUNTIME_URL" -o "${RUNTIME}.part"
  chmod +x "${RUNTIME}.part"
  mv "${RUNTIME}.part" "$RUNTIME"
fi

APPDIR="$ROOT_DIR/.tmp/appimage/Vixen.AppDir"
rm -rf "$APPDIR"
mkdir -p \
  "$APPDIR/usr/bin" \
  "$APPDIR/usr/share/applications" \
  "$APPDIR/usr/share/icons/hicolor/256x256/apps" \
  "$APPDIR/usr/share/icons/hicolor/scalable/apps"

cp -p "$ROOT_DIR/.tmp/vixen" "$APPDIR/usr/bin/vixen"
cp -p "$ROOT_DIR/.tmp/vixen-net" "$APPDIR/usr/bin/vixen-net"
cp -p "$ROOT_DIR/.tmp/vixen-tab" "$APPDIR/usr/bin/vixen-tab"

cat >"$APPDIR/AppRun" <<'EOF'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/vixen" "$@"
EOF
chmod 0755 "$APPDIR/AppRun"

cat >"$APPDIR/vixen.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Vixen
GenericName=Web Browser
Comment=Minimal, zero-unsafe, multi-process web browser written 100% in Blood
Exec=vixen %U
Icon=vixen
Terminal=false
Categories=Network;WebBrowser;
MimeType=text/html;x-scheme-handler/http;x-scheme-handler/https;
StartupNotify=true
StartupWMClass=vixen
X-Vixen-Managed=true
EOF
desktop-file-validate "$APPDIR/vixen.desktop"
cp "$APPDIR/vixen.desktop" "$APPDIR/usr/share/applications/vixen.desktop"

ICON_SVG="$ROOT_DIR/assets/vixen.svg"
ICON_PNG="$ROOT_DIR/.tmp/appimage/vixen.png"
if command -v magick >/dev/null 2>&1; then
  magick -background none "$ICON_SVG" -resize 256x256 "$ICON_PNG"
elif command -v rsvg-convert >/dev/null 2>&1; then
  rsvg-convert -w 256 -h 256 "$ICON_SVG" -o "$ICON_PNG"
else
  echo "error: need 'magick' or 'rsvg-convert' to render vixen.png" >&2
  exit 1
fi

cp "$ICON_PNG" "$APPDIR/vixen.png"
cp "$ICON_SVG" "$APPDIR/vixen.svg"
ln -sf vixen.png "$APPDIR/.DirIcon"
cp "$ICON_PNG" "$APPDIR/usr/share/icons/hicolor/256x256/apps/vixen.png"
cp "$ICON_SVG" "$APPDIR/usr/share/icons/hicolor/scalable/apps/vixen.svg"

SQUASHFS="$ROOT_DIR/.tmp/appimage/Vixen.squashfs"
rm -f "$SQUASHFS"
echo "==> Packing SquashFS payload (zstd)..."
mksquashfs "$APPDIR" "$SQUASHFS" -root-owned -noappend -comp zstd -Xcompression-level 19 -quiet

mkdir -p "$(dirname "$OUT_PATH")"
cat "$RUNTIME" "$SQUASHFS" >"${OUT_PATH}.tmp"
chmod 0755 "${OUT_PATH}.tmp"
mv "${OUT_PATH}.tmp" "$OUT_PATH"
echo "==> Built AppImage: $OUT_PATH ($(du -h "$OUT_PATH" | cut -f1))"

if [[ "$INSTALL" -eq 1 ]]; then
  APP_DEST="$HOME/Applications/Vixen.AppImage"
  BIN_LINK="$HOME/.local/bin/vixen"
  DESKTOP_DEST="$HOME/.local/share/applications/vixen.desktop"
  ICON_PNG_DEST="$HOME/.local/share/icons/hicolor/256x256/apps/vixen.png"
  ICON_SVG_DEST="$HOME/.local/share/icons/hicolor/scalable/apps/vixen.svg"

  mkdir -p \
    "$HOME/Applications" \
    "$HOME/.local/bin" \
    "$HOME/.local/share/applications" \
    "$HOME/.local/share/icons/hicolor/256x256/apps" \
    "$HOME/.local/share/icons/hicolor/scalable/apps"

  install -m 0755 "$OUT_PATH" "$APP_DEST"
  ln -sfn "$APP_DEST" "$BIN_LINK"
  install -m 0644 "$ICON_PNG" "$ICON_PNG_DEST"
  install -m 0644 "$ICON_SVG" "$ICON_SVG_DEST"

  cat >"$DESKTOP_DEST" <<EOF
[Desktop Entry]
Type=Application
Name=Vixen
GenericName=Web Browser
Comment=Minimal, zero-unsafe, multi-process web browser written 100% in Blood
Exec=$APP_DEST %U
Icon=vixen
Terminal=false
Categories=Network;WebBrowser;
MimeType=text/html;x-scheme-handler/http;x-scheme-handler/https;
StartupNotify=true
StartupWMClass=vixen
X-Vixen-Managed=true
EOF
  desktop-file-validate "$DESKTOP_DEST"

  if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$HOME/.local/share/applications" >/dev/null 2>&1 || true
  fi
  if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$HOME/.local/share/icons/hicolor" >/dev/null 2>&1 || true
  fi

  echo "==> Installed:"
  echo "    AppImage : $APP_DEST"
  echo "    CLI link : $BIN_LINK -> $APP_DEST"
  echo "    Launcher : $DESKTOP_DEST"
  echo "    Icons    : $ICON_PNG_DEST, $ICON_SVG_DEST"
fi
