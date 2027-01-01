/* All three matrices are caller-owned mutable live-outs of the strict MINI kernel. */
#define main polybench_published_main
#include "gramschmidt.c"
#undef main
#include "complete-control.h"

static int inspect_matrix(int rows, int columns, const DATA_TYPE values[rows][columns],
                          size_t *index, double *worst) {
    printf("shape %d %d\n", rows, columns);
    for (int i = 0; i < rows; ++i)
        for (int j = 0; j < columns; ++j)
            if (check_cell(values[i][j], (*index)++, worst)) return 1;
    return 0;
}

static int complete(const char *label, int measured,
                    DATA_TYPE a[M][N], DATA_TYPE r[N][N], DATA_TYPE q[M][N]) {
    if (measured) polybench_flush_cache();
    uint64_t start = measured ? clock_ns() : 0;
    barrier();
    kernel_gramschmidt(M, N, a, r, q);
    barrier();
    uint64_t end = measured ? clock_ns() : 0;
    double worst = 0;
    size_t count = 0;
    printf("call %s 0 0\n", label);
    if (inspect_matrix(M, N, a, &count, &worst) ||
        inspect_matrix(N, N, r, &count, &worst) ||
        inspect_matrix(M, N, q, &count, &worst)) return 1;
    printf("verified %zu %.17g\n", count, worst);
    if (measured) report_sample(start, end, end, end);
    return 0;
}

static int oracle_words(const char *name, int rows, int columns,
                        const DATA_TYPE before[rows][columns],
                        const DATA_TYPE after[rows][columns]) {
    for (int i = 0; i < rows; ++i) {
        for (int j = 0; j < columns; ++j) {
            uint64_t input, output;
            if (!isfinite(after[i][j])) return 1;
            memcpy(&input, &before[i][j], sizeof input);
            memcpy(&output, &after[i][j], sizeof output);
            printf("%s %016" PRIx64 " %016" PRIx64 "\n", name, input, output);
        }
    }
    return 0;
}

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    const int changed = !strcmp(argv[1], "changed");
    const int measured = !strcmp(argv[1], "whole");
    if (!changed && !measured && strcmp(argv[1], "check")) return 2;
    int m = M, n = N;
    POLYBENCH_2D_ARRAY_DECL(A, DATA_TYPE, M, N, m, n);
    POLYBENCH_2D_ARRAY_DECL(R, DATA_TYPE, N, N, n, n);
    POLYBENCH_2D_ARRAY_DECL(Q, DATA_TYPE, M, N, m, n);
    init_array(m, n, POLYBENCH_ARRAY(A), POLYBENCH_ARRAY(R), POLYBENCH_ARRAY(Q));
    if (changed) {
        /* Scaling by an exact power of two preserves the finite pivot path.
           Nonzero R values witness the lower triangle retained by the kernel. */
        for (int i = 0; i < m; ++i) {
            for (int j = 0; j < n; ++j) {
                (POLYBENCH_ARRAY(A))[i][j] *= 2.0;
                (POLYBENCH_ARRAY(Q))[i][j] = (i*n+j+1)*0.25;
            }
        }
        for (int i = 0; i < n; ++i)
            for (int j = 0; j < n; ++j)
                (POLYBENCH_ARRAY(R))[i][j] = -(i*n+j+1)*0.125;
    }
    DATA_TYPE a[M][N], r[N][N], q[M][N];
    memcpy(a, POLYBENCH_ARRAY(A), sizeof a);
    memcpy(r, POLYBENCH_ARRAY(R), sizeof r);
    memcpy(q, POLYBENCH_ARRAY(Q), sizeof q);
    int failed;
    if (changed) {
        kernel_gramschmidt(m, n, POLYBENCH_ARRAY(A), POLYBENCH_ARRAY(R), POLYBENCH_ARRAY(Q));
        failed = oracle_words("A", M, N, a, POLYBENCH_ARRAY(A)) ||
                 oracle_words("R", N, N, r, POLYBENCH_ARRAY(R)) ||
                 oracle_words("Q", M, N, q, POLYBENCH_ARRAY(Q));
    } else {
        failed = complete("warm", 0, POLYBENCH_ARRAY(A), POLYBENCH_ARRAY(R), POLYBENCH_ARRAY(Q));
        if (!failed) {
            memcpy(POLYBENCH_ARRAY(A), a, sizeof a);
            memcpy(POLYBENCH_ARRAY(R), r, sizeof r);
            memcpy(POLYBENCH_ARRAY(Q), q, sizeof q);
            failed = complete("actual", measured, POLYBENCH_ARRAY(A), POLYBENCH_ARRAY(R), POLYBENCH_ARRAY(Q));
        }
    }
    POLYBENCH_FREE_ARRAY(Q);
    POLYBENCH_FREE_ARRAY(R);
    POLYBENCH_FREE_ARRAY(A);
    return failed;
}
