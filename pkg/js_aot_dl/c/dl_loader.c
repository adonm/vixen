/* Minimal safe C11 dynamic loader for Tier-2 Blood cdylib artifacts.
 * Uses only dlopen(RTLD_NOW | RTLD_LOCAL), dlsym, and dlclose.
 * ZERO mmap, ZERO mprotect, ZERO W^X executable heap memory. */
#define _POSIX_C_SOURCE 200809L
#include <dlfcn.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef int64_t (*js_entry_fn)(
    uint64_t *regs_ptr, size_t regs_len,
    uint64_t *slots_ptr, size_t slots_len,
    double *f64_buf_ptr, size_t f64_buf_len,
    uint64_t *reg_written_ptr, size_t reg_written_len,
    uint64_t *slot_written_ptr, size_t slot_written_len,
    uint64_t *out_val_ptr, size_t out_val_len);
typedef int64_t (*js_mod_call_fn)(
    uint32_t fn_idx,
    uint64_t *regs_ptr, size_t regs_len,
    uint64_t *slots_ptr, size_t slots_len,
    double *f64_buf_ptr, size_t f64_buf_len,
    uint64_t *reg_written_ptr, size_t reg_written_len,
    uint64_t *slot_written_ptr, size_t slot_written_len,
    uint64_t *out_val_ptr, size_t out_val_len);
typedef int64_t (*js_entry_bytes_fn)(
    uint64_t *regs_ptr, size_t regs_len,
    uint64_t *slots_ptr, size_t slots_len,
    double *f64_buf_ptr, size_t f64_buf_len,
    uint64_t *reg_written_ptr, size_t reg_written_len,
    uint64_t *slot_written_ptr, size_t slot_written_len,
    const uint8_t *bytes_ptr, size_t bytes_len,
    uint64_t *out_val_ptr, size_t out_val_len);
typedef int32_t (*blood_trap_fn)(void);

typedef struct {
    void *handle;
    js_entry_fn entry;
    js_mod_call_fn mod_call;
    js_entry_bytes_fn entry_bytes;
    blood_trap_fn last_trap;
} js_t2_module_t;

static _Thread_local char g_last_err[256];

static void set_err(const char *msg) {
    if (!msg) msg = "unknown dynamic loader error";
    snprintf(g_last_err, sizeof(g_last_err), "%s", msg);
}

static size_t mask_words(size_t count) { return (count + 63u) / 64u; }

static int validate_written_masks(
    size_t regs_len, const uint64_t *reg_written_ptr, size_t reg_written_len,
    size_t slots_len, const uint64_t *slot_written_ptr, size_t slot_written_len) {
    if ((reg_written_len > 0 && !reg_written_ptr) || (slot_written_len > 0 && !slot_written_ptr)) return 0;
    if (reg_written_len != mask_words(regs_len)) return 0;
    if (slot_written_len != mask_words(slots_len)) return 0;
    return 1;
}

uint64_t js_t2_dl_open(const char *so_path, const char *symbol) {
    if (!so_path || !symbol) { set_err("null path or symbol"); return 0; }
    void *h = dlopen(so_path, RTLD_NOW | RTLD_LOCAL);
    if (!h) { set_err(dlerror()); return 0; }
    void *sym = dlsym(h, symbol);
    if (!sym) { set_err(dlerror()); dlclose(h); return 0; }
    js_t2_module_t *m = (js_t2_module_t *)malloc(sizeof(js_t2_module_t));
    if (!m) { set_err("out of memory allocating loader handle"); dlclose(h); return 0; }
    m->handle = h;
    m->entry = (js_entry_fn)(uintptr_t)sym;
    m->mod_call = (js_mod_call_fn)(uintptr_t)dlsym(h, "js_mod_call");
    m->entry_bytes = (js_entry_bytes_fn)(uintptr_t)dlsym(h, "js_entry_bytes");
    m->last_trap = (blood_trap_fn)(uintptr_t)dlsym(h, "blood_last_trap_code");
    g_last_err[0] = '\0';
    return (uint64_t)(uintptr_t)m;
}

void js_t2_dl_close(uint64_t mod_handle) {
    if (mod_handle == 0) return;
    js_t2_module_t *m = (js_t2_module_t *)(uintptr_t)mod_handle;
    if (m->handle) dlclose(m->handle);
    free(m);
}

int64_t js_t2_dl_call(
    uint64_t mod_handle,
    uint64_t *regs_ptr, size_t regs_len,
    uint64_t *slots_ptr, size_t slots_len,
    double *f64_buf_ptr, size_t f64_buf_len,
    uint64_t *reg_written_ptr, size_t reg_written_len,
    uint64_t *slot_written_ptr, size_t slot_written_len,
    uint64_t *out_val_ptr, size_t out_val_len) {
    if (mod_handle == 0 || !out_val_ptr || out_val_len < 2) {
        set_err("invalid handle or out_val buffer");
        return -1;
    }
    if (!validate_written_masks(regs_len, reg_written_ptr, reg_written_len, slots_len, slot_written_ptr, slot_written_len)) {
        set_err("invalid written-mask length");
        return 1;
    }
    js_t2_module_t *m = (js_t2_module_t *)(uintptr_t)mod_handle;
    out_val_ptr[0] = 0;
    out_val_ptr[1] = 0;
    uint64_t *rp = regs_len > 0 ? regs_ptr : NULL;
    uint64_t *sp = slots_len > 0 ? slots_ptr : NULL;
    double *fp = f64_buf_len > 0 ? f64_buf_ptr : NULL;
    uint64_t *rw = reg_written_len > 0 ? reg_written_ptr : NULL;
    uint64_t *sw = slot_written_len > 0 ? slot_written_ptr : NULL;
    int64_t rc = m->entry(rp, regs_len, sp, slots_len, fp, f64_buf_len, rw, reg_written_len, sw, slot_written_len, out_val_ptr, 1);
    if (m->last_trap) {
        int32_t trap = m->last_trap();
        if (trap != 0) out_val_ptr[1] = (uint64_t)(uint32_t)trap;
    }
    return rc;
}

