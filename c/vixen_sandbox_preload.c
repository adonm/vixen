#define _GNU_SOURCE

#include <errno.h>
#include <linux/filter.h>
#include <linux/landlock.h>
#include <linux/seccomp.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#ifdef __GLIBC__
#include <malloc.h>
#endif
#include <sys/prctl.h>
#include <sys/resource.h>
#include <sys/syscall.h>
#include <unistd.h>

#ifndef PR_SET_NO_NEW_PRIVS
#define PR_SET_NO_NEW_PRIVS 38
#endif

#ifndef SECCOMP_SET_MODE_FILTER
#define SECCOMP_SET_MODE_FILTER 1
#endif

#ifndef LANDLOCK_CREATE_RULESET_VERSION
#define LANDLOCK_CREATE_RULESET_VERSION (1U << 0)
#endif

#ifndef SYS_landlock_create_ruleset
#define SYS_landlock_create_ruleset 444
#endif

#ifndef SYS_landlock_restrict_self
#define SYS_landlock_restrict_self 446
#endif

#ifndef SYS_seccomp
#if defined(__x86_64__)
#define SYS_seccomp 317
#elif defined(__aarch64__)
#define SYS_seccomp 277
#endif
#endif

enum {
    VIXEN_MAX_BPF_INSNS = 4096,
    VIXEN_SANDBOX_FAIL_EXIT = 99,
    VIXEN_MIN_NOFILE = 16,
};

struct vixen_landlock_ruleset_attr {
    uint64_t handled_access_fs;
    uint64_t handled_access_net;
    uint64_t scoped;
};

static struct sock_filter g_vixen_bpf_insns[VIXEN_MAX_BPF_INSNS];

static int vixen_hex_nibble(char c) {
    if (c >= '0' && c <= '9') {
        return c - '0';
    }
    if (c >= 'a' && c <= 'f') {
        return 10 + (c - 'a');
    }
    if (c >= 'A' && c <= 'F') {
        return 10 + (c - 'A');
    }
    return -1;
}

static int vixen_parse_u64_dec(const char *s, uint64_t *out) {
    if (s == NULL || s[0] == '\0') {
        return 0;
    }
    uint64_t acc = 0;
    for (const char *p = s; *p != '\0'; ++p) {
        if (*p < '0' || *p > '9') {
            return -1;
        }
        uint64_t digit = (uint64_t)(*p - '0');
        if (acc > (UINT64_MAX - digit) / 10ULL) {
            return -1;
        }
        acc = acc * 10ULL + digit;
    }
    *out = acc;
    return 1;
}

static int vixen_decode_bpf_hex(
    const char *hex,
    struct sock_filter *out,
    size_t max_insns,
    size_t *out_count
) {
    size_t len = strlen(hex);
    if (len == 0 || (len % 16U) != 0U) {
        return -1;
    }
    size_t count = len / 16U;
    if (count == 0 || count > max_insns) {
        return -1;
    }
    for (size_t i = 0; i < count; ++i) {
        uint8_t b[8];
        for (size_t j = 0; j < 8U; ++j) {
            int hi = vixen_hex_nibble(hex[i * 16U + j * 2U]);
            int lo = vixen_hex_nibble(hex[i * 16U + j * 2U + 1U]);
            if (hi < 0 || lo < 0) {
                return -1;
            }
            b[j] = (uint8_t)((hi << 4) | lo);
        }
        out[i].code = (uint16_t)((uint16_t)b[0] | ((uint16_t)b[1] << 8));
        out[i].jt = b[2];
        out[i].jf = b[3];
        out[i].k = (uint32_t)b[4]
            | ((uint32_t)b[5] << 8)
            | ((uint32_t)b[6] << 16)
            | ((uint32_t)b[7] << 24);
    }
    *out_count = count;
    return 0;
}

static void vixen_scrub_sandbox_env(void) {
    (void)unsetenv("VIXEN_SANDBOX_BPF");
    (void)unsetenv("VIXEN_SANDBOX_LL_FS");
    (void)unsetenv("VIXEN_SANDBOX_LL_NET");
    (void)unsetenv("VIXEN_SANDBOX_LL_SCOPED");
    (void)unsetenv("VIXEN_SANDBOX_NOFILE");
    (void)unsetenv("VIXEN_SANDBOX_REQUIRED");
    (void)unsetenv("LD_PRELOAD");
    (void)unsetenv("LD_BIND_NOW");
}

static int vixen_apply_nofile(uint64_t nofile) {
    if (nofile == 0ULL) {
        return 0;
    }
    uint64_t lim = nofile < (uint64_t)VIXEN_MIN_NOFILE ? (uint64_t)VIXEN_MIN_NOFILE : nofile;
    struct rlimit cur;
    if (getrlimit(RLIMIT_NOFILE, &cur) == 0 && cur.rlim_max != RLIM_INFINITY) {
        if (lim > (uint64_t)cur.rlim_max) {
            lim = (uint64_t)cur.rlim_max;
        }
    }
    struct rlimit rl;
    rl.rlim_cur = (rlim_t)lim;
    rl.rlim_max = (rlim_t)lim;
    return setrlimit(RLIMIT_NOFILE, &rl);
}

