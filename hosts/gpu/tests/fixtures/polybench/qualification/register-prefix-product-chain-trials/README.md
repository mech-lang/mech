# Register reuse in a two-product epilogue chain

The selected compact compiler reuses each load from the right matrix across four output rows. These alternatives hold a prefix of one left row in registers across several output columns. They keep the intermediate private and preserve positive-zero initialization, the multiply operand order, ordered additions and both pointwise epilogues.

The initial schedule made all sixteen right vectors live before consuming them. Keeping each sum at its source position eliminated the vector spills. Interleaving independent output pairs then shared the tail coefficient and part of the coordinate work across four columns. No trial restored combined tail load and replication.

| Executed per standard 2mm call | Selected | Unscheduled | Source-placed sums | Two output pairs |
| --- | ---: | ---: | ---: | ---: |
| Integer compares | 1,928 | 357 | 357 | 213 |
| Integer multiplies | 2,496 | 96 | 96 | 96 |
| Combined load and replicate | 6,624 | 0 | 0 | 0 |
| Separate broadcasts | 2 | 1,762 | 1,762 | 1,186 |
| Scalar data loads | 0 | 1,504 | 1,504 | 928 |
| Packed data loads | 1,848 | 6,816 | 6,816 | 6,816 |
| Packed stack accesses | 0 | 1,682 | 0 | 0 |
| F64 vector multiplies | 6,960 | 6,960 | 6,960 | 6,960 |
| F64 vector additions | 6,816 | 6,816 | 6,816 | 6,816 |

The scheduled variants still read 256 scalar terms from the intermediate stack row. These loads read result data through the stack pointer. The packed stack access column counts separate register spills and reloads.

Each variant matched 816 targeted invocations across the original and decoded forms, including distinct quiet and signaling NaNs, signed zeros, zero and odd extents, the scratch bound, and allocation denial. 2mm was the only changed worker among the five focused programs.

| Trial | Boundary | Previous Mech/C | Trial Mech/C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Unscheduled prefix | Complete call | 1.473× | 1.403× | +5.03% | -6.55% to +18.52% |
| Unscheduled prefix | Compiled entry | 1.600× | 1.982× | -19.29% | -23.55% to -15.58% |
| Source-placed sums | Complete call | 1.387× | 1.308× | +6.08% | -4.51% to +13.50% |
| Source-placed sums | Compiled entry | 1.659× | 2.090× | -20.62% | -23.34% to -15.92% |
| Two interleaved output pairs | Complete call | 1.403× | 1.491× | -5.93% | -12.43% to +7.11% |
| Two interleaved output pairs | Compiled entry | 1.651× | 1.811× | -8.84% | -16.86% to +6.95% |

Two independent confirmations per variant used fresh strict C measurements. The selected compiler remains in use. The strongest source-placed entry regression persisted with both bodies linked at the same address and identical surrounding text (1.890× → 2.088× C, -9.49%, 95% interval -18.00% to -1.65%). The identical selected worker still varied when run under two labels (1.670× → 1.604× C, +4.11%, interval spanning zero). The executable layout receipt records both function starts and internal backedges.

## Current MVT complete-call attribution

The production worker measured 1.132× C in 48 balanced blocks (1.070× to 1.258×). The marked worker links the exact same Object and matches the live outputs. Each slice uses the strict C complete-call measurement as denominator. Independently calculated medians can differ from the overall result when summed. The probes describe costs within the complete-call boundary.

| Slice | Median / C complete call |
| --- | ---: |
| Binding and heap setup | 0.147× |
| Admission | 0.103× |
| Reservation | 0.029× |
| Numerical body and bias passes | 0.662× |
| Publication | Below marker resolution |
| Release and cleanup | 0.059× |

The marked worker was 0.948× the unmodified worker (0.878× to 1.027×). Binding and admission together represent a larger measured cost than reservation and release. The source-derived column check is a candidate for reducing the admission cost.

## Current packed 3mm profile

The current Object and byte-matched strict C kernels were sampled with two periods. The packed numerical function accounted for 2,550/2,578 Mech entry samples (98.9%). 733 samples landed at comparisons in the dense middle product. Those instruction addresses locate the hot loop. They do not establish the standalone cost of its comparisons. The selected packing of the sole left producer and its consumer executed as expected.

Profiles and candidate timing use the optimization set. The selected compiler and the existing published holdout measurements remain the scored results.
