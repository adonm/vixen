# Vixen Architecture

Vixen is a **100% Blood, capability-gated, multi-process web browser** shell (`39.5k` LOC across `42` `.blood` files and `5` workspace packages) built on **Blood `0.0.28`** and powered by the standalone pure-Blood web engine [`adonm/blood-web`](https://github.com/adonm/blood-web) (`298.6k` LOC across `12` engine packages + `4` tools):

- **5 in-repo shell & runtime packages** (`app/` `vixen`, `bin/vixen-net`, `bin/vixen-tab`, `pkg/conformance`, `pkg/net-ipc`)
- **Standalone [`adonm/blood-web`](https://github.com/adonm/blood-web)** (`12` pure-Blood engine & automation packages: `web_cap`, `web_html`, `css`, `layout`, `paint`, `browser_ipc`, `tab_plan`, `web_runtime`, `web_storage`, `browser`, `automation`, `vixen_driver` — plus `tools/dev`, `tools/wpt-runner`, `tools/js-bench`, `tools/blood-headless`)
- **Standalone [`adonm/blood-js`](https://github.com/adonm/blood-js)** (`web_js`, `wasm_js`) and **[`adonm/blood-http-cache`](https://github.com/adonm/blood-http-cache)** (`http_cache`, `http_cache_disk`, `web_storage`, `web_encoding`, `web_cookies`)
- **Tier-1 pure-Blood leaf crates** (`blood-woff`, `blood-font-raster`, `blood-wayland-shm`) + official Blood first-party packages (`source: .Blood`, incl. `gpu` & `shader`)

---

## 1. Core Blood-Native Design Principles

1. **Zero `unsafe` in the web engine:** All `12` engine packages in [`adonm/blood-web`](https://github.com/adonm/blood-web), [`adonm/blood-http-cache`](https://github.com/adonm/blood-http-cache), [`adonm/blood-js`](https://github.com/adonm/blood-js) (`web_js`, `wasm_js`, `wasm`, `js_aot_core`), both worker binaries (`bin/vixen-tab`, `bin/vixen-net`), `pkg/conformance`, and `pkg/net-ipc` contain zero `unsafe` and zero `extern`/`ffi`. Native FFI is quarantined strictly to the desktop window host in `app/` (`ui` with `allow_callbacks: ["blood_ui_live_relayout_cb"]` and `wayland_shm` with `caps: [.Fs, .Clock]`).
2. **Compile-time capability enforcement & layered boundaries:** Side effects flow through Blood's `service` / `layer` / `needs` / `fails` system (`web_cap.Net`, `web_cap.AssetNet`, `web_runtime.Fetch`, `automation.PageNavigator`, `automation.PageCapture`), per-package `caps` / `test_caps`, root `workspace.blood` transitive `Grant`s (`["http", "schedule"]`, `["http", "tls.io"]`, `["http_cache_disk", "bsqlite"]`, `["automation", "mcp.stdio"]` with `source: .Blood`), and `bandage.toml` top-down `layers` + `new-access = "error"`. `bin/vixen-tab` declares `caps: [.Stdio]` **only** — the compiler refuses any `.Net`, `.Fs`, `.Process`, `.Env`, or FFI call inside the renderer.
3. **Flat arenas, `@derive(Copy)` handles, and zero-RC ownership:** DOM (`NodeId`), CSS (`Tree`), Layout (`DisplayDoc`, `FragmentTree`), Paint (`DisplayList`), and JS (`Heap` `ObjId`/`StrId`/`FnId`) live in contiguous typed `Vec`s addressed by `u32` handles. Blood has no GC or hidden reference counting: engine APIs borrow by default (`view`, `get_view`), mark mutation/ownership explicitly (`mut`/`move`), and use `linear` types (`TabProc`, `NetProc`, `ProcessSupervisor`, `NetBroker`, `WaylandSurface`, `GpuSurface`, `GpuTextureLease`, `ShmRing`, `BrowserDb`, `DiskHttpCache`, `ClientConn`, `IpcNetMsg`, `IpcTabMsg`, `IpcWsSseMsg`) with `defer`/`errdefer` for deterministic resource release.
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
| **Tier 0** | Blood `0.0.28` `std` + official `.Blood` packages (`html`, `http`, `tls`, `brotli`, `cache`, `color`, `gpu`, `shader`, `motion`, `svg`, `image`, `pdf`, `syntax`, `fuzzy`, `regex`, `xml`, `toml`, `config`, `log`, `metrics`, `time`, `bsqlite`, `jsonrpc`, `mcp`, `mcp.stdio`, `ui`, `ui.tokens`, `verify`) | Standard library, `std.tasks`, `std.simd`, `std.bytes`, `std.hash` (BLAKE3), codecs, storage, networking, MCP, desktop UI, and PBT/verification | Explicit `Dep { caps }` + root `workspace.blood` `Grant` chains; FFI restricted to `ui` |
| **Tier 1** | `adonm/blood-woff`, `adonm/blood-font-raster`, `adonm/blood-wayland-shm`, [`adonm/blood-http-cache`](https://github.com/adonm/blood-http-cache) | WOFF1/2 decoding; TrueType/CFF/CFF2/COLR v0+v1/CBDT shaping & rasterization + UAX#9 BiDi + `GlyphCache`; HiDPI `wl_shm` + SIMD compositor; WHATWG Encoding, RFC 6265bis cookies, RFC 9111 `DiskHttpCache`, and `web_storage` | Leaf parsers/rasterizers/codecs are pure `caps: []`; `dlopen` isolated to `wayland_shm` (`allow_ffi: true`) |
| **Tier 2** | [`adonm/blood-web`](https://github.com/adonm/blood-web) (`12` engine packages + `4` tools) + [`adonm/blood-js`](https://github.com/adonm/blood-js) (`web_js`, `wasm_js`) | Standalone pure-Blood web engine (`web_cap`, `web_html`, `css`, `layout`, `paint`, `webidl`, `browser_ipc`, `tab_plan`, `web_runtime`, `browser`, `automation`, `vixen_driver`) + standalone ES2025/Wasm engine + WPT/bench/headless CLIs | `9/12` `blood-web` engine packages pure `caps: []` (`0` unsafe, `0` extern); `browser` & `automation` `[.Clock, .Fs, .Random, .Stdio, .Scheduler]`; `vixen_driver` adds `.Net`; `web_js`/`wasm_js` pure `caps: []` |
| **Tier 3** | **This repo (`adonm/vixen`)**: `app/` (`vixen`), `bin/vixen-net`, `bin/vixen-tab`, `pkg/conformance`, `pkg/net-ipc` | Thin 3-binary multi-process browser shell, tiled compositor, `vixen://` UI, network IPC daemon, and 433-case conformance gate | Strict separation across `vixen`, `vixen-net`, and `caps: [.Stdio]`-only `vixen-tab` |

---

## 3. Architectural Layering & Bandage Boundaries

`bandage.toml` enforces a top-down dependency DAG across Vixen's 5 shell/runtime namespaces (while `adonm/blood-web`'s own `bandage.toml` enforces the 12-package engine DAG and hard storage/base boundaries), checked on every PR with `bandage audit --base main` (`new-access = "error"`, `boundary-violation = "error"`, `package-cycle = "error"`):

1. **Desktop shell & coordinator (`vixen` / `app/`):** Wayland/GPU window host, tiled compositor, `ProcessSupervisor`, `vixen://` UI, unified CLI
2. **Workers, conformance & network IPC:** `vixen.conformance` (`caps: []`), `vixen_tab` (`caps: [.Stdio]`), `vixen_net`, `vixen.net_ipc`
3. **Standalone engine (`adonm/blood-web`):** `vixen_driver` → `automation` → `browser` → `tab_plan` → `web_runtime` → `paint` → `layout` → `css` → `web_html` → `browser_ipc` → `webidl`, `web_cap`

---

## 4. Multi-Process Site Isolation & Binary IPC

<p align="center">
  <img src="assets/diagrams/multiprocess-isolation.svg" alt="Vixen Multi-Process Capability-Enforced Site Isolation" />
</p>

Vixen splits browsing into three OS processes communicating over `std.sys.PipeChild` using negotiated length-prefixed binary (`VNB\x01` / `VTB\x01`) and JSON IPC frames (`browser_ipc` from `blood-web`, `caps: []`):

| Binary | Granted Capabilities | Responsibilities |
|---|---|---|
| **`vixen`** (`app/`) | UI/Window FFI (`ui`, `wayland_shm`) + Process Supervisor | Direct tiled `DisplayList` compositor, `ProcessSupervisor` (per-origin spawn, crash containment & transparent respawn), `PermissionPolicy` audit trail, strict origin routing (`site_key_for_url`), `IpcHttpClient` + `SubFetch` SSRF enforcement |
| **`vixen-net`** (`bin/vixen-net`) | `[.Clock, .Env, .Fs, .Net, .Process, .Random, .Scheduler, .Stdio]` (zero FFI) | Sole process permitted to open network sockets. Concurrent `PoolTasks` multiplexed fetcher (`FetchBatch`), HTTP/2 ALPN + HTTP/1.1 + live WS/SSE `NetBroker` + Brotli/Gzip/Zstd, intermediate `3xx` `Set-Cookie` forwarding, RFC 6265bis `CookieJar`, persistent `bsqlite` + blob RFC 9111 `DiskHttpCache` (ETag/Vary/SWR/LRU), zero-base64 `VNB\x01` binary responses. Zero UI, JS, DOM, CSS, or Paint. |
| **`vixen-tab`** (`bin/vixen-tab`) | **`[.Stdio]` ONLY** (zero FFI) | One OS process per origin. Runs HTML5 parser, DOM, CSS, Layout, `blood-js` ES2025 VM, `web_runtime`, and Paint; emits `VTB\x01` raw binary `DisplayList` envelopes with BLAKE3 digests over stdio. Subresource `fetch()` calls are brokered via `SubFetchReq` → `vixen` (SSRF-checked) → `vixen-net`. |

**IPC & Sandbox Primitives (`browser_ipc` + `c/vixen_sandbox_preload.c`):**
- **`VNB\x01` / `VTB\x01` binary wire framing:** Eliminates JSON/base64 overhead for network payloads and `DisplayList` frames while verifying integrity with BLAKE3 digests.
- **Authenticated `linear struct ShmRing` & sealed `BlobRef`:** Aligned SPSC ring with CRC32C + BLAKE3 keyed MAC + epoch/monotonic sequence binding to authenticate origin/PID tokens and reject bit corruption or replay; sealed `memfd` (`F_SEAL_SEAL|SHRINK|GROW|WRITE`) bounds checks for zero-copy frame/display-list handoff.
- **`SandboxPlan` (compile-time + OS-kernel enforcement):** Blood enforces `vixen-tab`'s `caps: [.Stdio]` at **compile time**, and at launch the coordinator applies `PR_SET_NO_NEW_PRIVS` + Landlock ABI v6 deny-all + seccomp-BPF (`kill-process`, 44 syscalls / 73 BPF instructions) via `libvixen_sandbox.so` (verified via `/proc/<pid>/status`), while keeping `bin/vixen-tab` strictly `caps: [.Stdio]` and zero FFI.

---

## 5. Flat-Arena Rendering, Typography & Script Pipeline

<p align="center">
  <img src="assets/diagrams/engine-pipeline.svg" alt="Flat-Arena Rendering and Script Pipeline" />
</p>

Every engine stage (hosted in `adonm/blood-web`, `adonm/blood-http-cache`, and `adonm/blood-js`) consumes borrowed slices or mutates one owned arena and produces an explicit value:

1. **Fetch & Cache (`web_cap` + `web_storage` + `vixen-net`):** WHATWG `Url` parsing (`100%` WPT), HTML charset sniffing (`web_encoding`), decompression, `PermissionPolicy`, concurrent `FetchBatch`, and persistent RFC 9111 `DiskHttpCache`.
2. **HTML5 Parse (`web_html`):** Single-parse per navigation over upstream Blood `pkg/html` (WHATWG tree builder + adoption agency, `100%` `html5lib`), writing into a flat `Arena { nodes: Vec<Node> }` addressed by `NodeId(u32)`.
3. **Script & Web APIs (`blood-js` + `web_runtime` + `webidl`):** External standalone `blood-js` (`web_js` NaN-boxed 3-address Register VM, 4-way `ChainIc`, lazy PreParser, incremental tri-color GC, `BJSS` v1 snapshots, `100%` Test262 across 8 suites; plus `wasm_js`) wired to `web_runtime` (DOM, Shadow DOM, Observers, Custom Elements v1, CSSOM, Web Animations, Fetch, Streams, Encoding, WebCrypto, realm-aware `postMessage`/iframe lifecycle) and `webidl`.
4. **Style Cascade (`css` + `web_runtime`):** Selectors L4, CSS Color 4/5 (`pkg/color`), easing/animations (`pkg/motion`), `@layer`/`@scope`/`@container`/`@supports`/`@function`/Nesting, `font-family`/`font-display`, Bloom-filtered `RuleIndex`, `CssCqMemo` & `@scope` caches.
5. **Layout & Typography (`layout` + `blood-font-raster` + `blood-woff`):** BFC, Flexbox, 2D Grid & Subgrid, Tables, Floats, Positioned, Anchor Positioning, `TextMeasurer` with real proportional font metrics, UAX#9 BiDi, and `DisplayDoc` / `FragmentTree`.
6. **Paint & Direct Tiled Compositor (`paint` + `blood-wayland-shm` + `app/`):** Flat `DisplayList` (gradients, shadows, borders, transforms, Canvas2D, SVG, hit-testing), `64×64` tiled `ViewportCompositor` with dirty-rect invalidation, and HiDPI Wayland `wl_shm` presentation.

---

## 6. Workspace Map (`5` Packages in `adonm/vixen`)

| Path | Namespace | Capabilities | Role |
|---|---|---|---|
| `app/` | `vixen` | UI FFI (`ui`, `wayland_shm`) + coordinator caps | Native desktop window, direct tiled compositor, `ProcessSupervisor`, `vixen://` pages, unified CLI (`serve --cdp`/`--bidi`, `--mcp`, `--extract`, `--isolated`, `--processes`, `--dump`, `--paint`, `--screenshot`, `--conformance`, `--js`) |
| `bin/vixen-net` | `vixen_net` | `[.Clock, .Env, .Fs, .Net, .Process, .Random, .Scheduler, .Stdio]` | HTTP/2 ALPN + multiplexed batch, live WS/SSE `NetBroker`, cookie, and persistent RFC 9111 disk-cache daemon |
| `bin/vixen-tab` | `vixen_tab` | **`[.Stdio]`** | Compile-time sandboxed per-origin renderer (`VTB\x01` binary `DisplayList`) |
| `pkg/conformance` | `vixen.conformance` | `caps: []` | 433-case 6-suite built-in conformance gate |
| `pkg/net-ipc` | `vixen.net_ipc` | `[.Clock, .Fs, .Net, .Process, .Random, .Scheduler]` | Network IPC framing + `http`/`brotli` helpers |
| `workspace.blood` + `scripts/dev.sh` + `.github/workflows/` | — | — | Pins Blood `0.0.28` + transitive `Grant`s; CI runs Linux/macOS `verify`, Bloodwright smoke, `bandage`, and `bloody` docs checks |

Engine packages (`web_cap`, `web_html`, `css`, `layout`, `paint`, `browser_ipc`, `tab_plan`, `web_runtime`, `web_storage`, `browser`, `automation`, `vixen_driver`) and engine tools (`tools/dev`, `tools/wpt-runner`, `tools/js-bench`, `tools/blood-headless`) live in standalone [`adonm/blood-web`](https://github.com/adonm/blood-web), with leaf protocol/spec crates in `adonm/blood-js`, `adonm/blood-webidl`, `adonm/blood-http-cache`, `adonm/blood-sandbox-ipc`, `adonm/blood-crypto`, `adonm/blood-font`, and `adonm/blood-wayland-shm`.

---

## 7. Blood Alignment Matrix (Adopted vs. Planned)

Vixen and `blood-web` lean heavily on Blood's type and capability system; this matrix reflects Wave 4 adoption on Blood `0.0.28` alongside remaining [`ROADMAP.md`](ROADMAP.md) alignment targets:

| Blood `0.0.28` Capability | Current State across Vixen + `blood-web` | Remaining Alignment |
|---|---|---|
| `caps` / `test_caps` / `Grant` | Explicit `caps` sealed on all packages (`bin/vixen-tab` `[.Stdio]` only; `pkg/conformance` `caps: []`; `8/12` `blood-web` packages pure `caps: []`); `workspace.blood` grants | Narrow `vixen_net_ipc` pure wire types vs. HTTP I/O |
| `linear` types + `defer`/`errdefer` | **`27` linear types** (`TabProc`, `NetProc`, `TabProcEntry`, `ProcessSupervisor`, `NetBroker`, `IdbStore`, `GpuTileAtlas`, `AtlasTileRes`, `AtlasSlot`, `CompiledAtlasPipe`, `WaylandSurface`, `GpuSurface`, `GpuTextureLease`, `UringRetiringFd`, `BrowserMetrics`, `ShmRing`, `BlobLease`, `SandboxGuard`, `BrowserDb`, `DiskHttpCache`, `ActiveDiskCache`, `ClientConn`, `CdpSession`, `BidiSession`, `IpcTabMsg`, `IpcNetMsg`, `IpcWsSseMsg`) | Keep all new OS/IPC/GPU handles linear |
| `std.SecureMap` (SipHash-1-3) | HashDoS defense across `web_cap`, `css`, `net-ipc`, `vixen-net`, `web_storage`, `automation` | Audit remaining untrusted DOM/JS attribute maps in `web_runtime` |
| `provide { std.mem.Arena }` scratch regions | Scoped scratch arenas in `web_html`, `browser_ipc`, `net-ipc`, `layout` | Expand to per-frame cascade & paint scratch allocations |
| `@derive(std.SoA)` & `@cold` / `@inline(never)` | `SoA` layouts (`FragmentBounds`, `RuleIndex`, `paint` spatial index) and `@cold` error-path hints | Continue `blood profile`-guided allocation tuning |
| `requires { }` / `ensures { }` contracts | Checked contracts across `web_html`, `browser_ipc`, `layout`, `paint`, `web_storage` | Expand contracts on remaining eviction & compositor bounds |
| `@derive(bind.Pack)` + `Bytes.write_spare` | Binary codecs unifying `VTB\x01`/`VNB\x01` IPC, `DisplayList`, and `DiskHttpCache` metadata | Retire remaining legacy JSON fallback paths |
| `std.sys.Poll` / `Uring` + `std.tasks` | `std.sys.Poll` + Linux `std.sys.Uring` in `vixen_driver`; `H2Transport` + `NetBroker` + `PoolTasks`/`for_n_bounded` + `Tasks.Deterministic` in `vixen-net`; `CachePadded` + `par_for_chunks_mut` in `paint`/`css` | Expand parallel layout/paint workers & GPU atlas presentation |
| `pkg/verify` + `@budget` + `blood bench`/`profile` | `pkg/verify` + `verify.breaks` + `@budget` gates + `blood bench` suites in `blood-web`; hardened `--guard`/`--asan` CI & nightly | Maintain zero sanitizer/budget regressions |
| `bandage` & `blood lint` gate | **`0` Bandage findings & `0` `blood lint` warnings (`0.0%` duplication)** across both `vixen` (`43` files) and `blood-web` (`226` files) | Promote CI quality gate to `--fail-on advice` |
| Toolchain & `.Blood` stdlib ecosystem | Official `.Blood` packages (`html`, `http`, `tls`, `brotli`, `cache`, `color`, `gpu`, `shader`, `motion`, `svg`, `image`, `pdf`, `bsqlite`, `mcp`, `ui`, `verify`, etc.); native `workspace.blood` `toolchain` | Adopt audited `pkg/crypto` (`crypto.awslc / tls.awslc`) when available upstream |