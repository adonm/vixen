// Zero-dev-header, zero-link-dep native Linux Wayland wl_shm + xkbcommon shim for Vixen.
// Loads libwayland-client.so.0 and libxkbcommon.so.0 dynamically via dlopen/dlsym at runtime
// using only stable Wayland C ABI descriptors and standard glibc/POSIX headers.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <math.h>
#include <poll.h>
#include <pthread.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

// --- Stable Wayland C ABI structs (wayland-util.h / wayland-client-core.h) ---

struct wl_proxy;
struct wl_display;
struct wl_registry;
struct wl_compositor;
struct wl_shm;
struct wl_shm_pool;
struct wl_buffer;
struct wl_surface;
struct wl_seat;
struct wl_pointer;
struct wl_keyboard;
struct wl_output;
struct wl_callback;
struct xdg_wm_base;
struct xdg_positioner;
struct xdg_surface;
struct xdg_toplevel;
struct xdg_popup;
struct zxdg_decoration_manager_v1;
struct zxdg_toplevel_decoration_v1;

typedef int32_t wl_fixed_t;

struct wl_array {
    size_t size;
    size_t alloc;
    void  *data;
};

struct wl_message {
    const char                 *name;
    const char                 *signature;
    const struct wl_interface **types;
};

struct wl_interface {
    const char              *name;
    int                      version;
    int                      method_count;
    const struct wl_message *methods;
    int                      event_count;
    const struct wl_message *events;
};

union wl_argument {
    int32_t          i;
    uint32_t         u;
    wl_fixed_t       f;
    const char      *s;
    void            *o;
    uint32_t         n;
    struct wl_array *a;
    int32_t          h;
};

static inline double vixen_wl_fixed_to_double(wl_fixed_t f) {
    return (double)f / 256.0;
}

#define VIXEN_WL_MARSHAL_FLAG_DESTROY (1u)

// Core Wayland opcodes & enum values.
#define VIXEN_WL_DISPLAY_GET_REGISTRY         1u
#define VIXEN_WL_REGISTRY_BIND                0u
#define VIXEN_WL_COMPOSITOR_CREATE_SURFACE    0u
#define VIXEN_WL_SHM_CREATE_POOL              0u
#define VIXEN_WL_SHM_FORMAT_ARGB8888          0u
#define VIXEN_WL_SHM_POOL_CREATE_BUFFER       0u
#define VIXEN_WL_SHM_POOL_DESTROY             1u
#define VIXEN_WL_BUFFER_DESTROY               0u
#define VIXEN_WL_SURFACE_DESTROY              0u
#define VIXEN_WL_SURFACE_ATTACH               1u
#define VIXEN_WL_SURFACE_DAMAGE               2u
#define VIXEN_WL_SURFACE_COMMIT               6u
#define VIXEN_WL_SURFACE_DAMAGE_BUFFER        9u
#define VIXEN_WL_SEAT_GET_POINTER             0u
#define VIXEN_WL_SEAT_GET_KEYBOARD            1u
#define VIXEN_WL_SEAT_RELEASE                 3u
#define VIXEN_WL_SEAT_CAP_POINTER             1u
#define VIXEN_WL_SEAT_CAP_KEYBOARD            2u
#define VIXEN_WL_POINTER_RELEASE              1u
#define VIXEN_WL_POINTER_BTN_RELEASED         0u
#define VIXEN_WL_POINTER_BTN_PRESSED          1u
#define VIXEN_WL_POINTER_AXIS_VERTICAL        0u
#define VIXEN_WL_POINTER_AXIS_HORIZONTAL      1u
#define VIXEN_WL_POINTER_AXIS_SRC_FINGER      1u
#define VIXEN_WL_POINTER_AXIS_SRC_CONTINUOUS  2u
#define VIXEN_WL_KEYBOARD_RELEASE             0u
#define VIXEN_WL_KEYBOARD_KEYMAP_NONE         0u
#define VIXEN_WL_KEYBOARD_KEYMAP_XKB_V1       1u
#define VIXEN_WL_KEYBOARD_KEY_RELEASED        0u
#define VIXEN_WL_KEYBOARD_KEY_PRESSED         1u
#define VIXEN_WL_OUTPUT_MODE_CURRENT          1u

// xdg-shell opcodes & enums.
#define VIXEN_XDG_WM_BASE_DESTROY             0u
#define VIXEN_XDG_WM_BASE_GET_XDG_SURFACE     2u
#define VIXEN_XDG_WM_BASE_PONG                3u
#define VIXEN_XDG_SURFACE_DESTROY             0u
#define VIXEN_XDG_SURFACE_GET_TOPLEVEL        1u
#define VIXEN_XDG_SURFACE_ACK_CONFIGURE       4u
#define VIXEN_XDG_TOPLEVEL_DESTROY            0u
#define VIXEN_XDG_TOPLEVEL_SET_TITLE          2u
#define VIXEN_XDG_TOPLEVEL_SET_APP_ID         3u
#define VIXEN_XDG_TOPLEVEL_MOVE               5u
#define VIXEN_XDG_TOPLEVEL_RESIZE             6u
#define VIXEN_XDG_TOPLEVEL_SET_MIN_SIZE       8u
#define VIXEN_XDG_TOPLEVEL_SET_MAXIMIZED      9u
#define VIXEN_XDG_TOPLEVEL_UNSET_MAXIMIZED    10u
#define VIXEN_XDG_TOPLEVEL_SET_FULLSCREEN     11u
#define VIXEN_XDG_TOPLEVEL_UNSET_FULLSCREEN   12u
#define VIXEN_XDG_TOPLEVEL_SET_MINIMIZED      13u
#define VIXEN_XDG_TOPLEVEL_STATE_MAXIMIZED    1u
#define VIXEN_XDG_TOPLEVEL_STATE_FULLSCREEN   2u

#define VIXEN_XDG_TOPLEVEL_RESIZE_EDGE_NONE         0u
#define VIXEN_XDG_TOPLEVEL_RESIZE_EDGE_TOP          1u
#define VIXEN_XDG_TOPLEVEL_RESIZE_EDGE_BOTTOM       2u
#define VIXEN_XDG_TOPLEVEL_RESIZE_EDGE_LEFT         4u
#define VIXEN_XDG_TOPLEVEL_RESIZE_EDGE_TOP_LEFT     5u
#define VIXEN_XDG_TOPLEVEL_RESIZE_EDGE_BOTTOM_LEFT  6u
#define VIXEN_XDG_TOPLEVEL_RESIZE_EDGE_RIGHT        8u
#define VIXEN_XDG_TOPLEVEL_RESIZE_EDGE_TOP_RIGHT    9u
#define VIXEN_XDG_TOPLEVEL_RESIZE_EDGE_BOTTOM_RIGHT 10u

// xdg-decoration-unstable-v1 opcodes & enums.
#define VIXEN_ZXDG_DECO_MGR_DESTROY           0u
#define VIXEN_ZXDG_DECO_MGR_GET_DECO          1u
#define VIXEN_ZXDG_TOPLEVEL_DECO_DESTROY      0u
#define VIXEN_ZXDG_TOPLEVEL_DECO_SET_MODE     1u
#define VIXEN_ZXDG_TOPLEVEL_DECO_MODE_CSD     1u
#define VIXEN_ZXDG_TOPLEVEL_DECO_MODE_SSD     2u

// --- Stable libxkbcommon ABI constants ---

struct xkb_context;
struct xkb_keymap;
struct xkb_state;

#define VIXEN_XKB_CONTEXT_NO_FLAGS            0u
#define VIXEN_XKB_KEYMAP_FORMAT_TEXT_V1       1u
#define VIXEN_XKB_KEYMAP_COMPILE_NO_FLAGS     0u
#define VIXEN_XKB_STATE_MODS_EFFECTIVE        (1u << 3)

#define VIXEN_XKB_KEY_BackSpace               0xff08u
#define VIXEN_XKB_KEY_Tab                     0xff09u
#define VIXEN_XKB_KEY_Return                  0xff0du
#define VIXEN_XKB_KEY_Escape                  0xff1bu
#define VIXEN_XKB_KEY_Delete                  0xffffu
#define VIXEN_XKB_KEY_Home                    0xff50u
#define VIXEN_XKB_KEY_Left                    0xff51u
#define VIXEN_XKB_KEY_Up                      0xff52u
#define VIXEN_XKB_KEY_Right                   0xff53u
#define VIXEN_XKB_KEY_Down                    0xff54u
#define VIXEN_XKB_KEY_Page_Up                 0xff55u
#define VIXEN_XKB_KEY_Page_Down               0xff56u
#define VIXEN_XKB_KEY_End                     0xff57u
#define VIXEN_XKB_KEY_KP_Enter                0xff8du
#define VIXEN_XKB_KEY_KP_Home                 0xff95u
#define VIXEN_XKB_KEY_KP_Page_Up              0xff9au
#define VIXEN_XKB_KEY_KP_Page_Down            0xff9bu
#define VIXEN_XKB_KEY_KP_End                  0xff9cu
#define VIXEN_XKB_KEY_KP_Delete               0xff9fu
#define VIXEN_XKB_KEY_F1                      0xffbeu
#define VIXEN_XKB_KEY_F2                      0xffbfu
#define VIXEN_XKB_KEY_F3                      0xffc0u
#define VIXEN_XKB_KEY_F4                      0xffc1u
#define VIXEN_XKB_KEY_F5                      0xffc2u
#define VIXEN_XKB_KEY_F6                      0xffc3u
#define VIXEN_XKB_KEY_F7                      0xffc4u
#define VIXEN_XKB_KEY_F8                      0xffc5u
#define VIXEN_XKB_KEY_F9                      0xffc6u
#define VIXEN_XKB_KEY_F10                     0xffc7u
#define VIXEN_XKB_KEY_F11                     0xffc8u
#define VIXEN_XKB_KEY_F12                     0xffc9u
#define VIXEN_XKB_KEY_ISO_Left_Tab            0xfe20u
#define VIXEN_XKB_KEY_space                   0x0020u
#define VIXEN_XKB_KEY_F                       0x0046u
#define VIXEN_XKB_KEY_Q                       0x0051u
#define VIXEN_XKB_KEY_f                       0x0066u
#define VIXEN_XKB_KEY_q                       0x0071u

// --- Blood ui.engine.HostEvent ABI (matches ui_host_abi.h & gpu/abi.blood) ---

typedef struct VixenHostEvent {
    uint32_t kind;
    uint32_t mods;
    int32_t  a;
    int32_t  b;
    uint64_t t_ns;
} VixenHostEvent;

_Static_assert(sizeof(VixenHostEvent) == 24, "VixenHostEvent must match 24-byte ui.engine.HostEvent");

#define VIXEN_EV_TICK    1u
#define VIXEN_EV_RESIZE  2u
#define VIXEN_EV_MOVE    3u
#define VIXEN_EV_DOWN    4u
#define VIXEN_EV_UP      5u
#define VIXEN_EV_SCROLL  6u
#define VIXEN_EV_KEY     7u
#define VIXEN_EV_TEXT    8u
#define VIXEN_EV_QUIT    10u
#define VIXEN_EV_BLUR    12u
#define VIXEN_EV_FOCUS   13u
#define VIXEN_EV_MODS    14u

#define VIXEN_MOD_CMD    1u
#define VIXEN_MOD_SHIFT  2u
#define VIXEN_MOD_ALT    4u
#define VIXEN_MOD_SUPER  8u
#define VIXEN_MOD_REPEAT 16u

#define VIXEN_BTN_LEFT   0x110u
#define VIXEN_BTN_RIGHT  0x111u
#define VIXEN_BTN_MIDDLE 0x112u

#define VIXEN_UI_KEY_TAB       9
#define VIXEN_UI_KEY_ENTER     13
#define VIXEN_UI_KEY_ESCAPE    27
#define VIXEN_UI_KEY_SPACE     32
#define VIXEN_UI_KEY_BACKSPACE 127
#define VIXEN_UI_KEY_UP        0xF700
#define VIXEN_UI_KEY_DOWN      0xF701
#define VIXEN_UI_KEY_LEFT      0xF702
#define VIXEN_UI_KEY_RIGHT     0xF703
#define VIXEN_UI_KEY_F1        0xF704
#define VIXEN_UI_KEY_F2        0xF705
#define VIXEN_UI_KEY_F3        0xF706
#define VIXEN_UI_KEY_F4        0xF707
#define VIXEN_UI_KEY_F5        0xF708
#define VIXEN_UI_KEY_F6        0xF709
#define VIXEN_UI_KEY_F7        0xF70A
#define VIXEN_UI_KEY_F8        0xF70B
#define VIXEN_UI_KEY_F9        0xF70C
#define VIXEN_UI_KEY_F10       0xF70D
#define VIXEN_UI_KEY_F11       0xF70E
#define VIXEN_UI_KEY_F12       0xF70F
#define VIXEN_UI_KEY_DELETE    0xF728
#define VIXEN_UI_KEY_HOME      0xF729
#define VIXEN_UI_KEY_END       0xF72B
#define VIXEN_UI_KEY_PAGE_UP   0xF72C
#define VIXEN_UI_KEY_PAGE_DOWN 0xF72D

