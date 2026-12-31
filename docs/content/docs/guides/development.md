---
title: Development & Testing
description: Test lanes, Bandage static analysis, dev builds, smoke checks, and docs authoring.
icon: code
---

Workspace tasks in `adonm/vixen` are driven by `./scripts/dev.sh` or directly via `blood`. Engine-level WPT, `blood bench`, and whole-browser benchmarks live in standalone [`adonm/blood-web`](https://github.com/adonm/blood-web).

## Test Lanes (`136` Shell & Worker Tests)

:::tabs
::tab[Focused VM Lane]
Runs pure `caps: []` targets on Blood's VM engine (`BLOOD_TEST_VM=1`) for rapid iteration:

```sh
./scripts/dev.sh test-focused pkg/conformance
```
::tab[Native Shell & Worker Lanes]
Runs capability-bearing shell, IPC, and worker packages natively:

```sh
./scripts/dev.sh test pkg/net-ipc bin/vixen-tab bin/vixen-net
./scripts/dev.sh test app/linear_handles_tests.blood
```
::tab[Full Gate]
Runs type-check, lint, shellcheck, bandage, workspace tests, release build, and CLI smoke checks:

```sh
./scripts/dev.sh verify
```
:::

## Quality, Builds & Smoke Checks

```sh
./scripts/dev.sh quality        # bandage DAG + baseline check
./scripts/dev.sh build-dev      # fast --dev build of vixen, vixen-net, vixen-tab
./scripts/dev.sh build          # release --lto thin build of all 3 binaries
./scripts/dev.sh smoke          # CLI, conformance, screenshot, MCP & multi-process checks
```

## Working on These Docs

These docs are built with [Bloody](https://bloodydocs.com). From the repository root:

```sh
./scripts/dev.sh docs-dev       # live reload server on http://localhost:3000
./scripts/dev.sh docs-check     # verify links, headings, images, and settings
./scripts/dev.sh docs-build     # write static HTML + search + llms.txt to docs/out/
```