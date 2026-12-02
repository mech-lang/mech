/* Ordinary complete-call control for the published PolyBench 3mm program.
 * A, B, C and D have been initialized before entry. The original kernel
 * defines every cell of its E/F/G destinations before reading it. */
#define main polybench_published_main
#include "3mm.c"
#undef main
#include "complete-control.h"

static int complete(const char *label, int measured,
                    DATA_TYPE A[NI][NK], DATA_TYPE B[NK][NJ],
                    DATA_TYPE C[NJ][NM], DATA_TYPE D[NM][NL]) {
    int ni=NI, nj=NJ, nk=NK, nl=NL, nm=NM;
    if (measured) polybench_flush_cache();
    uint64_t start = measured ? clock_ns() : 0;
    barrier();
    POLYBENCH_2D_ARRAY_DECL(E, DATA_TYPE, NI, NJ, ni, nj);
    POLYBENCH_2D_ARRAY_DECL(F, DATA_TYPE, NJ, NL, nj, nl);
    POLYBENCH_2D_ARRAY_DECL(G, DATA_TYPE, NI, NL, ni, nl);
    kernel_3mm(ni,nj,nk,nl,nm, POLYBENCH_ARRAY(E),A,B,
               POLYBENCH_ARRAY(F),C,D,POLYBENCH_ARRAY(G));
    barrier();
    uint64_t computed = measured ? clock_ns() : 0;
    double worst = 0.0;
    printf("call %s 0 0\nshape %d %d\n",label,ni,nl);
    for (int i=0; i<ni; ++i) {
        for (int j=0; j<nl; ++j) {
            double actual = (POLYBENCH_ARRAY(G))[i][j];
            if (check_cell(actual,i*nl+j,&worst)) return 1;
        }
    }
    printf("verified %d %.17g\n",ni*nl,worst);
    uint64_t cleanup = measured ? clock_ns() : 0;
    barrier();
    POLYBENCH_FREE_ARRAY(G);
    POLYBENCH_FREE_ARRAY(F);
    POLYBENCH_FREE_ARRAY(E);
    barrier();
    uint64_t done = measured ? clock_ns() : 0;
    if (measured) report_sample(start,computed,cleanup,done);
    return 0;
}

int main(int argc, char **argv) {
    if (argc!=2 || (strcmp(argv[1],"whole") && strcmp(argv[1],"check"))) return 2;
    const int measured = !strcmp(argv[1],"whole");
    int ni=NI, nj=NJ, nk=NK, nl=NL, nm=NM;
    POLYBENCH_2D_ARRAY_DECL(A, DATA_TYPE, NI, NK, ni, nk);
    POLYBENCH_2D_ARRAY_DECL(B, DATA_TYPE, NK, NJ, nk, nj);
    POLYBENCH_2D_ARRAY_DECL(C, DATA_TYPE, NJ, NM, nj, nm);
    POLYBENCH_2D_ARRAY_DECL(D, DATA_TYPE, NM, NL, nm, nl);
    init_array(ni,nj,nk,nl,nm,POLYBENCH_ARRAY(A),POLYBENCH_ARRAY(B),POLYBENCH_ARRAY(C),POLYBENCH_ARRAY(D));
    int invalid = complete("warm",0,POLYBENCH_ARRAY(A),POLYBENCH_ARRAY(B),POLYBENCH_ARRAY(C),POLYBENCH_ARRAY(D));
    if (!invalid)
        invalid = complete("actual",measured,POLYBENCH_ARRAY(A),POLYBENCH_ARRAY(B),POLYBENCH_ARRAY(C),POLYBENCH_ARRAY(D));
    POLYBENCH_FREE_ARRAY(A);
    POLYBENCH_FREE_ARRAY(B);
    POLYBENCH_FREE_ARRAY(C);
    POLYBENCH_FREE_ARRAY(D);
    return invalid;
}
