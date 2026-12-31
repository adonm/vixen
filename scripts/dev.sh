#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

# Expose host C toolchain and OS utilities on PATH
export PATH="${PATH}:${HOME}/.local/bin:/home/linuxbrew/.linuxbrew/opt/llvm/bin:/home/linuxbrew/.linuxbrew/opt/lld/bin:/home/linuxbrew/.linuxbrew/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin"

# Use the store seeded by `dev worktree` for direct Blood calls as well.
if [[ -z "${BLOOD_DB:-}" && -f .tmp/blood-db.path ]] &&
   IFS= read -r seeded_db < .tmp/blood-db.path &&
   [[ -d "$seeded_db" ]]; then
  export BLOOD_DB="$seeded_db"
fi

usage() {
  cat <<'EOF'
Usage: ./scripts/dev.sh <command> [args...]

Commands:
  setup-os-deps      Install OS-level build/packaging packages (Debian/Ubuntu apt or macOS brew)
  fetch              Fetch locked Blood workspace packages (delegated to tools/dev)
  check              Type-check all Blood workspace packages (delegated to tools/dev)
  lint               Run Blood lint across pkg/, tools/, bin/, app/ + shellcheck
  test [TARGET...]   Run native Blood tests; forward targets and options
  test-focused TARGET [args...]  Run a focused Blood test selection, preferring the VM
  test-fast          Run pure caps:[] packages on the VM lane (tools/dev)
  test-io            Run I/O packages natively (tools/dev)
  test-changed       Run tests only for changed packages (tools/dev)
  pbt                Run native Blood property-based tests (tools/dev)
  test-hardened      Run hardened --guard, --asan, --tsan, --ubsan, and --fuzz lanes (tools/dev)
  test-vm            Alias for test-fast (pure VM lane)
  audit-safety       Capability/unsafe/FFI workspace audit (tools/dev)
  quality            Run bandage against bandage.toml + baseline (tools/dev)
  wpt-build|wpt      Build/run the unified WPT runner (tools/dev)
  bench-build|bench|bench-all|bench-browser|bench-compare  JS/engine/browser benchmarks & --compare (tools/dev)
  worktree|worktree-clean      Isolated swarm worktrees at ../.vixen-wt (tools/dev)
  build [--pgo [PATH]]  Release-build all 3 binaries (--release --lto thin when ld.lld is available)
  build-dev [TARGET...]  Fast local dev build (--dev); defaults to all three binaries
  build-release-lto  Alias for release build (--release --lto thin, with --pgo support)
  run                Launch native Blood GPU browser window
  dump               Headless JSON layout dump against corpus/article.html
  js                 Evaluate smoke expression in Vixen's Blood JS VM
  conformance        Run built-in 6-suite conformance scoreboard
  smoke              Run the CLI verification checks on the already-built .tmp binaries
  verify             Full verification gate: check, lint, test, build, conformance, screenshot, multi-process
  appimage           Build Linux AppImage (scripts/build-appimage.sh)
  install-appimage   Build and install Vixen.AppImage locally
  release-package    Build and package release tarball/AppImage (scripts/package-release.sh)
  docs-check         Validate in-repo Bloody docs site (docs/ via bloody check --strict)
  docs-build         Build in-repo Bloody docs site into docs/out/
  docs-dev           Serve live-reloading Bloody docs site from docs/
  test-install       End-to-end installer and uninstaller smoke test against packaged release
EOF
}

run_shellcheck() {
  if command -v shellcheck >/dev/null 2>&1; then
    shellcheck -s sh scripts/install.sh
    shellcheck scripts/dev.sh scripts/build-appimage.sh scripts/package-release.sh scripts/ci-setup-swap.sh scripts/ci-wpt-canary.sh
  fi
}

# Canonical Blood tooling CLI (tools/dev): builds .tmp/vixen-dev on demand.
ensure_vixen_dev() {
  mkdir -p .tmp
  local stale=0
  if [[ ! -x .tmp/vixen-dev ]]; then
    stale=1
  elif [[ -n "$(find tools/dev -type f -newer .tmp/vixen-dev -print -quit)" ]]; then
    stale=1
  fi
  if [[ "$stale" -eq 1 ]]; then
    blood build --dev dev.main -o .tmp/vixen-dev
  fi
}

