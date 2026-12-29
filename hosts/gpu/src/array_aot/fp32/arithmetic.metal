#include <metal_stdlib>
using namespace metal;
inline bool sane(float x){ return isfinite(x); }
inline float root32(float x){ return precise::sqrt(x); }
inline float quotient(float a,float b){ return a/b; }
