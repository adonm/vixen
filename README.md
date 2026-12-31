[![BloodPkg](https://bloodpkg.org/badge/adonm/vixen.svg)](https://bloodpkg.org/pkg/adonm/vixen/)

<p align="center">
  <img src="assets/vixen.svg" width="84" height="84" alt="Vixen logo" />
</p>

<h1 align="center">Vixen</h1>

<p align="center">
  A minimal, zero-<code>unsafe</code>, capability-gated web browser written <strong>100% in <a href="https://github.com/anomalyco/blood">Blood</a></strong>.<br/>
  Unified zero-<code>unsafe</code> Blood web engine + thin 3-binary multi-process shell (<code>360.6k</code> LOC across <code>22</code> workspace packages; standalone JS/Wasm from <a href="https://github.com/adonm/blood-js"><code>adonm/blood-js</code></a>) · Links solely against <code>libc</code> and <code>libm</code> on Linux.
</p>

> **Pre-alpha (`v0.14.0` + Wave 4 on `main`, Blood `0.0.28`):** `0.x` tracks active web-conformance, performance, and Blood-alignment waves (`1.0.0` is reserved for daily-driver parity). Blood's `pkg/tls` and `pkg/http` are unaudited — treat Vixen as an experimental reading-web browser, not for sensitive accounts.

---

## Design Principles

1. **Zero `unsafe` in the web engine:** All `15` workspace packages under `pkg/*` (`10` pure `caps: []`; `5` capability-gated), both worker binaries (`bin/vixen-tab`, `bin/vixen-net`), `tools/*`, and external `blood-js` (`web_js`, `wasm_js`) contain zero `unsafe` and zero `extern`/`ffi`. Native windowing FFI is isolated strictly to the outer desktop host in `app/` (`ui` and `wayland_shm`) plus opt-in `js_aot_dl` in `tools/js-bench`.
2. **Compile-time + kernel capability isolation:** Side effects flow through Blood's `service` / `layer` / `needs` / `fails` system, per-package `caps` manifests (`18/18` audited packages sealed), root `workspace.blood` transitive `Grant`s, and `bandage.toml` architectural boundaries. `vixen-tab` declares `caps: [.Stdio]` **only** at compile time and runs under Linux `PR_SET_NO_NEW_PRIVS` + Landlock ABI v6 deny-all + seccomp-BPF at runtime.
3. **Flat arenas, zero pointer cycles, linear resources:** DOM (`NodeId`), CSS (`Tree`), Layout (`DisplayDoc`, `FragmentTree`), Paint (`DisplayList`), and JS (`Heap` `ObjId`/`StrId`/`FnId`) live in contiguous typed `Vec`s addressed by `@derive(Copy)` `u32` handles, with `27` `linear` types (`TabProc`, `NetProc`, `ProcessSupervisor`, `NetBroker`, `IdbStore`, `GpuTileAtlas`, `WaylandSurface`, `GpuSurface`, `GpuTextureLease`, `ShmRing`, `BlobLease`, `SandboxGuard`, `BrowserDb`, `DiskHttpCache`, `CdpSession`, `BidiSession`, `ClientConn`, etc.) enforcing deterministic cleanup.
4. **Minimal native footprint, Blood-first ecosystem:** Pure-Blood HTML5, CSS, Layout, ES2025/Wasm VM, HTTP/2 + WS/SSE broker, OpenType/CFF/COLR rasterizer, WOFF1/2 decoder, GPU tile-atlas foundation (`pkg/gpu` + `pkg/shader`), and Wayland `wl_shm` tiled compositor — built on `28` direct official Blood `.Blood` packages with zero HarfBuzz, FreeType, Skia, or libwayland link dependencies.
5. **Deterministic offline verification + lean binaries:** Unit tests swap live I/O for `Net.Offline`, `http.Client.Stub`, `MemFs`, and `Clock.Fixed` via `provide {}` (and run pure packages on Blood's VM lane with `BLOOD_TEST_VM=1`), while `app/` routes offline CLI paths through closed-channel `IpcHttpClient` to avoid duplicate service monomorphizations.

---

## Architecture

<p align="center">
  <img src="assets/diagrams/ecosystem-tiers.svg" alt="3-Tier Zero-Unsafe Blood Browser Stack" />
</p>

<p align="center">
  <img src="assets/diagrams/multiprocess-isolation.svg" alt="Vixen Multi-Process Capability-Enforced Site Isolation" />
</p>

See [`ARCHITECTURE.md`](ARCHITECTURE.md) for the Blood-native design principles, 4-tier ecosystem, `bandage.toml` layer boundaries, binary IPC (`VNB\x01`/`VTB\x01`, `ShmRing`, `BlobRef`), flat-arena rendering & typography pipeline, and Blood alignment matrix.

---

## Conformance & Verification (`main` / Wave 4)

<p align="center">
  <img src="assets/diagrams/conformance-overview.svg" alt="Vixen Official Spec Conformance Scoreboard" />
</p>

| Suite | Result | Highlights |
|---|---|---|
| Built-in Conformance (`--conformance`) | **433 / 433 (100%)** | WHATWG URL, HTML5, CSS3, Layout, ECMA-262, Web APIs, Kernel Sandbox & SHM IPC |
| Official `html5lib-tests` (57 `.dat`) | **1,792 / 1,792 (100.0%)** | Full tree builder & adoption agency at `125.6 MB/s` |
| Official WPT URL (`urltestdata.json`) | **987 / 987 (100.0%)** | Full WHATWG URL standard |
| Official WPT Expanded (`1,145` files) | **1,136+ / 1,145 (99.2%+)** · **79,543+ / 79,552 (100.0%)** subtests | `100%` on `backgrounds`, `display`, `sizing`, `transforms`, `variables`, `url/core`, `url/searchparams`, `fetch/headers`, `dom/ranges`, `html/atob`, `html/tabular-data` |
| Official WPT Round 2 (`2,280` files) | **2,245+ / 2,280 (98.5%+)** · **59,648+ / 59,756 (99.8%)** subtests | Wave 2 pushed `css-container-queries` to **207/207 (100%)** and gained **+26** DOM/Fetch/Streams/Encoding subtests (`0` regressions); real-testharness CI canary **42/42** (`2,232/2,232` subtests) |
| Official WPT Round 3 SPA Corpus (`1,818` files) | **967 / 1,818 (53.2%)** all-pass · **22,566 / 24,429 (92.4%)** subtests | Wave 4 gained **+279** files over Wave 3 (**+842** over baseline) across 17 SPA suites (`eventsource` **40/40 100%**, `indexeddb` **84/90 93.3%**, `webstorage` **37/45 82.2%**, `websockets` **62/80 77.5%**, `selection` **54/80 98.5% subtests**, `canvas` **67/110**, `css-grid` **42/69**, `html-forms` **132/220**, `css-anchor-position` **92/160 95.2% subtests**) |
| Official TC39 Test262 (via `adonm/blood-js`) | **100%** across all tracked suites | `es2025-core` (`40,839`), `Temporal` (`4,628`), `intl402` (`3,436`), `annexB` (`1,074`), `module-code` (`601`), `atomics-sab` (`511`), `shadow-realm` (`61`), `hashbang` (`29`) |
| Headless Automation & Replay E2E | **100% PASS** | `bidi-e2e.mjs` (**7/7** BiDi) + `bloodwright-e2e.mjs` (**4/4** SPAs + 18-tool MCP stdio/HTTP) + `replay-corpus.mjs` (**6/6** fixtures CDP+BiDi) |

| Workspace & Performance Metric (Linux `x86_64`) | Measured |
|---|---|
| Workspace test & bench suite | `939` `test` blocks · `91` `blood bench` functions · **`0` Bandage findings, `0` complexity warnings & `0` `blood lint` warnings (`0.0%` dup, `290` files)** · `18/18` `audit-safety` PASS |
| Cold CLI startup | `~2.1 ms` |
| HTML5 parse (`html5lib`) / CSS parse (1,000 rules) | `125.6 MB/s` · `0.77 ms` |
| Paint `DisplayList` (1,500 blocks) / Typography drift | `75.1 µs` · `<0.02 px` layout-vs-paint drift (`100%` repeat-pass `GlyphCache` hit) |
| Direct tiled compositor (`64×64` `TileCache` + Wayland `wl_shm`) | `0.90–1.34 ms` hot frame (`748–1,112 FPS`) · `64 µs` dirty-rect hover · `dom10k` layout **~3.6×** faster in Wave 2 |
| Dynamic link surface (`ldd`) | `libc.so.6` + `libm.so.6` only across `vixen`, `vixen-tab`, `vixen-net` |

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

`workspace.blood` pins Blood **`0.0.28`** natively via `toolchain` (install via the [Blood installer](https://github.com/anomalyco/blood/releases) or `blood toolchain install 0.0.28`). `scripts/dev.sh` delegates workspace tasks to pure-Blood `tools/dev`:

```sh
./scripts/dev.sh fetch   # fetch locked Blood packages (package.lock)
./scripts/dev.sh verify  # full check, lint, test, release build, and CLI smoke gate
```

For fast inner-loop Blood iteration:

```sh
./scripts/dev.sh test-fast                                    # pure caps:[] packages on Blood's VM lane
./scripts/dev.sh test-focused pkg/css/style_tests.blood -k 'cascades specificity'
./scripts/dev.sh audit-safety                                 # verify 0 unsafe / 0 extern / capability ceilings
./scripts/dev.sh quality                                      # run bandage against bandage.toml + baseline
./scripts/dev.sh build-dev vixen-tab                          # rebuild one dev worker (omit target for all three)
./scripts/dev.sh smoke                                        # CLI smoke checks on existing .tmp/ binaries
node scripts/bidi-e2e.mjs ./.tmp/vixen                        # live WebDriver BiDi E2E (7 scenarios)
node scripts/bloodwright-e2e.mjs ./.tmp/vixen                 # live Bloodwright CDP + 18-tool MCP E2E
blood bench                                                   # run statistical blood bench suite
```

Common CLI modes once built (`.tmp/vixen`, `.tmp/vixen-net`, `.tmp/vixen-tab`):

```sh
.tmp/vixen https://example.com                       # native desktop window
.tmp/vixen --isolated text corpus/script.html        # render inside caps:[.Stdio] vixen-tab
.tmp/vixen --processes                               # multi-process isolation + sandbox/SHM diagnostics
.tmp/vixen --extract markdown corpus/article.html    # AI-ready Markdown / a11y / json / audit
.tmp/vixen --mcp                                     # stdio MCP 2025-11-25 server (18 live browser tools)
.tmp/vixen serve --cdp --port 9222                   # Chrome DevTools Protocol server
.tmp/vixen serve --bidi --port 4444                  # WebDriver BiDi server
.tmp/vixen --dump text corpus/article.html           # headless deterministic layout dump
.tmp/vixen --paint vixen://canvas-demo               # flat GPU DisplayList JSON
.tmp/vixen --conformance                             # 433-case 6-suite scoreboard
.tmp/vixen --js '[1,2,3,4].map(x => x*x)'            # run standalone blood-js ES2025 VM directly
```

### Bloodwright over CDP

When [Bloodwright](https://github.com/raihankhan-rk/bloodwright) launches Vixen, pass `engine: 'blood'` and `executablePath` pointing to the Vixen binary. For the CLI, set `BLOODWRIGHT_BROWSER_PATH` to the binary and pass `--engine blood` to `open`. Bloodwright's `auto` mode treats a binary named `vixen` as Chromium and passes unsupported flags. To attach to `vixen serve --cdp`, set `cdpUrl: 'http://127.0.0.1:9222'` (CLI: `--cdp-url http://127.0.0.1:9222`).

---

## Documentation

- [`docs/`](docs/) — In-repo documentation site built with [Bloody](https://bloodydocs.com) (`cd docs && bloody dev` / `bloody check --strict` / `bloody build`).

- [`ARCHITECTURE.md`](ARCHITECTURE.md) — Blood-native design principles, 4-tier ecosystem, `bandage.toml` boundaries, multi-process binary IPC, flat-arena rendering & typography pipeline, workspace map, and Blood alignment matrix.
- [`ROADMAP.md`](ROADMAP.md) — shipped history (`v0.1`–`v0.14.0` + Waves 1–4) and daily-driver parity roadmap.
- [`BLOOD_PORT.md`](BLOOD_PORT.md) — historical record of the `v0.0.19` Rust+Rune → 100% Blood migration.

---

## License

MIT