/* All C controls compile the upstream kernel with the pinned strict flags. */
#include "polybench.c"
#include "expected.inc"
#include <inttypes.h>
#include <stdint.h>
#include <time.h>

static uint64_t clock_ns(void) {
    struct timespec tick;
#if defined(__APPLE__)
    clock_gettime(CLOCK_UPTIME_RAW, &tick);
#else
    clock_gettime(CLOCK_MONOTONIC, &tick);
#endif
    return (uint64_t)tick.tv_sec * UINT64_C(1000000000) + (uint64_t)tick.tv_nsec;
}

static void barrier(void) {
    __asm__ __volatile__("" ::: "memory");
}

static int check_cell(double actual, size_t index, double *worst) {
    const double expected = expected_values[index];
    const double error = fabs(actual-expected);
    if (!isfinite(actual) || error > fmax(1.e-9,1.e-10*fmax(fabs(actual),fabs(expected)))) {
        fprintf(stderr,"incorrect cell %zu: actual %.17g expected %.17g\n",index,actual,expected);
        return 1;
    }
    if (error > *worst) *worst = error;
    uint64_t bits;
    memcpy(&bits,&actual,sizeof(bits));
    printf("word %016" PRIx64 "\n",bits);
    return 0;
}

static void report_sample(uint64_t start, uint64_t computed, uint64_t cleanup, uint64_t done) {
    printf("sample %.17g\n",(double)((computed-start)+(done-cleanup))*1.e-9);
}
