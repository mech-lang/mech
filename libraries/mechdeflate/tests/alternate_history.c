// The same program is compiled with two workers and with history disabled.
// Count native thread starts only during the invocation.
#include "alternate.h"
#include <assert.h>
#include <pthread/introspection.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static pthread_introspection_hook_t previous;
static _Atomic unsigned starts;

static void count_thread(unsigned event, pthread_t thread, void *addr, size_t size) {
    if (event == PTHREAD_INTROSPECTION_THREAD_START)
        atomic_fetch_add_explicit(&starts, 1, memory_order_relaxed);
    if (previous) previous(event, thread, addr, size);
}

int main(void) {
    previous = pthread_introspection_hook_install(count_thread);
    uint32_t size;
    while (fread(&size, sizeof(size), 1, stdin) == 1) {
        assert(size <= (1u << 23));
        const size_t room = size * 2 + 1024;
        uint8_t *input = malloc(size + 1), *prefix = malloc(room);
        assert(input && prefix && fread(input, 1, size, stdin) == size);
        for (uint32_t entry = 1; entry <= 2; ++entry) {
            alternate_context_v1 *ctx = NULL;
            alternate_result_v1 result;
            assert(!alternate_context_create_level_v1(entry, UINT64_MAX,
                    UINT64_C(1) << 30, UINT64_C(1) << 20, &ctx).class_code);
            assert(!alternate_result_init_v1(&result).class_code);
            atomic_store(&starts, 0);
            alternate_status_v1 status = alternate_invoke_v1(ctx,
                    (alternate_loan_v1){input, size, size},
                    (alternate_loan_v1){prefix, 0, room}, &result);
            unsigned workers = atomic_load(&starts);
            if (status.class_code) {
                fprintf(stderr, "entry %u, size %u, class %llu, status %llu, origin %llu\n",
                        entry, size, status.class_code, status.native_status, status.native_origin);
                return 1;
            }
            alternate_loan_v1 v = alternate_result_view_v1(&result);
            assert(v.data && v.len && v.len <= v.capacity && v.len <= UINT32_MAX);
            uint32_t header[] = {workers, (uint32_t)v.len};
            assert(fwrite(header, sizeof header, 1, stdout) == 1);
            assert(fwrite(v.data, 1, v.len, stdout) == v.len);
            assert(!alternate_result_release_v1(&result).class_code);
            alternate_context_destroy_v1(ctx);
        }
        free(prefix);
        free(input);
    }
    return ferror(stdin) || fflush(stdout);
}