#define VIXEN_WINDOW_START_HIDDEN 0x80uLL
#define VIXEN_WINDOW_KIND_MASK    0x7FuLL

// --- Dynamic Wayland + XKB function tables ---

typedef struct WlApi {
    void *lib;
    bool  ok;

    struct wl_display *(*display_connect)(const char *name);
    void (*display_disconnect)(struct wl_display *display);
    int (*display_get_fd)(struct wl_display *display);
    int (*display_flush)(struct wl_display *display);
    int (*display_roundtrip)(struct wl_display *display);
    int (*display_dispatch_pending)(struct wl_display *display);
    int (*display_prepare_read)(struct wl_display *display);
    void (*display_cancel_read)(struct wl_display *display);
    int (*display_read_events)(struct wl_display *display);
    int (*display_get_error)(struct wl_display *display);

    struct wl_proxy *(*proxy_marshal_flags)(
        struct wl_proxy *proxy, uint32_t opcode,
        const struct wl_interface *interface, uint32_t version, uint32_t flags, ...
    );
    int (*proxy_add_listener)(struct wl_proxy *proxy, void (**impl)(void), void *data);
    void (*proxy_destroy)(struct wl_proxy *proxy);
    uint32_t (*proxy_get_version)(struct wl_proxy *proxy);

    const struct wl_interface *registry_iface;
    const struct wl_interface *compositor_iface;
    const struct wl_interface *shm_iface;
    const struct wl_interface *shm_pool_iface;
    const struct wl_interface *buffer_iface;
    const struct wl_interface *surface_iface;
    const struct wl_interface *seat_iface;
    const struct wl_interface *pointer_iface;
    const struct wl_interface *keyboard_iface;
    const struct wl_interface *output_iface;
} WlApi;

typedef struct XkbApi {
    void *lib;
    bool  ok;

    struct xkb_context *(*context_new)(uint32_t flags);
    void (*context_unref)(struct xkb_context *ctx);
    struct xkb_keymap *(*keymap_new_from_string)(
        struct xkb_context *ctx, const char *str, uint32_t fmt, uint32_t flags
    );
    void (*keymap_unref)(struct xkb_keymap *map);
    int (*keymap_key_repeats)(struct xkb_keymap *map, uint32_t key);
    struct xkb_state *(*state_new)(struct xkb_keymap *map);
    void (*state_unref)(struct xkb_state *st);
    uint32_t (*state_update_mask)(
        struct xkb_state *st, uint32_t dep, uint32_t lat, uint32_t lock,
        uint32_t dep_l, uint32_t lat_l, uint32_t lock_l
    );
    int (*state_mod_name_is_active)(struct xkb_state *st, const char *name, uint32_t type);
    uint32_t (*state_key_get_one_sym)(struct xkb_state *st, uint32_t key);
    uint32_t (*state_key_get_utf32)(struct xkb_state *st, uint32_t key);
    uint32_t (*keysym_to_utf32)(uint32_t sym);
} XkbApi;

static WlApi          g_wl;
static XkbApi         g_xkb;
static pthread_once_t g_load_once = PTHREAD_ONCE_INIT;

// --- Static xdg-shell + xdg-decoration interface descriptors (official wire signatures) ---

static const struct wl_interface vixen_xdg_positioner_interface;
static const struct wl_interface vixen_xdg_surface_interface;
static const struct wl_interface vixen_xdg_toplevel_interface;
static const struct wl_interface vixen_xdg_popup_interface;
static const struct wl_interface vixen_zxdg_toplevel_decoration_v1_interface;

// Populated once in load_libs_once() with pointers to libwayland-client.so.0's core interfaces.
static const struct wl_interface *vixen_xdg_shell_types[26] = {
    NULL,
    NULL,
    NULL,
    NULL,
    &vixen_xdg_positioner_interface,
    &vixen_xdg_surface_interface,
    NULL, // [6] -> wl_surface_interface
    &vixen_xdg_toplevel_interface,
    &vixen_xdg_popup_interface,
    &vixen_xdg_surface_interface,
    &vixen_xdg_positioner_interface,
    &vixen_xdg_toplevel_interface,
    NULL, // [12] -> wl_seat_interface
    NULL,
    NULL,
    NULL,
    NULL, // [16] -> wl_seat_interface
    NULL,
    NULL, // [18] -> wl_seat_interface
    NULL,
    NULL,
    NULL, // [21] -> wl_output_interface
    NULL, // [22] -> wl_seat_interface
    NULL,
    &vixen_xdg_positioner_interface,
    NULL,
};

static const struct wl_message vixen_xdg_wm_base_requests[] = {
    { "destroy", "", vixen_xdg_shell_types + 0 },
    { "create_positioner", "n", vixen_xdg_shell_types + 4 },
    { "get_xdg_surface", "no", vixen_xdg_shell_types + 5 },
    { "pong", "u", vixen_xdg_shell_types + 0 },
};

static const struct wl_message vixen_xdg_wm_base_events[] = {
    { "ping", "u", vixen_xdg_shell_types + 0 },
};

static const struct wl_interface vixen_xdg_wm_base_interface = {
    "xdg_wm_base", 7,
    4, vixen_xdg_wm_base_requests,
    1, vixen_xdg_wm_base_events,
};

static const struct wl_message vixen_xdg_positioner_requests[] = {
    { "destroy", "", vixen_xdg_shell_types + 0 },
    { "set_size", "ii", vixen_xdg_shell_types + 0 },
    { "set_anchor_rect", "iiii", vixen_xdg_shell_types + 0 },
    { "set_anchor", "u", vixen_xdg_shell_types + 0 },
    { "set_gravity", "u", vixen_xdg_shell_types + 0 },
    { "set_constraint_adjustment", "u", vixen_xdg_shell_types + 0 },
    { "set_offset", "ii", vixen_xdg_shell_types + 0 },
    { "set_reactive", "3", vixen_xdg_shell_types + 0 },
    { "set_parent_size", "3ii", vixen_xdg_shell_types + 0 },
    { "set_parent_configure", "3u", vixen_xdg_shell_types + 0 },
};

static const struct wl_interface vixen_xdg_positioner_interface = {
    "xdg_positioner", 7,
    10, vixen_xdg_positioner_requests,
    0, NULL,
};

static const struct wl_message vixen_xdg_surface_requests[] = {
    { "destroy", "", vixen_xdg_shell_types + 0 },
    { "get_toplevel", "n", vixen_xdg_shell_types + 7 },
    { "get_popup", "n?oo", vixen_xdg_shell_types + 8 },
    { "set_window_geometry", "iiii", vixen_xdg_shell_types + 0 },
    { "ack_configure", "u", vixen_xdg_shell_types + 0 },
};

static const struct wl_message vixen_xdg_surface_events[] = {
    { "configure", "u", vixen_xdg_shell_types + 0 },
};

static const struct wl_interface vixen_xdg_surface_interface = {
    "xdg_surface", 7,
    5, vixen_xdg_surface_requests,
    1, vixen_xdg_surface_events,
};

static const struct wl_message vixen_xdg_toplevel_requests[] = {
    { "destroy", "", vixen_xdg_shell_types + 0 },
    { "set_parent", "?o", vixen_xdg_shell_types + 11 },
    { "set_title", "s", vixen_xdg_shell_types + 0 },
    { "set_app_id", "s", vixen_xdg_shell_types + 0 },
    { "show_window_menu", "ouii", vixen_xdg_shell_types + 12 },
    { "move", "ou", vixen_xdg_shell_types + 16 },
    { "resize", "ouu", vixen_xdg_shell_types + 18 },
    { "set_max_size", "ii", vixen_xdg_shell_types + 0 },
    { "set_min_size", "ii", vixen_xdg_shell_types + 0 },
    { "set_maximized", "", vixen_xdg_shell_types + 0 },
    { "unset_maximized", "", vixen_xdg_shell_types + 0 },
    { "set_fullscreen", "?o", vixen_xdg_shell_types + 21 },
    { "unset_fullscreen", "", vixen_xdg_shell_types + 0 },
    { "set_minimized", "", vixen_xdg_shell_types + 0 },
};

static const struct wl_message vixen_xdg_toplevel_events[] = {
    { "configure", "iia", vixen_xdg_shell_types + 0 },
    { "close", "", vixen_xdg_shell_types + 0 },
    { "configure_bounds", "4ii", vixen_xdg_shell_types + 0 },
    { "wm_capabilities", "5a", vixen_xdg_shell_types + 0 },
};

static const struct wl_interface vixen_xdg_toplevel_interface = {
    "xdg_toplevel", 7,
    14, vixen_xdg_toplevel_requests,
    4, vixen_xdg_toplevel_events,
};

static const struct wl_message vixen_xdg_popup_requests[] = {
    { "destroy", "", vixen_xdg_shell_types + 0 },
    { "grab", "ou", vixen_xdg_shell_types + 22 },
    { "reposition", "3ou", vixen_xdg_shell_types + 24 },
};

static const struct wl_message vixen_xdg_popup_events[] = {
    { "configure", "iiii", vixen_xdg_shell_types + 0 },
    { "popup_done", "", vixen_xdg_shell_types + 0 },
    { "repositioned", "3u", vixen_xdg_shell_types + 0 },
};

static const struct wl_interface vixen_xdg_popup_interface = {
    "xdg_popup", 7,
    3, vixen_xdg_popup_requests,
    3, vixen_xdg_popup_events,
};

static const struct wl_interface *vixen_xdg_deco_types[3] = {
    NULL,
    &vixen_zxdg_toplevel_decoration_v1_interface,
    &vixen_xdg_toplevel_interface,
};

static const struct wl_message vixen_zxdg_deco_mgr_requests[] = {
    { "destroy", "", vixen_xdg_deco_types + 0 },
    { "get_toplevel_decoration", "no", vixen_xdg_deco_types + 1 },
};

static const struct wl_interface vixen_zxdg_decoration_manager_v1_interface = {
    "zxdg_decoration_manager_v1", 1,
    2, vixen_zxdg_deco_mgr_requests,
    0, NULL,
};

static const struct wl_message vixen_zxdg_toplevel_deco_requests[] = {
    { "destroy", "", vixen_xdg_deco_types + 0 },
    { "set_mode", "u", vixen_xdg_deco_types + 0 },
    { "unset_mode", "", vixen_xdg_deco_types + 0 },
};

static const struct wl_message vixen_zxdg_toplevel_deco_events[] = {
    { "configure", "u", vixen_xdg_deco_types + 0 },
};

static const struct wl_interface vixen_zxdg_toplevel_decoration_v1_interface = {
    "zxdg_toplevel_decoration_v1", 1,
    3, vixen_zxdg_toplevel_deco_requests,
    1, vixen_zxdg_toplevel_deco_events,
};

static bool load_wl_symbols(void *lib) {
    void *p = NULL;
#define REQ_FN(field, sym) \
    do { p = dlsym(lib, sym); if (!p) return false; memcpy(&g_wl.field, &p, sizeof(g_wl.field)); } while (0)
#define REQ_DATA(field, sym) \
    do { p = dlsym(lib, sym); if (!p) return false; g_wl.field = (const struct wl_interface *)p; } while (0)

    REQ_FN(display_connect, "wl_display_connect");
    REQ_FN(display_disconnect, "wl_display_disconnect");
    REQ_FN(display_get_fd, "wl_display_get_fd");
    REQ_FN(display_flush, "wl_display_flush");
    REQ_FN(display_roundtrip, "wl_display_roundtrip");
    REQ_FN(display_dispatch_pending, "wl_display_dispatch_pending");
    REQ_FN(display_prepare_read, "wl_display_prepare_read");
    REQ_FN(display_cancel_read, "wl_display_cancel_read");
    REQ_FN(display_read_events, "wl_display_read_events");
    REQ_FN(display_get_error, "wl_display_get_error");
    REQ_FN(proxy_marshal_flags, "wl_proxy_marshal_flags");
    REQ_FN(proxy_add_listener, "wl_proxy_add_listener");
    REQ_FN(proxy_destroy, "wl_proxy_destroy");
    REQ_FN(proxy_get_version, "wl_proxy_get_version");

    REQ_DATA(registry_iface, "wl_registry_interface");
    REQ_DATA(compositor_iface, "wl_compositor_interface");
    REQ_DATA(shm_iface, "wl_shm_interface");
    REQ_DATA(shm_pool_iface, "wl_shm_pool_interface");
    REQ_DATA(buffer_iface, "wl_buffer_interface");
    REQ_DATA(surface_iface, "wl_surface_interface");
    REQ_DATA(seat_iface, "wl_seat_interface");
    REQ_DATA(pointer_iface, "wl_pointer_interface");
    REQ_DATA(keyboard_iface, "wl_keyboard_interface");
    REQ_DATA(output_iface, "wl_output_interface");

#undef REQ_FN
#undef REQ_DATA
    return true;
}

