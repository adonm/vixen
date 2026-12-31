---
title: Multi-Process & Binary IPC
description: Compile-time capability-enforced site isolation across vixen, vixen-net, and vixen-tab.
icon: shield
---

Vixen splits browsing into three OS processes communicating over `std.sys.PipeChild` using negotiated length-prefixed binary (`VNB\x01` / `VTB\x01`) and JSON IPC frames (`pkg/browser_ipc`, `caps: []`).

![Vixen Multi-Process Capability-Enforced Site Isolation](/vixen/diagrams/multiprocess-isolation.svg)

## Process Roles & Capabilities

| Binary | Granted Capabilities | Responsibilities |
|---|---|---|
| **`vixen`** (`app/`) | UI/Window FFI (`ui`, `wayland_shm`) + Process Supervisor | Direct `64×64` tiled `DisplayList` compositor, `ProcessSupervisor` (per-origin spawn, crash containment & transparent respawn), `PermissionPolicy` audit trail, strict origin routing (`site_key_for_url`), `IpcHttpClient` + `SubFetch` SSRF enforcement |
| **`vixen-net`** (`bin/vixen-net`) | `[.Clock, .Env, .Fs, .Net, .Process, .Random, .Scheduler, .Stdio]` (zero FFI) | Sole process permitted to open network sockets. Concurrent `PoolTasks` multiplexed fetcher (`FetchBatch`), pure-Blood `tls.Unaudited` + HTTP/1.1 + Brotli/Gzip/Zstd, intermediate `3xx` `Set-Cookie` forwarding, RFC 6265bis `CookieJar`, persistent `bsqlite` + blob RFC 9111 `DiskHttpCache` (`ETag`/`Vary`/SWR/LRU), zero-base64 `VNB\x01` binary responses. Zero UI, JS, DOM, CSS, or Paint. |
| **`vixen-tab`** (`bin/vixen-tab`) | **`[.Stdio]` ONLY** (zero FFI) | One OS process per origin. Runs HTML5 parser, DOM, CSS, Layout, `blood-js` ES2025 VM, `web_runtime`, and Paint; emits `VTB\x01` raw binary `DisplayList` envelopes with BLAKE3 digests over stdio. Subresource `fetch()` calls are brokered via `SubFetchReq` → `vixen` (SSRF-checked) → `vixen-net`. |

## IPC & Sandbox Primitives (`pkg/browser_ipc`)

- **`VNB\x01` / `VTB\x01` binary wire framing:** Eliminates JSON/base64 overhead for network payloads and `DisplayList` frames while verifying integrity with BLAKE3 digests.
- **Authenticated `linear struct ShmRing` & sealed `BlobRef`:** Aligned SPSC ring with CRC32C + BLAKE3 keyed MAC + epoch/monotonic sequence binding to authenticate origin/PID tokens and reject bit corruption or replay; sealed `memfd` (`F_SEAL_SEAL|SHRINK|GROW|WRITE`) bounds checks for zero-copy frame/display-list handoff.
- **`SandboxPlan` (compile-time vs. OS-kernel boundary):** Today, Blood enforces `vixen-tab`'s `caps: [.Stdio]` at **compile time**, and `SandboxPlan` builds, validates, evaluates, and attests Landlock ABI v4–v6 deny-all rulesets + seccomp-BPF filters in pure Blood (`vixen://processes`). Live OS-kernel installation (`PR_SET_NO_NEW_PRIVS` + `landlock_restrict_self` + `seccomp(SECCOMP_SET_MODE_FILTER)` at `PipeChild` spawn) is tracked in [Roadmap Track E2](../reference/roadmap.md#track-e2-os-kernel-sandbox-daily-driver-gui-isolation).

:::note[Verifying Live Isolation]
Run `.tmp/vixen --processes` to spawn real `vixen-net` + `vixen-tab` child processes and verify origin isolation, `SandboxPlan` attestation, `ShmRing` framing, and crash respawn end-to-end.
:::