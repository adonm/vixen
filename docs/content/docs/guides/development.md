---
title: Development & Testing
description: Test lanes, Blood benchmarks, Bandage static analysis, WPT runner, and docs authoring.
icon: code
---

Workspace tasks are driven by `./scripts/dev.sh` (which delegates orchestration to pure-Blood `tools/dev`) or directly via `blood`.

## Test Lanes (`896` Test Blocks)

:::tabs
::tab[Fast VM Lane]
Runs pure `caps: []` packages on Blood's VM engine (`BLOOD_TEST_VM=1`) for rapid iteration:

```sh
./scripts/dev.sh test-fast
./scripts/dev.sh test-focused pkg/css/style_tests.blood -k 'cascades specificity'
```
::tab[Native & I/O Lanes]
Runs capability-bearing packages (`web_storage`, `browser`, `automation`, `vixen_driver`, `vixen-net`, `app`) natively:

```sh
./scripts/dev.sh test-io
./scripts/dev.sh test-changed
./scripts/dev.sh pbt           # pkg/verify property-based & model tests
./scripts/dev.sh test-hardened # --guard, --asan, and --fuzz hardened lanes
```
::tab[Full Gate]
Runs type-check, lint, test, release build, conformance, screenshot, and multi-process verification:

```sh
./scripts/dev.sh verify
```
:::

## Safety, Quality & Benchmarking

```sh
./scripts/dev.sh audit-safety   # verify 0 unsafe / 0 FFI across pkg/, bin/, tools/
./scripts/dev.sh quality        # bandage DAG + boundary + baseline check
./scripts/dev.sh wpt            # run unified WPT runner (tools/wpt-runner)
./scripts/dev.sh bench-browser  # offline whole-browser benchmark suite
blood bench                     # run 100 statistical blood bench functions
```

## Isolated Worktrees

For parallel work without clobbering the main store DB:

```sh
./scripts/dev.sh worktree <name>
./scripts/dev.sh worktree-clean
```

`tools/dev` creates isolated worktrees under `../.vixen-wt/` seeded via reflink store copies.

## Working on These Docs

These docs are built with [Bloody](https://bloodydocs.com). From the repository root:

```sh
cd docs
bloody dev              # live reload server on http://localhost:3000
bloody check --strict   # verify links, headings, images, and settings
bloody build            # write static HTML + search + llms.txt to docs/out/
```