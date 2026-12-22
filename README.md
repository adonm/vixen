# Vixen

A minimal, zero-`unsafe`, capability-gated web browser written **100% in [Blood](https://github.com/anomalyco/blood)** — from HTML5 parsing, CSS cascade, flat-arena layout, and a Nova-style handle-indexed JS VM all the way up to live HTTPS (`pkg/http`) and a native GPU desktop UI (`pkg/ui` + `pkg/ui/app`).

> **Status (`0.2.0`):** Full Blood port complete. Compiles to a **3.06 MB (2.91 MiB)** stripped native binary on Linux `x86_64`, linked solely against `libc` and `libm` — an ~8× size reduction from the earlier Rust + Rune prototype (preserved on git tag `archive/rust-rune-prototype`).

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

# Run Vixen's zero-unsafe, handle-indexed Blood JS VM directly
.tmp/vixen --js 'function f(n) { return n * 2; } f(21)'

# Full local verification gate
mise run verify
```

## Binary footprint

Measured on Linux `x86_64` with Blood `0.0.19`:

| Build | Stripped binary size | Dynamic libraries (`ldd`) |
|---|---|---|
| Earlier Rust + Rune prototype (`archive/rust-rune-prototype`) | ~25 MB | `libc`, `libm`, `libgcc_s` |
| **100% Blood port (`vixen.main`, current `main`)** | **3.06 MB (2.91 MiB)** | **`libc.so.6`, `libm.so.6` only** |

## Workspace layout

| Path | Namespace | Role | External deps |
|---|---|---|---|
| `pkg/cap` | `vixen.cap` | `Url`, `Error`, `HttpResponse`, `service Net`, `layer Net.Offline`, `PermissionPolicy` + audit log | None (`std` only) |
| `pkg/dom` | `vixen.dom` | Flat `Arena` (`NodeId(u32)`), HTML5-aware tokenizer & tree builder, entity decoder | None (`std` only) |
| `pkg/style` | `vixen.style` | Pure CSS parser, selector specificity cascade, `Tree`, dark/light `Palette` | None (`std` only) |
| `pkg/layout` | `vixen.layout` | Pure `DisplayDoc` (`BlockId(u32)`), block/flex geometry, find-in-page, `--dump text\|json` | None (`std` only) |
| `pkg/js` | `vixen.js` | Nova-style `Heap` (`StrId`/`ObjId`/`FnId`), `AstArena`, zero-`unsafe` mark-sweep GC, fuel-bounded `Vm` + DOM bridge | None (`std` only) |
| `pkg/browser` | `vixen.browser` | Pure `State` (tabs, history, bookmarks, zoom, theme, find, built-in `vixen://` pages), `fetch_url` (`needs { Net, Fs, Clock }`) | None (`std` only) |
| `app/` | `vixen` | `LiveNet` (`pkg/http`), `draw_document` + desktop chrome (`pkg/ui`, `pkg/ui/app`), CLI (`--dump`, `--js`), headless UI & HTTP stub tests | `ui`, `ui.app`, `http` |

## Documentation

- [`ARCHITECTURE.md`](ARCHITECTURE.md) — staged pipeline, Blood invariants, typed capability layers, and package breakdown.
- [`BLOOD_PORT.md`](BLOOD_PORT.md) — completed Rust → Blood migration ledger, verified mappings, and measurements.
- [`ROADMAP.md`](ROADMAP.md) — next milestones now that the full Blood port is live.

## License

MIT — see [`LICENSE`](LICENSE).