static int vixen_apply_landlock(uint64_t req_fs, uint64_t req_net, uint64_t req_scoped) {
    errno = 0;
    long abi = syscall(SYS_landlock_create_ruleset, NULL, 0, LANDLOCK_CREATE_RULESET_VERSION);
    if (abi < 1) {
        if (errno == ENOSYS || errno == EOPNOTSUPP) {
            return 0;
        }
        return -1;
    }

    uint64_t fs_supported = 0x1FFFULL; /* ABI v1: bits 0..12 */
    if (abi >= 2) {
        fs_supported |= (1ULL << 13); /* LANDLOCK_ACCESS_FS_REFER */
    }
    if (abi >= 3) {
        fs_supported |= (1ULL << 14); /* LANDLOCK_ACCESS_FS_TRUNCATE */
    }
    if (abi >= 5) {
        fs_supported |= (1ULL << 15); /* LANDLOCK_ACCESS_FS_IOCTL_DEV */
    }
    uint64_t net_supported = (abi >= 4) ? ((1ULL << 0) | (1ULL << 1)) : 0ULL;
    uint64_t scope_supported = (abi >= 6) ? ((1ULL << 0) | (1ULL << 1)) : 0ULL;

    struct vixen_landlock_ruleset_attr attr;
    attr.handled_access_fs = req_fs & fs_supported;
    attr.handled_access_net = req_net & net_supported;
    attr.scoped = req_scoped & scope_supported;

    if (attr.handled_access_fs == 0ULL && attr.handled_access_net == 0ULL && attr.scoped == 0ULL) {
        return 0;
    }

    size_t attr_size = 8U;
    if (abi >= 6) {
        attr_size = 24U;
    } else if (abi >= 4) {
        attr_size = 16U;
    }

    long ruleset_fd = syscall(SYS_landlock_create_ruleset, &attr, attr_size, 0);
    if (ruleset_fd < 0) {
        return -1;
    }

    /* Zero allow rules added => 100% deny-all confinement on all handled access bits. */
    long restrict_rc = syscall(SYS_landlock_restrict_self, (int)ruleset_fd, 0);
    (void)close((int)ruleset_fd);
    return restrict_rc == 0 ? 0 : -1;
}

#ifdef __GLIBC__
static void vixen_tune_glibc_malloc(void) {
    const char *skip = getenv("VIXEN_NO_MALLOC_TUNE");
    if (skip != NULL && strcmp(skip, "1") == 0) {
        return;
    }
    (void)mallopt(M_ARENA_MAX, 1);
    (void)mallopt(M_MMAP_THRESHOLD, 32 * 1024 * 1024);
    (void)mallopt(M_TRIM_THRESHOLD, 64 * 1024 * 1024);
}
#endif

__attribute__((constructor))
static void vixen_sandbox_preload_init(void) {
#ifdef __GLIBC__
    vixen_tune_glibc_malloc();
#endif
    const char *bpf_hex = getenv("VIXEN_SANDBOX_BPF");
    if (bpf_hex == NULL || bpf_hex[0] == '\0') {
        return;
    }

    const char *req_env = getenv("VIXEN_SANDBOX_REQUIRED");
    int required = (req_env != NULL && strcmp(req_env, "1") == 0);

    uint64_t ll_fs = 0ULL;
    uint64_t ll_net = 0ULL;
    uint64_t ll_scoped = 0ULL;
    uint64_t nofile = 0ULL;
    int parse_ok = 1;
    if (vixen_parse_u64_dec(getenv("VIXEN_SANDBOX_LL_FS"), &ll_fs) < 0) {
        parse_ok = 0;
    }
    if (vixen_parse_u64_dec(getenv("VIXEN_SANDBOX_LL_NET"), &ll_net) < 0) {
        parse_ok = 0;
    }
    if (vixen_parse_u64_dec(getenv("VIXEN_SANDBOX_LL_SCOPED"), &ll_scoped) < 0) {
        parse_ok = 0;
    }
    if (vixen_parse_u64_dec(getenv("VIXEN_SANDBOX_NOFILE"), &nofile) < 0) {
        parse_ok = 0;
    }

    size_t insn_count = 0U;
    int bpf_ok = (vixen_decode_bpf_hex(bpf_hex, g_vixen_bpf_insns, VIXEN_MAX_BPF_INSNS, &insn_count) == 0);

    /* Scrub all sandbox/loader environment variables before untrusted code runs. */
    vixen_scrub_sandbox_env();

    if (!parse_ok || !bpf_ok) {
        if (required) {
            _exit(VIXEN_SANDBOX_FAIL_EXIT);
        }
        return;
    }

    if (vixen_apply_nofile(nofile) != 0 && required) {
        _exit(VIXEN_SANDBOX_FAIL_EXIT);
    }

    if (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0) {
        if (required) {
            _exit(VIXEN_SANDBOX_FAIL_EXIT);
        }
        return;
    }

    if (vixen_apply_landlock(ll_fs, ll_net, ll_scoped) != 0 && required) {
        _exit(VIXEN_SANDBOX_FAIL_EXIT);
    }

    struct sock_fprog fprog;
    fprog.len = (unsigned short)insn_count;
    fprog.filter = g_vixen_bpf_insns;

    if (syscall(SYS_seccomp, SECCOMP_SET_MODE_FILTER, 0, &fprog) != 0 && required) {
        _exit(VIXEN_SANDBOX_FAIL_EXIT);
    }
}