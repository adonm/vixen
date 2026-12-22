# Vixen Roadmap

## Phase 0 — Blood-Shaped Prototype on Rust + Rune (Completed & Archived)
- [x] Zero-`unsafe`, zero-external-dep core crates (`vixen-cap`, `vixen-dom`, `vixen-style`, `vixen-layout`, `vixen-js`, `vixen-browser`)
- [x] Archived cleanly on git tag `archive/rust-rune-prototype`

## Phase 1 — Full 100% Blood Port (Completed — `v0.2.0`)
- [x] Port `vixen.cap` to native Blood `service Net` / `layer Net.Offline` / `needs` / `fails` and `PermissionPolicy`
- [x] Port `vixen.dom`, `vixen.style`, and `vixen.layout` to pure flat-arena Blood with `--dump text` / `--dump json` parity
- [x] Port `vixen.js` Nova-style handle heap + zero-`unsafe` mark-sweep GC + fuel-bounded VM + DOM bridge to Blood
- [x] Port `vixen.browser` state machine + `vixen://` pages to Blood with offline `MemFs` / `Clock.Fixed` tests
- [x] Rewrite desktop app & host in 100% Blood (`pkg/ui`, `pkg/ui/app`, `pkg/http` `LiveNet`), headless `ui.Window.headless` tests, and CLI (`--dump`, `--js`, `--help`)
- [x] Beat `< 10 MB` stripped binary target: **3.06 MB (2.91 MiB)** linked only to `libc` + `libm`

## Phase 2 — Reading Web Daily Driver (Wikipedia & Docs)
- [ ] External `<link rel="stylesheet">` fetching + HTTP disk cache + gzip/brotli (`pkg/brotli` / deflate)
- [ ] Inline image decoding & display (`<img>` via Blood `pkg/image`, lazy off-thread decode)
- [ ] Iterative SoA Flexbox + CSS Grid solver in `pkg/layout` + rich inline text spans
- [ ] `#fragment` anchor scrolling + keyboard-first navigation (`Ctrl+L` omnibox focus, `j`/`k` scroll, `Ctrl+W` close tab)
- [ ] HTML forms (`<input>`, `<button>`, `<form>` GET/POST submission)
- [ ] Reading-web corpus regression suite (Wikipedia, MDN, blood-lang.org)

## Phase 3 — Bytecode JS VM & Interactive Web
- [ ] Upgrade `pkg/js` from flat-AST walking to a compact register/stack bytecode VM in Blood; hook up incremental Test262 tracking via Blood's definition-addressed store
- [ ] Expand DOM/Web APIs (`addEventListener`, `fetch` via `needs { vixen.cap.Net }`, `URL`, `Storage`, `MutationObserver`, microtask queue) using Ladybird & WPT as behavioral specs
- [ ] Non-blocking async page fetches via Blood structured concurrency (`fork` / channels / `ui.app.Runner` wakes)
- [ ] Multi-window (`ui.app.Runner`), session restore, and capability profiles (reader mode, strict no-script, offline archive)
