# Rust (Rune) → 100% Blood Migration Record

> **Historical record (`Blood v0.0.19`):** This document preserves the original Rust+Rune → 100% Blood migration record from git tag `archive/rust-rune-prototype`. Package names and sizes reflect that initial port (`pkg/dom`, `pkg/style`, `pkg/js`); see [`ARCHITECTURE.md`](ARCHITECTURE.md) for the current Blood `0.0.28` 5-package browser shell (`39.5k` LOC) backed by standalone [`adonm/blood-web`](https://github.com/adonm/blood-web) (`298.6k` LOC) and [`adonm/blood-js`](https://github.com/adonm/blood-js).

This document records the completed translation of Vixen from the initial Rust + Rune prototype (preserved at git tag `archive/rust-rune-prototype`) to a **100% native [Blood](https://github.com/anomalyco/blood) (`v0.0.19`) workspace** with zero Rust remaining on `main`.

---

## 1. Completed Package-by-Package Translation

| Earlier Rust crate (`archive/rust-rune-prototype`) | Blood package (`main`) | Blood mechanisms used |
|---|---|---|
| `crates/vixen-cap` | `pkg/cap` (`vixen.cap`) | `pub service Net`, `pub layer Net.Offline`, `fails { Error }`, `PermissionPolicy` + bounded audit log |
| `crates/vixen-dom` | `pkg/dom` (`vixen.dom`) | Flat `Arena { nodes: Vec<Node> }`, `@derive(Copy)` `NodeId(u32)`, zero RC, zero cycles |
| `crates/vixen-style` | `pkg/style` (`vixen.style`) | Pure CSS parser + specificity cascade returning parallel `Tree { styles: Vec<ComputedStyle> }` |
| `crates/vixen-layout` | `pkg/layout` (`vixen.layout`) | Pure `DisplayDoc` (`BlockId(u32)`), block/flex geometry, `--dump text` & `--dump json` |
| `crates/vixen-js` | `pkg/js` (`vixen.js`) | Flat `Heap` (`StrId`/`ObjId`/`FnId`), flat `AstArena` (`ExprId`/`StmtId`), `@derive(Copy)` `Value`, zero-`unsafe` mark-sweep GC |
| `crates/vixen-browser` | `pkg/browser` (`vixen.browser`) | Pure `State` + `fetch_url(...) needs { vixen.cap.Net, std.sys.Fs, std.sys.Clock } fails { vixen.cap.Error }`; offline tests via `provide { Net.Offline, std.sys.MemFs, std.sys.Clock.Fixed }` |
| `apps/vixen` (Rune + `ureq`) | `app/` (`vixen`) | Native Blood `pkg/ui` + `pkg/ui/app` (`ui.app.run`) GPU desktop shell, `LiveNet` over Blood `pkg/http` (`http.ClientFetch` + `http.DnsLookup`), headless `ui.Window.headless` & `http.Client.Stub` tests |

---

## 2. Measured Outcomes (Rust+Rune vs. 100% Blood)

Measured on Linux `x86_64` (Fedora Bluefin, Blood `v0.0.19`, Clang/LLD `23.1.8`):

| Metric | Rust + Rune prototype | 100% Blood port |
|---|---|---|
| Stripped binary size | ~25 MB | **3.06 MB (2.91 MiB / 3,055,904 B)** |
| Dynamic libraries (`ldd`) | `libc`, `libm`, `libgcc_s` | **`libc.so.6`, `libm.so.6` only** |
| Engine external dependencies | 0 (`crates/*`) | **0 (`pkg/*`)** |
| Engine `unsafe` / FFI | 0 (`forbid(unsafe_code)`) | **0 (`pkg/*`; FFI isolated to `app/` UI host)** |
| Lint status | `clippy -D warnings` clean | **`blood lint pkg app`: 0 findings** |
| Test suite | Offline + headless Rune tests | **12/12 native Blood tests** (engine + offline `http.Client.Stub` + headless `ui.Window.headless`) |

---

## 3. Verified Effect Signatures in Practice

What was sketched conceptually in the prototype became exact compiled Blood code in `pkg/browser/browser.blood`:

```blood
pub fn fetch_url(
    url: vixen.cap.Url,
    mut policy: vixen.cap.PermissionPolicy,
) -> vixen.cap.HttpResponse needs { vixen.cap.Net, std.sys.Fs, std.sys.Clock } fails { vixen.cap.Error }
```

- **Production host (`app/main.blood`):**
  ```blood
  provide {
      std.sys.Host,
      http.DnsLookup,
      http.ClientFetch(http.ClientFetchConfig { allow_http: true, allow_private_ips: false }),
      LiveNet,
  } { ... }
  ```
- **Offline tests (`pkg/browser/browser_tests.blood` / `app/ui_tests.blood`):**
  ```blood
  provide { vixen.cap.Net.Offline, std.sys.MemFs, std.sys.Clock.Fixed } { ... }
  ```

Pure engine stages (`vixen.dom.parse_html`, `vixen.style.resolve_styles`, `vixen.layout.build_display_doc`, `vixen.js.Vm.eval`) declare **empty `needs`**, giving a compile-time proof that parsers, layout, and the JS VM cannot perform ambient network or filesystem I/O.

---

## 4. Lessons from the Blood Port

1. **Flat arenas paid off immediately:** Porting `DomArena`, `StyleTree`, `DisplayDoc`, and `JsHeap` was nearly mechanical because there were zero `Rc`/`RefCell`/pointer graphs to untangle.
2. **AST arenas beat recursive enums for ownership clarity:** Storing JS expressions/statements in `AstArena { exprs: Vec<Expr>, stmts: Vec<Stmt> }` addressed by `ExprId`/`StmtId` (`Copy`) kept tree walking simple and avoided boxing overhead.
3. **Blood's `blood lint` kept value sizes lean:** Enforcing the 64-byte `@derive(Copy)` cap (moving `ComputedStyle` to borrow-by-default instead of implicit `Copy`), `for ... else`, and zero namespace stutter (`vixen.cap.Error` instead of `CapError`) produced cleaner code than the prototype.
4. **Capability grants make trust boundaries visible:** Every OS capability used by `pkg/http` (`Clock`, `Fs`, `Net`, `Process`, `Random`, `Scheduler`) and every FFI entry point (`pkg/ui`) is explicitly audited in `workspace.blood` and `app/package.blood`.