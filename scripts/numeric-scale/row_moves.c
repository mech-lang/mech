// Diagnostic only. Load into an already linked, single-threaded compact
// executable. Attribute libc copies to callers inside its numerical entry.
#include <mach-o/dyld.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static uintptr_t first, end;
static struct site { uintptr_t pc; size_t bytes, calls; } sites[256];
static size_t count;

__attribute__((constructor))
static void begin(void) {
    uint32_t i = 0;
    while (i < _dyld_image_count() && _dyld_get_image_header(i)->filetype != MH_EXECUTE) ++i;
    if (i == _dyld_image_count()) abort();
    uintptr_t slide = _dyld_get_image_vmaddr_slide(i);
    first = slide + strtoull(getenv("ENTRY_START"), NULL, 16);
    end = slide + strtoull(getenv("ENTRY_END"), NULL, 16);
}

static void *trace_move(void *to, const void *from, size_t size) {
    uintptr_t pc = (uintptr_t)__builtin_return_address(0);
    if (first && pc >= first && pc < end) {
        size_t i = 0;
        while (i < count && (sites[i].pc != pc || sites[i].bytes != size)) ++i;
        if (i == count) {
            if (count == sizeof sites / sizeof *sites) abort();
            sites[count++] = (struct site){pc, size, 0};
        }
        ++sites[i].calls;
    }
    return memmove(to, from, size);
}

__attribute__((used, section("__DATA,__interpose")))
static const struct { void *replacement, *original; } moves = {trace_move, memmove};

__attribute__((destructor))
static void finish(void) {
    fprintf(stderr,"traced %zu sites\n",count);
    for (size_t i = 0; i < count; ++i)
        fprintf(stderr, "move %lu %zu %zu\n", (unsigned long)(sites[i].pc - first),
                sites[i].bytes, sites[i].calls);
}
