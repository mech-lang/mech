// Binary32 and binary64 share one normalized significand. WGSL floating
// operations may flush denormals or approximate division. Work on raw words
// throughout the kernel and round once on the way back to storage.
// WIDE, OP and the entry-point workgroup size are set by the plan.
alias Words = vec2<u32>; // low, high
const HIDDEN = 0x00800000u; // bit 55, leaving three guard bits for binary64
const SIGN = 0x80000000u;
const ZERO = Words(0u);

struct Number {
    sign: u32,
    exponent: i32,
    sig: Words,
}

fn add(a: Words, b: Words) -> Words {
    let low = a.x + b.x;
    return Words(low, a.y + b.y + select(0u, 1u, low < a.x));
}

fn sub(a: Words, b: Words) -> Words {
    return Words(a.x - b.x, a.y - b.y - select(0u, 1u, a.x < b.x));
}

fn smaller(a: Words, b: Words) -> bool {
    return a.y < b.y || (a.y == b.y && a.x < b.x);
}

fn twice(a: Words) -> Words {
    return Words(a.x << 1u, (a.y << 1u) | (a.x >> 31u));
}

// Keep a sticky low bit iff any discarded bit is nonzero.
fn shift_right(a: Words, n: u32) -> Words {
    if n >= 64u { return Words(select(0u, 1u, any(a != ZERO)), 0u); }
    var v = a;
    var k = n;
    if k >= 32u {
        v = Words(a.y | select(0u, 1u, a.x != 0u), 0u);
        k -= 32u;
    }
    if k == 0u { return v; }
    let lost = (v.x << (32u - k)) != 0u;
    return Words((v.x >> k) | (v.y << (32u - k)) | select(0u, 1u, lost), v.y >> k);
}

fn normalize(value: Number) -> Number {
    var v = value;
    if all(v.sig == ZERO) { return v; }
    if v.sig.y >= (HIDDEN << 1u) {
        v.sig = shift_right(v.sig, 1u);
        v.exponent += 1;
    }
    while v.sig.y < HIDDEN {
        v.sig = twice(v.sig);
        v.exponent -= 1;
    }
    return v;
}

fn unpack(raw: Words) -> Number {
    var biased = (raw.y >> 23u) & 255u;
    var sig = Words(0u, raw.y & (HIDDEN - 1u));
    if WIDE {
        biased = (raw.y >> 20u) & 2047u;
        sig = Words(raw.x << 3u, ((raw.y & 0xfffffu) << 3u) | (raw.x >> 29u));
    }
    if biased != 0u { sig.y |= HIDDEN; }
    let e = i32(max(1u, biased)) - select(127, 1023, WIDE);
    return normalize(Number(raw.y & SIGN, e, sig));
}

fn pack(v: Number) -> Words {
    if all(v.sig == ZERO) { return Words(0u, v.sign); }
    let bias = select(127, 1023, WIDE);
    if v.exponent > bias {
        // Infinity is an internal error sentinel, checked before publication.
        return Words(0u, select(0x7f800000u, 0x7ff00000u, WIDE));
    }
    // First align subnormals. Rounding can carry into the next exponent,
    // including from the largest subnormal to the smallest normal.
    let e = max(v.exponent, 1 - bias);
    let sig = shift_right(v.sig, u32(e - v.exponent));
    var kept = Words(sig.y, 0u);
    var tail = sig.x;
    var midpoint = SIGN;
    if WIDE {
        kept = Words((sig.x >> 3u) | (sig.y << 29u), sig.y >> 3u);
        tail = sig.x & 7u;
        midpoint = 4u;
    }
    if tail > midpoint || (tail == midpoint && (kept.x & 1u) != 0u) {
        kept = add(kept, Words(1u, 0u));
    }
    // The hidden bit supplies the remaining one in the biased exponent.
    let scale = u32(e + bias - 1);
    if WIDE { return Words(kept.x, v.sign | ((scale << 20u) + kept.y)); }
    return Words(0u, v.sign | ((scale << 23u) + kept.x));
}

fn sum(a: Number, b: Number) -> Number {
    if all(a.sig == ZERO) && all(b.sig == ZERO) {
        return Number(a.sign & b.sign, 0, ZERO);
    }
    if all(a.sig == ZERO) { return b; }
    if all(b.sig == ZERO) { return a; }
    var hi = a;
    var lo = b;
    if a.exponent < b.exponent || (a.exponent == b.exponent && smaller(a.sig, b.sig)) {
        hi = b;
        lo = a;
    }
    let aligned = shift_right(lo.sig, u32(hi.exponent - lo.exponent));
    if a.sign == b.sign { hi.sig = add(hi.sig, aligned); }
    else { hi.sig = sub(hi.sig, aligned); }
    if all(hi.sig == ZERO) { hi.sign = 0u; }
    return normalize(hi);
}

fn product(a: Number, b: Number) -> Number {
    // Accumulate a.sig * b.sig / 2^55 low bit first. Each addend has
    // at least three trailing zeros so an earlier sticky bit is preserved.
    var total = ZERO;
    var bits = b.sig;
    for (var i = 0u; i < 56u; i++) {
        if (bits.x & 1u) != 0u { total = add(total, a.sig); }
        bits = Words((bits.x >> 1u) | (bits.y << 31u), bits.y >> 1u);
        if i < 55u { total = shift_right(total, 1u); }
    }
    return normalize(Number(a.sign ^ b.sign, a.exponent + b.exponent, total));
}

fn quotient(a: Number, b: Number) -> Number {
    // The caller has rejected both signs of a zero divisor.
    var rem = a.sig;
    var e = a.exponent - b.exponent;
    if smaller(rem, b.sig) {
        rem = twice(rem);
        e -= 1;
    }
    var q = ZERO;
    for (var i = 0u; i < 56u; i++) {
        q = twice(q);
        if !smaller(rem, b.sig) {
            rem = sub(rem, b.sig);
            q.x |= 1u;
        }
        rem = twice(rem);
    }
    if any(rem != ZERO) { q.x |= 1u; }
    return Number(a.sign ^ b.sign, e, q);
}

@group(0) @binding(0) var<storage, read> lhs: array<u32>;
@group(0) @binding(1) var<storage, read> rhs: array<u32>;
@group(0) @binding(2) var<storage, read_write> result: array<u32>;

@compute @workgroup_size(WORKGROUP)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x * select(1u, 2u, WIDE);
    if i >= arrayLength(&result) { return; }
    var x = Words(0u, lhs[i]);
    var y = Words(0u, rhs[i]);
    if WIDE {
        x = Words(lhs[i], lhs[i+1u]);
        y = Words(rhs[i], rhs[i+1u]);
    }
    let a = unpack(x);
    var b = unpack(y);
    var z: Number;
    if OP == 2u { z = product(a, b); }
    else if OP == 3u { z = quotient(a, b); }
    else {
        if OP == 1u { b.sign ^= SIGN; }
        z = sum(a, b);
    }
    let out = pack(z);
    if WIDE {
        result[i] = out.x;
        result[i+1u] = out.y;
    } else { result[i] = out.y; }
}
