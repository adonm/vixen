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
  fetch              Fetch locked Blood workspace packages
  check              Type-check all Blood workspace packages
  lint               Run Blood lint across pkg/, bin/, app/ + shellcheck
  test [TARGET...]   Run native Blood tests; forward targets and options
  test-focused TARGET [args...]  Run a focused Blood test selection, preferring the VM
  quality            Run bandage against bandage.toml + baseline
  build [--pgo [PATH]]  Release-build all 3 binaries (--release --lto thin when ld.lld is available)
  train-pgo [PATH]   Build instrumented binaries, run expanded PGO workloads, write profile + symbol order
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
    shellcheck scripts/dev.sh scripts/build-appimage.sh scripts/package-release.sh scripts/ci-setup-swap.sh
    shellcheck scripts/linker-bin/ld.lld
  fi
}

RELEASE_BUILD_FLAGS=()

configure_release_build_flags() {
  RELEASE_BUILD_FLAGS=(--release --lto thin)
  local cpu="${VIXEN_BLOOD_CPU:-${BLOOD_CPU:-}}"
  if [[ "${VIXEN_CPU_NATIVE:-0}" == "1" ]]; then
    cpu="native"
  elif [[ -z "$cpu" && "$(uname -s)" == "Linux" && "$(uname -m)" == "x86_64" ]]; then
    cpu="x86-64-v3"
  fi
  if [[ -n "$cpu" ]]; then
    export BLOOD_CPU="$cpu"
  fi
  if command -v ld.lld >/dev/null 2>&1; then
    export BLOOD_DIRECT_LD="${BLOOD_DIRECT_LD:-1}"
  else
    echo "==> ld.lld not found on PATH; falling back to --release --lto off" >&2
    RELEASE_BUILD_FLAGS=(--release --lto off)
    export BLOOD_DIRECT_LD="${BLOOD_DIRECT_LD:-0}"
  fi
}

configure_symbol_order_linker() {
  if [[ "${VIXEN_SYMBOL_ORDER:-0}" != "1" ]]; then
    unset VIXEN_SYMBOL_ORDER_FILE
    return 0
  fi
  if [[ "$(uname -s)" != "Linux" ]]; then
    echo "==> VIXEN_SYMBOL_ORDER=1 ignored on non-Linux hosts" >&2
    return 0
  fi
  local requested_order="${VIXEN_SYMBOL_ORDER_FILE:-}"
  local order="${requested_order:-$ROOT/.tmp/vixen.order}"
  local profdata="${VIXEN_PROFDATA:-$ROOT/.tmp/vixen.profdata}"
  local wrapper="$ROOT/scripts/linker-bin/ld.lld"
  if [[ ! -x "$wrapper" || ! -x scripts/gen_symbol_order.py ]]; then
    echo "warning: linker wrapper or gen_symbol_order.py missing; skipping symbol ordering" >&2
    return 0
  fi
  if ! command -v ld.lld >/dev/null 2>&1; then
    echo "==> ld.lld unavailable; skipping symbol ordering" >&2
    return 0
  fi
  if [[ ! -s "$order" && -s "$profdata" ]]; then
    if command -v llvm-profdata >/dev/null 2>&1 && command -v python3 >/dev/null 2>&1; then
      if python3 "$ROOT/scripts/gen_symbol_order.py" --profdata "$profdata" --out "$order"; then
        echo "==> Generated symbol order file: $order"
      else
        echo "warning: failed to generate symbol order file; skipping" >&2
        return 0
      fi
    else
      echo "==> llvm-profdata/python3 unavailable; skipping symbol ordering" >&2
      return 0
    fi
  fi
  if [[ ! -s "$order" ]]; then
    echo "==> No symbol order file ($order); skipping symbol ordering" >&2
    return 0
  fi
  export VIXEN_SYMBOL_ORDER_FILE="$order"
  export PATH="$ROOT/scripts/linker-bin:$PATH"
  echo "==> Symbol ordering enabled: $order"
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
  local compiler="${CC:-}"
  if [[ -z "$compiler" ]]; then
    if command -v clang >/dev/null 2>&1; then
      compiler=clang
    else
      compiler=cc
    fi
  fi
  local std_flag="-std=c11"
  if "$compiler" -std=c23 -x c -fsyntax-only - </dev/null >/dev/null 2>&1; then
    std_flag="-std=c23"
  elif "$compiler" -std=c2x -x c -fsyntax-only - </dev/null >/dev/null 2>&1; then
    std_flag="-std=c2x"
  fi
  local tmp_out="${out}.tmp.$$"
  if ! "$compiler" "$std_flag" -shared -fPIC -O2 -Wall -Wextra -Werror c/vixen_sandbox_preload.c -o "$tmp_out"; then
    rm -f "$tmp_out"
    return 1
  fi
  mv -f "$tmp_out" "$out"
  ls -lh "$out"
}

