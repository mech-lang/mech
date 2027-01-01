// One external kernel per application. The separately compiled kernel never
// sees the initial contents or a reference output. Both inputs are borrowed.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include "packet.h"

extern void compute(const double *const *inputs, size_t count, double *out, double *scratch);

static uint64_t now(void) {
    struct timespec ts;
#if defined(__APPLE__)
    int rc = clock_gettime(CLOCK_UPTIME_RAW, &ts);
#else
    int rc = clock_gettime(CLOCK_MONOTONIC, &ts);
#endif
    assert(rc == 0);
    return (uint64_t)ts.tv_sec * 1000000000 + ts.tv_nsec;
}

static void flush_cache(void) {
    size_t n = 32770 * 1024 / sizeof(double);
    double *data = calloc(n, sizeof(double));
    assert(data);
    // Force an actual walk, including the final reduction.
    double sum = 0.0;
    const volatile double *p = data;
    for (size_t i = 0; i < n; ++i) sum += p[i];
    assert(sum == 0.0);
    free(data);
}

static double *allocate(size_t n) {
    if (!n) return NULL;
    double *data = malloc(n * sizeof(double));
    assert(data);
    return data;
}

int main(int argc, char **argv) {
    assert(argc == 2);
    int whole = strcmp(argv[1], "whole") == 0;
    assert(whole || strcmp(argv[1], "entry") == 0);
    for (int actual = 0; actual < 2; ++actual) {
        double *out = whole ? NULL : allocate(OUTPUTS);
        double *scratch = whole ? NULL : allocate(SCRATCH);
        if (actual) flush_cache();
        uint64_t start = now();
        if (whole) {
            out = allocate(OUTPUTS);
            scratch = allocate(SCRATCH);
        }
        compute(inputs, steps, out, scratch);
        uint64_t compute_ns = now() - start;
        for (size_t i = 0; i < OUTPUTS; ++i) {
            uint64_t bits;
            memcpy(&bits, out+i, sizeof(bits));
            if (bits != expected[i]) {
                fprintf(stderr, "output %zu differs, got %a\n", i, out[i]);
                return 1;
            }
        }
        start = now();
        free(scratch);
        free(out);
        uint64_t cleanup_ns = now() - start;
        if (actual) printf("%llu\n", (unsigned long long)(compute_ns + (whole ? cleanup_ns : 0)));
    }
    return 0;
}
