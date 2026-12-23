#!/bin/sh
# POSIX installer & uninstaller for Vixen tagged GitHub Releases (Linux x86_64/arm64 + macOS arm64).
#
# Quick install (latest tagged release):
#   curl -fsSL https://github.com/adonm/vixen/releases/latest/download/install.sh | sh
#
# Pin a release version:
#   curl -fsSL https://github.com/adonm/vixen/releases/latest/download/install.sh | VIXEN_VERSION=v1.1.0 sh
#
# Uninstall (preserves user profile/DB data under ~/.local/share/vixen):
#   curl -fsSL https://github.com/adonm/vixen/releases/latest/download/install.sh | sh -s -- uninstall
#
# Managed layout (atomic versioned swap, matching Anomaly Hex / Blood conventions):
#   ~/.local/share/vixen/versions/<tag>/{vixen, vixen-net, vixen-tab, vixen.svg, vixen.png, LICENSE}
#   ~/.local/share/vixen/current -> versions/<tag>
#   ~/.local/share/vixen/install.json
#   ~/.local/bin/vixen -> ~/.local/share/vixen/current/vixen
#   Linux : ~/.local/share/applications/vixen.desktop + ~/.local/share/icons/hicolor/...
#   macOS : ~/Applications/Vixen.app (launcher bundle pointing at ~/.local/share/vixen/current/vixen)
set -eu

repo=${VIXEN_REPO:-adonm/vixen}
version=${VIXEN_VERSION:-latest}
install_dir=${VIXEN_INSTALL_DIR:-"$HOME/.local/bin"}
data_home=${XDG_DATA_HOME:-"$HOME/.local/share"}
support_dir=${VIXEN_DATA_DIR:-"$data_home/vixen"}
applications="$data_home/applications"
icons_root="$data_home/icons/hicolor"
mac_app_dir="${VIXEN_MAC_APPS_DIR:-"$HOME/Applications"}/Vixen.app"
action="install"
archive_override=""
checksums_override=""
install_desktop=1
lock_dir_held=""

say() {
  printf '%s\n' "$*"
}

fail() {
  printf 'vixen-install: %s\n' "$*" >&2
  exit 1
}

usage() {
  cat <<'EOF'
Usage: install.sh [install|uninstall] [options]

Commands:
  install            Install or update Vixen (default)
  uninstall          Remove Vixen binaries, symlink, and managed desktop launcher

Options:
  --version VER      Install exact tag (e.g. v1.1.0) or "latest" (default: VIXEN_VERSION or latest)
  --repo OWNER/REPO  GitHub repository (default: VIXEN_REPO or adonm/vixen)
  --archive FILE     Install from a local .tar.gz release archive instead of downloading
  --checksums FILE   Local SHA256SUMS.txt to verify --archive against
  --no-desktop       Skip desktop launcher (Linux .desktop / macOS Vixen.app) and icons
  -h, --help         Show this help
EOF
}

while [ $# -gt 0 ]; do
  case "$1" in
    install | uninstall)
      action=$1
      shift
      ;;
    --version)
      [ $# -ge 2 ] || fail "--version requires a value."
      version=$2
      shift 2
      ;;
    --repo)
      [ $# -ge 2 ] || fail "--repo requires OWNER/REPO."
      repo=$2
      shift 2
      ;;
    --archive)
      [ $# -ge 2 ] || fail "--archive requires a file path."
      archive_override=$2
      shift 2
      ;;
    --checksums)
      [ $# -ge 2 ] || fail "--checksums requires a file path."
      checksums_override=$2
      shift 2
      ;;
    --no-desktop)
      install_desktop=0
      shift
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    *)
      fail "Unknown argument: $1 (run with --help)"
      ;;
  esac
done

require() {
  if ! command -v "$1" >/dev/null 2>&1; then
    fail "Vixen installation requires '$1' on PATH."
  fi
}

