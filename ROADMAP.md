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
- [x] **HashDoS hardening with `std.SecureMap`:** Migrated untrusted web/network maps across `web_cap`, `css`, `net-ipc`, `vixen-net`, `web_storage`, and `automation` (`203` refs across `23` files) to keyed `std.SecureMap` (SipHash-1-3; `with_key(...)` in pure paths).
- [x] **Explicit capability manifests everywhere:** Sealed explicit `caps` declarations on `pkg/conformance` (`caps: []`), `pkg/net-ipc`, and `app/`; `audit-safety` enforces `18/18` PASS (`10/18` pure `caps: []`, `0` unsafe, `0` extern).
- [x] **Scoped scratch arenas (`provide { std.mem.Arena }`):** Adopted compile-time escape-checked scratch arenas across `web_html`, `browser_ipc`, `net-ipc`, and `layout` (`12` regions across `6` files).
- [x] **Design-by-Contract (`requires` / `ensures`):** Added `29` checked contracts across `web_html/dom.blood`, `browser_ipc/{shm_ring,sandbox}.blood`, and `layout/{layout,fragment,metrics}.blood`.
- [ ] **Linear protocol & resource handles (`linear struct` / `linear enum`):** Expanded from `6 → 11` linear handles (`BlobLease`, `SandboxGuard`, `CdpSession`, `BidiSession`, `IpcTabMsg`, `IpcNetMsg`, `ShmRing`, `BrowserDb`, `DiskHttpCache`, `ActiveDiskCache`, `ClientConn`). *Remaining:* promote `TabProcess`, `NetWorker`, and `WaylandSurface`/GPU texture handles to `linear`.

### Track B2 — Blood Performance & Memory-Layout Idioms
- [x] **`@derive(std.SoA)` on hot arenas:** Adopted `@derive(std.SoA)` across `pkg/layout/fragment.blood` (`FragmentBounds`), `pkg/css/rule_index.blood`, and `pkg/paint` spatial indices.
- [x] **Binary codec consolidation on `@derive(bind.Pack)`:** Unified `VTB\x01` (`browser_ipc`), `VNB\x01` (`net-ipc`), `DisplayList` (`paint`), and `DiskHttpCache` metadata headers onto `@derive(bind.Pack)` (`43` refs).
- [ ] **Hot/cold splitting (`@cold` / `@inline(never)`) & zero-clone sweeps:** `59` `@cold` annotations landed across `paint`, `layout`, and `css`. *Remaining:* `blood profile --alloc --heap-live --static --prove`-guided zero-clone sweep across `web_runtime`, `cascade`, and DOM dispatch.
- [ ] **Non-blocking I/O (`std.sys.Poll` / `Uring`) & scoped parallelism (`std.tasks`):** `std.sys.Poll` is live in `vixen_driver` and `vixen-net` alongside `PoolTasks`/`for_n_bounded`. *Remaining:* Linux `std.sys.Uring` + `Net.connect_start`, and `par_for_chunks_mut` / `CachePadded` parallel cascade & tile rasterization.

### Track B3 — Blood Verification, Quality Ratchet & Ecosystem Convergence
- [x] **Thorn retirement & native Blood toolchain:** Retired Thorn (`project.js`, `thorn/`, `thorn.lock`) onto native `workspace.blood { toolchain: "0.0.28" }` + `blood toolchain`. *Remaining:* tag semver releases for sibling repos (`blood-font-raster`, `blood-woff`, `blood-wayland-shm`, `blood-js`) before `v0.15.0`.
- [x] **`pkg/verify`, `@budget`, `blood bench` & hardened sanitizer CI:** Expanded `pkg/verify` (state-machine, fuzzing, `verify.breaks` mutation gates) to all `8` core packages (`web_html`, `css`, `layout`, `paint`, `web_runtime`, `browser_ipc`, `web_storage`, `automation`), `37` `@budget` gates, `100` `blood bench` functions, `Tasks.Deterministic` parity in `vixen-net`, and `test-hardened` (`--guard`, `--asan`, `--fuzz`) in CI & nightly. *Remaining:* `--tsan`/`--ubsan` lanes and `blood bench --save/--compare` CI diffing.
- [x] **Zero-finding Bandage ratchet (matching `blood-js` Wave 4):** Burned down all `302` remaining `high-complexity` functions across `pkg/web_runtime/` (`186` CSS + `116` DOM/WebAPI) plus all lint/advice findings to **`0` errors, `0` warnings, `0` suggestions across `270` files** (**`0.0%` duplication**); ratcheted `bandage-baseline.json` `618 → 302 → 0`, tightened `duplication.threshold` `5.0% → 1.0%`, and promoted CI + `dev quality` to `--fail-on warn`.
- [ ] **Adopt additional `.Blood` first-party packages where they net-reduce code:** Evaluate `pkg/log`, `pkg/cache`, `pkg/pool`, `pkg/sketch`, `pkg/metrics`/`pkg/otel`, and `pkg/crypto` (`crypto.awslc` / `tls.awslc` or `crypto.openssl` for audited TLS/WebCrypto).

