
// Blocks (p,q) with p <= q on the same anti-diagonal have disjoint
// participants. Every output visits source blocks in increasing order.
inline uint slot(uint base, uint c, uint a, uint b) {
    return base + (c*B+b)*B+a;
}
kernel void interact(const device ulong* frame [[buffer(0)]],
                     const device ulong* state [[buffer(1)]],
                     device ulong* values [[buffer(2)]],
                     device atomic_uint* failure [[buffer(3)]],
                     constant uint2& wave [[buffer(4)]],
                     uint id [[thread_position_in_grid]]) {
    uint tile = id/(B*B), p = wave.x + tile, q = wave.y-p;
    uint a = id%B, b = (id/B)%B;
    uint i = p*B+a, j = q*B+b;
    if (j >= N || i > j) return;
    // The diagonal covers every row once per snapshot. A failed guard
    // discards the entire tentative result and retries the ordinary fold.
    if (i == j) {
        bool miss = frame[COLUMN+i] != frame[COLUMN] ||
                    (frame[COLUMN+i] & ~SIGN64) > WEIGHT_MAX;
        for (uint c=0; c<W; ++c) miss |= (state[i*W+c] & ~SIGN64) > ROW_MAX;
        if (miss) atomic_fetch_or_explicit(failure,2u,memory_order_relaxed);
    }
    uint base = tile*W*B*B;
    @TERMS@
}
kernel void accumulate(const device ulong* values [[buffer(0)]],
                       device ulong* sums [[buffer(1)]],
                       constant uint2& wave [[buffer(2)]],
                       uint id [[thread_position_in_grid]]) {
    uint i = wave.x*B + id/W;
    if (i >= N) return;
    uint c = id%W, p = i/B, q = wave.y-p;
    uint base = (min(p,q)-wave.x)*W*B*B;
    ulong s = q == 0 ? 0ul : sums[i*W+c];
    uint a = i%B, end = min(B,N-q*B);
    // Signed zero in a term has no effect on a finite sum starting at +0.
    for (uint b=0; b<end; ++b) {
        bool reverse = p > q || (p == q && a > b);
        ulong x = reverse ? values[slot(base,c,b,a)] ^ SIGN64 : values[slot(base,c,a,b)];
        s = add64(s,x);
    }
    sums[i*W+c] = s;
}
kernel void publish(const device ulong* frame [[buffer(0)]],
                    const device ulong* state [[buffer(1)]],
                    device ulong* nextState [[buffer(2)]],
                    device atomic_uint* failure [[buffer(3)]],
                    uint i [[thread_position_in_grid]]) {
    if (i >= N) return;
    bool bad = false;
    ulong sums[W];
    for (uint c=0; c<W; ++c) sums[c] = nextState[i*W+c];
    @UPDATE@
