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
- [ ] **HashDoS hardening with `std.SecureMap`:** Blood's `std.Map`/`Set`/`OrderedMap` use unseeded hashing by default. Audit and migrate every map keyed by untrusted web/network input (HTTP headers, cookies, URL query params, CSS custom properties & class/ID indexes, DOM attributes/IDs, CDP/BiDi/IPC tables) to `std.SecureMap` (SipHash-1-3; `with_key(...)` in pure/deterministic paths).
- [ ] **Linear protocol & resource handles (`linear struct` / `linear enum`):** Expand beyond the current 6 linear types to enforce single-consumption cleanup via `defer`/`errdefer` on `TabProcess`, `NetWorker`, `BlobRef` memfd leases, `WaylandSurface`/GPU texture handles, `CdpSession`/`BidiSession`, and `SandboxGuard` proof tokens.
- [ ] **Scoped scratch arenas (`provide { std.mem.Arena }`):** Move transient per-frame cascade, layout, paint, and IPC decode scratch buffers into scoped `std.mem.Arena` regions (zero heap churn, compile-time `region_escape_return` proof).
- [ ] **Design-by-Contract (`requires` / `ensures`):** Add checked preconditions/postconditions on arena handle indexing (`NodeId`/`BlockId`), `ShmRing` head/tail/epoch invariants, `BlobRef` dimension & byte bounds, `SandboxPlan` BPF length/jump bounds, and layout geometry helpers.
- [ ] **Explicit capability manifests everywhere:** Add explicit `caps` declarations to `pkg/conformance` (`caps: []`), `pkg/net-ipc` (narrowed pure wire types vs. HTTP I/O), and `app/` so every workspace package has a closed capability ceiling.

### Track B2 — Blood Performance & Memory-Layout Idioms
- [ ] **`@derive(std.SoA)` on hot arenas:** Benchmark and adopt Blood's built-in Struct-of-Arrays derivation on hot linear-scan tables (`DisplayList` ops, `LayoutBox`/`FragmentTree` geometry, `TileCache` metadata, `RuleIndex` bloom masks) for cache-line density and SIMD scans.
- [ ] **Hot/cold splitting (`@cold` / `@inline(never)`) & zero-clone sweeps:** Apply `blood-js`'s Wave 4 `@cold` slow-path outlining across hot layout, cascade, paint, and DOM dispatch loops; eliminate hidden clones (`get_view`, `view_of`, `let b: [u8] = s`, `Bytes.write_spare`) guided by `blood profile --alloc --heap-live --static --prove`.
- [ ] **Binary codec consolidation on `@derive(bind.Pack)`:** Unify `VTB\x01`/`VNB\x01` IPC payloads and `DiskHttpCache` metadata headers onto `@derive(bind.Pack)` to cut hand-rolled serialization code.
- [ ] **Non-blocking I/O (`std.sys.Poll` / `Uring`) & scoped parallelism (`std.tasks`):** Adopt `std.sys.Poll` (with Linux `std.sys.Uring.open` + fallback) and `std.sys.Net.connect_start` in `vixen-net` and `vixen_driver`; expand `std.tasks.par_for_chunks_mut` / `par_map_dynamic` + `std.sync.CachePadded<T>` for parallel style cascade and 64×64 tile rasterization.

### Track B3 — Blood Verification, Quality Ratchet & Ecosystem Convergence
- [ ] **Zero-finding Bandage ratchet (matching `blood-js` Wave 4):** Burn down the remaining `585` baselined findings in `bandage-baseline.json` to `0`, tighten duplication threshold from `5.0%` → `1.0%`, and promote CI `bandage` to `--fail-on warn`.
- [ ] **Expand `pkg/verify`, `@budget`, `blood bench` & sanitizer gates:** Add `pkg/verify` state-machine, fuzzing, and `verify.breaks` mutation suites to `pkg/layout`, `pkg/paint`, `pkg/web_runtime`, `pkg/web_storage`, and `pkg/automation` (currently only `css`, `web_html`, `browser_ipc`); add `@budget(max_heap_allocs: 0)` test wrappers on hot scroll/hit-test/cascade paths; wire `blood bench --save/--compare`, `Tasks.Deterministic` concurrency tests, and `blood test --guard/--asan/--tsan/--ubsan/--fuzz` into CI.
- [ ] **Toolchain & sibling release convergence:** Retire Thorn (`project.js`, `thorn/`, `thorn.lock`) in favor of native `workspace.blood { toolchain }` + `blood toolchain` (already used in CI); tag releases for `blood-font-raster@v0.2.5`, `blood-woff@v0.1.3`, `blood-wayland-shm@v0.3.x`, and `blood-js` so `package.lock` pins released versions rather than local branch commits.
- [ ] **Adopt additional `.Blood` first-party packages where they net-reduce code:** Evaluate `pkg/log` (`std.Log` structured sinks), `pkg/cache` (LRU/TinyLFU single-flight), `pkg/pool` (connection pools in `vixen-net`), `pkg/sketch` (CSS Bloom filters), `pkg/metrics`/`pkg/otel` (telemetry), and `pkg/crypto` (`crypto.openssl` swappable `Crypto` service for audited TLS/WebCrypto on Linux).

