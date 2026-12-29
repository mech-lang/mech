#define _DARWIN_C_SOURCE
#include <dlfcn.h>
#include <inttypes.h>
#include <mach/arm/thread_status.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/time.h>
#include <sys/ucontext.h>

enum { SLOTS=1<<16 };
struct Hit { uintptr_t pc,lr; unsigned int count; sig_atomic_t stage; };
static struct Hit hits[SLOTS];
static volatile sig_atomic_t stage, overflow;
static uintptr_t begin;
static size_t width;
static void capture(int number, siginfo_t *info, void *frame) {
    (void)number; (void)info;
    ucontext_t *ctx=(ucontext_t *)frame;
    uintptr_t pc=__darwin_arm_thread_state64_get_pc(ctx->uc_mcontext->__ss);
    uintptr_t lr=__darwin_arm_thread_state64_get_lr(ctx->uc_mcontext->__ss);
    unsigned int hash=(unsigned int)((pc>>2) ^ ((lr>>2)*2654435761u) ^ ((unsigned int)stage*31u));
    for(unsigned int probe=0; probe<SLOTS; ++probe) {
        struct Hit *h=&hits[(hash+probe)&(SLOTS-1)];
        if(!h->pc || (h->pc==pc && h->lr==lr && h->stage==stage)) {
            h->pc=pc;h->lr=lr;h->stage=stage;++h->count;return;
        }
    }
    ++overflow;
}
void profile_stage(int value) { stage=value; }
void profile_start(void *code, size_t len, unsigned int micro) {
    begin=(uintptr_t)code;width=len;
    struct sigaction sa={0};
    sa.sa_sigaction=capture; sa.sa_flags=SA_SIGINFO|SA_RESTART;
    sigemptyset(&sa.sa_mask);
    if(sigaction(SIGALRM,&sa,0)) abort();
    struct itimerval time={.it_interval={0,micro},.it_value={0,micro}};
    if(setitimer(ITIMER_REAL,&time,0)) abort();
}
void profile_end(void) {
    struct itimerval off={0};
    if(setitimer(ITIMER_REAL,&off,0)) abort();
    sigset_t mask;sigemptyset(&mask);sigaddset(&mask,SIGALRM);
    if(sigprocmask(SIG_BLOCK,&mask,0)||overflow) abort();
    for(size_t n=0;n<SLOTS;++n) {
        const struct Hit *h=&hits[n];if(!h->pc) continue;
        Dl_info sym={0};dladdr((void*)h->pc,&sym);
        intptr_t off=(h->pc>=begin-4096&&h->pc<begin+width) ? (intptr_t)h->pc-(intptr_t)begin:-1;
        intptr_t ret=(h->lr>=begin&&h->lr<begin+width) ? (intptr_t)(h->lr-begin):-1;
        printf("%d %u %" PRIdPTR " %" PRIdPTR " %s\n",h->stage,h->count,off,ret,sym.dli_sname?sym.dli_sname:"unknown");
    }
}
