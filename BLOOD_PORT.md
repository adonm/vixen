# Porting Target: Rust (Rune) → Blood

This document defines the exact target architecture and migration plan for porting Vixen completely into **[Blood](https://github.com/anomalyco/blood)** (`blood-lang.org`) once the Blood compiler and standard library ship.

---

## 1. Why Blood Is an Ideal Browser Language

Browsers suffer from four chronic engineering problems that Blood directly addresses:

| Browser pain point | Blood primitive | How Vixen uses it |
|---|---|---|
| Memory corruption in parsers & DOM | **Zero `unsafe`**, value semantics, lexical ownership | Flat arenas + `u32` handles eliminate pointer graphs and UAF bugs |
| Ambient authority / sandbox escapes | **Typed effects (`needs` / `fails`)** | Network, disk, storage, clipboard, and scripting become explicit capabilities; site permission prompts are effect handlers |
| Slow incremental rebuilds & WPT loops | **Definition-addressed SQLite store** | Changing one CSS rule or DOM parser function re-checks and re-runs only affected WPT definitions in milliseconds |
| GC pauses & bloated runtimes | **No GC, predictable native binaries** | DOM/layout run in scoped `Arena`s; only page JS uses a bounded, safe handle-table collector |

---

## 2. Crate-by-Crate Translation Map

Because all six core Vixen crates have **zero external dependencies**, `#![forbid(unsafe_code)]`, and no cyclic pointers, each Rust crate maps directly to a Blood module namespace:

| Rust crate (today) | Blood module target | Data & effect mapping |
|---|---|---|
| `vixen-cap` | `vixen::cap` | `NetCap` → `effect Net`, `FsCap` → `effect Fs`, `ClockCap` → `effect Clock`, `StorageCap` → `effect Storage`, `CapError` → `fails CapError`. `PermissionPolicy` becomes a composable effect handler wrapping tab execution. |
| `vixen-dom` | `vixen::dom` | `DomArena` → value struct backed by `needs Arena`; `NodeId(u32)` stays a 32-bit value handle; `parse_html(bytes) -> DomArena needs Arena`. |
| `vixen-style` | `vixen::style` | `parse_stylesheet` and `resolve_styles` are pure functions returning a flat `StyleTree` array parallel to `DomArena`. |
| `vixen-layout` | `vixen::layout` | Pure `build_display_doc(dom, styles, url, width) -> DisplayDoc needs Arena`. Replace/extend `solve_block_geometry` with a Blood port of iterative SoA Flex/Grid layout (modeled on `rune-layout` / `taffy`). |
| `vixen-js` | `vixen::js` | Nova-style `JsHeap` (flat typed arrays of strings/objects/functions indexed by `u32` handles) + bytecode VM + safe index mark-sweep GC. Zero raw pointers, zero `unsafe`. |
| `vixen-browser` | `vixen::browser` | Pure `BrowserState` transitions (`step(state, event) -> (state, effects)`), using Blood `needs` effects for navigation, storage, and permissions. |
| `apps/vixen` | `vixen::host` | **Stage 1:** Keep thin Rune GPU shell calling into Blood staticlib over a flat command buffer. **Stage 2:** Pure Blood GPU/window capability shell emitting Metal/Vulkan/DX12 draw lists directly. |

---

## 3. Target Blood Idioms (Conceptual Translation)

### Explicit Capabilities & Permission Handlers (`vixen-cap`)

Rust prototype (`crates/vixen-cap/src/lib.rs`):
```rust
pub fn fetch_with_caps(
    url: &Url,
    policy: &mut PermissionPolicy,
    net: &dyn NetCap,
    fs: &dyn FsCap,
    clock: &dyn ClockCap,
) -> Result<HttpResponse, CapError>
```

Target Blood equivalent:
```text
fn fetch(url: Url) -> HttpResponse
  needs Net, Fs, Clock, Policy
  fails CapError
```
Private browsing, offline mode, site permission prompts, and deterministic WPT fixtures simply install different effect handlers around `fetch` and `run_tab`—with compile-time proof that a pure parser (`parse_html`, `parse_stylesheet`, `build_display_doc`) cannot touch `Net` or `Fs`.

### Arena DOM & Handle JS Heap (`vixen-dom`, `vixen-js`)

- **DOM:** `DomArena` stays an append-only / generational slab indexed by `NodeId(u32)`. Dropping a tab drops its `Arena` in O(1) without traversing pointer graphs.
- **JS Heap:** Keep `JsValue` as a tagged value enum holding `StrId(u32)`, `ObjId(u32)`, `FnId(u32)`, `DomNode(NodeId)`. Compaction and mark-sweep operate solely on handle arrays, preserving zero `unsafe` and lexical ownership.

---

## 4. Phased Porting Plan & Exit Gates

### Gate 0 — Prototype Baseline (Current Repo, Rust + Rune)
- [x] `#![forbid(unsafe_code)]` across all crates
- [x] Zero external deps in all 6 engine crates
- [x] Flat handle arenas for DOM, layout, and JS heap
- [x] Headless `--dump text|json`, `--js`, and Rune `--snap` verified in CI

### Gate 1 — Pure Engine Core in Blood (`cap` + `dom` + `style` + `layout`)
- Port `vixen-cap`, `vixen-dom`, `vixen-style`, and `vixen-layout` directly into Blood once the compiler drops.
- Keep identical `--dump json` output against `corpus/*.html` (byte-for-byte parity test between Rust prototype and Blood port).
- **Exit criteria:** Pure Blood CLI passes all unit tests + `corpus/` golden JSON diffs with zero `unsafe`.

### Gate 2 — Nova-Style JS VM & DOM Bindings in Blood (`vixen-js`)
- Port `vixen-js` to Blood, upgrading AST walking to a compact register/stack bytecode VM.
- Expand Test262 coverage incrementally using Blood's content-addressed incremental test runner.
- Add `vixen::dom` event dispatch, `fetch` (via `needs Net`), and origin-scoped `localStorage` (via `needs Storage`).
- **Exit criteria:** `corpus/script.html` + targeted Test262 + DOM mutation suite pass with bounded instruction fuel and zero memory leaks.

### Gate 3 — Native Windowing & GPU Presentation
- **Interim (fast path):** Link Blood core into the thin Rune shell (Rune renders `DisplayDoc` command buffers on Metal/Vulkan/DX12).
- **Final (100% Blood):** Emit GPU display lists through Blood's native graphics/window capability layer with Windfoil-style vector text rendering.
- **Target binary size:** `< 10 MB` stripped self-contained binary for the full reading-web browser (no Chromium, Qt, or Skia).

---

## 5. Known Hard Edges (Plan Ahead)

1. **JS JIT vs. Bytecode:** Zero-`unsafe` forbids raw `mmap(PROT_EXEC)` code emission inside user code. Plan on a fast AOT-compiled bytecode VM first; if JIT is ever needed for heavy SPAs, treat it as an isolated runtime/compiler capability rather than ad-hoc unsafe code.
2. **Real-Web Spec Edge Cases:** Use [Ladybird](https://github.com/LadybirdBrowser/ladybird)'s spec-verbatim `LibWeb` / `LibURL` / `LibHTTP` implementations and WPT (Web Platform Tests) as behavioral reference specs—not as C++ code to port line-for-line.
3. **TLS, Compression & Images:** Pure-language implementations (mirroring Anomaly's zero-dep `rune-http`, `rune-deflate`, `rune-brotli`, `rune-jpeg`, `rune-webp` crates) keep the final Blood binary self-contained and tiny.