static bool load_xkb_symbols(void *lib) {
    void *p = NULL;
#define REQ_FN(field, sym) \
    do { p = dlsym(lib, sym); if (!p) return false; memcpy(&g_xkb.field, &p, sizeof(g_xkb.field)); } while (0)

    REQ_FN(context_new, "xkb_context_new");
    REQ_FN(context_unref, "xkb_context_unref");
    REQ_FN(keymap_new_from_string, "xkb_keymap_new_from_string");
    REQ_FN(keymap_unref, "xkb_keymap_unref");
    REQ_FN(keymap_key_repeats, "xkb_keymap_key_repeats");
    REQ_FN(state_new, "xkb_state_new");
    REQ_FN(state_unref, "xkb_state_unref");
    REQ_FN(state_update_mask, "xkb_state_update_mask");
    REQ_FN(state_mod_name_is_active, "xkb_state_mod_name_is_active");
    REQ_FN(state_key_get_one_sym, "xkb_state_key_get_one_sym");
    REQ_FN(state_key_get_utf32, "xkb_state_key_get_utf32");
    REQ_FN(keysym_to_utf32, "xkb_keysym_to_utf32");

#undef REQ_FN
    return true;
}

static void load_libs_once(void) {
    void *wl = dlopen("libwayland-client.so.0", RTLD_LAZY | RTLD_LOCAL);
    if (!wl) wl = dlopen("libwayland-client.so", RTLD_LAZY | RTLD_LOCAL);
    if (wl && load_wl_symbols(wl)) {
        g_wl.lib = wl;
        g_wl.ok = true;
        vixen_xdg_shell_types[6] = g_wl.surface_iface;
        vixen_xdg_shell_types[12] = g_wl.seat_iface;
        vixen_xdg_shell_types[16] = g_wl.seat_iface;
        vixen_xdg_shell_types[18] = g_wl.seat_iface;
        vixen_xdg_shell_types[21] = g_wl.output_iface;
        vixen_xdg_shell_types[22] = g_wl.seat_iface;
    } else if (wl) {
        dlclose(wl);
    }

    void *xkb = dlopen("libxkbcommon.so.0", RTLD_LAZY | RTLD_LOCAL);
    if (!xkb) xkb = dlopen("libxkbcommon.so", RTLD_LAZY | RTLD_LOCAL);
    if (xkb && load_xkb_symbols(xkb)) {
        g_xkb.lib = xkb;
        g_xkb.ok = true;
    } else if (xkb) {
        dlclose(xkb);
    }
}

// --- Window state & triple-buffered wl_shm slots ---

#define VIXEN_MAX_WINDOWS 16u
#define VIXEN_INBOX_CAP   256u
#define VIXEN_SHM_SLOTS   3u
#define VIXEN_CLIP_MAX    (4u * 1024u * 1024u)

typedef struct WlShmSlot {
    struct wl_buffer *buf;
    uint8_t          *data;
    size_t            size;
    uint32_t          w;
    uint32_t          h;
    bool              busy;
} WlShmSlot;

typedef struct WlWindow {
    struct wl_display                  *dpy;
    struct wl_registry                 *reg;
    struct wl_compositor               *comp;
    uint32_t                            comp_ver;
    struct wl_shm                      *shm;
    struct wl_surface                  *surf;
    struct xdg_wm_base                 *xdg_base;
    struct xdg_surface                 *xdg_surf;
    struct xdg_toplevel                *xdg_top;
    struct zxdg_decoration_manager_v1  *deco_mgr;
    struct zxdg_toplevel_decoration_v1 *deco;
    struct wl_seat                     *seat;
    uint32_t                            seat_ver;
    struct wl_pointer                  *ptr;
    struct wl_keyboard                 *kbd;
    struct wl_output                   *out;

    struct xkb_context *xkb_ctx;
    struct xkb_keymap  *xkb_map;
    struct xkb_state   *xkb_st;

    WlShmSlot slots[VIXEN_SHM_SLOTS];

    uint32_t w_pt;
    uint32_t h_pt;
    uint32_t saved_w_pt;
    uint32_t saved_h_pt;
    int32_t  pending_w;
    int32_t  pending_h;
    bool     pending_max;
    bool     maximized;
    bool     pending_full;
    bool     fullscreen;
    bool     has_ssd;
    bool     configured;
    bool     focused;
    bool     dead;
    bool     is_panel;
    bool     visible;

    double   ptr_x;
    double   ptr_y;
    uint32_t last_ptr_button_serial;
    uint64_t last_title_click_ns;
    bool     axis_fine;
    uint32_t cur_mods;

    int32_t  rep_rate;
    int32_t  rep_delay_ms;
    bool     rep_active;
    uint32_t rep_key;
    uint64_t rep_next_ns;

    int32_t  out_x;
    int32_t  out_y;
    int32_t  out_w_px;
    int32_t  out_h_px;
    int32_t  out_scale;
    bool     has_output;

    char     title[256];

    pthread_mutex_t inbox_mu;
    VixenHostEvent  inbox[VIXEN_INBOX_CAP];
    uint32_t        head;
    uint32_t        tail;
    int             wake_fds[2];

    uint8_t *clip_buf;
    size_t   clip_len;
} WlWindow;

static pthread_mutex_t g_table_mu = PTHREAD_MUTEX_INITIALIZER;
static WlWindow       *g_windows[VIXEN_MAX_WINDOWS];
static uint32_t        g_gens[VIXEN_MAX_WINDOWS];

static uint64_t mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000uLL + (uint64_t)ts.tv_nsec;
}

static int32_t clamp_fp16(double v) {
    if (!isfinite(v)) return 0;
    double s = v * 16.0;
    if (s < -160000000.0) return -160000000;
    if (s > 160000000.0) return 160000000;
    return (int32_t)llround(s);
}

static void push_event(WlWindow *w, VixenHostEvent ev) {
    if (!w) return;
    pthread_mutex_lock(&w->inbox_mu);
    if (w->head != w->tail) {
        uint32_t last = (w->tail + VIXEN_INBOX_CAP - 1u) % VIXEN_INBOX_CAP;
        VixenHostEvent *prev = &w->inbox[last];
        if ((ev.kind == VIXEN_EV_MOVE || ev.kind == VIXEN_EV_RESIZE) &&
            prev->kind == ev.kind && prev->mods == ev.mods) {
            prev->a = ev.a;
            prev->b = ev.b;
            prev->t_ns = ev.t_ns;
            pthread_mutex_unlock(&w->inbox_mu);
            return;
        }
    }
    uint32_t next = (w->tail + 1u) % VIXEN_INBOX_CAP;
    if (next == w->head) {
        // Drop oldest non-quit event if ring is saturated.
        if (w->inbox[w->head].kind != VIXEN_EV_QUIT) {
            w->head = (w->head + 1u) % VIXEN_INBOX_CAP;
        } else {
            pthread_mutex_unlock(&w->inbox_mu);
            return;
        }
    }
    w->inbox[w->tail] = ev;
    w->tail = next;
    pthread_mutex_unlock(&w->inbox_mu);
}

static void signal_wake(WlWindow *w) {
    if (!w || w->wake_fds[1] < 0) return;
    uint8_t b = 1u;
    ssize_t r = write(w->wake_fds[1], &b, 1u);
    (void)r;
}

static void drain_wake(WlWindow *w) {
    if (!w || w->wake_fds[0] < 0) return;
    uint8_t buf[64];
    while (read(w->wake_fds[0], buf, sizeof(buf)) > 0) {}
}

// --- Wayland protocol marshal wrappers ---

static struct wl_registry *wl_get_registry(struct wl_display *dpy) {
    return (struct wl_registry *)g_wl.proxy_marshal_flags(
        (struct wl_proxy *)dpy,
        VIXEN_WL_DISPLAY_GET_REGISTRY,
        g_wl.registry_iface,
        g_wl.proxy_get_version((struct wl_proxy *)dpy),
        0u,
        NULL
    );
}

static void *wl_reg_bind(struct wl_registry *reg, uint32_t name, const struct wl_interface *iface, uint32_t ver) {
    return (void *)g_wl.proxy_marshal_flags(
        (struct wl_proxy *)reg,
        VIXEN_WL_REGISTRY_BIND,
        iface,
        ver,
        0u,
        name,
        iface->name,
        ver,
        NULL
    );
}

static struct wl_surface *wl_comp_create_surface(struct wl_compositor *comp) {
    return (struct wl_surface *)g_wl.proxy_marshal_flags(
        (struct wl_proxy *)comp,
        VIXEN_WL_COMPOSITOR_CREATE_SURFACE,
        g_wl.surface_iface,
        g_wl.proxy_get_version((struct wl_proxy *)comp),
        0u,
        NULL
    );
}

static struct wl_shm_pool *wl_shm_make_pool(struct wl_shm *shm, int32_t fd, int32_t size) {
    return (struct wl_shm_pool *)g_wl.proxy_marshal_flags(
        (struct wl_proxy *)shm,
        VIXEN_WL_SHM_CREATE_POOL,
        g_wl.shm_pool_iface,
        g_wl.proxy_get_version((struct wl_proxy *)shm),
        0u,
        NULL,
        fd,
        size
    );
}

static struct wl_buffer *wl_pool_make_buffer(
    struct wl_shm_pool *pool, int32_t off, int32_t w, int32_t h, int32_t stride, uint32_t fmt
) {
    return (struct wl_buffer *)g_wl.proxy_marshal_flags(
        (struct wl_proxy *)pool,
        VIXEN_WL_SHM_POOL_CREATE_BUFFER,
        g_wl.buffer_iface,
        g_wl.proxy_get_version((struct wl_proxy *)pool),
        0u,
        NULL,
        off,
        w,
        h,
        stride,
        fmt
    );
}

static void wl_pool_destroy(struct wl_shm_pool *pool) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)pool,
        VIXEN_WL_SHM_POOL_DESTROY,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)pool),
        VIXEN_WL_MARSHAL_FLAG_DESTROY
    );
}

static void wl_buf_destroy(struct wl_buffer *buf) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)buf,
        VIXEN_WL_BUFFER_DESTROY,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)buf),
        VIXEN_WL_MARSHAL_FLAG_DESTROY
    );
}

static void wl_surf_attach(struct wl_surface *surf, struct wl_buffer *buf, int32_t x, int32_t y) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)surf,
        VIXEN_WL_SURFACE_ATTACH,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)surf),
        0u,
        buf,
        x,
        y
    );
}

static void wl_surf_damage(struct wl_surface *surf, int32_t x, int32_t y, int32_t w, int32_t h) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)surf,
        VIXEN_WL_SURFACE_DAMAGE,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)surf),
        0u,
        x,
        y,
        w,
        h
    );
}

static void wl_surf_damage_buffer(struct wl_surface *surf, int32_t x, int32_t y, int32_t w, int32_t h) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)surf,
        VIXEN_WL_SURFACE_DAMAGE_BUFFER,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)surf),
        0u,
        x,
        y,
        w,
        h
    );
}

static void wl_surf_commit(struct wl_surface *surf) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)surf,
        VIXEN_WL_SURFACE_COMMIT,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)surf),
        0u
    );
}

static void wl_surf_destroy(struct wl_surface *surf) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)surf,
        VIXEN_WL_SURFACE_DESTROY,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)surf),
        VIXEN_WL_MARSHAL_FLAG_DESTROY
    );
}

static struct wl_pointer *wl_seat_make_pointer(struct wl_seat *seat) {
    return (struct wl_pointer *)g_wl.proxy_marshal_flags(
        (struct wl_proxy *)seat,
        VIXEN_WL_SEAT_GET_POINTER,
        g_wl.pointer_iface,
        g_wl.proxy_get_version((struct wl_proxy *)seat),
        0u,
        NULL
    );
}

static struct wl_keyboard *wl_seat_make_keyboard(struct wl_seat *seat) {
    return (struct wl_keyboard *)g_wl.proxy_marshal_flags(
        (struct wl_proxy *)seat,
        VIXEN_WL_SEAT_GET_KEYBOARD,
        g_wl.keyboard_iface,
        g_wl.proxy_get_version((struct wl_proxy *)seat),
        0u,
        NULL
    );
}

static struct xdg_surface *xdg_base_get_surf(struct xdg_wm_base *base, struct wl_surface *surf) {
    return (struct xdg_surface *)g_wl.proxy_marshal_flags(
        (struct wl_proxy *)base,
        VIXEN_XDG_WM_BASE_GET_XDG_SURFACE,
        &vixen_xdg_surface_interface,
        g_wl.proxy_get_version((struct wl_proxy *)base),
        0u,
        NULL,
        surf
    );
}

static void xdg_base_pong(struct xdg_wm_base *base, uint32_t serial) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)base,
        VIXEN_XDG_WM_BASE_PONG,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)base),
        0u,
        serial
    );
}

static void xdg_base_destroy(struct xdg_wm_base *base) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)base,
        VIXEN_XDG_WM_BASE_DESTROY,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)base),
        VIXEN_WL_MARSHAL_FLAG_DESTROY
    );
}