### Track E1 — Full CSS Engine Unification & Live WebIDL Codegen
- [ ] **Retire duplicated CSS engine in `pkg/web_runtime/css_*.blood`:** Consolidate remaining duplicated cascade/value/computed logic into `pkg/css/` (target `-15k to -25k` net LOC) with `0` lost subtests on WPT Round 2 + Expanded.
- [ ] **Complete `pkg/webidl` codegen migration:** Replace hand-written DOM/CSSOM/Web API binding boilerplate in `pkg/web_runtime` with generated bindings over `pkg/webidl/registry.blood`.
- [ ] **Land deferred V3 handoffs cleanly:** Re-split and land `@position-try`/`position-area` anchor-positioning fallback (keeping all helpers under Bandage complexity ≤ 35) and `dom_geometry` style-epoch layout cache invalidation.

### Track E2 — Multi-Process GUI Tabs & Live OS Kernel Sandboxing
- [ ] **Wire `ProcessSupervisor` + per-origin `vixen-tab` into GUI mode:** Full interactive tab isolation, sad-tab crash recovery UI, 50-cycle open/close 0-leak test, and `--isolated` Top-20 + local SPA parity.
- [ ] **Enforce `SandboxPlan` at the OS kernel level:** Apply `PR_SET_NO_NEW_PRIVS` + `landlock_restrict_self` + `seccomp(SECCOMP_SET_MODE_FILTER)` at `vixen-tab` launch (verified via `/proc/<pid>/status` `Seccomp: 2` / `NoNewPrivs: 1` and live escape tests), either via upstream Blood `std.sys.PipeChild` pre-exec sandboxing or a minimal audited coordinator pre-exec hook so `bin/vixen-tab` keeps `caps: [.Stdio]` and zero FFI.

### Track E3 — WPT Round 3 Burn-Down, `blood-js` Snapshots & Nightly Replay Corpus
- [ ] **WPT Round 3 burn-down:** Raise the `1,818`-test Round 3 SPA corpus (`54.1%` subtests baseline) across HTML forms/history/browsing-the-web, CSS subgrid/anchor-position/overflow, pointer/UI events, selection, WebSockets/EventSource, WebStorage/IndexedDB, Canvas, and WebIDL.
- [ ] **Wire `blood-js` `BJSS` v1 snapshots & `SandboxHost` into tabs:** Boot per-tab JS realms from pre-warmed checksummed `BJSS` snapshots (`2.3×` faster startup) and enforce `SandboxHost` step/memory/deadline budgets against runaway page scripts.
- [ ] **Nightly Bloodwright replay corpus & `thirtyfour` live suite:** Stand up `.github/workflows/nightly.yml` + deterministic replay fixtures (`scripts/replay-*`) over Wikipedia, HN, GitHub README, MDN, TodoMVC, and React/Preact SPAs asserting 0 JS errors, a11y parity, and non-blank PNG diffs.

---

## Upstream Blood Platform Tracking

- **Production TLS & Crypto:** Blood `pkg/tls` security audit + TLS 1.2/1.3 hardening (or swappable `pkg/crypto` / `crypto.openssl` layer for production builds).
- **Networking:** `pkg/http` IPv6 Happy Eyeballs + pooled HTTP/2.
- **Process Sandboxing:** Native `std.sys.PipeChild` Linux Landlock + seccomp-BPF pre-exec hook so `caps: [.Stdio]` children gain kernel enforcement without custom FFI.
- **Compiler & Build Scale:** Single-module LTO, `BLOOD_DAEMON` incremental build latency, and lower link-time peak RAM for monolithic `app` native test builds (`<16 GB` memcg).