RELEASE_BUILD_FLAGS=()

configure_release_build_flags() {
  RELEASE_BUILD_FLAGS=(--release --lto thin)
  if command -v ld.lld >/dev/null 2>&1; then
    export BLOOD_DIRECT_LD="${BLOOD_DIRECT_LD:-1}"
  else
    echo "==> ld.lld not found on PATH; falling back to --release --lto off" >&2
    RELEASE_BUILD_FLAGS=(--release --lto off)
    export BLOOD_DIRECT_LD="${BLOOD_DIRECT_LD:-0}"
  fi
}

stage_binary() {
  local src="$1" dst="$2"
  if [[ -x "$dst" ]] && cmp -s "$src" "$dst"; then
    return 0
  fi
  local tmp_dst="${dst}.tmp.$$"
  if ! { cp -f "$src" "$tmp_dst" && chmod +x "$tmp_dst" && mv -f "$tmp_dst" "$dst"; }; then
    rm -f "$tmp_dst"
    return 1
  fi
}

build_one_binary() {
  local profile="$1" entry="$2" bin_name="$3"
  shift 3
  local profile_dir=".tmp/build/${profile}"
  local staged="${profile_dir}/${bin_name}"
  mkdir -p "$profile_dir" .tmp
  blood build "${RELEASE_BUILD_FLAGS[@]}" "$@" "$entry" -o "$staged"
  stage_binary "$staged" ".tmp/${bin_name}"
}

build_sandbox_preload() {
  if [[ "$(uname -s)" != "Linux" ]]; then
    return 0
  fi
  if [[ ! -f c/vixen_sandbox_preload.c ]]; then
    return 0
  fi
  mkdir -p .tmp
  local out=".tmp/libvixen_sandbox.so"
  if [[ -x "$out" && "$out" -nt c/vixen_sandbox_preload.c ]]; then
    return 0
  fi
  local tmp_out="${out}.tmp.$$"
  if ! cc -std=c23 -shared -fPIC -O2 -Wall -Wextra -Werror c/vixen_sandbox_preload.c -o "$tmp_out"; then
    rm -f "$tmp_out"
    return 1
  fi
  mv -f "$tmp_out" "$out"
  ls -lh "$out"
}

build_main_binary() {
  configure_release_build_flags
  build_one_binary release vixen.main vixen
}

cmd_build_dev() {
  local targets=("$@")
  if [[ $# -eq 0 ]]; then
    targets=(vixen-net vixen-tab vixen)
  fi
  local target
  local want_sandbox=0
  for target in "${targets[@]}"; do
    case "$target" in
      vixen|vixen-net) ;;
      vixen-tab) want_sandbox=1 ;;
      *) echo "error: unknown dev build target '$target'" >&2; return 2 ;;
    esac
  done
  mkdir -p .tmp/build/dev .tmp
  if [[ "$want_sandbox" -eq 1 ]]; then
    build_sandbox_preload
  fi
  for target in "${targets[@]}"; do
    local staged=".tmp/build/dev/${target}"
    blood build --dev "${target//-/_}.main" -o "$staged"
    stage_binary "$staged" ".tmp/${target}"
    ls -lh ".tmp/${target}"
  done
}

