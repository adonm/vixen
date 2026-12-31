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

- [ ] **HashDoS hardening with `std.SecureMap`:** Audit and migrate every map keyed by untrusted web/network input (HTTP headers, cookies, URL query params, CSS custom properties & class/ID indexes, DOM attributes/IDs, CDP/BiDi/IPC tables) to `std.SecureMap`.
- [ ] **Linear protocol & resource handles:** Expand `linear` types + `defer`/`errdefer` beyond the current 6 handles to `TabProcess`, `NetWorker`, `BlobRef` shared-memory leases, `WaylandSurface`/GPU buffers, `CdpSession`/`BidiSession`, and `SandboxGuard`.
- [ ] **Scoped scratch arenas (`provide { std.mem.Arena }`):** Adopt compile-time escape-checked scratch arenas for per-frame cascade, layout, paint, and IPC decode scratch allocations.
- [ ] **Design-by-Contract (`requires` / `ensures`):** Add executable contracts on arena handle bounds, `ShmRing` ring/MAC invariants, `TileCache` dirty-rect bounds, and `DiskHttpCache` LRU invariants.
- [ ] **Explicit capability manifests everywhere:** Add explicit `caps` declarations to `pkg/conformance` (`caps: []`), `pkg/net-ipc`, and `app/` so no workspace member relies on implicit unbounded local caps.

### Track B2 — Blood Performance, Data Layout & Async I/O

- [ ] **`@derive(std.SoA)` on hot engine arenas:** Benchmark and adopt Structure-of-Arrays on `DisplayList`, `LayoutBox`, `RuleIndex`, and `TileCache` where traversal touches subsets of fields.
- [ ] **Hot/cold splitting (`@cold` / `@inline(never)`) & zero-copy loops:** Profile `css`, `layout`, `paint`, and `web_runtime` with `blood profile --lines --alloc --static`; outline error/slow paths with `@cold`, hoist `let b: [u8] = s`, `Bytes.write_spare`, and lock hot paths with `@budget(max_heap_allocs: 0)` wrappers.
- [ ] **Binary codec consolidation on `@derive(bind.Pack)`:** Evaluate replacing hand-rolled binary header encoders in `browser_ipc` / `net-ipc` with `@derive(bind.Pack)` + `std.bytes.SpanCursor`.
- [ ] **Non-blocking I/O (`std.sys.Poll` / `Uring`):** Adopt `std.sys.Poll` (and optional `std.sys.Uring.open` with `Poll` fallback on Linux) + `Net.connect_start` in `vixen-net` and `vixen_driver` to replace thread-per-connection blocking loops.

### Track B3 — Blood Verification, Bandage Ratchet & Ecosystem Convergence

- [ ] **Zero-finding Bandage ratchet (matching `blood-js` Wave 4):** Burn down the `585` baselined findings in `bandage-baseline.json` to `0`, tighten duplication from `5% → 1%`, and promote CI + `dev quality` to `--fail-on warn`.
- [ ] **Expand `pkg/verify`, `@budget`, `blood bench` & sanitizer gates:** Add `pkg/verify` state-machine, fuzzing, and `verify.breaks` mutation suites to `pkg/layout`, `pkg/paint`, `pkg/web_runtime`, `pkg/web_storage`, and `pkg/automation`; integrate `--save`/`--compare` regression tracking and `--guard` sanitizer lanes.
- [ ] **Toolchain & sibling release convergence:** Retire Thorn (`project.js`, `thorn/`, `thorn.lock`) once native `workspace.blood` + `blood toolchain` fully covers CI/dev; tag clean semver releases for `blood-font-raster`, `blood-woff`, `blood-wayland-shm`, and `blood-js`.
- [ ] **Adopt additional `.Blood` first-party packages where they net-reduce code:** Evaluate `pkg/log`, `pkg/cache`, `pkg/pool`, `pkg/metrics`, and `pkg/crypto/awslc` + `pkg/tls/awslc` (introduced in Blood `0.0.28`) to replace hand-rolled utilities and unaudited TLS where appropriate.

### Track E1 — Engine Unification & Code Reduction

- [ ] **Retire duplicated CSS engine in `pkg/web_runtime/css_*.blood`:** Consolidate remaining duplicated cascade/value/computed logic into `pkg/css/` (target `-15k to -25k` net LOC, single source of truth).
- [ ] **Complete `pkg/webidl` codegen migration:** Replace hand-written DOM/CSSOM/Web API binding boilerplate in `pkg/web_runtime` with generated bindings over `pkg/webidl/registry.blood`.
- [ ] **Land deferred V3 handoffs cleanly:** Re-split and land `@position-try`/`position-area` anchor-positioning fallback (keeping all helpers under Bandage complexity ≤ 35) and CSS Typed OM `CSSStyleValue`/`CSSUnitValue`.

### Track E2 — OS-Kernel Sandbox & Daily-Driver GUI Isolation

- [ ] **Wire `ProcessSupervisor` + per-origin `vixen-tab` into GUI mode:** Full interactive tab isolation, sad-tab crash recovery UI, 50-cycle open/close 0-leak test, and `--isolated` Top-20 + local SPA parity.
- [ ] **Enforce `SandboxPlan` at the OS kernel level:** Apply `PR_SET_NO_NEW_PRIVS` + `landlock_restrict_self` + `seccomp(SECCOMP_SET_MODE_FILTER)` on `vixen-tab` spawn (via upstream `std.sys.PipeChild` sandbox hooks or a quarantined `pkg/sandbox_os` FFI leaf), keeping `bin/vixen-tab` strictly `caps: [.Stdio]` and zero FFI.

### Track E3 — Modern SPA Conformance, Snapshots & Real-Web Polish

- [ ] **WPT Round 3 burn-down:** Raise the `1,818`-test Round 3 SPA corpus (`54.1%` subtests baseline) across Navigation/History, Shadow DOM, Observers, Forms, Selection, and CSSOM.
- [ ] **Wire `blood-js` `BJSS` v1 snapshots & `SandboxHost` into tabs:** Boot per-tab JS realms from pre-warmed checksummed `BJSS` snapshots (`2.3×` faster startup) and expose deterministic step/memory budgets via `SandboxHost` for hostile pages and automation runs.
- [ ] **Nightly Bloodwright replay corpus & `thirtyfour` live suite:** Stand up `.github/workflows/nightly.yml` + deterministic replay fixtures (`scripts/replay-*`) for modern web app regression tracking, plus live `thirtyfour.protocol` integration tests against `serve --bidi`.