// A prepared schedule can be invoked again after a checked arithmetic fault.
// Only successful invocations publish an output. Workspaces and fault flags
// are private to an invocation; the input and Metal pipelines are reusable.
#pragma once
#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#include <simd/simd.h>
#include <arm_neon.h>
#include <algorithm>
#include <atomic>
#include <barrier>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <string>
#include <thread>
#include <vector>

using Four = simd_float4;
static inline Four read4(const float *p) { Four x; memcpy(&x,p,sizeof x); return x; }
static inline void write4(float *p,Four x) { memcpy(p,&x,sizeof x); }
static inline bool sane(float x) { return std::isfinite(x); }
static inline bool sane(Four x) { return simd_all(simd_abs(x) <= FLT_MAX); }
static inline float root32(float x) { return std::sqrt(x); }
static inline Four root32(Four x) { return vsqrtq_f32(x); }
template<class T, class U> static inline auto quotient(T a, U b) { return a/b; }
#include "kernels.hpp"

static void check(bool ok, const char *why) {
    if (!ok) { fprintf(stderr,"%s\n",why); std::exit(1); }
}

// A balanced tree limits FP32 rounding on long arrays. The same operation
// finishes both schedules inside their timers on the host.
static float squares(const float *x,size_t n) {
    if(n>64) return squares(x,n/2)+squares(x+n/2,n-n/2);
    float part[64]={};
    for(size_t i=0;i<n;++i) part[i]=x[i]*x[i];
    for(int stride=32;stride;stride>>=1)
        for(int i=0;i<stride;++i) part[i]+=part[i+stride];
    return part[0];
}

struct Fp32Context {
    struct Stats {
        unsigned submissions=0, launches=0;
        double execution=0, seconds=0;
    };

    const bool gpu;
    id<MTLDevice> device=nil;
    id<MTLCommandQueue> queue=nil;
    std::vector<id<MTLComputePipelineState>> kernels;
    std::vector<id<MTLBuffer>> memory;
    std::vector<float*> ptr;

    Fp32Context(bool useMetal,const char *path):
        gpu(useMetal),memory(std::size(sizes)),ptr(std::size(sizes)) {
        if(gpu) {
            device=MTLCreateSystemDefaultDevice();
            queue=[device newCommandQueue];
            check(queue && device.hasUnifiedMemory,"Metal unified memory unavailable");
            NSError *err=nil;
            auto options=[MTLCompileOptions new];
            // Both the finite checks and their producers require safe
            // operations and precise floating-point functions.
            options.fastMathEnabled=NO;
            auto source=[NSString stringWithUTF8String:path];
            auto src=[NSString stringWithContentsOfFile:source encoding:NSUTF8StringEncoding error:&err];
            check(src!=nil,"missing Metal source");
            auto lib=[device newLibraryWithSource:src options:options error:&err];
            if(!lib){NSLog(@"%@",err);std::exit(1);}
            for(unsigned k=0;k<kernel_count;++k) {
                auto fn=[lib newFunctionWithName:[NSString stringWithFormat:@"k%u",k]];
                check(fn!=nil,"missing kernel");
                auto pipeline=[device newComputePipelineStateWithFunction:fn error:&err];
                if(!pipeline){NSLog(@"%@",err);std::exit(1);}
                kernels.push_back(pipeline);
            }
        }
        allocate(0);
    }

    Fp32Context(const Fp32Context&)=delete;
    Fp32Context& operator=(const Fp32Context&)=delete;
    ~Fp32Context() { if(!gpu) free(ptr[0]); }

    void allocate(unsigned i) {
        size_t bytes=4*sizes[i];
        if(gpu) {
            memory[i]=[device newBufferWithLength:bytes options:MTLResourceStorageModeShared];
            ptr[i]=(float*)memory[i].contents;
        } else ptr[i]=(float*)malloc(bytes);
        check(ptr[i]!=nullptr,"buffer allocation failed");
    }

