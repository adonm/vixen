---
title: Automation (MCP, CDP & BiDi)
description: Drive Vixen from AI agents, Bloodwright, and WebDriver BiDi clients.
icon: globe
---

Vixen ships first-class, zero-FFI automation transports powered by `automation` and `vixen_driver` from standalone [`adonm/blood-web`](https://github.com/adonm/blood-web) (also available standalone via `blood-headless` in `adonm/blood-web`).

## Model Context Protocol (MCP)

Vixen implements a stdio MCP automation server powered by Blood's first-party `pkg/mcp` and `pkg/mcp.stdio`, exposing **18 live browser tools** (`13` core extraction/DOM tools + `5` live session navigation/interaction tools):

```sh
.tmp/vixen --mcp
```

All extraction formats (`markdown`, `@eN` monotonic accessibility snapshot, structured `json`, and layout `audit`) are also directly accessible from the CLI via `--extract`.

## Chrome DevTools Protocol (CDP) & Bloodwright

Start a loopback-only CDP server:

```sh
.tmp/vixen serve --cdp --port 9222
```

Supported Tier-A & Tier-B CDP domains include `Page` (including `addScriptToEvaluateOnNewDocument`), `Runtime`, `DOM`, `Network`, `Input`, `Emulation` (`setEmulatedMedia`), `Target`, and `Browser`.

:::tip[Using Bloodwright with Vixen]
When [Bloodwright](https://github.com/raihankhan-rk/bloodwright) launches Vixen, pass `engine: 'blood'` and `executablePath` pointing to `.tmp/vixen`. For the CLI, set `BLOODWRIGHT_BROWSER_PATH` to the binary and pass `--engine blood` to `open` (Bloodwright's `auto` mode treats a binary named `vixen` as Chromium and passes unsupported flags).

To attach to an already-running `vixen serve --cdp`, set `cdpUrl: 'http://127.0.0.1:9222'` (CLI: `--cdp-url http://127.0.0.1:9222`).
:::

## W3C WebDriver BiDi

Start a loopback-only WebDriver BiDi server over HTTP/1.1 + RFC 6455 WebSocket:

```sh
.tmp/vixen serve --bidi --port 4444
```

Implements `session`, `browsingContext` (including `navigate`, `captureScreenshot`, `setViewport`, `print`), `script` (`evaluate`, `callFunction`), `input`, `network` (including redirect `final_url` and intermediate `3xx` `Set-Cookie` forwarding), and `storage` — verified end-to-end by `scripts/bidi-e2e.mjs` (`7/7` scenarios PASS).