static struct xdg_toplevel *xdg_surf_get_toplevel(struct xdg_surface *xs) {
    return (struct xdg_toplevel *)g_wl.proxy_marshal_flags(
        (struct wl_proxy *)xs,
        VIXEN_XDG_SURFACE_GET_TOPLEVEL,
        &vixen_xdg_toplevel_interface,
        g_wl.proxy_get_version((struct wl_proxy *)xs),
        0u,
        NULL
    );
}

static void xdg_surf_ack_configure(struct xdg_surface *xs, uint32_t serial) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)xs,
        VIXEN_XDG_SURFACE_ACK_CONFIGURE,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)xs),
        0u,
        serial
    );
}

static void xdg_surf_destroy(struct xdg_surface *xs) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)xs,
        VIXEN_XDG_SURFACE_DESTROY,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)xs),
        VIXEN_WL_MARSHAL_FLAG_DESTROY
    );
}

static void xdg_top_set_title(struct xdg_toplevel *top, const char *title) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)top,
        VIXEN_XDG_TOPLEVEL_SET_TITLE,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)top),
        0u,
        title
    );
}

static void xdg_top_set_app_id(struct xdg_toplevel *top, const char *app_id) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)top,
        VIXEN_XDG_TOPLEVEL_SET_APP_ID,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)top),
        0u,
        app_id
    );
}

static void xdg_top_move(struct xdg_toplevel *top, struct wl_seat *seat, uint32_t serial) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)top,
        VIXEN_XDG_TOPLEVEL_MOVE,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)top),
        0u,
        seat,
        serial
    );
}

static void xdg_top_resize(struct xdg_toplevel *top, struct wl_seat *seat, uint32_t serial, uint32_t edges) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)top,
        VIXEN_XDG_TOPLEVEL_RESIZE,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)top),
        0u,
        seat,
        serial,
        edges
    );
}

static void xdg_top_set_min_size(struct xdg_toplevel *top, int32_t mw, int32_t mh) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)top,
        VIXEN_XDG_TOPLEVEL_SET_MIN_SIZE,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)top),
        0u,
        mw,
        mh
    );
}

static void xdg_top_set_maximized(struct xdg_toplevel *top) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)top,
        VIXEN_XDG_TOPLEVEL_SET_MAXIMIZED,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)top),
        0u
    );
}

static void xdg_top_unset_maximized(struct xdg_toplevel *top) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)top,
        VIXEN_XDG_TOPLEVEL_UNSET_MAXIMIZED,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)top),
        0u
    );
}

static void xdg_top_set_fullscreen(struct xdg_toplevel *top) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)top,
        VIXEN_XDG_TOPLEVEL_SET_FULLSCREEN,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)top),
        0u,
        NULL
    );
}

static void xdg_top_unset_fullscreen(struct xdg_toplevel *top) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)top,
        VIXEN_XDG_TOPLEVEL_UNSET_FULLSCREEN,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)top),
        0u
    );
}

static void xdg_top_set_minimized(struct xdg_toplevel *top) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)top,
        VIXEN_XDG_TOPLEVEL_SET_MINIMIZED,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)top),
        0u
    );
}

static void xdg_top_destroy(struct xdg_toplevel *top) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)top,
        VIXEN_XDG_TOPLEVEL_DESTROY,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)top),
        VIXEN_WL_MARSHAL_FLAG_DESTROY
    );
}

static struct zxdg_toplevel_decoration_v1 *zxdg_mgr_get_deco(
    struct zxdg_decoration_manager_v1 *mgr, struct xdg_toplevel *top
) {
    return (struct zxdg_toplevel_decoration_v1 *)g_wl.proxy_marshal_flags(
        (struct wl_proxy *)mgr,
        VIXEN_ZXDG_DECO_MGR_GET_DECO,
        &vixen_zxdg_toplevel_decoration_v1_interface,
        g_wl.proxy_get_version((struct wl_proxy *)mgr),
        0u,
        NULL,
        top
    );
}

static void zxdg_deco_set_mode(struct zxdg_toplevel_decoration_v1 *deco, uint32_t mode) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)deco,
        VIXEN_ZXDG_TOPLEVEL_DECO_SET_MODE,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)deco),
        0u,
        mode
    );
}

static void zxdg_deco_destroy(struct zxdg_toplevel_decoration_v1 *deco) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)deco,
        VIXEN_ZXDG_TOPLEVEL_DECO_DESTROY,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)deco),
        VIXEN_WL_MARSHAL_FLAG_DESTROY
    );
}

static void zxdg_mgr_destroy(struct zxdg_decoration_manager_v1 *mgr) {
    g_wl.proxy_marshal_flags(
        (struct wl_proxy *)mgr,
        VIXEN_ZXDG_DECO_MGR_DESTROY,
        NULL,
        g_wl.proxy_get_version((struct wl_proxy *)mgr),
        VIXEN_WL_MARSHAL_FLAG_DESTROY
    );
}

// --- XKB key decoding (matches ui_host_abi.h & shell_linux.c) ---

static int32_t named_key_code(uint32_t sym) {
    switch (sym) {
        case VIXEN_XKB_KEY_Tab:
        case VIXEN_XKB_KEY_ISO_Left_Tab: return VIXEN_UI_KEY_TAB;
        case VIXEN_XKB_KEY_Return:
        case VIXEN_XKB_KEY_KP_Enter:     return VIXEN_UI_KEY_ENTER;
        case VIXEN_XKB_KEY_Escape:       return VIXEN_UI_KEY_ESCAPE;
        case VIXEN_XKB_KEY_BackSpace:    return VIXEN_UI_KEY_BACKSPACE;
        case VIXEN_XKB_KEY_space:        return VIXEN_UI_KEY_SPACE;
        case VIXEN_XKB_KEY_Up:           return VIXEN_UI_KEY_UP;
        case VIXEN_XKB_KEY_Down:         return VIXEN_UI_KEY_DOWN;
        case VIXEN_XKB_KEY_Left:         return VIXEN_UI_KEY_LEFT;
        case VIXEN_XKB_KEY_Right:        return VIXEN_UI_KEY_RIGHT;
        case VIXEN_XKB_KEY_F1:           return VIXEN_UI_KEY_F1;
        case VIXEN_XKB_KEY_F2:           return VIXEN_UI_KEY_F2;
        case VIXEN_XKB_KEY_F3:           return VIXEN_UI_KEY_F3;
        case VIXEN_XKB_KEY_F4:           return VIXEN_UI_KEY_F4;
        case VIXEN_XKB_KEY_F5:           return VIXEN_UI_KEY_F5;
        case VIXEN_XKB_KEY_F6:           return VIXEN_UI_KEY_F6;
        case VIXEN_XKB_KEY_F7:           return VIXEN_UI_KEY_F7;
        case VIXEN_XKB_KEY_F8:           return VIXEN_UI_KEY_F8;
        case VIXEN_XKB_KEY_F9:           return VIXEN_UI_KEY_F9;
        case VIXEN_XKB_KEY_F10:          return VIXEN_UI_KEY_F10;
        case VIXEN_XKB_KEY_F11:          return VIXEN_UI_KEY_F11;
        case VIXEN_XKB_KEY_F12:          return VIXEN_UI_KEY_F12;
        case VIXEN_XKB_KEY_Delete:
        case VIXEN_XKB_KEY_KP_Delete:    return VIXEN_UI_KEY_DELETE;
        case VIXEN_XKB_KEY_Home:
        case VIXEN_XKB_KEY_KP_Home:      return VIXEN_UI_KEY_HOME;
        case VIXEN_XKB_KEY_End:
        case VIXEN_XKB_KEY_KP_End:       return VIXEN_UI_KEY_END;
        case VIXEN_XKB_KEY_Page_Up:
        case VIXEN_XKB_KEY_KP_Page_Up:   return VIXEN_UI_KEY_PAGE_UP;
        case VIXEN_XKB_KEY_Page_Down:
        case VIXEN_XKB_KEY_KP_Page_Down: return VIXEN_UI_KEY_PAGE_DOWN;
        default:                         return 0;
    }
}

static uint32_t read_xkb_mods(struct xkb_state *st) {
    if (!g_xkb.ok || !st) return 0u;
    uint32_t m = 0u;
    if (g_xkb.state_mod_name_is_active(st, "Control", VIXEN_XKB_STATE_MODS_EFFECTIVE) > 0) m |= VIXEN_MOD_CMD;
    if (g_xkb.state_mod_name_is_active(st, "Shift", VIXEN_XKB_STATE_MODS_EFFECTIVE) > 0)   m |= VIXEN_MOD_SHIFT;
    if (g_xkb.state_mod_name_is_active(st, "Mod1", VIXEN_XKB_STATE_MODS_EFFECTIVE) > 0)    m |= VIXEN_MOD_ALT;
    if (g_xkb.state_mod_name_is_active(st, "Mod4", VIXEN_XKB_STATE_MODS_EFFECTIVE) > 0)    m |= VIXEN_MOD_SUPER;
    return m;
}

static void emit_xkb_key(WlWindow *w, uint32_t kc, bool is_repeat) {
    if (!w || !g_xkb.ok || !w->xkb_st) return;
    uint32_t sym = g_xkb.state_key_get_one_sym(w->xkb_st, kc);
    uint32_t text_ch = g_xkb.state_key_get_utf32(w->xkb_st, kc);
    uint32_t mods = read_xkb_mods(w->xkb_st);
    w->cur_mods = mods;
    uint32_t ev_mods = is_repeat ? (mods | VIXEN_MOD_REPEAT) : mods;
    uint64_t ts = mono_ns();
    int32_t named = named_key_code(sym);

    if ((mods & VIXEN_MOD_CMD) != 0u && (mods & VIXEN_MOD_SUPER) == 0u &&
        (sym == VIXEN_XKB_KEY_q || sym == VIXEN_XKB_KEY_Q)) {
        push_event(w, (VixenHostEvent){ .kind = VIXEN_EV_QUIT, .mods = 1u, .t_ns = ts });
        return;
    }
    if ((sym == VIXEN_XKB_KEY_F11 && mods == 0u) ||
        ((mods & (VIXEN_MOD_CMD | VIXEN_MOD_SUPER)) == (VIXEN_MOD_CMD | VIXEN_MOD_SUPER) &&
         (sym == VIXEN_XKB_KEY_f || sym == VIXEN_XKB_KEY_F))) {
        if (w->xdg_top && w->dpy) {
            if (w->fullscreen) xdg_top_unset_fullscreen(w->xdg_top);
            else xdg_top_set_fullscreen(w->xdg_top);
            (void)g_wl.display_flush(w->dpy);
        }
        return;
    }
    if (named != 0) {
        push_event(w, (VixenHostEvent){ .kind = VIXEN_EV_KEY, .mods = ev_mods, .a = named, .t_ns = ts });
        return;
    }
    if ((mods & (VIXEN_MOD_CMD | VIXEN_MOD_ALT | VIXEN_MOD_SUPER)) != 0u) {
        uint32_t ch = g_xkb.keysym_to_utf32(sym);
        if (ch >= 'A' && ch <= 'Z') ch += 32u;
        if (ch >= 32u && ch < 0xF700u) {
            push_event(w, (VixenHostEvent){ .kind = VIXEN_EV_KEY, .mods = ev_mods, .a = (int32_t)ch, .t_ns = ts });
        }
        return;
    }
    if (text_ch >= 32u && text_ch != 127u &&
        (text_ch < 0xD800u || text_ch > 0xDFFFu) &&
        (text_ch < 0xF700u || text_ch > 0xF8FFu) &&
        text_ch <= 0x10FFFFu) {
        push_event(w, (VixenHostEvent){ .kind = VIXEN_EV_TEXT, .mods = ev_mods, .b = (int32_t)text_ch, .t_ns = ts });
    }
}

// --- Wayland listeners ---

static void on_buffer_release(void *data, struct wl_buffer *buf) {
    (void)buf;
    WlShmSlot *slot = (WlShmSlot *)data;
    if (slot) slot->busy = false;
}
typedef struct {
    void (*release)(void *, struct wl_buffer *);
} VixenWlBufferListener;
static const VixenWlBufferListener g_buf_listener = { .release = on_buffer_release };

