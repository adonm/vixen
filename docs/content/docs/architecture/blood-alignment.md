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
| `linear` types + `defer`/`errdefer` | `11` linear types (`ShmRing`, `BlobLease`, `SandboxGuard`, `BrowserDb`, `DiskHttpCache`, `ActiveDiskCache`, `ClientConn`, `CdpSession`, `BidiSession`, `IpcTabMsg`, `IpcNetMsg`) | Promote `TabProcess`, `NetWorker`, and `WaylandSurface`/GPU buffers to `linear` |
| `std.SecureMap` (HashDoS defense) | `203` refs across `23` files (`web_cap`, `css`, `net-ipc`, `vixen-net`, `web_storage`, `automation`) | Audit remaining untrusted DOM/JS attribute maps in `web_runtime` |
| Scoped `provide { std.mem.Arena }` | `12` regions across `6` files (`web_html`, `browser_ipc`, `net-ipc`, `layout`) | Expand to per-frame cascade & paint scratch allocations |
| `requires` / `ensures` contracts | `29` checked contracts across `6` files (`web_html`, `browser_ipc`, `layout`) | Add contracts on `TileCache` rect clipping and `DiskHttpCache` eviction |
| `@derive(std.SoA)` & `@cold` hints | `@derive(std.SoA)` on `FragmentBounds` (`layout`), `RuleIndex` (`css`), and `paint` spatial index; `59` `@cold` hints | `blood profile`-guided zero-clone sweep across `web_runtime` & cascade |
| `@derive(bind.Pack)` binary codecs | `43` refs across `VTB\x01` (`browser_ipc`), `VNB\x01` (`net-ipc`), `DisplayList` (`paint`), and `DiskHttpCache` headers | Retire remaining legacy JSON fallback paths |
| `std.sys.Poll` / `Uring` + `std.tasks` | `std.sys.Poll` live in `vixen_driver` & `vixen-net`; `PoolTasks` + `for_n_bounded` + `Tasks.Deterministic` parity | Optional Linux `Uring` + `Net.connect_start`; parallel cascade & tile raster |
| `pkg/verify` PBT, `verify.breaks`, & hardened lanes | All `8` core packages (`web_html`, `css`, `layout`, `paint`, `web_runtime`, `browser_ipc`, `web_storage`, `automation`); `37` `@budget` gates; `100` `blood bench` fns; `--guard`/`--asan`/`--fuzz` CI & nightly | Add `--tsan`/`--ubsan` lanes and `blood bench --save/--compare` CI diffing |
| `bandage` static analysis | **`0` findings (`0` errors, `0` warnings, `0` suggestions) across `270` files**, **`0.0%` duplication**; baseline ratcheted `618 → 302 → 0`, `duplication.threshold = 1.0%`, CI at `--fail-on warn` | Maintain `0` findings; evaluate promoting CI to `--fail-on advice` |
| First-party `.Blood` packages (`23` direct) | `html`, `http`, `tls`, `brotli`, `color`, `motion`, `svg`, `image`, `pdf`, `syntax`, `fuzzy`, `regex`, `xml`, `toml`, `config`, `time`, `bsqlite`, `jsonrpc`, `mcp`, `mcp.stdio`, `ui`, `ui.tokens`, `verify` | Evaluate `log`, `cache`, `pool`, `sketch`, `metrics`, and `crypto.awslc` / `tls.awslc` where they net-reduce code |