# Vixen Roadmap

Versioning follows `0.x` pre-1.0 for active web-conformance, architecture, and performance sprints. **`1.0.0`** is reserved for daily-driver browsing (interactive modern SPAs, audited TLS/HTTP2, hardware-accelerated compositing, and browser UX).

---

## Completed Milestones (`v0.1.0` – `v0.13.0`)

- [x] **v0.1–v0.4 (100% Blood Core):** Full Rust → Blood rewrite across HTML5, CSS3, Layout, Paint, ES2024 bytecode VM, WebIDL, cookies/SQLite storage, and native GPU UI (`libc` + `libm` only).
- [x] **v0.5–v0.6 (Multi-Process Isolation & Pure-Blood Platform):** Compile-time `caps: [.Stdio]` `vixen-tab` + isolated `vixen-net` over `browser_ipc`; standalone Tier-1 `blood-woff`, `blood-font-raster`, and `blood-wayland-shm` (`0.9ms` hot frames).
- [x] **v0.7–v0.8 (2-Tier `blood-web` & Spec Scale-Up):** Consolidated 10 engine packages into `adonm/blood-web`; `100%` `html5lib`, `100%` WPT URL, `100%` WPT `css/`, `99.934%` Test262-full, `IpcHttpClient` true network isolation, `6.6×` cumulative JS VM speedup.
- [x] **v0.9–v0.10 (WPT Expanded `97.6%` + WPT Round 2 Launch + Thorn):** `1,117/1,145 (97.6%)` / `99.96%` subtests on WPT Expanded; CSS Nesting/Position/Cascade/Container Queries/Tables, Shadow DOM, Observers, Streams, Fetch, `URLPattern`, WebCrypto; migrated build & CI tooling to **[Thorn](https://github.com/anomalyco/thorn)**.
- [x] **v0.11.0 (WPT Round 2 `69.3%` / `92.7%` Subtests · `80.9%` across 3,821 WPT Files):** CSSOM/Animations/Transitions, Scoped Custom Elements v1, pure-Blood modern + post-quantum WebCrypto (`99.6%`: AES-OCB, ChaCha20-Poly1305, SHA3, cSHAKE, KMAC, Argon2, ML-KEM, Hybrid-KEM, ML-DSA), `490/490` + `68/68` tests, `0` lint findings.
- [x] **v0.12.0 (WPT Round 2 `83.9%` / `95.8%` Subtests · `89.6%` across 3,821 WPT Files):** +333 WPT Round 2 files (`1,914/2,280`) across CSSOM/Animations/Transitions (`86.4%` Modern CSS), Custom Elements/DOM/Shadow/Observers (`77.4%` DOM/WebComp), Container Queries/Tables/Position/Cascade/Streams/Fetch (`94.9%` / `99.3%` Web APIs), and `1,118/1,145 (97.6%)` WPT Expanded (`+1` gain, `0` regressions).
- [x] **v0.13.0 (Blood `0.0.25`, Incremental Engine, AI Automation `--extract`/`--mcp`, DevTools REPL & Kernel Sandbox/SHM IPC):** Upgraded to `blood 0.0.25` + `blood-web@v0.13.0` (`web_html`, incremental style/layout/paint engine with live `RenderStats` telemetry, `pkg/automation` Markdown/a11y/JSON/audit extraction & stdio JSON-RPC 2.0 MCP server, DevTools Console REPL + `Ctrl+Tab`/`Ctrl+Shift+Tab`, pure-Blood `SandboxPlan` Landlock/seccomp-BPF + CRC32C `ShmRing` + sealed `BlobRef` IPC); `433/433` conformance, `75/75` tests, `0` lint findings, `0` bandage findings.

---

## Active & Queued Engineering Sprints

### Sprint 15 (Completed on `blood-web/s15-integration` → `v0.13.0`) — Modularization, Blood `0.0.23` & Fast Swarm Harness
- [x] **Modularized `pkg/js`, `pkg/css`, `pkg/layout`:** Decomposed `web_apis.blood` into 28 domain modules + centralized `native_ids.blood`; split `pkg/css` (9 files) and `pkg/layout` (11 files) + sparse table span tracks.
- [x] **Fast-swarm harness & Blood `0.0.23`:** Workspace `tools/wpt-runner`, unified `scripts/wpt_cli.py`, btrfs-reflink warm worktree cache seeding (`2.85s` `--dev` WPT builds).

### Sprint 16 (Completed on `blood-web/s15-integration` — `90.3%` WPT Round 2!)
- [x] Five parallel tracks delivered **+162 all-pass WPT Round 2 files** (`2,058/2,280`, **90.3%**) and **+5 Expanded** (`1,112/1,145`, **97.1%**) across `cssom`/`css-cascade`/`css-nesting`, `custom-elements`/`shadow-dom`, `dom/nodes`/`dom/events`/Web APIs, `intersection-observer`/`resize-observer`, and `css-animations`/`css-transitions`/`css-tables`/`css-position`.

### Sprint 17–20 (In Flight — see [`blood-web/ROADMAP.md`](../blood-web/ROADMAP.md)) — Fastest Pure-Safe JS Engine, SIMD/Parallel Engine & Tier-2 JS→Blood→LLVM
- **Sprint 17 (Tier-0 Pure-Safe JS Engine):** Pure-Blood `tools/js-bench` + 0-stale PGO+ThinLTO + 4-way poly/proto/method ICs + ropes + nursery GC (**2.65×** cumulative speedup already landed; `json-roundtrip` **1.9× faster than Node V8**); Wave 2A NaN-boxed `u64` + `AtomId` + 3-address Register VM + Lite Loop in flight; Wave 3B Tier-0 Turbo (32-bit `u32` register ops, exhaustive 256-arm `u8` threaded dispatch + `mut [u64]` slice loops, `numeric_leaf`/`inline_expr`/`node_projection` zero-frame fast entries, flat `Vec<u64>` inline-slot word heap, sticky-mark-bit non-moving nursery GC, `std.SecureMap` HashDoS protection, lazy per-function compile, watched transition ICs, startup snapshot).
- **Sprint 18 (Whole-Engine Speed & Pure-Blood Tooling):** Zero-`unsafe` `u8x32` SIMD HTML5 (**987 MB/s**) & CSS (**319 MB/s**, **467.8×** Stylo invalidation restyle), damage-tracked `FragmentTree` (**517.7×** geometry, **`1.34 ns`** headless paint), pure-Blood `tools/dev` (**2.01× faster** than Python, retired all Bash/Python scripts), build-time `pkg/webidl` codegen; Wave 3A in-place CSS `RuleIndex` splicing, `pkg/browser` wiring, `pkg/web-cap` SIMD, and WPT harness unlocks in flight.
- **Sprint 19 (Tier 0 + Tier 2 JS → Pure Safe Blood `caps: []` → LLVM `-O3`):** `pkg/js-blood-aot` live (**33.9 µs** 100k SAXPY, **3.13 ns/iter** shape-guarded slots, **0.2 ms** BLAKE3 warm disk-cache reload, every emitted module verified `caps: []` + `0` lint); Wave 3A fast-compile + multi-fn batching + `std.simd` emitter in flight, followed by Wave 3B live Register-VM wiring + Tier-2 RegExp compilation + 6-mode Tier-0/Tier-2/GC parity & `deep_nesting` fuzzing CI.
- **Sprint 20 (Unification, Wasm, Single-Module IR + Linker Ordering, Headless Automation & `blood-js` Reorg):** Unify `pkg/js/css_*` → `pkg/css/` + migrate DOM bindings to `pkg/webidl` codegen; pure-Blood `pkg/wasm` + Wasm SIMD; single-module LLVM IR (`--emit ir` → `llvm-link` → `clang -O3` + PGO + LLVM tail-duplication + `--symbol-ordering-file`) + 12 real-world npm library benchmarks; CDP/WebDriver BiDi/MCP + Markdown/JSON extraction; **decouple pure ES2025 `pkg/js` (`caps: []`, `regex`-only dep) from browser `pkg/web-runtime` via `HostBridge` and extract standalone `adonm/blood-js` (`pkg/js` + `pkg/js-blood-aot` + `pkg/wasm`)**; plus Vixen live `@font-face` WOFF2, complex script shaping, binary/SHM `browser_ipc`, `seccomp`/`Landlock`, and DevTools/tab UX.

### Upstream Blood Platform Tracking
- Blood `pkg/tls` security audit + TLS 1.2/1.3 hardening; `pkg/http` IPv6 Happy Eyeballs + pooled HTTP/2; Blood compiler single-module LTO & `BLOOD_DAEMON` incremental Tier-2 compile latency.