static void on_kbd_keymap(void *data, struct wl_keyboard *k, uint32_t fmt, int32_t fd, uint32_t size) {
    (void)k;
    WlWindow *w = (WlWindow *)data;
    if (!w || !g_xkb.ok) {
        if (fd >= 0) close(fd);
        return;
    }
    if (fmt == VIXEN_WL_KEYBOARD_KEYMAP_NONE) {
        if (w->xkb_st) { g_xkb.state_unref(w->xkb_st); w->xkb_st = NULL; }
        if (w->xkb_map) { g_xkb.keymap_unref(w->xkb_map); w->xkb_map = NULL; }
        if (fd >= 0) close(fd);
        return;
    }
    if (fmt == VIXEN_WL_KEYBOARD_KEYMAP_XKB_V1 && fd >= 0 && size > 0u && w->xkb_ctx) {
        struct stat st;
        if (fstat(fd, &st) == 0 && st.st_size > 0 && (uint64_t)st.st_size >= (uint64_t)size) {
            char *map_str = (char *)mmap(NULL, (size_t)size, PROT_READ, MAP_PRIVATE, fd, 0);
            if (map_str != MAP_FAILED) {
                struct xkb_keymap *km = NULL;
                if (memchr(map_str, '\0', (size_t)size) != NULL) {
                    km = g_xkb.keymap_new_from_string(
                        w->xkb_ctx, map_str, VIXEN_XKB_KEYMAP_FORMAT_TEXT_V1, VIXEN_XKB_KEYMAP_COMPILE_NO_FLAGS
                    );
                }
                munmap(map_str, (size_t)size);
                if (km) {
                    struct xkb_state *nst = g_xkb.state_new(km);
                    if (nst) {
                        if (w->xkb_st) g_xkb.state_unref(w->xkb_st);
                        if (w->xkb_map) g_xkb.keymap_unref(w->xkb_map);
                        w->xkb_map = km;
                        w->xkb_st = nst;
                    } else {
                        g_xkb.keymap_unref(km);
                    }
                }
            }
        }
    }
    if (fd >= 0) close(fd);
}

static void on_kbd_enter(void *data, struct wl_keyboard *k, uint32_t ser, struct wl_surface *sf, struct wl_array *keys) {
    (void)k; (void)ser; (void)sf; (void)keys;
    WlWindow *w = (WlWindow *)data;
    if (!w || w->focused) return;
    w->focused = true;
    push_event(w, (VixenHostEvent){ .kind = VIXEN_EV_FOCUS, .t_ns = mono_ns() });
}

static void on_kbd_leave(void *data, struct wl_keyboard *k, uint32_t ser, struct wl_surface *sf) {
    (void)k; (void)ser; (void)sf;
    WlWindow *w = (WlWindow *)data;
    if (!w) return;
    w->rep_active = false;
    if (!w->focused) return;
    w->focused = false;
    push_event(w, (VixenHostEvent){ .kind = VIXEN_EV_BLUR, .t_ns = mono_ns() });
}

static void on_kbd_key(void *data, struct wl_keyboard *k, uint32_t ser, uint32_t t, uint32_t key, uint32_t state) {
    (void)k; (void)ser; (void)t;
    WlWindow *w = (WlWindow *)data;
    if (!w) return;
    uint32_t kc = key + 8u;
    if (state == VIXEN_WL_KEYBOARD_KEY_PRESSED) {
        emit_xkb_key(w, kc, false);
        if (g_xkb.ok && w->xkb_map && w->rep_rate > 0 && g_xkb.keymap_key_repeats(w->xkb_map, kc)) {
            w->rep_active = true;
            w->rep_key = kc;
            w->rep_next_ns = mono_ns() + (uint64_t)w->rep_delay_ms * 1000000uLL;
        }
    } else if (w->rep_active && w->rep_key == kc) {
        w->rep_active = false;
    }
}

static void on_kbd_mods(
    void *data, struct wl_keyboard *k, uint32_t ser,
    uint32_t dep, uint32_t lat, uint32_t lock, uint32_t grp
) {
    (void)k; (void)ser;
    WlWindow *w = (WlWindow *)data;
    if (!w || !g_xkb.ok || !w->xkb_st) return;
    g_xkb.state_update_mask(w->xkb_st, dep, lat, lock, 0u, 0u, grp);
    w->cur_mods = read_xkb_mods(w->xkb_st);
    push_event(w, (VixenHostEvent){ .kind = VIXEN_EV_MODS, .mods = w->cur_mods, .t_ns = mono_ns() });
}

static void on_kbd_repeat(void *data, struct wl_keyboard *k, int32_t rate, int32_t delay) {
    (void)k;
    WlWindow *w = (WlWindow *)data;
    if (!w) return;
    if (rate <= 0) {
        w->rep_rate = 0;
        w->rep_active = false;
    } else {
        w->rep_rate = rate > 1000 ? 1000 : rate;
    }
    w->rep_delay_ms = delay > 0 ? delay : 400;
}

typedef struct {
    void (*keymap)(void *, struct wl_keyboard *, uint32_t, int32_t, uint32_t);
    void (*enter)(void *, struct wl_keyboard *, uint32_t, struct wl_surface *, struct wl_array *);
    void (*leave)(void *, struct wl_keyboard *, uint32_t, struct wl_surface *);
    void (*key)(void *, struct wl_keyboard *, uint32_t, uint32_t, uint32_t, uint32_t);
    void (*modifiers)(void *, struct wl_keyboard *, uint32_t, uint32_t, uint32_t, uint32_t, uint32_t);
    void (*repeat_info)(void *, struct wl_keyboard *, int32_t, int32_t);
} VixenWlKeyboardListener;

static const VixenWlKeyboardListener g_kbd_listener = {
    .keymap = on_kbd_keymap,
    .enter = on_kbd_enter,
    .leave = on_kbd_leave,
    .key = on_kbd_key,
    .modifiers = on_kbd_mods,
    .repeat_info = on_kbd_repeat,
};

static void on_ptr_enter(void *data, struct wl_pointer *p, uint32_t ser, struct wl_surface *sf, wl_fixed_t x, wl_fixed_t y) {
    (void)p; (void)ser; (void)sf;
    WlWindow *w = (WlWindow *)data;
    if (!w) return;
    w->ptr_x = vixen_wl_fixed_to_double(x);
    w->ptr_y = vixen_wl_fixed_to_double(y);
}

static void on_ptr_leave(void *data, struct wl_pointer *p, uint32_t ser, struct wl_surface *sf) {
    (void)data; (void)p; (void)ser; (void)sf;
}

static void on_ptr_motion(void *data, struct wl_pointer *p, uint32_t t, wl_fixed_t x, wl_fixed_t y) {
    (void)p; (void)t;
    WlWindow *w = (WlWindow *)data;
    if (!w) return;
    w->ptr_x = vixen_wl_fixed_to_double(x);
    w->ptr_y = vixen_wl_fixed_to_double(y);
    push_event(w, (VixenHostEvent){
        .kind = VIXEN_EV_MOVE,
        .mods = w->cur_mods,
        .a = clamp_fp16(w->ptr_x),
        .b = clamp_fp16(w->ptr_y),
        .t_ns = mono_ns(),
    });
}

static void on_ptr_button(void *data, struct wl_pointer *p, uint32_t ser, uint32_t t, uint32_t btn, uint32_t state) {
    (void)p; (void)t;
    WlWindow *w = (WlWindow *)data;
    if (!w) return;
    if (state == VIXEN_WL_POINTER_BTN_PRESSED) {
        w->last_ptr_button_serial = ser;
        if (btn == VIXEN_BTN_LEFT && !w->maximized && !w->fullscreen &&
            w->seat && w->xdg_top && w->w_pt > 0u && w->h_pt > 0u) {
            const double edge_px = 7.0;
            uint32_t edges = VIXEN_XDG_TOPLEVEL_RESIZE_EDGE_NONE;
            if (w->ptr_x < edge_px) {
                edges |= VIXEN_XDG_TOPLEVEL_RESIZE_EDGE_LEFT;
            } else if (w->ptr_x >= (double)w->w_pt - edge_px) {
                edges |= VIXEN_XDG_TOPLEVEL_RESIZE_EDGE_RIGHT;
            }
            if (w->ptr_y < edge_px) {
                edges |= VIXEN_XDG_TOPLEVEL_RESIZE_EDGE_TOP;
            } else if (w->ptr_y >= (double)w->h_pt - edge_px) {
                edges |= VIXEN_XDG_TOPLEVEL_RESIZE_EDGE_BOTTOM;
            }
            if (edges != VIXEN_XDG_TOPLEVEL_RESIZE_EDGE_NONE) {
                xdg_top_resize(w->xdg_top, w->seat, ser, edges);
                if (w->dpy) (void)g_wl.display_flush(w->dpy);
                return;
            }
        }
    }
    uint32_t btn_bits = 0u;
    if (btn == VIXEN_BTN_LEFT) btn_bits = 0u;
    else if (btn == VIXEN_BTN_RIGHT) btn_bits = (1u << 16);
    else if (btn == VIXEN_BTN_MIDDLE) btn_bits = (2u << 16);
    else return;
    push_event(w, (VixenHostEvent){
        .kind = (state == VIXEN_WL_POINTER_BTN_PRESSED) ? VIXEN_EV_DOWN : VIXEN_EV_UP,
        .mods = (w->cur_mods & 0xFFFFu) | btn_bits,
        .a = clamp_fp16(w->ptr_x),
        .b = clamp_fp16(w->ptr_y),
        .t_ns = mono_ns(),
    });
}

static void on_ptr_axis(void *data, struct wl_pointer *p, uint32_t t, uint32_t axis, wl_fixed_t val) {
    (void)p; (void)t;
    WlWindow *w = (WlWindow *)data;
    if (!w) return;
    double scale = w->axis_fine ? 1.0 : 2.4;
    double delta = -vixen_wl_fixed_to_double(val) * scale;
    if (axis == VIXEN_WL_POINTER_AXIS_VERTICAL) {
        push_event(w, (VixenHostEvent){
            .kind = VIXEN_EV_SCROLL,
            .mods = w->cur_mods,
            .a = 0,
            .b = clamp_fp16(delta),
            .t_ns = mono_ns(),
        });
    } else if (axis == VIXEN_WL_POINTER_AXIS_HORIZONTAL) {
        push_event(w, (VixenHostEvent){
            .kind = VIXEN_EV_SCROLL,
            .mods = w->cur_mods,
            .a = clamp_fp16(delta),
            .b = 0,
            .t_ns = mono_ns(),
        });
    }
}

static void on_ptr_frame(void *data, struct wl_pointer *p) { (void)data; (void)p; }
static void on_ptr_axis_source(void *data, struct wl_pointer *p, uint32_t src) {
    (void)p;
    WlWindow *w = (WlWindow *)data;
    if (!w) return;
    w->axis_fine = (src == VIXEN_WL_POINTER_AXIS_SRC_FINGER || src == VIXEN_WL_POINTER_AXIS_SRC_CONTINUOUS);
}
static void on_ptr_axis_stop(void *data, struct wl_pointer *p, uint32_t t, uint32_t axis) { (void)data; (void)p; (void)t; (void)axis; }
static void on_ptr_axis_discrete(void *data, struct wl_pointer *p, uint32_t axis, int32_t v) { (void)data; (void)p; (void)axis; (void)v; }
static void on_ptr_axis_value120(void *data, struct wl_pointer *p, uint32_t axis, int32_t v) { (void)data; (void)p; (void)axis; (void)v; }
static void on_ptr_axis_reldir(void *data, struct wl_pointer *p, uint32_t axis, uint32_t dir) { (void)data; (void)p; (void)axis; (void)dir; }
static void on_ptr_warp(void *data, struct wl_pointer *p, wl_fixed_t x, wl_fixed_t y) { (void)data; (void)p; (void)x; (void)y; }

typedef struct {
    void (*enter)(void *, struct wl_pointer *, uint32_t, struct wl_surface *, wl_fixed_t, wl_fixed_t);
    void (*leave)(void *, struct wl_pointer *, uint32_t, struct wl_surface *);
    void (*motion)(void *, struct wl_pointer *, uint32_t, wl_fixed_t, wl_fixed_t);
    void (*button)(void *, struct wl_pointer *, uint32_t, uint32_t, uint32_t, uint32_t);
    void (*axis)(void *, struct wl_pointer *, uint32_t, uint32_t, wl_fixed_t);
    void (*frame)(void *, struct wl_pointer *);
    void (*axis_source)(void *, struct wl_pointer *, uint32_t);
    void (*axis_stop)(void *, struct wl_pointer *, uint32_t, uint32_t);
    void (*axis_discrete)(void *, struct wl_pointer *, uint32_t, int32_t);
    void (*axis_value120)(void *, struct wl_pointer *, uint32_t, int32_t);
    void (*axis_relative_direction)(void *, struct wl_pointer *, uint32_t, uint32_t);
    void (*warp)(void *, struct wl_pointer *, wl_fixed_t, wl_fixed_t);
} VixenWlPointerListener;

static const VixenWlPointerListener g_ptr_listener = {
    .enter = on_ptr_enter,
    .leave = on_ptr_leave,
    .motion = on_ptr_motion,
    .button = on_ptr_button,
    .axis = on_ptr_axis,
    .frame = on_ptr_frame,
    .axis_source = on_ptr_axis_source,
    .axis_stop = on_ptr_axis_stop,
    .axis_discrete = on_ptr_axis_discrete,
    .axis_value120 = on_ptr_axis_value120,
    .axis_relative_direction = on_ptr_axis_reldir,
    .warp = on_ptr_warp,
};

