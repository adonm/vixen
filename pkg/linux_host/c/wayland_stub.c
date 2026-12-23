// Non-Linux (macOS / Windows) stub for Vixen's Wayland wl_shm C shim.
//
// On macOS (AppKit + Metal + CoreText) and Windows (Win32/DComp + D3D12 + DirectWrite),
// Vixen opens native desktop windows via Blood's built-in `ui.Window` / `ui.WindowHost`.
// This pure ISO C23 stub satisfies the `vixen_wl_*` symbols with zero OS headers so
// headless `WaylandWindow.open_headless`, `vixen --screenshot`, and `pkg/font` +
// `pkg/linux_host` unit tests compile and pass identically on macOS and Windows.

#include <stddef.h>
#include <stdint.h>
#include <time.h>

uint64_t vixen_wl_now_ns(void) {
    struct timespec ts;
    if (timespec_get(&ts, TIME_UTC) != TIME_UTC) {
        return 1uLL;
    }
    uint64_t sec = ts.tv_sec > 0 ? (uint64_t)ts.tv_sec : 0uLL;
    uint64_t nsec = ts.tv_nsec > 0 ? (uint64_t)ts.tv_nsec : 0uLL;
    uint64_t total = sec * 1000000000uLL + nsec;
    return total > 0uLL ? total : 1uLL;
}

void vixen_wl_wait_ms(uint64_t wait_ms) {
    (void)wait_ms;
}

uint64_t vixen_wl_open(uint64_t w_in, uint64_t h_in, const uint8_t *title, size_t title_len, uint64_t flags) {
    (void)w_in;
    (void)h_in;
    (void)title;
    (void)title_len;
    (void)flags;
    return 0uLL;
}

uint64_t vixen_wl_close(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t vixen_wl_present(uint64_t handle, const uint8_t *bgra, size_t bgra_len, uint32_t width, uint32_t height) {
    (void)handle;
    (void)bgra;
    (void)bgra_len;
    (void)width;
    (void)height;
    return 0uLL;
}

uint64_t vixen_wl_poll(uint64_t handle, uint64_t wait_ms, void *ev_buf, size_t ev_cap) {
    (void)handle;
    (void)wait_ms;
    (void)ev_buf;
    (void)ev_cap;
    return 0uLL;
}

uint64_t vixen_wl_post_event(uint64_t handle, uint32_t kind, uint32_t mods, int32_t a, int32_t b) {
    (void)handle;
    (void)kind;
    (void)mods;
    (void)a;
    (void)b;
    return 0uLL;
}

uint64_t vixen_wl_set_title(uint64_t handle, const uint8_t *title, size_t title_len) {
    (void)handle;
    (void)title;
    (void)title_len;
    return 0uLL;
}

uint64_t vixen_wl_set_min_size(uint64_t handle, int32_t min_w, int32_t min_h) {
    (void)handle;
    (void)min_w;
    (void)min_h;
    return 0uLL;
}

uint64_t vixen_wl_toggle_fullscreen(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t vixen_wl_toggle_maximize(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t vixen_wl_minimize(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t vixen_wl_start_move(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t vixen_wl_is_maximized(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t vixen_wl_has_ssd(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t vixen_wl_set_visible(uint64_t handle, uint64_t visible) {
    (void)handle;
    (void)visible;
    return 0uLL;
}

uint64_t vixen_wl_get_size(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t vixen_wl_get_output_metrics(uint64_t handle, float *out_vals, size_t out_cap) {
    (void)handle;
    (void)out_vals;
    (void)out_cap;
    return 0uLL;
}

uint64_t vixen_wl_clipboard_write(uint64_t handle, const uint8_t *text, size_t len) {
    (void)handle;
    (void)text;
    (void)len;
    return 0uLL;
}

uint64_t vixen_wl_clipboard_read(uint64_t handle, uint8_t *out, size_t cap) {
    (void)handle;
    (void)out;
    (void)cap;
    return 0uLL;
}
