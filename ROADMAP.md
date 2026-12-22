# Vixen Roadmap

## Completed Milestones (`v0.1.0` – `v0.4.0`)
- [x] **Phase 0 (`archive/rust-rune-prototype`)**: Blood-shaped zero-`unsafe` Rust+Rune prototype
- [x] **Phase 1 (`v0.2.0`)**: 100% Blood rewrite across all engine packages + `pkg/ui` + `pkg/http` (3.06 MB ELF)
- [x] **Phase 2 (`v0.3.0`)**: Bytecode JS VM, HTML5 parser, CSS3 Selectors L4/`--var`/`calc()`, BFC/Flex/Table layout, `pkg/brotli` + `pkg/cache` + `pkg/image`, 105-case conformance suite
- [x] **Phase 3 (`v0.4.0`)**:
  - `pkg/paint`: flat GPU `DisplayList` + JSON reftest dump + `pkg/svg` RGBA8 rasterizer (`--paint`)
  - `pkg/storage`: RFC 6265 `CookieJar` (live multi-hop `Set-Cookie`/`Cookie`), `bsqlite` `BrowserDb`, interactive HTML `<form>` extraction & submission
  - `pkg/webidl`: WebIDL parser + Blood binding generator + 12 core WHATWG interfaces (`--webidl`, `vixen://webidl`)
  - `pkg/style` + `pkg/layout`: real `@media` queries, `::before`/`::after` `content`, `position`/`float`/`overflow`/`text-transform`, 2D CSS Grid, `justify-content`/`align-items`, UTF-8 `LineBox` + `LinkHitBox` + `hit_test_link`
  - `pkg/js`: ES2024 (`class`/`extends`/`super`/`new`/`instanceof`, `Promise` + microtask loop + `async`/`await`, `pkg/regex`-backed `RegExp`, `Map`/`Set`, `for...of`, `switch`, spread, destructuring, `?.`/`??`), global `Event`/`CustomEvent` + DOM bubbling, `classList`, `innerHTML`, persistent per-origin `localStorage`, `URL`/`URLSearchParams`
  - `pkg/conformance`: expanded 244-case 6-suite scoreboard hitting **244/244 (100%)** (`208/208` workspace tests, 5.98 MB ELF)

## Next — Closing Real-World & Upstream Ladybird Gaps (Pending Architectural Decisions)
- [ ] **Upstream WPT & `html5lib-tests` Parity**: Raise official WPT `urltestdata.json` from `286/987 (29%)` → `95%+` (IDNA/Punycode, IPv6 compression, C0/tab stripping, strict host validation, non-special schemes) and `html5lib-tests` (`tests1.dat` `41%` / `tables01.dat` `5%`) → `95%+` (full 23-mode insertion-mode state machine, implicit `<tbody>`/`<tr>`, foster parenting, full Adoption Agency + Noah's Ark, `Comment`/`Doctype` nodes)
- [ ] **Real Networking / TLS Boundary**: Resolve TLS 1.2 gap (Blood `pkg/tls` is TLS 1.3-only & unaudited), IPv6 dialer, pooled HTTP/2, external `<script src>` loading, CORS, and remove CSS 8-sheet cap
- [ ] **Direct GPU Compositor & Typography**: Replace widget-mapped `ui.app.run` rendering with direct `ui.Window` + `pkg/paint` GPU display list + `Window.upload_image` for live `<img>`/`<svg>`/`<canvas>`, real font/glyph metrics & bidi shaping
- [ ] **JS Performance & WebIDL Codegen**: Lift 100k instruction cap → interruptible watchdog, add hidden classes (`ShapeId`) + inline caches, wire `pkg/webidl`-generated bindings into `pkg/js`
- [ ] **Async Concurrency & Multi-Process Isolation**: Off-main-thread fetches via `fork`/`Channel` + `ui.inbox`, then process-separated `vixen-ui`, `vixen-net`, and per-origin sandboxed `vixen-tab` (`caps: []`)
