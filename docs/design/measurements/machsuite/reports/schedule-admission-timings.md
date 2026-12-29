# MachSuite timings for Mech `c9e7c9fb9c`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `16d8b4a02e` and `c9e7c9fb9c` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.074× → 1.073× | +0.1% | 14/30 | 1.123× → 1.120× | +0.2% | 13/30 |
| Frozen holdout | 3.136× → 3.131× | +0.2% | 1/9 | 3.124× → 3.120× | +0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.674× → 2.625× | +1.9% | 2.496× → 2.593× | -3.8% |
| Stencil 2D, stock | 1.948× → 2.006× | -2.9% | 2.476× → 2.460× | +0.7% |
| SpMV ELLPACK, small | 1.602× → 1.794× | -10.7% | 1.600× → 1.567× | +2.1% |
| SpMV CRS, stock | 1.661× → 1.725× | -3.7% | 1.380× → 1.518× | -9.1% |
| MD KNN, small | 1.623× → 1.637× | -0.9% | 1.235× → 1.303× | -5.3% |
| SpMV CRS, small | 1.572× → 1.600× | -1.8% | 1.500× → 1.590× | -5.6% |
| MD Grid, small | 1.736× → 1.522× | +14.1% | 1.484× → 1.359× | +9.2% |
| Radix Sort, small | 1.481× → 1.499× | -1.2% | 1.451× → 1.470× | -1.3% |
| Stencil 2D, large | 1.306× → 1.329× | -1.7% | 1.556× → 1.581× | -1.6% |
| Needleman–Wunsch, small | 1.268× → 1.312× | -3.3% | 1.422× → 1.395× | +1.9% |
| Radix Sort, large | 1.300× → 1.287× | +0.9% | 1.317× → 1.324× | -0.6% |
| SpMV ELLPACK, large | 1.299× → 1.272× | +2.1% | 1.925× → 2.029× | -5.1% |
| SpMV CRS, large | 1.212× → 1.212× | 0.0% | 1.425× → 1.404× | +1.5% |
| Radix Sort, stock | 1.192× → 1.187× | +0.4% | 1.213× → 1.214× | -0.1% |
| MD Grid, stock | 1.148× → 1.181× | -2.7% | 1.155× → 1.096× | +5.4% |
| Backprop, small | 0.989× → 0.988× ✓ | +0.1% | 0.980× → 0.976× ✓ | +0.4% |
| Stencil 2D, small | 0.982× → 0.982× | 0.0% | 2.251× → 2.101× | +7.1% |
| Backprop, stock | 0.951× → 0.951× ✓ | 0.0% | 0.949× → 0.949× ✓ | +0.1% |
| Backprop, large | 0.949× → 0.949× ✓ | 0.0% | 0.947× → 0.947× ✓ | 0.0% |
| MD Grid, large | 0.980× → 0.927× ✓ | +5.7% | 0.970× → 0.923× ✓ | +5.1% |
| Stencil 3D, large | 0.945× → 0.921× ✓ | +2.6% | 0.907× → 0.905× ✓ | +0.2% |
| Merge Sort, small | 0.944× → 0.905× ✓ | +4.3% | 0.824× → 0.815× ✓ | +1.1% |
| Stencil 3D, small | 0.897× → 0.905× ✓ | -0.8% | 1.295× → 1.154× | +12.2% |
| MD KNN, large | 0.858× → 0.860× ✓ | -0.3% | 0.822× → 0.817× ✓ | +0.6% |
| MD KNN, stock | 0.821× → 0.806× ✓ | +1.8% | 0.900× → 0.931× ✓ | -3.3% |
| Merge Sort, stock | 0.577× → 0.582× ✓ | -1.0% | 0.560× → 0.559× ✓ | +0.3% |
| Stencil 3D, stock | 0.585× → 0.572× ✓ | +2.2% | 0.507× → 0.508× ✓ | -0.3% |
| Needleman–Wunsch, stock | 0.545× → 0.548× ✓ | -0.4% | 0.592× → 0.599× ✓ | -1.3% |
| Merge Sort, large | 0.513× → 0.512× ✓ | +0.2% | 0.503× → 0.504× ✓ | -0.3% |
| Needleman–Wunsch, large | 0.443× → 0.442× ✓ | +0.1% | 0.456× → 0.458× ✓ | -0.5% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.320× → 9.290× | +0.3% | 9.278× → 9.316× | -0.4% |
| AES | 8.138× → 8.191× | -0.6% | 9.533× → 9.666× | -1.4% |
| Viterbi | 8.074× → 8.061× | +0.2% | 8.111× → 8.127× | -0.2% |
| FFT Transpose | 6.604× → 6.667× | -0.9% | 6.412× → 6.390× | +0.3% |
| BFS Queue | 2.848× → 2.803× | +1.6% | 2.876× → 2.857× | +0.6% |
| BFS Bulk | 2.380× → 2.367× | +0.5% | 2.226× → 2.205× | +1.0% |
| GEMM Blocked | 2.244× → 2.239× | +0.2% | 2.066× → 2.057× | +0.5% |
| KMP | 1.743× → 1.743× | 0.0% | 1.740× → 1.736× | +0.2% |
| GEMM Cubic | 0.274× → 0.273× ✓ | +0.2% | 0.267× → 0.266× ✓ | +0.5% |

## Compiler evidence

The source already restricts schedule reuse to immutable input descriptors. Anchor their existing predicates before the outer loop so instruction selection does not rebuild the checks for each active origin. Loads from input payloads and failure branches still execute at the original points.

