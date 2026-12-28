#define main published_gemm_main
#include "gemm.c"
#undef main
#include "polybench.c"
#include <time.h>
#include <stdint.h>
void gemm_diag_strict(double *a,double *b,double *c,double alpha,double beta){
    kernel_gemm(NI,NJ,NK,alpha,beta,(void*)c,(void*)a,(void*)b);
}
uint64_t gemm_diag_clock(void){
    struct timespec t;
    clock_gettime(CLOCK_UPTIME_RAW,&t);
    return (uint64_t)t.tv_sec*1000000000+t.tv_nsec;
}
