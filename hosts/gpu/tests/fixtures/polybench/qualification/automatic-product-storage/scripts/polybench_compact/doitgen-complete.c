/* The published Doitgen kernel mutates A in place and uses one NP-word
 * reduction buffer. Each actual invocation starts with the original A. */
#define main polybench_published_main
#include "doitgen.c"
#undef main
#include "complete-control.h"

static int complete(const char *label, int measured,
                    DATA_TYPE A[NR][NQ][NP], DATA_TYPE C4[NP][NP]) {
    int nr=NR, nq=NQ, np=NP;
    if (measured) polybench_flush_cache();
    uint64_t start = measured ? clock_ns() : 0;
    barrier();
    POLYBENCH_1D_ARRAY_DECL(sum, DATA_TYPE, NP, np);
    kernel_doitgen(nr,nq,np,A,C4,POLYBENCH_ARRAY(sum));
    barrier();
    uint64_t computed = measured ? clock_ns() : 0;
    printf("call %s 0 0\nshape %d %d\n",label,nr*nq,np);
    double worst=0.0;
    for (int r=0; r<nr; ++r)
        for (int q=0; q<nq; ++q)
            for (int p=0; p<np; ++p)
                if (check_cell(A[r][q][p],(r*nq+q)*np+p,&worst)) return 1;
    printf("verified %d %.17g\n",nr*nq*np,worst);
    uint64_t cleanup = measured ? clock_ns() : 0;
    barrier();
    POLYBENCH_FREE_ARRAY(sum);
    barrier();
    uint64_t done = measured ? clock_ns() : 0;
    if (measured) report_sample(start,computed,cleanup,done);
    return 0;
}

int main(int argc, char **argv) {
    if (argc!=2 || (strcmp(argv[1],"whole") && strcmp(argv[1],"check"))) return 2;
    const int measured = !strcmp(argv[1],"whole");
    int nr=NR, nq=NQ, np=NP;
    POLYBENCH_3D_ARRAY_DECL(A, DATA_TYPE, NR, NQ, NP, nr, nq, np);
    POLYBENCH_2D_ARRAY_DECL(C4, DATA_TYPE, NP, NP, np, np);
    init_array(nr,nq,np,POLYBENCH_ARRAY(A),POLYBENCH_ARRAY(C4));
    const size_t bytes=sizeof(DATA_TYPE)*nr*nq*np;
    void *original=malloc(bytes);
    if (!original) return 1;
    memcpy(original,A,bytes);
    int invalid = complete("warm",0,POLYBENCH_ARRAY(A),POLYBENCH_ARRAY(C4));
    if (!invalid) {
        memcpy(A,original,bytes);
        invalid = complete("actual",measured,POLYBENCH_ARRAY(A),POLYBENCH_ARRAY(C4));
    }
    free(original);
    POLYBENCH_FREE_ARRAY(C4);
    POLYBENCH_FREE_ARRAY(A);
    return invalid;
}