    struct Scratch {
        Fp32Context& context;
        ~Scratch() {
            for(unsigned i=1;i<context.ptr.size();++i) {
                if(context.gpu) context.memory[i]=nil;
                else free(context.ptr[i]);
                context.ptr[i]=nullptr;
            }
        }
    };

    template<class Publish> const char *invoke(Stats &stats,Publish publish) {
        stats={};
        auto &[submissions,launches,execution,seconds]=stats;
        using Clock=std::chrono::steady_clock;
        auto start=Clock::now();
        for(size_t i=0;i<sizes[0];++i) if(!sane(ptr[0][i])) return "nonfinite input";
        Scratch scratch{*this};
        for(unsigned i=1;i<ptr.size();++i) allocate(i);
        if(gpu) {
            auto fault=[device newBufferWithLength:4 options:MTLResourceStorageModeShared];
            check(fault!=nil,"fault flag allocation failed");
            *(uint32_t*)fault.contents=0;
            id<MTLCommandBuffer> cmd=nil;
            id<MTLComputeCommandEncoder> enc=nil;
            size_t cost=0;
            bool failed=false;
            auto flush=[&]{
                if(!cmd) return;
                [enc endEncoding]; [cmd commit]; [cmd waitUntilCompleted];
                check(cmd.status==MTLCommandBufferStatusCompleted,"Metal execution failed");
                execution+=cmd.GPUEndTime-cmd.GPUStartTime;
                ++submissions;
                failed=*(uint32_t*)fault.contents!=0;
                enc=nil;cmd=nil;cost=0;
            };
            schedule([&](unsigned k,unsigned count,std::initializer_list<unsigned> buffers){
                if(cost>=(1u<<24) || launches%256==0) flush();
                if(failed) return;
                if(!cmd) {
                    cmd=[queue commandBuffer];
                    enc=[cmd computeCommandEncoderWithDispatchType:MTLDispatchTypeSerial];
                    check(enc!=nil,"Metal encoder unavailable");
                    [enc setBuffer:fault offset:0 atIndex:8];
                }
                auto fn=kernels[k];
                [enc setComputePipelineState:fn];
                unsigned port=0;
                for(auto b:buffers) [enc setBuffer:memory[b] offset:0 atIndex:port++];
                [enc dispatchThreads:MTLSizeMake(count,1,1)
                   threadsPerThreadgroup:MTLSizeMake(std::min<NSUInteger>(128,fn.maxTotalThreadsPerThreadgroup),1,1)];
                cost+=count;
                ++launches;
            });
            flush();
            if(failed) return "nonfinite Metal result";
        } else {
            constexpr unsigned workers=4;
            std::barrier barrier(workers);
            std::atomic<bool> bad=false;
            auto worker=[&](unsigned lane) {
                schedule([&](unsigned k,unsigned count,std::initializer_list<unsigned> buffers){
                    float *p[8]={};
                    unsigned port=0;
                    for(auto b:buffers) p[port++]=ptr[b];
                    unsigned chunk=((count+workers*4-1)/(workers*4))*4;
                    unsigned lo=std::min(count,chunk*lane),hi=std::min(count,lo+chunk);
                    // A failed shard may have stopped before writing all
                    // its lanes. The barrier publishes the sticky fault to
                    // every reader before the following dispatch.
                    if(!bad.load(std::memory_order_relaxed) && !compute(k,lo,hi,p))
                        bad.store(true,std::memory_order_relaxed);
                    if(!lane) ++launches;
                    barrier.arrive_and_wait();
                });
            };
            std::thread b(worker,1),c(worker,2),d(worker,3);
            worker(0);
            b.join();c.join();d.join();
            if(bad.load()) return "nonfinite CPU result";
        }
        const auto n=sizes[result_id];
        float *out=ptr[result_id];
        float rms=0;
        if(finish_norm) rms=std::sqrt(squares(out,n)/float(n));
        else for(size_t i=0;i<n;++i) if(!sane(out[i])) return "nonfinite output";
        if(!sane(rms)) return "nonfinite norm";
        seconds=std::chrono::duration<double>(Clock::now()-start).count();
        publish(out,n,rms);
        return nullptr;
    }
};
