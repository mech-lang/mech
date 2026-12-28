// Finite binary64 operations using integer instructions. Values travel as raw
// IEEE bits. Exponent 2047 is a sticky error for checked finite expressions.
// Three extra bits carry guard, round and sticky through one rounding step.
#include <metal_stdlib>
using namespace metal;
constant ulong SIGN64 = 1ul << 63;
constant ulong HIDDEN64 = 1ul << 52;
constant ulong FAULT64 = 2047ul << 52;
inline bool invalid64(ulong x) { return (x & FAULT64) == FAULT64; }
inline ulong jam64(ulong x, uint k) {
    if (k == 0) return x;
    if (k >= 64) return ulong(x != 0);
    return (x >> k) | ulong((x << (64-k)) != 0);
}
struct Parts64 { ulong m; int e; };
inline Parts64 parts64(ulong a) {
    int e = int((a >> 52) & 2047);
    ulong m = a & (HIDDEN64 - 1);
    if (e != 0) return {m | HIDDEN64, e - 1023};
    if (m == 0) return {0, -1022};
    int k = int(clz(m)) - 11;
    return {m << k, -1022 - k};
}
// m's highest one is at bit 55. Rounding may promote a subnormal or
// advance the exponent. Form the encoding by addition to carry both cases.
inline ulong rounded64(ulong sign, int e, ulong m) {
    if (e < -1022) {
        m = jam64(m, uint(-1022 - e));
        e = -1022;
    }
    if (e > 1023) return FAULT64;
    ulong v = (m >> 3) + ulong((m & 7) > 4 || (m & 15) == 12);
    return sign | ((ulong(e + 1022) << 52) + v);
}
inline ulong add64(ulong a, ulong b) {
    if (invalid64(a) || invalid64(b)) return FAULT64;
    if ((a << 1) < (b << 1)) { ulong t=a; a=b; b=t; }
    if (!(b << 1)) return (a << 1) ? a : (a & b);
    Parts64 x = parts64(a), y = parts64(b);
    ulong l = x.m << 3, r = jam64(y.m << 3, uint(x.e-y.e));
    ulong sign = a & SIGN64;
    if ((a ^ b) & SIGN64) {
        if (l == r) return 0;
        int k = int(clz(l-r)) - 8;
        return rounded64(sign, x.e-k, (l-r) << k);
    }
    if ((l+r) >> 56) return rounded64(sign, x.e+1, jam64(l+r, 1));
    return rounded64(sign, x.e, l+r);
}
inline ulong sub64(ulong a, ulong b) { return add64(a, b ^ SIGN64); }
inline ulong mul64(ulong a, ulong b) {
    if (invalid64(a) || invalid64(b)) return FAULT64;
    ulong sign = (a^b) & SIGN64;
    if (!(a << 1) || !(b << 1)) return sign;
    Parts64 x = parts64(a), y = parts64(b);
    // Split at 32 bits. The two cross products together fit in 54 bits.
    ulong ll = ulong(uint(x.m)) * uint(y.m);
    ulong mid = (x.m >> 32)*uint(y.m) + (y.m >> 32)*uint(x.m) + (ll >> 32);
    ulong hi = (x.m >> 32)*(y.m >> 32) + (mid >> 32);
    ulong lo = (mid << 32) | uint(ll);
    uint carry = uint(hi >> 41);
    uint k = 49 + carry;
    return rounded64(sign, x.e+y.e+int(carry), (hi << (64-k)) | jam64(lo,k));
}
inline ulong div64(ulong a, ulong b) {
    if (invalid64(a) || invalid64(b) || !(b << 1)) return FAULT64;
    ulong sign = (a^b) & SIGN64;
    if (!(a << 1)) return sign;
    Parts64 x = parts64(a), y = parts64(b);
    int k = int(x.m < y.m);
    ulong rem = x.m << k, q = 0;
    for (int i=0; i<56; ++i) {
        bool bit = rem >= y.m;
        q = (q << 1) | ulong(bit);
        rem = (bit ? rem-y.m : rem) << 1;
    }
    return rounded64(sign, x.e-y.e-k, q | ulong(rem != 0));
}
inline ulong sqrt64(ulong a) {
    if (!(a << 1)) return a;
    if (invalid64(a) || (a & SIGN64)) return FAULT64;
    Parts64 x = parts64(a);
    int odd = x.e & 1;
    ulong src = x.m << (10+odd), rem = 0, q = 0;
    // Consume two radicand bits per binary digit. The first pair is 01,
    // 10 or 11. Each successful subtraction adds the next root bit.
    for (int i=0; i<56; ++i) {
        rem = (rem << 2) | (src >> 62);
        src <<= 2;
        ulong trial = (q << 2) | 1;
        bool bit = rem >= trial;
        if (bit) rem -= trial;
        q = (q << 1) | ulong(bit);
    }
    return rounded64(0, (x.e-odd)/2, q | ulong(rem != 0));
}