train_pgo_profile() {
  local profdata="$1"
  local raw_dir="$ROOT/.tmp/pgo-raw"
  rm -rf "$raw_dir"
  mkdir -p "$raw_dir"
  echo "==> PGO stage 1: building instrumented vixen..."
  blood build "${RELEASE_BUILD_FLAGS[@]}" --pgo "generate=$raw_dir" vixen.main -o .tmp/vixen-pgo-gen
  echo "==> PGO stage 2: collecting training profile..."
  .tmp/vixen-pgo-gen --version >/dev/null 2>&1 || true
  .tmp/vixen-pgo-gen --conformance >/dev/null 2>&1 || true
  .tmp/vixen-pgo-gen --js 'function f(n) { return n * 2; } f(21)' >/dev/null 2>&1 || true
  .tmp/vixen-pgo-gen --dump text corpus/article.html >/dev/null 2>&1 || true
  rm -f .tmp/vixen-pgo-gen
  local profraws=()
  local f
  for f in "$raw_dir"/*.profraw; do
    if [[ -e "$f" ]]; then
      profraws+=("$f")
    fi
  done
  if [[ -z "${profraws[*]:-}" ]]; then
    echo "==> PGO training produced no .profraw files; continuing without PGO" >&2
    return 1
  fi
  llvm-profdata merge -o "$profdata" "${profraws[@]}"
  echo "==> Merged PGO profile: $profdata"
  return 0
}

cmd_build() {
  mkdir -p .tmp
  configure_release_build_flags
  local pgo_requested=0
  local pgo_spec=""
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --pgo)
        pgo_requested=1
        if [[ $# -ge 2 && "$2" != --* ]]; then
          pgo_spec="$2"
          shift 2
        else
          shift
        fi
        ;;
      --pgo=*)
        pgo_requested=1
        pgo_spec="${1#--pgo=}"
        shift
        ;;
      *)
        echo "error: unknown build option '$1'" >&2
        exit 2
        ;;
    esac
  done

  local global_pgo_args=()
  local vixen_pgo_args=()
  local global_pgo_count=0
  local vixen_pgo_count=0
  if [[ "$pgo_requested" -eq 1 ]]; then
    local spec="${pgo_spec:-${VIXEN_PROFDATA:-$ROOT/.tmp/vixen.profdata}}"
    if [[ "$spec" == use=* || "$spec" == generate=* || "$spec" == off ]]; then
      global_pgo_args=(--pgo "$spec")
      global_pgo_count=1
    else
      if [[ -s "$spec" ]]; then
        global_pgo_args=(--pgo "use=$spec")
        global_pgo_count=1
      elif command -v llvm-profdata >/dev/null 2>&1; then
        if train_pgo_profile "$spec"; then
          vixen_pgo_args=(--pgo "use=$spec")
          vixen_pgo_count=1
        fi
      else
        echo "warning: llvm-profdata not found; building without PGO" >&2
      fi
    fi
  fi

  build_sandbox_preload
  if [[ "$global_pgo_count" -eq 1 ]]; then
    build_one_binary release-pgo vixen_net.main vixen-net "${global_pgo_args[@]}"
    build_one_binary release-pgo vixen_tab.main vixen-tab "${global_pgo_args[@]}"
  else
    build_one_binary release vixen_net.main vixen-net
    build_one_binary release vixen_tab.main vixen-tab
  fi
  if [[ "$vixen_pgo_count" -eq 1 ]]; then
    build_one_binary release-pgo vixen.main vixen "${vixen_pgo_args[@]}"
  elif [[ "$global_pgo_count" -eq 1 ]]; then
    build_one_binary release-pgo vixen.main vixen "${global_pgo_args[@]}"
  else
    build_one_binary release vixen.main vixen
  fi
  ls -lh .tmp/vixen .tmp/vixen-net .tmp/vixen-tab
}

cmd_cli_smoke() {
  local bin
  for bin in .tmp/vixen .tmp/vixen-net .tmp/vixen-tab; do
    if [[ ! -x "$bin" ]]; then
      echo "error: missing executable $bin (run build or build-dev)" >&2
      return 1
    fi
  done
  if [[ "$(uname -s)" == "Linux" ]]; then ldd .tmp/vixen; else otool -L .tmp/vixen; fi
  .tmp/vixen --version
  .tmp/vixen --conformance
  .tmp/vixen --conformance json | jq -e '.pass_percent == 100 and .total_passed == .total_tests' >/dev/null
  .tmp/vixen --paint corpus/article.html >/dev/null
  local png
  png="$(mktemp "${TMPDIR:-/tmp}/vixen-verify.XXXXXX")"
  (
    trap 'rm -f "$png"' EXIT
    .tmp/vixen --screenshot "$png" vixen://welcome >/dev/null
    test -s "$png"
  )
  .tmp/vixen --webidl | grep -F '12 interfaces' >/dev/null
  .tmp/vixen --dump json corpus/article.html >/dev/null
  .tmp/vixen --dump text corpus/script.html | grep -F 'sum(1..10) = 55' >/dev/null
  test "$(.tmp/vixen --js 'const a = [1,2,3,4]; a.map(x => x * x).reduce((s, v) => s + v, 0)')" = '30'
  .tmp/vixen --processes json | jq -e '([.records[] | select(.role == "vixen-tab") | .pid] | unique | length) >= 2 and ([.records[] | select(.role == "vixen-net")] | length) == 1' >/dev/null
  .tmp/vixen --isolated text corpus/script.html | grep -F 'sum(1..10) = 55' >/dev/null
  .tmp/vixen --isolated paint vixen://canvas-demo | grep -F '"canvas_draw"' >/dev/null
  .tmp/vixen --extract markdown corpus/article.html | grep -F '# Content-Addressed Browser Architecture' >/dev/null
  .tmp/vixen --extract a11y vixen://welcome | jq -e '.nodes | length > 0' >/dev/null
  .tmp/vixen --extract json corpus/article.html | jq -e '.title != null' >/dev/null
  .tmp/vixen --extract audit vixen://welcome | jq -e '.issues != null' >/dev/null
  printf '%s\n' \
    '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"vixen-verify","version":"0"}}}' \
    '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
    '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
    | .tmp/vixen --mcp \
    | jq -es 'length == 2 and
        .[0].id == 1 and .[0].result.protocolVersion == "2025-11-25" and
        .[1].id == 2 and any(.[1].result.tools[]; .name == "browser_extract_markdown")' >/dev/null
  echo "ok: CLI smoke checks"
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
  "$test_home/.local/bin/vixen" --isolated text corpus/script.html | grep -F 'sum(1..10) = 55' >/dev/null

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
  check|test-fast|test-io|test-changed|pbt|test-hardened|test-native|wpt-build|wpt|bench-build|bench|bench-all|bench-browser|bench-compare|audit-safety|quality|quality-audit|quality-baseline|worktree|worktree-clean)
    ensure_vixen_dev
    exec .tmp/vixen-dev "$cmd" "$@"
    ;;
  lint)
    ensure_vixen_dev
    .tmp/vixen-dev lint "$@"
    run_shellcheck
    ;;
  test)
    exec blood test "$@"
    ;;
  test-focused)
    if [[ $# -eq 0 || "$1" == -* ]]; then
      echo "usage: ./scripts/dev.sh test-focused TARGET [blood test options]" >&2
      exit 2
    fi
    BLOOD_TEST_VM=1 exec blood test "$@"
    ;;
  test-vm)
    ensure_vixen_dev
    .tmp/vixen-dev test-fast "$@"
    ;;
  build)
    cmd_build "$@"
    ;;
  build-dev)
    cmd_build_dev "$@"
    ;;
  build-release-lto)
    cmd_build "$@"
    ;;
  run)
    blood run vixen.main "$@"
    ;;
  dump)
    build_main_binary
    .tmp/vixen --dump json corpus/article.html
    ;;
  js)
    build_main_binary
    .tmp/vixen --js 'function f(n) { return n * 2; } f(21)'
    ;;
  conformance)
    build_main_binary
    .tmp/vixen --conformance
    ;;
  smoke)
    cmd_cli_smoke
    ;;
  verify)
    blood --version
    ensure_vixen_dev
    .tmp/vixen-dev verify
    run_shellcheck
    cmd_build
    cmd_cli_smoke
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
  docs-check)
    (cd docs && bloody check --strict "$@")
    ;;
  docs-build)
    (cd docs && bloody build "$@")
    ;;
  docs-dev)
    (cd docs && bloody dev "$@")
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
