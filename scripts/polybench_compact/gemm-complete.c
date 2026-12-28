/* C is caller-owned input and output. The published GEMM needs no scratch. */
#define main polybench_published_main
#include "gemm.c"
#undef main
#include "complete-control.h"

static int complete(const char *label, int measured, DATA_TYPE alpha, DATA_TYPE beta,
                    DATA_TYPE C[NI][NJ], DATA_TYPE A[NI][NK], DATA_TYPE B[NK][NJ]) {
    if (measured) polybench_flush_cache();
    uint64_t start = measured ? clock_ns() : 0;
    barrier();
    kernel_gemm(NI, NJ, NK, alpha, beta, C, A, B);
    barrier();
    uint64_t done = measured ? clock_ns() : 0;

    double worst = 0.0;
    printf("call %s 0 0\nshape %d %d\n", label, NI, NJ);
    for (int i = 0; i < NI; ++i)
        for (int j = 0; j < NJ; ++j)
            if (check_cell(C[i][j], i * NJ + j, &worst)) return 1;
    printf("verified %d %.17g\n", NI * NJ, worst);
    /* There is no allocation or reclamation in this call. */
    if (measured) report_sample(start, done, done, done);
    return 0;
}

int main(int argc, char **argv) {
    if (argc != 2 || (strcmp(argv[1], "whole") && strcmp(argv[1], "check"))) return 2;
    int ni = NI, nj = NJ, nk = NK;
    DATA_TYPE alpha, beta;
    POLYBENCH_2D_ARRAY_DECL(C, DATA_TYPE, NI, NJ, ni, nj);
    POLYBENCH_2D_ARRAY_DECL(A, DATA_TYPE, NI, NK, ni, nk);
    POLYBENCH_2D_ARRAY_DECL(B, DATA_TYPE, NK, NJ, nk, nj);
    init_array(ni, nj, nk, &alpha, &beta, POLYBENCH_ARRAY(C),
               POLYBENCH_ARRAY(A), POLYBENCH_ARRAY(B));
    DATA_TYPE original[NI][NJ];
    memcpy(original, POLYBENCH_ARRAY(C), sizeof(original));
    int failed = complete("warm", 0, alpha, beta,
                          POLYBENCH_ARRAY(C), POLYBENCH_ARRAY(A), POLYBENCH_ARRAY(B));
    if (!failed) {
        memcpy(POLYBENCH_ARRAY(C), original, sizeof(original));
        failed = complete("actual", !strcmp(argv[1], "whole"), alpha, beta,
                          POLYBENCH_ARRAY(C), POLYBENCH_ARRAY(A), POLYBENCH_ARRAY(B));
    }
    POLYBENCH_FREE_ARRAY(B);
    POLYBENCH_FREE_ARRAY(A);
    POLYBENCH_FREE_ARRAY(C);
    return failed;
}
