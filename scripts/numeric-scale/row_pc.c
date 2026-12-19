// Separate diagnostic launch. Use the existing sampler on the linked program
// and send its text to stderr to keep the full numerical output verifiable.
#define _DARWIN_C_SOURCE
#include <mach-o/dyld.h>
#include <stdio.h>
#define printf(...) fprintf(stderr, __VA_ARGS__)
#include "../../hosts/gpu/tests/fixtures/polybench/qualification/compact-contiguous-row-folds/profile/sampler.c"
#undef printf
#ifndef PROFILE_INTERVAL_US
#define PROFILE_INTERVAL_US 500
#endif

__attribute__((constructor))
static void start_sample(void) {
    uint32_t i = 0;
    while (i < _dyld_image_count() && _dyld_get_image_header(i)->filetype != MH_EXECUTE) ++i;
    if (i == _dyld_image_count()) abort();
    uintptr_t slide = _dyld_get_image_vmaddr_slide(i);
    uintptr_t address = strtoull(getenv("ENTRY_START"), NULL, 16);
    uintptr_t bytes = strtoull(getenv("ENTRY_BYTES"), NULL, 10);
    profile_start((void *)(address + slide), bytes, PROFILE_INTERVAL_US);
}

__attribute__((destructor))
static void finish_sample(void) {
    profile_end();
}
