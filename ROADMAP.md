# Vixen Roadmap

## Phase 0 — Blood-Shaped Prototype on Rune (Current)
- [x] Zero-`unsafe`, zero-external-dep core crates (`vixen-cap`, `vixen-dom`, `vixen-style`, `vixen-layout`, `vixen-js`, `vixen-browser`)
- [x] Flat `u32`-handle arenas for DOM, parallel `StyleTree`, `DisplayDoc`, and Nova-style JS heap with safe index GC
- [x] Native Rune GPU desktop browser (`apps/vixen`) with tabs, history, omnibox, bookmarks, flowing rich text + clickable inline links (with middle-click new tab), find-in-page, zoom, dark/light themes, JS capability toggle, and live Inspector
- [x] Headless CLI (`--dump text|json`, `--js`, `--snap`) and deterministic `MemoryCaps` + `rune::Runtime` test suites

## Phase 1 — Reading Web Daily Driver (Wikipedia & Docs)
- [ ] Keyboard-first navigation (`Ctrl/Cmd+L` omnibox, `Ctrl/Cmd+T/W` tabs, `/` find, `j`/`k` scroll, `#fragment` scrolling)
- [ ] External `<link rel="stylesheet">` fetching + HTTP disk cache + gzip/brotli
- [ ] Inline image decoding & display (`<img>` via `rune-image`, lazy off-thread decode)
- [ ] Iterative SoA Flexbox + CSS Grid solver in `vixen-layout` (matching `rune-layout` / Taffy)
- [ ] HTML forms (`<input>`, `<button>`, `<form>` GET/POST submission)
- [ ] Reading-web corpus regression suite (Wikipedia, MDN, Rust docs, blood-lang.org)

## Phase 2 — Core Engine Port to Blood
- [ ] Port `vixen-cap` to native Blood `needs`/`fails` effects and permission handlers
- [ ] Port `vixen-dom`, `vixen-style`, and `vixen-layout` to Blood with golden `--dump json` parity
- [ ] Port `vixen-js` to a register/stack bytecode VM in Blood; hook up incremental Test262 tracking via Blood's definition-addressed store
- [ ] Benchmark cold start, RAM per tab, and stripped binary size (`< 10 MB` target)

## Phase 3 — Interactive Web & Full Blood Shell
- [ ] Expand DOM/Web APIs (`addEventListener`, `fetch`, `URL`, `Storage`, `MutationObserver`, microtask queue) using Ladybird & WPT as spec references
- [ ] Full Blood GPU/window presentation layer (replacing the transitional Rune host shell)
- [ ] Multi-window, session restore, and capability profiles (reader mode, strict no-script, offline archive)
