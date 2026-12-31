---
title: Engine Pipeline & Typography
description: Flat-arena rendering, unified font_raster typography, blood-js execution, and direct tiled compositing.
icon: cpu
---

Every engine stage consumes borrowed slices or mutates one owned arena and produces an explicit value connected by `@derive(Copy)` `u32` handles.

![Flat-Arena Rendering and Script Pipeline](/vixen/diagrams/engine-pipeline.svg)

## Pipeline Stages

1. **Fetch & Cache (`web_cap` + `web_storage` + `vixen-net`):** WHATWG `Url` parsing (`100%` WPT), HTML charset sniffing, decompression, `PermissionPolicy` (`origin × SiteCapability`), concurrent `FetchBatch`, and persistent RFC 9111 `DiskHttpCache`.
2. **HTML5 Parse (`web_html`):** Single-parse per navigation over upstream Blood `pkg/html` (WHATWG tree builder + adoption agency, `100%` `html5lib`), writing into a flat `Arena { nodes: Vec<Node> }` addressed by `NodeId(u32)`.
3. **Script & Web APIs (`blood-js` + `web_runtime` + `webidl`):** External standalone `blood-js` (`web_js` NaN-boxed 3-address Register VM, 4-way `ChainIc`, lazy PreParser, incremental tri-color GC, `BJSS` v1 snapshots, `100%` Test262 across ES2025 core + Temporal + Intl402 + Annex B + Modules + SAB/Atomics + ShadowRealm; plus `wasm_js`) wired to in-repo `pkg/web_runtime` (DOM, Shadow DOM, Observers, Custom Elements v1, CSSOM, Web Animations, Fetch, Streams, Encoding, WebCrypto, realm-aware `postMessage`/iframe lifecycle) and the live `pkg/webidl/registry.blood` host bridge.
4. **Style Cascade (`css` + `web_runtime`):** Selectors L4, CSS Color 4/5 (via Blood `pkg/color`), easing/animations (via Blood `pkg/motion`), `@layer`/`@scope`/`@container`/`@supports`/`@function`/Nesting, `font-family`/`font-display`, Bloom-filtered `RuleIndex`, `CssCqMemo` & `@scope` caches, producing `Tree { styles: Vec<ComputedStyle> }` parallel to `Arena.nodes`.
5. **Layout & Unified Typography (`layout` + `font_raster`):** Pure `caps: []` `DisplayDoc` & incremental `FragmentTree` builder (BFC margin collapsing, Flexbox, 2D Grid, Tables, Floats, Positioned, containment, CSSOM geometry metrics). Text measurement flows through `layout.TextMeasurer` backed by `blood-font-raster` (`0.2.5`, pure `caps: []`, TrueType + OTF/CFF/CFF2 + COLR v0/v1 + CBDT/CBLC + UAX#9 BiDi + `FaceSet` + clock-sweep LRU `GlyphCache`) and `blood-woff` (`0.1.3`, WOFF1/2) — eliminating layout/raster metric drift.
6. **Paint & Direct Tiled Compositor (`paint` + `app/render.blood` + `wayland_shm`):** `paint` emits a flat `DisplayList` (solid fills, linear/radial/conic gradients, rounded clip masks, box-shadows, styled borders, outlines, transforms, SVG, Canvas2D). `app/render.blood` rasterizes `DisplayList` directly into a viewport-culled `64×64` `TileCache` surface on the native Wayland `wl_shm` / `pkg/ui` host instead of expanding ops into widget trees.

## Single-Monomorphization Discipline in `app/`

Blood specializes generic/service-polymorphic code per layer combination. To prevent duplicate monomorphizations of the DOM and JS runtime inside the `vixen` binary, production `app/` routes offline CLI paths (`--dump`, `--extract`, `--conformance`, `--isolated`) through a closed-channel `IpcHttpClient` + `BrowserJsFetch` + `LiveNet` rather than instantiating separate `*.Offline` / `*.None` layer stacks.