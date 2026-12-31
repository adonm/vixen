---
title: Conformance Scoreboard
description: Official spec pass rates across Test262, html5lib, WPT, real-testharness CI Canary, and E2E suites.
icon: check
---

![Vixen v0.14.0 Conformance Scoreboard](/vixen/diagrams/conformance-overview.svg)

## Verified Spec & Automation Results

| Suite | Result | Notes |
|---|---|---|
| **Built-in 6-Suite Gate** (`vixen --conformance`) | **433 / 433 (100%)** | URL (`45/45`), HTML5 (`44/44`), CSS3 (`78/78`), Layout (`49/49`), Test262 (`144/144`), Web APIs (`73/73`) |
| **TC39 Test262** (via standalone [`blood-js`](https://github.com/adonm/blood-js)) | **100%** across 8 suites | `es2025-core` (`40,839`), `Temporal` (`4,628`), `intl402` (`3,436`), `annexB` (`1,074`), `module-code` (`601`), `atomics-sab` (`511`), `shadow-realm` (`61`), `hashbang` (`29`) |
| **`html5lib-tests` (57 `.dat` files)** | **1,792 / 1,792 (100%)** | Full WHATWG tree builder & adoption agency |
| **WPT URL (`urltestdata`)** | **987 / 987 (100%)** | WHATWG URL Standard |
| **WPT `css/` (core) & Container Queries** | **227 / 227** & **207 / 207 (100%)** | Selectors L4, `@layer`/`@scope`, `@container` |
| **WPT Real-Testharness CI Canary** | **42 / 42 files (100%, 444 subtests)** | Gated in GitHub Actions (`wpt-canary` job) |
| **WPT Round 2** (`2,280` official files) | **2,245 / 2,280 files (98.5%)** | Includes Wave 2 `+36` CQ and `+26` DOM/Fetch/Streams/Encoding subtests (`0` regressions) |
| **WPT Expanded** (`1,145` files) | **1,112 / 1,145 files (97.1%)** | Core DOM, CSS, URL, Encoding, Fetch, Streams |
| **WPT Round 3 SPA Baseline** (`1,818` files, 16 suites) | **12,248 / 22,649 subtests (54.1%)** | Active Wave 3 burn-down target (Navigation/History, Shadow DOM, Observers, Forms, Selection) |
| **WebDriver BiDi E2E** (`scripts/bidi-e2e.mjs`) | **7 / 7 scenarios (100%)** | Loopback `serve --bidi` incl. redirects & `3xx` cookies |
| **Bloodwright Direct Session** (`bloodwright-smoke.mjs`) | **PASS** | Gated in GitHub Actions (`verify` job on Linux) |

## Workspace Verification & Benchmarks

- **Unit & Integration Tests:** `831` Blood test blocks across `22` workspace packages (`0` `unsafe`, `0` FFI in engine).
- **Statistical Benchmarks:** `86` `pub fn bench_*` functions runnable via `blood bench`, plus `tools/dev` `bench-browser` offline whole-browser benchmark suite.
- **CI Gates:** GitHub Actions runs `Verify (linux & macos)` (check, lint, test, release build, conformance, screenshot, multi-process, Bloodwright smoke), `WPT real-testharness canary`, and `Bandage static analysis`.