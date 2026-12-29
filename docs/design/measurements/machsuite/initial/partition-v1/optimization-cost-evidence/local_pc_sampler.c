/* Sample this standalone worker's main thread for diagnostic attribution. */
#include <dlfcn.h>
#include <inttypes.h>
#include <mach/mach.h>
#include <mach/thread_status.h>
#include <pthread.h>
#include <stdatomic.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <time.h>

static thread_t target;
static pthread_t sampler;
static _Atomic bool finished;
static uintptr_t pcs[8192];
static size_t samples;
static int failures;

static void *collect_pcs(void *unused) {
    (void)unused;
    const struct timespec interval = {0, 1200000};
    while (!atomic_load_explicit(&finished, memory_order_acquire) && samples < 8192) {
        nanosleep(&interval, NULL);
        if (thread_suspend(target) != KERN_SUCCESS) {
            failures++;
            break;
        }
        arm_thread_state64_t state = {0};
        mach_msg_type_number_t words = ARM_THREAD_STATE64_COUNT;
        kern_return_t read = thread_get_state(target, ARM_THREAD_STATE64,
                                               (thread_state_t)&state, &words);
        if (thread_resume(target) != KERN_SUCCESS) {
            failures++;
            break;
        }
        if (read == KERN_SUCCESS) {
            pcs[samples++] = arm_thread_state64_get_pc(state);
        } else {
            failures++;
        }
    }
    return NULL;
}

int diagnostic_profile_begin(void) {
    target = mach_thread_self();
    return pthread_create(&sampler, NULL, collect_pcs, NULL);
}

void diagnostic_profile_report(uintptr_t entry, size_t size) {
    atomic_store_explicit(&finished, true, memory_order_release);
    pthread_join(sampler, NULL);
    mach_port_deallocate(mach_task_self(), target);
    printf("profile-meta %zu %d 0x%" PRIxPTR " %zu\n", samples, failures, entry, size);
    for (size_t i = 0; i < samples; i++) {
        uintptr_t pc = pcs[i];
        Dl_info symbol = {0};
        if (pc >= entry && pc - entry < size) {
            printf("pc entry 0x%" PRIxPTR "\n", pc - entry);
        } else if (dladdr((void *)pc, &symbol) && symbol.dli_sname) {
            printf("pc %s 0x%" PRIxPTR "\n", symbol.dli_sname, pc - (uintptr_t)symbol.dli_saddr);
        } else {
            printf("pc unresolved 0x%" PRIxPTR "\n", pc);
        }
    }
}
