# Vixen Architecture

Vixen is structured as a **pure, arena-oriented browser pipeline** hosted inside a thin **Rune** GPU shell. Every architectural decision is constrained by two goals:

1. **Smallest practical self-contained binary** with fast startup and low RAM on the reading web.
2. **Clean, mechanical portability to Blood** (`anomalyco/blood` — zero `unsafe`, value semantics, lexical ownership, `needs`/`fails` typed effects, and content-addressed definitions).

---

## 1. End-to-End Pipeline

```text
  Omnibox / Link Click
          │
          ▼
  ┌──────────────────┐   explicit traits: NetCap / FsCap / ClockCap
  │    vixen-cap     │   gated by PermissionPolicy (origin x SiteCapability)
  └────────┬─────────┘
           │ HttpResponse { final_url, status, content_type, body }
           ▼
  ┌──────────────────┐
  │    vixen-dom     │   parse_html(body) -> DomArena (flat Vec<Node>, NodeId(u32))
  └────────┬─────────┘
           │ &mut DomArena
           ▼
  ┌──────────────────┐   if PermissionPolicy allows SiteCapability::Scripting:
  │    vixen-js      │   JsVm runs inline scripts on flat u32 handle tables,
  └────────┬─────────┘   mutates DomArena via NodeId, runs zero-unsafe index GC
           │ &DomArena + Palette
           ▼
  ┌──────────────────┐
  │   vixen-style    │   resolve_styles() -> StyleTree (Vec<ComputedStyle> indexed by NodeId)
  └────────┬─────────┘
           │ (&DomArena, &StyleTree, &Url, viewport_width)
           ▼
  ┌──────────────────┐
  │   vixen-layout   │   build_display_doc() -> DisplayDoc (Vec<BlockNode>, BlockId(u32))
  └────────┬─────────┘
           │ DisplayDoc + PageMetrics
           ▼
  ┌──────────────────┐
  │    apps/vixen    │   Rune GPU chrome + scrollable viewport + Inspector + CLI (--snap/--dump)
  └──────────────────┘
```

Every stage consumes immutable values (or mutates a single owned arena) and produces an explicit value. There are no background engine daemons, no global singletons, and no hidden network or filesystem I/O inside `crates/*`.

---

## 2. Four Blood-Shaped Invariants

These invariants are enforced across all crates today so porting to Blood requires no structural rewrite:

### Invariant A — Zero `unsafe`
Workspace lint `[workspace.lints.rust] unsafe_code = "forbid"` plus crate-level `#![forbid(unsafe_code)]`. Neither the DOM, CSS engine, layout engine, JS VM/GC, nor browser state machine relies on raw pointers, `transmute`, or inline FFI.

### Invariant B — Flat Arenas + `u32` Handles (No Pointer Cycles)
- **DOM (`vixen-dom`):** `DomArena { nodes: Vec<Node> }`. Parent/child/sibling edges are `Option<NodeId>` where `NodeId(u32)` is `Copy`.
- **Style (`vixen-style`):** `StyleTree { styles: Vec<ComputedStyle> }` stored parallel to `DomArena::nodes` (Structure-of-Arrays).
- **Layout (`vixen-layout`):** `DisplayDoc { blocks: Vec<BlockNode> }` indexed by `BlockId(u32)`.
- **JS Heap (`vixen-js`):** `JsHeap` stores strings, objects, and functions in separate typed `Vec`s addressed by `StrId(u32)`, `ObjId(u32)`, and `FnId(u32)`. `JsValue` is a `Copy` enum with zero pointers.

### Invariant C — Explicit Capability Traits (No Ambient Authority)
`crates/vixen-cap` defines `NetCap`, `FsCap`, `ClockCap`, and `StorageCap`.
- In production (`apps/vixen/src/caps.rs`), `HostNet` (`ureq` + pure-Rust `rustls`), `HostFs`, and `HostClock` supply live OS access.
- In tests (`vixen_cap::MemoryCaps`), an in-memory map + virtual clock makes navigation, script execution, and capability auditing 100% deterministic and offline.
- `PermissionPolicy` gates every origin capability request (`Net`, `Fs`, `Script`, `Storage`, `Clipboard`) and writes an audit trail visible in the browser's **Inspect** sidebar.

