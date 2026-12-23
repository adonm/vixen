# Vixen

A minimal, zero-`unsafe`, capability-gated web browser written **100% in [Blood](https://github.com/anomalyco/blood)** — from HTML5 parsing, CSS cascade, flat-arena layout, and a Nova-style handle-indexed JS VM all the way up to live HTTPS (`pkg/http`) and a native GPU desktop UI (`pkg/ui` + `pkg/ui/app`).

> **Status (`0.5.0`):** 13-package, 3-binary multi-process 100% Blood browser (**356/356** workspace tests; **0** lint findings across `pkg bin app`; **430/430 = 100%** internal 6-suite conformance; **987/987 = 100.0%** official WPT `urltestdata.json`; **0/112** true DOM mismatches on official `html5lib` `tests1.dat`; **2,192/2,415 = 90.8%** on 2,415 official `tc39/test262` tests in 3.30s; **8,240/8,530 = 96.6%** on 169 official WPT `dom/` files in 0.47s; **665/679 = 97.9%** on 227 official WPT `css/` files in 0.19s — `477/482 = 99.0%` JS Selectors, `188/197 = 95.4%` visual reftests with `css-grid`, `css-flexbox`, `css-sizing`, `css-variables` at 100%; **20/20** live top real-world sites `rc=0/0/0` with **5/5** exact `--isolated` paint parity and **18/18** interactive SPA/form/cookie/fetch/Canvas2D checks passing). Features **compile-time capability-enforced multi-process site isolation**: `vixen` UI coordinator (**16.4 MB**), isolated `vixen-net` network/cookie/cache daemon (**2.26 MB**, `libc` only, zero UI/JS/DOM), and per-origin sandboxed `vixen-tab` renderers (**4.55 MB**, `caps: [.Stdio]` ONLY — zero `.Net`/`.Fs`/`.Process`/`.Env`/FFI) communicating over length-prefixed typed Blood JSON IPC (`pkg/ipc`, `std.sys.PipeChild`) with bidirectional JS `fetch()` brokering, multiplexed `http.Client.Reactor` subresource loading, and `vixen://processes` telemetry. Compiles on Linux `x86_64` linked solely against `libc` and `libm`.
>
> **Versioning (`0.x` pre-1.0):** `0.x` tracks active web-conformance and performance sprints (`vixen --version` reports `0.5.0`).
> `1.0.0` is reserved for current-day Firefox-class daily-driver capabilities.

> **Pre-alpha note:** Blood itself is pre-1.0 (`v0.0.19`), and Blood's `pkg/tls` / `pkg/http` stack is unaudited. Treat Vixen as an experimental reading-web browser, not a hardened daily driver for sensitive accounts.

## Architecture

Every component in `pkg/*` is pure, zero-`unsafe`, flat-arena Blood with zero third-party dependencies. Side effects flow explicitly through Blood `service` / `layer` / `needs` / `fails`:

```text
  vixen.cap.Net / std.sys.Fs / std.sys.Clock (typed Blood `needs` / `fails`)
       │
       ▼
  pkg/dom      Flat `Arena` (`Vec<Node>`, `NodeId(u32)` — zero RC, zero cycles)
       │
       ▼
  pkg/js       Nova-style handle JS VM (`ObjId(u32)`, zero-`unsafe` mark-sweep GC)
       │
       ▼
  pkg/style    Pure CSS parser + specificity cascade (`Tree` parallel to DOM)
       │
       ▼
  pkg/layout   Pure `DisplayDoc` (`BlockId(u32)`) + `--dump text` / `--dump json`
       │
       ▼
  pkg/browser  Pure multi-tab state machine + `vixen://` pages + capability audit log
       │
       ▼
  app/         Native `pkg/ui` GPU chrome + `pkg/http` `LiveNet` layer + CLI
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
curl -fsSL https://github.com/adonm/vixen/releases/latest/download/install.sh | VIXEN_VERSION=v1.1.0 sh

# Uninstall
curl -fsSL https://github.com/adonm/vixen/releases/latest/download/install.sh | sh -s -- uninstall
```

### Windows (`x86_64`)

Per-user, zero-UAC install into `%LOCALAPPDATA%\Programs\Vixen` (versioned junction, user `PATH`, Start Menu shortcut, SHA-256 verified):

```powershell
# Install latest release
irm https://github.com/adonm/vixen/releases/latest/download/install.ps1 | iex

# Pin a tagged release
$env:VIXEN_VERSION = "v1.1.0"; irm https://github.com/adonm/vixen/releases/latest/download/install.ps1 | iex

# Uninstall (preserves user data)
& ([scriptblock]::Create((irm https://github.com/adonm/vixen/releases/latest/download/install.ps1))) -Uninstall
```

Every tagged `v*` release also publishes portable Linux AppImages (`Vixen-<tag>-linux-{x86_64,aarch64}.AppImage`), `SHA256SUMS.txt`, and Sigstore GitHub build provenance attestations (`gh attestation verify <asset> --repo adonm/vixen`).

## Prerequisites & Toolchain

Everything — including **[Blood](https://github.com/anomalyco/blood)** (`0.0.19`, SHA-256 + Sigstore verified), **[hk](https://hk.jdx.dev)**, `shellcheck`, **[arbitre](https://arbitre.jdx.dev)**, `jq`, `yq`, and OS-level build/packaging packages (`[bootstrap.packages]`) — is declared in [`mise.toml`](mise.toml) and [`hk.pkl`](hk.pkl) and shared identically between local dev and GitHub Actions:

```sh
mise trust
mise install              # installs blood 0.0.19, hk, shellcheck, arbitre, jq, yq
mise run setup-os-deps    # applies [bootstrap.packages] (apt clang/lld/fonts/squashfs on Debian/Ubuntu, brew librsvg on macOS)
mise run fetch            # fetches locked Blood packages (blood pkg fetch)
mise run hooks            # installs hk pre-commit hooks (blood check/lint/test, shellcheck, arbitre, c23)
```

## Quickstart

```sh
# Fetch locked Blood packages (pkg/ui, pkg/ui/app, pkg/http, pkg/tls)
blood pkg fetch

# Type-check, lint (0 findings), and run unit + offline HTTP + headless UI tests
blood check --all-errors
blood lint pkg app
blood test

# Build all 3 native Blood binaries (.tmp/vixen, .tmp/vixen-net, .tmp/vixen-tab)
mise run build

# Launch the native GPU browser window (starts on vixen://welcome)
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

# Full local verification gate
mise run verify
```

## Binary footprint

Measured on Linux `x86_64` with Blood `0.0.19`:

| Build | Stripped binary size | Dynamic libraries (`ldd`) |
|---|---|---|
| Earlier Rust + Rune prototype (`archive/rust-rune-prototype`) | ~25 MB | `libc`, `libm`, `libgcc_s` |
| Blood `v0.2.0` initial full port | 3.06 MB (2.91 MiB) | `libc.so.6`, `libm.so.6` only |
| Blood `v0.3.0` (bytecode JS + HTML5 + CSS3 + brotli + image probe + cache) | 4.03 MB (3.85 MiB) | `libc.so.6`, `libm.so.6` only |
| Blood `v0.4.0` (+ ES2024/RegExp/Events + DisplayList/SVG + bsqlite/cookies/forms + WebIDL) | 5.98 MB (5.70 MiB) | `libc.so.6`, `libm.so.6` only |
| Blood `v0.5.0` (+ WHATWG URL 100% WPT, 21-mode HTML5, full `image.decode` GPU textures, async `fork` worker, JS Shapes/ICs) | 11.5 MB (11.0 MiB) | `libc.so.6`, `libm.so.6` only |
| Blood `v0.6.0` (+ Direct DisplayList GPU compositor, positioning/floats/z-index, ES2024 generators/accessors/#private/fetch/MutationObserver/Canvas2D) | 11.9 MB (11.4 MiB) | `libc.so.6`, `libm.so.6` only |
| Blood `v0.7.0` (+ 98.9% official Test262 ES2024 built-ins/BigInt/Proxy/strict/TDZ/eval, live GPU Canvas2D, live `fetch()` transport, live `FontMetricsSpec`) | 12.6 MB (12.0 MiB) | `libc.so.6`, `libm.so.6` only |
| Blood `v0.8.0` (+ 90.8% on 2,415 official Test262, 96.6% WPT `dom/`, 97.9% WPT `css/`, real 2D CSS Grid, CSS Color 4, Selectors L4, `@layer`) | 14.1 MB (13.5 MiB) | `libc.so.6`, `libm.so.6` only |
| Blood `v0.9.0` (Multi-Process Site Isolation) | `vixen` 14.6 MB · `vixen-tab` 4.53 MB (`caps: [.Stdio]`) · `vixen-net` 2.26 MB | `libc.so.6`, `libm.so.6` (`vixen-net`: `libc.so.6` only) |
| Blood `v1.0.0` (Real-Site Top-20 Polish + Multiplexed `http.Client.Reactor` + Exact Multi-Process Parity) | `vixen` 16.4 MB · `vixen-tab` 4.55 MB (`caps: [.Stdio]`) · `vixen-net` 2.26 MB | `libc.so.6`, `libm.so.6` (`vixen-net`: `libc.so.6` only) |
| **Blood `v1.1.0` (Pure-Blood OpenType `pkg/font` + Native Wayland `wl_shm` & Pure-Blood 2D Compositor + Tagged Release CI)** | **`vixen` 16 MB · `vixen-tab` 4.4 MB (`caps: [.Stdio]`) · `vixen-net` 2.2 MB · AppImage 11.2 MB** | **`libc.so.6`, `libm.so.6` only (zero HarfBuzz/FreeType/Wayland link deps)** |

## Workspace layout

| Path | Namespace | Role | External deps |
|---|---|---|---|
| `pkg/cap` | `vixen.cap` | WHATWG `Url`, `Error`, `service Net` & `AssetNet`, `std.compress` gzip/deflate/zstd decompression, `PermissionPolicy` + audit log | None (`std` only) |
| `pkg/paint` | `vixen.paint` | Flat GPU `DisplayList` (`FillRect`, `BorderRect`, `Text`, `Rule`, `Image`, `Svg`, `CanvasDraw`, `box-shadow`, `line-through`, `InlineBgBox`, `PushClip`/`PushOpacity`, JSON dump) + `pkg/svg` RGBA8 rasterizer | `html`, `css`, `layout`, `svg` |
| `pkg/js` | `vixen.js` | Bytecode compiler + stack VM, `ShapeId`/ICs, ES2024/2025 (**90.8%** on 2,415 Test262: `DataView`, 12 `TypedArray`s, resizable `ArrayBuffer`, `BigInt`, `Proxy`, `Reflect`, `"use strict"`, TDZ, destructuring, tagged templates), full WHATWG DOM (**96.6%** WPT `dom/`, **99.0%** WPT `css/` JS Selectors), `fetch()`/`MutationObserver`/`Canvas2D` | `html`, `css`, `layout`, `regex`, `xml` |
| `pkg/storage` | `vixen.storage` | RFC 6265 `CookieJar`, `bsqlite` `BrowserDb` (`localStorage`/history/cookies), HTML `<form>` extraction + `GET`/`POST` submission | `html`, `bsqlite`, `kv`, `toml` |
| `pkg/webidl` | `vixen.webidl` | WebIDL parser, Blood binding generator (`--webidl`, `vixen://webidl`), 12 embedded WHATWG core interfaces | None (`std` only) |
| `pkg/ipc` | `vixen.ipc` | Zero-capability (`caps: []`) length-prefixed JSON IPC codec (`NetReq`/`NetResp`, `TabReq`/`TabResp`, `SubFetchReq`/`SubFetchResp`), Base64 asset codec, strict `site_key_for_url` origin isolation & `ProcessTable` | None (`std` + `vixen_cap`) |
| `pkg/conformance` | `vixen.conformance` | 430-case 6-suite scoreboard (`WHATWG URL`, `HTML5`, `CSS3`, `Layout`, `ECMA-262`, `Web APIs` incl. IPC, site isolation & real-site regressions; `--conformance`, `vixen://conformance`) | `html`, `css`, `layout` |
| `pkg/browser` | `vixen.browser` | Pure `State` (tabs, history, external CSS & `<script src>`, `BrowserJsFetch` live `fetch()`, `MediaContext`, `FontMetricsSpec`, `CookieJar`, per-origin `localStorage`, forms, `DisplayList`, `CanvasDrawCmd`, `ProcessTable`, `vixen://` pages incl. `vixen://canvas-demo` & `vixen://processes`) | `html`, `css`, `layout`, `syntax`, `pdf`, `fuzzy`, `toml` |
| `bin/vixen-tab` | `vixen_tab` | **Compile-time sandboxed per-origin renderer (`caps: [.Stdio]` ONLY — zero `.Net`/`.Fs`/`.Process`/`.Env`/FFI)** running HTML5/DOM/JS/CSS/Layout/Paint + bidirectional `IpcTabFetch` | `html`, `css`, `layout` + pure `pkg/*` |
| `bin/vixen-net` | `vixen_net` | Isolated network/cookie/cache service (`caps: [.Clock, .Fs, .Net, .Process, .Random, .Scheduler, .Stdio]`, zero UI/JS/DOM/Paint/FFI) | `http`, `brotli`, `cache` |
| `bin/vixen-server` | `vixen_server` | Authenticated remote HTTP/IPC browser server with QR pairing | `http`, `brotli`, `cache`, `qr` |
| `bin/vixen-wasm` | `vixen_wasm` | Zero-capability (`caps: []`, 0 WASM imports) browser client compiled to `wasm32` | `html`, `css`, `layout`, `font_raster`, `ui`, `ui.web` |
| `app/` | `vixen` | UI coordinator + `ProcessSupervisor` (`std.sys.PipeChild`), `LiveNet` + `pkg/image`, `pkg/ui` GPU chrome + `wayland_shm` Linux host + Canvas2D/SVG/form UI, CLI (`--processes`, `--isolated`, `--dump`, `--paint`, `--webidl`, `--conformance`, `--js`, `--js-file`) | `html`, `css`, `layout`, `font_raster`, `wayland_shm`, `ui`, `ui.app`, `http`, `brotli`, `image`, `cache`, `svg`, `bsqlite`, `ui.inbox` |

## Extracted Standalone Packages

Core engine and platform layers originally built for Vixen are published and maintained as independent Apache-2.0 Blood packages:

| Repository | Package / Namespace | Role |
|---|---|---|
| [`adonm/blood-html`](https://github.com/adonm/blood-html) | `html` | Flat-arena DOM (`NodeId(u32)`), HTML5 tokenizer & tree builder, adoption agency, 100+ entities, `query_selector_all` |
| [`adonm/blood-css`](https://github.com/adonm/blood-css) | `css` | CSS Selectors L4 (`:has`/`:is`/`:where`/`:not`/`:nth-child`), CSS Color 4, `@layer`, `--var`, `calc()`/`clamp()`, `@media`, specificity cascade |
| [`adonm/blood-layout`](https://github.com/adonm/blood-layout) | `layout` | Pure `DisplayDoc` engine: BFC margin collapsing, Flexbox, 2D CSS Grid, intrinsic sizing, positioning, floats, tables |
| [`adonm/blood-woff`](https://github.com/adonm/blood-woff) | `woff` | Pure-Blood WOFF1 / WOFF2 webfont container decoder |
| [`adonm/blood-font-raster`](https://github.com/adonm/blood-font-raster) | `font_raster` | Pure-Blood OpenType/TrueType font parser, shaping, metrics & alpha glyph rasterizer |
| [`adonm/blood-wayland-shm`](https://github.com/adonm/blood-wayland-shm) | `wayland_shm` | Native Linux Wayland `wl_shm` + `xkbcommon` `dlopen` window host & pure-Blood 2D software compositor |
| [`adonm/blood-qr`](https://github.com/adonm/blood-qr) | `qr` | Pure-Blood QR code encoder (used by `vixen-server` remote pairing) |
| [`adonm/blood-js`](https://github.com/adonm/blood-js) | `js` | Standalone pure-Blood bytecode ES2024/2025 JavaScript VM |

## Documentation

- [`ARCHITECTURE.md`](ARCHITECTURE.md) — staged pipeline, Blood invariants, typed capability layers, and package breakdown.
- [`BLOOD_PORT.md`](BLOOD_PORT.md) — completed Rust → Blood migration ledger, verified mappings, and measurements.
- [`ROADMAP.md`](ROADMAP.md) — next milestones now that the full Blood port is live.

## License

Apache-2.0 — see [`LICENSE`](LICENSE).
