#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
uint64_t pb_ticks[5];
__attribute__((destructor)) static void print_ticks(void) {
    uint64_t hz;
    __asm__ volatile("mrs %0, cntfrq_el0" : "=r"(hz));
    fprintf(stderr, "ticks %" PRIu64, hz);
    for (unsigned i = 0; i < 5; ++i)
        fprintf(stderr, " %" PRIu64, pb_ticks[i]);
    fprintf(stderr, "\n");
}
