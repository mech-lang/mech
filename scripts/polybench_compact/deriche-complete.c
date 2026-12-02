/* The whole call owns imgOut and both original scratch images. Only imgIn and alpha arrive ready. */
#define main polybench_published_main
#include "deriche.c"
#undef main
#include "complete-control.h"

enum inspection { FIXTURE, ORACLE };

static int complete(const char *label, int measured, enum inspection mode,
                    DATA_TYPE alpha, DATA_TYPE input[W][H]) {
    int w = W, h = H;
    if (measured) polybench_flush_cache();
    uint64_t start = measured ? clock_ns() : 0;
    barrier();
    POLYBENCH_2D_ARRAY_DECL(imgOut, DATA_TYPE, W, H, w, h);
    POLYBENCH_2D_ARRAY_DECL(y1, DATA_TYPE, W, H, w, h);
    POLYBENCH_2D_ARRAY_DECL(y2, DATA_TYPE, W, H, w, h);
    kernel_deriche(w, h, alpha, input, POLYBENCH_ARRAY(imgOut), POLYBENCH_ARRAY(y1), POLYBENCH_ARRAY(y2));
    barrier();
    uint64_t computed = measured ? clock_ns() : 0;
    if (mode == FIXTURE) printf("call %s 0 0\nshape %d %d\n", label, w, h);
    int failed = 0;
    double worst = 0;
    for (int i = 0; i < w; ++i) {
        for (int j = 0; j < h; ++j) {
            double value = (POLYBENCH_ARRAY(imgOut))[i][j];
            if (mode == FIXTURE) {
                failed |= check_cell(value, i*h+j, &worst);
            } else {
                uint64_t from, to;
                memcpy(&from, &input[i][j], sizeof from);
                memcpy(&to, &value, sizeof to);
                failed |= !isfinite(value);
                printf("%016" PRIx64 " %016" PRIx64 "\n", from, to);
            }
        }
    }
    if (mode == FIXTURE) printf("verified %d %.17g\n", w*h, worst);
    uint64_t cleanup = measured ? clock_ns() : 0;
    barrier();
    POLYBENCH_FREE_ARRAY(y2);
    POLYBENCH_FREE_ARRAY(y1);
    POLYBENCH_FREE_ARRAY(imgOut);
    barrier();
    uint64_t done = measured ? clock_ns() : 0;
    if (measured) report_sample(start, computed, cleanup, done);
    return failed;
}

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    const int measured = !strcmp(argv[1], "whole");
    const int changed = !strcmp(argv[1], "changed");
    const int feedback = !strcmp(argv[1], "feedback");
    if (!measured && !changed && !feedback && strcmp(argv[1], "check")) return 2;
    int w = W, h = H;
    POLYBENCH_2D_ARRAY_DECL(imgIn, DATA_TYPE, W, H, w, h);
    DATA_TYPE alpha;
    /* Published init_array fills only imgIn and alpha. Its final formal is unused. */
    init_array(w, h, &alpha, POLYBENCH_ARRAY(imgIn), POLYBENCH_ARRAY(imgIn));
    if (changed) {
        for (int i = 0; i < w; ++i)
            for (int j = 0; j < h; ++j)
                (POLYBENCH_ARRAY(imgIn))[i][j] = ((17*i + 59*j + 3*i*j) % 97 - 48) / 64.0;
    } else if (feedback) {
        /* Generate the independent two-call oracle on the published first output. */
        DATA_TYPE first[W][H], t1[W][H], t2[W][H];
        kernel_deriche(w, h, alpha, POLYBENCH_ARRAY(imgIn), first, t1, t2);
        memcpy(POLYBENCH_ARRAY(imgIn), first, sizeof first);
    }
    volatile DATA_TYPE current_alpha = alpha;
    int failed;
    if (changed || feedback) {
        failed = complete(argv[1], 0, ORACLE, current_alpha, POLYBENCH_ARRAY(imgIn));
    } else {
        failed = complete("warm", 0, FIXTURE, current_alpha, POLYBENCH_ARRAY(imgIn));
        if (!failed) failed = complete("actual", measured, FIXTURE, current_alpha, POLYBENCH_ARRAY(imgIn));
    }
    POLYBENCH_FREE_ARRAY(imgIn);
    return failed;
}
