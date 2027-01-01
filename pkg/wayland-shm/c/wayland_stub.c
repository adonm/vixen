// Non-Linux (macOS / Windows) stub for the `wayland_shm` C23 shim.
//
// On macOS (AppKit + Metal + CoreText) and Windows (Win32/DComp + D3D12 + DirectWrite),
// Blood opens native desktop windows via `ui.Window` / `ui.WindowHost`.
// This pure ISO C23 stub satisfies the `wlshm_*` symbols with zero OS headers so
// headless `WaylandWindow.open_headless`, offscreen PNG screenshots, and `wayland_shm`
// unit tests compile and pass identically on macOS and Windows.

#include <stddef.h>
#include <stdint.h>
#include <time.h>

uint64_t wlshm_now_ns(void) {
    struct timespec ts;
    if (timespec_get(&ts, TIME_UTC) != TIME_UTC) {
        return 1uLL;
    }
    uint64_t sec = ts.tv_sec > 0 ? (uint64_t)ts.tv_sec : 0uLL;
    uint64_t nsec = ts.tv_nsec > 0 ? (uint64_t)ts.tv_nsec : 0uLL;
    uint64_t total = sec * 1000000000uLL + nsec;
    return total > 0uLL ? total : 1uLL;
}

void wlshm_wait_ms(uint64_t wait_ms) {
    (void)wait_ms;
}

uint64_t wlshm_open(uint64_t w_in, uint64_t h_in, const uint8_t *title, size_t title_len, uint64_t flags) {
    (void)w_in;
    (void)h_in;
    (void)title;
    (void)title_len;
    (void)flags;
    return 0uLL;
}

uint64_t wlshm_close(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t wlshm_present(uint64_t handle, const uint8_t *bgra, size_t bgra_len, uint32_t width, uint32_t height) {
    (void)handle;
    (void)bgra;
    (void)bgra_len;
    (void)width;
    (void)height;
    return 0uLL;
}

uint64_t wlshm_present_damaged(
    uint64_t handle,
    const uint8_t *bgra,
    size_t bgra_len,
    uint32_t width,
    uint32_t height,
    int32_t dx,
    int32_t dy,
    int32_t dw,
    int32_t dh
) {
    (void)handle;
    (void)bgra;
    (void)bgra_len;
    (void)width;
    (void)height;
    (void)dx;
    (void)dy;
    (void)dw;
    (void)dh;
    return 0uLL;
}

uint64_t wlshm_present_damaged_multi(
    uint64_t handle,
    const uint8_t *bgra,
    size_t bgra_len,
    uint32_t width,
    uint32_t height,
    const int32_t *rects,
    size_t rects_len,
    size_t rect_count
) {
    (void)handle;
    (void)bgra;
    (void)bgra_len;
    (void)width;
    (void)height;
    (void)rects;
    (void)rects_len;
    (void)rect_count;
    return 0uLL;
}

uint64_t wlshm_poll(uint64_t handle, uint64_t wait_ms, void *ev_buf, size_t ev_cap) {
    (void)handle;
    (void)wait_ms;
    (void)ev_buf;
    (void)ev_cap;
    return 0uLL;
}

uint64_t wlshm_post_event(uint64_t handle, uint32_t kind, uint32_t mods, int32_t a, int32_t b) {
    (void)handle;
    (void)kind;
    (void)mods;
    (void)a;
    (void)b;
    return 0uLL;
}

uint64_t wlshm_set_title(uint64_t handle, const uint8_t *title, size_t title_len) {
    (void)handle;
    (void)title;
    (void)title_len;
    return 0uLL;
}

uint64_t wlshm_set_min_size(uint64_t handle, int32_t min_w, int32_t min_h) {
    (void)handle;
    (void)min_w;
    (void)min_h;
    return 0uLL;
}

uint64_t wlshm_toggle_fullscreen(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t wlshm_toggle_maximize(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t wlshm_minimize(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t wlshm_start_move(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t wlshm_is_maximized(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t wlshm_has_ssd(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t wlshm_set_visible(uint64_t handle, uint64_t visible) {
    (void)handle;
    (void)visible;
    return 0uLL;
}

uint64_t wlshm_get_size(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t wlshm_get_output_metrics(uint64_t handle, float *out_vals, size_t out_cap) {
    (void)handle;
    (void)out_vals;
    (void)out_cap;
    return 0uLL;
}

uint64_t wlshm_get_output_scale(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t wlshm_set_buffer_scale(uint64_t handle, int32_t scale) {
    (void)handle;
    (void)scale;
    return 0uLL;
}

uint64_t wlshm_get_buffer_scale(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t wlshm_frame_ready(uint64_t handle) {
    (void)handle;
    return 0uLL;
}

uint64_t wlshm_clipboard_write(uint64_t handle, const uint8_t *text, size_t len) {
    (void)handle;
    (void)text;
    (void)len;
    return 0uLL;
}

uint64_t wlshm_clipboard_read(uint64_t handle, uint8_t *out, size_t cap) {
    (void)handle;
    (void)out;
    (void)cap;
    return 0uLL;
}
