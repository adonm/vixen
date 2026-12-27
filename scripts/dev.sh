#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

# Keep Thorn-managed tools first in PATH while exposing host C toolchain & OS utilities
export PATH="${PATH}:${HOME}/.local/bin:/home/linuxbrew/.linuxbrew/opt/llvm/bin:/home/linuxbrew/.linuxbrew/opt/lld/bin:/home/linuxbrew/.linuxbrew/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin"

export BLOOD_DAEMON="${BLOOD_DAEMON:-1}"
export BLOOD_JOBS="${BLOOD_JOBS:-2}"
export BLOOD_THREADS="${BLOOD_THREADS:-2}"

usage() {
  cat <<'EOF'
Usage: thorn run -- ./scripts/dev.sh <command> [args...]

Commands:
  setup-os-deps      Install OS-level build/packaging packages (Debian/Ubuntu apt or macOS brew)
  fetch              Fetch locked Blood workspace packages (blood pkg fetch)
  check              Type-check all Blood workspace packages (blood check --all-errors)
  lint               Run Blood lint across pkg/, bin/, app/ (and shellcheck if installed)
  test               Run all Blood workspace tests natively (blood test)
  test-vm            Run fast Blood VM test lane on pure packages
  build              Build all 3 binaries (.tmp/vixen, vixen-net, vixen-tab) with --opt 2 --lto off
  build-dev          Fast local dev build (--dev) of all 3 binaries
  build-release-lto  Build all 3 binaries with --release --lto thin
  run                Launch native Blood GPU browser window
  dump               Headless JSON layout dump against corpus/article.html
  js                 Evaluate smoke expression in Vixen's Blood JS VM
  conformance        Run built-in 6-suite conformance scoreboard
  verify             Full verification gate: check, lint, test, build, conformance, screenshot, multi-process
  appimage           Build Linux AppImage (scripts/build-appimage.sh)
  install-appimage   Build and install Vixen.AppImage locally
  release-package    Build and package release tarball/AppImage (scripts/package-release.sh)
  test-install       End-to-end installer and uninstaller smoke test against packaged release
EOF
}

run_shellcheck() {
  if command -v shellcheck >/dev/null 2>&1; then
    shellcheck -s sh scripts/install.sh
    shellcheck scripts/dev.sh scripts/build-appimage.sh scripts/package-release.sh scripts/ci-setup-swap.sh
  fi
}

cmd_build() {
  mkdir -p .tmp
  blood build --opt 2 --lto off vixen_net.main -o .tmp/vixen-net
  blood build --opt 2 --lto off vixen_tab.main -o .tmp/vixen-tab
  blood build --opt 2 --lto off vixen.main -o .tmp/vixen
  ls -lh .tmp/vixen .tmp/vixen-net .tmp/vixen-tab
}

cmd_test_install() {
  local tag="${VIXEN_TEST_TAG:-v0.0.0-dev}"
  local out_dir="${VIXEN_RELEASE_DIR:-.tmp/release}"
  local target="" is_linux=0
  case "$(uname -s) $(uname -m)" in
    "Linux x86_64")  target="linux-x86_64";  is_linux=1 ;;
    "Linux aarch64") target="linux-aarch64"; is_linux=1 ;;
    "Darwin arm64")  target="macos-arm64";   is_linux=0 ;;
    *) echo "unsupported host $(uname -s) $(uname -m)" >&2; exit 1 ;;
  esac

  local test_home
  test_home="$(mktemp -d "${TMPDIR:-/tmp}/vixen-install-e2e.XXXXXX")"
  trap 'rm -rf "${test_home:-}"' RETURN

  echo "0000000000000000000000000000000000000000000000000000000000000000  vixen-${tag}-${target}.tar.gz" > "$test_home/bad.sums"
  if HOME="$test_home" XDG_DATA_HOME="$test_home/.local/share" \
    sh scripts/install.sh \
      --archive "${out_dir}/vixen-${tag}-${target}.tar.gz" \
      --checksums "$test_home/bad.sums" \
      --version "$tag" 2>/dev/null; then
    echo "error: bad checksum was not rejected" >&2
    exit 1
  fi
  test ! -e "$test_home/.local/bin/vixen"

  HOME="$test_home" XDG_DATA_HOME="$test_home/.local/share" \
    sh scripts/install.sh \
      --archive "${out_dir}/vixen-${tag}-${target}.tar.gz" \
      --checksums "${out_dir}/SHA256SUMS-${target}.txt" \
      --version "$tag"

  test -L "$test_home/.local/bin/vixen"
  test -x "$test_home/.local/bin/vixen"
  if [[ "$is_linux" -eq 1 ]]; then
    desktop-file-validate "$test_home/.local/share/applications/vixen.desktop"
  else
    test -x "$test_home/Applications/Vixen.app/Contents/MacOS/vixen-launch"
  fi

  "$test_home/.local/bin/vixen" --version
  "$test_home/.local/bin/vixen" --conformance json | jq -e '.pass_percent == 100 and .total_passed == .total_tests' >/dev/null
  "$test_home/.local/bin/vixen" --processes json | jq -e '([.records[] | select(.role == "vixen-tab") | .pid] | unique | length) >= 2 and ([.records[] | select(.role == "vixen-net")] | length) == 1' >/dev/null
  grep -q 'sum(1..10) = 55' < <("$test_home/.local/bin/vixen" --isolated text corpus/script.html)

  HOME="$test_home" XDG_DATA_HOME="$test_home/.local/share" sh scripts/install.sh uninstall
  test ! -e "$test_home/.local/bin/vixen"
  test ! -e "$test_home/.local/share/vixen/current"
  if [[ "$is_linux" -eq 1 ]]; then
    test ! -e "$test_home/.local/share/applications/vixen.desktop"
  else
    test ! -e "$test_home/Applications/Vixen.app"
  fi
  echo "==> E2E installer check (${target}): OK"
}

