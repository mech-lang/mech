/* Allocate the visible y, call the published kernel with its local z, then free y. */
#define main polybench_published_main
#include "durbin.c"
#undef main
#include "complete-control.h"

static int complete(const char *label, int measured, DATA_TYPE r[N]) {
    int n = N;
    if (measured) polybench_flush_cache();
    uint64_t start = measured ? clock_ns() : 0;
    barrier();
    POLYBENCH_1D_ARRAY_DECL(y, DATA_TYPE, N, n);
    kernel_durbin(n, r, POLYBENCH_ARRAY(y));
    barrier();
    uint64_t computed = measured ? clock_ns() : 0;
    double worst = 0;
    printf("call %s 0 0\nshape %d 1\n", label, n);
    int invalid = 0;
    for (int i = 0; i < n && !invalid; ++i)
        invalid = check_cell((POLYBENCH_ARRAY(y))[i], i, &worst);
    printf("verified %d %.17g\n", n, worst);
    uint64_t cleanup = measured ? clock_ns() : 0;
    barrier();
    POLYBENCH_FREE_ARRAY(y);
    barrier();
    uint64_t done = measured ? clock_ns() : 0;
    if (measured) report_sample(start, computed, cleanup, done);
    return invalid;
}

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    int n = N;
    POLYBENCH_1D_ARRAY_DECL(r, DATA_TYPE, N, n);
    init_array(n, POLYBENCH_ARRAY(r));
    int failed = 0;
    if (!strcmp(argv[1], "changed")) {
        /* Independent untimed oracle for the changed-input/retry qualification. */
        DATA_TYPE reversed[N], y[N];
        for (int i = 0; i < n; ++i) reversed[i] = (POLYBENCH_ARRAY(r))[n-1-i];
        kernel_durbin(n, reversed, y);
        for (int i = 0; i < n; ++i) {
            uint64_t input, output;
            if (!isfinite(y[i])) { failed = 1; break; }
            memcpy(&input, &reversed[i], sizeof(input));
            memcpy(&output, &y[i], sizeof(output));
            printf("%016" PRIx64 " %016" PRIx64 "\n", input, output);
        }
    } else if (!strcmp(argv[1], "whole") || !strcmp(argv[1], "check")) {
        failed = complete("warm", 0, POLYBENCH_ARRAY(r));
        if (!failed) failed = complete("actual", !strcmp(argv[1], "whole"), POLYBENCH_ARRAY(r));
    } else failed = 2;
    POLYBENCH_FREE_ARRAY(r);
    return failed;
}
