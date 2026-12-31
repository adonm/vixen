[![BloodPkg](https://bloodpkg.org/badge/adonm/vixen.svg)](https://bloodpkg.org/pkg/adonm/vixen/)

<p align="center">
  <img src="assets/vixen.svg" width="84" height="84" alt="Vixen logo" />
</p>

<h1 align="center">Vixen</h1>

<p align="center">
  A minimal, zero-<code>unsafe</code>, capability-gated web browser written <strong>100% in <a href="https://github.com/anomalyco/blood">Blood</a></strong>.<br/>
  Thin 3-binary multi-process browser shell (<code>39.5k</code> LOC across <code>5</code> workspace packages) powered by standalone <a href="https://github.com/adonm/blood-web"><code>adonm/blood-web</code></a> (<code>298.6k</code> LOC, <code>12</code> engine packages) and <a href="https://github.com/adonm/blood-js"><code>adonm/blood-js</code></a> · Links solely against <code>libc</code> and <code>libm</code> on Linux.
</p>

> **Pre-alpha (`v0.14.0` + Wave 4 / engine split on `main`, Blood `0.0.28`):** `0.x` tracks active web-conformance, performance, and Blood-alignment waves (`1.0.0` is reserved for daily-driver parity). Blood's `pkg/tls` and `pkg/http` are unaudited — treat Vixen as an experimental reading-web browser, not for sensitive accounts.

---

## Design Principles

1. **Zero `unsafe` in the web engine:** All `12` pure-Blood engine packages in standalone [`adonm/blood-web`](https://github.com/adonm/blood-web), both worker binaries (`bin/vixen-tab`, `bin/vixen-net`), `pkg/conformance`, `pkg/net-ipc`, [`adonm/blood-http-cache`](https://github.com/adonm/blood-http-cache), and [`adonm/blood-js`](https://github.com/adonm/blood-js) (`web_js`, `wasm_js`) contain zero `unsafe` and zero `extern`/`ffi`. Native windowing FFI is isolated strictly to the outer desktop host in `app/` (`ui` and `wayland_shm`).
2. **Compile-time + kernel capability isolation:** Side effects flow through Blood's `service` / `layer` / `needs` / `fails` system, per-package `caps` manifests, root `workspace.blood` transitive `Grant`s, and `bandage.toml` architectural boundaries. `vixen-tab` declares `caps: [.Stdio]` **only** at compile time and runs under Linux `PR_SET_NO_NEW_PRIVS` + Landlock ABI v6 deny-all + seccomp-BPF at runtime.
3. **Flat arenas, zero pointer cycles, linear resources:** DOM (`NodeId`), CSS (`Tree`), Layout (`DisplayDoc`, `FragmentTree`), Paint (`DisplayList`), and JS (`Heap` `ObjId`/`StrId`/`FnId`) live in contiguous typed `Vec`s addressed by `@derive(Copy)` `u32` handles, with `27` `linear` types (`TabProc`, `NetProc`, `ProcessSupervisor`, `NetBroker`, `IdbStore`, `GpuTileAtlas`, `WaylandSurface`, `GpuSurface`, `GpuTextureLease`, `ShmRing`, `BlobLease`, `SandboxGuard`, `BrowserDb`, `DiskHttpCache`, `CdpSession`, `BidiSession`, `ClientConn`, etc.) enforcing deterministic cleanup.
4. **Minimal native footprint, Blood-first ecosystem:** Pure-Blood HTML5, CSS, Layout, ES2025/Wasm VM, HTTP/2 + WS/SSE broker, OpenType/CFF/COLR rasterizer, WOFF1/2 decoder, GPU tile-atlas foundation (`pkg/gpu` + `pkg/shader`), and Wayland `wl_shm` tiled compositor — built on official Blood `.Blood` packages and standalone `adonm/blood-*` crates with zero HarfBuzz, FreeType, Skia, or libwayland link dependencies.
5. **Deterministic offline verification + lean binaries:** Unit tests swap live I/O for `Net.Offline`, `http.Client.Stub`, `MemFs`, and `Clock.Fixed` via `provide {}` (and run pure packages on Blood's VM lane with `BLOOD_TEST_VM=1`), while `app/` routes offline CLI paths through closed-channel `IpcHttpClient` to avoid duplicate service monomorphizations.

---

## Architecture

<p align="center">
  <img src="assets/diagrams/ecosystem-tiers.svg" alt="3-Tier Zero-Unsafe Blood Browser Stack" />
</p>

<p align="center">
  <img src="assets/diagrams/multiprocess-isolation.svg" alt="Vixen Multi-Process Capability-Enforced Site Isolation" />
</p>

See [`ARCHITECTURE.md`](ARCHITECTURE.md) for the Blood-native design principles, 4-tier ecosystem (`blood-web`, `blood-js`, `blood-http-cache`, `blood-woff`, `blood-font-raster`, `blood-wayland-shm`), `bandage.toml` layer boundaries, binary IPC (`VNB\x01`/`VTB\x01`, `ShmRing`, `BlobRef`), flat-arena rendering & typography pipeline, and Blood alignment matrix.

---

## Conformance & Verification (`main` / Wave 4)

<p align="center">
  <img src="assets/diagrams/conformance-overview.svg" alt="Vixen Official Spec Conformance Scoreboard" />
</p>

| Suite | Result | Highlights |
|---|---|---|
| Built-in Conformance (`--conformance`) | **433 / 433 (100%)** | WHATWG URL, HTML5, CSS3, Layout, ECMA-262, Web APIs, Kernel Sandbox & SHM IPC |
| Official `html5lib-tests` (57 `.dat`) | **1,792 / 1,792 (100.0%)** | Full tree builder & adoption agency at `125.6 MB/s` (in `blood-web`) |
| Official WPT URL (`urltestdata.json`) | **987 / 987 (100.0%)** | Full WHATWG URL standard (in `blood-web`) |
| Official WPT Expanded (`1,145` files) | **1,136+ / 1,145 (99.2%+)** · **79,543+ / 79,552 (100.0%)** subtests | `100%` on `backgrounds`, `display`, `sizing`, `transforms`, `variables`, `url/core`, `url/searchparams`, `fetch/headers`, `dom/ranges`, `html/atob`, `html/tabular-data` |
| Official WPT Round 2 (`2,280` files) | **2,245+ / 2,280 (98.5%+)** · **59,648+ / 59,756 (99.8%+)** subtests | Wave 4 unified CSS engine + DOM/Fetch/Streams/Encoding (`0` regressions) |
| Official WPT Round 3 SPA Corpus (`1,818` files, 17 suites) | **967 / 1,818 (53.2%)** · **22,566 / 24,429 (92.4%)** subtests | `eventsource` **40/40 (100%)**, `indexeddb` **84/90 (93.3%)**, `webstorage` **37/45 (82.2%)**, `websockets` **62/80 (77.5%)**, `selection` **54/80 (98.5% subtests)**, `canvas` **67/110**, `css-grid` **42/69**, `html-forms` **132/220**, `css-anchor-position` **92/160** |
| Official WPT Real-Testharness CI Canary | **42 / 42 (100%)** · **2,232 / 2,232** subtests | Gated in `adonm/blood-web` CI |
| Official TC39 Test262 (`adonm/blood-js`) | **100%** across 8 suites | `es2025-core`, `Temporal`, `intl402`, `annexB`, `module-code`, `atomics-sab`, `shadow-realm`, `hashbang` |
| Bloodwright CDP + WebDriver BiDi + Replay Corpus | **100% PASS** | `bloodwright-e2e.mjs` (**4/4** SPAs + 18-tool MCP stdio/HTTP) · `bidi-e2e.mjs` (**7/7**) · `replay-corpus.mjs` (**6/6** fixtures CDP+BiDi) |
| Shell & engine quality gates | `136` shell tests (`vixen`) + `741` engine tests (`blood-web`) | **`0` Bandage findings (`0.0%` dup) & `0` `blood lint` warnings** across both repos |

---

## Install (Linux & macOS)

Vixen ships self-contained prebuilt binaries (`vixen`, `vixen-net`, `vixen-tab`, plus Linux desktop integration / macOS `Vixen.app` launcher) on [GitHub Releases](https://github.com/adonm/vixen/releases):

```sh
curl -fsSL https://raw.githubusercontent.com/adonm/vixen/main/scripts/install.sh | sh
```

- **Pin a release:** `curl -fsSL .../install.sh | sh -s -- --version v0.14.0`
- **Verify SHA-256 only:** every install verifies `SHA256SUMS-<target>.txt` automatically before unpacking.
- **Uninstall cleanly:** `curl -fsSL .../install.sh | sh -s -- uninstall`
- **Linux AppImage:** download `Vixen-x86_64.AppImage` or `Vixen-aarch64.AppImage` from Releases, `chmod +x`, and run.

---

## Quick Start (Build from Source)

`workspace.blood` pins Blood **`0.0.28`** natively via `toolchain` (install via the [Blood installer](https://github.com/anomalyco/blood/releases) or `blood toolchain install 0.0.28`). `./scripts/dev.sh` drives local verification, builds, and packaging:

```sh
./scripts/dev.sh setup-os-deps                                # Linux (apt) or macOS (brew)
./scripts/dev.sh fetch                                        # fetch locked packages (incl. blood-web & blood-js)
./scripts/dev.sh verify                                       # check, lint, bandage, test, release build, smoke
```

Fast daily dev loop:

```sh
./scripts/dev.sh test-focused pkg/conformance                 # VM lane for pure tests
./scripts/dev.sh test pkg/net-ipc bin/vixen-tab bin/vixen-net # native shell/worker tests
./scripts/dev.sh quality                                      # bandage architectural & quality gate
./scripts/dev.sh build-dev                                    # fast --dev build of all 3 binaries
./scripts/dev.sh smoke                                        # CLI, conformance, screenshot, MCP & multi-process checks
```

Common CLI & headless commands:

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