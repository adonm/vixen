---
title: Vixen
description: A 100% Blood, capability-gated, multi-process web browser and unified web engine.
icon: book
---

Vixen is a **100% native [Blood](https://github.com/anomalyco/blood) (`0.0.28`)** web browser and unified web-engine workspace (`360.6k` LOC across `22` workspace packages) with **zero `unsafe` and zero FFI in the web engine**.

Every OS capability flows through Blood's explicit `service` / `layer` / `needs` / `fails` system and per-package `caps` manifests. On Linux `x86_64`, all three binaries (`vixen`, `vixen-net`, `vixen-tab`) link solely against `libc.so.6` and `libm.so.6`.

![Vixen Zero-Unsafe Blood Browser Stack](/vixen/diagrams/ecosystem-tiers.svg)

## Key Properties

- **Zero `unsafe` in the engine:** All `15` in-repo `pkg/*` packages (`10/15` pure `caps: []`), both worker binaries (`vixen-tab`, `vixen-net`), `tools/*`, and standalone [`adonm/blood-js`](https://github.com/adonm/blood-js) (`web_js`, `wasm_js`) contain zero `unsafe` and zero `extern`/`ffi`.
- **Compile-time + kernel site isolation:** `bin/vixen-tab` declares `caps: [.Stdio]` **only** at compile time and runs under Linux `PR_SET_NO_NEW_PRIVS` + Landlock ABI v6 deny-all + seccomp-BPF at runtime.
- **Flat arenas & linear resources:** DOM (`NodeId`), CSS (`Tree`), Layout (`DisplayDoc`, `FragmentTree`), Paint (`DisplayList`), and JS (`Heap`) live in contiguous typed `Vec`s addressed by `@derive(Copy)` `u32` handles, with `27` `linear` types (`TabProc`, `NetProc`, `TabProcEntry`, `ProcessSupervisor`, `NetBroker`, `IdbStore`, `GpuTileAtlas`, `AtlasTileRes`, `AtlasSlot`, `CompiledAtlasPipe`, `WaylandSurface`, `GpuSurface`, `GpuTextureLease`, `UringRetiringFd`, `BrowserMetrics`, `ShmRing`, `BlobLease`, `SandboxGuard`, `BrowserDb`, `DiskHttpCache`, `ActiveDiskCache`, `ClientConn`, `CdpSession`, `BidiSession`, `IpcTabMsg`, `IpcNetMsg`, `IpcWsSseMsg`) and `defer`/`errdefer` cleanup.
- **Full ES2025 + Web Platform:** Powered by standalone `blood-js` (`100%` Test262 across `es2025-core`, `Temporal`, `intl402`, `annexB`, `module-code`, `atomics-sab`, `shadow-realm`, `hashbang`), `100%` `html5lib`, `100%` WPT URL, `100%` WPT CSS core & Container Queries, `98.5%` WPT Round 2 files, `53.2%` (`967/1,818` files, `92.4%` subtests) WPT Round 3 SPA corpus, and `433/433` built-in conformance.
- **Built-in AI & Browser Automation:** Ships `--extract` (Markdown, `@eN` accessibility tree, JSON, layout audit), stdio **MCP** (`18` live browser tools), **Chrome DevTools Protocol (CDP)** (Bloodwright Tier-A/B), and **W3C WebDriver BiDi**.

## Explore the Docs

:::cards
::card[Getting Started](./getting-started.md){icon=rocket}
Install Blood 0.0.28, fetch locked packages, build all three binaries, and run your first commands.
::card[Architecture Overview](./architecture/index.md){icon=layers}
Blood-native design principles, 4-tier ecosystem stack, and single-monomorphization discipline.
::card[Multi-Process & IPC](./architecture/multiprocess.md){icon=shield}
Site isolation across `vixen`, `vixen-net`, and `caps: [.Stdio]` `vixen-tab` over `VNB`/`VTB` binary IPC.
::card[CLI & Automation](./guides/automation.md){icon=terminal}
Drive Vixen over MCP (18 tools), CDP, WebDriver BiDi, and Bloodwright.
::card[Conformance Scoreboard](./reference/conformance.md){icon=check}
Verified pass rates across Test262, html5lib, WPT Round 2/3, CI Canary, and built-in suites.
::card[Roadmap](./reference/roadmap.md){icon=list}
Completed Waves 1–4 milestones and remaining daily-driver parity tracks.
:::