### Track E1 — Full CSS Engine Unification & Live WebIDL Codegen
- [x] **Land deferred V3 handoffs & CSS Color 4/5 consolidation:** Landed `style_epoch` layout cache invalidation, first-class `@position-try`/`position-area`, and unified 16-space CSS Color 4/5 into `pkg/css/color.blood` (`−990` net LOC).
- [ ] **Retire duplicated CSS engine in `pkg/web_runtime/css_*.blood`:** Extracted pure value validation/parsing, cascade/CQ/vars, computed-style helpers, animation math, and CSSOM serialization into `pkg/css/`, cutting `pkg/web_runtime/css*.blood` from `40.7k → 23.6k` LOC (`-17.1k` LOC in `web_runtime`, `-4,895` net workspace LOC, `186 → 0` complexity findings). *Remaining:* retire the remaining DOM/JS-coupled CSSOM/computed bridge where feasible with `0` lost WPT subtests.
- [ ] **Complete `pkg/webidl` codegen migration:** Replace hand-written DOM/CSSOM/Web API binding boilerplate in `pkg/web_runtime` (`925` `NAT_` IDs) with generated bindings over `pkg/webidl/registry.blood` + `codegen_v2.blood`.

### Track E2 — Multi-Process GUI Tabs & Live OS Kernel Sandboxing
- [x] **Wire `ProcessSupervisor` + per-origin `vixen-tab` into GUI mode:** Wired interactive per-origin tab isolation, crash recovery, and multi-process verification into `app/` (`--processes` verified).
- [x] **Enforce `SandboxPlan` at the OS kernel level:** Enforced `PR_SET_NO_NEW_PRIVS` + `landlock_restrict_self` (ABI v6 deny-all) + `seccomp(SECCOMP_SET_MODE_FILTER)` (`kill-process`, 44 syscalls / 73 BPF insns) at `vixen-tab` launch via audited coordinator helper `libvixen_sandbox.so` (verified via `/proc/<pid>/status` `NoNewPrivs=1 Seccomp=2 Seccomp_filters=1 Landlock=deny-all`), keeping `bin/vixen-tab` strictly `caps: [.Stdio]` and zero FFI.

### Track E3 — WPT Round 3 Burn-Down, `blood-js` Snapshots & Nightly Replay Corpus
- [x] **Wire `blood-js` `BJSS` v1 snapshots & `SandboxHost` into tabs:** Wired pre-warmed checksummed `BJSS` snapshots (with 2-object manifest GC leak fixed) and `SandboxConfig` step/memory/deadline traps into `web_runtime` / `browser`.
- [x] **Nightly Bloodwright replay corpus & `thirtyfour` live suite:** Shipped `.github/workflows/nightly.yml`, deterministic `scripts/replay-corpus.mjs` (`6/6` fixtures passing CDP + BiDi: Wikipedia, HN, GitHub README, MDN, TodoMVC, Preact SPA), and live `thirtyfour` BiDi tests.
- [ ] **WPT Round 3 burn-down (in progress):** Advanced from `125 → 226 / 1,818` all-pass files (`+101` files, `+1` standalone `anchor-position-writing-modes-001.html`, `0` regressions) and `12,680 → 18,657` passing subtests (`+5,977`, `+7,273` standalone) across Storage, History, Forms, Selection, Events, WebIDL, and CSS Anchor Positioning. *Remaining:* Forms/History/Browsing-the-web, CSS Subgrid/Anchor/Overflow, Pointer/UI Events, Selection, WebSockets/EventSource, IndexedDB, Canvas, and WebIDL.

---

## Upstream Blood Platform Tracking

- **Production TLS & Crypto:** Blood `pkg/tls` security audit + TLS 1.2/1.3 hardening (or swappable `pkg/crypto` / `crypto.openssl` layer for production builds).
- **Networking:** `pkg/http` IPv6 Happy Eyeballs + pooled HTTP/2.
- **Process Sandboxing:** Native `std.sys.PipeChild` Linux Landlock + seccomp-BPF pre-exec hook so `caps: [.Stdio]` children gain kernel enforcement without custom FFI.
- **Compiler & Build Scale:** Single-module LTO, `BLOOD_DAEMON` incremental build latency, and lower link-time peak RAM for monolithic `app` native test builds (`<16 GB` memcg).