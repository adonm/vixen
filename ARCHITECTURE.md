# Vixen Architecture

Vixen is a **100% Blood, arena-oriented web browser** designed around two constraints:

1. **Smallest practical self-contained native binary** (~4.03 MB / 3.85 MiB on Linux `x86_64`, linked only against `libc` and `libm`) with fast startup and low RAM.
2. **Pure, value-oriented, capability-typed design** leveraging Blood's zero-`unsafe` core, lexical ownership, `service`/`layer`/`needs`/`fails` effects, and content-addressed compilation store.

---

## 1. End-to-End Pipeline

```text
  Omnibox / Link Click / CLI target
          │
          ▼
  ┌──────────────────┐   needs { vixen.cap.Net, std.sys.Fs, std.sys.Clock }
  │    pkg/cap       │   fails { vixen.cap.Error }
  └────────┬─────────┘   gated by PermissionPolicy (origin x SiteCapability)
           │ HttpResponse { final_url, status, content_type, body }
           ▼
  ┌──────────────────┐
  │    pkg/dom       │   parse_html(body) -> Arena (flat Vec<Node>, NodeId(u32))
  └────────┬─────────┘
           │ mut Arena
           ▼
  ┌──────────────────┐   if PermissionPolicy allows SiteCapability.Scripting:
  │    pkg/js        │   Vm runs inline scripts on flat u32 handle tables,
  └────────┬─────────┘   mutates Arena via NodeId, runs zero-unsafe mark-sweep GC
           │ Arena + Palette
           ▼
  ┌──────────────────┐
  │   pkg/style      │   resolve_styles() -> Tree (Vec<ComputedStyle> indexed by NodeId)
  └────────┬─────────┘
           │ (Arena, Tree, Url, viewport_width)
           ▼
  ┌──────────────────┐
  │   pkg/layout     │   build_display_doc() -> DisplayDoc (Vec<BlockNode>, BlockId(u32))
  └────────┬─────────┘
           │ DisplayDoc + PageMetrics
           ▼
  ┌──────────────────┐
  │      app/        │   pkg/ui GPU chrome + viewport + Inspector + LiveNet + CLI
  └──────────────────┘
```

Every engine stage takes borrowed values (or mutates one owned arena) and produces an explicit value. There are no background engine daemons, no global singletons, and no ambient OS I/O inside `pkg/*`.

---

## 2. Four Core Invariants

### Invariant A — Zero `unsafe` in Engine Packages
All six engine packages (`pkg/cap`, `pkg/dom`, `pkg/style`, `pkg/layout`, `pkg/js`, `pkg/browser`) are 100% pure Blood with zero FFI and zero `unsafe`. Only `app/package.blood` explicitly opts into `allow_ffi: true` for Blood's `pkg/ui` / `pkg/ui/app` window host and explicit capability grants (`caps: [.Clock, .Fs, .Net, .Process, .Random, .Scheduler]`) for `pkg/http`.

### Invariant B — Flat Arenas + `u32` Handles (No Pointer Cycles)
- **DOM (`vixen.dom`):** `Arena { nodes: Vec<Node> }`. Parent/child/sibling edges are `Option<NodeId>` where `NodeId { raw: u32 }` is `@derive(Copy)`.
- **Style (`vixen.style`):** `Tree { styles: Vec<ComputedStyle> }` stored parallel to `Arena.nodes`.
- **Layout (`vixen.layout`):** `DisplayDoc { blocks: Vec<BlockNode> }` indexed by `BlockId { raw: u32 }`.
- **JS Heap (`vixen.js`):** `Heap` stores strings, objects, and functions in separate typed `Vec`s addressed by `StrId`, `ObjId`, and `FnId` (`u32`). `Value` is a `@derive(Copy)` enum with zero raw pointers; `AstArena` stores expressions and statements in flat `Vec`s addressed by `ExprId`/`StmtId`.

### Invariant C — Explicit Blood Effects & Layers (No Ambient Authority)
`pkg/cap` defines `pub service Net` and `pub layer Net.Offline`.
- **Live execution (`app/main.blood` + `app/host.blood`):** installs `provide { std.sys.Host, http.DnsLookup, http.ClientFetch(...), LiveNet }`.
- **Offline tests (`pkg/browser/browser_tests.blood`, `app/ui_tests.blood`):** install `provide { vixen.cap.Net.Offline, std.sys.MemFs, std.sys.Clock.Fixed }` or `provide { http.Client.Stub(...), LiveNet, std.sys.MemFs, std.sys.Clock.Fixed }` — 100% deterministic with zero real sockets or disk touches.
- `PermissionPolicy` gates every origin capability request (`Net`, `Fs`, `Script`, `Storage`, `Clipboard`) and logs the last 64 decisions to the live **Inspect** sidebar.

