---
title: Workspace & Layering
description: Bandage-enforced package DAG, workspace map, and capability boundaries across Vixen and blood-web.
icon: folder
---

`bandage.toml` enforces a top-down dependency DAG across Vixen's 5 shell/runtime namespaces (while [`adonm/blood-web`](https://github.com/adonm/blood-web) enforces the 12-package engine DAG and hard storage/base boundaries), checked on every PR with `bandage audit --base main` (`new-access = "error"`, `boundary-violation = "error"`, `package-cycle = "error"`).

## Top-Down Layer Order

1. **Desktop shell & coordinator (`adonm/vixen`):** `vixen` (`app/`)
2. **Workers, conformance & network IPC (`adonm/vixen`):** `vixen.conformance`, `vixen_tab`, `vixen_net`, `vixen.net_ipc`
3. **Standalone web engine (`adonm/blood-web`):** `vixen_driver` → `automation` → `browser` → `tab_plan` → `web_runtime` → `paint` → `layout` → `css` → `web_storage` / `web_html` → `browser_ipc` → `web_cap`
4. **Standalone leaf crates (`blood-webidl`, `blood-http-cache`, `blood-sandbox-ipc`, `blood-crypto`, `blood-js`):** `webidl`, `http_cache_disk`, `http_cache`, `web_cookies`, `web_encoding`, `web_charset`, `sandbox_ipc`, `web_crypto`, `web_js`, `wasm_js`

## Vixen Workspace Package Map (`5` Packages)

| Path | Namespace | Capabilities | Role |
|---|---|---|---|
| `app/` | `vixen` | UI FFI (`ui`, `wayland_shm`) + coordinator caps | Desktop window, direct tiled compositor, `ProcessSupervisor`, `vixen://` pages, unified CLI |
| `bin/vixen-net` | `vixen_net` | `[.Clock, .Env, .Fs, .Net, .Process, .Random, .Scheduler, .Stdio]` | Multiplexed network (`tls.Unaudited`), HTTP/2 + WS/SSE `NetBroker`, cookie, and persistent RFC 9111 disk-cache daemon |
| `bin/vixen-tab` | `vixen_tab` | **`[.Stdio]`** | Compile-time sandboxed per-origin renderer (`VTB\x01` binary `DisplayList`) |
| `pkg/conformance` | `vixen.conformance` | `caps: []` | 433-case 6-suite built-in conformance gate |
| `pkg/net-ipc` | `vixen.net_ipc` | `[.Clock, .Fs, .Net, .Process, .Random, .Scheduler]` | Network IPC framing (`VNB\x01`) + `http`/`brotli` helpers |

## Standalone Engine Packages (`adonm/blood-web`, `12` Packages + `4` Tools)

| Package | Capabilities | Role |
|---|---|---|
| `web_cap`, `web_html`, `css`, `layout`, `paint`, `webidl`, `browser_ipc`, `tab_plan`, `web_runtime` | `caps: []` | Core pure-Blood web engine (`0` unsafe, `0` FFI) |
| `browser`, `automation` | `[.Clock, .Fs, .Random, .Stdio, .Scheduler]` | Embeddable headless browser + CDP, WebDriver BiDi, and 18-tool live MCP |
| `vixen_driver` | `[.Clock, .Fs, .Net, .Random, .Scheduler, .Stdio]` | Pure-Blood loopback HTTP/1.1 + RFC 6455 WebSocket transport (`serve --cdp` / `--bidi`) |
| `tools/dev`, `tools/wpt-runner`, `tools/js-bench`, `tools/blood-headless` | Explicit `caps` | Engine workspace CLI, WPT runner, JS/browser benchmarks, and standalone zero-FFI headless CLI |