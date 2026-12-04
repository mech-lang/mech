# Ordered streamed matrix-vector products

The selected and experimental compiler arms use the same compact calling contract and source programs. The changes target nonescaping single-column products whose producer uses ordered F64 dots. The paired-accumulator experiment also reaches the fixed-row dot helper used by Cholesky. The other 29 programs in the streamed-product variants retain byte-identical original and decoded Objects and timing workers.

The packed producer accumulators remove 756 reached ATAX instructions in the paired-dot loop. Passing checked arguments directly removes eight shape-packet stores and five reloads. Reusing the same matrix address and extent reduces 38 address multiplications to 19. Keeping sixteen coefficient registers live removes 288 matrix loads, with three scalar FP saves and restores per call. The changes preserve positive-zero initialization, original F64 term order, and all result bits in the edge corpus.

Keeping twelve output pairs live until final publication removes 228 result loads and 228 result stores. The arithmetic compiler introduces 400 vector stack accesses. Scheduling coefficient loads after the suffix loop cuts the new stack accesses to 319. All arms retain the same 1,596 paired multiplications and ordered per-output additions in the standard call. The original and decoded workers have identical reached counts.

The eight-pair version removes 152 result loads and 152 result stores, with zero vector stack loads or stores and three scalar FP saves and restores. Its first independent confirmation put compiled entry at 0.952× C. The second put it at 1.045× C. Two further independent confirmations kept the executable identities and the protocol fixed. Across all four, the entry moved from 1.039× to 1.046× C and its paired interval crossed zero. Complete calls remained below C in that pooled comparison. The experiment archive preserves the source and measurements for all seven candidates.

Selected compiler source commit `40d26c5ca4c976b3cb1c3bdc0183902736eba104`. Each component uses at least two independent 24-block confirmations with fresh strict C measurements. Targeted edge invocations compared original and decoded forms on variable geometry, exceptional terms, signed zero, bounded storage, and allocation denial. The scope audit qualified all 30 original and decoded programs per arm. Component timing covered changed optimization actors.

| Candidate | Program | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Paired 95% interval | Candidate/C 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Pack two ordered producer accumulators | ATAX | Complete call | 0.846× | 0.852× | -0.74% | -8.60% to +5.88% | 0.806× to 0.931× |
| Pack two ordered producer accumulators | Cholesky | Complete call | 0.965× | 0.947× | +1.93% | -1.89% to +4.73% | 0.927× to 0.985× |
| Pack two ordered producer accumulators | ATAX | Compiled entry | 1.008× | 0.992× | +1.67% | -6.81% to +7.64% | 0.952× to 1.073× |
| Pack two ordered producer accumulators | Cholesky | Compiled entry | 0.900× | 0.908× | -0.88% | -4.03% to +1.60% | 0.864× to 0.945× |
| Pass stream arguments in registers | ATAX | Complete call | 0.955× | 0.988× | -3.34% | -9.67% to +3.49% | 0.909× to 1.018× |
| Pass stream arguments in registers | ATAX | Compiled entry | 1.089× | 1.056× | +3.12% | -7.67% to +12.84% | 0.992× to 1.132× |
| Share the matrix address and extent | ATAX | Complete call | 0.883× | 0.867× | +1.88% | -4.45% to +11.26% | 0.827× to 0.929× |
| Share the matrix address and extent | ATAX | Compiled entry | 0.999× | 1.041× | -4.02% | -10.82% to +3.97% | 0.984× to 1.121× |
| Reuse producer coefficient registers | ATAX | Complete call | 0.890× | 0.880× | +1.08% | -6.19% to +8.37% | 0.817× to 0.938× |
| Reuse producer coefficient registers | ATAX | Compiled entry | 1.025× | 1.033× | -0.77% | -8.28% to +7.63% | 0.946× to 1.114× |
| Carry output accumulators in registers | ATAX | Complete call | 0.856× | 0.873× | -1.95% | -9.20% to +5.63% | 0.830× to 0.938× |
| Carry output accumulators in registers | ATAX | Compiled entry | 1.025× | 1.056× | -2.93% | -9.74% to +3.20% | 1.029× to 1.119× |
| Update retained outputs after the suffix | ATAX | Complete call | 0.899× | 0.881× | +2.05% | -5.56% to +7.92% | 0.821× to 0.947× |
| Update retained outputs after the suffix | ATAX | Compiled entry | 1.063× | 1.089× | -2.34% | -9.82% to +2.95% | 1.023× to 1.150× |
| Bound live output and coefficient registers | ATAX | Complete call | 0.927× | 0.929× | -0.19% | -6.27% to +3.40% | 0.879× to 0.987× |
| Bound live output and coefficient registers | ATAX | Compiled entry | 1.039× | 1.046× | -0.69% | -5.59% to +5.16% | 0.991× to 1.084× |

Run `python3 verify.py` to check the preserved artifacts and recompute the intervals.
