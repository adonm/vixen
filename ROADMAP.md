# Vixen Roadmap

## Phase 0 — Blood-Shaped Prototype on Rust + Rune (Completed & Archived)
- [x] Zero-`unsafe`, zero-external-dep core crates (`vixen-cap`, `vixen-dom`, `vixen-style`, `vixen-layout`, `vixen-js`, `vixen-browser`)
- [x] Archived cleanly on git tag `archive/rust-rune-prototype`

## Phase 1 — Full 100% Blood Port (`v0.2.0` — Completed)
- [x] All 6 engine packages + desktop GPU UI (`pkg/ui`, `pkg/ui/app`) + live HTTPS (`pkg/http`) rewritten in 100% Blood
- [x] Beat `< 10 MB` stripped binary target (3.06 MB initial port)

## Phase 2 — Spec-Driven Engine Core & Conformance Harness (`v0.3.0` — Completed)
- [x] Live 105-case conformance scoreboard (`pkg/conformance`, `--conformance`, `vixen://conformance`) jumping from **54/105 (51%) → 105/105 (100%)**
- [x] WHATWG URL upgrades (default port stripping, IPv6, userinfo, backslashes, relative resolution, `percent_decode`, `query_param`)
- [x] HTML5 parser upgrades (RCDATA vs RAWTEXT, duplicate attr first-wins, scope-aware implicit close, adoption agency, implicit `<html>`/`<head>`/`<body>`, 100+ entities + `U+FFFD`, `<link>`/`<img>` extractors)
- [x] CSS3 engine upgrades (Selectors L4 `:nth-child`/`:not`/`:is`/`:where`/`+`/`~`/`[attr^=$*=]`, `--var` inheritance & fallbacks, `calc()`/`min()`/`max()`/`clamp()`, `!important`, `@layer`/`@supports`, `hsl()`/`#rrggbbaa`, external stylesheet cascade)
- [x] Layout upgrades (BFC vertical margin collapsing, Flexbox wrapping, aligned HTML table columns, `ImageMeta`)
- [x] Nova-style JS **bytecode compiler + stack VM** (`pkg/js/bytecode.blood`) with handle-indexed closures (`EnvId`), arrays (`ArrId`), upgraded zero-`unsafe` mark-sweep GC, `for`/`try`/`catch`/`finally`/`throw`/arrow fns, Array/String/`Math`/`JSON` built-ins, and DOM `createElement`/`appendChild`/`querySelectorAll`
- [x] Live HTTP compression (`gzip`, `deflate`, `zstd` via `std.compress` + `br` via `pkg/brotli`), `pkg/cache` LRU layer, external `<link rel="stylesheet">` fetching, and `AssetNet` + `pkg/image` probing (~4.03 MB / 3.85 MiB single ELF)

## Phase 3 — Real-Web Layout, Painting & External Conformance Suites
- [ ] Ingest upstream `html5lib-tests`, WPT `url/` + `dom/` + `css-flexbox/`, and official `Test262` test corpora into `tools/conformance`
- [ ] GPU display-list painting (`pkg/paint`) onto `pkg/ui` / `pkg/gpu` + `pkg/shader` with inline GPU-uploaded decoded images (`pkg/image`) and inline `<svg>` (`pkg/svg`)
- [ ] Real Inline Formatting Context (glyph metrics, line breaking, bidi, `inline-block`), full CSS Grid L1, floats, and `position: absolute|fixed|sticky` + stacking contexts
- [ ] Non-blocking async page & subresource loading (`ui.inbox` + Blood `fork`/`Channel`), persistent `pkg/bsqlite` HTTP disk cache & cookie jar
- [ ] HTML forms (`<input>`, `<button>`, `<form>` GET/POST submission) and `#fragment` scroll navigation

## Phase 4 — WebIDL Codegen, Full ES2024 & Multi-Process Isolation
- [ ] Blood WebIDL binding generator (`tools/webidl-gen`) for DOM/Web APIs + WHATWG Event Loop (`Promise`/microtasks, DOM Events, `fetch`, `WebSocket`, `localStorage`/`IndexedDB` via `pkg/bsqlite`, `Canvas 2D`)
- [ ] Hidden classes (`ShapeId(u32)`) + inline caches in `pkg/js` for 5–10× zero-`unsafe` bytecode speedup; target 90–95%+ official Test262
- [ ] Multi-process site isolation (`vixen-ui`, `vixen-net`, per-origin `vixen-tab` with zero `.Net`/`.Fs` capabilities)
