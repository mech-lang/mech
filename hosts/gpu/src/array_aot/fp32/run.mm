// Common qualification host for compiler-generated FP32 schedules.
// clang++ -std=c++20 -O3 -ffp-contract=off -fobjc-arc -I OUTPUT run.mm
//         -framework Foundation -framework Metal -o OUTPUT/run
#include "context.hpp"
#include <CommonCrypto/CommonDigest.h>
#include <fstream>

int main(int argc,char **argv) {
    @autoreleasepool {
        check(argc==4||argc==5,"expected cpu|metal source.metal samples [output.bin]");
        const bool gpu=std::string(argv[1])=="metal";
        const int samples=std::atoi(argv[3]);
        check((gpu||std::string(argv[1])=="cpu") && samples>0 && samples<=100,"bad arguments");
        Fp32Context context(gpu,argv[2]);
        check(fread(context.ptr[0],4,sizes[0],stdin)==sizes[0] && fgetc(stdin)==EOF,"wrong input size");
        for(int sample=0;sample<samples;++sample) @autoreleasepool {
            Fp32Context::Stats stats;
            const char *error=context.invoke(stats,[&](const float *out,size_t n,float rms) {
                const auto &[submissions,launches,execution,seconds]=stats;
                // Compare all output bytes after timing, including the field behind a norm.
                unsigned char digest[CC_SHA256_DIGEST_LENGTH];
                CC_SHA256(out,CC_LONG(4*n),digest);
                printf("{\"target\":\"%s\",\"seconds\":%.17g,\"device_seconds\":%.17g,"
                       "\"submissions\":%u,\"launches\":%u,\"rms\":%.17g,\"sha256\":\"",
                       gpu?context.device.name.UTF8String:"cpu4",seconds,execution,submissions,launches,double(rms));
                for(auto byte:digest) printf("%02x",byte);
                puts("\"}");fflush(stdout);
                if(sample+1==samples && argc==5) {
                    std::ofstream file(argv[4],std::ios::binary);
                    file.write(reinterpret_cast<const char*>(out),4*n);
                    check(bool(file),"output write failed");
                }
            });
            if(error) check(false,error);
        }
    }
}
