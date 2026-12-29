// Common qualification host for compiler-generated FP32 schedules.
// clang++ -std=c++20 -O3 -ffp-contract=off -fobjc-arc -I OUTPUT run.mm
//         -framework Foundation -framework Metal -o OUTPUT/run
#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#include <CommonCrypto/CommonDigest.h>
#include <simd/simd.h>
#include <arm_neon.h>
#include <algorithm>
#include <atomic>
#include <barrier>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <fstream>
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

int main(int argc,char **argv) {
    @autoreleasepool {
        check(argc==4||argc==5,"expected cpu|metal source.metal samples [output.bin]");
        const bool gpu=std::string(argv[1])=="metal";
        const int samples=std::atoi(argv[3]);
        check((gpu||std::string(argv[1])=="cpu") && samples>0 && samples<=100,"bad arguments");
        id<MTLDevice> device=nil;
        id<MTLCommandQueue> queue=nil;
        std::vector<id<MTLComputePipelineState>> kernels;
        if(gpu) {
            device=MTLCreateSystemDefaultDevice();
            queue=[device newCommandQueue];
            check(queue && device.hasUnifiedMemory,"Metal unified memory unavailable");
            NSError *err=nil;
            auto options=[MTLCompileOptions new];
            options.mathMode=MTLMathModeSafe;
            options.mathFloatingPointFunctions=MTLMathFloatingPointFunctionsPrecise;
            auto path=[NSString stringWithUTF8String:argv[2]];
            auto src=[NSString stringWithContentsOfFile:path encoding:NSUTF8StringEncoding error:&err];
            check(src!=nil,"missing Metal source");
            auto lib=[device newLibraryWithSource:src options:options error:&err];
            if(!lib){NSLog(@"%@",err);return 1;}
            for(unsigned k=0;k<kernel_count;++k) {
                auto fn=[lib newFunctionWithName:[NSString stringWithFormat:@"k%u",k]];
                check(fn!=nil,"missing kernel");
                auto pipeline=[device newComputePipelineStateWithFunction:fn error:&err];
                if(!pipeline){NSLog(@"%@",err);return 1;}
                kernels.push_back(pipeline);
            }
        }
        std::vector<id<MTLBuffer>> memory(std::size(sizes));
        std::vector<float*> ptr(std::size(sizes));
        auto allocate=[&](unsigned i) {
            size_t bytes=4*sizes[i];
            if(gpu) {
                memory[i]=[device newBufferWithLength:bytes options:MTLResourceStorageModeShared];
                ptr[i]=(float*)memory[i].contents;
            } else ptr[i]=(float*)malloc(bytes);
            check(ptr[i]!=nullptr,"buffer allocation failed");
        };
        allocate(0);
        check(fread(ptr[0],4,sizes[0],stdin)==sizes[0] && fgetc(stdin)==EOF,"wrong input size");
        for(int sample=0;sample<samples;++sample) @autoreleasepool {
            using Clock=std::chrono::steady_clock;
            auto start=Clock::now();
            for(size_t i=0;i<sizes[0];++i) check(sane(ptr[0][i]),"nonfinite input");
            for(unsigned i=1;i<ptr.size();++i) allocate(i);
            unsigned submissions=0, launches=0;
            double execution=0;
            if(gpu) {
                auto fault=[device newBufferWithLength:4 options:MTLResourceStorageModeShared];
                check(fault!=nil,"fault flag allocation failed");
                *(uint32_t*)fault.contents=0;
                id<MTLCommandBuffer> cmd=nil;
                id<MTLComputeCommandEncoder> enc=nil;
                size_t cost=0;
                auto flush=[&]{
                    if(!cmd) return;
                    [enc endEncoding]; [cmd commit]; [cmd waitUntilCompleted];
                    check(cmd.status==MTLCommandBufferStatusCompleted,"Metal execution failed");
                    execution+=cmd.GPUEndTime-cmd.GPUStartTime;
                    ++submissions;
                    check(!*(uint32_t*)fault.contents,"nonfinite Metal result");
                    enc=nil;cmd=nil;cost=0;
                };
                schedule([&](unsigned k,unsigned count,std::initializer_list<unsigned> buffers){
                    if(cost>=(1u<<24) || launches%256==0) flush();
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
                        if(!compute(k,lo,hi,p)) bad.store(true,std::memory_order_relaxed);
                        if(!lane) ++launches;
                        barrier.arrive_and_wait();
                    });
                };
                std::thread b(worker,1),c(worker,2),d(worker,3);
                worker(0);
                b.join();c.join();d.join();
                check(!bad.load(),"nonfinite CPU result");
            }
            const auto n=sizes[result_id];
            float *out=ptr[result_id];
            float rms=0;
            if(finish_norm) rms=std::sqrt(squares(out,n)/float(n));
            else for(size_t i=0;i<n;++i) check(sane(out[i]),"nonfinite output");
            check(sane(rms),"nonfinite norm");
            double seconds=std::chrono::duration<double>(Clock::now()-start).count();
            // Compare all output bytes after timing, including the field behind a norm.
            unsigned char digest[CC_SHA256_DIGEST_LENGTH];
            CC_SHA256(out,CC_LONG(4*n),digest);
            printf("{\"target\":\"%s\",\"seconds\":%.17g,\"device_seconds\":%.17g,"
                   "\"submissions\":%u,\"launches\":%u,\"rms\":%.17g,\"sha256\":\"",
                   gpu?device.name.UTF8String:"cpu4",seconds,execution,submissions,launches,double(rms));
            for(auto byte:digest) printf("%02x",byte);
            puts("\"}");fflush(stdout);
            if(sample+1==samples && argc==5) {
                std::ofstream file(argv[4],std::ios::binary);
                file.write(reinterpret_cast<char*>(out),4*n);
                check(bool(file),"output write failed");
            }
            for(unsigned i=1;i<ptr.size();++i) {
                if(gpu) memory[i]=nil;
                else free(ptr[i]);
            }
        }
        if(!gpu) free(ptr[0]);
    }
}
