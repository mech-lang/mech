#include <inttypes.h>
#include <stdio.h>
uint64_t gram_hits[14];
__attribute__((destructor)) static void report(void) { for(int i=0; i<14; ++i) fprintf(stderr,"gram-hit %d %" PRIu64 "\n",i,gram_hits[i]); }
