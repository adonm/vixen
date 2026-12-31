# Vixen Roadmap

`0.x` tracks active web-conformance, performance, and Blood-alignment waves. `1.0.0` is reserved for daily-driver browsing parity with audited TLS/crypto.

---

## Completed Milestones (`v0.1` – `v0.14.0`)

- [x] **v0.1.0 – v0.4.0:** Rust+Rune prototype → **100% Blood migration** (`BLOOD_PORT.md`), capability-gated `Net`/`PermissionPolicy`, flat-arena HTML5/CSS/Layout/JS, `vixen://` pages, native Blood `pkg/ui` GPU window.
- [x] **v0.5.0 – v0.7.0:** HTML5 adoption agency & entities, CSS3 cascade/variables/Flexbox/Grid/Tables/Floats/Transforms, ES2025 bytecode VM with Shapes/ICs & zero-`unsafe` handle GC, `pkg/web_storage` (`bsqlite` + RFC 6265bis cookies), 3-binary multi-process isolation (`vixen`, `vixen-net`, `caps: [.Stdio]` `vixen-tab`), pure-Blood `blood-woff` + `blood-font-raster` + `blood-wayland-shm`.
- [x] **v0.8.0 – v0.13.0:** 3-tier ecosystem split, `433/433` built-in conformance, `100%` `html5lib` & WPT URL, WPT Expanded (`97.1%`) & Round 2 (`90.3%`), modularized `pkg/css`/`pkg/layout`/`pkg/web_runtime`, pure-Blood `tools/dev` & `tools/wpt-runner`, SIMD HTML5/CSS, `pkg/automation` (Markdown/a11y/JSON/audit + stdio MCP), `SandboxPlan` + `ShmRing` + `BlobRef`.
- [x] **v0.14.0:** Unified web engine moved into `vixen` `pkg/*`; incremental live paint + binary `DisplayList` IPC; Bloodwright Tier-A CDP; WPT Round 2 `2,245/2,280 (98.5%)` / `59,648/59,756 (99.8%)` subtests; WPT Expanded `1,136/1,145 (99.2%)` / `79,543/79,552 (100.0%)` subtests; Test262 ES2025 core `40,839/40,839 (100.0%)`.

---

## Completed Post-`v0.14.0` — Standalone `blood-js`, Wave 1 & Wave 2 (On `main`, Pre-`v0.15.0`)