case "$(uname -s) $(uname -m)" in
  "Linux x86_64")
    host_os="linux"
    target="linux-x86_64"
    ;;
  "Linux aarch64")
    host_os="linux"
    target="linux-aarch64"
    ;;
  "Darwin arm64")
    host_os="macos"
    target="macos-arm64"
    ;;
  *)
    fail "Vixen prebuilt releases support Linux x86_64/aarch64 and macOS arm64 (detected: $(uname -s) $(uname -m)). On Windows use install.ps1."
    ;;
esac

is_repo_slug() {
  case "$1" in
    "" | *..* | */*/* | *[!A-Za-z0-9._/-]*) return 1 ;;
    */*)
      slug_owner=${1%%/*}
      slug_name=${1#*/}
      [ -n "$slug_owner" ] && [ -n "$slug_name" ]
      ;;
    *) return 1 ;;
  esac
}

is_safe_tag() {
  printf '%s\n' "$1" | grep -Eq '^[0-9A-Za-z][0-9A-Za-z.+_-]{0,127}$'
}

normalize_tag() {
  case "$1" in
    latest) printf '%s\n' "latest" ;;
    v*) printf '%s\n' "$1" ;;
    [0-9]*) printf 'v%s\n' "$1" ;;
    *) printf '%s\n' "$1" ;;
  esac
}

dir_owner_uid() {
  if [ "$host_os" = "macos" ]; then
    stat -f %u "$1"
  else
    stat -c %u "$1"
  fi
}

is_group_or_world_writable() {
  if [ "$host_os" = "macos" ]; then
    dir_mode=$(stat -f %Lp "$1")
  else
    dir_mode=$(stat -c %a "$1")
  fi
  [ $((0$dir_mode & 022)) -ne 0 ]
}

safe_user_directory() {
  dir_path=$1
  if [ -L "$dir_path" ]; then
    fail "Refusing directory symlink: $dir_path"
  fi
  mkdir -p "$dir_path"
  if [ "$(dir_owner_uid "$dir_path")" != "$(id -u)" ]; then
    fail "Vixen requires a user-owned directory: $dir_path"
  fi
  if is_group_or_world_writable "$dir_path"; then
    fail "Vixen refuses a group- or world-writable directory: $dir_path"
  fi
}

managed_directory() {
  dir_path=$1
  if [ -L "$dir_path" ]; then
    fail "Refusing managed symlink: $dir_path"
  fi
  mkdir -p "$dir_path"
  if [ "$(dir_owner_uid "$dir_path")" != "$(id -u)" ]; then
    fail "Vixen requires a user-owned directory: $dir_path"
  fi
  chmod 700 "$dir_path"
}

acquire_install_lock() {
  if command -v flock >/dev/null 2>&1; then
    exec 9>"$support_dir/install.lock"
    if ! flock -n 9; then
      fail "Another Vixen install or uninstall is already in progress."
    fi
  else
    if ! mkdir "$support_dir/install.lock.d" 2>/dev/null; then
      fail "Another Vixen install or uninstall is already in progress (remove $support_dir/install.lock.d if stale)."
    fi
    lock_dir_held="$support_dir/install.lock.d"
  fi
}

release_install_lock() {
  if [ -n "$lock_dir_held" ] && [ -d "$lock_dir_held" ]; then
    rmdir "$lock_dir_held" 2>/dev/null || true
    lock_dir_held=""
  fi
}

atomic_symlink() {
  link_target=$1
  link_dest=$2
  if [ "$host_os" = "linux" ]; then
    tmp_link="${link_dest}.next.$$"
    rm -f "$tmp_link"
    ln -s "$link_target" "$tmp_link"
    mv -Tf "$tmp_link" "$link_dest"
  else
    ln -sfn "$link_target" "$link_dest"
  fi
}

atomic_move_file() {
  mv_src=$1
  mv_dst=$2
  if [ "$host_os" = "linux" ]; then
    mv -Tf "$mv_src" "$mv_dst"
  else
    mv -f "$mv_src" "$mv_dst"
  fi
}

hash_sha256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}' | tr 'A-F' 'a-f'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}' | tr 'A-F' 'a-f'
  else
    fail "Vixen installation requires 'sha256sum' or 'shasum' on PATH."
  fi
}

