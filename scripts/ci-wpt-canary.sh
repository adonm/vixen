#!/usr/bin/env bash
# Fetch the pinned WPT canary subset and run it through the real upstream
# testharness (resources/testharness.js) in CI.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

WPT_COMMIT="33f7cded7f426a8642d80a2c8da104938f928989"
SRC="$ROOT/.tmp/wpt-canary-src"
UP="$ROOT/.tmp/wpt-canary-upstream"

if [[ ! -f "$SRC/.git/HEAD" ]]; then
  rm -rf "$SRC"
  mkdir -p "$SRC"
  git -C "$SRC" init -q
  git -C "$SRC" remote add origin https://github.com/web-platform-tests/wpt.git
  git -C "$SRC" fetch --depth=1 --filter=blob:none origin "$WPT_COMMIT"
  git -C "$SRC" sparse-checkout init --cone
  git -C "$SRC" sparse-checkout set \
    common resources fonts images css/support html/resources streams/resources \
    WebCryptoAPI/util WebCryptoAPI/digest WebCryptoAPI/modern-algos/digest \
    css/css-animations css/css-animations/responsive \
    css/css-cascade css/css-conditional/container-queries \
    css/css-flexbox/parsing css/css-grid/parsing \
    css/css-nesting css/css-position css/css-position/animations \
    css/css-position/overlay css/css-tables/tentative \
    css/css-transitions css/css-variables css/cssom \
    custom-elements custom-elements/registries \
    dom/events dom/nodes dom/nodes/moveBefore dom/ranges \
    fetch/api/response html/webappapis/timers \
    intersection-observer resize-observer \
    shadow-dom shadow-dom/declarative streams/readable-byte-streams
  git -C "$SRC" checkout -q FETCH_HEAD
fi

rm -rf "$UP"
mkdir -p "$UP"
for corpus in wpt_round2 wpt_ext; do
  mkdir -p "$UP/$corpus"
  for entry in "$SRC"/*; do
    base="$(basename "$entry")"
    if [[ "$base" == ".git" ]]; then continue; fi
    ln -s "$entry" "$UP/$corpus/$base"
  done
done

python3 - "$ROOT/tools/dev/wpt_canary.json" "$UP" "$WPT_COMMIT" <<'PY'
import json
import os
import sys

canary_path, up_dir, commit = sys.argv[1], sys.argv[2], sys.argv[3]
with open(canary_path, "r", encoding="utf-8") as fh:
    canary = json.load(fh)

groups = {"wpt_round2": [], "wpt_ext": []}
for test in canary["tests"]:
    corpus = "wpt_round2" if test["corpus"] == "round2" else "wpt_ext"
    path = test["path"]
    parts = path.split("/")
    suite = parts[0] if len(parts) < 3 else "/".join(parts[:2])
    groups[corpus].append({
        "path": path,
        "suite": suite,
        "subsuite": suite,
        "category": "",
    })

for corpus, tests in groups.items():
    manifest = {
        "upstream": "https://github.com/web-platform-tests/wpt",
        "commit": commit,
        "test_count": len(tests),
        "suites": {},
        "tests": tests,
    }
    out = os.path.join(up_dir, corpus, "MANIFEST.json")
    with open(out, "w", encoding="utf-8") as fh:
        json.dump(manifest, fh, indent=2)
        fh.write("\n")
PY

export WPT_UPSTREAM_DIR="$UP"
./scripts/dev.sh wpt --dev --smoke --testharness real --jobs "${WPT_CANARY_JOBS:-4}" --timeout 30 --json "$ROOT/.tmp/wpt-canary-real.json"