build_main_binary() {
  configure_release_build_flags
  configure_symbol_order_linker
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

run_pgo_train() {
  local gen="$1"
  shift
  "$gen" "$@" >/dev/null 2>&1 || true
}

write_pgo_dom_bench_html() {
  local out="$1"
  cat > "$out" <<'PGO_DOM_EOF'
<!doctype html>
<html>
<head><title>Vixen PGO JS DOM Benchmark</title></head>
<body>
<div id="app"></div>
<script>
(function () {
  const root = document.getElementById("app");
  let total = 0;
  const cache = { alpha: 1, beta: 2, gamma: 3 };
  for (let round = 0; round < 24; round++) {
    const arr = [];
    for (let i = 0; i < 96; i++) {
      arr.push({ i: i, label: "item-" + i + "-" + (round % 7), score: (i * 13 + round) % 97 });
    }
    let sum = 0;
    for (let i = 0; i < arr.length; i++) {
      const o = arr[i];
      sum += o.score + o.label.length;
      const el = document.createElement(o.i % 3 === 0 ? "button" : "span");
      el.setAttribute("data-index", "" + o.i);
      el.setAttribute("class", "cell c" + (o.i % 5));
      el.setAttribute("title", o.label);
      el.textContent = o.label;
      root.appendChild(el);
    }
    const fn = (x) => { return (cache.alpha || 0) + x * x + 3; };
    for (let i = 0; i < 64; i++) { sum += fn((i + round) % 53); }
    const nodes = document.querySelectorAll(".cell");
    for (let i = 0; i < nodes.length; i++) {
      const n = nodes[i];
      if (n.getAttribute("class").indexOf("c1") >= 0) {
        n.setAttribute("data-hit", "" + (i % 11));
        n.textContent = "hit-" + round + "-" + i;
        total += n.offsetWidth + n.clientHeight + sum;
      }
    }
    let html = root.innerHTML;
    let text = root.textContent;
    for (let k = 0; k < 3; k++) { text = (text + "|" + text.length).slice(0, 4096); }
    total += text.length + html.length;
    while (root.firstChild) { root.removeChild(root.firstChild); }
    for (let i = 0; i < 32; i++) {
      const d = document.createElement("div");
      d.setAttribute("data-r", "" + round);
      d.textContent = "row-" + i;
      root.appendChild(d);
    }
    total += document.querySelectorAll("div[data-r]").length;
  }
  root.setAttribute("data-total", "" + (total % 1000000));
  root.textContent = "pgo-total=" + (total % 1000000);
})();
</script>
</body>
</html>
PGO_DOM_EOF
}

train_pgo_profile() {
  local profdata="$1"
  local raw_dir="$ROOT/.tmp/pgo-raw"
  local gen="$ROOT/.tmp/vixen-pgo-gen"
  local tab_gen="$ROOT/.tmp/vixen-tab-pgo-gen"
  local net_gen="$ROOT/.tmp/vixen-net-pgo-gen"
  rm -rf "$raw_dir"
  mkdir -p "$raw_dir" "$ROOT/.tmp"
  echo "==> PGO stage 1: building instrumented vixen, vixen-tab, vixen-net..."
  blood build "${RELEASE_BUILD_FLAGS[@]}" --pgo "generate=$raw_dir" vixen.main -o "$gen" || return 1
  blood build "${RELEASE_BUILD_FLAGS[@]}" --pgo "generate=$raw_dir" vixen_tab.main -o "$tab_gen" || return 1
  blood build "${RELEASE_BUILD_FLAGS[@]}" --pgo "generate=$raw_dir" vixen_net.main -o "$net_gen" || return 1

  echo "==> PGO stage 2: collecting multi-workload training profile..."
  local old_net_bin="${VIXEN_NET_BIN-}"
  local old_tab_bin="${VIXEN_TAB_BIN-}"
  local old_profraw="${LLVM_PROFILE_FILE-}"
  local old_no_sandbox="${VIXEN_NO_SANDBOX-}"
  export VIXEN_NET_BIN="$net_gen"
  export VIXEN_TAB_BIN="$tab_gen"
  export LLVM_PROFILE_FILE="$raw_dir/vixen-%p-%m.profraw"
  # Training workers inherit LLVM_PROFILE_FILE so each process writes its own
  # .profraw; skip the kernel sandbox during profiling so tab workers keep it.
  export VIXEN_NO_SANDBOX=1

  local shot="$ROOT/.tmp/pgo-shot-$$.png"
  local dom_html="$ROOT/.tmp/pgo-dom-bench-$$.html"
  local pgo_js="(function () {
  let acc = 0;
  const table = { a: 1, b: 2 };
  const mk = (n) => (x) => x * n + table.a;
  for (let r = 0; r < 300; r++) {
    const arr = [];
    for (let i = 0; i < 200; i++) {
      arr.push({ i: i, k: \"k\" + i + \"-\" + (r % 13), v: (i * 17 + r) % 251 });
    }
    for (let i = 0; i < arr.length; i++) {
      const o = arr[i];
      acc += o.v + o.k.length;
      if (i % 3 === 0) acc += mk(i % 7)(o.v);
    }
    let s = \"\";
    for (let i = 0; i < arr.length; i++) { s = (s + arr[i].k + \":\" + arr[i].v + \"|\").slice(0, 512); }
    acc += s.length + s.indexOf(\"k1\");
  }
  try {
    const root = document.createElement(\"div\");
    if (root) {
      root.setAttribute(\"id\", \"pgo-root\");
      for (let i = 0; i < 100; i++) {
        const n = document.createElement(\"span\");
        n.setAttribute(\"data-i\", \"\" + i);
        n.setAttribute(\"class\", \"pgo c\" + (i % 5));
        n.textContent = \"n\" + i;
        root.appendChild(n);
      }
      document.body.appendChild(root);
      const q = document.querySelector(\"#pgo-root\");
      const all = document.querySelectorAll(\".pgo\");
      for (let i = 0; i < all.length; i++) {
        all[i].setAttribute(\"data-hit\", \"\" + i);
        acc += all[i].offsetWidth + all[i].clientHeight;
      }
      acc += q ? q.childNodes.length : 0;
      document.body.removeChild(root);
    }
  } catch (e) { acc += 1; }
  acc % 1000000;
})()"

  run_pgo_train "$gen" --version
  run_pgo_train "$gen" --conformance
  run_pgo_train "$gen" --conformance json
  run_pgo_train "$gen" --webidl
  run_pgo_train "$gen" --js "$pgo_js"
  for sample in corpus/article.html corpus/script.html; do
    [[ -e "$sample" ]] || continue
    run_pgo_train "$gen" --dump json "$sample"
    run_pgo_train "$gen" --dump text "$sample"
    run_pgo_train "$gen" --paint "$sample"
    run_pgo_train "$gen" --screenshot "$shot" "$sample"
    rm -f "$shot"
  done
  for replay in "$ROOT"/corpus/replay/*.html; do
    [[ -e "$replay" ]] || continue
    run_pgo_train "$gen" --dump json "$replay"
    run_pgo_train "$gen" --dump text "$replay"
    run_pgo_train "$gen" --screenshot "$shot" "$replay"
    rm -f "$shot"
  done
  write_pgo_dom_bench_html "$dom_html"
  run_pgo_train "$gen" --dump json "$dom_html"
  run_pgo_train "$gen" --dump text "$dom_html"
  run_pgo_train "$gen" --isolated text "$dom_html"
  run_pgo_train "$gen" --isolated text corpus/script.html
  run_pgo_train "$gen" --processes json
  rm -f "$dom_html" "$shot"

  if [[ -n "$old_net_bin" ]]; then export VIXEN_NET_BIN="$old_net_bin"; else unset VIXEN_NET_BIN; fi
  if [[ -n "$old_tab_bin" ]]; then export VIXEN_TAB_BIN="$old_tab_bin"; else unset VIXEN_TAB_BIN; fi
  if [[ -n "$old_profraw" ]]; then export LLVM_PROFILE_FILE="$old_profraw"; else unset LLVM_PROFILE_FILE; fi
  if [[ -n "$old_no_sandbox" ]]; then export VIXEN_NO_SANDBOX="$old_no_sandbox"; else unset VIXEN_NO_SANDBOX; fi
  rm -f "$gen" "$tab_gen" "$net_gen"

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
  if command -v python3 >/dev/null 2>&1; then
    local order="${VIXEN_SYMBOL_ORDER_FILE:-$ROOT/.tmp/vixen.order}"
    if python3 "$ROOT/scripts/gen_symbol_order.py" --profdata "$profdata" --out "$order"; then
      echo "==> Generated PGO symbol order: $order"
    else
      echo "warning: failed to generate PGO symbol order file" >&2
    fi
  fi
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
  local global_pgo_count=0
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
          global_pgo_args=(--pgo "use=$spec")
          global_pgo_count=1
        fi
      else
        echo "warning: llvm-profdata not found; building without PGO" >&2
      fi
    fi
  fi

  configure_symbol_order_linker
  build_sandbox_preload
  if [[ "$global_pgo_count" -eq 1 ]]; then
    build_one_binary release-pgo vixen_net.main vixen-net "${global_pgo_args[@]}"
    build_one_binary release-pgo vixen_tab.main vixen-tab "${global_pgo_args[@]}"
    build_one_binary release-pgo vixen.main vixen "${global_pgo_args[@]}"
  else
    build_one_binary release vixen_net.main vixen-net
    build_one_binary release vixen_tab.main vixen-tab
    build_one_binary release vixen.main vixen
  fi
  ls -lh .tmp/vixen .tmp/vixen-net .tmp/vixen-tab
}

cmd_train_pgo() {
  if [[ $# -gt 1 ]]; then
    echo "error: train-pgo accepts at most one profile path" >&2
    return 2
  fi
  if ! command -v llvm-profdata >/dev/null 2>&1; then
    echo "error: llvm-profdata not found on PATH; cannot train PGO profile" >&2
    return 1
  fi
  local profdata="${1:-${VIXEN_PROFDATA:-$ROOT/.tmp/vixen.profdata}}"
  mkdir -p .tmp
  configure_release_build_flags
  train_pgo_profile "$profdata"
  ls -lh "$profdata" "${VIXEN_SYMBOL_ORDER_FILE:-$ROOT/.tmp/vixen.order}"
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
  check)
    exec blood --frozen check --all-errors "$@"
    ;;
  quality)
    exec bandage --fail-on warn --baseline bandage-baseline.json "$@"
    ;;
  lint)
    blood --frozen lint pkg bin app "$@"
    run_shellcheck
    ;;
  test)
    exec blood --frozen test "$@"
    ;;
  test-focused)
    if [[ $# -eq 0 || "$1" == -* ]]; then
      echo "usage: ./scripts/dev.sh test-focused TARGET [blood test options]" >&2
      exit 2
    fi
    BLOOD_TEST_VM=1 exec blood --frozen test "$@"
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
  train-pgo)
    cmd_train_pgo "$@"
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
    if [[ "${VIXEN_SKIP_FETCH:-0}" != "1" ]]; then
      blood pkg fetch
    fi
    blood --frozen check --all-errors
    blood --frozen lint pkg bin app
    run_shellcheck
    if [[ "${VIXEN_SKIP_BANDAGE:-0}" != "1" ]]; then
      bandage --fail-on warn --baseline bandage-baseline.json
    fi
    blood --frozen test --all-reaching app bin/vixen-net bin/vixen-tab pkg/conformance pkg/net-ipc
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
