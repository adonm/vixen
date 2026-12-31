---
title: Rust → Blood Migration Record
description: Historical record of the v0.0.19 Rust+Rune to 100% Blood migration.
icon: history
---

:::note[Historical Record (Blood v0.0.19)]
This page preserves the original Rust+Rune → 100% Blood migration record from git tag `archive/rust-rune-prototype`. Package names and sizes reflect that initial port (`pkg/dom`, `pkg/style`, `pkg/js`). See [Architecture Overview](../architecture/index.md) for the current Blood `0.0.28` 5-package browser shell (`39.5k` LOC) backed by standalone `adonm/blood-web` (`298.6k` LOC).
:::

## Completed Package-by-Package Translation

| Earlier Rust crate (`archive/rust-rune-prototype`) | Initial Blood package | Blood mechanisms used |
|---|---|---|
| `crates/vixen-cap` | `pkg/cap` (`vixen.cap`) | `pub service Net`, `pub layer Net.Offline`, `fails { Error }`, `PermissionPolicy` + bounded audit log |
| `crates/vixen-dom` | `pkg/dom` (`vixen.dom`) | Flat `Arena { nodes: Vec<Node> }`, `@derive(Copy)` `NodeId(u32)`, zero RC, zero cycles |
| `crates/vixen-style` | `pkg/style` (`vixen.style`) | Pure CSS parser + specificity cascade returning parallel `Tree { styles: Vec<ComputedStyle> }` |
| `crates/vixen-layout` | `pkg/layout` (`vixen.layout`) | Pure `DisplayDoc` (`BlockId(u32)`), block/flex geometry, `--dump text` & `--dump json` |
| `crates/vixen-js` | `pkg/js` (`vixen.js`) | Flat `Heap` (`StrId`/`ObjId`/`FnId`), flat `AstArena` (`ExprId`/`StmtId`), `@derive(Copy)` `Value`, zero-`unsafe` mark-sweep GC |
| `crates/vixen-browser` | `pkg/browser` (`vixen.browser`) | Pure `State` + `fetch_url(...) needs { vixen.cap.Net, std.sys.Fs, std.sys.Clock } fails { vixen.cap.Error }`; offline tests via `provide { Net.Offline, std.sys.MemFs, std.sys.Clock.Fixed }` |
| `apps/vixen` (Rune + `ureq`) | `app/` (`vixen`) | Native Blood `pkg/ui` GPU desktop shell, `LiveNet` over Blood `pkg/http`, headless `ui.Window.headless` & `http.Client.Stub` tests |

## Measured Outcomes (Rust+Rune vs. Initial 100% Blood Port)

Measured on Linux `x86_64` (Fedora Bluefin, Blood `v0.0.19`, Clang/LLD `23.1.8`):

| Metric | Rust + Rune prototype | Initial 100% Blood port |
|---|---|---|
| Stripped binary size | ~25 MB | **3.06 MB (2.91 MiB)** |
| Dynamic libraries (`ldd`) | `libc`, `libm`, `libgcc_s` | **`libc.so.6`, `libm.so.6` only** |
| Engine external dependencies | 0 (`crates/*`) | **0 (`pkg/*`)** |
| Engine `unsafe` / FFI | 0 (`forbid(unsafe_code)`) | **0 (`pkg/*`; FFI isolated to `app/` UI host)** |
| Lint status | `clippy -D warnings` clean | **`blood lint pkg app`: 0 findings** |

## Lessons That Shaped Vixen

1. **Flat arenas paid off immediately:** Porting `DomArena`, `StyleTree`, `DisplayDoc`, and `JsHeap` was nearly mechanical because there were zero `Rc`/`RefCell`/pointer graphs to untangle.
2. **AST arenas beat recursive enums for ownership clarity:** Storing JS expressions/statements in flat arenas addressed by `Copy` IDs kept tree walking simple and avoided boxing overhead.
3. **Blood's `blood lint` kept value sizes lean:** Enforcing the 64-byte `@derive(Copy)` cap (moving `ComputedStyle` to borrow-by-default) and zero namespace stutter produced cleaner code than the prototype.
4. **Capability grants make trust boundaries visible:** Every OS capability used by `pkg/http` and every FFI entry point (`pkg/ui`, `wayland_shm`) is explicitly audited in `workspace.blood` and per-package manifests.