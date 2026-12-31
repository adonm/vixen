---
title: Roadmap
description: Shipped history (v0.1–v0.14.0, Waves 1–4) and remaining daily-driver parity tracks.
icon: list
---

## Shipped History

- **v0.1.0 – v0.4.0:** Rust+Rune prototype → **100% Blood migration** ([Migration Record](./blood-port.md)), flat arenas, capability services, `libc + libm` link surface.
- **v0.5.0 – v0.7.0:** HTML5 adoption agency & entities, CSS3 cascade/variables/Flexbox/Grid/Tables/Floats/Transforms, ES2025 bytecode VM with Shapes/ICs & zero-`unsafe` handle GC, `pkg/web_storage` (`bsqlite` + RFC 6265bis cookies), `pkg/webidl`, `pkg/browser_ipc`, and 3-binary multi-process isolation (`vixen`, `vixen-net`, `caps:[.Stdio]` `vixen-tab`).
- **v0.8.0 – v0.13.0:** 3-tier ecosystem split, `433/433` built-in conformance, `100%` `html5lib` & WPT URL, WPT Expanded (`97.1%`), AI-agent `--extract` & stdio MCP, native Linux Wayland `wl_shm` + `blood-font-raster` + `blood-woff`.
- **v0.14.0:** Unified web engine moved into `vixen` `pkg/*`; incremental live paint + binary `DisplayList` IPC; Bloodwright Tier-A CDP; WPT Round 2 `2,245/2,280 (98.5%)` files; `blood-js` standalone extraction.

### Completed Post-v0.14.0 Milestones (Wave 1 & Wave 2)

- **Blood `0.0.28` Upgrade:** Upgraded workspace toolchain (`0.0.26 → 0.0.28`), 32 `.Blood` packages, explicit `tls.Tls` (`tls.Unaudited`) in `vixen-net`, `Grant { source: .Blood }`, `mcp.Event.Request`, and `0` lint findings.
- **Standalone `adonm/blood-js` pinned:** `web_js`, `wasm_js`, opt-in `js_blood_aot`/`js_aot_dl` — **100% Test262 conformance** across 8 suites, 4-way `ChainIc`, lazy PreParser, incremental tri-color GC, `BJSS` v1 checksummed snapshots, `SandboxHost`, and off-thread async Tier-2 OSR/SIMD.
- **Monomorphization & Purity Hygiene (`6fcdbd9`):** Consolidated offline CLI paths onto closed-channel `IpcHttpClient` + `BrowserJsFetch` + `LiveNet`, eliminating duplicate DOM/JS monomorphizations.
- **CSS Cache & Verification Gates:** `52×` CSS computed/cascade cache + lazy transitions; expanded `pkg/verify` PBT + `@budget` allocation gates; 0-new-finding Bandage baseline.
- **V1 — WPT Harness Truth & Whole-Browser Bench Suite:** Real `testharness.js` bridge fixes, `tools/dev` `bench-all` + `bench-browser`.
- **V2 — Layout/CQ/Flex Conformance & Perf:** `css-container-queries` `207/207` (`+4` files / `+36` subtests, `0` regressions), `CssCqMemo` cache, `Flex`/`Grid` fixes.
- **V3 — CSS Transitions, Computed Values & `@scope`:** Hardened transitions, computed `transform-origin`/`font-weight`, `@scope` cache, legacy gradients.
- **V4 — DOM, Fetch, Streams, Encoding & Iframe Lifecycle:** `+26` WPT subtests with `0` regressions (`Node-moveBefore` `32/32`, `pipe-through` `43/43`, `encoding/sniffing` `1/1`, `intersection-observer/timestamp` `3/3`, realm-aware `postMessage`/EventTarget).
- **V5 — Bloodwright Tier-B CDP & 18-Tool Live MCP:** Full CDP `Network.*`, `Page.addScriptToEvaluateOnNewDocument`, `Runtime.*`, `DOM.*`, `Emulation.setEmulatedMedia`; 18-tool live MCP (`pkg/mcp` + `pkg/mcp.stdio`).
- **V6 — Direct Tiled `DisplayList` Compositor:** Replaced per-op `DisplayList → ui.View` widget expansion in `app/render.blood` with a direct viewport-culled `64×64` `TileCache` surface compositor.
- **V7 — Unified Typography, OTF/CFF/BiDi/Emoji & Async `@font-face`:** Threaded pure `caps: []` `layout.TextMeasurer` (backed by `blood-font-raster` `0.2.5` `FaceSet`/`GlyphCache`) through `layout`, `browser`, `vixen-tab`, and `app`.
- **V8 — Multiplexed `vixen-net` & Persistent Disk HTTP Cache:** Concurrent `PoolTasks` `FetchBatch`, zero-base64 `VNB\x01` binary framing, persistent `bsqlite` + blob RFC 9111 `DiskHttpCache` (`ETag`/`Vary`/SWR/LRU).
- **V9 — Binary Tab Framing, Authenticated `ShmRing`/`BlobRef` & Crash Respawn:** `VTB\x01` binary `DisplayList` framing + BLAKE3 digest, keyed-MAC `ShmRing` + sealed `BlobRef`, transparent crash respawn, `SubFetch` SSRF hardening, `vixen://processes` attestation telemetry.
- **V10 — Full WebDriver BiDi Parity:** `pkg/automation/bidi_modules.blood` + `pkg/vixen_driver` + redirect `final_url` & intermediate `3xx` `Set-Cookie` forwarding; `scripts/bidi-e2e.mjs` (`7/7` PASS).
- **V11 — WPT Round 3 Corpus, Real-Testharness CI Canary & WebIDL Registry:** Captured WPT Round 3 baseline (`1,818` SPA tests across 16 suites: `54.1%` subtests), added CI `wpt-canary` (`42/42` files, `444` subtests), and wired `pkg/webidl/registry.blood`.

