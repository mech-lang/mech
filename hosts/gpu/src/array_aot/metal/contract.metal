#include <metal_stdlib>
using namespace metal;
using Fragment = simdgroup_float8x8;

// Validate the two-lane-shuffle row grouping on the device before using it.
kernel void layout_check(device const float* src [[buffer(0)]],
                         device float* dst [[buffer(1)]],
                         ushort lane [[thread_index_in_simdgroup]]) {
    Fragment a;
    simdgroup_load(a, src, 8);
    dst[2*lane] = a.thread_elements()[0];
    dst[2*lane+1] = a.thread_elements()[1];
}

#define EACH(i,n) _Pragma("clang loop unroll(full)") for (ushort i = 0; i < (n); ++i)
inline float2 pair(Fragment f) {
    return float2(f.thread_elements()[0], f.thread_elements()[1]);
}

inline void validate(float2 x, device atomic_uint* fault) {
    if (any((as_type<uint2>(x) & 0x7f800000u) == 0x7f800000u))
        atomic_store_explicit(fault, 1u, memory_order_relaxed);
}

#if BOUNDED
constant bool check_terms [[function_constant(0)]];
// The second word selects a version. It never signals numerical failure.
// Every thread in a group reads the same, now immutable selection word.
kernel void input_bounds(device const uint4* left [[buffer(0)]],
                         device const uint4* right [[buffer(1)]],
                         device atomic_uint* status [[buffer(2)]],
                         uint i [[thread_position_in_grid]]) {
    constexpr uint split = ROWS * K / 4;
    if (i >= split + N * K / 4) return;
    uint4 bits = i < split ? left[i] : right[i - split];
    if (any((bits & 0x7fffffffu) > LIMIT_BITS))
        atomic_store_explicit(status+1, 1u, memory_order_relaxed);
}
#else
constant bool check_terms = true;
#endif

inline float2 checked(float2 x, device atomic_uint* fault) {
    if (check_terms) validate(x, fault);
    return x;
}

// Each SIMD group owns M blocks of 8 independent output rows. The reduction
// axis advances in stripes of 32. No intermediate crosses a threadgroup.
kernel void contract(device const float* left [[buffer(0)]],
                     device const float* right [[buffer(1)]],
                     device const float* last [[buffer(2)]],
                     device float* dst [[buffer(3)]],
                     device atomic_uint* fault [[buffer(4)]],
                     uint block [[threadgroup_position_in_grid]],
                     ushort lane [[thread_index_in_simdgroup]],
                     ushort sg [[simdgroup_index_in_threadgroup]]) {
#if BOUNDED
    if (check_terms != bool(atomic_load_explicit(fault+1, memory_order_relaxed))) return;
#endif
    uint begin = (block * 4 + sg) * M * 8;
    Fragment x[M][K/8], y[M][D/8];
    float high[M], low[M], sum[M];
    EACH(i,M) {
        high[i] = -INFINITY;
        low[i] = INFINITY;
        sum[i] = 0;
        EACH(j,K/8) simdgroup_load(x[i][j], left+(begin+i*8)*K+j*8, K);
        EACH(j,D/8) y[i][j] = make_filled_simdgroup_matrix<float,8,8>(0.f);
    }
    threadgroup float bTile[32*K];
#if CACHE_LAST
    threadgroup float cTile[32*D];
#endif
    for (uint base=0; base<N; base+=32) {
        threadgroup_barrier(mem_flags::mem_threadgroup);
        EACH(u,K/16) {
            uint a = u*128 + sg*32 + lane;
            ((threadgroup float4*)bTile)[a] = ((device const float4*)(right+base*K))[a];
        }
#if CACHE_LAST
        EACH(u,D/16) {
            uint a = u*128 + sg*32 + lane;
            ((threadgroup float4*)cTile)[a] = ((device const float4*)(last+base*D))[a];
        }
#endif
        threadgroup_barrier(mem_flags::mem_threadgroup);
        Fragment z[M][4];
        EACH(i,M) EACH(j,4) z[i][j] = make_filled_simdgroup_matrix<float,8,8>(0.f);
        EACH(k,K/8) EACH(j,4) {
            Fragment b;
            simdgroup_load(b, bTile+j*8*K+k*8, K, ulong2(0), true);
            EACH(i,M) simdgroup_multiply_accumulate(z[i][j], x[i][k], b, z[i][j]);
        }
        EACH(i,M) {
#if SHIFT
            float2 h = high[i];
            EACH(j,4) {
                float2 t = @OBSERVE@;
                if (check_terms) low[i] = min(low[i], min(t.x, t.y));
                h = max(h, t);
            }
            float m = max(h.x, h.y);
            m = max(m, simd_shuffle_xor(m, 1));
            m = max(m, simd_shuffle_xor(m, 8));
            float r = @RESCALE@;
            high[i] = m;
            EACH(k,D/8) EACH(e,2) y[i][k].thread_elements()[e] *= r;
#else
            float r = 1;
#endif
            float2 s = 0;
            EACH(j,4) {
                float2 v = pair(z[i][j]);
                if (check_terms) validate(v, fault);
                v = TRANSFORM(v);
                z[i][j].thread_elements()[0] = v.x;
                z[i][j].thread_elements()[1] = v.y;
                s += v;
            }
#if FACTOR
            float total = s.x + s.y;
            total += simd_shuffle_xor(total, 1);
            total += simd_shuffle_xor(total, 8);
            sum[i] = sum[i] * r + total;
#endif
        }
        EACH(j,4) EACH(k,D/8) {
            Fragment c;
#if CACHE_LAST
            simdgroup_load(c, cTile+j*8*D+k*8, D);
#else
            simdgroup_load(c, last+(base+j*8)*D+k*8, D);
#endif
            EACH(i,M) simdgroup_multiply_accumulate(y[i][k], z[i][j], c, y[i][k]);
        }
    }
#if SHIFT
    // Negative overflow in a maximum shift can be masked by exp.
    // Compare each lane's smallest term with the final row maximum.
    if (check_terms) {
        EACH(i,M) validate(float2(low[i] - high[i]), fault);
    }
#endif
#if FACTOR
    EACH(i,M) validate(float2(sum[i]), fault);
#endif
    EACH(i,M) EACH(k,D/8) {
#if FACTOR
        EACH(e,2) y[i][k].thread_elements()[e] COMBINE sum[i];
#endif
        validate(pair(y[i][k]), fault);
        simdgroup_store(y[i][k], dst+(begin+i*8)*D+k*8, D);
    }
}
