# blood-wayland-shm (`wayland_shm`)

[![BloodPkg](https://bloodpkg.org/badge/adonm/blood-wayland-shm.svg)](https://bloodpkg.org/pkg/adonm/blood-wayland-shm/)

Header-free `dlopen` C23 Wayland `wl_shm` + CSD `ui.WindowHost` / `ui.engine.Backend` implementation, dirty-rect SIMD BGRA8 software compositor (1,100+ FPS full frame / 15,000+ FPS hover dirty-rect), and 0.71 ms direct-to-IDAT SIMD PNG encoder for [Blood](https://github.com/anomalyco/blood) `ui` on immutable Linux desktops (Bluefin, Silverblue, Bazzite, SteamOS) — zero `-dev` C headers required.

> **Upstream bridge:** `wayland_shm` bridges native Linux desktop presentation and software compositing until [`anomalyco/blood#2277`](https://github.com/anomalyco/blood/issues/2277) and [`anomalyco/blood#1901`](https://github.com/anomalyco/blood/issues/1901) land in `pkg/ui`.

## Features

- **Zero `-dev` headers & zero link-time Wayland/XKB deps** — `c/wayland_shm.c` dynamically loads `libwayland-client.so.0` and `libxkbcommon.so.0` at runtime via `dlopen`/`dlsym` using stable Wayland C ABI descriptors and POSIX headers only (clean ISO C23 `-Wall -Wextra -Werror -Wpedantic`).
- **Full Wayland desktop windowing** — `wl_shm` triple-buffered ARGB8888 surface presentation, `xdg_shell` (`xdg_wm_base` / `xdg_surface` / `xdg_toplevel`), `zxdg_toplevel_decoration_v1` SSD/CSD negotiation, interactive CSD move, 8-edge resize, maximize/unmaximize with size restoration, minimize, fullscreen, output metrics, key repeat, and clipboard.
- **Cross-platform headless & CI parity** — `c/wayland_stub.c` provides a pure ISO C23 stub on macOS and Windows so `WaylandWindow.open_headless`, offscreen PNG screenshots, and compositor tests compile and pass identically without Wayland.
- **Dirty-rect SIMD BGRA8 2D compositor** — pure-Blood (`0` `unsafe`) rasterizer for Blood `ui` GPU instances (`QuadInst`, `TriInst`, `StrokeInst`, `ImageInst`, `TextRun`, `ClipRect`) with `FrameDamageTracker` + `wl_surface_damage_buffer` partial damage (`wlshm_present_damaged`), `u8x32` solid fill & `u32x8` SWAR alpha-blend spans, flat-interior + 1D straight-border fast path for rounded rects (2D SDF on corners only), fullscreen opaque background elision, layered base/overlay 256-band ordering, and zero-alloc byte-slice `ShapedRunCache` + `GlyphCache` integration via [`adonm/blood-font-raster`](https://github.com/adonm/blood-font-raster) `v0.2.0`.
- **Zero-alloc rich CSS BGRA8 paint primitives (`v0.3.0`)** — multi-stop CSS linear gradients (`fill_linear_gradient_rect`, axis-aligned `0°`/`90°`/`180°`/`270°` SIMD/tile fast paths + 16.16 fixed-point angled stepping, ~78 µs fullscreen 1220×820), multi-stop CSS radial gradients (`fill_radial_gradient_rect`, 256-entry precomputed `d²` LUT with exterior span skip), analytical SDF + fast-erf CSS `box-shadow` (`fill_box_shadow`, outset with O(1) occluded-interior skip & inset with O(1) inner-core + miter 1D SIMD skip, zero blur-buffer allocations), per-corner rounded rectangles (`fill_rounded_rect_corners`), and anti-aliased styled borders (`stroke_rounded_rect_styled`: `Solid`, `Dashed`, `Dotted`, `Double`).
- **0.71 ms direct-to-IDAT SIMD PNG encoder** — `encode_bgra_png` swizzles BGRA8 rows directly into 65 KB IDAT deflate blocks via 4× unrolled `std.simd.u8x16.swizzle` and computes `std.compress.deflate.adler32_from` + `std.hash.crc32_from` while each block is hot in L2 cache.
- **Zero-alloc `ui.engine.TextSystem`** — `FontText` calibrates per-glyph advances and vertical metrics from `font_raster.FaceSet` to satisfy `pkg/ui`'s `@budget(max_heap_allocs: 0)` layout contract.

## Installation

Add `ui` and `wayland_shm` to your Blood package (targets Blood `v0.0.30`):

```sh
blood pkg add --allow-ffi --allow-callback blood_ui_live_relayout_cb ui
blood pkg add --name wayland_shm --caps Fs,Clock,Env --allow-ffi github:adonm/blood-wayland-shm@v0.3.0
```

Or declare both directly in `package.blood`:

```blood
Package {
    name: "my_app"
    caps: [.Fs, .Clock, .Env]
    deps: [
        Dep {
            name: "wayland_shm"
            source: .Git { url: "https://github.com/adonm/blood-wayland-shm.git", tag: "v0.3.0" }
            caps: [.Fs, .Clock, .Env]
            allow_ffi: true
        }
        Dep {
            name: "ui"
            source: .Blood
            allow_ffi: true
            allow_callbacks: ["blood_ui_live_relayout_cb"]
        }
    ]
}
```

If your package depends only on `wayland_shm` (without a direct `ui` dependency), grant transitive FFI authority to `ui` in `package.blood` (or `workspace.blood`):

```blood
grants: [
    Grant { via: ["wayland_shm", "ui"], allow_ffi: true, allow_callbacks: ["blood_ui_live_relayout_cb"] }
]
```

## Quickstart

```blood
namespace my_app

priv fn draw_view(label: str, mut v: ui.View<u32>) {
    let bg = v.style(ui.Style { bg: .Some(ui.Color.srgb(24u8, 36u8, 56u8, 1.0)) })
    let fg = v.style(ui.Style { color: .Some(ui.Color.srgb(255u8, 255u8, 255u8, 1.0)) })
    v.col("root", ui.Box { w: .Fill, h: .Fill, style: bg }, { mut v => {
        v.text("hello", label, fg)
    } })
}

pub fn main() -> u8 {
    provide { std.sys.Host, wayland_shm.WaylandShm } {
        // Use WaylandWindow.open(960.0, 640.0, "Hello", .Dark) on a live Wayland session,
        // or open_headless(...) for offscreen rendering & PNG screenshots.
        let win = wayland_shm.WaylandWindow.open_headless(640.0, 400.0, .Dark)
        let scene = ui.Scene.open<u32>(256, 640.0, 400.0)
        let _ = win.step_with(mut scene, "Hello from Blood + Wayland SHM", draw_view)
        let _ = win.present(scene)
        let _ = win.screenshot("frame.png")
        win.close()
        0u8
    }
}
```

## Public API (`namespace wayland_shm`)

| Symbol | Description |
|---|---|
| `WaylandShm` | Low-level `extern service` over `wlshm_*` (`open`, `close`, `present`, `present_damaged`, `poll`, `post_event`, `set_title`, `set_min_size`, `toggle_fullscreen`, `toggle_maximize`, `minimize`, `start_move`, `is_maximized`, `has_ssd`, `set_visible`, `get_size`, `get_output_metrics`, `now_ns`, `wait_ms`, `clipboard_write`, `clipboard_read`) |
| `WindowHost` / `WaylandHost` | Pure-Blood service & stateful layer mirroring `ui.WindowHost` (`needs { WaylandShm, std.sys.Fs, std.sys.Clock }`) |
| `WaylandWindow` | Direct `ui.engine.Backend` window (`open`, `open_headless`, `step_with`, `present`, `poll_inputs_with`, `screenshot`, `read_pixels`, `upload_image`, `release_image`, `toggle_maximize`, `minimize`, `start_move`, `toggle_fullscreen`, `has_ssd`, `is_maximized`, `clipboard_read`, `clipboard_write`, `close`) |
| `FontText` | Zero-allocation `ui.engine.TextSystem` calibrated from `font_raster.FaceSet` (`FontText.from_font_set`) |
| `load_system_font_set` | Loads available system sans/bold/mono TrueType fonts into a deduplicated `font_raster.FaceSet` |
| `render_frame`, `render_frame_damaged`, `DamageRect`, `FrameDamageTracker`, `UploadedImage`, `lin_premul_to_srgb_u8` | Pure-Blood dirty-rect SIMD BGRA8 2D compositor for Blood `ui` instance buffers |
| `argb`, `GradientStop`, `CornerRadii`, `BorderStyle`, `fill_linear_gradient_rect`, `fill_radial_gradient_rect`, `fill_box_shadow`, `fill_rounded_rect_corners`, `stroke_rounded_rect_styled`, `bgra_to_rgba` | Zero-alloc BGRA8 CSS linear/radial gradients, outset/inset analytical SDF box-shadows, per-corner rounded rects, styled borders (`Solid`/`Dashed`/`Dotted`/`Double`), and SIMD BGRA8→RGBA8 swizzle |
| `encode_bgra_png` | Direct-to-IDAT L2-hot SIMD BGRA8 -> uncompressed RGBA8 PNG encoder |

## Development

```sh
clang -std=c23 -Wall -Wextra -Werror -Wpedantic -fsyntax-only c/wayland_shm.c c/wayland_stub.c
blood pkg lock
blood pkg fetch
blood check --all-errors
blood lint wayland_shm
blood test
```

## License

Apache-2.0 — see [LICENSE](LICENSE).
