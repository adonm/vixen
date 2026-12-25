# Vixen Roadmap

Versioning follows `0.x` pre-1.0 for active web-conformance, architecture, and performance sprints. **`1.0.0`** is reserved for daily-driver browsing (interactive modern SPAs, audited TLS/HTTP2, hardware-accelerated compositing, and browser UX).

---

## Completed Milestones (`v0.1.0` – `v0.12.0`)

- [x] **v0.1–v0.4 (100% Blood Core):** Full Rust → Blood rewrite across HTML5, CSS3, Layout, Paint, ES2024 bytecode VM, WebIDL, cookies/SQLite storage, and native GPU UI (`libc` + `libm` only).
- [x] **v0.5–v0.6 (Multi-Process Isolation & Pure-Blood Platform):** Compile-time `caps: [.Stdio]` `vixen-tab` + isolated `vixen-net` over `browser_ipc`; standalone Tier-1 `blood-woff`, `blood-font-raster`, and `blood-wayland-shm` (`0.9ms` hot frames).
- [x] **v0.7–v0.8 (2-Tier `blood-web` & Spec Scale-Up):** Consolidated 10 engine packages into `adonm/blood-web`; `100%` `html5lib`, `100%` WPT URL, `100%` WPT `css/`, `99.934%` Test262-full, `IpcHttpClient` true network isolation, `6.6×` cumulative JS VM speedup.
- [x] **v0.9–v0.10 (WPT Expanded `97.6%` + WPT Round 2 Launch + Thorn):** `1,117/1,145 (97.6%)` / `99.96%` subtests on WPT Expanded; CSS Nesting/Position/Cascade/Container Queries/Tables, Shadow DOM, Observers, Streams, Fetch, `URLPattern`, WebCrypto; migrated build & CI tooling to **[Thorn](https://github.com/anomalyco/thorn)**.
- [x] **v0.11.0 (WPT Round 2 `69.3%` / `92.7%` Subtests · `80.9%` across 3,821 WPT Files):** CSSOM/Animations/Transitions, Scoped Custom Elements v1, pure-Blood modern + post-quantum WebCrypto (`99.6%`: AES-OCB, ChaCha20-Poly1305, SHA3, cSHAKE, KMAC, Argon2, ML-KEM, Hybrid-KEM, ML-DSA), `490/490` + `68/68` tests, `0` lint findings.
- [x] **v0.12.0 (WPT Round 2 `83.9%` / `95.8%` Subtests · `89.6%` across 3,821 WPT Files):** +333 WPT Round 2 files (`1,914/2,280`) across CSSOM/Animations/Transitions (`86.4%` Modern CSS), Custom Elements/DOM/Shadow/Observers (`77.4%` DOM/WebComp), Container Queries/Tables/Position/Cascade/Streams/Fetch (`94.9%` / `99.3%` Web APIs), and `1,118/1,145 (97.6%)` WPT Expanded (`+1` gain, `0` regressions).

---

## Active & Queued Engineering Sprints

### Sprint 15 (In Progress → `v0.13.0`) — Code Organization, Fast-Iteration Testing & Swarm Speed
- **Modularize `pkg/js`:** Decompose `web_apis.blood` (`48.8k` LOC) and sprint-named files (`s12_dom`, `s13_dom`, `s13_cssom_anim`) into clean domain modules (`dom_nodes`, `dom_events`, `dom_shadow`, `dom_custom_elements`, `dom_observers`, `dom_geometry`, `cssom`, `css_computed`, `css_animations`, `web_encoding`, `web_canvas`) with a single `native_ids.blood` registry and typed `Vm` subsystem fields.
- **Modularize `pkg/layout` & `pkg/css`:** Split `layout.blood` (`22.2k` LOC) by formatting context and `css.blood` (`16.1k` LOC) by stage; introduce dirty-subtree invalidation and layout-box caching.
- **Fast-swarm test harness (`tools/wpt-runner` + `scripts/dev.sh`):** First-class workspace runner with fast `--opt 1 --lto off` inner-loop builds (`~25s` vs `3m+`), `--failing-from <json>` targeted reruns (`<2s`), mandatory `<3s` 40-file cross-track canary smoke gate, `lint-changed`, and 1-command worktree bootstrap.

### Sprint 16 — Real-Web SPA Readiness & Engine Performance
- **Unified Style/Layout Perf:** Unify `pkg/js` computed styles onto `pkg/css` `RuleIndex`, incremental dirty-subtree restyle/relayout, and sparse table span tracks (`span-limits`).
- **Interactive Web APIs:** `WebSocket`, `IndexedDB` over `bsqlite`, `Worker` / `MessageChannel`, full ES Modules + `Intl` core, `<dialog>` top-layer & `popover`.
- **Typography, Compositor & IPC:** Live `@font-face` WOFF2 pipeline, complex script shaping & font fallback, binary/shared-memory `browser_ipc` framing, OS defense-in-depth sandboxing (`seccomp`/`Landlock`), and DevTools/tab UX.

### Upstream Blood Platform Tracking
- Blood `pkg/tls` security audit + TLS 1.2/1.3 hardening; `pkg/http` IPv6 Happy Eyeballs + pooled HTTP/2; optional native JIT backend for `pkg/js`.
