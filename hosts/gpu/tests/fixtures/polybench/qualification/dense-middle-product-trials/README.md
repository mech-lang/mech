# Ordered middle products in packed matrix chains

The archived profile binds the current 3mm Object to both strict C executables. Strict C expands the 24 middle-product terms and loads each left row's coefficients before its output-column loop. The selected compact compiler recomputes row and column addresses and broadcasts left coefficients within that reduction.

The paired layout writes the private middle product directly in adjacent reduction-row pairs. The final product consumes that layout in source order. The dense variants keep the middle result row-major and carry the two input addresses through the dot. The shared-header variant uses the same term with one entry edge into its reduction body. The backend trial treats the placed broadcast as one materialized definition when its two multiplies share the register.

Original and decoded results matched 600 targeted edge invocations per variant. The checks include zero and odd extents, row fringes, signed zero, cancellation, distinct quiet and signaling NaNs, bounded backing, and allocation refusal. The compiled Objects and timing workers changed only for 3mm. The first three trials checked six programs, and the backend trial checked nine.

| Reached work per 3mm call | Selected | Paired right operand | Carried dense addresses | Carried with shared header | Materialized broadcast |
| --- | ---: | ---: | ---: | ---: | ---: |
| Ordered reduction-body instructions | 41,136 | 32,052 | 37,728 | 37,536 | 35,976 |
| Reduction blocks reached | 1,520 | 800 | 1,400 | 1,400 | 1,400 |
| Integer multiplies | 1,696 | 26 | 26 | 26 | 26 |
| Integer compares | 1,043 | 101 | 111 | 111 | 111 |
| Combined load and replicate | 912 | 0 | 0 | 432 | 2,592 |
| Separate broadcasts | 1,920 | 0 | 2,592 | 2,160 | 0 |
| Lane multiplies | 6,048 | 10,800 | 6,048 | 6,048 | 6,048 |
| Ordered F64 vector additions | 10,800 | 10,800 | 10,800 | 10,800 | 10,800 |
| Input packing loads | 160 | 160 | 160 | 160 | 160 |
| Input packing stores | 160 | 160 | 160 | 160 | 160 |
| Arithmetic code bytes | 2,636 | 3,044 | 2,352 | 2,240 | 2,224 |
| Arithmetic frame bytes | 8,256 | 8,304 | 8,288 | 8,288 | 8,288 |

The paired layout removes 8,904 reduction-body instructions from the middle product and 180 from the final consumer. The dense address trial's 3,408 removed instructions are all in the middle product. All variants preserve the 10,800 ordered vector products and additions.

The materialized broadcast trial combined all 2,592 middle-product coefficient loads and replications. It still loads 24 coefficients for each of six column tiles per output row. Strict C loads the 24 coefficients once per row, and reuses them across its output columns.

Each ratio uses fresh strict C samples. Two independent confirmations are pooled per variant.

| Trial | Boundary | Previous Mech/C | Trial Mech/C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Paired right operand | Complete call | 1.032× | 1.039× | -0.64% | -7.83% to +9.61% |
| Paired right operand | Compiled entry | 1.215× | 1.495× | -18.77% | -23.11% to -8.57% |
| Carried dense addresses | Complete call | 0.997× | 1.207× | -17.41% | -23.89% to -13.66% |
| Carried dense addresses | Compiled entry | 1.280× | 1.552× | -17.50% | -23.38% to -1.02% |
| Carried with shared header | Complete call | 1.029× | 1.281× | -19.63% | -28.14% to -14.29% |
| Carried with shared header | Compiled entry | 1.261× | 1.662× | -24.13% | -29.13% to -15.64% |
| Materialized broadcast | Complete call | 0.973× | 1.989× | -51.05% | -53.76% to -31.07% |
| Materialized broadcast | Compiled entry | 1.277× | 1.600× | -20.15% | -26.82% to -10.40% |

## Executable layout controls

The relinked diagnostics compare both arithmetic bodies at one address with identical surrounding executable text. The ordinary workers above supply the production comparisons.

| Trial | Boundary | Original body / C | Alternative body / C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Paired right operand | Complete call | 0.995× | 0.978× | +1.65% | -10.21% to +8.78% |
| Paired right operand | Compiled entry | 1.561× | 1.512× | +3.23% | -13.23% to +17.21% |
| Carried dense addresses | Complete call | 0.959× | 0.938× | +2.19% | -4.23% to +17.23% |
| Carried dense addresses | Compiled entry | 1.311× | 1.195× | +9.70% | +0.56% to +17.96% |
| Carried with shared header | Complete call | 0.947× | 1.135× | -16.61% | -20.24% to -11.62% |
| Carried with shared header | Compiled entry | 1.301× | 1.765× | -26.25% | -29.76% to -19.04% |
| Materialized broadcast | Complete call | 1.101× | 2.143× | -48.64% | -56.01% to -17.78% |
| Materialized broadcast | Compiled entry | 1.326× | 1.333× | -0.57% | -5.72% to +7.39% |

The padding control compared the same reached body at the same address. The text changed only in the following 284 bytes. Each internal branch target stayed inside the body. Filling the tail with NOPs changed the complete-call ratio from 0.914× to 1.202× C (-23.96%) and the entry ratio from 1.314× to 1.724× C (-23.80%). The timing experiment leaves the hardware mechanism for the shift unresolved.

The two warm profiles sample the right producer, left producer and final consumer separately. In the selected Object, 1,193 of 2,550 samples in packed arithmetic landed in the middle reduction. The paired and carried Objects recorded 1,014 of 2,301 and 1,121 of 2,427 respectively. These fractions locate reached hot loops.

The selected compiler keeps the established packed numerical function. The fully combined broadcast trial still slowed complete calls with both bodies at the same address. The next schedule to test is reuse of each coefficient across more independent columns. That removes repeated loads while keeping each output’s reduction order.

No holdout timing entered these comparisons. All raw observations, strict C controls, original and decoded Objects, and reached instructions are preserved with their fingerprints.
