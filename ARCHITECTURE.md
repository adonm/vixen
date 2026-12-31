# Vixen Architecture

Vixen is a **100% Blood, capability-gated, multi-process web browser** and unified web-engine workspace (`360.6k` LOC across `290` `.blood` files and `22` workspace packages) built on **Blood `0.0.28`**:

- **15 `pkg/*` engine & protocol packages** (`307.9k` LOC, `10/15` pure `caps: []`, `5/15` capability-gated, `0` `unsafe`, `0` `extern`/`ffi` — verified `18/18 PASS` by `./scripts/dev.sh audit-safety`)
- **3 OS binaries** (`app/` `vixen`, `bin/vixen-net`, `bin/vixen-tab`) + **4 pure-Blood `tools/*`** (`dev`, `wpt-runner`, `js-bench`, `blood-headless`)
- **External standalone [`adonm/blood-js`](https://github.com/adonm/blood-js)** (`web_js`, `wasm_js`; opt-in `js_blood_aot`/`js_aot_dl` in `tools/js-bench` only)
- **Tier-1 pure-Blood leaf crates** (`blood-woff`, `blood-font-raster`, `blood-wayland-shm`) + **28 official Blood first-party packages** (`source: .Blood`, incl. `gpu` & `shader`)

---

## 1. Core Blood-Native Design Principles

1. **Zero `unsafe` in the web engine:** All `15` workspace packages under `pkg/*`, both worker binaries (`bin/vixen-tab`, `bin/vixen-net`), `tools/*`, and external `blood-js` (`web_js`, `wasm_js`, `wasm`, `js_aot_core`) contain zero `unsafe` and zero `extern`/`ffi`. Native FFI is quarantined strictly to the desktop window host in `app/` (`ui` with `allow_callbacks: ["blood_ui_live_relayout_cb"]` and `wayland_shm` with `caps: [.Fs, .Clock]`) plus opt-in `js_aot_dl` in `tools/js-bench` (never linked into Vixen browser binaries).
2. **Compile-time capability enforcement & layered boundaries:** Side effects flow through Blood's `service` / `layer` / `needs` / `fails` system (`web_cap.Net`, `web_cap.AssetNet`, `web_runtime.Fetch`, `automation.PageNavigator`, `automation.PageCapture`), per-package `caps` / `test_caps`, root `workspace.blood` transitive `Grant`s (`["http", "schedule"]`, `["http", "tls.io"]` with `source: .Blood`), and `bandage.toml` top-down `layers` + `[[boundary]]` + `new-access = "error"`. `bin/vixen-tab` declares `caps: [.Stdio]` **only** — the compiler refuses any `.Net`, `.Fs`, `.Process`, `.Env`, or FFI call inside the renderer.
3. **Flat arenas, `@derive(Copy)` handles, and zero-RC ownership:** DOM (`NodeId`), CSS (`Tree`), Layout (`DisplayDoc`, `FragmentTree`), Paint (`DisplayList`), and JS (`Heap` `ObjId`/`StrId`/`FnId`) live in contiguous typed `Vec`s addressed by `u32` handles. Blood has no GC or hidden reference counting: engine APIs borrow by default (`view`, `get_view`), mark mutation/ownership explicitly (`mut`/`move`), and use `linear` types (`ShmRing`, `BrowserDb`, `DiskHttpCache`, `ActiveDiskCache`, `ClientConn`, `IpcNetMsg`) with `defer`/`errdefer` for deterministic resource release.
4. **Effect injection for tests + single-monomorphization discipline in `app/`:**
   - **Unit & WPT tests** swap live I/O via `provide { web_cap.Net.Offline, http.Client.Stub, std.sys.MemFs, std.sys.Clock.Fixed, ... }` for fast, deterministic execution (and VM-lane testing via `BLOOD_TEST_VM=1` on pure `caps: []` packages).
   - **Production `app/`** routes offline CLI paths (`--dump`, `--extract`, `--conformance`, `--isolated`) through a closed-channel `IpcHttpClient` + `BrowserJsFetch` + `LiveNet` rather than `*.Offline` / `*.None` layers — avoiding duplicate monomorphizations of the DOM/JS runtime inside the `vixen` binary.
5. **Minimal link surface & Blood-first ecosystem:** On Linux `x86_64`, all three binaries link solely against `libc.so.6` and `libm.so.6` — HTML5, CSS, Layout, ES2025 VM, OpenType/CFF/COLR rasterization, WOFF1/2, Wayland `wl_shm` compositing, TLS/HTTP, SQLite, SVG, PDF, and WebCrypto are 100% Blood.

---

## 2. Ecosystem Tiers

<p align="center">
  <img src="assets/diagrams/ecosystem-tiers.svg" alt="3-Tier Zero-Unsafe Blood Browser Stack" />
</p>

| Tier | Source / Packages | Role | Trust / Capability Profile |
|---|---|---|---|
| **Tier 0** | Blood `0.0.28` `std` + 28 `.Blood` packages (`html`, `http`, `tls`, `brotli`, `cache`, `color`, `gpu`, `shader`, `motion`, `svg`, `image`, `pdf`, `syntax`, `fuzzy`, `regex`, `xml`, `toml`, `config`, `log`, `metrics`, `time`, `bsqlite`, `jsonrpc`, `mcp`, `mcp.stdio`, `ui`, `ui.tokens`, `verify`) | Standard library, `std.tasks`, `std.simd`, `std.bytes`, `std.hash` (BLAKE3), codecs, storage, networking, MCP, desktop UI, and PBT/verification | Explicit `Dep { caps }` + root `workspace.blood` `Grant` chains; FFI restricted to `ui` |
| **Tier 1** | `adonm/blood-woff` (`0.1.3`), `adonm/blood-font-raster` (`0.2.5`), `adonm/blood-wayland-shm` (`0.3.0`) | WOFF1/2 decoding; TrueType/CFF/CFF2/COLR v0+v1/CBDT shaping & rasterization + UAX#9 BiDi + clock-sweep LRU `GlyphCache`; HiDPI `wl_shm` + multi-rect damage + SIMD BGRA8/color compositor | `woff` and `font_raster` are pure `caps: []` (used directly inside `pkg/layout`); `dlopen` isolated to `wayland_shm` (`allow_ffi: true`) |
| **Tier 2** | In-repo `pkg/*` (15 packages) + external [`adonm/blood-js`](https://github.com/adonm/blood-js) (`web_js`, `wasm_js`; opt-in `js_blood_aot`/`js_aot_dl` in `tools/js-bench`) | Unified pure-Blood web engine (`web_cap`, `web_html`, `css`, `layout`, `paint`, `webidl`, `browser_ipc`, `tab_plan`, `web_runtime`, `web_storage`, `browser`, `automation`, `vixen_driver`, `conformance`, `net-ipc`) + standalone ES2025/Wasm engine | `10/15` in-repo `pkg/*` packages pure `caps: []` (`0` unsafe, `0` extern); `web_storage` `[.Clock, .Fs, .Random, .Stdio]`; `browser` & `automation` `[.Clock, .Fs, .Random, .Stdio, .Scheduler]`; `vixen_driver` adds `.Net`; `net-ipc` `[.Clock, .Fs, .Net, .Process, .Random, .Scheduler]`; `web_js`/`wasm_js` pure `caps: []` |
| **Tier 3** | `app/` (`vixen`), `bin/vixen-net`, `bin/vixen-tab`, `tools/*` (`dev`, `wpt-runner`, `js-bench`, `blood-headless`) | 3-binary multi-process browser shell, tiled compositor, `vixen://` UI, 433-case conformance gate, and pure-Blood workspace/WPT/bench/headless CLIs | Strict separation across `vixen`, `vixen-net`, and `caps: [.Stdio]`-only `vixen-tab` |

---

## 3. Architectural Layering & Bandage Boundaries

`bandage.toml` enforces a top-down dependency DAG across all workspace namespaces (each namespace may depend only on namespaces listed below it), checked on every PR with `bandage audit --base main` (`new-access = "error"`, `boundary-violation = "error"`, `package-cycle = "error"`):

1. **Workspace CLIs & product shell:** `dev`, `vixen`, `wpt_runner`, `js_bench`, `blood_headless`, `vixen.conformance`, `vixen_tab`, `vixen_net`, `vixen.net_ipc`
2. **Driver & headless automation:** `vixen_driver` → `automation` (CDP / WebDriver BiDi / 18-tool MCP)
3. **Browser integration & tab planning:** `browser` (I/O) → `tab_plan` (`caps: []`, shared by `browser` and `vixen-tab`)
4. **DOM / CSSOM / Web APIs runtime:** `web_runtime` (`caps: []`, bridges `blood-js` `web_js`/`wasm_js` to DOM/CSSOM/WebIDL)
5. **Core pure rendering engines:** `paint` → `layout` → `css` (all `caps: []`)
6. **Storage & HTML5 parsing:** `web_storage` (I/O) / `web_html` (`caps: []`, over upstream Blood `pkg/html`)
7. **Zero-dependency base layer:** `browser_ipc` → `webidl`, `web_cap` (all `caps: []`)

Hard `[[boundary]]` rules prevent `web_cap` and `webidl` from depending upward on any engine layer, and restrict `web_storage` access strictly to `browser`, `vixen`, and `vixen_net`.

---

## 4. Multi-Process Site Isolation & Binary IPC

<p align="center">
  <img src="assets/diagrams/multiprocess-isolation.svg" alt="Vixen Multi-Process Capability-Enforced Site Isolation" />
</p>

Vixen splits browsing into three OS processes communicating over `std.sys.PipeChild` using negotiated length-prefixed binary (`VNB\x01` / `VTB\x01`) and JSON IPC frames (`pkg/browser_ipc`, `caps: []`):

| Binary | Granted Capabilities | Responsibilities |
|---|---|---|
| **`vixen`** (`app/`) | UI/Window FFI (`ui`, `wayland_shm`) + Process Supervisor | Direct tiled `DisplayList` compositor, `ProcessSupervisor` (per-origin spawn, crash containment & transparent respawn), `PermissionPolicy` audit trail, strict origin routing (`site_key_for_url`), `IpcHttpClient` + `SubFetch` SSRF enforcement |
| **`vixen-net`** (`bin/vixen-net`) | `[.Clock, .Env, .Fs, .Net, .Process, .Random, .Scheduler, .Stdio]` (zero FFI) | Sole process permitted to open network sockets. Concurrent `PoolTasks` multiplexed fetcher (`FetchBatch`), TLS + HTTP/1.1 + Brotli/Gzip/Zstd, intermediate `3xx` `Set-Cookie` forwarding, RFC 6265bis `CookieJar`, persistent `bsqlite` + blob RFC 9111 `DiskHttpCache` (ETag/Vary/SWR/LRU), zero-base64 `VNB\x01` binary responses. Zero UI, JS, DOM, CSS, or Paint. |
| **`vixen-tab`** (`bin/vixen-tab`) | **`[.Stdio]` ONLY** (zero FFI) | One OS process per origin. Runs HTML5 parser, DOM, CSS, Layout, `blood-js` ES2025 VM, `web_runtime`, and Paint; emits `VTB\x01` raw binary `DisplayList` envelopes with BLAKE3 digests over stdio. Subresource `fetch()` calls are brokered via `SubFetchReq` → `vixen` (SSRF-checked) → `vixen-net`. |

**IPC & Sandbox Primitives (`pkg/browser_ipc`, `caps: []`):**
- **`VNB\x01` / `VTB\x01` binary wire framing:** Eliminates JSON/base64 overhead for network payloads and `DisplayList` frames while verifying integrity with BLAKE3 digests.
- **Authenticated `linear struct ShmRing` & sealed `BlobRef`:** Aligned SPSC ring with CRC32C + BLAKE3 keyed MAC + epoch/monotonic sequence binding to authenticate origin/PID tokens and reject bit corruption or replay; sealed `memfd` (`F_SEAL_SEAL|SHRINK|GROW|WRITE`) bounds checks for zero-copy frame/display-list handoff.
- **`SandboxPlan` (compile-time vs. OS-kernel boundary):** Today, Blood enforces `vixen-tab`'s `caps: [.Stdio]` at **compile time**, and `SandboxPlan` builds, validates, evaluates, and attests Landlock ABI v4–v6 deny-all rulesets + seccomp-BPF filters in pure Blood (`vixen://processes`). Live OS-kernel installation (`PR_SET_NO_NEW_PRIVS` + `landlock_restrict_self` + `seccomp(SECCOMP_SET_MODE_FILTER)` at `PipeChild` spawn) is tracked in [`ROADMAP.md`](ROADMAP.md) (Track E2).

---

## 5. Flat-Arena Rendering, Typography & Script Pipeline

<p align="center">
  <img src="assets/diagrams/engine-pipeline.svg" alt="Flat-Arena Rendering and Script Pipeline" />
</p>

Every engine stage consumes borrowed slices or mutates one owned arena and produces an explicit value:

1. **Fetch & Cache (`web_cap` + `web_storage` + `vixen-net`):** WHATWG `Url` parsing (`100%` WPT), HTML charset sniffing, decompression, `PermissionPolicy` (`origin × SiteCapability`), concurrent `FetchBatch`, and persistent RFC 9111 `DiskHttpCache`.
2. **HTML5 Parse (`web_html`):** Single-parse per navigation over upstream Blood `pkg/html` (WHATWG tree builder + adoption agency, `100%` `html5lib`), writing into a flat `Arena { nodes: Vec<Node> }` addressed by `NodeId(u32)`.
3. **Script & Web APIs (`blood-js` + `web_runtime` + `webidl`):** External standalone `blood-js` (`web_js` NaN-boxed 3-address Register VM, 4-way `ChainIc`, lazy PreParser, incremental tri-color GC, `BJSS` v1 snapshots, `100%` Test262 across ES2025 core + Temporal + Intl402 + Annex B + Modules + SAB/Atomics + ShadowRealm; plus `wasm_js`) wired to in-repo `pkg/web_runtime` (DOM, Shadow DOM, Observers, Custom Elements v1, CSSOM, Web Animations, Fetch, Streams, Encoding, WebCrypto, realm-aware `postMessage`/iframe lifecycle) and the live `pkg/webidl/registry.blood` host bridge.
4. **Style Cascade (`css` + `web_runtime`):** Selectors L4, CSS Color 4/5 (via Blood `pkg/color`), easing/animations (via Blood `pkg/motion`), `@layer`/`@scope`/`@container`/`@supports`/`@function`/Nesting, `font-family`/`font-display`, Bloom-filtered `RuleIndex`, `CssCqMemo` & `@scope` caches, producing `Tree { styles: Vec<ComputedStyle> }` parallel to `Arena.nodes`.
5. **Layout & Unified Typography (`layout` + `font_raster`):** Pure `caps: []` `DisplayDoc` & incremental `FragmentTree` builder (BFC margin collapsing, Flexbox, 2D Grid, Tables, Floats, Positioned, containment, CSSOM geometry metrics) with `layout.TextMeasurer` backed directly by `blood-font-raster` `FaceSet` + clock-sweep LRU `GlyphCache` (`<0.02 px` layout-vs-paint drift, `100%` repeat-pass cache hit). Supports TrueType, CFF/CFF2 `.otf`, COLR v0/v1 + CBDT color emoji, UAX#9 BiDi, and concurrent `@font-face` (`std.tasks.par_map`) `font-display: swap` incremental relayout.
6. **Direct Tiled Paint & Composite (`paint` + `app/render.blood` + `wayland_shm`):** Flat `DisplayList` (gradients, analytical SDF box-shadows, styled borders, outlines, transforms, opacity, SVG via Blood `pkg/svg`, Canvas2D) rendered directly into a viewport-culled `64×64` tiled `TileCache` surface (no per-op `ui.View` widget expansion), with RGBA color-glyph blitting and `wl_surface_damage_buffer` presentation.
7. **Headless Automation (`automation` + `vixen_driver` + `blood-headless`):** Loopback CDP (Bloodwright Tier-A/B), full WebDriver BiDi (`session`, `browsingContext`, `network`, `storage`, `script`, `input`, `log`), 18-tool live MCP (`pkg/mcp` + `pkg/mcp.stdio` + `pkg/jsonrpc`), and AI-ready Markdown / a11y / JSON / layout-audit extraction.

---

## 6. Workspace Layout & Verification

| Path | Namespace | Caps | Role |
|---|---|---|---|
| `app/` | `vixen` | UI/Wayland FFI + Host | Desktop shell, direct tiled compositor, `ProcessSupervisor`, DevTools Console REPL, `vixen://` pages, CLI (`--extract`, `--mcp`, `serve --cdp/--bidi`, `--headless`, `--isolated`, `--processes`, `--dump`, `--paint`, `--screenshot`, `--conformance`, `--js`) |
| `bin/vixen-net` | `vixen_net` | `[.Clock, .Env, .Fs, .Net, .Process, .Random, .Scheduler, .Stdio]` | HTTP/2 ALPN + multiplexed batch, live WS/SSE `NetBroker`, cookie, and persistent RFC 9111 disk-cache daemon |
| `bin/vixen-tab` | `vixen_tab` | **`[.Stdio]`** | Compile-time sandboxed per-origin renderer (`VTB\x01` binary `DisplayList`) |
| `pkg/web_cap`, `web_html`, `css`, `layout`, `paint`, `webidl`, `browser_ipc`, `tab_plan`, `web_runtime`, `conformance`, `net-ipc` | engine namespaces | `caps: []` (pure, `0` unsafe) | Core pure-Blood web engine, IPC codecs, tab planner, and 433-case conformance gate |
| `pkg/web_storage`, `browser`, `automation`, `vixen_driver` | I/O engine namespaces | Explicit `caps` (`0` unsafe) | Persistent `bsqlite` + disk HTTP cache, headless multi-tab engine, CDP/BiDi/MCP automation, loopback WS/HTTP driver |
| `tools/dev`, `wpt-runner`, `js-bench`, `blood-headless` | tool namespaces | Explicit `caps` (`js-bench` opt-in AOT FFI) | Pure-Blood workspace CLI (`dev`), WPT runner (Round 2, Expanded, Round 3), JS/browser benchmarks, standalone headless server |
| `workspace.blood` + `scripts/dev.sh` + `.github/workflows/ci.yml` | — | — | Pins Blood `0.0.28` + transitive `Grant`s; `scripts/dev.sh` delegates to `tools/dev` (`.tmp/vixen-dev`); CI runs Linux/macOS `verify`, real-testharness `wpt-canary` (`42/42`), and `bandage` |

---

## 7. Blood Alignment Matrix (Adopted vs. Planned)

Vixen leans heavily on Blood's type and capability system; this matrix reflects Wave 4 adoption on Blood `0.0.28` alongside remaining [`ROADMAP.md`](ROADMAP.md) alignment targets:

| Blood `0.0.28` Capability | Current State in Vixen | Remaining Alignment |
|---|---|---|
| `caps` / `test_caps` / `Grant` / `audit-safety` | **All `18/18` audited packages sealed** (`10/18` pure `caps: []`; `bin/vixen-tab` `[.Stdio]` only; explicit `caps` on `conformance`, `net-ipc`, `app`); `workspace.blood` grants | Narrow `vixen_net_ipc` pure wire types vs. HTTP I/O |
| `linear` types + `defer`/`errdefer` | **`27` linear types** (`TabProc`, `NetProc`, `TabProcEntry`, `ProcessSupervisor`, `NetBroker`, `IdbStore`, `GpuTileAtlas`, `AtlasTileRes`, `AtlasSlot`, `CompiledAtlasPipe`, `WaylandSurface`, `GpuSurface`, `GpuTextureLease`, `UringRetiringFd`, `BrowserMetrics`, `ShmRing`, `BlobLease`, `SandboxGuard`, `BrowserDb`, `DiskHttpCache`, `ActiveDiskCache`, `ClientConn`, `CdpSession`, `BidiSession`, `IpcTabMsg`, `IpcNetMsg`, `IpcWsSseMsg`) | Keep all new OS/IPC/GPU handles linear |
| `std.SecureMap` (SipHash-1-3) | `198` refs across `23` files (`web_cap`, `css`, `net-ipc`, `vixen-net`, `web_storage`, `automation`) | Audit remaining untrusted DOM/JS attribute maps in `web_runtime` |
| `provide { std.mem.Arena }` scratch regions | `12` regions across `6` files (`web_html`, `browser_ipc`, `net-ipc`, `layout`) | Expand to per-frame cascade & paint scratch allocations |
| `@derive(std.SoA)` & `@cold` / `@inline(never)` | `14` `@derive(std.SoA)` layouts (`FragmentBounds`, `RuleIndex`, `paint` spatial index); `64` `@cold` annotations; hot-path zero-clone sweep in `web_runtime`/`css` | Continue `blood profile`-guided allocation tuning |
| `requires { }` / `ensures { }` contracts | `61` checked contracts across `10` files (`web_html`, `browser_ipc`, `layout`, `paint`, `web_storage`) | Expand contracts on remaining eviction & compositor bounds |
| `@derive(bind.Pack)` + `Bytes.write_spare` | `43` refs unifying `VTB\x01`/`VNB\x01` IPC, `DisplayList`, and `DiskHttpCache` metadata | Retire remaining legacy JSON fallback paths |
| `std.sys.Poll` / `Uring` + `std.tasks` | `std.sys.Poll` + Linux `std.sys.Uring` (`UringRetiringFd`) in `vixen_driver`; `H2Transport` + `NetBroker` + `PoolTasks`/`for_n_bounded` + `Tasks.Deterministic` in `vixen-net`; `CachePadded` + `par_for_chunks_mut` in `paint/tile_cache` & `css/par_cascade` | Expand parallel layout/paint workers & GPU atlas presentation |
| `pkg/verify` + `@budget` + `blood bench`/`profile` | All `8` core packages use `verify` (incl. `verify.breaks`); `47` `@budget` gates; `91` `pub fn bench_*` fns + `blood bench --save/--compare`; `--guard`/`--asan`/`--tsan`/`--ubsan`/`--fuzz` CI & nightly | Maintain zero sanitizer/budget regressions |
| `bandage` (`0.3.2`) & `blood lint` gate | **`0` Bandage findings (`0` errors, `0` warnings, `0` advice, `0` complexity) & `0` `blood lint` warnings across `290` files**, **`0.0%` duplication**; `bandage-baseline.json` at `0`, `duplication.threshold = 1.0%` | Promote CI quality gate to `--fail-on advice` |
| Toolchain & `.Blood` stdlib ecosystem | `28` direct `.Blood` packages (incl. `gpu`, `shader`, `cache`, `metrics`, `log`); native `workspace.blood` (`toolchain`) + `blood toolchain` (Thorn retired) | Adopt audited `pkg/crypto` (`crypto.awslc / tls.awslc`) when available upstream |