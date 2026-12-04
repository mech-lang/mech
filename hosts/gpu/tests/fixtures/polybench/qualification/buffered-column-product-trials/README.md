# Tile accumulation from private producer dots

The admitted column product can place its completed producer dots in up to 512 bytes of compiler-owned storage. A consumer tile then keeps its sums in registers until they are complete. Geometry outside the buffer's bounds uses the existing streamed schedule. Each output adds terms in source order, beginning at positive zero. The original matrix sources, external entry points, output storage, and logical work charges are unchanged.

The first schedule replaces 420 paired result stores with 21 final stores and removes 420 paired loads across the numerical body. It introduces 228 scalar loads and broadcasts, 38 scalar stores for the producer values, and 209 reached address multiplications.

The second schedule reads pairs of producer values and uses by-element multiplication with carried coefficient addresses. Both tested schedules retain all 1,596 paired multiplies, 798 paired additions and 1,596 scalar additions. The second executes 2,109 paired loads and 21 paired stores, compared with 2,415 and 420 in the selected worker. It adds 38 private scalar stores, removes 19 reached integer address multiplications, and emits no separate vector broadcasts or SIMD frame accesses.

Each trial passed 2,088 exact comparisons across original and decoded programs with two source structures, dynamic shape thresholds, odd extents, signed zeros, exceptional values and allocation refusal. Only the ATAX workers changed. The first schedule regressed on complete calls. The second recovered the eliminated broadcasts and extra address work, but its measured timing effect is inconclusive at both boundaries. Neither trial establishes entry parity or a repeatable performance gain.

Selected compiler source commit `40d26c5ca4c976b3cb1c3bdc0183902736eba104`. Each component uses at least two independent 24-block confirmations with fresh strict C measurements. Targeted edge invocations compared original and decoded forms on variable geometry, exceptional terms, signed zero, bounded storage, and allocation denial. The scope audit qualified all 30 original and decoded programs per arm. Component timing covered changed optimization actors.

| Candidate | Program | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Paired 95% interval | Candidate/C 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Buffer completed producer dots | ATAX | Complete call | 0.866× | 0.940× | -7.90% | -11.36% to -2.13% | 0.886× to 0.974× |
| Buffer completed producer dots | ATAX | Compiled entry | 1.029× | 1.039× | -1.01% | -9.85% to +6.32% | 0.952× to 1.116× |
| Consume two buffered terms per step | ATAX | Complete call | 0.870× | 0.935× | -6.94% | -12.04% to +0.58% | 0.864× to 0.962× |
| Consume two buffered terms per step | ATAX | Compiled entry | 1.072× | 1.056× | +1.52% | -5.01% to +7.14% | 0.985× to 1.119× |

Run `python3 verify.py` to check the preserved artifacts and recompute the intervals.
