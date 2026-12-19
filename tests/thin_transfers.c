// macOS arm64, run against the prebuilt thin-small.o used by the linker.
// cc -O2 -fno-builtin -Wl,-e,_check_transfers,-dead_strip,-no_exported_symbols \
//   tests/thin_transfers.c "$HOST/thin-small.o" -o "$TEMP/check-transfers"
// The alternative entry point leaves the host's ordinary main unreferenced.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

static unsigned char *guarded(size_t bytes) {
    size_t page = getpagesize();
    assert(bytes % page == 0);
    unsigned char *p = mmap(NULL, bytes + 2 * page, PROT_NONE, MAP_PRIVATE | MAP_ANON, -1, 0);
    assert(p != MAP_FAILED);
    assert(mprotect(p + page, bytes, PROT_READ | PROT_WRITE) == 0);
    return p + page;
}

// Volatile byte stores make the oracle independent of the routines under test.
static void paint(volatile unsigned char *dst, unsigned char value, size_t bytes) {
    for (size_t i = 0; i < bytes; i++) dst[i] = value;
}

int check_transfers(void) {
    const size_t cap = 1 << 22;
    unsigned char *src = guarded(cap);
    unsigned char *dst = guarded(cap);
    unsigned char *ref = guarded(cap);
    for (size_t i = 0; i < cap; ++i) src[i] = (unsigned char)(i * 1211 + (i >> 4));
    assert(mprotect(src, cap, PROT_READ) == 0);
    size_t calls = 0;
    for (size_t n = 0;;) {
        size_t cases = n <= 512 || (n >= 16320 && n <= 16448) ? 66 : 4;
        for (size_t k = 0; k < cases; ++k) {
            size_t a = k == 0 ? cap - n : k == 1 || cap - n < 32 ? 0 : (k - 2) % 32;
            size_t b = k == 0 ? cap - n : k == 1 || cap - n < 32 ? 0 : (k * 7 + k / 32) % 32;
            size_t lo = b > 32 ? b - 32 : 0;
            size_t hi = b + n + 32 < cap ? b + n + 32 : cap;
            paint(dst + lo, 5, hi - lo);
            paint(ref + lo, 5, hi - lo);
            for (size_t i = 0; i < n; ++i) ((volatile unsigned char *)ref)[b + i] = src[a + i];
            assert(memcpy(dst + b, src + a, n) == dst + b);
            assert(memcmp(dst + lo, ref + lo, hi - lo) == 0);
            int byte = (int)n - 256;
            paint(ref + b, (unsigned char)byte, n);
            assert(memset(dst + b, byte, n) == dst + b);
            assert(memcmp(dst + lo, ref + lo, hi - lo) == 0);
            paint(ref + b, 0, n);
            bzero(dst + b, n);
            assert(memcmp(dst + lo, ref + lo, hi - lo) == 0);
            calls += 3;
        }
        if (n == cap) break;
        if (n < 512 || (n >= 16320 && n < 16448)) ++n;
        else if (n < 16320) n = n + 191 < 16320 ? n + 191 : 16320;
        else if (n < 65536) n += 191;
        else n = n + 63913 < cap ? n + 63913 : cap;
    }
    printf("checked %zu calls with guarded buffers\n", calls);
    return 0;
}
