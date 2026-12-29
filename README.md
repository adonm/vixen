[![BloodPkg](https://bloodpkg.org/badge/adonm/vixen.svg)](https://bloodpkg.org/pkg/adonm/vixen/)

<p align="center">
  <img src="assets/vixen.svg" width="84" height="84" alt="Vixen logo" />
</p>

<h1 align="center">Vixen</h1>

<p align="center">
  A minimal, zero-<code>unsafe</code>, capability-gated web browser written <strong>100% in <a href="https://github.com/anomalyco/blood">Blood</a></strong>.<br/>
  Unified zero-<code>unsafe</code> Blood web engine + thin 3-binary multi-process shell (<code>300.8k</code> LOC in-repo; external <code>js</code>/<code>js-blood-aot</code>/<code>wasm</code> pinned from <a href="https://github.com/adonm/blood-web"><code>adonm/blood-web@v0.14.0</code></a> pending standalone extraction) · Links solely against <code>libc</code> and <code>libm</code> on Linux.
</p>

> **Pre-alpha (`v0.14.0` on Blood `0.0.25` via [Thorn](https://github.com/anomalyco/thorn)):** `0.x` tracks active web-conformance and performance sprints (`1.0.0` is reserved for daily-driver capabilities). Blood's `pkg/tls` and `pkg/http` are unaudited — treat Vixen as an experimental reading-web browser, not for sensitive accounts.

---

## Design Principles

1. **Zero `unsafe` in the web engine:** All 11 unified engine packages in `pkg/*` (8 pure `caps: []`; `web_storage`, `browser`, `automation` capability-gated), all shell packages, and `vixen-tab` contain zero `unsafe`; native platform FFI is isolated to the outer desktop window host and opt-in Tier-2 AOT tooling (`js-blood-aot`, external, never linked into Vixen binaries).
2. **Compile-time capability isolation:** Side effects flow through Blood's `service` / `layer` / `needs` / `fails` system. `vixen-tab` declares `caps: [.Stdio]` **only** — the compiler proves untrusted web content cannot open sockets, read files, spawn processes, or inspect environment variables.
3. **Flat arenas, zero pointer cycles:** DOM (`NodeId`), CSS (`Tree`), Layout (`DisplayDoc`), Paint (`DisplayList`), and JS (`Heap` `ObjId`/`StrId`/`FnId`) live in contiguous typed `Vec`s addressed by `@derive(Copy)` `u32` handles.
4. **Minimal native footprint:** Pure-Blood HTML5, CSS, Layout, ES2025 VM, OpenType rasterizer, WOFF1/2 decoder, and Wayland `wl_shm` compositor — zero HarfBuzz, FreeType, Skia, or libwayland link dependencies.
5. **Deterministic offline verification:** Every engine stage swaps live I/O for `Net.Offline`, `MemFs`, and `Clock.Fixed` via `provide {}`, enabling fast, reproducible unit and WPT verification.

---

## Architecture

<p align="center">
  <img src="assets/diagrams/ecosystem-tiers.svg" alt="3-Tier Zero-Unsafe Blood Browser Stack" />
</p>

<p align="center">
  <img src="assets/diagrams/multiprocess-isolation.svg" alt="Vixen Multi-Process Capability-Enforced Site Isolation" />
</p>

See [`ARCHITECTURE.md`](ARCHITECTURE.md) for the staged data pipeline, capability boundaries, IPC wire protocol, and package-by-package design.

---

## Conformance & Performance (`v0.14.0`)

<p align="center">
  <img src="assets/diagrams/conformance-overview.svg" alt="Vixen v0.14.0 Official Spec Conformance Scoreboard" />
</p>

| Suite | Result | Highlights |
|---|---|---|
| Built-in Conformance (`--conformance`) | **433 / 433 (100%)** | WHATWG URL, HTML5, CSS3, Layout, ECMA-262, Web APIs, Kernel Sandbox & SHM IPC |
| Official `html5lib-tests` (57 `.dat`) | **1,792 / 1,792 (100.0%)** | Full tree builder & adoption agency at `125.6 MB/s` |
| Official WPT URL (`urltestdata.json`) | **987 / 987 (100.0%)** | Full WHATWG URL standard |
| Official WPT Expanded (`1,145` files) | **1,136 / 1,145 (99.2%)** · **79,543 / 79,552 (100.0%)** subtests | `100%` on `backgrounds`, `display`, `sizing`, `transforms`, `variables`, `url/core`, `url/searchparams`, `fetch/headers`, `dom/ranges`, `html/atob`, `html/tabular-data` |
| Official WPT Round 2 (`2,280` files) | **2,245 / 2,280 (98.5%)** · **59,648 / 59,756 (99.8%)** subtests | `100%` on `css-position`, `css-tables`, `dom/events`, `html/innertext`, `html/structured-clone`, `html/timers`, `shadow-dom`, `urlpattern`, and `webcrypto` (133/133) |
| **All 3,425 Official WPT Files** | **3,381 / 3,425 (98.7%)** | **139,191 / 139,308 (99.9%)** subtests |
| Official TC39 Test262 (`ES2025 core`, 40,839 tests) | **40,839 / 40,839 (100.0%)** | Bytecode VM + Shapes/ICs, ES2025 core (non-Intl/non-AnnexB/non-proposal); raw full corpus incl. Intl/Temporal/Atomics/staging: `43,445/53,234 (81.6%)` |

| Performance Metric (Linux `x86_64`) | Measured |
|---|---|
| Cold CLI startup | `~2.1 ms` |
| HTML5 parse (`html5lib`) / CSS parse (1,000 rules) | `125.6 MB/s` · `0.77 ms` |
| Paint `DisplayList` (1,500 blocks) | `75.1 µs` |
| `1220×820` Wayland SHM hot frame / dirty-rect hover | `0.90–1.34 ms` (`748–1,112 FPS`) · `64 µs` |
| Stripped binaries (`libc.so.6` + `libm.so.6` only) | `vixen` `30.6 MB` · `vixen-tab` `16.7 MB` · `vixen-net` `7.2 MB` |
| Workspace verification (`blood-web` + `vixen`) | `799/799` + `81/81` tests · `0` lint findings · `0` bandage errors |

---

## Install

### Linux (`x86_64` / `aarch64`) & macOS (`arm64`)

```sh
# Install latest release (~/.local/share/vixen + ~/.local/bin/vixen, SHA-256 verified)
curl -fsSL https://github.com/adonm/vixen/releases/latest/download/install.sh | sh

# Pin a specific release
curl -fsSL https://github.com/adonm/vixen/releases/latest/download/install.sh | VIXEN_VERSION=v0.14.0 sh

# Uninstall (preserves user data)
curl -fsSL https://github.com/adonm/vixen/releases/latest/download/install.sh | sh -s -- uninstall
```

### Windows (`x86_64`)

```powershell
irm https://github.com/adonm/vixen/releases/latest/download/install.ps1 | iex
$env:VIXEN_VERSION = "v0.14.0"; irm https://github.com/adonm/vixen/releases/latest/download/install.ps1 | iex
```

Every `v*` tag ships binaries for `linux-x86_64`, `linux-aarch64`, `macos-arm64`, and `windows-x86_64`, Linux AppImages, `SHA256SUMS.txt`, and Sigstore build provenance attestations (`gh attestation verify <asset> --repo adonm/vixen`).

---

## Build & Run from Source

Toolchain management uses **[Thorn](https://github.com/anomalyco/thorn)** (`project.js`, `thorn/blood.js`, `thorn.lock` pinning Blood `0.0.25`) and `scripts/dev.sh`, shared identically between local dev and GitHub Actions:

```sh
thorn install                        # install locked Blood 0.0.25
thorn run -- ./scripts/dev.sh fetch  # fetch locked Blood packages
thorn run -- ./scripts/dev.sh verify # full check, lint, test, release build and CLI smoke gate
```

For the edit loop, pass a Blood file or test selector instead of running the full gate:

```sh
thorn run -- ./scripts/dev.sh test-focused pkg/css/style_tests.blood -k 'cascades specificity'
thorn run -- ./scripts/dev.sh build-dev vixen-tab  # rebuild just the tab worker
thorn run -- ./scripts/dev.sh smoke                # run CLI checks on the existing three binaries
```

`test-focused` prefers the Blood VM and lets Blood reuse valid test verdicts.
`build-dev` with no targets builds all three binaries. `smoke` uses the binaries
already in `.tmp/`; build first to test source changes.

Common CLI modes once built (`.tmp/vixen`, `.tmp/vixen-net`, `.tmp/vixen-tab`):

```sh
.tmp/vixen https://example.com              # native desktop window
.tmp/vixen --isolated text corpus/script.html  # render inside caps:[.Stdio] vixen-tab
.tmp/vixen --processes                      # multi-process isolation + sandbox/SHM diagnostics
.tmp/vixen --extract markdown corpus/article.html # AI-ready Markdown / a11y / json / audit
.tmp/vixen --mcp                            # stdio MCP 2025-11-25 browser automation server
.tmp/vixen --dump text corpus/article.html  # headless deterministic layout dump
.tmp/vixen --paint vixen://canvas-demo      # flat GPU DisplayList JSON
.tmp/vixen --conformance                    # 433-case 6-suite scoreboard
.tmp/vixen --js '[1,2,3,4].map(x => x*x)'   # run Blood ES2025 JS VM directly
```

### Bloodwright over CDP

When [Bloodwright](https://github.com/raihankhan-rk/bloodwright) launches Vixen, pass
`engine: 'blood'` and `executablePath` pointing to the Vixen binary. For the CLI,
set `BLOODWRIGHT_BROWSER_PATH` to the binary and pass `--engine blood` to `open`.
Bloodwright's `auto` mode treats a binary named `vixen` as Chromium and passes
unsupported flags. To attach to `vixen serve --cdp`, set
`cdpUrl: 'http://127.0.0.1:9222'` (CLI: `--cdp-url http://127.0.0.1:9222`).

---

## Documentation

- [`ARCHITECTURE.md`](ARCHITECTURE.md) — design principles, 3-tier ecosystem, multi-process capability boundaries, flat-arena pipeline, and package map.
- [`ROADMAP.md`](ROADMAP.md) — completed milestones (`v0.1`–`v0.11`) and upcoming engineering roadmap (modularization, fast-swarm testing, engine perf, real-web APIs).
- [`BLOOD_PORT.md`](BLOOD_PORT.md) — historical Rust + Rune → 100% Blood migration record.

## License

Apache-2.0 — see [`LICENSE`](LICENSE).
