---
title: Roadmap
description: Shipped history (v0.1–v0.14.0, Wave 1 & Wave 2) and Wave 3 Blood-alignment, engine, and daily-driver tracks.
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

- [x] **HashDoS hardening with `std.SecureMap`:** Migrated untrusted web/network maps across `web_cap`, `css`, `net-ipc`, `vixen-net`, `web_storage`, and `automation` (`203` refs across `23` files) to keyed `std.SecureMap`.
- [x] **Explicit capability manifests everywhere:** Sealed explicit `caps` declarations on `pkg/conformance` (`caps: []`), `pkg/net-ipc`, and `app/`; `audit-safety` enforces `18/18` PASS (`10/18` pure `caps: []`, `0` unsafe, `0` extern).
- [x] **Scoped scratch arenas (`provide { std.mem.Arena }`):** Adopted compile-time escape-checked scratch arenas across `web_html`, `browser_ipc`, `net-ipc`, and `layout` (`12` regions across `6` files).
- [x] **Design-by-Contract (`requires` / `ensures`):** Added `29` checked contracts across `web_html/dom.blood`, `browser_ipc/{shm_ring,sandbox}.blood`, and `layout/{layout,fragment,metrics}.blood`.
- [ ] **Linear protocol & resource handles:** Expanded from `6 → 11` linear handles (`BlobLease`, `SandboxGuard`, `CdpSession`, `BidiSession`, `IpcTabMsg`, `IpcNetMsg`, `ShmRing`, `BrowserDb`, `DiskHttpCache`, `ActiveDiskCache`, `ClientConn`). *Remaining:* promote `TabProcess`, `NetWorker`, and `WaylandSurface`/GPU buffers to `linear`.

### Track B2 — Blood Performance, Data Layout & Async I/O

- [x] **`@derive(std.SoA)` on hot engine arenas:** Adopted `@derive(std.SoA)` on `FragmentBounds` (`layout`), `RuleIndex` (`css`), and `paint` spatial indices.
- [x] **Binary codec consolidation on `@derive(bind.Pack)`:** Unified `VTB\x01` (`browser_ipc`), `VNB\x01` (`net-ipc`), `DisplayList` (`paint`), and `DiskHttpCache` headers onto `@derive(bind.Pack)` (`43` refs).
- [ ] **Hot/cold splitting (`@cold` / `@inline(never)`) & zero-copy loops:** `59` `@cold` annotations landed across `paint`, `layout`, and `css`. *Remaining:* `blood profile --lines --alloc --static`-guided zero-clone sweep across `web_runtime` and cascade hot loops.
- [ ] **Non-blocking I/O (`std.sys.Poll` / `Uring`):** `std.sys.Poll` is live in `vixen_driver` and `vixen-net` alongside `PoolTasks`/`for_n_bounded`. *Remaining:* optional Linux `std.sys.Uring` + `Net.connect_start` and parallel cascade/tile rasterization.

### Track B3 — Blood Verification, Bandage Ratchet & Ecosystem Convergence

- [x] **Thorn retirement & native Blood toolchain:** Retired Thorn (`project.js`, `thorn/`, `thorn.lock`) onto native `workspace.blood { toolchain: "0.0.28" }` + `blood toolchain`. *Remaining:* tag semver releases for `blood-font-raster`, `blood-woff`, `blood-wayland-shm`, and `blood-js`.
- [x] **Expand `pkg/verify`, `@budget`, `blood bench` & sanitizer gates:** Wired `pkg/verify` (state-machine, fuzzing, `verify.breaks`) across all `8` core packages, `37` `@budget` gates, `100` `blood bench` functions, `Tasks.Deterministic` parity in `vixen-net`, and `test-hardened` (`--guard`, `--asan`, `--fuzz`) in CI & nightly. *Remaining:* `--tsan`/`--ubsan` lanes and `blood bench --save/--compare` CI diffing.
- [x] **Zero-finding Bandage ratchet (matching `blood-js` Wave 4):** Burned down all `302` remaining `high-complexity` functions in `pkg/web_runtime/` plus all advice findings to **`0` findings across `270` files** (**`0.0%` duplication**), ratcheted `bandage-baseline.json` `618 → 302 → 0`, tightened duplication `5% → 1%`, and promoted CI + `dev quality` to `--fail-on warn`.
- [ ] **Adopt additional `.Blood` first-party packages where they net-reduce code:** Evaluate `pkg/log`, `pkg/cache`, `pkg/pool`, `pkg/metrics`, and `pkg/crypto/awslc` + `pkg/tls/awslc` to replace hand-rolled utilities and unaudited TLS where appropriate.

### Track E1 — Engine Unification & Code Reduction

- [x] **Land deferred V3 handoffs & CSS Color 4/5 consolidation:** Landed `style_epoch` layout cache invalidation, first-class `@position-try`/`position-area`, and unified 16-space CSS Color 4/5 into `pkg/css/color.blood` (`−990` net LOC).
- [ ] **Retire duplicated CSS engine in `pkg/web_runtime/css_*.blood`:** Extracted pure value validation/parsing, cascade/CQ/vars, computed-style helpers, animation math, and CSSOM serialization into `pkg/css/`, reducing `pkg/web_runtime/css*.blood` from `40.7k → 23.6k` LOC (`-17.1k` LOC in `web_runtime`, `-4,895` net workspace LOC, `186 → 0` complexity findings). *Remaining:* consolidate the remaining DOM/JS-coupled CSSOM/computed bridge.
- [ ] **Complete `pkg/webidl` codegen migration:** Replace hand-written DOM/CSSOM/Web API binding boilerplate in `pkg/web_runtime` (`925` `NAT_` IDs) with generated bindings over `pkg/webidl/registry.blood` + `codegen_v2.blood`.

### Track E2 — OS-Kernel Sandbox & Daily-Driver GUI Isolation

- [x] **Wire `ProcessSupervisor` + per-origin `vixen-tab` into GUI mode:** Wired interactive per-origin tab isolation, crash recovery, and multi-process verification into `app/` (`--processes` verified).
- [x] **Enforce `SandboxPlan` at the OS kernel level:** Enforced `PR_SET_NO_NEW_PRIVS` + `landlock_restrict_self` (ABI v6 deny-all) + `seccomp(SECCOMP_SET_MODE_FILTER)` on `vixen-tab` spawn via audited coordinator helper `libvixen_sandbox.so` (`NoNewPrivs=1 Seccomp=2 Seccomp_filters=1 Landlock=deny-all`), keeping `bin/vixen-tab` strictly `caps: [.Stdio]` and zero FFI.

### Track E3 — Modern SPA Conformance, Snapshots & Real-Web Polish

- [x] **Wire `blood-js` `BJSS` v1 snapshots & `SandboxHost` into tabs:** Wired pre-warmed checksummed `BJSS` snapshots (manifest GC leak fixed) and `SandboxConfig` step/memory/deadline traps into tabs.
- [x] **Nightly Bloodwright replay corpus & `thirtyfour` live suite:** Shipped `.github/workflows/nightly.yml`, deterministic `scripts/replay-corpus.mjs` (`6/6` fixtures CDP + BiDi), and live `thirtyfour.protocol` BiDi tests.
- [ ] **WPT Round 3 burn-down (in progress):** Advanced from `125 → 226 / 1,818` all-pass files (`+101` files, `+1` standalone, `0` regressions) and `12,680 → 18,657` passing subtests across Storage, History, Forms, Selection, Events, WebIDL, and CSS Anchor Positioning.