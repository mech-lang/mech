// Exercise consecutive invocations on the same compiled device and input
// storage. Input records contain a one-byte expected status, a complete
// frame and, on success, the expected bytes of the output field.
#include "../../src/array_aot/fp32/context.hpp"

int main(int argc,char **argv) {
    @autoreleasepool {
        check(argc==3,"expected cpu|metal source.metal");
        const bool gpu=std::string(argv[1])=="metal";
        check(gpu||std::string(argv[1])=="cpu","unknown target");
        Fp32Context context(gpu,argv[2]);
        std::vector<float> published;
        unsigned passed=0,refused=0,submissions=0;
        while(true) @autoreleasepool {
            int expected=fgetc(stdin);
            if(expected==EOF) break;
            check(fread(context.ptr[0],4,sizes[0],stdin)==sizes[0],"partial input");
            const auto prior=published;
            unsigned calls=0;
            Fp32Context::Stats stats;
            auto error=context.invoke(stats,[&](const float *out,size_t n,float){
                ++calls;
                published.assign(out,out+n);
            });
            check(stats.launches>0,"missing dispatch");
            check(gpu ? stats.submissions>0 : stats.submissions==0,"missing device submission");
            submissions+=stats.submissions;
            if(expected==0) {
                check(!error&&calls==1,"successful output required");
                std::vector<float> reference(sizes[result_id]);
                check(fread(reference.data(),4,reference.size(),stdin)==reference.size(),"partial reference");
                check(published.size()==reference.size()&&
                      !memcmp(published.data(),reference.data(),4*reference.size()),"wrong bytes");
                ++passed;
            } else {
                const char *reason=expected==2 ? "nonfinite norm" :
                    (gpu ? "nonfinite Metal result":"nonfinite CPU result");
                check(error&&!strcmp(error,reason)&&!calls,"unexpected publication or arithmetic error");
                check(!prior.empty()&&prior.size()==published.size()&&
                      !memcmp(prior.data(),published.data(),4*prior.size()),"changed prior bytes");
                ++refused;
            }
        }
        check(feof(stdin)&&passed>=2,"missing retry");
        printf("{\"valid\":%u,\"refused\":%u,\"submissions\":%u}\n",passed,refused,submissions);
    }
}
