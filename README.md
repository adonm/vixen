# Vixen

A minimal, zero-`unsafe`, capability-gated web browser written **100% in [Blood](https://github.com/anomalyco/blood)** — built as a thin **4-package, 3-binary** (`20.9k` LOC) multi-process shell on top of **13 standalone Apache-2.0 `adonm/blood-*` web-engine packages**, from HTML5 parsing, CSS cascade, flat-arena layout, pure-Blood OpenType rasterization, and a Nova-style handle-indexed JS VM all the way up to live HTTPS (`pkg/http`) and a native Wayland `wl_shm` / GPU desktop UI.

> **Status (`0.6.0` on Blood `0.0.21`):** 4-package thin workspace (`app`, `bin/vixen-net`, `bin/vixen-tab`, `pkg/conformance`; `20.9k` LOC) consuming 13 standalone `adonm/blood-*` packages (**67/67** workspace tests; **0** lint findings across `pkg bin app`; **430/430 = 100%** built-in 6-suite conformance; **987/987 = 100.0%** official WPT URL `urltestdata.json`; **148/148 = 100.0%** official `html5lib`; **227/227 = 100.0%** official WPT `css/` with `679/679` subtests in `0.16s`; **165/169 = 97.6%** official WPT `dom/` with `11,168/11,172 = 99.96%` subtests in `0.27s`; **950/1,145 = 83.0%** official WPT Expanded files and **82,689/87,863 = 94.1%** subtests — `css-flexbox` `349/368 = 94.8%` / `99.7%` subtests, `css-grid` `71/80 = 88.8%` / `97.1%` subtests; **2,415/2,415 = 100.0%** TC39 Test262-2k, **10,491/10,500 = 99.91%** Test262-10k, **24,935/25,000 = 99.74%** Test262-25k). Features **compile-time capability-enforced multi-process site isolation**: `vixen` UI coordinator, isolated `vixen-net` network/cookie/cache daemon (`libc` only, zero UI/JS/DOM), and per-origin sandboxed `vixen-tab` renderers (`caps: [.Stdio]` ONLY — zero `.Net`/`.Fs`/`.Process`/`.Env`/FFI) communicating over length-prefixed typed Blood JSON IPC (`browser_ipc`, `std.sys.PipeChild`). Compiles on Linux linked solely against `libc` and `libm`.
>
> **Versioning (`0.x` pre-1.0):** `0.x` tracks active web-conformance and performance sprints (`vixen --version` reports `0.6.0`).
> `1.0.0` is reserved for current-day Firefox-class daily-driver capabilities.

> **Pre-alpha note:** Blood itself is pre-1.0 (`v0.0.21`), and Blood's `pkg/tls` / `pkg/http` stack is unaudited. Treat Vixen as an experimental reading-web browser, not a hardened daily driver for sensitive accounts.

## Conformance & Performance (`v0.6.0` · Blood `0.0.21`)

### Conformance Scoreboard

| Suite | Result | Notes |
|---|---|---|
| Built-in 6-suite Conformance (`--conformance`) | **430 / 430 (100%)** | WHATWG URL, HTML5, CSS3, Layout, ECMA-262, Web APIs + IPC |
| Official WPT URL (`urltestdata.json`) | **987 / 987 (100.0%)** | Full WHATWG URL standard |
| Official `html5lib` | **148 / 148 (100.0%)** | Tree construction & adoption agency |
| Official WPT `css/` | **227 / 227 (100.0%)** | `679 / 679` subtests in `0.16s` |
| Official WPT `dom/` | **165 / 169 (97.6%)** | `11,168 / 11,172` (**99.96%**) subtests in `0.27s` |
| Official WPT Expanded (`1,145` files) | **950 / 1,145 (83.0%)** files · **82,689 / 87,863 (94.1%)** subtests | `css-flexbox` `349/368` (**94.8%** / **99.7%** subtests), `css-grid` `71/80` (**88.8%** / **97.1%** subtests) |
| Official TC39 Test262 (`2k` / `10k` / `25k`) | **2,415 / 2,415 (100.0%)** · **10,491 / 10,500 (99.91%)** · **24,935 / 25,000 (99.74%)** | Bytecode VM with Shapes/ICs, ES2024/2025 built-ins |

### Performance

| Metric | Measured (`v0.6.0` · Blood `0.0.21`) |
|---|---|
| Cold CLI startup | `~2.1 ms` |
| `JS fib(24)` | `2.3–2.7 ms` |
| `100k` JS loop | `2.0–2.3 ms` |
| `corpus/article.html` full layout + paint | `2.0 ms` |
| `1220x820` Wayland SHM hot frame | `0.90–1.34 ms` (`748–1,112 FPS`) |
| Dirty-rect hover repaint | `64 µs` |

## Architecture

Every engine layer is a pure, zero-`unsafe`, flat-arena standalone Blood package. Side effects flow explicitly through Blood `service` / `layer` / `needs` / `fails`:

```text
  web_cap.Net / std.sys.Fs / std.sys.Clock (typed Blood `needs` / `fails`)
       │
       ▼
  blood-html        Flat `Arena` (`Vec<Node>`, `NodeId(u32)` — zero RC, zero cycles)
       │
       ▼
  blood-js          Nova-style handle JS VM (`ObjId(u32)`, zero-`unsafe` mark-sweep GC)
       │
       ▼
  blood-css         Pure CSS parser + specificity cascade (`Tree` parallel to DOM)
       │
       ▼
  blood-layout      Pure `DisplayDoc` (`BlockId(u32)`) + `--dump text` / `--dump json`
       │
       ▼
  blood-paint       Flat GPU `DisplayList` + SVG/Canvas2D commands
       │
       ▼
  blood-browser     Pure multi-tab state machine + `vixen://` pages + capability audit log
       │
       ▼
  app/ + bin/*      Thin multi-process shell (`vixen`, `vixen-net`, `caps:[.Stdio]` `vixen-tab`)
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
curl -fsSL https://github.com/adonm/vixen/releases/latest/download/install.sh | VIXEN_VERSION=v0.6.0 sh

# Uninstall
curl -fsSL https://github.com/adonm/vixen/releases/latest/download/install.sh | sh -s -- uninstall
```

### Windows (`x86_64`)

Per-user, zero-UAC install into `%LOCALAPPDATA%\Programs\Vixen` (versioned junction, user `PATH`, Start Menu shortcut, SHA-256 verified):

```powershell
# Install latest release
irm https://github.com/adonm/vixen/releases/latest/download/install.ps1 | iex

# Pin a tagged release
$env:VIXEN_VERSION = "v0.6.0"; irm https://github.com/adonm/vixen/releases/latest/download/install.ps1 | iex

# Uninstall (preserves user data)
& ([scriptblock]::Create((irm https://github.com/adonm/vixen/releases/latest/download/install.ps1))) -Uninstall
```

Every tagged `v*` release publishes binaries for all 4 targets (`linux-x86_64`, `linux-aarch64`, `macos-arm64`, native `windows-x86_64`), portable Linux AppImages (`Vixen-<tag>-linux-{x86_64,aarch64}.AppImage`), `SHA256SUMS.txt`, and Sigstore GitHub build provenance attestations (`gh attestation verify <asset> --repo adonm/vixen`).

## Prerequisites & Toolchain

Everything — including **[Blood](https://github.com/anomalyco/blood)** (`0.0.21`, SHA-256 + Sigstore verified), **[hk](https://hk.jdx.dev)**, `shellcheck`, **[arbitre](https://arbitre.jdx.dev)**, `jq`, `yq`, and OS-level build/packaging packages (`[bootstrap.packages]`) — is declared in [`mise.toml`](mise.toml) and [`hk.pkl`](hk.pkl) and shared identically between local dev and GitHub Actions:

```sh
mise trust
mise install              # installs blood 0.0.21, hk, shellcheck, arbitre, jq, yq
mise run setup-os-deps    # applies [bootstrap.packages] (apt clang/lld/fonts/squashfs on Debian/Ubuntu, brew librsvg on macOS)
mise run fetch            # fetches locked Blood packages (blood pkg fetch)
mise run hooks            # installs hk pre-commit hooks (blood check/lint/test, shellcheck, arbitre)
```

## Quickstart

```sh
# Fetch locked Blood packages (13 adonm/blood-* packages + Blood stdlib packages)
blood pkg fetch

# Type-check, lint (0 findings), and run workspace tests
blood check --all-errors
blood lint pkg bin app
BLOOD_JOBS=2 blood test

# Build all 3 native Blood binaries (.tmp/vixen, .tmp/vixen-net, .tmp/vixen-tab)
mise run build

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
mise run install-appimage

# Full local verification gate
mise run verify
```

## Workspace Layout (`20.9k` LOC)

After extracting the full engine stack into standalone `adonm/blood-*` packages, this repository is a thin **4-package, 3-binary** browser shell:

| Path | Namespace | Role | Direct `adonm/blood-*` deps |
|---|---|---|---|
| `app/` | `vixen` | UI coordinator + `ProcessSupervisor` (`std.sys.PipeChild`), `LiveNet` + `pkg/image`, `wayland_shm` Linux host + `pkg/ui` GPU chrome, Canvas2D/SVG/form UI, CLI (`--processes`, `--isolated`, `--dump`, `--paint`, `--webidl`, `--conformance`, `--js`, `--js-file`, `--screenshot`) | All 12 direct packages (`web_cap`, `html`, `css`, `layout`, `js`, `paint`, `web_storage`, `webidl`, `browser_ipc`, `font_raster`, `wayland_shm`, `browser`) |
| `bin/vixen-net` | `vixen_net` | Isolated network/cookie/cache service (`caps: [.Clock, .Fs, .Net, .Process, .Random, .Scheduler, .Stdio]`, zero UI/JS/DOM/Paint/FFI) | `web_cap`, `browser_ipc`, `web_storage` |
| `bin/vixen-tab` | `vixen_tab` | **Compile-time sandboxed per-origin renderer (`caps: [.Stdio]` ONLY — zero `.Net`/`.Fs`/`.Process`/`.Env`/FFI)** running HTML5/DOM/JS/CSS/Layout/Paint + bidirectional `IpcTabFetch` | `web_cap`, `html`, `css`, `layout`, `js`, `paint`, `browser_ipc` |
| `pkg/conformance` | `vixen.conformance` | 430-case 6-suite scoreboard (`WHATWG URL`, `HTML5`, `CSS3`, `Layout`, `ECMA-262`, `Web APIs` incl. IPC, site isolation & real-site regressions; `--conformance`, `vixen://conformance`) | `web_cap`, `html`, `css`, `layout`, `js`, `browser_ipc` |

## Standalone Ecosystem Packages (13 `adonm/blood-*` Repos)

All core web-engine and platform layers originally built for Vixen are published and maintained as independent Apache-2.0 Blood packages (12 direct dependencies + `blood-woff` via `blood-font-raster`):

| Repository & Tag | Package / Namespace | Role |
|---|---|---|
| [`adonm/blood-html@v0.3.0`](https://github.com/adonm/blood-html) | `html` | Flat-arena DOM (`NodeId(u32)`), HTML5 tokenizer & tree builder (`148/148` `html5lib`), adoption agency, 100+ entities, `query_selector_all` |
| [`adonm/blood-css@v0.4.0`](https://github.com/adonm/blood-css) | `css` | CSS Selectors L4 (`:has`/`:is`/`:where`/`:not`/`:nth-child`), CSS Color 4, `@layer`, `--var`, `calc()`/`clamp()`, `@media`, specificity cascade (`227/227` WPT `css/`) |
| [`adonm/blood-layout@v0.6.1`](https://github.com/adonm/blood-layout) | `layout` | Pure `DisplayDoc` engine: BFC margin collapsing, Flexbox (`99.7%` WPT subtests), 2D CSS Grid (`97.1%` WPT subtests), intrinsic sizing, positioning, floats, tables |
| [`adonm/blood-woff`](https://github.com/adonm/blood-woff) | `woff` | Pure-Blood WOFF1 / WOFF2 webfont container decoder (locked `v0.1.1` via `blood-font-raster`) |
| [`adonm/blood-font-raster@v0.2.0`](https://github.com/adonm/blood-font-raster) | `font_raster` | Pure-Blood OpenType/TrueType font parser, shaping, metrics & alpha glyph rasterizer |
| [`adonm/blood-wayland-shm@v0.2.0`](https://github.com/adonm/blood-wayland-shm) | `wayland_shm` | Native Linux Wayland `wl_shm` + `xkbcommon` `dlopen` window host & pure-Blood 2D software compositor (`0.90–1.34ms` hot frame, `64 µs` dirty-rect hover) |
| [`adonm/blood-webidl@v0.1.0`](https://github.com/adonm/blood-webidl) | `webidl` | WebIDL parser, Blood binding generator (`--webidl`, `vixen://webidl`), 12 embedded WHATWG core interfaces |
| [`adonm/blood-web-cap@v0.1.0`](https://github.com/adonm/blood-web-cap) | `web_cap` | WHATWG `Url` (`987/987` WPT), `Error`, `service Net` & `AssetNet`, gzip/deflate/zstd decompression, `PermissionPolicy` + audit log |
| [`adonm/blood-paint@v0.1.0`](https://github.com/adonm/blood-paint) | `paint` | Flat GPU `DisplayList` (`FillRect`, `BorderRect`, `Text`, `Rule`, `Image`, `Svg`, `CanvasDraw`, `box-shadow`, `PushClip`/`PushOpacity`, JSON dump) + SVG RGBA8 rasterizer |
| [`adonm/blood-web-storage@v0.1.0`](https://github.com/adonm/blood-web-storage) | `web_storage` | RFC 6265 `CookieJar`, `bsqlite` `BrowserDb` (`localStorage`/history/cookies), HTML `<form>` extraction + `GET`/`POST` submission |
| [`adonm/blood-browser-ipc@v0.1.0`](https://github.com/adonm/blood-browser-ipc) | `browser_ipc` | Zero-capability (`caps: []`) length-prefixed JSON IPC codec (`NetReq`/`NetResp`, `TabReq`/`TabResp`, `SubFetchReq`/`SubFetchResp`), strict `site_key_for_url` origin isolation & `ProcessTable` |
| [`adonm/blood-js@v0.6.0`](https://github.com/adonm/blood-js) | `js` | Pure-Blood bytecode ES2024/2025 JS VM (**99.74%** Test262-25k, **99.96%** WPT `dom/` subtests), Shapes/ICs, `TypedArray`/`DataView`, `BigInt`, `Proxy`/`Reflect`, WHATWG DOM, `fetch()`, `MutationObserver`, `Canvas2D` |
| [`adonm/blood-browser@v0.1.0`](https://github.com/adonm/blood-browser) | `browser` | Pure multi-tab browser `State`, history, external CSS/JS subresource planner, `BrowserJsFetch`, `MediaContext`, `FontMetricsSpec`, per-origin `localStorage`, forms, `DisplayList`, `ProcessTable`, `vixen://` pages |

## Binary Footprint

Measured on Linux `x86_64` with Blood `0.0.21`:

| Build | Stripped binary size | Dynamic libraries (`ldd`) |
|---|---|---|
| Earlier Rust + Rune prototype (`archive/rust-rune-prototype`) | ~25 MB | `libc`, `libm`, `libgcc_s` |
| Blood `v0.2.0` initial full port | 3.06 MB (2.91 MiB) | `libc.so.6`, `libm.so.6` only |
| Blood `v0.5.0` (Multi-Process Site Isolation + Pure-Blood OpenType + Native Wayland `wl_shm`) | `vixen` 16 MB · `vixen-tab` 4.4 MB (`caps: [.Stdio]`) · `vixen-net` 2.2 MB · AppImage 11.2 MB | `libc.so.6`, `libm.so.6` only (zero HarfBuzz/FreeType/Wayland link deps) |
| **Vixen `v0.6.0` (Blood `0.0.21`, 13 standalone `blood-*` packages, 99.74% Test262-25k, 94.1% WPT Expanded)** | **`vixen` 26 MB · `vixen-tab` 12 MB (`caps: [.Stdio]`) · `vixen-net` 7.4 MB · AppImage 19 MB** | **`libc.so.6`, `libm.so.6` only (zero HarfBuzz/FreeType/Wayland link deps)** |

## Documentation

- [`ARCHITECTURE.md`](ARCHITECTURE.md) — staged pipeline, Blood invariants, typed capability layers, and package breakdown.
- [`BLOOD_PORT.md`](BLOOD_PORT.md) — completed Rust → Blood migration ledger, verified mappings, and measurements.
- [`ROADMAP.md`](ROADMAP.md) — next milestones now that the full Blood port is live.

## License

Apache-2.0 — see [`LICENSE`](LICENSE).