### Invariant D — Zero External Dependencies in `pkg/*`
All seven packages under `pkg/` (`cap`, `dom`, `style`, `layout`, `js`, `conformance`, `browser`) depend solely on Blood's `std` and each other. External Blood packages (`ui`, `ui.app`, `http`, `brotli`, `image`, `cache`) are isolated in `app/` and declared with explicit capability grants in `workspace.blood` and `app/package.blood`.

---

## 3. Package Breakdown

### `pkg/cap` (`vixen.cap`)
- Pure `Url` parser and relative/fragment resolver (`http`, `https`, `file`, `vixen`, `about`).
- `Error`, `HttpResponse`, `service Net`, `layer Net.Offline`.
- `PermissionPolicy`, `SiteCapability`, `Decision`, and bounded `CapabilityEvent` audit log.

### `pkg/dom` (`vixen.dom`)
- HTML5-aware tokenizer and tree builder: void tags, raw-text tags (`script`, `style`, `title`, `textarea`, `noscript`), implicit closing (`<p>`, `<li>`, `<td>`, `<th>`, `<tr>`, `<head>`), comments, and named/numeric UTF-8 entity decoding.
- Query helpers (`title`, `base_href`, `inline_stylesheets`, `inline_scripts`, `get_element_by_id`, `query_selector`, `text_content`, `set_text_content`).

### `pkg/style` (`vixen.style`)
- CSS parser handling comments, rulesets, comma-separated selectors, descendant and child (`>`) combinators, tag/id/class/attribute specificity, `@media` unwrapping, and inline `style=""`.
- Reading-focused dark and light `Palette` presets integrated into the UA stylesheet cascade.

### `pkg/layout` (`vixen.layout`)
- Converts `(Arena, Tree, Url, viewport_width)` into a flat `DisplayDoc` with `Paragraph`, `CodeBlock`, `Rule`, `Container`, and `FlexRow` blocks, resolved links, `#fragment` anchor map, find-in-page matcher, and deterministic `--dump text` / `--dump json` outputs.

### `pkg/js` (`vixen.js`)
- Nova-inspired handle-indexed JS runtime with strict instruction fuel (`max_instructions = 100_000`).
- Supports `let`/`const`/`var`, functions, `if`/`else`, `while`, `return`, object literals, binary/unary operators, member read/write, and safe DOM bindings (`document.title`, `document.getElementById`, `document.querySelector`, `el.textContent`, `el.getAttribute`/`setAttribute`, `console.log`).
- Runs a zero-`unsafe` mark-and-sweep collector (`Heap.collect_garbage`) over `ObjId` indices and reports live/reclaimed handles to the Inspector.

### `pkg/browser` (`vixen.browser`)
- Pure `State`: multi-tab management (`TabId`), per-tab navigation history, omnibox resolution (URL / local file / bare domain / DuckDuckGo HTML search), bookmarks, zoom, theme toggle, scripting capability toggle, and built-in `vixen://` pages rendered through Vixen's own pipeline.

### `app/` (`vixen`)
- `host.blood`: `LiveNet` layer bridging `vixen.cap.Net` to Blood's native `pkg/http` client with redirect following and UTF-8 lossy decoding.
- `render.blood`: Translates `vixen.layout.DisplayDoc` into Blood `pkg/ui` views (`ui.View<Msg>`) with interactive links, find highlights, code blocks, containers, and flex rows.
- `main.blood`: Full native GPU desktop window (`ui.app.run`) with tab strip, nav toolbar, omnibox (`Enter` to submit), bookmarks + zoom bar, find bar, Inspector sidebar, keyboard shortcuts (`Ctrl+T/F/R/I/Q`), plus CLI `--dump text|json`, `--js`, and `--help`.
- `ui_tests.blood`: Displayless headless `pkg/ui` (`ui.Window.headless(.Dark)` + `ui.OutlineText`) and offline `http.Client.Stub` integration tests.
