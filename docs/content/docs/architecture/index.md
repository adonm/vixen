---
title: Overview & Ecosystem Tiers
description: Blood-native design principles and the 4-tier zero-unsafe browser stack.
icon: layers
---

Vixen is a **100% Blood, capability-gated, multi-process web browser** and unified web-engine workspace (`360.6k` LOC across `290` `.blood` files and `22` workspace packages) built on **Blood `0.0.28`**:

- **15 `pkg/*` engine & protocol packages** (`307.9k` LOC, `10/15` pure `caps: []`, `5/15` capability-gated, `0` `unsafe`, `0` `extern`/`ffi` — verified `18/18 PASS` by `./scripts/dev.sh audit-safety`)
- **3 OS binaries** (`app/` `vixen`, `bin/vixen-net`, `bin/vixen-tab`) + **4 pure-Blood `tools/*`** (`dev`, `wpt-runner`, `js-bench`, `blood-headless`)
- **External standalone [`adonm/blood-js`](https://github.com/adonm/blood-js)** (`web_js`, `wasm_js`; opt-in `js_blood_aot`/`js_aot_dl` in `tools/js-bench` only)
- **Tier-1 pure-Blood leaf crates** (`blood-woff`, `blood-font-raster`, `blood-wayland-shm`) + **28 official Blood first-party packages** (`source: .Blood`, incl. `gpu` & `shader`)

## Core Blood-Native Principles

1. **Zero `unsafe` in the web engine:** All `15` packages under `pkg/*`, both worker binaries (`bin/vixen-tab`, `bin/vixen-net`), `tools/*`, and external `blood-js` (`web_js`, `wasm_js`, `wasm`, `js_aot_core`) contain zero `unsafe` and zero `extern`/`ffi`. Native FFI is quarantined strictly to the desktop window host in `app/` (`ui` with `allow_callbacks: ["blood_ui_live_relayout_cb"]` and `wayland_shm` with `caps: [.Fs, .Clock]`) plus opt-in `js_aot_dl` in `tools/js-bench` (never linked into browser binaries).
2. **Compile-time capability enforcement & layered boundaries:** Side effects flow through Blood's `service` / `layer` / `needs` / `fails` system (`web_cap.Net`, `web_cap.AssetNet`, `web_runtime.Fetch`, `automation.PageNavigator`, `automation.PageCapture`, `tls.Tls`), per-package `caps` / `test_caps`, root `workspace.blood` transitive `Grant`s (`["http", "schedule"]`, `["http", "tls.io"]` with `source: .Blood`), and `bandage.toml` top-down `layers` + `[[boundary]]` rules. `bin/vixen-tab` declares `caps: [.Stdio]` **only**.
3. **Flat arenas, `@derive(Copy)` handles, and zero-RC ownership:** DOM (`NodeId`), CSS (`Tree`), Layout (`DisplayDoc`, `FragmentTree`), Paint (`DisplayList`), and JS (`Heap` `ObjId`/`StrId`/`FnId`) live in contiguous typed `Vec`s addressed by `u32` handles. Blood has no GC or hidden reference counting: engine APIs borrow by default (`view`, `get_view`), mark mutation/ownership explicitly (`mut`/`move`), and use `27` `linear` types (`TabProc`, `NetProc`, `TabProcEntry`, `ProcessSupervisor`, `NetBroker`, `IdbStore`, `GpuTileAtlas`, `AtlasTileRes`, `AtlasSlot`, `CompiledAtlasPipe`, `WaylandSurface`, `GpuSurface`, `GpuTextureLease`, `UringRetiringFd`, `BrowserMetrics`, `ShmRing`, `BlobLease`, `SandboxGuard`, `BrowserDb`, `DiskHttpCache`, `ActiveDiskCache`, `ClientConn`, `CdpSession`, `BidiSession`, `IpcTabMsg`, `IpcNetMsg`, `IpcWsSseMsg`) with `defer`/`errdefer`.
4. **Effect injection for tests + single-monomorphization discipline in `app/`:**
   - **Unit & WPT tests** swap live I/O via `provide { web_cap.Net.Offline, http.Client.Stub, std.sys.MemFs, std.sys.Clock.Fixed, ... }` for deterministic execution (and VM-lane testing via `BLOOD_TEST_VM=1` on pure `caps: []` packages).
   - **Production `app/`** routes offline CLI paths (`--dump`, `--extract`, `--conformance`, `--isolated`) through a closed-channel `IpcHttpClient` + `BrowserJsFetch` + `LiveNet` rather than `*.Offline` / `*.None` layers — avoiding duplicate monomorphizations of the DOM/JS runtime inside `vixen`.
5. **Minimal link surface:** On Linux `x86_64`, all three binaries link solely against `libc.so.6` and `libm.so.6` — HTML5, CSS, Layout, ES2025 VM, OpenType/CFF/COLR rasterization, WOFF1/2, Wayland `wl_shm` compositing, TLS (`tls.Unaudited`)/HTTP, SQLite (`bsqlite`), SVG, PDF, and WebCrypto are 100% Blood.

## Ecosystem Tiers

![Vixen Zero-Unsafe Blood Browser Stack](/vixen/diagrams/ecosystem-tiers.svg)

| Tier | Source / Packages | Role | Trust / Capability Profile |
|---|---|---|---|
| **Tier 0** | Blood `0.0.28` `std` + 28 `.Blood` packages (`html`, `http`, `tls`, `brotli`, `cache`, `color`, `gpu`, `shader`, `motion`, `svg`, `image`, `pdf`, `syntax`, `fuzzy`, `regex`, `xml`, `toml`, `config`, `log`, `metrics`, `time`, `bsqlite`, `jsonrpc`, `mcp`, `mcp.stdio`, `ui`, `ui.tokens`, `verify`) | Standard library, `std.tasks`, `std.simd`, `std.bytes`, BLAKE3, codecs, storage, networking, TLS, MCP, desktop UI, and PBT/verification | Explicit `Dep { caps }` + root `workspace.blood` `Grant { source: .Blood }` chains; FFI restricted to `ui` |
| **Tier 1** | `adonm/blood-woff` (`0.1.3`), `adonm/blood-font-raster` (`0.2.5`), `adonm/blood-wayland-shm` (`0.3.0`) | WOFF1/2 decoding; TrueType/CFF/CFF2/COLR v0+v1/CBDT shaping & rasterization + UAX#9 BiDi + `GlyphCache`; HiDPI `wl_shm` + multi-rect damage + SIMD compositor | `woff` and `font_raster` are pure `caps: []` (used directly inside `pkg/layout`); `dlopen` isolated to `wayland_shm` (`allow_ffi: true`) |
| **Tier 2** | In-repo `pkg/*` (15 packages) + external [`adonm/blood-js`](https://github.com/adonm/blood-js) (`web_js`, `wasm_js`; opt-in `js_blood_aot`/`js_aot_dl` in `tools/js-bench`) | Unified pure-Blood web engine (`web_cap`, `web_html`, `css`, `layout`, `paint`, `webidl`, `browser_ipc`, `tab_plan`, `web_runtime`, `web_storage`, `browser`, `automation`, `vixen_driver`, `conformance`, `net-ipc`) + standalone ES2025/Wasm engine | `10/15` in-repo `pkg/*` packages pure `caps: []` (`0` unsafe, `0` extern); `web_storage` `[.Clock, .Fs, .Random, .Stdio]`; `browser` & `automation` add `.Scheduler`; `vixen_driver` adds `.Net`; `net-ipc` `[.Clock, .Fs, .Net, .Process, .Random, .Scheduler]`; `web_js`/`wasm_js` pure `caps: []` |
| **Tier 3** | `app/` (`vixen`), `bin/vixen-net`, `bin/vixen-tab`, `tools/*` (`dev`, `wpt-runner`, `js-bench`, `blood-headless`) | 3-binary multi-process browser shell, tiled compositor, `vixen://` UI, 433-case conformance gate, and pure-Blood workspace/WPT/bench/headless CLIs | Strict separation across `vixen`, `vixen-net`, and `caps: [.Stdio]`-only `vixen-tab` |