static void release_kbd(WlWindow *w) {
    if (!w || !w->kbd) return;
    if (w->seat_ver >= 3u) {
        g_wl.proxy_marshal_flags(
            (struct wl_proxy *)w->kbd, VIXEN_WL_KEYBOARD_RELEASE, NULL,
            g_wl.proxy_get_version((struct wl_proxy *)w->kbd), VIXEN_WL_MARSHAL_FLAG_DESTROY
        );
    } else {
        g_wl.proxy_destroy((struct wl_proxy *)w->kbd);
    }
    w->kbd = NULL;
    w->rep_active = false;
}

static void release_ptr(WlWindow *w) {
    if (!w || !w->ptr) return;
    if (w->seat_ver >= 3u) {
        g_wl.proxy_marshal_flags(
            (struct wl_proxy *)w->ptr, VIXEN_WL_POINTER_RELEASE, NULL,
            g_wl.proxy_get_version((struct wl_proxy *)w->ptr), VIXEN_WL_MARSHAL_FLAG_DESTROY
        );
    } else {
        g_wl.proxy_destroy((struct wl_proxy *)w->ptr);
    }
    w->ptr = NULL;
}

static void on_seat_caps(void *data, struct wl_seat *seat, uint32_t caps) {
    WlWindow *w = (WlWindow *)data;
    if (!w) return;
    if ((caps & VIXEN_WL_SEAT_CAP_KEYBOARD) != 0u) {
        if (!w->kbd) {
            w->kbd = wl_seat_make_keyboard(seat);
            if (w->kbd) g_wl.proxy_add_listener((struct wl_proxy *)w->kbd, (void (**)(void))&g_kbd_listener, w);
        }
    } else {
        release_kbd(w);
    }
    if ((caps & VIXEN_WL_SEAT_CAP_POINTER) != 0u) {
        if (!w->ptr) {
            w->ptr = wl_seat_make_pointer(seat);
            if (w->ptr) g_wl.proxy_add_listener((struct wl_proxy *)w->ptr, (void (**)(void))&g_ptr_listener, w);
        }
    } else {
        release_ptr(w);
    }
}
static void on_seat_name(void *data, struct wl_seat *seat, const char *name) { (void)data; (void)seat; (void)name; }
typedef struct {
    void (*capabilities)(void *, struct wl_seat *, uint32_t);
    void (*name)(void *, struct wl_seat *, const char *);
} VixenWlSeatListener;
static const VixenWlSeatListener g_seat_listener = { .capabilities = on_seat_caps, .name = on_seat_name };

static void on_out_geometry(
    void *data, struct wl_output *o, int32_t x, int32_t y, int32_t pw, int32_t ph,
    int32_t sub, const char *make, const char *model, int32_t tr
) {
    (void)o; (void)pw; (void)ph; (void)sub; (void)make; (void)model; (void)tr;
    WlWindow *w = (WlWindow *)data;
    if (!w) return;
    w->out_x = x;
    w->out_y = y;
}
static void on_out_mode(void *data, struct wl_output *o, uint32_t flags, int32_t width, int32_t height, int32_t refresh) {
    (void)o; (void)refresh;
    WlWindow *w = (WlWindow *)data;
    if (!w) return;
    if ((flags & VIXEN_WL_OUTPUT_MODE_CURRENT) != 0u || w->out_w_px == 0) {
        w->out_w_px = width;
        w->out_h_px = height;
        w->has_output = true;
    }
}
static void on_out_done(void *data, struct wl_output *o) { (void)data; (void)o; }
static void on_out_scale(void *data, struct wl_output *o, int32_t factor) {
    (void)o;
    WlWindow *w = (WlWindow *)data;
    if (w && factor > 0) w->out_scale = factor;
}
static void on_out_name(void *data, struct wl_output *o, const char *name) { (void)data; (void)o; (void)name; }
static void on_out_desc(void *data, struct wl_output *o, const char *desc) { (void)data; (void)o; (void)desc; }

typedef struct {
    void (*geometry)(void *, struct wl_output *, int32_t, int32_t, int32_t, int32_t, int32_t, const char *, const char *, int32_t);
    void (*mode)(void *, struct wl_output *, uint32_t, int32_t, int32_t, int32_t);
    void (*done)(void *, struct wl_output *);
    void (*scale)(void *, struct wl_output *, int32_t);
    void (*name)(void *, struct wl_output *, const char *);
    void (*description)(void *, struct wl_output *, const char *);
} VixenWlOutputListener;
static const VixenWlOutputListener g_out_listener = {
    .geometry = on_out_geometry,
    .mode = on_out_mode,
    .done = on_out_done,
    .scale = on_out_scale,
    .name = on_out_name,
    .description = on_out_desc,
};

static void on_wm_ping(void *data, struct xdg_wm_base *base, uint32_t serial) {
    (void)data;
    xdg_base_pong(base, serial);
}
typedef struct {
    void (*ping)(void *, struct xdg_wm_base *, uint32_t);
} VixenXdgWmBaseListener;
static const VixenXdgWmBaseListener g_wm_listener = { .ping = on_wm_ping };

static void on_top_configure(void *data, struct xdg_toplevel *top, int32_t width, int32_t height, struct wl_array *states) {
    (void)top;
    WlWindow *w = (WlWindow *)data;
    if (!w) return;
    w->pending_w = width;
    w->pending_h = height;
    w->pending_max = false;
    w->pending_full = false;
    if (states && states->data && states->size >= sizeof(uint32_t)) {
        const uint32_t *st = (const uint32_t *)states->data;
        size_t n = states->size / sizeof(uint32_t);
        for (size_t i = 0u; i < n; i++) {
            if (st[i] == VIXEN_XDG_TOPLEVEL_STATE_MAXIMIZED) w->pending_max = true;
            if (st[i] == VIXEN_XDG_TOPLEVEL_STATE_FULLSCREEN) w->pending_full = true;
        }
    }
}
static void on_top_close(void *data, struct xdg_toplevel *top) {
    (void)top;
    WlWindow *w = (WlWindow *)data;
    if (!w) return;
    push_event(w, (VixenHostEvent){ .kind = VIXEN_EV_QUIT, .mods = 0u, .t_ns = mono_ns() });
}
static void on_top_bounds(void *data, struct xdg_toplevel *top, int32_t w, int32_t h) { (void)data; (void)top; (void)w; (void)h; }
static void on_top_caps(void *data, struct xdg_toplevel *top, struct wl_array *caps) { (void)data; (void)top; (void)caps; }

typedef struct {
    void (*configure)(void *, struct xdg_toplevel *, int32_t, int32_t, struct wl_array *);
    void (*close)(void *, struct xdg_toplevel *);
    void (*configure_bounds)(void *, struct xdg_toplevel *, int32_t, int32_t);
    void (*wm_capabilities)(void *, struct xdg_toplevel *, struct wl_array *);
} VixenXdgToplevelListener;
static const VixenXdgToplevelListener g_top_listener = {
    .configure = on_top_configure,
    .close = on_top_close,
    .configure_bounds = on_top_bounds,
    .wm_capabilities = on_top_caps,
};

static void on_xdg_surf_configure(void *data, struct xdg_surface *xs, uint32_t serial) {
    WlWindow *w = (WlWindow *)data;
    if (!w) return;
    xdg_surf_ack_configure(xs, serial);

    if (!w->maximized && !w->fullscreen && (w->pending_max || w->pending_full) &&
        w->w_pt > 0u && w->h_pt > 0u) {
        w->saved_w_pt = w->w_pt;
        w->saved_h_pt = w->h_pt;
    }
    w->maximized = w->pending_max;
    w->fullscreen = w->pending_full;
    w->configured = true;

    if (w->pending_w > 0 && w->pending_h > 0) {
        uint32_t nw = (uint32_t)w->pending_w;
        uint32_t nh = (uint32_t)w->pending_h;
        if (nw > 16384u) nw = 16384u;
        if (nh > 16384u) nh = 16384u;
        if (!w->maximized && !w->fullscreen) {
            w->saved_w_pt = 0u;
            w->saved_h_pt = 0u;
        }
        if (nw != w->w_pt || nh != w->h_pt) {
            w->w_pt = nw;
            w->h_pt = nh;
            push_event(w, (VixenHostEvent){
                .kind = VIXEN_EV_RESIZE,
                .a = (int32_t)(nw * 16u),
                .b = (int32_t)(nh * 16u),
                .t_ns = mono_ns(),
            });
        }
    } else if (w->pending_w == 0 && w->pending_h == 0 &&
               !w->maximized && !w->fullscreen &&
               w->saved_w_pt > 0u && w->saved_h_pt > 0u) {
        uint32_t nw = w->saved_w_pt;
        uint32_t nh = w->saved_h_pt;
        w->saved_w_pt = 0u;
        w->saved_h_pt = 0u;
        if (nw != w->w_pt || nh != w->h_pt) {
            w->w_pt = nw;
            w->h_pt = nh;
            push_event(w, (VixenHostEvent){
                .kind = VIXEN_EV_RESIZE,
                .a = (int32_t)(nw * 16u),
                .b = (int32_t)(nh * 16u),
                .t_ns = mono_ns(),
            });
        }
    }
}
typedef struct {
    void (*configure)(void *, struct xdg_surface *, uint32_t);
} VixenXdgSurfaceListener;
static const VixenXdgSurfaceListener g_xdg_surf_listener = { .configure = on_xdg_surf_configure };

static void on_deco_configure(void *data, struct zxdg_toplevel_decoration_v1 *deco, uint32_t mode) {
    (void)deco;
    WlWindow *w = (WlWindow *)data;
    if (!w) return;
    w->has_ssd = (mode == VIXEN_ZXDG_TOPLEVEL_DECO_MODE_SSD);
}
typedef struct {
    void (*configure)(void *, struct zxdg_toplevel_decoration_v1 *, uint32_t);
} VixenZxdgDecoListener;
static const VixenZxdgDecoListener g_deco_listener = { .configure = on_deco_configure };

static void on_reg_global(void *data, struct wl_registry *reg, uint32_t name, const char *iface, uint32_t ver) {
    WlWindow *w = (WlWindow *)data;
    if (!w || !iface) return;
    if (strcmp(iface, "wl_compositor") == 0 && !w->comp) {
        uint32_t bv = ver < 4u ? ver : 4u;
        w->comp = (struct wl_compositor *)wl_reg_bind(reg, name, g_wl.compositor_iface, bv);
        if (w->comp) w->comp_ver = bv;
    } else if (strcmp(iface, "wl_shm") == 0 && !w->shm) {
        w->shm = (struct wl_shm *)wl_reg_bind(reg, name, g_wl.shm_iface, 1u);
    } else if (strcmp(iface, "xdg_wm_base") == 0 && !w->xdg_base) {
        uint32_t bv = ver < 2u ? ver : 2u;
        w->xdg_base = (struct xdg_wm_base *)wl_reg_bind(reg, name, &vixen_xdg_wm_base_interface, bv);
        if (w->xdg_base) {
            g_wl.proxy_add_listener((struct wl_proxy *)w->xdg_base, (void (**)(void))&g_wm_listener, w);
        }
    } else if (strcmp(iface, "zxdg_decoration_manager_v1") == 0 && !w->deco_mgr) {
        w->deco_mgr = (struct zxdg_decoration_manager_v1 *)wl_reg_bind(
            reg, name, &vixen_zxdg_decoration_manager_v1_interface, 1u
        );
    } else if (strcmp(iface, "wl_seat") == 0 && !w->seat) {
        uint32_t bv = ver < 5u ? ver : 5u;
        w->seat = (struct wl_seat *)wl_reg_bind(reg, name, g_wl.seat_iface, bv);
        if (w->seat) {
            w->seat_ver = bv;
            g_wl.proxy_add_listener((struct wl_proxy *)w->seat, (void (**)(void))&g_seat_listener, w);
        }
    } else if (strcmp(iface, "wl_output") == 0 && !w->out && ver >= 2u) {
        w->out = (struct wl_output *)wl_reg_bind(reg, name, g_wl.output_iface, 2u);
        if (w->out) {
            w->out_scale = 1;
            g_wl.proxy_add_listener((struct wl_proxy *)w->out, (void (**)(void))&g_out_listener, w);
        }
    }
}
static void on_reg_remove(void *data, struct wl_registry *reg, uint32_t name) { (void)data; (void)reg; (void)name; }
typedef struct {
    void (*global)(void *, struct wl_registry *, uint32_t, const char *, uint32_t);
    void (*global_remove)(void *, struct wl_registry *, uint32_t);
} VixenWlRegistryListener;
static const VixenWlRegistryListener g_reg_listener = {
    .global = on_reg_global,
    .global_remove = on_reg_remove,
};

// --- wl_shm buffer helpers ---

