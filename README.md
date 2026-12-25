# Vixen

A minimal, zero-`unsafe`, capability-gated web browser written **100% in [Blood](https://github.com/anomalyco/blood)** — built as a thin **4-package, 3-binary** (`21.8k` LOC) multi-process shell on top of a crisp **2-Tier Apache-2.0 Blood ecosystem** (Tier 1 standalone leaf crates `blood-woff`, `blood-font-raster@v0.2.0`, `blood-wayland-shm@v0.3.0`; Tier 2 unified 10-package [`adonm/blood-web@v0.10.0`](https://github.com/adonm/blood-web)), from HTML5 parsing, CSS cascade / `@layer` / `@scope` / `@container` / `@function` / nesting, flat-arena layout, pure-Blood OpenType rasterization, rich CSS gradients/box-shadows/styled borders, Shadow DOM, Observers, Custom Elements v1, WebCrypto, WHATWG Streams, `URLPattern`, and a Nova-style handle-indexed ES2025 JS VM all the way up to live HTTPS (`pkg/http`) and a native Wayland `wl_shm` / GPU desktop UI.

> **Status (`0.10.0` on Blood `0.0.22` via [Thorn](https://github.com/anomalyco/thorn)):** 4-package thin workspace (`app`, `bin/vixen-net`, `bin/vixen-tab`, `pkg/conformance`; `21.8k` LOC) on **2-Tier `adonm/blood-web@v0.10.0` + `blood-wayland-shm@v0.3.0`** (**68/68** workspace tests; **0** lint findings across `pkg bin app`; **430/430 = 100%** built-in 6-suite conformance; **987/987 = 100.0%** official WPT URL `urltestdata.json`; **1,792/1,792 = 100.0%** official `html5lib-tests` across all 57 `.dat` files at `125.6 MB/s`; **227/227 = 100.0%** official WPT `css/` with `679/679` subtests in `0.16s`; **165/169 = 97.6%** official WPT `dom/` with `11,168/11,172 = 99.96%` subtests in `0.34s`; **1,117/1,145 = 97.6%** official WPT Expanded files and **88,036/88,069 = 99.96%** subtests — `css-backgrounds` `37/37 = 100%`, `css-display` `5/5 = 100%`, `css-sizing` `29/29 = 100%`, `css-transforms` `30/30 = 100%`, `css-variables` `65/65 = 100%`, `css-values` `245/251 = 97.6%` / `99.9%` subtests, `css-grid` `78/80 = 97.5%` / `99.9%` subtests, `css-flexbox` `357/368 = 97.0%` / `99.8%` subtests, `dom/ranges` `64/65 = 98.5%` / `99.996%` subtests; **1,091/2,280 = 47.9%** files (+652 vs `v0.9.0`) & **42,777/57,458 = 74.4%** subtests (+32,132 vs `v0.9.0`) on official WPT Round 2 — **2,600/3,821 = 68.0%** files and **142,660/157,378 = 90.6%** subtests across all **3,821** official WPT files; **2,415/2,415 = 100.0%** TC39 Test262-2k, **10,491/10,500 = 99.91%** Test262-10k, **24,985/25,000 = 99.94%** Test262-25k, **40,812/40,839 = 99.934%** Test262-full non-Intl/non-AnnexB ES2025). Adds **CSS Nesting (`98.5%`), CSS Position (`95.3%`), CSS Cascade `@layer`/`@scope`/`@import` (`86.2%`), Container Queries (`83.5%`), CSS Tables (`83.0%`), Shadow DOM & Slots (`94.9%`), `IntersectionObserver` & `ResizeObserver`, `ElementInternals` & `moveBefore`, WHATWG Streams (`92–100%`), `Fetch` Request/Response (`96–99.5%`), `URLPattern` (`100%`), `structuredClone`, WebCrypto SubtleCrypto (`70.0%`), and Thorn-locked reproducible builds**, alongside **rich CSS BGRA8 rendering**, **`6.6×` cumulative sustained JS VM speedup**, and **compile-time capability-enforced multi-process site isolation** (`vixen` UI coordinator, `vixen-net` network daemon, and `caps: [.Stdio]`-only `vixen-tab` renderers). Compiles on Linux linked solely against `libc` and `libm`.
>
> **Versioning (`0.x` pre-1.0):** `0.x` tracks active web-conformance and performance sprints (`vixen --version` reports `0.10.0`).
> `1.0.0` is reserved for current-day Firefox-class daily-driver capabilities.

> **Pre-alpha note:** Blood itself is pre-1.0 (`v0.0.22`), and Blood's `pkg/tls` / `pkg/http` stack is unaudited. Treat Vixen as an experimental reading-web browser, not a hardened daily driver for sensitive accounts.

## Conformance & Performance (`v0.10.0` · Blood `0.0.22`)

### Conformance Scoreboard

| Suite | Result | Notes |
|---|---|---|
| Built-in 6-suite Conformance (`--conformance`) | **430 / 430 (100%)** | WHATWG URL, HTML5, CSS3, Layout, ECMA-262, Web APIs + IPC |
| Official WPT URL (`urltestdata.json`) | **987 / 987 (100.0%)** | Full WHATWG URL standard |
| Official `html5lib-tests` (all 57 `.dat` files) | **1,792 / 1,792 (100.0%)** | Full tree construction & adoption agency at `125.6 MB/s` (`blood-web@v0.10.0`) |
| Official WPT `css/` | **227 / 227 (100.0%)** | `679 / 679` subtests in `0.16s` |
| Official WPT `dom/` | **165 / 169 (97.6%)** | `11,168 / 11,172` (**99.96%**) subtests in `0.34s` |
| Official WPT Expanded (`1,145` files) | **1,117 / 1,145 (97.6%)** files · **88,036 / 88,069 (99.96%)** subtests | `css-backgrounds` `37/37` (**100%**), `css-display` `5/5` (**100%**), `css-sizing` `29/29` (**100%**), `css-transforms` `30/30` (**100%**), `css-variables` `65/65` (**100%**), `css-values` `245/251` (**97.6%** / **99.9%** subtests), `css-grid` `78/80` (**97.5%** / **99.9%** subtests), `css-flexbox` `357/368` (**97.0%** / **99.8%** subtests), `dom/ranges` `64/65` (**98.5%** / **99.996%** subtests), `encoding` `40/41` (**97.6%** / **99.99%** subtests), `dom/abort` `6/6` (**100%**), `dom/collections` `4/4` (**100%**), `dom/traversal` `6/6` (**100%**), `fetch/headers` `10/10` (**100%**), `url/core` `9/9` (**100%**), `url/searchparams` `12/12` (**100%**) |
| Official WPT Round 2 (`2,280` files) | **1,091 / 2,280 (47.9%)** files · **42,777 / 57,458 (74.4%)** subtests | Modern CSS `548/1,128` (`71.5%` subtests: `css-nesting` `98.5%`, `css-position` `95.3%`, `css-cascade` `86.2%`, `css-container-queries` `83.5%`, `css-tables` `83.0%`), DOM/WebComp `340/880` (`80.0%` subtests: `shadow-dom` `94.9%`, `html/innertext` `76.6%`, `dom/nodes` `74.0%`, `custom-elements` `64.6%`), Web APIs `203/272` (`71.7%` subtests: `timers`/`microtasks`/`urlpattern`/`streams/piping` `100%`, `streams/readable-byte` `99.6%`, `streams/writable` `99.5%`, `fetch/request` `99.5%`, `webcrypto` `70.0%`) (**2,600 / 3,821 = 68.0%** files & **142,660 / 157,378 = 90.6%** subtests across all **3,821** official WPT files) |
| Official TC39 Test262 (`2k` / `10k` / `25k` / `full`) | **2,415 / 2,415 (100.0%)** · **10,491 / 10,500 (99.91%)** · **24,985 / 25,000 (99.94%)** · **40,812 / 40,839 (99.934%)** | Bytecode VM with Shapes/ICs, ES2025 built-ins (`full`: non-Intl/non-AnnexB ES2025 via `blood-web@v0.10.0`) |

### Performance & Build Footprint

| Metric | Measured (`v0.10.0` · Blood `0.0.22`) |
|---|---|
| Cold CLI startup | `~2.1 ms` |
| HTML5 parsing (`html5lib`) | `125.6 MB/s` |
| CSS stylesheet parse (1,000 rules) | `0.77 ms` (`2.27×` vs `v0.6.0`) |
| Paint `DisplayList` build (1,500 blocks) | `75.1 µs` (`2.41×` vs `v0.6.0`) |
| JS VM sustained throughput | `6.6×` cumulative speedup vs `v0.6.0` (`47.2×` `Map`/`Set`, `3.43×` `JSON`) |
| `1220x820` Wayland SHM hot frame | `0.90–1.34 ms` (`748–1,112 FPS`); `~78 µs` fullscreen linear gradient |
| Dirty-rect hover repaint | `64 µs` |
| Warm daemon type-check (`BLOOD_DAEMON=1`) | `140 ms` |
| CI peak build RSS (`--opt 2 --lto off`, `BLOOD_JOBS=2`) | `4.71 GiB` warm / `7.51 GiB` cold |

## 2-Tier Ecosystem Architecture

Vixen sits as **Tier 3** (a thin multi-process desktop shell) on top of two clean zero-`unsafe` Apache-2.0 Blood package tiers, with side effects flowing explicitly through Blood `service` / `layer` / `needs` / `fails`:

```text
  Tier 1 — Standalone Leaf Platform Crates (zero web-engine coupling)
  ├── adonm/blood-woff              Pure-Blood WOFF1 / WOFF2 webfont container decoder
  ├── adonm/blood-font-raster@v0.2.0 Pure-Blood OpenType/TrueType shaping, metrics & alpha rasterizer
  └── adonm/blood-wayland-shm@v0.3.0 Native Wayland wl_shm host, SIMD compositor & rich CSS primitives

  Tier 2 — Unified Web-Platform Engine Workspace (adonm/blood-web@v0.10.0, 10 packages)
  ├── pkg/web-cap      WHATWG Url (987/987 WPT), Net/AssetNet services, decompression, PermissionPolicy
  ├── pkg/html         Flat Arena (NodeId(u32)), HTML5 tokenizer & tree builder (1,792/1,792 html5lib)
  ├── pkg/css          Selectors L4, Color 4/5, @layer/@scope/@container/@supports/@function, nesting, cascade
  ├── pkg/layout       DisplayDoc: BFC, Flexbox (99.8% subtests), 2D Grid (99.9%), positioning (95.3%), tables (83.0%)
  ├── pkg/js           ES2025 bytecode VM (99.934% Test262-full), Shadow DOM, Observers, Custom Elements v1, Streams, WebCrypto, Fetch, URLPattern, DOM/CSSOM
  ├── pkg/paint        DisplayList (gradients, box-shadows, styled borders, outlines, transforms, SVG)
  ├── pkg/webidl       WebIDL parser, Blood binding generator, 12 embedded WHATWG core specs
  ├── pkg/web-storage  RFC 6265bis CookieJar, bsqlite BrowserDb, HTML <form> submission, TOML settings
  ├── pkg/browser-ipc  Zero-cap (caps: []) length-prefixed JSON IPC & strict origin site isolation
  └── pkg/browser      Pure multi-tab headless engine, history, subresources, view-source:, PDF viewer

  Tier 3 — Thin Multi-Process Desktop Shell (adonm/vixen, 4 packages / 3 binaries, 21.8k LOC)
  ├── app/             vixen coordinator + ProcessSupervisor + IpcHttpClient + rich render compositor + CLI
  ├── bin/vixen-net    Isolated network/cookie/cache daemon (zero UI/JS/DOM/Paint/FFI)
  ├── bin/vixen-tab    Compile-time sandboxed renderer (caps: [.Stdio] ONLY — zero .Net/.Fs/.Env/FFI)
  └── pkg/conformance  430-case 6-suite built-in conformance scoreboard (--conformance)
```

## Install (Linux, macOS & Windows)

### Linux (`x86_64` / `aarch64`) & macOS (`arm64`)

Install the latest tagged release into `~/.local/share/vixen` (atomic versioned layout, `~/.local/bin/vixen` symlink, desktop launcher / `~/Applications/Vixen.app`, SHA-256 verified):

```sh
curl -fsSL https://github.com/adonm/vixen/releases/latest/download/install.sh | sh
```

Pin a specific release or uninstall cleanly (preserving any user data under `~/.local/share/vixen`):

```sh
# Pin a tagged release
curl -fsSL https://github.com/adonm/vixen/releases/latest/download/install.sh | VIXEN_VERSION=v0.10.0 sh

# Uninstall
curl -fsSL https://github.com/adonm/vixen/releases/latest/download/install.sh | sh -s -- uninstall
```

### Windows (`x86_64`)

Per-user, zero-UAC install into `%LOCALAPPDATA%\Programs\Vixen` (versioned junction, user `PATH`, Start Menu shortcut, SHA-256 verified):

```powershell
# Install latest release
irm https://github.com/adonm/vixen/releases/latest/download/install.ps1 | iex

# Pin a tagged release
$env:VIXEN_VERSION = "v0.10.0"; irm https://github.com/adonm/vixen/releases/latest/download/install.ps1 | iex

# Uninstall (preserves user data)
& ([scriptblock]::Create((irm https://github.com/adonm/vixen/releases/latest/download/install.ps1))) -Uninstall
```

Every tagged `v*` release publishes binaries for all 4 targets (`linux-x86_64`, `linux-aarch64`, `macos-arm64`, native `windows-x86_64`), portable Linux AppImages (`Vixen-<tag>-linux-{x86_64,aarch64}.AppImage`), `SHA256SUMS.txt`, and Sigstore GitHub build provenance attestations (`gh attestation verify <asset> --repo adonm/vixen`).

## Prerequisites & Toolchain

The Blood compiler (`0.0.22`, SHA-256 verified in [`thorn.lock`](thorn.lock)) is managed by **[Thorn](https://github.com/anomalyco/thorn)** via [`project.js`](project.js) and [`thorn/blood.js`](thorn/blood.js), with dev & CI tasks in [`scripts/dev.sh`](scripts/dev.sh) shared identically between local dev and GitHub Actions:

```sh
thorn install                       # installs locked blood 0.0.22
thorn run -- ./scripts/dev.sh fetch # fetches locked Blood packages (blood pkg fetch)
```

## Quickstart

```sh
# Fetch locked Blood packages (2-Tier blood-web@v0.10.0 + leaf crates + Blood stdlib)
thorn run -- ./scripts/dev.sh fetch

# Type-check, lint (0 findings), and run workspace tests (68/68)
thorn run -- ./scripts/dev.sh check
thorn run -- ./scripts/dev.sh lint
thorn run -- ./scripts/dev.sh test

# Build all 3 native Blood binaries (.tmp/vixen, .tmp/vixen-net, .tmp/vixen-tab)
thorn run -- ./scripts/dev.sh build

# Launch the native desktop browser window (starts on vixen://welcome)
.tmp/vixen
.tmp/vixen corpus/article.html
.tmp/vixen https://example.com

# Run live multi-process site-isolation diagnostics & isolated navigation
.tmp/vixen --processes
.tmp/vixen --processes json
.tmp/vixen --isolated text corpus/script.html
.tmp/vixen --isolated paint vixen://canvas-demo

# Headless deterministic layout dumps (no display server required)
.tmp/vixen --dump text corpus/article.html
.tmp/vixen --dump json corpus/article.html
.tmp/vixen --dump text vixen://script-demo
.tmp/vixen --paint vixen://canvas-demo

# Run the live 6-suite conformance scoreboard (430 cases)
.tmp/vixen --conformance
.tmp/vixen --conformance json

# Emit the flat GPU DisplayList JSON or generate WebIDL Blood bindings
.tmp/vixen --paint corpus/article.html
.tmp/vixen --webidl

# Run Vixen's zero-unsafe, handle-indexed Blood bytecode JS VM directly
.tmp/vixen --js 'const a = [1,2,3,4]; a.map(x => x * x).reduce((s, v) => s + v, 0)'

# Build & install local Linux AppImage (~/Applications/Vixen.AppImage)
thorn run -- ./scripts/dev.sh install-appimage

# Full local verification gate
thorn run -- ./scripts/dev.sh verify
```

## Workspace Layout (`21.8k` LOC)

This repository is a thin **4-package, 3-binary** browser shell consuming Tier-1 leaf crates and Tier-2 `adonm/blood-web@v0.10.0`:

| Path | Namespace | Role | External Dependencies |
|---|---|---|---|
| `app/` | `vixen` | UI coordinator + `ProcessSupervisor` (`std.sys.PipeChild`) + `IpcHttpClient` true multi-process network isolation, `LiveNet` + `pkg/image`, `wayland_shm@v0.3.0` Linux host + rich CSS gradient/box-shadow/border compositor, `pkg/ui` GPU chrome, Canvas2D/SVG/form UI, CLI (`--processes`, `--isolated`, `--dump`, `--paint`, `--webidl`, `--conformance`, `--js`, `--js-file`, `--screenshot`) | All 10 `blood-web@v0.10.0` packages + `font_raster@v0.2.0` + `wayland_shm@v0.3.0` |
| `bin/vixen-net` | `vixen_net` | Isolated network/cookie/cache service (`caps: [.Clock, .Fs, .Net, .Process, .Random, .Scheduler, .Stdio]`, zero UI/JS/DOM/Paint/FFI) | `blood-web@v0.10.0` (`web_cap`, `browser_ipc`, `web_storage`) |
| `bin/vixen-tab` | `vixen_tab` | **Compile-time sandboxed per-origin renderer (`caps: [.Stdio]` ONLY — zero `.Net`/`.Fs`/`.Process`/`.Env`/FFI)** running HTML5/DOM/JS/CSS/Layout/Paint + bidirectional `IpcTabFetch` | `blood-web@v0.10.0` (`web_cap`, `html`, `css`, `layout`, `js`, `paint`, `browser_ipc`) |
| `pkg/conformance` | `vixen.conformance` | 430-case 6-suite scoreboard (`WHATWG URL`, `HTML5`, `CSS3`, `Layout`, `ECMA-262`, `Web APIs` incl. IPC, site isolation & real-site regressions; `--conformance`, `vixen://conformance`) | `blood-web@v0.10.0` (`web_cap`, `html`, `css`, `layout`, `js`, `browser_ipc`) |

## Ecosystem Packages (2-Tier Architecture)

### Tier 1 — Standalone Leaf Platform Crates

| Repository & Tag | Package / Namespace | Role |
|---|---|---|
| [`adonm/blood-woff`](https://github.com/adonm/blood-woff) | `woff` | Pure-Blood WOFF1 / WOFF2 webfont container decoder (locked `v0.1.1` via `blood-font-raster`) |
| [`adonm/blood-font-raster@v0.2.0`](https://github.com/adonm/blood-font-raster) | `font_raster` | Pure-Blood OpenType/TrueType font parser, shaping, metrics & alpha glyph rasterizer |
| [`adonm/blood-wayland-shm@v0.3.0`](https://github.com/adonm/blood-wayland-shm) | `wayland_shm` | Native Linux Wayland `wl_shm` + `xkbcommon` `dlopen` window host, dirty-rect SIMD BGRA8 compositor & zero-alloc CSS linear/radial gradients, analytical SDF box-shadows, per-corner rounded rects, and styled borders (`0.90–1.34ms` hot frame, `64 µs` hover) |

### Tier 2 — Unified Web Engine Workspace ([`adonm/blood-web@v0.10.0`](https://github.com/adonm/blood-web))

All 10 coupled web-platform engine packages live in one atomic single-tag workspace (`https://github.com/adonm/blood-web.git`, `tag: "v0.10.0"`):

| Subpath | Package / Namespace | Role |
|---|---|---|
| `pkg/html` | `html` | Flat-arena DOM (`NodeId(u32)`), HTML5 tokenizer & tree builder (**1,792/1,792** `html5lib` at `125.6 MB/s`), adoption agency, 100+ entities, `query_selector_all` |
| `pkg/css` | `css` | CSS Selectors L4 (`:has`/`:is`/`:where`/`:not`/`:nth-child`), CSS Color 4/5, `@layer`, `@supports`, `@function`, `--var`, `calc()`/`clamp()`, `@media`, specificity cascade (**227/227** WPT `css/`) |
| `pkg/layout` | `layout` | Pure `DisplayDoc` engine: BFC margin collapsing, Flexbox (**99.8%** WPT subtests), 2D CSS Grid (**99.9%** WPT subtests), intrinsic sizing, positioning, floats, tables |
| `pkg/paint` | `paint` | Flat GPU `DisplayList` (`FillRect`, `BorderRect`, `LinearGradientRect`, `RadialGradientRect`, `BoxShadow`, `StyledBorderRect`, `OutlineRect`, `PushTransform`/`PopTransform`, `Text`, `Rule`, `Image`, `Svg`, `CanvasDraw`, `PushClip`/`PushOpacity`) + SVG RGBA8 rasterizer |
| `pkg/webidl` | `webidl` | WebIDL parser, Blood binding generator (`--webidl`, `vixen://webidl`), 12 embedded WHATWG core interfaces |
| `pkg/web-cap` | `web_cap` | WHATWG `Url` (**987/987** WPT), `Error`, `service Net` & `AssetNet`, gzip/deflate/zstd decompression, `PermissionPolicy` + audit log |
| `pkg/web-storage` | `web_storage` | RFC 6265bis `CookieJar`, `bsqlite` `BrowserDb` (`localStorage`/history/cookies), HTML `<form>` extraction + `GET`/`POST` submission |
| `pkg/browser-ipc` | `browser_ipc` | Zero-capability (`caps: []`) length-prefixed JSON IPC codec (`NetReq`/`NetResp`, `TabReq`/`TabResp`, `SubFetchReq`/`SubFetchResp`), strict `site_key_for_url` origin isolation & `ProcessTable` |
| `pkg/js` | `js` | Pure-Blood bytecode ES2025 JS VM (**99.934%** Test262-full, **99.94%** Test262-25k, **99.96%** WPT `dom/` subtests, `6.6×` cumulative sustained speedup), Shapes/ICs, `TypedArray`/`DataView`, `BigInt`, `Proxy`/`Reflect`, WHATWG DOM/Ranges, Web Animations, CSS Transitions, Custom Elements v1, `FontFace`, `fetch()`, `MutationObserver`, `Canvas2D` |
| `pkg/browser` | `browser` | Pure multi-tab browser `State`, history, external CSS/JS subresource planner, `BrowserJsFetch`, `MediaContext`, `FontMetricsSpec`, per-origin `localStorage`, forms, `DisplayList`, `ProcessTable`, `view-source:`, PDF viewer |

## Binary Footprint

Measured on Linux `x86_64` with Blood `0.0.22`:

| Build | Stripped binary size | Dynamic libraries (`ldd`) |
|---|---|---|
| Earlier Rust + Rune prototype (`archive/rust-rune-prototype`) | ~25 MB | `libc`, `libm`, `libgcc_s` |
| Blood `v0.2.0` initial full port | 3.06 MB (2.91 MiB) | `libc.so.6`, `libm.so.6` only |
| Blood `v0.5.0` (Multi-Process Site Isolation + Pure-Blood OpenType + Native Wayland `wl_shm`) | `vixen` 16 MB · `vixen-tab` 4.4 MB (`caps: [.Stdio]`) · `vixen-net` 2.2 MB · AppImage 11.2 MB | `libc.so.6`, `libm.so.6` only (zero HarfBuzz/FreeType/Wayland link deps) |
| Vixen `v0.6.0` (Blood `0.0.21`, 13 standalone `blood-*` packages, 99.74% Test262-25k, 94.1% WPT Expanded) | `vixen` 26 MB · `vixen-tab` 12 MB (`caps: [.Stdio]`) · `vixen-net` 7.4 MB · AppImage 19 MB | `libc.so.6`, `libm.so.6` only (zero HarfBuzz/FreeType/Wayland link deps) |
| Vixen `v0.7.0` (Blood `0.0.21`, 2-Tier `blood-web@v0.7.3` + `wayland-shm@v0.3.0` rich CSS rendering, 100% html5lib, 99.67% Test262-full, 90.3% / 99.2% WPT Expanded) | `vixen` 26 MB · `vixen-tab` 12 MB (`caps: [.Stdio]`) · `vixen-net` 7.2 MB · AppImage 19 MB | `libc.so.6`, `libm.so.6` only (zero HarfBuzz/FreeType/Wayland link deps) |
| Vixen `v0.8.0` (Blood `0.0.22`, 2-Tier `blood-web@v0.8.0` + `IpcHttpClient` multi-process network isolation, 99.934% Test262-full, 95.5% / 99.8% WPT Expanded, `<7.5 GiB` CI RSS) | `vixen` 25 MB · `vixen-tab` 12 MB (`caps: [.Stdio]`) · `vixen-net` 7.2 MB · AppImage 19 MB | `libc.so.6`, `libm.so.6` only (zero HarfBuzz/FreeType/Wayland link deps) |
| Vixen `v0.9.0` (Blood `0.0.22`, 2-Tier `blood-web@v0.9.0`, Web Animations, CSS Transitions, Custom Elements v1, CSS `@function`, `FontFace`, 97.6% / 99.96% WPT Expanded, 51.0% / 83.6% across 3,821 WPT files) | `vixen` 26 MB · `vixen-tab` 13 MB (`caps: [.Stdio]`) · `vixen-net` 7.2 MB · AppImage 19 MB | `libc.so.6`, `libm.so.6` only (zero HarfBuzz/FreeType/Wayland link deps) |
| **Vixen `v0.10.0` (Blood `0.0.22` via Thorn, 2-Tier `blood-web@v0.10.0`, CSS Nesting/Cascade/Container Queries/Position/Tables, Shadow DOM, Observers, Streams, WebCrypto, Fetch, URLPattern, 97.6% / 99.96% WPT Expanded, 47.9% / 74.4% WPT Round 2, 68.0% / 90.6% across 3,821 WPT files)** | **`vixen` 28.2 MB · `vixen-tab` 14.7 MB (`caps: [.Stdio]`) · `vixen-net` 7.2 MB** | **`libc.so.6`, `libm.so.6` only (zero HarfBuzz/FreeType/Wayland link deps)** |

## Documentation

- [`ARCHITECTURE.md`](ARCHITECTURE.md) — staged pipeline, Blood invariants, typed capability layers, and package breakdown.
- [`BLOOD_PORT.md`](BLOOD_PORT.md) — completed Rust → Blood migration ledger, verified mappings, and measurements.
- [`ROADMAP.md`](ROADMAP.md) — next milestones now that the full Blood port is live.

## License

Apache-2.0 — see [`LICENSE`](LICENSE).
