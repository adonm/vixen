---
title: Getting Started
description: Provision Blood 0.0.30, build Vixen's three binaries, and run smoke checks.
icon: rocket
---

Vixen pins Blood `0.0.30` in `workspace.blood` and builds natively with `blood` and Clang `16+` (`lld` recommended for thin LTO).

## Prerequisites

:::steps
### Install Blood 0.0.30

Download a verified release from [anomalyco/blood/releases](https://github.com/anomalyco/blood/releases) (or run `blood toolchain install 0.0.30` if `blood` is already installed).

```sh
blood --version
# blood 0.0.30 (...)
```

:::tip[Native toolchain pinning]
`workspace.blood` pins `toolchain: "0.0.30"` natively via `blood toolchain` — no external toolchain wrapper is needed.
:::

### Install OS libraries & fetch locked packages

```sh
./scripts/dev.sh setup-os-deps
./scripts/dev.sh fetch
```

### Verify and build all 3 binaries

```sh
./scripts/dev.sh check
./scripts/dev.sh lint
./scripts/dev.sh build          # produces .tmp/vixen, .tmp/vixen-net, .tmp/vixen-tab
```
:::

## First Runs

```sh
# Launch native desktop browser window
.tmp/vixen https://example.com

# Render inside an origin-isolated caps:[.Stdio] vixen-tab process
.tmp/vixen --isolated text corpus/script.html

# Verify live multi-process isolation, SandboxPlan & ShmRing diagnostics
.tmp/vixen --processes

# Run the built-in 433-case 6-suite conformance scoreboard
.tmp/vixen --conformance

# Evaluate JavaScript directly in standalone blood-js
.tmp/vixen --js '[1, 2, 3, 4].map(x => x * x)'
```

## Fast Development Loop

```sh
./scripts/dev.sh test-focused pkg/conformance                 # pure caps:[] tests on Blood VM lane
./scripts/dev.sh test pkg/net-ipc bin/vixen-tab bin/vixen-net # native worker & IPC tests
./scripts/dev.sh quality                                      # bandage boundary & quality checks
./scripts/dev.sh build-dev                                    # fast --dev build of all 3 binaries
./scripts/dev.sh smoke                                        # CLI, conformance, screenshot & MCP checks
```

See the [CLI Reference](./guides/cli.md) and [Development Guide](./guides/development.md) for full workflows.