The original and decoded forms matched all 30 strict C references. There were 512 direct and packed memo checks, including a three-origin span ending at the physical limit, plus 162 linked recovery checks.

An additional 570 paired replay checks vary empty, first-active and last-active grids with shortened spans. Status, origin, output bytes, allocation attempts, request counts, copied bytes and subsequent valid calls agree.

Retain the descriptor placement change. Small improves 10.68% on complete calls and 9.86% at entry. Stock improves 3.48% on complete calls across the four placements despite the primary-only loss. Its entry estimate of +3.21% remains inconclusive. Large improves 4.80% and 5.10% and clears both parity bounds. No new joint parity crossing. All 57 instructions of the common wide loop remain free of stack loads. On the matched inputs, the inner repeated validation section executed 95, 256 and 801 times and now executes once per call.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## MD Grid placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First division matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.736× → 1.522× | +14.1% (+1.9% to +18.1%) | +14.1% (-4.0% to +20.2%) | +19.6% (+7.2% to +31.7%) | -3.6% (-8.2% to +6.6%) | +10.7% (+4.3% to +14.6%) |
| md-grid/small | Compiled entry | 1.484× → 1.359× | +9.2% (+1.8% to +22.2%) | +17.3% (+4.8% to +21.1%) | +11.8% (-4.2% to +23.0%) | +1.7% (-7.8% to +10.3%) | +9.9% (+4.0% to +14.5%) |
| md-grid/stock | Complete call | 1.148× → 1.181× | -2.7% (-9.8% to -0.4%) | +10.0% (+1.5% to +16.4%) | +5.4% (+0.9% to +11.0%) | +1.7% (-2.1% to +11.9%) | +3.5% (+0.3% to +6.3%) |
| md-grid/stock | Compiled entry | 1.155× → 1.096× | +5.4% (-5.7% to +18.4%) | -4.9% (-11.7% to +5.4%) | +2.4% (-1.4% to +7.9%) | +10.6% (-3.8% to +18.5%) | +3.2% (-1.5% to +8.5%) |
| md-grid/large | Complete call | 0.980× → 0.927× | +5.7% (+4.5% to +13.8%) | +3.5% (-4.1% to +5.3%) | +5.2% (-4.0% to +13.5%) | +4.8% (+4.1% to +5.3%) | +4.8% (+1.6% to +7.1%) |
| md-grid/large | Compiled entry | 0.970× → 0.923× | +5.1% (+4.6% to +5.5%) | +5.4% (+0.1% to +16.4%) | +4.7% (-4.3% to +14.9%) | +5.1% (-3.1% to +14.4%) | +5.1% (+2.5% to +9.8%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.648× | 1.489× | +10.7% (+4.3% to +14.6%) | 1.5454× |
| md-grid/small | Compiled entry | 1.555× | 1.416× | +9.9% (+4.0% to +14.5%) | 1.4698× |
| md-grid/stock | Complete call | 1.146× | 1.107× | +3.5% (+0.3% to +6.3%) | 1.1299× |
| md-grid/stock | Compiled entry | 1.084× | 1.050× | +3.2% (-1.5% to +8.5%) | 1.0848× |
| md-grid/large | Complete call | 0.977× | 0.932× | +4.8% (+1.6% to +7.1%) | 0.9368× |
| md-grid/large | Compiled entry | 0.967× | 0.920× | +5.1% (+2.5% to +9.8%) | 0.9239× |

## Traversal work

Counts follow the admitted nonempty records on the frozen inputs. Member visits count a shared iteration once and omit any packing. Member order and all logical visits agree. Mixed guard lanes count all lanes of a group requiring further tests. Wide stack bytes count vector reloads on the common path of each wide iteration whose first comparisons permit vector arithmetic.

| Case | Groups of three | Single-origin traversals | Member visits | Mixed guard lanes | Wide loop instructions | Wide stack reads per iteration | Wide stack bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | 8 | 9 → 9 | 1,544 → 1,544 | 324 → 324 | 57 → 57 | 0 → 0 | 0 → 0 |
| md-grid/stock | 20 | 14 → 14 | 5,253 → 5,253 | 916 → 916 | 57 → 57 | 0 → 0 | 0 → 0 |
| md-grid/large | 67 | 42 → 42 | 19,631 → 19,631 | 2,816 → 2,816 | 57 → 57 | 0 → 0 | 0 → 0 |

## Descriptor admission

Visits on the frozen inputs follow the active-origin count and the verified location of the complete descriptor checks. Entry computes the predicates unconditionally without reading any element.

| Case | Predicate evaluations | Old stream bound comparison offset | New offset |
| --- | ---: | ---: | ---: |
| md-grid/small | 95 → 1 | 0x884 | 0x2e4 |
| md-grid/stock | 256 → 1 | 0x890 | 0x2e8 |
| md-grid/large | 801 → 1 | 0x884 | 0x2e0 |

## Common range transitions

The census includes only a wide group ending in a uniform update with another nonempty record following it. Counts exclude final exits and mixed guard continuations. Disassembly and timed words agree on the transition paths as well as the arithmetic loops.

| Case | Transitions | Instructions per transition | Total vector stack traffic in transitions (B) |
| --- | ---: | ---: | ---: |
| md-grid/small | 226 | 15 → 15 | 21,696 → 21,696 |
| md-grid/stock | 819 | 15 → 15 | 78,624 → 78,624 |
| md-grid/large | 3,150 | 15 → 15 | 302,400 → 302,400 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.074× → 1.073× |
| Compiled entry | 1.123× → 1.120× |

Cases below the unrounded upper 95% bound at both boundaries went from 13/30 to 13/30.
