---
title: Blood Alignment Matrix
description: How Vixen uses Blood 0.0.28 features today and the Wave 3 alignment targets.
icon: code
---

Vixen is built specifically to showcase Blood's capability safety, ownership checker, linear types, and verification tooling. This matrix tracks current adoption on **Blood `0.0.28`** alongside concrete Wave 3 targets.

| Blood `0.0.28` Capability / Idiom | Current Adoption in Vixen | Wave 3 Target |
|---|---|---|
| `service` / `layer` / `provide` | `web_cap.Net`, `AssetNet`, `web_runtime.Fetch`, `automation.PageNavigator`/`PageCapture`, `tls.Tls` (`tls.Unaudited`), `http.Client`, `std.sys.*` | Expand typed services for `FontLoader`, `StorageBackend`, and `TabTransport` |
| Manifest `caps` & `Grant` | `11/15` `pkg/*` `caps: []`; `bin/vixen-tab` `[.Stdio]` only; `workspace.blood` `Grant { source: .Blood }` | Add explicit `caps` on `conformance`, `net-ipc`, and `app`; tighten `vixen_net_ipc` capability split |
| `linear` types + `defer`/`errdefer` | `6` linear types (`ShmRing`, `BrowserDb`, `DiskHttpCache`, `ActiveDiskCache`, `ClientConn`, `IpcNetMsg`) | Add linear handles for `TabProcess`, `NetWorker`, `BlobRef` leases, `WaylandSurface`/GPU buffers, `CdpSession`/`BidiSession`, and `SandboxGuard` |
| `std.SecureMap` (HashDoS defense) | `0` uses (all maps currently unseeded `std.Map`) | Migrate untrusted web/network maps (HTTP headers, cookies, URL params, CSS custom props, DOM IDs/attrs, CDP/BiDi JSON) to `std.SecureMap` |
| Scoped `provide { std.mem.Arena }` | `0` uses | Adopt scoped scratch arenas for per-frame cascade, layout, paint, and IPC decoding |
| `requires` / `ensures` contracts | `0` uses | Add contracts on arena handle bounds, `ShmRing` ring/MAC invariants, `TileCache` rect clipping, and `DiskHttpCache` eviction |
| `@derive(std.SoA)` & `@cold` hints | `0` uses | Profile & apply `@derive(std.SoA)` on hot arenas (`DisplayList`, `LayoutBox`, `RuleIndex`, `TileCache`); outline cold paths with `@cold` |
| `@derive(bind.Pack)` binary codecs | Hand-rolled framing in `browser_ipc` / `net-ipc` | Evaluate `@derive(bind.Pack)` for `VNB`/`VTB` headers and metadata envelopes |
| `std.sys.Poll` / `Uring` + `Net.connect_start` | Blocking `PipeChild` / socket loops | Non-blocking `Poll` (and optional `Uring` with fallback) in `vixen-net` and `vixen_driver` |
| `pkg/verify` PBT, `verify.breaks`, & hardened lanes | `pkg/verify` + `verify.breaks` mutation gates across `web_html`, `css`, `layout`, `paint`, `web_runtime`, `browser_ipc`, `web_storage`; `Tasks.Deterministic` parity in `vixen-net`; `--guard`/`--asan`/`--fuzz` CI & nightly gates | Expand `pkg/verify` state-machine coverage to `automation` and ratchet nightly fuzz budgets |
| `bandage` static analysis | `bandage.toml` DAG + `[[boundary]]` (`585` baselined findings) | Ratchet baseline to **0 findings** & tighten duplication (`5% → 1%`) with `--fail-on warn` (matching `blood-js` Wave 4) |
| First-party `.Blood` packages (`23` used) | `html`, `http`, `tls`, `brotli`, `color`, `motion`, `svg`, `image`, `pdf`, `syntax`, `fuzzy`, `regex`, `xml`, `toml`, `config`, `time`, `bsqlite`, `jsonrpc`, `mcp`, `mcp.stdio`, `ui`, `ui.tokens`, `verify` | Evaluate `log`, `cache`, `pool`, `sketch`, `metrics`, and `crypto.awslc` / `tls.awslc` where they net-reduce code |