### Invariant D — Zero Third-Party Dependencies in Core Crates
All six crates under `crates/` depend solely on the Rust standard library and each other. Third-party crates (`rune`, `ureq`) exist only at the outer `apps/vixen` host shell. This minimizes both binary size and Blood porting surface.

---

## 3. Crate Breakdown

### `crates/vixen-cap`
- Pure `Url` parser and relative/fragment resolver (`http`, `https`, `file`, `vixen`, `about`).
- `NetCap`, `FsCap`, `ClockCap`, `StorageCap`, `CapError`.
- `PermissionPolicy` and `CapabilityEvent` audit ring buffer.
- `MemoryCaps` deterministic test harness.

### `crates/vixen-dom`
- HTML5-aware tokenizer and tree builder: void tags, raw-text tags (`script`, `style`, `title`, `textarea`, `noscript`), implicit closing (`<p>`, `<li>`, `<td>`, `<th>`, `<tr>`, `<head>`), comments, and named/numeric HTML entity decoding.
- Query helpers (`title`, `base_href`, `inline_stylesheets`, `inline_scripts`, `get_element_by_id`, `query_selector`, `text_content`, `set_text_content`).

### `crates/vixen-style`
- CSS parser handling comments, rulesets, comma-separated selectors, descendant and child (`>`) combinators, tag/id/class/attribute specificity, `@media` unwrapping, and inline `style=""`.
- Reading-focused dark and light `Palette` presets integrated into the UA stylesheet cascade.

### `crates/vixen-layout`
- Converts `(DomArena, StyleTree, Url, viewport_width)` into a flat `DisplayDoc` with `Paragraph`, `CodeBlock`, `Rule`, `Container`, and `FlexRow` blocks, resolved links, `#fragment` anchor map, find-in-page matcher, and deterministic `--dump text` / `--dump json` outputs.

### `crates/vixen-js`
- Nova-inspired handle-indexed JS runtime with strict instruction fuel (`max_instructions = 100_000`).
- Supports `let`/`const`/`var`, functions, `if`/`else`, `while`, `return`, object literals, binary/unary operators, member read/write, and safe DOM bindings (`document.title`, `document.getElementById`, `document.querySelector`, `el.textContent`, `el.getAttribute`/`setAttribute`, `console.log`).
- Runs a zero-`unsafe` mark-and-sweep collector (`JsHeap::collect_garbage`) over `ObjId` indices and reports live/reclaimed handles to the Inspector.

### `crates/vixen-browser`
- Pure `BrowserState`: multi-tab management (`TabId(u32)`), per-tab navigation history, omnibox resolution (URL / local file / bare domain / DuckDuckGo HTML search), bookmarks, zoom, theme toggle, scripting capability toggle, and built-in `vixen://` pages rendered through Vixen's own pipeline.

### `apps/vixen`
- Native Rune GPU desktop client (`rune::App`, `rune::Latest` worker pool for non-blocking HTTPS fetches, `rune::ScrollSpec`, `rune::TextEdit`, `rune::Runtime` headless UI tests).
- Built-in headless CLI:
  - `--dump text|json <target>` for deterministic layout CI checks
  - `--js <expr>` for direct JS VM testing
  - `--snap <out.png> [--scene welcome|blood|script|inspect]` for displayless Rune visual snapshots

---

## 4. Optional Heavy-Engine Escape Hatch

If daily-driver compatibility on heavy JS web apps is needed before `vixen-js` and `vixen-layout` mature, `apps/vixen` can host an optional out-of-process sidecar (such as `anomalyco/opencode-rune`'s `browser-pane` CEF sidecar or a Ladybird `ViewImplementation` bridge) strictly behind a tab-level `TabBackend` enum in `apps/vixen`—keeping all `crates/*` pure and untouched for the Blood port.
