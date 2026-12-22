# Vixen

A minimal, zero-`unsafe`, GPU-rendered reading browser built on [Rune](https://github.com/anomalyco/rune), engineered from day one to **port cleanly and completely into [Blood](https://github.com/anomalyco/blood)**.

> **Status:** Working prototype (`0.1.0`). Renders built-in `vixen://` pages, local HTML corpus fixtures, and live HTTPS reading-web pages (Wikipedia, docs) with a flat-arena DOM, pure CSS cascade, Nova-style handle-based JS VM, flowing rich text + clickable inline links, and a native Rune GPU UI.

## Why this architecture?

Porting a monolithic C++ engine (Chromium, WebKit, Gecko) or GC-coupled Rust engine (Servo + SpiderMonkey) into a zero-`unsafe`, value-semantics, content-addressed language like Blood is a dead end.

Vixen takes a **Blitz + Taffy + Nova + Rune** approach instead:

```text
  Net / Fs (explicit capabilities -> Blood `needs` / `fails`)
       │
       ▼
  vixen-dom    Flat `DomArena` (`Vec<Node>`, `NodeId(u32)` — zero Rc, zero cycles)
       │
       ▼
  vixen-js     Nova-style handle JS VM (`ObjId(u32)`, zero-`unsafe` mark-sweep GC)
       │
       ▼
  vixen-style  Pure CSS parser + specificity cascade (`Vec<ComputedStyle>`)
       │
       ▼
  vixen-layout Pure value-in / value-out `DisplayDoc` (`BlockId(u32)`) + text/JSON dump
       │
       ▼
  apps/vixen   Thin native Rune GPU chrome + viewport (headless `--snap` via `--features snap`)
```

Every crate in the workspace enforces `#![forbid(unsafe_code)]`, avoids `Rc`/`RefCell`/pointer cycles, and passes side effects through explicit capability traits.

## Toolchain (`mise` + `hk` + `mr-boxington`)

Tool versions, shared Cargo compilation caching, and git hooks are managed declaratively in [`mise.toml`](mise.toml) and [`hk.pkl`](hk.pkl):

- **[mise](https://mise.jdx.dev)** (`>= 2026.9.2`): pins Rust `1.100.1` (`rustfmt`, `clippy`) with native `mr_boxington = true` wrapping.
- **[mr-boxington](https://mr-boxington.jdx.dev)** (`mbx`): shares Cargo compilation outputs across worktrees and CI automatically when running `cargo` through `mise`.
- **[hk](https://hk.jdx.dev)**: runs `rustfmt` and `clippy -D warnings` on `pre-commit`, `hk check`, and `hk fix`.

### First-time setup

```sh
mise trust
mise install
mise run hooks   # installs hk pre-commit hook
```

## Quickstart

```sh
# Open the native Rune desktop browser (starts on vixen://welcome)
mise exec -- cargo run -p vixen

# Open a local HTML fixture or live HTTPS page
mise exec -- cargo run -p vixen -- corpus/article.html
mise exec -- cargo run -p vixen -- https://en.wikipedia.org/wiki/Rust_(programming_language)

# Headless deterministic layout dumps (no display server required)
mise run dump
mise exec -- cargo run -p vixen -- --dump text corpus/article.html

# Run the zero-unsafe, handle-indexed JS VM directly
mise exec -- cargo run -p vixen -- --js 'function f(n) { return n * 2; } f(21)'

# Headless GPU/CPU PNG snapshots via Rune (no display server required)
mise run snap

# Full local verification gate (hk lint + workspace tests + dump + JS VM)
mise run check

# Size-optimized release binary
mise run release
```

On Linux for native windows, Rune loads `libxkbcommon.so.0` and `libwayland-client.so.0` at runtime via `dlopen` (no `-dev` packages required; headless `--snap` and `--dump` need no display server).

## Binary footprint

The workspace `[profile.release]` uses `opt-level = "z"`, `lto = "thin"`, `codegen-units = 1`, `panic = "abort"`, and `strip = true`, and keeps Rune's `--snap` agent tooling behind an opt-in `snap` feature (`apps/vixen/Cargo.toml`) to drop ~3.5 MiB from release binaries:

- **Prototype release binary (`target/release/vixen`, Linux `x86_64`):** ~25 MB single stripped ELF executable, dynamically linked only against `libc`, `libm`, and `libgcc_s` (no Chromium, Qt, Skia, or OpenSSL shared libs).
- **Blood port target:** `< 10 MB` self-contained binary once the engine and GPU command emitter move natively to Blood (see [`BLOOD_PORT.md`](BLOOD_PORT.md)).

## Workspace layout

| Path | Role | External deps | Blood port target |
|---|---|---|---|
| `crates/vixen-cap` | Explicit capability traits (`NetCap`, `FsCap`, `ClockCap`, `StorageCap`), `Url`, `PermissionPolicy` | None | `needs` / `fails` effects + effect handlers |
| `crates/vixen-dom` | Flat arena DOM (`NodeId(u32)`) + HTML5-aware tokenizer & tree builder | None | Pure Blood + `needs Arena` |
| `crates/vixen-style` | Pure CSS parser, selector matcher, specificity cascade (`StyleTree`) | None | Pure definition-addressed functions |
| `crates/vixen-layout` | Pure staged layout -> `DisplayDoc` (`BlockId(u32)`) + `--dump text\|json` | None | Pure Blood + `needs Arena` |
| `crates/vixen-js` | Nova-inspired handle-indexed JS VM (`ObjId(u32)`) + safe index GC + DOM bridge | None | Value-typed handle heap + bytecode VM |
| `crates/vixen-browser` | Pure browser state machine (tabs, history, bookmarks, find, zoom, `vixen://` pages) | None | Pure state machine + `needs` effects |
| `apps/vixen` | Thin Rune GPU browser UI, `ureq` HTTPS adapter, headless CLI | `rune`, `ureq` | Blood GPU/Window capability shell |

All six crates under `crates/` have **zero third-party dependencies**—everything below `apps/vixen` is self-contained, `#![forbid(unsafe_code)]` Rust ready for mechanical porting into Blood.

## Documentation

- [`ARCHITECTURE.md`](ARCHITECTURE.md) — staged pipeline, invariants, data structures, and capability boundaries.
- [`BLOOD_PORT.md`](BLOOD_PORT.md) — crate-by-crate Rust → Blood translation guide, Blood sketches, and exit gates.
- [`ROADMAP.md`](ROADMAP.md) — phased milestones from prototype to full Blood browser.

## License

MIT — see [`LICENSE`](LICENSE).
