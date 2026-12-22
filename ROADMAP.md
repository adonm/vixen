# Vixen Roadmap

## Completed Milestones (`v0.1.0` – `v0.5.0`)
- [x] **Phase 0 (`archive/rust-rune-prototype`)**: Blood-shaped zero-`unsafe` Rust+Rune prototype (~25 MB)
- [x] **Phase 1 (`v0.2.0`)**: 100% Blood rewrite across all engine packages + `pkg/ui` + `pkg/http` (3.06 MB ELF)
- [x] **Phase 2 (`v0.3.0`)**: Bytecode JS VM, HTML5 parser, CSS3 Selectors L4/`--var`/`calc()`, BFC/Flex/Table layout, `pkg/brotli` + `pkg/cache` + `pkg/image`, 105-case conformance suite
- [x] **Phase 3 (`v0.4.0`)**: `pkg/paint` (`DisplayList` + `pkg/svg`), `pkg/storage` (RFC 6265 `CookieJar`, `bsqlite` `BrowserDb`, interactive `<form>`), `pkg/webidl` (parser + Blood codegen + 12 WHATWG interfaces), ES2024 JS (`class`/`Promise`/`async`/`await`/`RegExp`/`Map`/`Set`/`for...of`/Events/`innerHTML`), 244/244 internal conformance
- [x] **Phase 4 (`v0.5.0`)**:
  - **WHATWG URL 20-state machine (`pkg/cap`)**: **987/987 (100.0%)** on official upstream WPT `urltestdata.json` (up from 286/987 = 29.0%)
  - **WHATWG HTML5 21-mode tree builder (`pkg/dom`)**: **0/112** true DOM mismatches on official `html5lib` `tests1.dat` (92.0% element/text, 100% of harness ceiling across `tests1.dat`, `adoption01.dat`, `tables01.dat` — real foster parenting, implicit `<tbody>`/`<tr>`, Noah's Ark + 8-iteration Adoption Agency)
  - **Real-site CSS3 & Layout (`pkg/style`, `pkg/layout`)**: `:checked`/`:disabled`/`:nth-of-type`/Tailwind escapes/`@supports`/`[hidden]` UA rule (fixes Wikipedia checkbox-hidden dropdowns), HN nested-table row rendering + `colspan`/spacer collapse, accurate `box-sizing: border-box`
  - **JS VM Overhaul (`pkg/js`)**: zero-`unsafe` `ShapeId` hidden classes + monomorphic bytecode inline caches + O(1) GC free lists, 2M fuel ceiling, UTF-16 surrogate-pair decoding, `window`/`globalThis`/`navigator`/`location`/`Date`/`Symbol`/`Uint8Array`/`for...in`, `insertAdjacentHTML`/`prepend`/`matches`/`closest`/`el.style` (executes live `example.com/s.js`)
  - **Direct `ui.Window` GPU Loop & Async Navigation (`pkg/browser`, `app/`)**: `Window.upload_image` live GPU textures (`image.decode` + `rasterize_svg`), non-blocking `fork`/`Channel`/`ui.inbox` async navigation with stale-ticket cancellation, external `<script src>` (up to 16), 40 CSS sheets, single `User-Agent`, optional `BrowserDb` SQLite persistence (`VIXEN_DB`)

## Next — Toward Daily-Driver Ladybird Parity (`v0.6.0+`)
- [ ] **Real GPU Display-List Compositor (`app/render.blood` + `pkg/paint`)**: Render `pkg/paint.DisplayList` directly with real host font/glyph metrics (`Window.font_metrics` / `View.measure_text`), true multi-line inline spans, `position: absolute|fixed|sticky`, floats, and stacking contexts (`z-index`)
- [ ] **Official Upstream Test262 & Full WPT Runner**: Run official `tc39/test262` and WPT `dom/` + `css/` suites directly via Blood CLI harness; track daily pass-rate ledger in CI
- [ ] **Wire `pkg/webidl` Codegen into `pkg/js`**: Generate live DOM/Fetch/Event/Storage dispatch tables directly from `pkg/webidl` + add `fetch()`, `WebSocket`, `MutationObserver`, `ResizeObserver`, `Canvas 2D`
- [ ] **Networking & Security Hardening**: Upstream or track Blood `pkg/tls` TLS 1.2 + security audit and `pkg/http` IPv6 + pooled HTTP/2; add CORS & CSP enforcement
- [ ] **Multi-Process Site Isolation**: Split into `vixen-ui`, `vixen-net` (`.Net`/cookies/cache), and per-origin sandboxed `vixen-tab` (`caps: []`) over typed Blood IPC