---

## Wave 3 — Deep Blood Alignment, Unification & Daily-Driver Parity

### Track B1 — Blood Safety, Memory & Capability Idioms

- [x] **HashDoS hardening with `std.SecureMap`:** Migrated untrusted web/network maps across `web_cap`, `css`, `net-ipc`, `vixen-net`, `web_storage`, and `automation` (`197` refs across `23` files) to keyed `std.SecureMap`.
- [x] **Explicit capability manifests everywhere:** Sealed explicit `caps` declarations on `pkg/conformance` (`caps: []`), `pkg/net-ipc`, and `app/`; `audit-safety` enforces `18/18` PASS (`10/18` pure `caps: []`, `0` unsafe, `0` extern).
- [x] **Scoped scratch arenas (`provide { std.mem.Arena }`):** Adopted compile-time escape-checked scratch arenas across `web_html`, `browser_ipc`, `net-ipc`, and `layout` (`12` regions across `6` files).
- [x] **Design-by-Contract (`requires` / `ensures`):** Added `29` checked contracts across `web_html/dom.blood`, `browser_ipc/{shm_ring,sandbox}.blood`, and `layout/{layout,fragment,metrics}.blood`.
- [x] **Linear protocol & resource handles:** Expanded to **`20` linear types** including `TabProc`, `NetProc`, `TabProcEntry`, `ProcessSupervisor`, `WaylandSurface`, `GpuSurface`, `GpuTextureLease`, `UringRetiringFd`, `BrowserMetrics`, `BlobLease`, `SandboxGuard`, `CdpSession`, `BidiSession`, `IpcTabMsg`, `IpcNetMsg`, `ShmRing`, `BrowserDb`, `DiskHttpCache`, `ActiveDiskCache`, and `ClientConn`.

### Track B2 — Blood Performance, Data Layout & Async I/O

