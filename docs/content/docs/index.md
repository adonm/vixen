---
title: Vixen
description: A 100% Blood, capability-gated, multi-process web browser powered by standalone blood-web and blood-js.
icon: book
---

Vixen is a **100% native [Blood](https://github.com/anomalyco/blood) (`0.0.28`)** multi-process web browser shell (`39.5k` LOC across `5` workspace packages) powered by the standalone pure-Blood web engine [`adonm/blood-web`](https://github.com/adonm/blood-web) (`298.6k` LOC, `12` engine packages) and [`adonm/blood-js`](https://github.com/adonm/blood-js), with **zero `unsafe` and zero FFI in the web engine**.

Every OS capability flows through Blood's explicit `service` / `layer` / `needs` / `fails` system and per-package `caps` manifests. On Linux `x86_64`, all three binaries (`vixen`, `vixen-net`, `vixen-tab`) link solely against `libc.so.6` and `libm.so.6`.

![Vixen Zero-Unsafe Blood Browser Stack](/vixen/diagrams/ecosystem-tiers.svg)

## Key Properties

- **Zero `unsafe` in the engine:** All `12` engine packages in [`adonm/blood-web`](https://github.com/adonm/blood-web), [`adonm/blood-http-cache`](https://github.com/adonm/blood-http-cache), both worker binaries (`vixen-tab`, `vixen-net`), `pkg/conformance`, `pkg/net-ipc`, and standalone [`adonm/blood-js`](https://github.com/adonm/blood-js) (`web_js`, `wasm_js`) contain zero `unsafe` and zero `extern`/`ffi`.
- **Compile-time + kernel site isolation:** `bin/vixen-tab` declares `caps: [.Stdio]` **only** at compile time and runs under Linux `PR_SET_NO_NEW_PRIVS` + Landlock ABI v6 deny-all + seccomp-BPF at runtime.
- **Flat arenas & linear resources:** DOM (`NodeId`), CSS (`Tree`), Layout (`DisplayDoc`, `FragmentTree`), Paint (`DisplayList`), and JS (`Heap`) live in contiguous typed `Vec`s addressed by `@derive(Copy)` `u32` handles, with `27` `linear` types across Vixen and `blood-web` and `defer`/`errdefer` cleanup.
- **Full ES2025 + Web Platform:** Powered by standalone `blood-js` (`100%` Test262 across 8 suites) and `blood-web` (`100%` `html5lib`, `100%` WPT URL, `100%` WPT CSS core & Container Queries, `98.5%` WPT Round 2 files, `53.2%` / `92.4%` subtests WPT Round 3 SPA corpus), plus `433/433` built-in conformance.
- **Built-in AI & Browser Automation:** Ships `--extract` (Markdown, `@eN` accessibility tree, JSON, layout audit), stdio **MCP** (`18` live browser tools), **Chrome DevTools Protocol (CDP)** (`serve --cdp`), and **WebDriver BiDi** (`serve --bidi`).