vixen_managed_desktop() {
  grep -Fxq 'X-Vixen-Managed=true' "$1" 2>/dev/null \
    || grep -Fq "Exec=$HOME/Applications/Vixen.AppImage" "$1" 2>/dev/null
}

is_safe_managed_bin_link() {
  link_path=$1
  [ -L "$link_path" ] || return 1
  link_target=$(readlink "$link_path")
  case "$link_target" in
    "$support_dir/current/vixen" | "$HOME/Applications/Vixen.AppImage") return 0 ;;
    *) return 1 ;;
  esac
}

uninstall_vixen() {
  if [ -L "$support_dir" ]; then
    fail "Refusing managed symlink: $support_dir"
  fi
  if [ -e "$support_dir" ]; then
    managed_directory "$support_dir"
    acquire_install_lock
  fi

  bin_link="$install_dir/vixen"
  if [ -L "$bin_link" ] && [ "$(readlink "$bin_link")" = "$support_dir/current/vixen" ]; then
    rm -f "$bin_link"
  fi

  if [ "$host_os" = "macos" ]; then
    if [ -d "$mac_app_dir" ] && [ ! -L "$mac_app_dir" ] && [ -f "$mac_app_dir/Contents/.vixen-managed" ]; then
      rm -rf "$mac_app_dir"
    fi
  else
    desktop_file="$applications/vixen.desktop"
    if [ -f "$desktop_file" ] && [ ! -L "$desktop_file" ] && vixen_managed_desktop "$desktop_file"; then
      rm -f "$desktop_file"
    fi

    if [ -f "$support_dir/install.json" ] && grep -Fq '"desktop":true' "$support_dir/install.json" 2>/dev/null; then
      for icon_path in \
        "$icons_root/scalable/apps/vixen.svg" \
        "$icons_root/256x256/apps/vixen.png"
      do
        if [ -f "$icon_path" ] && [ ! -L "$icon_path" ]; then
          rm -f "$icon_path"
        fi
      done
    fi

    if [ -d "$applications" ] && command -v update-desktop-database >/dev/null 2>&1; then
      update-desktop-database "$applications" >/dev/null 2>&1 || true
    fi
    if [ -d "$icons_root" ] && [ ! -L "$icons_root" ]; then
      touch "$icons_root" 2>/dev/null || true
      if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -f -t "$icons_root" >/dev/null 2>&1 || true
      fi
    fi
  fi

  rm -f "$support_dir/current" "$support_dir/.current.next" "$support_dir/install.json" "$support_dir/.install.json.next"
  rm -rf "$support_dir/versions"
  rm -f "$support_dir/install.lock"
  release_install_lock
  rmdir "$support_dir" 2>/dev/null || true
  say "Removed Vixen. Any user data under $support_dir was preserved."
}

if [ "$(id -u)" -eq 0 ]; then
  fail "Install Vixen as your desktop user, not root."
fi

umask 022
for cmd in awk grep readlink stat; do
  require "$cmd"
done

if [ "$action" = "uninstall" ]; then
  trap 'release_install_lock' EXIT
  trap 'release_install_lock; exit 1' HUP INT TERM
  uninstall_vixen
  exit 0
fi

for cmd in head install mktemp mv sort tar; do
  require "$cmd"
done
if ! command -v sha256sum >/dev/null 2>&1 && ! command -v shasum >/dev/null 2>&1; then
  fail "Vixen installation requires 'sha256sum' or 'shasum' on PATH."
fi

if [ -z "$archive_override" ]; then
  require curl
  is_repo_slug "$repo" || fail "Invalid GitHub repository slug: $repo"
fi

version=$(normalize_tag "$version")
if [ "$version" != "latest" ]; then
  is_safe_tag "$version" || fail "Invalid release version tag: $version"
fi

temporary=$(mktemp -d)
staged_version_dir=""
staged_desktop=""
staged_receipt=""