int64_t js_t2_dl_call_fn(
    uint64_t mod_handle,
    uint32_t fn_idx,
    uint64_t *regs_ptr, size_t regs_len,
    uint64_t *slots_ptr, size_t slots_len,
    double *f64_buf_ptr, size_t f64_buf_len,
    uint64_t *reg_written_ptr, size_t reg_written_len,
    uint64_t *slot_written_ptr, size_t slot_written_len,
    uint64_t *out_val_ptr, size_t out_val_len) {
    if (mod_handle == 0 || !out_val_ptr || out_val_len < 2) {
        set_err("invalid handle or out_val buffer");
        return -1;
    }
    if (!validate_written_masks(regs_len, reg_written_ptr, reg_written_len, slots_len, slot_written_ptr, slot_written_len)) {
        set_err("invalid written-mask length");
        return 1;
    }
    js_t2_module_t *m = (js_t2_module_t *)(uintptr_t)mod_handle;
    out_val_ptr[0] = 0;
    out_val_ptr[1] = 0;
    uint64_t *rp = regs_len > 0 ? regs_ptr : NULL;
    uint64_t *sp = slots_len > 0 ? slots_ptr : NULL;
    double *fp = f64_buf_len > 0 ? f64_buf_ptr : NULL;
    uint64_t *rw = reg_written_len > 0 ? reg_written_ptr : NULL;
    uint64_t *sw = slot_written_len > 0 ? slot_written_ptr : NULL;
    int64_t rc;
    if (m->mod_call) {
        rc = m->mod_call(fn_idx, rp, regs_len, sp, slots_len, fp, f64_buf_len, rw, reg_written_len, sw, slot_written_len, out_val_ptr, 1);
    } else if (fn_idx == 0) {
        rc = m->entry(rp, regs_len, sp, slots_len, fp, f64_buf_len, rw, reg_written_len, sw, slot_written_len, out_val_ptr, 1);
    } else {
        set_err("module does not export js_mod_call");
        return -1;
    }
    if (m->last_trap) {
        int32_t trap = m->last_trap();
        if (trap != 0) out_val_ptr[1] = (uint64_t)(uint32_t)trap;
    }
    return rc;
}

size_t js_t2_dl_last_error(uint8_t *buf, size_t cap) {
    size_t n = strlen(g_last_err);
    if (!buf || cap == 0) return 0;
    if (n > cap) n = cap;
    memcpy(buf, g_last_err, n);
    return n;
}

int64_t js_t2_dl_call_bytes(
    uint64_t mod_handle,
    uint64_t *regs_ptr, size_t regs_len,
    uint64_t *slots_ptr, size_t slots_len,
    double *f64_buf_ptr, size_t f64_buf_len,
    uint64_t *reg_written_ptr, size_t reg_written_len,
    uint64_t *slot_written_ptr, size_t slot_written_len,
    const uint8_t *bytes_ptr, size_t bytes_len,
    uint64_t *out_val_ptr, size_t out_val_len) {
    if (mod_handle == 0 || !out_val_ptr || out_val_len < 2) {
        set_err("invalid handle or out_val buffer");
        return -1;
    }
    if (!validate_written_masks(regs_len, reg_written_ptr, reg_written_len, slots_len, slot_written_ptr, slot_written_len)) {
        set_err("invalid written-mask length");
        return 1;
    }
    js_t2_module_t *m = (js_t2_module_t *)(uintptr_t)mod_handle;
    out_val_ptr[0] = 0;
    out_val_ptr[1] = 0;
    uint64_t *rp = regs_len > 0 ? regs_ptr : NULL;
    uint64_t *sp = slots_len > 0 ? slots_ptr : NULL;
    double *fp = f64_buf_len > 0 ? f64_buf_ptr : NULL;
    uint64_t *rw = reg_written_len > 0 ? reg_written_ptr : NULL;
    uint64_t *sw = slot_written_len > 0 ? slot_written_ptr : NULL;
    const uint8_t *bp = bytes_len > 0 ? bytes_ptr : NULL;
    int64_t rc;
    if (m->entry_bytes) {
        rc = m->entry_bytes(rp, regs_len, sp, slots_len, fp, f64_buf_len, rw, reg_written_len, sw, slot_written_len, bp, bytes_len, out_val_ptr, 1);
    } else {
        rc = m->entry(rp, regs_len, sp, slots_len, fp, f64_buf_len, rw, reg_written_len, sw, slot_written_len, out_val_ptr, 1);
    }
    if (m->last_trap) {
        int32_t trap = m->last_trap();
        if (trap != 0) out_val_ptr[1] = (uint64_t)(uint32_t)trap;
    }
    return rc;
}
