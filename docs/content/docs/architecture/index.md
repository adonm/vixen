---
title: Overview & Ecosystem Tiers
description: Blood-native design principles and the 4-tier zero-unsafe browser stack.
icon: layers
---

Vixen is a **100% Blood, capability-gated, multi-process web browser** shell (`39.5k` LOC across `42` `.blood` files and `5` workspace packages) built on **Blood `0.0.28`** and powered by standalone [`adonm/blood-web`](https://github.com/adonm/blood-web):

- **5 in-repo shell & runtime packages** (`app/` `vixen`, `bin/vixen-net`, `bin/vixen-tab`, `pkg/conformance`, `pkg/net-ipc`)
- **Standalone [`adonm/blood-web`](https://github.com/adonm/blood-web)** (`12` pure-Blood engine & automation packages, `298.6k` LOC, `0` `unsafe`, `0` `extern`/`ffi` + `4` engine/WPT/bench tools)
- **Standalone [`adonm/blood-js`](https://github.com/adonm/blood-js)** (`web_js`, `wasm_js`), **[`adonm/blood-webidl`](https://github.com/adonm/blood-webidl)** (`webidl`), **[`adonm/blood-http-cache`](https://github.com/adonm/blood-http-cache)** (`http_cache`, `http_cache_disk`, `web_cookies`, `web_encoding`, `web_charset`), **[`adonm/blood-sandbox-ipc`](https://github.com/adonm/blood-sandbox-ipc)** (`sandbox_ipc`), and **[`adonm/blood-crypto`](https://github.com/adonm/blood-crypto)** (`web_crypto`)
- **Tier-1 pure-Blood leaf crates** (`blood-font`, `blood-wayland-shm`) + official Blood first-party packages (`source: .Blood`, incl. `gpu` & `shader`)

## Core Blood-Native Principles

1. **Zero `unsafe` in the web engine:** All `12` engine packages in [`adonm/blood-web`](https://github.com/adonm/blood-web), [`adonm/blood-http-cache`](https://github.com/adonm/blood-http-cache), [`adonm/blood-js`](https://github.com/adonm/blood-js), both worker binaries (`bin/vixen-tab`, `bin/vixen-net`), `pkg/conformance`, and `pkg/net-ipc` contain zero `unsafe` and zero `extern`/`ffi`. Native FFI is quarantined strictly to the desktop window host in `app/` (`ui` with `allow_callbacks: ["blood_ui_live_relayout_cb"]` and `wayland_shm` with `caps: [.Fs, .Clock]`).
2. **Compile-time capability enforcement & layered boundaries:** Side effects flow through Blood's `service` / `layer` / `needs` / `fails` system (`web_cap.Net`, `web_cap.AssetNet`, `web_runtime.Fetch`, `automation.PageNavigator`, `automation.PageCapture`, `tls.Tls`), per-package `caps` / `test_caps`, root `workspace.blood` transitive `Grant`s, and `bandage.toml` top-down `layers` rules. `bin/vixen-tab` declares `caps: [.Stdio]` **only**.
3. **Flat arenas, `@derive(Copy)` handles, and zero-RC ownership:** DOM (`NodeId`), CSS (`Tree`), Layout (`DisplayDoc`, `FragmentTree`), Paint (`DisplayList`), and JS (`Heap` `ObjId`/`StrId`/`FnId`) live in contiguous typed `Vec`s addressed by `u32` handles, with `27` `linear` types across Vixen and `blood-web` using `defer`/`errdefer`.
4. **Effect injection for tests + single-monomorphization discipline in `app/`:**
   - **Unit & WPT tests** swap live I/O via `provide { web_cap.Net.Offline, http.Client.Stub, std.sys.MemFs, std.sys.Clock.Fixed, ... }` for deterministic execution (and VM-lane testing via `BLOOD_TEST_VM=1` on pure `caps: []` packages).
   - **Production `app/`** routes offline CLI paths (`--dump`, `--extract`, `--conformance`, `--isolated`) through a closed-channel `IpcHttpClient` + `BrowserJsFetch` + `LiveNet` rather than `*.Offline` / `*.None` layers — avoiding duplicate monomorphizations of the DOM/JS runtime inside `vixen`.
5. **Minimal link surface:** On Linux `x86_64`, all three binaries link solely against `libc.so.6` and `libm.so.6` — HTML5, CSS, Layout, ES2025 VM, OpenType/CFF/COLR rasterization, WOFF1/2, Wayland `wl_shm` compositing, TLS (`tls.Unaudited`)/HTTP, SQLite (`bsqlite`), SVG, PDF, and WebCrypto are 100% Blood.

## Ecosystem Tiers

![Vixen Zero-Unsafe Blood Browser Stack](/vixen/diagrams/ecosystem-tiers.svg)

| Tier | Source / Packages | Role | Trust / Capability Profile |
|---|---|---|---|
| **Tier 0** | Blood `0.0.28` `std` + official `.Blood` packages (`html`, `http`, `tls`, `brotli`, `cache`, `color`, `gpu`, `shader`, `motion`, `svg`, `image`, `pdf`, `syntax`, `fuzzy`, `regex`, `xml`, `toml`, `config`, `log`, `metrics`, `time`, `bsqlite`, `jsonrpc`, `mcp`, `mcp.stdio`, `ui`, `ui.tokens`, `verify`) | Standard library, `std.tasks`, `std.simd`, `std.bytes`, BLAKE3, codecs, storage, networking, TLS, MCP, desktop UI, and PBT/verification | Explicit `Dep { caps }` + root `workspace.blood` `Grant { source: .Blood }` chains; FFI restricted to `ui` |
| **Tier 1** | `adonm/blood-font`, `adonm/blood-wayland-shm`, `adonm/blood-http-cache`, `adonm/blood-sandbox-ipc`, `adonm/blood-webidl`, `adonm/blood-crypto` | WOFF1/2 & TrueType/CFF/COLR rasterization (`font_raster`); HiDPI `wl_shm` compositor; WHATWG Encoding/Charset, RFC 6265bis cookies, RFC 9111 `DiskHttpCache`; Landlock/seccomp `sandbox_ipc`; `webidl`; `web_crypto` | Leaf parsers/codecs are pure `caps: []`; `dlopen` isolated to `wayland_shm` (`allow_ffi: true`) |
| **Tier 2** | [`adonm/blood-web`](https://github.com/adonm/blood-web) (`12` engine packages + `4` tools) + [`adonm/blood-js`](https://github.com/adonm/blood-js) (`web_js`, `wasm_js`) | Standalone pure-Blood web engine (`web_cap`, `web_html`, `css`, `layout`, `paint`, `browser_ipc`, `tab_plan`, `web_runtime`, `web_storage`, `browser`, `automation`, `vixen_driver`) + ES2025/Wasm engine | `8/12` `blood-web` packages pure `caps: []` (`0` unsafe, `0` extern); `web_storage`/`browser`/`automation`/`vixen_driver` explicitly capability-gated; `web_js`/`wasm_js` pure `caps: []` |
| **Tier 3** | **This repo (`adonm/vixen`)**: `app/` (`vixen`), `bin/vixen-net`, `bin/vixen-tab`, `pkg/conformance`, `pkg/net-ipc` | 3-binary multi-process browser shell, tiled compositor, `vixen://` UI, network IPC daemon, and 433-case conformance gate | Strict separation across `vixen`, `vixen-net`, and `caps: [.Stdio]`-only `vixen-tab` |