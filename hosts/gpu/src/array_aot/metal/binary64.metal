// Finite binary64 operations with integer rounding. Values travel as raw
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
    // Work in units of the least significant bit of the larger
    // operand. Subnormals have the same scale as exponent field 1.
    ulong x = a & ~SIGN64, y = b & ~SIGN64;
    uint e = uint(max(x,y) >> 52), f = uint(min(x,y) >> 52);
    if (e == 2047) return FAULT64;
    ulong l = (max(x,y) & (HIDDEN64-1)) | (ulong(e != 0) << 52);
    ulong r = (min(x,y) & (HIDDEN64-1)) | (ulong(f != 0) << 52);
    e = max(e,1u);
    uint shift = min(e - max(f,1u),56u);
    r <<= 3;
    ulong high = r >> shift;
    high |= ulong((high << shift) != r);
    ulong sign = (x < y ? b : a) & SIGN64;
    ulong v = (l << 3) + (((a^b) & SIGN64) ? 0ul-high : high);
    if (v == 0) return a & b & SIGN64;
    // Normalize to bit 56 unless the result must be subnormal.
    // The extra bit also covers a carry from addition.
    uint k = min(uint(clz(v))-7u,e);
    v <<= k;
    ulong rounded = (v + 7 + ((v >> 4) & 1)) >> 4;
    return sign | ((ulong(e-k) << 52) + rounded);
}
inline ulong sub64(ulong a, ulong b) { return add64(a, b ^ SIGN64); }
// High limb of a product of two significands (at most 54 bits).
// The cross products plus the carry fit in 55 bits.
inline ulong high64(ulong x, ulong y) {
    ulong cross = (x >> 32)*uint(y) + (y >> 32)*uint(x) + mulhi(uint(x), uint(y));
    return (x >> 32)*(y >> 32) + (cross >> 32);
}
inline ulong mul64(ulong a, ulong b) {
    // +1 preserves all bits, including negative zero and the fault marker.
    if (b == 0x3ff0000000000000ul) return a;
    if (invalid64(a) || invalid64(b)) return FAULT64;
    ulong sign = (a^b) & SIGN64;
    if (!(a << 1) || !(b << 1)) return sign;
    Parts64 x = parts64(a), y = parts64(b);
    ulong hi = high64(x.m,y.m);
    ulong lo = x.m*y.m;
    uint carry = uint(hi >> 41);
    uint k = 49 + carry;
    return rounded64(sign, x.e+y.e+int(carry), (hi << (64-k)) | jam64(lo,k));
}
inline ulong restoringDiv64(ulong a, ulong b) {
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
inline ulong restoringSqrt64(ulong a) {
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

// Guess a quotient digit using the top 24 bits. Subtraction of the
// product is modulo 2^64. A negative residual gives a negative digit
// at the following step. Only the final integer certificate is trusted.
inline ulong digit64(ulong rem, float scale) {
    return ulong(long(int(rint(float(int(rem >> 30)) * scale))));
}
inline ulong div64(ulong a, ulong b) {
    if (invalid64(a) || invalid64(b) || !(b << 1)) return FAULT64;
    ulong sign = (a^b) & SIGN64;
    if (!(a << 1)) return sign;
    Parts64 x = parts64(a), y = parts64(b);
    int k = int(x.m < y.m);
    ulong u = x.m << k, v = y.m;
    // Form 53 fractional bits in groups of 18, 18 and 17.
    float scale = 0x1p18f / float(uint(v >> 30));
    ulong q = digit64(u, scale);
    ulong r = (u << 18) - q*v;
    ulong d = digit64(r, scale);
    q = (q << 18) + d;
    r = (r << 18) - d*v;
    q = (q << 17) + digit64(r, scale*0.5f);
    ulong low = u << 53;
    r = low - q*v;
    q = q - (r >> 63) + ulong(r >= v && !(r >> 63));
    // Certify 0 <= (u << 53) - q*v < v with both limbs, including
    // borrow. Limit q before relying on the significand multiplier.
    r = low - q*v;
    if ((q >> 53) != 1 || r >= v || high64(q,v) + ulong(low < r) != (u >> 11))
        return restoringDiv64(a,b);
    return rounded64(sign, x.e-y.e-k, (q << 2) | ulong(r != 0));
}
inline ulong sqrt64(ulong a) {
    if (!(a << 1)) return a;
    if (invalid64(a) || (a & SIGN64)) return FAULT64;
    Parts64 x = parts64(a);
    int odd = x.e & 1;
    ulong u = x.m << odd;
    // The real root is in [1,2). Newton corrections use the residual
    // of the previous integer square at 16 then 34 fractional bits.
    float top = float(uint(u >> 30));
    float inv = rsqrt(top);
    ulong q = uint(rint(sqrt(top)*32.0f));
    ulong r = u - ((q*q) << 20);
    q = (q << 18) + ulong(long(int(rint(float(int(r >> 8))*inv))));
    r = (u << 16) - q*q;
    q = (q << 19) + ulong(long(int(rint(float(int(r >> 7))*(4.0f*inv)))));
    ulong low = u << 54;
    r = low - q*q;
    q = q - (r >> 63) + ulong(r > q*2 && !(r >> 63));
    // q^2 <= u << 54 < (q+1)^2. As in division, retain the guard
    // bit and jam the exact remainder for rounding and underflow.
    r = low - q*q;
    if ((q >> 53) != 1 || r > q*2 || high64(q,q) + ulong(low < r) != (u >> 10))
        return restoringSqrt64(a);
    return rounded64(0, (x.e-odd)/2, (q << 2) | ulong(r != 0));
}