static int create_shm_fd(size_t size) {
    int fd = -1;
#ifdef MFD_CLOEXEC
    fd = memfd_create("vixen-shm", MFD_CLOEXEC);
#endif
    if (fd < 0) {
        char tmpl[] = "/tmp/vixen-shm-XXXXXX";
        fd = mkstemp(tmpl);
        if (fd >= 0) {
            unlink(tmpl);
            int fl = fcntl(fd, F_GETFD, 0);
            if (fl >= 0) (void)fcntl(fd, F_SETFD, fl | FD_CLOEXEC);
        }
    }
    if (fd < 0) return -1;
    if (ftruncate(fd, (off_t)size) != 0) {
        close(fd);
        return -1;
    }
    return fd;
}

static void shm_slot_free(WlShmSlot *slot) {
    if (!slot) return;
    if (slot->buf) {
        wl_buf_destroy(slot->buf);
        slot->buf = NULL;
    }
    if (slot->data && slot->data != MAP_FAILED && slot->size > 0u) {
        munmap(slot->data, slot->size);
    }
    slot->data = NULL;
    slot->size = 0u;
    slot->w = 0u;
    slot->h = 0u;
    slot->busy = false;
}

static bool shm_slot_ensure(WlWindow *w, WlShmSlot *slot, uint32_t width, uint32_t height) {
    if (!w || !w->shm || !slot || width == 0u || height == 0u) return false;
    if (slot->buf && slot->data && slot->w == width && slot->h == height) return true;
    shm_slot_free(slot);
    size_t stride = (size_t)width * 4u;
    size_t size = stride * (size_t)height;
    if (size == 0u || size > 0x7FFFFFFFu) return false;
    int fd = create_shm_fd(size);
    if (fd < 0) return false;
    uint8_t *mem = (uint8_t *)mmap(NULL, size, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
    if (mem == MAP_FAILED) {
        close(fd);
        return false;
    }
    struct wl_shm_pool *pool = wl_shm_make_pool(w->shm, fd, (int32_t)size);
    close(fd);
    if (!pool) {
        munmap(mem, size);
        return false;
    }
    struct wl_buffer *buf = wl_pool_make_buffer(
        pool, 0, (int32_t)width, (int32_t)height, (int32_t)stride, VIXEN_WL_SHM_FORMAT_ARGB8888
    );
    wl_pool_destroy(pool);
    if (!buf) {
        munmap(mem, size);
        return false;
    }
    g_wl.proxy_add_listener((struct wl_proxy *)buf, (void (**)(void))&g_buf_listener, slot);
    slot->buf = buf;
    slot->data = mem;
    slot->size = size;
    slot->w = width;
    slot->h = height;
    slot->busy = false;
    return true;
}

static void destroy_window(WlWindow *w) {
    if (!w) return;
    for (uint32_t i = 0u; i < VIXEN_SHM_SLOTS; i++) shm_slot_free(&w->slots[i]);
    if (w->deco) { zxdg_deco_destroy(w->deco); w->deco = NULL; }
    if (w->xdg_top) { xdg_top_destroy(w->xdg_top); w->xdg_top = NULL; }
    if (w->xdg_surf) { xdg_surf_destroy(w->xdg_surf); w->xdg_surf = NULL; }
    if (w->surf) { wl_surf_destroy(w->surf); w->surf = NULL; }
    release_kbd(w);
    release_ptr(w);
    if (w->seat) {
        if (w->seat_ver >= 5u) {
            g_wl.proxy_marshal_flags(
                (struct wl_proxy *)w->seat, VIXEN_WL_SEAT_RELEASE, NULL,
                g_wl.proxy_get_version((struct wl_proxy *)w->seat), VIXEN_WL_MARSHAL_FLAG_DESTROY
            );
        } else {
            g_wl.proxy_destroy((struct wl_proxy *)w->seat);
        }
        w->seat = NULL;
    }
    if (w->out) { g_wl.proxy_destroy((struct wl_proxy *)w->out); w->out = NULL; }
    if (w->deco_mgr) { zxdg_mgr_destroy(w->deco_mgr); w->deco_mgr = NULL; }
    if (w->xdg_base) { xdg_base_destroy(w->xdg_base); w->xdg_base = NULL; }
    if (w->shm) { g_wl.proxy_destroy((struct wl_proxy *)w->shm); w->shm = NULL; }
    if (w->comp) { g_wl.proxy_destroy((struct wl_proxy *)w->comp); w->comp = NULL; }
    if (w->reg) { g_wl.proxy_destroy((struct wl_proxy *)w->reg); w->reg = NULL; }
    if (w->dpy) { g_wl.display_disconnect(w->dpy); w->dpy = NULL; }
    if (g_xkb.ok) {
        if (w->xkb_st) { g_xkb.state_unref(w->xkb_st); w->xkb_st = NULL; }
        if (w->xkb_map) { g_xkb.keymap_unref(w->xkb_map); w->xkb_map = NULL; }
        if (w->xkb_ctx) { g_xkb.context_unref(w->xkb_ctx); w->xkb_ctx = NULL; }
    }
    if (w->wake_fds[0] >= 0) close(w->wake_fds[0]);
    if (w->wake_fds[1] >= 0) close(w->wake_fds[1]);
    free(w->clip_buf);
    pthread_mutex_destroy(&w->inbox_mu);
    free(w);
}

static WlWindow *lookup_window(uint64_t handle) {
    if (handle == 0uLL) return NULL;
    uint32_t slot = (uint32_t)(handle & 0xFFFFFFFFuLL);
    uint32_t gen = (uint32_t)(handle >> 32);
    if (slot == 0u || slot > VIXEN_MAX_WINDOWS) return NULL;
    uint32_t idx = slot - 1u;
    pthread_mutex_lock(&g_table_mu);
    WlWindow *w = (g_gens[idx] == gen) ? g_windows[idx] : NULL;
    pthread_mutex_unlock(&g_table_mu);
    return w;
}

static bool wl_wait_events(WlWindow *w, int timeout_ms) {
    if (!w || !w->dpy || w->dead) return false;
    int spins = 0;
    while (g_wl.display_prepare_read(w->dpy) != 0) {
        if (g_wl.display_dispatch_pending(w->dpy) < 0) {
            w->dead = true;
            return false;
        }
        if (++spins > 32) return true;
    }
    short evs = POLLIN;
    if (g_wl.display_flush(w->dpy) < 0) {
        if (errno != EAGAIN) {
            g_wl.display_cancel_read(w->dpy);
            w->dead = true;
            return false;
        }
        evs |= POLLOUT;
    }
    struct pollfd pfds[2] = {
        { .fd = g_wl.display_get_fd(w->dpy), .events = evs },
        { .fd = w->wake_fds[0], .events = POLLIN },
    };
    nfds_t nfds = (w->wake_fds[0] >= 0) ? 2u : 1u;
    int n = poll(pfds, nfds, timeout_ms);
    if (n < 0) {
        g_wl.display_cancel_read(w->dpy);
        return errno == EINTR;
    }
    if (nfds == 2u && (pfds[1].revents & POLLIN) != 0) {
        drain_wake(w);
    }
    if (n > 0 && (pfds[0].revents & POLLIN) != 0) {
        if (g_wl.display_read_events(w->dpy) < 0) {
            w->dead = true;
            return false;
        }
        return true;
    }
    g_wl.display_cancel_read(w->dpy);
    if (n > 0 && (pfds[0].revents & (POLLHUP | POLLERR | POLLNVAL)) != 0) {
        w->dead = true;
        return false;
    }
    return true;
}

// --- Public Blood FFI entry points (`vixen_wl_*`) ---

uint64_t vixen_wl_now_ns(void) {
    return mono_ns();
}

void vixen_wl_wait_ms(uint64_t wait_ms) {
    if (wait_ms == 0uLL) return;
    int ms = wait_ms > 2000uLL ? 2000 : (int)wait_ms;
    (void)poll(NULL, 0u, ms);
}

uint64_t vixen_wl_open(uint64_t w_in, uint64_t h_in, const uint8_t *title, size_t title_len, uint64_t flags) {
    pthread_once(&g_load_once, load_libs_once);
    if (!g_wl.ok) return 0uLL;

    WlWindow *w = (WlWindow *)calloc(1u, sizeof(WlWindow));
    if (!w) return 0uLL;
    w->wake_fds[0] = -1;
    w->wake_fds[1] = -1;
    if (pthread_mutex_init(&w->inbox_mu, NULL) != 0) {
        free(w);
        return 0uLL;
    }
    if (pipe(w->wake_fds) == 0) {
        for (int i = 0; i < 2; i++) {
            int fl = fcntl(w->wake_fds[i], F_GETFL, 0);
            if (fl >= 0) (void)fcntl(w->wake_fds[i], F_SETFL, fl | O_NONBLOCK);
            int fdfl = fcntl(w->wake_fds[i], F_GETFD, 0);
            if (fdfl >= 0) (void)fcntl(w->wake_fds[i], F_SETFD, fdfl | FD_CLOEXEC);
        }
    }

    w->w_pt = (w_in == 0uLL) ? 1024u : (w_in > 16384uLL ? 16384u : (uint32_t)w_in);
    w->h_pt = (h_in == 0uLL) ? 720u : (h_in > 16384uLL ? 16384u : (uint32_t)h_in);
    w->rep_rate = 25;
    w->rep_delay_ms = 400;
    w->out_scale = 1;
    w->is_panel = (flags & VIXEN_WINDOW_KIND_MASK) != 0uLL;
    w->visible = (flags & VIXEN_WINDOW_START_HIDDEN) == 0uLL;

    size_t tl = 0u;
    if (title && title_len > 0u) {
        tl = title_len < sizeof(w->title) - 1u ? title_len : sizeof(w->title) - 1u;
        const uint8_t *nul = (const uint8_t *)memchr(title, 0, tl);
        if (nul) tl = (size_t)(nul - title);
        if (tl > 0u) memcpy(w->title, title, tl);
    }
    if (tl == 0u) {
        memcpy(w->title, "Vixen", 6u);
    } else {
        w->title[tl] = '\0';
    }

    if (g_xkb.ok) {
        w->xkb_ctx = g_xkb.context_new(VIXEN_XKB_CONTEXT_NO_FLAGS);
    }

    w->dpy = g_wl.display_connect(NULL);
    if (!w->dpy) {
        destroy_window(w);
        return 0uLL;
    }
    w->reg = wl_get_registry(w->dpy);
    if (!w->reg) {
        destroy_window(w);
        return 0uLL;
    }
    g_wl.proxy_add_listener((struct wl_proxy *)w->reg, (void (**)(void))&g_reg_listener, w);
    if (g_wl.display_roundtrip(w->dpy) < 0 || g_wl.display_roundtrip(w->dpy) < 0) {
        destroy_window(w);
        return 0uLL;
    }
    if (!w->comp || !w->shm || !w->xdg_base) {
        destroy_window(w);
        return 0uLL;
    }

    w->surf = wl_comp_create_surface(w->comp);
    if (!w->surf) {
        destroy_window(w);
        return 0uLL;
    }
    w->xdg_surf = xdg_base_get_surf(w->xdg_base, w->surf);
    if (!w->xdg_surf) {
        destroy_window(w);
        return 0uLL;
    }
    g_wl.proxy_add_listener((struct wl_proxy *)w->xdg_surf, (void (**)(void))&g_xdg_surf_listener, w);
    w->xdg_top = xdg_surf_get_toplevel(w->xdg_surf);
    if (!w->xdg_top) {
        destroy_window(w);
        return 0uLL;
    }
    g_wl.proxy_add_listener((struct wl_proxy *)w->xdg_top, (void (**)(void))&g_top_listener, w);
    xdg_top_set_title(w->xdg_top, w->title);
    xdg_top_set_app_id(w->xdg_top, "vixen");
    xdg_top_set_min_size(w->xdg_top, 480, 360);

    if (w->deco_mgr) {
        w->deco = zxdg_mgr_get_deco(w->deco_mgr, w->xdg_top);
        if (w->deco) {
            g_wl.proxy_add_listener((struct wl_proxy *)w->deco, (void (**)(void))&g_deco_listener, w);
            zxdg_deco_set_mode(
                w->deco,
                w->is_panel ? VIXEN_ZXDG_TOPLEVEL_DECO_MODE_CSD : VIXEN_ZXDG_TOPLEVEL_DECO_MODE_SSD
            );
        }
    }

    wl_surf_commit(w->surf);
    for (int i = 0; i < 50 && !w->configured; i++) {
        if (g_wl.display_roundtrip(w->dpy) < 0) {
            destroy_window(w);
            return 0uLL;
        }
    }
    if (!w->configured) {
        destroy_window(w);
        return 0uLL;
    }

    uint64_t handle = 0uLL;
    pthread_mutex_lock(&g_table_mu);
    for (uint32_t i = 0u; i < VIXEN_MAX_WINDOWS; i++) {
        if (g_windows[i] == NULL) {
            uint32_t gen = g_gens[i] + 1u;
            if (gen == 0u) gen = 1u;
            g_gens[i] = gen;
            g_windows[i] = w;
            handle = ((uint64_t)gen << 32) | (uint64_t)(i + 1u);
            break;
        }
    }
    pthread_mutex_unlock(&g_table_mu);
    if (handle == 0uLL) {
        destroy_window(w);
        return 0uLL;
    }
    return handle;
}

uint64_t vixen_wl_close(uint64_t handle) {
    if (handle == 0uLL) return 0uLL;
    uint32_t slot = (uint32_t)(handle & 0xFFFFFFFFuLL);
    uint32_t gen = (uint32_t)(handle >> 32);
    if (slot == 0u || slot > VIXEN_MAX_WINDOWS) return 0uLL;
    uint32_t idx = slot - 1u;
    WlWindow *w = NULL;
    pthread_mutex_lock(&g_table_mu);
    if (g_gens[idx] == gen && g_windows[idx] != NULL) {
        w = g_windows[idx];
        g_windows[idx] = NULL;
        g_gens[idx] = gen + 1u;
    }
    pthread_mutex_unlock(&g_table_mu);
    if (w) destroy_window(w);
    return 0uLL;
}

uint64_t vixen_wl_present(uint64_t handle, const uint8_t *bgra, size_t bgra_len, uint32_t width, uint32_t height) {
    WlWindow *w = lookup_window(handle);
    if (!w || !w->dpy || !w->surf || !w->shm || w->dead || !bgra || width == 0u || height == 0u) {
        return 0uLL;
    }
    size_t want = (size_t)width * (size_t)height * 4u;
    if (bgra_len < want || want == 0u) return 0uLL;
    if (!w->visible) return 1uLL;

    if (g_wl.display_dispatch_pending(w->dpy) < 0 || g_wl.display_get_error(w->dpy) != 0) {
        w->dead = true;
        return 0uLL;
    }

    WlShmSlot *chosen = NULL;
    for (uint32_t i = 0u; i < VIXEN_SHM_SLOTS; i++) {
        if (!w->slots[i].busy) {
            chosen = &w->slots[i];
            break;
        }
    }
    if (!chosen) {
        // Poll once non-blockingly to pick up any pending wl_buffer.release events.
        if (wl_wait_events(w, 0)) {
            (void)g_wl.display_dispatch_pending(w->dpy);
        }
        for (uint32_t i = 0u; i < VIXEN_SHM_SLOTS; i++) {
            if (!w->slots[i].busy) {
                chosen = &w->slots[i];
                break;
            }
        }
        if (!chosen) chosen = &w->slots[0];
    }

    if (!shm_slot_ensure(w, chosen, width, height)) return 0uLL;
    memcpy(chosen->data, bgra, want);
    chosen->busy = true;

    wl_surf_attach(w->surf, chosen->buf, 0, 0);
    if (w->comp_ver >= 4u) {
        wl_surf_damage_buffer(w->surf, 0, 0, (int32_t)width, (int32_t)height);
    } else {
        wl_surf_damage(w->surf, 0, 0, (int32_t)width, (int32_t)height);
    }
    wl_surf_commit(w->surf);
    if (g_wl.display_flush(w->dpy) < 0 && errno != EAGAIN) {
        w->dead = true;
        return 0uLL;
    }
    return 1uLL;
}

uint64_t vixen_wl_poll(uint64_t handle, uint64_t wait_ms, VixenHostEvent *ev_buf, size_t ev_cap) {
    WlWindow *w = lookup_window(handle);
    if (!w || !ev_buf || ev_cap == 0u) return 0uLL;

    if (!w->dead && w->dpy) {
        if (g_wl.display_dispatch_pending(w->dpy) < 0 || g_wl.display_get_error(w->dpy) != 0) {
            w->dead = true;
            push_event(w, (VixenHostEvent){ .kind = VIXEN_EV_QUIT, .t_ns = mono_ns() });
        }
    }

    // Emit any due key-repeat events before checking inbox emptiness.
    if (w->rep_active && w->rep_rate > 0) {
        uint64_t now = mono_ns();
        uint64_t interval_ns = 1000000000uLL / (uint64_t)w->rep_rate;
        int guard = 0;
        while (w->rep_active && now >= w->rep_next_ns && guard++ < 8) {
            emit_xkb_key(w, w->rep_key, true);
            w->rep_next_ns += interval_ns;
        }
    }

    pthread_mutex_lock(&w->inbox_mu);
    bool empty = (w->head == w->tail);
    pthread_mutex_unlock(&w->inbox_mu);

    if (empty && !w->dead && w->dpy) {
        int timeout = (wait_ms > 2000uLL) ? 2000 : (int)wait_ms;
        if (w->rep_active && w->rep_rate > 0) {
            uint64_t now = mono_ns();
            int rem_ms = (w->rep_next_ns > now)
                ? (int)((w->rep_next_ns - now + 999999uLL) / 1000000uLL)
                : 0;
            if (rem_ms < timeout) timeout = rem_ms;
        }
        if (!wl_wait_events(w, timeout)) {
            if (w->dead) {
                push_event(w, (VixenHostEvent){ .kind = VIXEN_EV_QUIT, .t_ns = mono_ns() });
            }
        } else {
            if (g_wl.display_dispatch_pending(w->dpy) < 0 || g_wl.display_get_error(w->dpy) != 0) {
                w->dead = true;
                push_event(w, (VixenHostEvent){ .kind = VIXEN_EV_QUIT, .t_ns = mono_ns() });
            }
        }
        if (w->rep_active && w->rep_rate > 0) {
            uint64_t now = mono_ns();
            uint64_t interval_ns = 1000000000uLL / (uint64_t)w->rep_rate;
            int guard = 0;
            while (w->rep_active && now >= w->rep_next_ns && guard++ < 8) {
                emit_xkb_key(w, w->rep_key, true);
                w->rep_next_ns += interval_ns;
            }
        }
    }

    uint64_t count = 0uLL;
    pthread_mutex_lock(&w->inbox_mu);
    while (count < (uint64_t)ev_cap && w->head != w->tail) {
        ev_buf[count++] = w->inbox[w->head];
        w->head = (w->head + 1u) % VIXEN_INBOX_CAP;
    }
    pthread_mutex_unlock(&w->inbox_mu);
    return count;
}

uint64_t vixen_wl_post_event(uint64_t handle, uint32_t kind, uint32_t mods, int32_t a, int32_t b) {
    WlWindow *w = lookup_window(handle);
    if (!w) return 0uLL;
    push_event(w, (VixenHostEvent){
        .kind = kind,
        .mods = mods,
        .a = a,
        .b = b,
        .t_ns = mono_ns(),
    });
    signal_wake(w);
    return 1uLL;
}

uint64_t vixen_wl_set_title(uint64_t handle, const uint8_t *title, size_t title_len) {
    WlWindow *w = lookup_window(handle);
    if (!w || !w->xdg_top || w->dead) return 0uLL;
    size_t tl = 0u;
    if (title && title_len > 0u) {
        tl = title_len < sizeof(w->title) - 1u ? title_len : sizeof(w->title) - 1u;
        const uint8_t *nul = (const uint8_t *)memchr(title, 0, tl);
        if (nul) tl = (size_t)(nul - title);
        if (tl > 0u) memcpy(w->title, title, tl);
    }
    w->title[tl] = '\0';
    xdg_top_set_title(w->xdg_top, w->title);
    if (w->dpy) (void)g_wl.display_flush(w->dpy);
    return 1uLL;
}

uint64_t vixen_wl_set_min_size(uint64_t handle, int32_t min_w, int32_t min_h) {
    WlWindow *w = lookup_window(handle);
    if (!w || !w->xdg_top || w->dead) return 0uLL;
    xdg_top_set_min_size(w->xdg_top, min_w < 0 ? 0 : min_w, min_h < 0 ? 0 : min_h);
    if (w->surf) wl_surf_commit(w->surf);
    if (w->dpy) (void)g_wl.display_flush(w->dpy);
    return 1uLL;
}

uint64_t vixen_wl_toggle_fullscreen(uint64_t handle) {
    WlWindow *w = lookup_window(handle);
    if (!w || !w->xdg_top || w->dead) return 0uLL;
    if (w->fullscreen) xdg_top_unset_fullscreen(w->xdg_top);
    else xdg_top_set_fullscreen(w->xdg_top);
    if (w->dpy) (void)g_wl.display_flush(w->dpy);
    return 1uLL;
}

uint64_t vixen_wl_toggle_maximize(uint64_t handle) {
    WlWindow *w = lookup_window(handle);
    if (!w || !w->xdg_top || w->dead) return 0uLL;
    if (w->maximized) xdg_top_unset_maximized(w->xdg_top);
    else xdg_top_set_maximized(w->xdg_top);
    if (w->dpy) (void)g_wl.display_flush(w->dpy);
    return 1uLL;
}

uint64_t vixen_wl_minimize(uint64_t handle) {
    WlWindow *w = lookup_window(handle);
    if (!w || !w->xdg_top || w->dead) return 0uLL;
    xdg_top_set_minimized(w->xdg_top);
    if (w->dpy) (void)g_wl.display_flush(w->dpy);
    return 1uLL;
}

uint64_t vixen_wl_start_move(uint64_t handle) {
    WlWindow *w = lookup_window(handle);
    if (!w || !w->xdg_top || !w->seat || w->dead) return 0uLL;
    xdg_top_move(w->xdg_top, w->seat, w->last_ptr_button_serial);
    if (w->dpy) (void)g_wl.display_flush(w->dpy);
    return 1uLL;
}

uint64_t vixen_wl_is_maximized(uint64_t handle) {
    WlWindow *w = lookup_window(handle);
    if (!w) return 0uLL;
    return w->maximized ? 1uLL : 0uLL;
}

uint64_t vixen_wl_has_ssd(uint64_t handle) {
    WlWindow *w = lookup_window(handle);
    if (!w) return 0uLL;
    return w->has_ssd ? 1uLL : 0uLL;
}

uint64_t vixen_wl_set_visible(uint64_t handle, uint64_t visible) {
    WlWindow *w = lookup_window(handle);
    if (!w || !w->surf || !w->dpy || w->dead) return 0uLL;
    bool vis = (visible != 0uLL);
    w->visible = vis;
    if (!vis) {
        wl_surf_attach(w->surf, NULL, 0, 0);
        wl_surf_commit(w->surf);
        (void)g_wl.display_flush(w->dpy);
        w->configured = false;
    } else if (!w->configured) {
        wl_surf_commit(w->surf);
        for (int i = 0; i < 50 && !w->configured; i++) {
            if (g_wl.display_roundtrip(w->dpy) < 0) {
                w->dead = true;
                return 0uLL;
            }
        }
    }
    return 1uLL;
}

uint64_t vixen_wl_get_size(uint64_t handle) {
    WlWindow *w = lookup_window(handle);
    if (!w) return 0uLL;
    return ((uint64_t)w->w_pt << 32) | (uint64_t)w->h_pt;
}

uint64_t vixen_wl_get_output_metrics(uint64_t handle, float *out_vals, size_t out_cap) {
    WlWindow *w = lookup_window(handle);
    if (!w || !out_vals || out_cap < 5u || !w->has_output || w->out_w_px <= 0 || w->out_h_px <= 0) {
        return 0uLL;
    }
    float sc = w->out_scale > 0 ? (float)w->out_scale : 1.0f;
    out_vals[0] = (float)w->out_x;
    out_vals[1] = (float)w->out_y;
    out_vals[2] = (float)w->out_w_px / sc;
    out_vals[3] = (float)w->out_h_px / sc;
    out_vals[4] = sc;
    return 1uLL;
}

uint64_t vixen_wl_clipboard_write(uint64_t handle, const uint8_t *text, size_t len) {
    WlWindow *w = lookup_window(handle);
    if (!w || len > VIXEN_CLIP_MAX || (len > 0u && !text)) return 0uLL;
    pthread_mutex_lock(&w->inbox_mu);
    free(w->clip_buf);
    w->clip_buf = NULL;
    w->clip_len = 0u;
    if (len > 0u) {
        uint8_t *dup = (uint8_t *)malloc(len);
        if (!dup) {
            pthread_mutex_unlock(&w->inbox_mu);
            return 0uLL;
        }
        memcpy(dup, text, len);
        w->clip_buf = dup;
        w->clip_len = len;
    }
    pthread_mutex_unlock(&w->inbox_mu);
    return 1uLL;
}

uint64_t vixen_wl_clipboard_read(uint64_t handle, uint8_t *out, size_t cap) {
    WlWindow *w = lookup_window(handle);
    if (!w) return 0uLL;
    pthread_mutex_lock(&w->inbox_mu);
    size_t len = w->clip_len;
    if (len == 0u || !w->clip_buf) {
        pthread_mutex_unlock(&w->inbox_mu);
        return 0uLL;
    }
    if (!out || cap == 0u) {
        pthread_mutex_unlock(&w->inbox_mu);
        return (uint64_t)len;
    }
    if (len > cap) {
        pthread_mutex_unlock(&w->inbox_mu);
        return 0uLL;
    }
    memcpy(out, w->clip_buf, len);
    pthread_mutex_unlock(&w->inbox_mu);
    return (uint64_t)len;
}