cleanup() {
  rm -rf "$temporary"
  for p in "$staged_desktop" "$staged_receipt"; do
    if [ -n "$p" ]; then
      rm -f "$p"
    fi
  done
  if [ -n "$staged_version_dir" ] && [ -d "$staged_version_dir" ]; then
    rm -rf "$staged_version_dir"
  fi
  release_install_lock
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

# HTTPS-only download capped to <limit> bytes (matching Anomaly Hex's transfer cap).
download_https() {
  dl_limit=$1
  dl_seconds=$2
  dl_url=$3
  dl_file=$4
  rm -f "$temporary/fetch-failed"
  {
    curl --location --proto '=https' --proto-redir '=https' \
      --silent --show-error --fail \
      --connect-timeout 10 --max-time "$dl_seconds" \
      --max-filesize "$dl_limit" "$dl_url" || : >"$temporary/fetch-failed"
  } | head -c "$((dl_limit + 1))" >"$dl_file"
  if [ -e "$temporary/fetch-failed" ]; then
    rm -f "$temporary/fetch-failed"
    return 1
  fi
  dl_actual=$(wc -c <"$dl_file" | tr -d ' ')
  if [ "$dl_actual" -gt "$dl_limit" ]; then
    fail "Downloaded file from $dl_url exceeded maximum size ($dl_limit bytes)."
  fi
  [ "$dl_actual" -gt 0 ] || fail "Downloaded file from $dl_url was empty."
}

resolve_latest_tag() {
  latest_url="https://github.com/$repo/releases/latest"
  eff_url=$(curl --location --proto '=https' --proto-redir '=https' \
    --silent --show-error --fail --head \
    --connect-timeout 10 --max-time 30 \
    -o /dev/null -w '%{url_effective}' "$latest_url" 2>/dev/null || true)
  case "$eff_url" in
    https://github.com/*/releases/tag/*)
      printf '%s\n' "${eff_url##*/}"
      return 0
      ;;
  esac
  if command -v gh >/dev/null 2>&1; then
    GH_HOST=github.com gh release view --repo "$repo" --json tagName -q .tagName 2>/dev/null && return 0
  fi
  return 1
}

verify_checksum() {
  chk_sums=$1
  chk_name=$2
  chk_file=$3

  match_count=0
  expected_sum=""
  while IFS= read -r line || [ -n "$line" ]; do
    line=$(printf '%s' "$line" | tr -d '\r')
    case "$line" in
      "" | \#*) continue ;;
    esac
    sum_field=$(printf '%s\n' "$line" | awk '{print $1}')
    file_field=$(printf '%s\n' "$line" | awk '{print $2}')
    file_field=${file_field#\*}
    file_field=${file_field#./}
    if [ "$file_field" = "$chk_name" ]; then
      printf '%s\n' "$sum_field" | grep -Eq '^[0-9a-fA-F]{64}$' \
        || fail "Malformed SHA-256 checksum for $chk_name in SHA256SUMS.txt."
      expected_sum=$(printf '%s' "$sum_field" | tr 'A-F' 'a-f')
      match_count=$((match_count + 1))
    fi
  done <"$chk_sums"

  if [ "$match_count" -eq 0 ]; then
    fail "Missing checksum entry for $chk_name in SHA256SUMS.txt."
  fi
  if [ "$match_count" -gt 1 ]; then
    fail "Conflicting duplicate checksum entries for $chk_name in SHA256SUMS.txt."
  fi

  actual_sum=$(hash_sha256 "$chk_file")
  if [ "$actual_sum" != "$expected_sum" ]; then
    fail "SHA-256 mismatch for $chk_name (expected $expected_sum, got $actual_sum)."
  fi
}

verify_tar_members() {
  tar_file=$1
  tar -tzvf "$tar_file" >"$temporary/tar-list-v" 2>/dev/null \
    || fail "Release archive is not a valid gzip tar archive."
  while IFS= read -r entry; do
    case "$entry" in
      -* | d*) ;;
      *) fail "Refusing non-regular entry in release archive: $entry" ;;
    esac
  done <"$temporary/tar-list-v"

  tar -tzf "$tar_file" >"$temporary/tar-names" 2>/dev/null \
    || fail "Unable to inspect release archive member names."
  while IFS= read -r member; do
    case "$member" in
      "" | /* | *:* | .. | ../* | */.. | */../*)
        fail "Refusing unsafe path in release archive: $member"
        ;;
    esac
  done <"$temporary/tar-names"
}

explain_unrunnable() {
  bin_path=$1
  if [ "$host_os" = "linux" ]; then
    needed=$(grep -ao 'GLIBC_2\.[0-9][0-9]*' "$bin_path" 2>/dev/null \
      | sed 's/^GLIBC_//' | sort -uV | tail -n 1 || true)
    have=$(getconf GNU_LIBC_VERSION 2>/dev/null | awk '{print $2}' || true)
    if [ -n "$needed" ] && [ -n "$have" ]; then
      lowest=$(printf '%s\n%s\n' "$needed" "$have" | sort -V | head -n 1)
      if [ "$lowest" = "$have" ] && [ "$have" != "$needed" ]; then
        fail "Downloaded Vixen requires glibc $needed or newer (this host has glibc $have)."
      fi
    fi
    if command -v ldd >/dev/null 2>&1; then
      missing=$(ldd "$bin_path" 2>&1 | grep 'not found' || true)
      if [ -n "$missing" ]; then
        fail "Downloaded Vixen is missing runtime libraries: $missing"
      fi
    fi
  fi
  fail "Downloaded Vixen binary failed pre-flight check (--version)."
}

install_macos_app_bundle() {
  mac_apps_parent=$(dirname "$mac_app_dir")
  safe_user_directory "$mac_apps_parent"
  if [ -L "$mac_app_dir" ]; then
    fail "Refusing to replace symlink at $mac_app_dir"
  fi
  if [ -e "$mac_app_dir" ] && [ ! -f "$mac_app_dir/Contents/.vixen-managed" ]; then
    fail "Refusing to overwrite unmanaged app bundle: $mac_app_dir"
  fi

  tmp_app="$mac_apps_parent/.Vixen.app.next.$$"
  rm -rf "$tmp_app"
  mkdir -p "$tmp_app/Contents/MacOS" "$tmp_app/Contents/Resources"

  cat >"$tmp_app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>CFBundleExecutable</key>
  <string>vixen-launch</string>
  <key>CFBundleIdentifier</key>
  <string>dev.adonm.vixen</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>Vixen</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>${version#v}</string>
  <key>CFBundleVersion</key>
  <string>${version#v}</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF

  cat >"$tmp_app/Contents/MacOS/vixen-launch" <<EOF
#!/bin/sh
exec "$support_dir/current/vixen" "\$@"
EOF
  chmod 0755 "$tmp_app/Contents/MacOS/vixen-launch"

  for res_file in vixen.svg vixen.png; do
    if [ -f "$version_dir/$res_file" ]; then
      install -m 0644 "$version_dir/$res_file" "$tmp_app/Contents/Resources/$res_file"
    fi
  done
  printf 'managed-by-vixen-install\n' >"$tmp_app/Contents/.vixen-managed"

  rm -rf "$mac_app_dir"
  mv "$tmp_app" "$mac_app_dir"
}

archive_path=""
archive_name=""
install_method="release"

if [ -n "$archive_override" ]; then
  [ -f "$archive_override" ] || fail "Archive not found: $archive_override"
  archive_path=$archive_override
  archive_name=$(basename "$archive_override")
  install_method="archive"
  if [ "$version" = "latest" ]; then
    guessed=$(printf '%s\n' "$archive_name" | sed -nE 's/^vixen-([^-]+)-(linux-(x86_64|aarch64)|macos-arm64)\.tar\.gz$/\1/p')
    version=${guessed:-local}
  fi
  is_safe_tag "$version" || fail "Invalid release version tag: $version"
  if [ -n "$checksums_override" ]; then
    [ -f "$checksums_override" ] || fail "Checksums file not found: $checksums_override"
    verify_checksum "$checksums_override" "$archive_name" "$archive_path"
  fi
else
  if [ "$version" = "latest" ]; then
    version=$(resolve_latest_tag) \
      || fail "Could not resolve latest release tag for https://github.com/$repo/releases/latest (is a tagged release published?)."
  fi
  is_safe_tag "$version" || fail "Resolved invalid release version tag: $version"

  release_base="https://github.com/$repo/releases/download/$version"
  archive_name="vixen-${version}-${target}.tar.gz"
  archive_path="$temporary/$archive_name"
  sums_path="$temporary/SHA256SUMS.txt"

  say "Downloading Vixen $version ($target) from github.com/$repo..."
  download_https 1048576 60 "$release_base/SHA256SUMS.txt" "$sums_path" \
    || fail "Could not download SHA256SUMS.txt for $repo $version."
  download_https 268435456 600 "$release_base/$archive_name" "$archive_path" \
    || fail "Could not download $archive_name for $repo $version."
  verify_checksum "$sums_path" "$archive_name" "$archive_path"
fi

verify_tar_members "$archive_path"

extract_dir="$temporary/extract"
mkdir -p "$extract_dir"
tar -xzf "$archive_path" -C "$extract_dir"

for req_bin in vixen vixen-net vixen-tab; do
  if [ ! -f "$extract_dir/$req_bin" ] || [ -L "$extract_dir/$req_bin" ]; then
    fail "Release archive is missing required executable: $req_bin"
  fi
  chmod 0755 "$extract_dir/$req_bin"
done

if [ "$host_os" = "macos" ] && command -v xattr >/dev/null 2>&1; then
  xattr -dr com.apple.quarantine "$extract_dir" 2>/dev/null || true
fi

if ! "$extract_dir/vixen" --version >/dev/null 2>&1; then
  explain_unrunnable "$extract_dir/vixen"
fi

# Validate target directories & acquire exclusive install lock.
safe_user_directory "$install_dir"
managed_directory "$support_dir"
managed_directory "$support_dir/versions"
acquire_install_lock

bin_link="$install_dir/vixen"
if [ -e "$bin_link" ] || [ -L "$bin_link" ]; then
  if ! is_safe_managed_bin_link "$bin_link"; then
    fail "Refusing to overwrite unmanaged file at $bin_link (remove it or set VIXEN_INSTALL_DIR)."
  fi
fi

desktop_entry="$applications/vixen.desktop"
if [ "$host_os" = "linux" ] && [ "$install_desktop" -eq 1 ]; then
  safe_user_directory "$applications"
  if [ -L "$desktop_entry" ]; then
    fail "Refusing to replace desktop-entry symlink: $desktop_entry"
  fi
  if [ -e "$desktop_entry" ] && ! vixen_managed_desktop "$desktop_entry"; then
    fail "Refusing to overwrite unmanaged desktop entry: $desktop_entry"
  fi
fi

# Stage version payload on the same filesystem for atomic publish.
version_dir="$support_dir/versions/$version"
staged_version_dir="$support_dir/versions/.staging.$$"
rm -rf "$staged_version_dir"
mkdir -p "$staged_version_dir"

for req_bin in vixen vixen-net vixen-tab; do
  install -m 0755 "$extract_dir/$req_bin" "$staged_version_dir/$req_bin"
done
for extra_file in vixen.svg vixen.png LICENSE; do
  if [ -f "$extract_dir/$extra_file" ] && [ ! -L "$extract_dir/$extra_file" ]; then
    install -m 0644 "$extract_dir/$extra_file" "$staged_version_dir/$extra_file"
  fi
done
if [ "$host_os" = "linux" ] && command -v sync >/dev/null 2>&1; then
  sync "$staged_version_dir/vixen" "$staged_version_dir/vixen-net" "$staged_version_dir/vixen-tab" 2>/dev/null || true
fi

old_same=""
if [ -d "$version_dir" ]; then
  old_same="$support_dir/versions/.replaced.$$"
  rm -rf "$old_same"
  mv "$version_dir" "$old_same"
fi
mv "$staged_version_dir" "$version_dir"
staged_version_dir=""
if [ -n "$old_same" ]; then
  rm -rf "$old_same"
fi

# Atomic swap of current -> versions/<tag> and ~/.local/bin/vixen -> current/vixen.
atomic_symlink "versions/$version" "$support_dir/current"
atomic_symlink "$support_dir/current/vixen" "$bin_link"

desktop_json="false"
if [ "$install_desktop" -eq 1 ]; then
  desktop_json="true"
  if [ "$host_os" = "macos" ]; then
    install_macos_app_bundle
  else
    if [ -f "$version_dir/vixen.svg" ]; then
      safe_user_directory "$icons_root/scalable/apps"
      install -m 0644 "$version_dir/vixen.svg" "$icons_root/scalable/apps/vixen.svg"
    fi
    if [ -f "$version_dir/vixen.png" ]; then
      safe_user_directory "$icons_root/256x256/apps"
      install -m 0644 "$version_dir/vixen.png" "$icons_root/256x256/apps/vixen.png"
    fi

    staged_desktop=$(mktemp "$applications/.vixen.desktop.XXXXXX")
    cat >"$staged_desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Vixen
GenericName=Web Browser
Comment=Minimal, zero-unsafe, multi-process web browser written 100% in Blood
Exec="$bin_link" %U
Icon=vixen
Terminal=false
Categories=Network;WebBrowser;
MimeType=text/html;x-scheme-handler/http;x-scheme-handler/https;
StartupNotify=true
StartupWMClass=vixen
X-Vixen-Managed=true
EOF
    chmod 0644 "$staged_desktop"
    atomic_move_file "$staged_desktop" "$desktop_entry"
    staged_desktop=""

    if command -v update-desktop-database >/dev/null 2>&1; then
      update-desktop-database "$applications" >/dev/null 2>&1 || true
    fi
    if [ -d "$icons_root" ] && [ ! -L "$icons_root" ]; then
      touch "$icons_root" 2>/dev/null || true
      if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -f -t "$icons_root" >/dev/null 2>&1 || true
      fi
    fi
  fi
fi

staged_receipt="$support_dir/.install.json.next.$$"
printf '{"app":"vixen","repo":"%s","version":"%s","target":"%s","method":"%s","desktop":%s}\n' \
  "$repo" "$version" "$target" "$install_method" "$desktop_json" >"$staged_receipt"
chmod 0644 "$staged_receipt"
atomic_move_file "$staged_receipt" "$support_dir/install.json"
staged_receipt=""

# Prune older installed versions (keep active + 1 previous for instant rollback).
ls -1t "$support_dir/versions" 2>/dev/null >"$temporary/versions-list" || true
kept=0
while IFS= read -r old_entry; do
  case "$old_entry" in
    "" | "$version" | .*) continue ;;
  esac
  kept=$((kept + 1))
  if [ "$kept" -gt 1 ]; then
    rm -rf "$support_dir/versions/$old_entry"
  fi
done <"$temporary/versions-list"

installed_ver=$("$bin_link" --version 2>/dev/null || printf 'vixen %s' "$version")
say "Installed $installed_ver ($target) -> $bin_link"
say "  Active version : $support_dir/current -> versions/$version"
if [ "$install_desktop" -eq 1 ]; then
  if [ "$host_os" = "macos" ]; then
    say "  App bundle     : $mac_app_dir"
  else
    say "  Desktop entry  : $desktop_entry"
  fi
fi

case ":${PATH:-}:" in
  *":$install_dir:"*) ;;
  *)
    say ""
    say "Note: $install_dir is not on your PATH. Add it to your shell profile:"
    say "  export PATH=\"$install_dir:\$PATH\""
    ;;
esac

say ""
say "Launch Vixen : vixen"
say "CLI checks   : vixen --conformance | vixen --processes"
say "Uninstall    : curl -fsSL https://github.com/$repo/releases/latest/download/install.sh | sh -s -- uninstall"