cmd="${1:-verify}"
shift || true

case "$cmd" in
  setup-os-deps)
    if [[ "$(uname -s)" == "Linux" ]]; then
      sudo apt-get update
      sudo apt-get install -y --no-install-recommends \
        clang lld jq shellcheck libxkbcommon0 libwayland-client0 \
        fonts-liberation fonts-dejavu-core librsvg2-bin squashfs-tools desktop-file-utils
    elif [[ "$(uname -s)" == "Darwin" ]]; then
      brew install librsvg jq shellcheck
    fi
    ;;
  fetch)
    blood pkg fetch
    ;;
  check)
    blood check --all-errors
    ;;
  lint)
    blood lint pkg bin app
    run_shellcheck
    ;;
  test)
    blood test
    ;;
  test-vm)
    BLOOD_TEST_VM=1 blood test pkg/conformance bin/vixen-net bin/vixen-tab
    ;;
  build)
    cmd_build
    ;;
  build-dev)
    mkdir -p .tmp
    blood build --dev vixen_net.main -o .tmp/vixen-net
    blood build --dev vixen_tab.main -o .tmp/vixen-tab
    blood build --dev vixen.main -o .tmp/vixen
    ls -lh .tmp/vixen .tmp/vixen-net .tmp/vixen-tab
    ;;
  build-release-lto)
    mkdir -p .tmp
    blood build --release --lto thin vixen_net.main -o .tmp/vixen-net
    blood build --release --lto thin vixen_tab.main -o .tmp/vixen-tab
    blood build --release --lto thin vixen.main -o .tmp/vixen
    ls -lh .tmp/vixen .tmp/vixen-net .tmp/vixen-tab
    ;;
  run)
    blood run vixen.main "$@"
    ;;
  dump)
    cmd_build
    .tmp/vixen --dump json corpus/article.html
    ;;
  js)
    cmd_build
    .tmp/vixen --js 'function f(n) { return n * 2; } f(21)'
    ;;
  conformance)
    cmd_build
    .tmp/vixen --conformance
    ;;
  verify)
    blood --version
    blood check --all-errors
    blood lint pkg bin app
    run_shellcheck
    blood test
    cmd_build
    if [[ "$(uname -s)" == "Linux" ]]; then ldd .tmp/vixen; else otool -L .tmp/vixen; fi
    .tmp/vixen --version
    .tmp/vixen --conformance
    .tmp/vixen --conformance json | jq -e '.pass_percent == 100 and .total_passed == .total_tests' >/dev/null
    .tmp/vixen --paint corpus/article.html >/dev/null
    shot="$(mktemp "${TMPDIR:-/tmp}/vixen-verify.XXXXXX")"
    png="${shot}.png"
    rm -f "$shot"
    .tmp/vixen --screenshot "$png" vixen://welcome >/dev/null
    test -s "$png"
    rm -f "$png"
    grep -q '12 interfaces' < <(.tmp/vixen --webidl)
    .tmp/vixen --dump json corpus/article.html >/dev/null
    grep -q 'sum(1..10) = 55' < <(.tmp/vixen --dump text corpus/script.html)
    test "$(.tmp/vixen --js 'const a = [1,2,3,4]; a.map(x => x * x).reduce((s, v) => s + v, 0)')" = '30'
    .tmp/vixen --processes json | jq -e '([.records[] | select(.role == "vixen-tab") | .pid] | unique | length) >= 2 and ([.records[] | select(.role == "vixen-net")] | length) == 1' >/dev/null
    grep -q 'sum(1..10) = 55' < <(.tmp/vixen --isolated text corpus/script.html)
    grep -q '"canvas_draw"' < <(.tmp/vixen --isolated paint vixen://canvas-demo)
    grep -q '# Content-Addressed Browser Architecture' < <(.tmp/vixen --extract markdown corpus/article.html)
    .tmp/vixen --extract a11y vixen://welcome | jq -e '.nodes | length > 0' >/dev/null
    .tmp/vixen --extract json corpus/article.html | jq -e '.title != null' >/dev/null
    .tmp/vixen --extract audit vixen://welcome | jq -e '.issues != null' >/dev/null
    grep -q 'browser_extract_markdown' < <(
      printf '%s\n%s\n' \
        '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' \
        '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
        | .tmp/vixen --mcp
    )
    ;;
  appimage)
    bash scripts/build-appimage.sh "$@"
    ;;
  install-appimage)
    bash scripts/build-appimage.sh --install "$@"
    ;;
  release-package)
    bash scripts/package-release.sh "$@"
    ;;
  test-install)
    cmd_test_install
    ;;
  -h|--help|help)
    usage
    ;;
  *)
    echo "unknown command: $cmd" >&2
    usage >&2
    exit 2
    ;;
esac
