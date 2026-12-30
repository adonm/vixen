# Vixen Architecture

Vixen is a **100% Blood, capability-gated, multi-process web browser** and unified web-engine monorepo (`300.8k` LOC in-repo: 13 `pkg/*` packages, 4 `tools/*`, 5 shell packages, 3 binaries) integrating **Tier 2** engine packages directly under `pkg/*`, external JS/Wasm runtimes pinned to [`adonm/blood-web@v0.14.0`](https://github.com/adonm/blood-web), and **Tier 1** standalone leaf platform crates.

---

## 1. Core Design Principles

1. **Zero `unsafe` in the web engine:** Every local engine package under `pkg/*` (`web_cap`, `web_html`, `css`, `layout`, `paint`, `webidl`, `browser_ipc`, `web_storage`, `web_runtime`, `browser`, `automation`), external `js`/`wasm`, and the renderer binary (`bin/vixen-tab`) contain zero `unsafe`. Native windowing FFI is quarantined in `app/` and `blood-wayland-shm`; external `js-blood-aot`'s single audited `dl_loader` FFI is opt-in tooling and is never linked into Vixen binaries.
2. **Compile-time capability enforcement:** Blood's `service` / `layer` / `needs` / `fails` system and per-package `caps` manifests turn trust boundaries into type-checked invariants. A renderer that declares `caps: [.Stdio]` cannot link or invoke `.Net`, `.Fs`, `.Process`, `.Env`, or FFI.
3. **Flat arenas over pointer graphs:** DOM trees, computed styles, layout boxes, display lists, JS ASTs, and JS heap values live in contiguous `Vec` arenas indexed by `@derive(Copy)` `u32` handles (`NodeId`, `BlockId`, `ObjId`, `StrId`, `FnId`). No `Rc`, no reference cycles, predictable cache locality.
4. **Explicit effect injection for deterministic testing:** Engine stages declare empty `needs` (or explicit `needs { Net, Fs, Clock }`). Production installs live layers; tests swap in `Net.Offline`, `http.Client.Stub`, `MemFs`, and `Clock.Fixed` via `provide {}`.
5. **Minimal link surface:** On Linux `x86_64`, all three binaries link solely against `libc.so.6` and `libm.so.6` — typography (`blood-woff`, `blood-font-raster`), 2D compositing (`blood-wayland-shm`), and crypto (`web_crypto*`) are pure Blood.

---

## 2. Three-Tier Ecosystem

<p align="center">
  <img src="assets/diagrams/ecosystem-tiers.svg" alt="3-Tier Zero-Unsafe Blood Browser Stack" />
</p>

| Tier | Repository | Role | Trust / Capability Profile |
|---|---|---|---|
| **Tier 1** | `blood-woff`, `blood-font-raster@v0.2.2`, `blood-wayland-shm@v0.3.2` | Standalone font decoding, OpenType shaping/rasterization, Wayland `wl_shm` + SIMD BGRA8 compositor | Zero web-engine coupling; `dlopen` isolated to `wayland_shm` |
| **Tier 2** | [`vixen` `pkg/*`](https://github.com/adonm/vixen) + external [`blood-web@v0.14.0`](https://github.com/adonm/blood-web) JS stack | 11 unified web-engine packages in-repo (`web_cap`, `web_html`, `css`, `layout`, `paint`, `webidl`, `browser_ipc`, `web_storage`, `web_runtime`, `browser`, `automation`); external `js`, `js_blood_aot`, `wasm` pinned to `v0.14.0` | 8 engine packages `caps: []` (pure); `web_storage` uses `[.Clock, .Fs, .Stdio]`; `browser` & `automation` use `[.Clock, .Fs, .Stdio, .Scheduler]`; external `js`/`wasm` pure; `js_blood_aot` opt-in FFI `[.Env, .Fs, .Process]` |
| **Tier 3** | [`adonm/vixen`](https://github.com/adonm/vixen) | 3-binary multi-process browser shell + `vixen://` UI + 433-case conformance gate + canonical Blood `tools/*` | Strict separation across `vixen`, `vixen-net`, and `caps: [.Stdio]` `vixen-tab` |

---

## 3. Multi-Process Site Isolation

<p align="center">
  <img src="assets/diagrams/multiprocess-isolation.svg" alt="Vixen Multi-Process Capability-Enforced Site Isolation" />
</p>

Vixen splits browsing into three OS processes communicating over length-prefixed JSON IPC (`pkg/browser-ipc`, `caps: []`) on standard pipes (`std.sys.PipeChild`):

| Binary | Size (Linux `x86_64`) | Granted Capabilities | Responsibilities |
|---|---:|---|---|
| **`vixen`** (`app/`) | `29.5 MB` | UI/Window FFI + Process Supervisor | Native Wayland SHM / GPU chrome, `ProcessSupervisor`, `PermissionPolicy` audit log, strict origin routing (`site_key_for_url`), `IpcHttpClient` brokering |
| **`vixen-net`** (`bin/vixen-net`) | `7.2 MB` | `[.Clock, .Fs, .Net, .Process, .Random, .Scheduler, .Stdio]` | Only process allowed to open network sockets; TLS, HTTP/1.1, Brotli/Gzip/Zstd decompression, RFC 6265bis `CookieJar`, HTTP cache. Zero UI, JS, DOM, CSS, or Paint. |
| **`vixen-tab`** (`bin/vixen-tab`) | `15.8 MB` | **`[.Stdio]` ONLY** | One process per origin. Runs HTML5 parser, DOM, CSS, Layout, ES2025 JS VM, and Paint; emits compact binary `DisplayList` (`display_list_bin`) over stdio with opt-in debug dumps. Subresource `fetch()` calls are brokered via `IpcTabFetch` → `vixen` → `vixen-net`. |

---

## 4. Flat-Arena Rendering & Script Pipeline

<p align="center">
  <img src="assets/diagrams/engine-pipeline.svg" alt="Flat-Arena Rendering and Script Pipeline" />
</p>

Every stage consumes borrowed slices or mutates one owned arena and produces an explicit value:

1. **Fetch & Policy (`web_cap`):** WHATWG `Url` parsing (100% WPT), charset decoding, decompression, and `PermissionPolicy` (`origin × SiteCapability`) gating.
2. **HTML5 Parse (`html`):** 21-mode WHATWG tree builder (`125.6 MB/s`, 100% `html5lib`) writing into a flat `Arena { nodes: Vec<Node> }` addressed by `NodeId(u32)`.
3. **Script Execution (`js`):** Register bytecode compiler + VM with Shapes/ICs (`99.934%` Test262-full), zero-`unsafe` handle GC (`ObjId`/`StrId`/`FnId`), DOM/Shadow DOM/Observers/Custom Elements v1/CSSOM/Web Animations/Streams/Fetch/WebCrypto, and live event loop.
4. **Style Cascade (`css`):** Selectors L4, CSS Color 4/5, `@layer`/`@scope`/`@container`/`@supports`/`@function`/Nesting, and Bloom-filtered `RuleIndex` producing `Tree { styles: Vec<ComputedStyle> }` parallel to `Arena.nodes`.
5. **Layout (`layout`):** Pure `DisplayDoc` builder (BFC margin collapsing, Flexbox, 2D Grid, Tables, Floats, Positioned `sticky`/`fixed`/abspos, CSSOM geometry metrics) indexed by `BlockId(u32)`.
6. **Paint & Composite (`paint` + Tier 1):** Flat GPU `DisplayList` (gradients, analytical SDF box-shadows, styled borders, outlines, transforms, SVG RGBA8, Canvas2D) rasterized via `blood-font-raster` and `blood-wayland-shm` (`0.90–1.34 ms` hot frame, `64 µs` dirty-rect hover).

---

## 5. Workspace Layout (`vixen`)

| Path | Namespace | Role |
|---|---|---|
| `app/` | `vixen` | UI coordinator, `ProcessSupervisor`, `IpcHttpClient`, Wayland SHM / GPU host, DevTools Console REPL, `vixen://` built-in pages, CLI (`--extract`, `--mcp`, `--isolated`, `--processes`, `--dump`, `--paint`, `--screenshot`, `--conformance`, `--js`) |
| `bin/vixen-net` | `vixen_net` | Isolated network, cookie, and cache daemon |
| `bin/vixen-tab` | `vixen_tab` | Compile-time sandboxed per-origin renderer (`caps: [.Stdio]` only) |
| `pkg/web_cap`, `web_html`, `css`, `layout`, `paint`, `webidl`, `browser_ipc`, `web_storage`, `web_runtime`, `browser`, `automation` | engine namespaces | Unified Tier 2 web engine packages moved into this repo from `adonm/blood-web@v0.14.0` (external `js`, `js_blood_aot`, `wasm` remain pinned there pending standalone extraction) |
| `pkg/conformance` | `vixen.conformance` | 433-case 6-suite built-in scoreboard (`--conformance`, `vixen://conformance`) |
| `pkg/net-ipc` | `vixen.net_ipc` | Shared `vixen-net` ↔ `vixen` HTTP/bridge request/response wire codec and body decompression helpers |
| `tools/dev`, `wpt-runner`, `js-bench`, `blood-headless` | tool namespaces | Canonical pure-Blood workspace CLI, WPT harness, JS/DOM benchmarks, and headless CDP/BiDi/MCP server |
| `thorn/` + `project.js` + `scripts/dev.sh` | — | Thorn-locked Blood `0.0.26` toolchain; `scripts/dev.sh` is a thin wrapper delegating workspace operations to `tools/dev` (`.tmp/vixen-dev`), with swarm worktrees under `../.vixen-wt` |