- [x] **`@derive(std.SoA)` on hot engine arenas:** Adopted `@derive(std.SoA)` on `FragmentBounds` (`layout`), `RuleIndex` (`css`), and `paint` spatial indices.
- [x] **Binary codec consolidation on `@derive(bind.Pack)`:** Unified `VTB\x01` (`browser_ipc`), `VNB\x01` (`net-ipc`), `DisplayList` (`paint`), and `DiskHttpCache` headers onto `@derive(bind.Pack)` (`43` refs).
- [x] **Hot/cold splitting (`@cold` / `@inline(never)`) & zero-copy loops:** `62` `@cold` annotations across `paint`, `layout`, and `css`, plus hot-path clone/allocation elimination across `web_runtime` and `css`.
- [x] **Non-blocking I/O (`std.sys.Poll` / `Uring`) & scoped parallelism:** Live `std.sys.Poll` + Linux `std.sys.Uring` (`UringRetiringFd`) in `vixen_driver`, `Net.connect_start` + `PoolTasks`/`for_n_bounded` in `vixen-net`, and `CachePadded` + `par_for_chunks_mut` parallel tile rasterization & CSS cascade.

### Track B3 — Blood Verification, Bandage Ratchet & Ecosystem Convergence

- [x] **Thorn retirement & native Blood toolchain:** Retired Thorn (`project.js`, `thorn/`, `thorn.lock`) onto native `workspace.blood { toolchain: "0.0.28" }` + `blood toolchain`. *Remaining:* tag semver releases for `blood-font-raster`, `blood-woff`, `blood-wayland-shm`, and `blood-js`.
- [x] **Expand `pkg/verify`, `@budget`, `blood bench` & sanitizer gates:** Wired `pkg/verify` (state-machine, fuzzing, `verify.breaks`) across all `8` core packages, `37` `@budget` gates, `91` `pub fn bench_*` functions + `blood bench --save/--compare`, `Tasks.Deterministic` parity in `vixen-net`, and `test-hardened` (`--guard`, `--asan`, `--tsan`, `--ubsan`, `--fuzz`) in CI & nightly.
- [x] **Zero-finding Bandage ratchet (matching `blood-js` Wave 4):** Burned down all remaining `high-complexity` functions and advice findings to **`0` findings & `0` complexity warnings across `286` files** (**`0.0%` duplication**), ratcheted `bandage-baseline.json` `618 → 302 → 0`, tightened duplication `5% → 1%`, and promoted CI + `dev quality` to `--fail-on warn`.
- [x] **Adopt additional `.Blood` first-party packages:** Adopted `pkg/cache`, `pkg/metrics`, and `pkg/log` (now `26` direct `.Blood` packages). *Remaining:* evaluate `pkg/crypto/awslc` + `pkg/tls/awslc` when available upstream.

### Track E1 — Engine Unification & Code Reduction

- [x] **Land deferred V3 handoffs & CSS Color 4/5 consolidation:** Landed `style_epoch` layout cache invalidation, first-class `@position-try`/`position-area`, and unified 16-space CSS Color 4/5 into `pkg/css/color.blood` (`−990` net LOC).
- [ ] **Retire duplicated CSS engine in `pkg/web_runtime/css_*.blood`:** Extracted pure value validation/parsing, cascade/CQ/vars, computed-style helpers, animation math, and CSSOM serialization into `pkg/css/`, reducing `pkg/web_runtime/css*.blood` from `40.7k → 20.8k` LOC (`-19.9k` LOC in `web_runtime`, `0` complexity findings). *Remaining:* consolidate the remaining DOM/JS-coupled CSSOM/computed bridge.
- [ ] **Complete `pkg/webidl` codegen migration:** Shipped live `pkg/webidl/codegen_runtime.blood` → `pkg/web_runtime/webidl_generated.blood` binding generator. *Remaining:* migrate remaining legacy `NAT_` bindings onto generated specs.

### Track E2 — OS-Kernel Sandbox & Daily-Driver GUI Isolation

- [x] **Wire `ProcessSupervisor` + per-origin `vixen-tab` into GUI mode:** Wired interactive per-origin tab isolation, crash recovery, and multi-process verification into `app/` (`--processes` verified).
- [x] **Enforce `SandboxPlan` at the OS kernel level:** Enforced `PR_SET_NO_NEW_PRIVS` + `landlock_restrict_self` (ABI v6 deny-all) + `seccomp(SECCOMP_SET_MODE_FILTER)` on `vixen-tab` spawn via audited coordinator helper `libvixen_sandbox.so` (`NoNewPrivs=1 Seccomp=2 Seccomp_filters=1 Landlock=deny-all`), keeping `bin/vixen-tab` strictly `caps: [.Stdio]` and zero FFI.