### External `adonm/blood-js` Cutover
- [x] **Blood `0.0.28` Upgrade & Bloody Docs:** Upgraded workspace toolchain (`0.0.26 → 0.0.28`), 32 `.Blood` packages, explicit `tls.Tls` (`tls.Unaudited`) in `vixen-net`, `Grant { source: .Blood }`, `0` lint findings, and added in-repo [Bloody](https://bloodydocs.com) docs site under `docs/`.
- [x] **Standalone `adonm/blood-js` pinned (`web_js`, `wasm_js`, opt-in `js_blood_aot`/`js_aot_dl`):** Replaced the old `blood-web` JS pin with standalone `adonm/blood-js` — **100% Test262 conformance** across `es2025-core` (`40,839`), `Temporal` (`4,628`), `intl402` (`3,436`), `annexB` (`1,074`), `module-code` (`601`), `atomics-sab` (`511`), `shadow-realm` (`61`), and `hashbang` (`29`); 4-way `ChainIc`, lazy PreParser, incremental tri-color GC, `BJSS` v1 checksummed snapshots, `SandboxHost`, and off-thread async Tier-2 OSR/SIMD.

### Wave 1 — Foundations & Tooling
- [x] **Monomorphization & Purity Hygiene (`6fcdbd9`):** Eliminated duplicate `Fetch.Offline`/`Net.Offline`/`AssetNet.Offline`/`HostBridge.None`/`WasmBridge.None` instantiations from `app/` via closed-channel `IpcHttpClient` + `BrowserJsFetch` + `LiveNet`; `15/15` `audit-safety` PASS (`0` unsafe, `0` extern).
- [x] **CSS Cache & Verification Gates:** `52×` CSS computed/cascade cache + lazy transitions; expanded `pkg/verify` PBT + `@budget` allocation gates; 0-new-finding Bandage baseline.
- [x] **V1 — WPT Harness Truth & Whole-Browser Bench Suite:** Real `testharness.js` bridge fixes, `tools/dev` `bench-all` + `bench-browser` offline whole-browser benchmark suite.
- [x] **V5 — Bloodwright Tier-B CDP & 18-Tool Live MCP:** Full CDP `Network.*`, `Page.addScriptToEvaluateOnNewDocument`, `Runtime.*`, `DOM.*`, `Emulation.setEmulatedMedia`; 18-tool live MCP (`pkg/mcp` + `pkg/mcp.stdio`); `scripts/bloodwright-e2e.mjs` (`4/4` SPAs + live HTTP & stdio MCP).

### Wave 2 — Rendering, Typography, Networking, IPC, BiDi & WPT Round 3 (All Merged)
- [x] **V2 — Layout/CQ/Flex Conformance & Perf:** `css-container-queries` `207/207` (`+4` files / `+36` subtests, `0` regressions), `CssCqMemo` threading, `dom10k` layout **~3.6× faster**, `scroll_restyle_latency` **~1.73× faster**.
- [x] **V3 — CSS Transitions, Computed Values & `@scope`:** Hardened transitions, computed `transform-origin`/`font-weight`, `@scope` cache, legacy gradients.
- [x] **V4 — DOM, Fetch, Streams, Encoding & Iframe Lifecycle:** `+26` WPT subtests with `0` regressions (`Node-moveBefore` `32/32`, `pipe-through` `43/43`, `encoding/sniffing` `1/1`, `intersection-observer/timestamp` `3/3`, charset decoding in `wpt-runner`, realm-aware `postMessage`/EventTarget & iframe rAF globals).
- [x] **V6 — Direct Tiled `DisplayList` Compositor:** Replaced per-op `DisplayList → ui.View` widget expansion in `app/render.blood` with a direct viewport-culled `64×64` `TileCache` surface compositor.
- [x] **V7 — Unified Typography, OTF/CFF/BiDi/Emoji & Async `@font-face`:** Threaded pure `caps: []` `layout.TextMeasurer` (backed by `blood-font-raster` `0.2.5` `FaceSet`/`GlyphCache`) through inline/block/form layout (`<0.02 px` layout-vs-paint drift, `100%` repeat-pass cache hit); added CFF/CFF2 `.otf`, COLR v0+v1 & CBDT emoji, UAX#9 BiDi, `font-family`/`font-display`/italic plumbing, and concurrent `@font-face` (`std.tasks.par_map`) swap relayout.
- [x] **V8 — Multiplexed `vixen-net` & Persistent Disk HTTP Cache:** Concurrent `PoolTasks` `FetchBatch`, zero-base64 `VNB\x01` binary framing, persistent `bsqlite` + blob RFC 9111 `DiskHttpCache` (`ETag`/`Vary`/SWR/LRU).
- [x] **V9 — Binary Tab Framing, Authenticated `ShmRing`/`BlobRef` & Crash Respawn:** `VTB\x01` binary `DisplayList` framing + BLAKE3 digest, keyed-MAC `ShmRing` + sealed `BlobRef`, transparent crash respawn, `SubFetch` SSRF hardening, `vixen://processes` attestation telemetry.
- [x] **V10 — Full WebDriver BiDi Parity:** `pkg/automation/bidi_modules.blood` + `pkg/vixen_driver` + redirect `final_url` & intermediate `3xx` `Set-Cookie` forwarding; `scripts/bidi-e2e.mjs` (`7/7` scenarios PASS).
- [x] **V11 — WPT Round 3 Corpus, Real-Testharness CI Canary & WebIDL Registry:** Captured WPT Round 3 baseline (`1,818` SPA tests across 16 suites: `125/1,818` all-pass, `12,248/22,649` subtests = `54.1%`); promoted real-testharness CI canary (`42/42` files, `2,232/2,232` subtests); wired live `pkg/webidl/registry.blood` and removed `-1,937` net LOC of dead CSS/WebIDL code.

---

## Wave 3 — Deep Blood Alignment, Structural Unification & Daily-Driver Parity (`v0.15` → `v1.0`)

### Track B1 — Blood Safety, Security & Resource Ergonomics
Align the engine with Blood `0.0.28`'s security defaults, region memory, linear resource discipline, and contracts:
- [x] **HashDoS hardening with `std.SecureMap`:** Migrated untrusted web/network maps across `web_cap`, `css`, `net-ipc`, `vixen-net`, `web_storage`, and `automation` (`197` refs across `23` files) to keyed `std.SecureMap` (SipHash-1-3; `with_key(...)` in pure paths).
- [x] **Explicit capability manifests everywhere:** Sealed explicit `caps` declarations on `pkg/conformance` (`caps: []`), `pkg/net-ipc`, and `app/`; `audit-safety` enforces `18/18` PASS (`10/18` pure `caps: []`, `0` unsafe, `0` extern).
- [x] **Scoped scratch arenas (`provide { std.mem.Arena }`):** Adopted compile-time escape-checked scratch arenas across `web_html`, `browser_ipc`, `net-ipc`, and `layout` (`12` regions across `6` files).
- [x] **Design-by-Contract (`requires` / `ensures`):** Added `29` checked contracts across `web_html/dom.blood`, `browser_ipc/{shm_ring,sandbox}.blood`, and `layout/{layout,fragment,metrics}.blood`.
- [x] **Linear protocol & resource handles (`linear struct` / `linear enum`):** Expanded to **`20` linear types** across the workspace — including `TabProc`, `NetProc`, `TabProcEntry`, `ProcessSupervisor`, `WaylandSurface`, `GpuSurface`, `GpuTextureLease`, `UringRetiringFd`, `BrowserMetrics`, `BlobLease`, `SandboxGuard`, `CdpSession`, `BidiSession`, `IpcTabMsg`, `IpcNetMsg`, `ShmRing`, `BrowserDb`, `DiskHttpCache`, `ActiveDiskCache`, and `ClientConn`.

### Track B2 — Blood Performance & Memory-Layout Idioms
- [x] **`@derive(std.SoA)` on hot arenas:** Adopted `@derive(std.SoA)` across `pkg/layout/fragment.blood` (`FragmentBounds`), `pkg/css/rule_index.blood`, and `pkg/paint` spatial indices.
- [x] **Binary codec consolidation on `@derive(bind.Pack)`:** Unified `VTB\x01` (`browser_ipc`), `VNB\x01` (`net-ipc`), `DisplayList` (`paint`), and `DiskHttpCache` metadata headers onto `@derive(bind.Pack)` (`43` refs).
- [x] **Hot/cold splitting (`@cold` / `@inline(never)`) & zero-clone sweeps:** `62` `@cold` annotations landed across `paint`, `layout`, and `css`, alongside hot-path allocation & clone elimination across `web_runtime`, `css`, and DOM dispatch.
- [x] **Non-blocking I/O (`std.sys.Poll` / `Uring`) & scoped parallelism (`std.tasks`):** Live `std.sys.Poll` + Linux `std.sys.Uring` (`UringRetiringFd`) in `vixen_driver`, `Net.connect_start` non-blocking TCP probes + `PoolTasks`/`for_n_bounded` in `vixen-net`, and `CachePadded` + `par_for_chunks_mut` parallel tile rasterization (`pkg/paint/tile_cache.blood`) and parallel cascade (`pkg/css/par_cascade.blood`).

### Track B3 — Blood Verification, Quality Ratchet & Ecosystem Convergence
- [x] **Thorn retirement & native Blood toolchain:** Retired Thorn (`project.js`, `thorn/`, `thorn.lock`) onto native `workspace.blood { toolchain: "0.0.28" }` + `blood toolchain`. *Remaining:* tag semver releases for sibling repos (`blood-font-raster`, `blood-woff`, `blood-wayland-shm`, `blood-js`) before `v0.15.0`.
- [x] **`pkg/verify`, `@budget`, `blood bench` & hardened sanitizer CI:** Expanded `pkg/verify` (state-machine, fuzzing, `verify.breaks` mutation gates) to all `8` core packages, `37` `@budget` gates, `91` `pub fn bench_*` functions with `blood bench --save/--compare` baseline diffing in `tools/dev`, `Tasks.Deterministic` parity in `vixen-net`, and `test-hardened` (`--guard`, `--asan`, `--tsan`, `--ubsan`, `--fuzz`) in CI & nightly.
- [x] **Zero-finding Bandage ratchet (matching `blood-js` Wave 4):** Burned down all remaining `high-complexity` functions and advice findings to **`0` errors, `0` warnings, `0` suggestions, `0` complexity findings across `286` files** (**`0.0%` duplication**); ratcheted `bandage-baseline.json` `618 → 302 → 0`, tightened `duplication.threshold` `5.0% → 1.0%`, and promoted CI + `dev quality` to `--fail-on warn`.
- [x] **Adopt additional `.Blood` first-party packages:** Adopted `pkg/cache`, `pkg/metrics`, and `pkg/log` (now `26` direct `.Blood` packages) across `web_storage`, `browser/telemetry.blood`, and `tools/dev`. *Remaining:* evaluate `pkg/crypto` (`crypto.awslc` / `tls.awslc`) when upstream audited TLS lands.

### Track E1 — Full CSS Engine Unification & Live WebIDL Codegen
- [x] **Land deferred V3 handoffs & CSS Color 4/5 consolidation:** Landed `style_epoch` layout cache invalidation, first-class `@position-try`/`position-area`, and unified 16-space CSS Color 4/5 into `pkg/css/color.blood` (`−990` net LOC).
- [ ] **Retire duplicated CSS engine in `pkg/web_runtime/css_*.blood`:** Extracted pure value validation/parsing, cascade/CQ/vars, computed-style helpers, animation math, and CSSOM serialization into `pkg/css/`, cutting `pkg/web_runtime/css*.blood` from `40.7k → 20.8k` LOC (`-19.9k` LOC in `web_runtime`, `0` complexity findings). *Remaining:* retire the remaining DOM/JS-coupled CSSOM/computed bridge where feasible with `0` lost WPT subtests.
- [ ] **Complete `pkg/webidl` codegen migration:** Shipped live `pkg/webidl/codegen_runtime.blood` → `pkg/web_runtime/webidl_generated.blood` binding generator and migrated initial DOM/Web API specs out of `web_init.blood`. *Remaining:* migrate remaining legacy `NAT_` hand-written bindings onto generated specs.

### Track E2 — Multi-Process GUI Tabs & Live OS Kernel Sandboxing
- [x] **Wire `ProcessSupervisor` + per-origin `vixen-tab` into GUI mode:** Wired interactive per-origin tab isolation, crash recovery, and multi-process verification into `app/` (`--processes` verified).
- [x] **Enforce `SandboxPlan` at the OS kernel level:** Enforced `PR_SET_NO_NEW_PRIVS` + `landlock_restrict_self` (ABI v6 deny-all) + `seccomp(SECCOMP_SET_MODE_FILTER)` (`kill-process`, 44 syscalls / 73 BPF insns) at `vixen-tab` launch via audited coordinator helper `libvixen_sandbox.so` (verified via `/proc/<pid>/status` `NoNewPrivs=1 Seccomp=2 Seccomp_filters=1 Landlock=deny-all`), keeping `bin/vixen-tab` strictly `caps: [.Stdio]` and zero FFI.

### Track E3 — WPT Round 3 Burn-Down, `blood-js` Snapshots & Nightly Replay Corpus
- [x] **Wire `blood-js` `BJSS` v1 snapshots & `SandboxHost` into tabs:** Wired pre-warmed checksummed `BJSS` snapshots (with 2-object manifest GC leak fixed) and `SandboxConfig` step/memory/deadline traps into `web_runtime` / `browser`.
- [x] **Nightly Bloodwright replay corpus & `thirtyfour` live suite:** Shipped `.github/workflows/nightly.yml`, deterministic `scripts/replay-corpus.mjs` (`6/6` fixtures passing CDP + BiDi: Wikipedia, HN, GitHub README, MDN, TodoMVC, Preact SPA), and live `thirtyfour` BiDi tests.
- [x] **WPT reftest/crashtest pixel runner & `testdriver-vendor.js` bridge:** Added pixel-diff reftest/crashtest support and a real `testdriver-vendor.js` automation bridge to `tools/wpt-runner` & `tools/dev`.
- [x] **Wave 3 WPT Round 3 milestone (`125 → 688 / 1,818`):** Surged `+563` files (`37.8%`) and `+9,953` subtests (`88.5%`) across 17 SPA suites with `0` canary regressions.

---

## Wave 4 — Unified CSS, Live HTTP/2 + WS/SSE, Persistent IndexedDB, GPU Tile Atlas & WPT Round 3 >50% (`main`)

### Track W4-1 — Structural Unification & Deduplication
- [x] **Retire legacy WebIDL codegen (`c3391f6`):** Retired the legacy codegen pipeline and expanded declarative `pkg/webidl/codegen_runtime.blood` → `pkg/web_runtime/webidl_generated.blood` synthesis.
- [x] **Deduplicate WebCrypto (`404aa93`):** Consolidated duplicated WebCrypto internals in `pkg/web_runtime` (**`−2,029` net LOC**).
- [x] **Unify dual CSS engine into `pkg/css` (`074eb8a`):** Collapsed remaining duplicated CSS engine logic out of `pkg/web_runtime/css*.blood` (`40.7k → 20.8k → 17.2k` LOC, `−23.5k` cumulative LOC in `web_runtime`) onto unified `pkg/css` (`54.3k` LOC).

### Track W4-2 — Live HTTP/2, WebSocket/SSE Broker, Persistent IndexedDB & GPU Tile Atlas
- [x] **HTTP/2 ALPN + multiplexed batch & protocol telemetry (`316335d`, `0d4bb6a`, `4051a91`):** Added `H2Transport` (`H2Transport.Live` / `Disabled`) over Blood's `http.H2Socket` with ALPN `"h2"`, optional prior-knowledge h2c, same-origin multiplexed `FetchBatch` exchange, graceful HTTP/1.1 fallback, and negotiated protocol telemetry drained into `EngineTelemetry`/Prometheus metrics.
- [x] **Live RFC 6455 WebSocket & SSE broker (`316335d`, `0d4bb6a`):** Shipped linear `NetBroker` in `bin/vixen-net` with SSRF host validation, bounded queues, and RAII socket teardown, bridged to live `app/` window loops over a dedicated `IpcWsSseMsg` IPC channel.
- [x] **Persistent `bsqlite` IndexedDB (`316335d`, `0d4bb6a`):** Shipped linear `web_storage.IdbStore` + origin-scoped `pkg/browser/idb_persist.blood` snapshot adapter wired into `BrowserDb` lifecycle (`VIXEN_IDB_DB` / `VIXEN_DB`).
- [x] **Pure-Blood GPU tile-atlas foundation (`0d4bb6a`):** Added `pkg/paint/gpu_tile_atlas.blood` on first-party `pkg/gpu` + `pkg/shader` (`caps: []`, zero `unsafe`/FFI, `4` linear GPU tile/pipeline types) — bringing workspace totals to `27` linear types, `61` checked contracts, `47` `@budget` gates, and `28` direct `.Blood` packages.

### Track W4-3 — Workers, Realms, Storage & WPT Round 3 Surge (>53% All-Pass)
- [x] **Workers, MessageChannel, CacheStorage, FileReader & DOM/Events/Forms/Canvas hardening (`4901e77`, `32efb20`, `f062604`):** Implemented `Worker`/`SharedWorker`, `MessageChannel`/`MessagePort`, `CacheStorage`, `FileReader`, and hardened Storage, IndexedDB, WebSocket, EventSource, Location, History, PointerEvents, UIEvents, HTML Forms, Selection, Canvas 2D, and CSS Anchor/Grid/Subgrid/Overflow.
- [x] **WPT Round 3 SPA Corpus (`1,818` files, `--testharness real`):** Surged to **`967 / 1,818` all-pass (`53.2%`, `+279` over Wave 3 / `+842` over baseline)** and **`22,566 / 24,429` passing subtests (`92.4%`)** with **`42/42` (`2,232/2,232`)** CI canary green — `eventsource` **40/40 (100%)**, `indexeddb` **84/90 (93.3%)**, `webstorage` **37/45 (82.2%)**, `websockets` **62/80 (77.5%)**, `selection` **54/80 (67.5%, 98.5% subtests)**, `canvas` **67/110 (60.9%)**, `css-grid` **42/69 (60.9%)**, `html-forms` **132/220 (60.0%)**, `pointerevents` **52/90 (57.8%)**, `css-anchor-position` **92/160 (57.5%, 95.2% subtests)**, `css-subgrid` **69/131 (52.7%)**, `css-overflow` **84/160 (52.5%)**.
- [x] **Zero-warning Bandage & `blood lint` gate (`b869b3d`, `b98d1bc`, `4051a91`):** Held **`0` Bandage findings (`0` errors/warnings/advice/complexity, `0.0%` dup)** and **`0` `blood lint` warnings** across all `290` files.
- [ ] **Remaining toward `v1.0`:** Multi-realm/cross-origin iframe navigation (`browsing-the-web`, `html-history`), COOP/COEP cross-origin isolation, remaining WebIDL `idlharness` & CSS multicol/reftest edge cases, and interactive GPU tile-atlas desktop presentation.

---

## Upstream Blood Platform Tracking

- **Production TLS & Crypto:** Blood `pkg/tls` security audit + TLS 1.2/1.3 hardening (or swappable `pkg/crypto` / `crypto.openssl` layer for production builds).
- **Networking:** `pkg/http` IPv6 Happy Eyeballs + pooled HTTP/2.
- **Process Sandboxing:** Native `std.sys.PipeChild` Linux Landlock + seccomp-BPF pre-exec hook so `caps: [.Stdio]` children gain kernel enforcement without custom FFI.
- **Compiler & Build Scale:** Single-module LTO, `BLOOD_DAEMON` incremental build latency, and lower link-time peak RAM for monolithic `app` native test builds (`<16 GB` memcg).