---
title: Blood Alignment Matrix
description: How Vixen uses Blood 0.0.28 features today and the Wave 3 alignment targets.
icon: code
---

Vixen is built specifically to showcase Blood's capability safety, ownership checker, linear types, and verification tooling. This matrix tracks current adoption on **Blood `0.0.28`** alongside concrete Wave 3 targets.

| Blood `0.0.28` Capability / Idiom | Current Adoption in Vixen | Remaining Target |
|---|---|---|
| `service` / `layer` / `provide` | `web_cap.Net`, `AssetNet`, `web_runtime.Fetch`, `automation.PageNavigator`/`PageCapture`, `tls.Tls` (`tls.Unaudited`), `http.Client`, `std.sys.*` | Expand typed services for `FontLoader`, `StorageBackend`, and `TabTransport` |
| Manifest `caps` & `Grant` | **All `18/18` audited packages sealed** (`10/18` pure `caps: []`; `bin/vixen-tab` `[.Stdio]` only; explicit `caps` on `conformance`, `net-ipc`, `app`); `workspace.blood` `Grant { source: .Blood }` | Narrow `vixen_net_ipc` pure wire types vs. HTTP I/O |
| `linear` types + `defer`/`errdefer` | **`20` linear types** (`TabProc`, `NetProc`, `TabProcEntry`, `ProcessSupervisor`, `WaylandSurface`, `GpuSurface`, `GpuTextureLease`, `UringRetiringFd`, `BrowserMetrics`, `ShmRing`, `BlobLease`, `SandboxGuard`, `BrowserDb`, `DiskHttpCache`, `ActiveDiskCache`, `ClientConn`, `CdpSession`, `BidiSession`, `IpcTabMsg`, `IpcNetMsg`) | Keep all new OS/IPC handles linear |
| `std.SecureMap` (HashDoS defense) | `197` refs across `23` files (`web_cap`, `css`, `net-ipc`, `vixen-net`, `web_storage`, `automation`) | Audit remaining untrusted DOM/JS attribute maps in `web_runtime` |
| Scoped `provide { std.mem.Arena }` | `12` regions across `6` files (`web_html`, `browser_ipc`, `net-ipc`, `layout`) | Expand to per-frame cascade & paint scratch allocations |
| `requires` / `ensures` contracts | `29` checked contracts across `6` files (`web_html`, `browser_ipc`, `layout`) | Add contracts on `TileCache` rect clipping and `DiskHttpCache` eviction |
| `@derive(std.SoA)` & `@cold` hints | `@derive(std.SoA)` on `FragmentBounds` (`layout`), `RuleIndex` (`css`), and `paint` spatial index; `62` `@cold` hints; hot-path zero-clone sweep in `web_runtime` & `css` | Continue `blood profile`-guided allocation tuning |
| `@derive(bind.Pack)` binary codecs | `43` refs across `VTB\x01` (`browser_ipc`), `VNB\x01` (`net-ipc`), `DisplayList` (`paint`), and `DiskHttpCache` headers | Retire remaining legacy JSON fallback paths |
| `std.sys.Poll` / `Uring` + `std.tasks` | `std.sys.Poll` + Linux `std.sys.Uring` (`UringRetiringFd`) in `vixen_driver`; `Net.connect_start` + `PoolTasks`/`for_n_bounded` + `Tasks.Deterministic` in `vixen-net`; `CachePadded` + `par_for_chunks_mut` in `paint/tile_cache` & `css/par_cascade` | Expand parallel layout/paint workers as scenes scale |
| `pkg/verify` PBT, `verify.breaks`, & hardened lanes | All `8` core packages (`web_html`, `css`, `layout`, `paint`, `web_runtime`, `browser_ipc`, `web_storage`, `automation`); `37` `@budget` gates; `91` `pub fn bench_*` fns + `blood bench --save/--compare`; `--guard`/`--asan`/`--tsan`/`--ubsan`/`--fuzz` CI & nightly | Maintain zero sanitizer/budget regressions |
| `bandage` static analysis | **`0` findings (`0` errors, `0` warnings, `0` advice, `0` complexity) across `286` files**, **`0.0%` duplication**; baseline ratcheted `618 → 302 → 0`, `duplication.threshold = 1.0%`, CI at `--fail-on warn` | Maintain `0` findings; evaluate promoting CI to `--fail-on advice` |
| First-party `.Blood` packages (`26` direct) | `html`, `http`, `tls`, `brotli`, `cache`, `color`, `motion`, `svg`, `image`, `pdf`, `syntax`, `fuzzy`, `regex`, `xml`, `toml`, `config`, `log`, `metrics`, `time`, `bsqlite`, `jsonrpc`, `mcp`, `mcp.stdio`, `ui`, `ui.tokens`, `verify` | Adopt audited `crypto.awslc` / `tls.awslc` when available upstream |