### Track E3 — Modern SPA Conformance, Snapshots & Real-Web Polish

- [x] **Wire `blood-js` `BJSS` v1 snapshots & `SandboxHost` into tabs:** Wired pre-warmed checksummed `BJSS` snapshots (manifest GC leak fixed) and `SandboxConfig` step/memory/deadline traps into tabs.
- [x] **Nightly Bloodwright replay corpus & `thirtyfour` live suite:** Shipped `.github/workflows/nightly.yml`, deterministic `scripts/replay-corpus.mjs` (`6/6` fixtures CDP + BiDi), and live `thirtyfour.protocol` BiDi tests.
- [x] **WPT reftest/crashtest pixel runner & `testdriver-vendor.js` bridge:** Added pixel-diff reftest/crashtest support and a real `testdriver-vendor.js` automation bridge to `tools/wpt-runner` & `tools/dev`.
- [x] **Wave 3 WPT Round 3 milestone:** Advanced `125 → 688 / 1,818` all-pass files (`37.8%`, `+563` files) and `22,201 / 25,087` subtests (`88.5%`).

## Wave 4 — Unified CSS, Live HTTP/2 + WS/SSE, Persistent IndexedDB, GPU Tile Atlas & WPT Round 3 >53%

- [x] **Structural unification & deduplication:** Retired legacy WebIDL codegen (`c3391f6`), deduplicated WebCrypto (**`−2,029` LOC**, `404aa93`), and unified the remaining dual CSS engine into `pkg/css` (reducing `pkg/web_runtime/css*.blood` from `40.7k → 17.2k` LOC, `074eb8a`).
- [x] **Live HTTP/2 ALPN + multiplexed batch & WS/SSE broker:** Added `H2Transport` over `http.H2Socket` (single + same-origin multiplexed `FetchBatch`, HTTP/1.1 fallback, protocol telemetry), linear `NetBroker` in `bin/vixen-net` for RFC 6455 WebSocket & SSE over dedicated `IpcWsSseMsg` channels (`316335d`, `0d4bb6a`, `4051a91`).
- [x] **Persistent `bsqlite` IndexedDB & pure-Blood GPU tile atlas:** Shipped linear `web_storage.IdbStore` + `pkg/browser/idb_persist.blood` wired into `BrowserDb`, and pure `caps: []` `pkg/paint/gpu_tile_atlas.blood` on `pkg/gpu` + `pkg/shader` (`27` linear types, `61` contracts, `47` `@budget` gates, `28` direct `.Blood` packages).
- [x] **Workers, MessageChannel, CacheStorage, FileReader & WPT Round 3 surge:** Advanced WPT Round 3 (`1,818` files, `--testharness real`) to **`967 / 1,818` all-pass (`53.2%`, `+279` over Wave 3 / `+842` over baseline)** and **`22,566 / 24,429` subtests (`92.4%`)** with `42/42` CI canary green (`eventsource` **40/40**, `indexeddb` **84/90**, `webstorage` **37/45**, `websockets` **62/80**, `selection` **54/80**, `canvas` **67/110**, `css-grid` **42/69**, `html-forms` **132/220**, `css-anchor-position` **92/160**).
- [x] **Zero-warning Bandage & `blood lint` gate:** Maintained **`0` Bandage findings, `0` complexity warnings, `0.0%` duplication, and `0` `blood lint` warnings** across all `290` files.
- [ ] **Remaining toward `v1.0`:** Multi-realm/cross-origin iframe navigation (`browsing-the-web`, `html-history`), COOP/COEP cross-origin isolation, remaining WebIDL `idlharness` & CSS multicol/reftest edge cases, and interactive GPU tile-atlas desktop presentation.