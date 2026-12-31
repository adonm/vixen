---
title: CLI Reference
description: All Vixen command-line modes for browsing, extraction, automation, isolation, and conformance.
icon: terminal
---

Once built (`./scripts/dev.sh build`), Vixen produces three binaries under `.tmp/`: `vixen`, `vixen-net`, and `vixen-tab`.

## Interactive & Inspection Modes

```sh
# Launch native GPU / Wayland desktop browser window (default: vixen://welcome)
.tmp/vixen [TARGET]

# Fetch, execute scripts, lay out, and dump deterministic text or JSON
.tmp/vixen --dump [text|json] <URL_OR_PATH>

# Build flat GPU DisplayList and print deterministic JSON
.tmp/vixen --paint [--light] <TARGET>

# Render full browser window with pure-Blood fonts to PNG
.tmp/vixen --screenshot <OUT.png> [TARGET]

# Parse core WHATWG WebIDL specs and print Blood bindings
.tmp/vixen --webidl
```

## AI Extraction & Automation Modes

```sh
# Extract AI-ready Markdown, @eN accessibility tree, structured JSON, or layout audit
.tmp/vixen --extract [markdown|a11y|json|audit] <TARGET>

# Run stdio MCP automation server (18 live browser tools)
.tmp/vixen --mcp [TARGET]

# Run loopback-only CDP or WebDriver BiDi server
.tmp/vixen serve --cdp [--host 127.0.0.1] [--port 9222] [--user-data-dir DIR] [TARGET]
.tmp/vixen serve --bidi [--host 127.0.0.1] [--port 4444] [--user-data-dir DIR] [TARGET]

# Launch loopback-only CDP driver with Chromium / Bloodwright flags
.tmp/vixen --headless[=new|old] [--remote-debugging-address=127.0.0.1] [--remote-debugging-port=0] \
           [--user-data-dir=DIR] [--no-startup-window] [TARGET]
```

## Isolation, JS VM & Conformance Modes

```sh
# Verify live OS multi-process isolation (vixen-net + vixen-tab)
.tmp/vixen --processes [json]

# Render target inside an origin-isolated vixen-tab ([.Stdio]) process
.tmp/vixen --isolated [text|json|paint] <TARGET>

# Run the built-in 433-case 6-suite conformance scoreboard
.tmp/vixen --conformance [json]

# Evaluate JavaScript directly in Vixen's blood-js ES2025 VM
.tmp/vixen --js '<SOURCE>'
.tmp/vixen --js-file [--js-prelude <PATH>] <FILE...>
```

## Built-in `vixen://` Pages

- `vixen://welcome` — Welcome landing page and quick links
- `vixen://blood` — Live package stack and Blood `0.0.28` architecture overview
- `vixen://conformance` — Live 6-suite conformance scoreboard
- `vixen://processes` — Multi-process isolation, `SandboxPlan`, and `ShmRing` telemetry
- `vixen://interactive` — Live DOM, Canvas2D, `MutationObserver`, and animation playground
- `vixen://webidl` — Embedded WebIDL specifications and Blood binding preview