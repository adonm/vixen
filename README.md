# Vixen

A minimal, zero-`unsafe`, capability-gated web browser written **100% in [Blood](https://github.com/anomalyco/blood)** — from HTML5 parsing, CSS cascade, flat-arena layout, and a Nova-style handle-indexed JS VM all the way up to live HTTPS (`pkg/http`) and a native GPU desktop UI (`pkg/ui` + `pkg/ui/app`).

> **Status (`0.3.0`):** 100% Blood engine + conformance harness (**105/105 = 100%** across WHATWG URL, HTML5, CSS3, and JS/DOM; **111/111** workspace tests; **0** lint findings). Compiles to a **4.03 MB (3.85 MiB)** native binary on Linux `x86_64`, linked solely against `libc` and `libm` (~6× smaller than the archived Rust + Rune prototype at `archive/rust-rune-prototype`).

> **Pre-alpha note:** Blood itself is pre-1.0 (`v0.0.19`), and Blood's `pkg/tls` / `pkg/http` stack is unaudited. Treat Vixen as an experimental reading-web browser, not a hardened daily driver for sensitive accounts.

## Architecture

Every component in `pkg/*` is pure, zero-`unsafe`, flat-arena Blood with zero third-party dependencies. Side effects flow explicitly through Blood `service` / `layer` / `needs` / `fails`:

```text
  vixen.cap.Net / std.sys.Fs / std.sys.Clock (typed Blood `needs` / `fails`)
       │
       ▼
  pkg/dom      Flat `Arena` (`Vec<Node>`, `NodeId(u32)` — zero RC, zero cycles)
       │
       ▼
  pkg/js       Nova-style handle JS VM (`ObjId(u32)`, zero-`unsafe` mark-sweep GC)
       │
       ▼
  pkg/style    Pure CSS parser + specificity cascade (`Tree` parallel to DOM)
       │
       ▼
  pkg/layout   Pure `DisplayDoc` (`BlockId(u32)`) + `--dump text` / `--dump json`
       │
       ▼
  pkg/browser  Pure multi-tab state machine + `vixen://` pages + capability audit log
       │
       ▼
  app/         Native `pkg/ui` GPU chrome + `pkg/http` `LiveNet` layer + CLI
```

## Prerequisites & Toolchain

- **[Blood](https://github.com/anomalyco/blood)** `0.0.19+` (`blood` on `PATH`)
- **Clang 16+** and **LLD** (`clang`, `ld.lld` on `PATH`)
- **[mise](https://mise.jdx.dev)** + **[hk](https://hk.jdx.dev)** (managed via [`mise.toml`](mise.toml) and [`hk.pkl`](hk.pkl))

```sh
mise trust
mise install
mise run hooks   # installs hk pre-commit hook (blood check -> lint -> test)
```

## Quickstart

```sh
# Fetch locked Blood packages (pkg/ui, pkg/ui/app, pkg/http, pkg/tls)
blood pkg fetch

# Type-check, lint (0 findings), and run unit + offline HTTP + headless UI tests
blood check --all-errors
blood lint pkg app
blood test

# Build the self-contained native binary (.tmp/vixen, ~3.0 MB)
mise run build

# Launch the native GPU browser window (starts on vixen://welcome)
.tmp/vixen
.tmp/vixen corpus/article.html
.tmp/vixen https://example.com

# Headless deterministic layout dumps (no display server required)
.tmp/vixen --dump text corpus/article.html
.tmp/vixen --dump json corpus/article.html
.tmp/vixen --dump text vixen://script-demo

# Run the live WHATWG URL / HTML5 / CSS3 / Test262 conformance scoreboard
.tmp/vixen --conformance
.tmp/vixen --conformance json

# Run Vixen's zero-unsafe, handle-indexed Blood bytecode JS VM directly
.tmp/vixen --js 'const a = [1,2,3,4]; a.map(x => x * x).reduce((s, v) => s + v, 0)'

# Full local verification gate
mise run verify
```

## Binary footprint

Measured on Linux `x86_64` with Blood `0.0.19`:

| Build | Stripped binary size | Dynamic libraries (`ldd`) |
|---|---|---|
| Earlier Rust + Rune prototype (`archive/rust-rune-prototype`) | ~25 MB | `libc`, `libm`, `libgcc_s` |
| Blood `v0.2.0` initial full port | 3.06 MB (2.91 MiB) | `libc.so.6`, `libm.so.6` only |
| **Blood `v0.3.0` (bytecode JS + HTML5 + CSS3 + brotli + image + cache + conformance)** | **4.03 MB (3.85 MiB)** | **`libc.so.6`, `libm.so.6` only** |

## Workspace layout

| Path | Namespace | Role | External deps |
|---|---|---|---|
| `pkg/cap` | `vixen.cap` | WHATWG `Url`, `Error`, `service Net` & `AssetNet`, `std.compress` gzip/deflate/zstd decompression, `PermissionPolicy` + audit log | None (`std` only) |
| `pkg/dom` | `vixen.dom` | Flat `Arena` (`NodeId(u32)`), HTML5 RCDATA/RAWTEXT tokenizer, implicit closing, adoption agency, 100+ entities + `U+FFFD`, DOM mutations & `query_selector_all` | None (`std` only) |
| `pkg/style` | `vixen.style` | CSS3 Selectors L4 (`:nth-child`, `:not`, `:is`, `:where`, `+`/`~`), `--var` inheritance, `calc()`/`clamp()`, `!important`, external sheets, `hsl()`/`#rrggbbaa`, flex/grid | None (`std` only) |
| `pkg/layout` | `vixen.layout` | Pure `DisplayDoc` (`BlockId(u32)`), BFC vertical margin collapsing, Flexbox wrapping, aligned HTML tables, `ImageMeta`, find-in-page, `--dump text\|json` | None (`std` only) |
| `pkg/js` | `vixen.js` | Bytecode compiler + stack VM, handle `Heap` (`ObjId`/`ArrId`/`EnvId`/`FnId`), lexical closures, zero-`unsafe` mark-sweep GC, ES arrays/strings/`Math`/`JSON`, DOM bridge | None (`std` only) |
| `pkg/conformance` | `vixen.conformance` | 105-case spec scoreboard across WHATWG URL, HTML5, CSS3, and Test262/DOM (`--conformance`, `vixen://conformance`) | None (`std` only) |
| `pkg/browser` | `vixen.browser` | Pure `State` (tabs, history, external CSS loader, bookmarks, zoom, theme, find, `vixen://` pages), `fetch_url` (`needs { Net, Fs, Clock }`) | None (`std` only) |
| `app/` | `vixen` | `LiveNet` (`pkg/http` + `pkg/brotli` + `pkg/cache` LRU), `LiveAssetNet` + `pkg/image` probing, `pkg/ui` GPU chrome, CLI (`--dump`, `--conformance`, `--js`), headless UI & stub HTTP tests | `ui`, `ui.app`, `http`, `brotli`, `image`, `cache` |

## Documentation

- [`ARCHITECTURE.md`](ARCHITECTURE.md) — staged pipeline, Blood invariants, typed capability layers, and package breakdown.
- [`BLOOD_PORT.md`](BLOOD_PORT.md) — completed Rust → Blood migration ledger, verified mappings, and measurements.
- [`ROADMAP.md`](ROADMAP.md) — next milestones now that the full Blood port is live.

## License

MIT — see [`LICENSE`](LICENSE).
