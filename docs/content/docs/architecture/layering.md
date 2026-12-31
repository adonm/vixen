---
title: Workspace & Layering
description: Bandage-enforced package DAG, workspace map, and capability boundaries.
icon: folder
---

`bandage.toml` enforces a top-down dependency DAG across all workspace namespaces (each namespace may depend only on namespaces listed below it), checked on every PR with `bandage audit --base main` (`new-access = "error"`, `boundary-violation = "error"`, `package-cycle = "error"`).

## Top-Down Layer Order

1. **Workspace CLIs & product shell:** `dev`, `vixen`, `wpt_runner`, `js_bench`, `blood_headless`, `vixen.conformance`, `vixen_tab`, `vixen_net`, `vixen.net_ipc`
2. **Driver & headless automation:** `vixen_driver` → `automation` (CDP / WebDriver BiDi / 18-tool live MCP)
3. **Browser integration & tab planning:** `browser` (I/O) → `tab_plan` (`caps: []`, shared by `browser` and `vixen-tab`)
4. **DOM / CSSOM / Web APIs runtime:** `web_runtime` (`caps: []`, bridges `blood-js` `web_js`/`wasm_js` to DOM/CSSOM/WebIDL)
5. **Core pure rendering engines:** `paint` → `layout` → `css` (all `caps: []`)
6. **Storage & HTML5 parsing:** `web_storage` (I/O) / `web_html` (`caps: []`, over upstream Blood `pkg/html`)
7. **Zero-dependency base layer:** `browser_ipc` → `webidl`, `web_cap` (all `caps: []`)

:::important[Hard Boundary Rules]
`[[boundary]]` rules in `bandage.toml` prevent `web_cap` and `webidl` from depending upward on any engine layer, and restrict `web_storage` access strictly to `browser`, `vixen`, and `vixen_net`.
:::

## Workspace Package Map (`22` Packages)

| Path | Namespace | Capabilities | Role |
|---|---|---|---|
| `pkg/web_cap` | `web_cap` | `caps: []` | WHATWG `Url`, `Net`/`AssetNet` services, charset decode, `PermissionPolicy` |
| `pkg/web_html` | `web_html` | `caps: []` | Flat `Arena` (`NodeId(u32)`), HTML5 parser over Blood `pkg/html` |
| `pkg/css` | `css` | `caps: []` (`test_caps: [.Scheduler]`) | Selectors L4, Color 4/5, Motion, `@layer`/`@scope`/`@container`, Bloom `RuleIndex`, `52×` cascade cache |
| `pkg/layout` | `layout` | `caps: []` | BFC, Flex, 2D Grid, Tables, Floats, Positioned, `TextMeasurer` (`font_raster`), `DisplayDoc` / `FragmentTree` |
| `pkg/paint` | `paint` | `caps: []` | Flat `DisplayList`, gradients/shadows/borders/transforms, Canvas2D, hit-testing, SVG |
| `pkg/webidl` | `webidl` | `caps: []` | WHATWG WebIDL parser, embedded specs, Blood binding codegen & live `registry.blood` |
| `pkg/browser_ipc` | `browser_ipc` | `caps: []` | JSON + binary `VNB`/`VTB` framing, `SandboxPlan`, keyed-MAC `ShmRing`, sealed `BlobRef` |
| `pkg/tab_plan` | `tab_plan` | `caps: []` | Shared DOM preorder, `<base>`, script planning, responsive images, Canvas2D bridge |
| `pkg/web_runtime` | `web_runtime` | `caps: []` | DOM, Shadow DOM, Observers, Custom Elements, CSSOM, Fetch, Streams, Encoding, WebCrypto over `blood-js` |
| `pkg/web_storage` | `web_storage` | `[.Clock, .Fs, .Random, .Stdio]` | RFC 6265bis `CookieJar`, `bsqlite` `BrowserDb`, persistent RFC 9111 `DiskHttpCache`, forms, TOML settings |
| `pkg/browser` | `browser` | `[.Clock, .Fs, .Random, .Stdio, .Scheduler]` | Embeddable headless browser: persistent tabs, incremental paint, live timers/events, cookies, PDF |
| `pkg/automation` | `automation` | `[.Clock, .Fs, .Random, .Stdio, .Scheduler]` | Multi-frame `SessionPool`, Markdown/`@eN` A11y/JSON/audit extraction, CDP, WebDriver BiDi, 18-tool live MCP |
| `pkg/vixen_driver` | `vixen_driver` | `[.Clock, .Fs, .Net, .Random, .Scheduler, .Stdio]` | Pure-Blood loopback HTTP/1.1 + RFC 6455 WebSocket transport (`serve --cdp` / `--bidi` / `--headless`) |
| `pkg/conformance` | `vixen.conformance` | *(manifest closure tracked)* | 433-case 6-suite built-in conformance gate |
| `pkg/net-ipc` | `vixen.net_ipc` | *(manifest closure tracked)* | Network IPC framing + `http`/`brotli` helpers |
| `bin/vixen-net` | `vixen_net` | `[.Clock, .Env, .Fs, .Net, .Process, .Random, .Scheduler, .Stdio]` | Multiplexed network (`tls.Unaudited`), cookie, and persistent RFC 9111 disk-cache daemon |
| `bin/vixen-tab` | `vixen_tab` | **`[.Stdio]`** | Compile-time sandboxed per-origin renderer (`VTB\x01` binary `DisplayList`) |
| `app/` | `vixen` | UI FFI (`ui`, `wayland_shm`) | Desktop window, direct tiled compositor, `ProcessSupervisor`, `vixen://` pages, unified CLI |
| `tools/dev` | `dev` | `[.Env, .Fs, .Process, .Stdio, .Clock, .Scheduler]` | Pure-Blood workspace CLI, worktree + reflink DB manager, WPT & whole-browser bench runner |
| `tools/wpt-runner` | `wpt_runner` | `[.Env, .Fs, .Stdio]` | Headless WPT, real `testharness.js`, JS, and Paint runner |
| `tools/js-bench` | `js_bench` | `[.Env, .Fs, .Process, .Stdio, .Scheduler]` | JS/DOM microbenchmarks, engine comparison, optional `blood-js` Tier-2 AOT harness |
| `tools/blood-headless` | `blood_headless` | `[.Clock, .Env, .Fs, .Net, .Random, .Scheduler, .Stdio]` | Standalone zero-FFI headless CLI & CDP/BiDi/MCP server |