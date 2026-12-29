# MachSuite timings for Mech `906d14183a`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `c9e7c9fb9c` and `906d14183a` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.058× → 1.054× | +0.4% | 14/30 | 1.115× → 1.120× | -0.5% | 13/30 |
| Frozen holdout | 3.132× → 3.159× | -0.8% | 1/9 | 3.111× → 3.133× | -0.7% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.314× → 2.746× | -15.7% | 2.551× → 2.679× | -4.8% |
| Stencil 2D, stock | 2.080× → 2.110× | -1.5% | 2.427× → 2.419× | +0.3% |
| SpMV CRS, stock | 1.667× → 1.675× | -0.5% | 1.449× → 1.626× | -10.9% |
| MD Grid, small | 1.549× → 1.583× | -2.1% | 1.401× → 1.316× | +6.5% |
| SpMV ELLPACK, small | 1.579× → 1.553× | +1.7% | 1.548× → 1.532× | +1.1% |
| MD KNN, small | 1.507× → 1.521× | -0.9% | 1.254× → 1.239× | +1.2% |
| SpMV CRS, small | 1.471× → 1.513× | -2.8% | 1.474× → 1.525× | -3.3% |
| Radix Sort, small | 1.490× → 1.483× | +0.4% | 1.455× → 1.448× | +0.5% |
| Stencil 2D, large | 1.312× → 1.355× | -3.2% | 1.556× → 1.588× | -2.0% |
| Radix Sort, large | 1.308× → 1.272× | +2.9% | 1.319× → 1.318× | +0.1% |
| Needleman–Wunsch, small | 1.283× → 1.217× | +5.4% | 1.418× → 1.439× | -1.5% |
| SpMV ELLPACK, large | 1.217× → 1.211× | +0.4% | 2.076× → 1.988× | +4.4% |
| Radix Sort, stock | 1.181× → 1.178× | +0.2% | 1.220× → 1.224× | -0.4% |
| SpMV CRS, large | 1.163× → 1.140× | +2.0% | 1.443× → 1.289× | +12.0% |
| Stencil 2D, small | 1.055× → 1.009× | +4.5% | 2.315× → 2.367× | -2.2% |
| MD Grid, stock | 1.107× → 0.998× | +10.9% | 0.981× → 1.017× | -3.5% |
| Backprop, small | 0.986× → 0.981× ✓ | +0.6% | 0.978× → 0.980× ✓ | -0.2% |
| Stencil 3D, large | 0.940× → 0.955× ✓ | -1.6% | 0.910× → 0.918× ✓ | -0.8% |
| Backprop, large | 0.947× → 0.949× ✓ | -0.2% | 0.947× → 0.947× ✓ | +0.1% |
| Backprop, stock | 0.950× → 0.949× ✓ | +0.2% | 0.948× → 0.948× ✓ | +0.1% |
| Merge Sort, small | 0.900× → 0.909× ✓ | -1.0% | 0.805× → 0.822× ✓ | -2.2% |
| MD Grid, large | 0.933× → 0.905× ✓ | +3.1% | 0.922× → 0.898× ✓ | +2.7% |
| Stencil 3D, small | 0.907× → 0.871× ✓ | +4.1% | 1.238× → 1.300× | -4.8% |
| MD KNN, large | 0.873× → 0.852× ✓ | +2.5% | 0.823× → 0.809× ✓ | +1.7% |
| MD KNN, stock | 0.832× → 0.820× ✓ | +1.5% | 0.882× → 0.891× ✓ | -0.9% |
| Stencil 3D, stock | 0.610× → 0.588× ✓ | +3.8% | 0.510× → 0.537× ✓ | -5.0% |
| Merge Sort, stock | 0.570× → 0.572× ✓ | -0.3% | 0.560× → 0.557× ✓ | +0.4% |
| Needleman–Wunsch, stock | 0.540× → 0.538× ✓ | +0.2% | 0.588× → 0.593× ✓ | -0.8% |
| Merge Sort, large | 0.512× → 0.512× ✓ | +0.1% | 0.502× → 0.502× ✓ | 0.0% |
| Needleman–Wunsch, large | 0.440× → 0.439× ✓ | +0.1% | 0.457× → 0.459× ✓ | -0.4% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.297× → 9.270× | +0.3% | 9.077× → 9.070× | +0.1% |
| AES | 8.192× → 8.191× | 0.0% | 8.977× → 9.009× | -0.3% |
| Viterbi | 8.119× → 8.111× | +0.1% | 8.141× → 8.162× | -0.3% |
| FFT Transpose | 6.670× → 6.597× | +1.1% | 6.435× → 6.361× | +1.2% |
| BFS Queue | 2.783× → 2.832× | -1.8% | 2.872× → 2.885× | -0.5% |
| BFS Bulk | 2.397× → 2.523× | -5.0% | 2.226× → 2.329× | -4.4% |
| GEMM Blocked | 2.235× → 2.237× | -0.1% | 2.132× → 2.149× | -0.8% |
| KMP | 1.743× → 1.746× | -0.2% | 1.747× → 1.752× | -0.2% |
| GEMM Cubic | 0.271× → 0.276× ✓ | -1.9% | 0.268× → 0.271× ✓ | -1.1% |

## Compiler evidence

Paired origins use the admitted records for any remaining single-origin tail, removing a separate pack and stack allocation. Build biased stream bases inside the selected traversal to shorten their lifetime. Keep construction of clipped bounds on the miss path through code generation. Every hit still tests ownership, key equality, validity and the required fixed input bounds.

Another 596 checks cover sparse and malformed inputs and recovery on the next valid call.

The original and decoded forms matched all 30 strict C references. Frozen Mech, Clang binary, C source, header, input and fixture hashes match across the optimization set. There were 512 direct and packed memo checks, including a three-origin span ending at the physical limit, plus 162 linked recovery checks.

An additional 570 paired replay checks vary empty, first-active and last-active grids with shortened spans. Status, origin, output bytes, allocation attempts, request counts, copied bytes and subsequent valid calls agree.

Stock and large improve at both boundaries after combining direct tails, demand-only clipping and local cursor bases. The small complete-call interval shows a loss of 4.15% (−6.20% to −1.50%). It had no reserved copy to eliminate. Preserve the full results and check the prior full-domain schedule in an independent follow-up. This decision uses the optimization cases only.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## MD Grid placement controls

Individual placement columns use the 48 common blocks. The pooled effect uses all 192 blocks per placement from the prespecified schedule. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First division matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.549× → 1.583× | -2.1% (-14.9% to +5.7%) | +8.0% (-6.1% to +14.1%) | +1.1% (-7.6% to +16.7%) | -16.6% (-22.4% to -9.4%) | -4.2% (-6.2% to -1.5%) |
| md-grid/small | Compiled entry | 1.401× → 1.316× | +6.5% (-4.9% to +20.5%) | -11.7% (-15.7% to +4.8%) | -2.9% (-12.8% to +4.2%) | +2.7% (-7.4% to +13.8%) | +0.8% (-2.1% to +3.4%) |
| md-grid/stock | Complete call | 1.107× → 0.998× | +10.9% (-5.8% to +15.3%) | +5.4% (+2.3% to +12.2%) | -9.3% (-12.7% to +1.4%) | -3.5% (-7.6% to +4.3%) | +2.9% (+0.6% to +5.0%) |
| md-grid/stock | Compiled entry | 0.981× → 1.017× | -3.5% (-7.7% to +14.6%) | +0.8% (-7.0% to +3.8%) | +1.9% (-8.6% to +9.2%) | -0.5% (-6.6% to +12.2%) | +2.7% (+0.6% to +5.0%) |
| md-grid/large | Complete call | 0.933× → 0.905× | +3.1% (-5.9% to +13.5%) | +3.3% (-5.6% to +10.6%) | +3.5% (+2.3% to +4.6%) | +3.5% (+0.5% to +13.0%) | +3.3% (+3.1% to +3.5%) |
| md-grid/large | Compiled entry | 0.922× → 0.898× | +2.7% (+2.3% to +3.4%) | +13.9% (-5.0% to +14.9%) | +4.5% (-5.6% to +14.0%) | +3.1% (+0.6% to +13.1%) | +3.1% (+2.9% to +3.3%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.514× | 1.579× | -4.2% (-6.2% to -1.5%) | 1.5978× |
| md-grid/small | Compiled entry | 1.411× | 1.400× | +0.8% (-2.1% to +3.4%) | 1.4201× |
| md-grid/stock | Complete call | 1.092× | 1.061× | +2.9% (+0.6% to +5.0%) | 1.0740× |
| md-grid/stock | Compiled entry | 1.073× | 1.044× | +2.7% (+0.6% to +5.0%) | 1.0512× |
| md-grid/large | Complete call | 0.933× | 0.903× | +3.3% (+3.1% to +3.5%) | 0.9049× |
| md-grid/large | Compiled entry | 0.923× | 0.895× | +3.1% (+2.9% to +3.3%) | 0.8971× |

## Traversal work

Counts follow the admitted nonempty records on the frozen inputs. Member visits count a shared iteration once and omit any packing. Member order and all logical visits agree. Mixed guard lanes count all lanes of a group requiring further tests. Wide stack bytes count vector reloads on the common path of each wide iteration whose first comparisons permit vector arithmetic.

| Case | Groups of three | Single-origin traversals | Member visits | Mixed guard lanes | Wide loop instructions | Wide stack reads per iteration | Wide stack bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | 8 | 9 → 9 | 1,544 → 1,544 | 324 → 324 | 57 → 57 | 0 → 0 | 0 → 0 |
| md-grid/stock | 20 | 14 → 14 | 5,253 → 5,253 | 916 → 916 | 57 → 57 | 0 → 0 | 0 → 0 |
| md-grid/large | 67 | 42 → 42 | 19,631 → 19,631 | 2,816 → 2,816 | 57 → 57 | 0 → 0 | 0 → 0 |

## Schedule construction

Counts use the checked origin and occupancy order in each frozen fixture and the location of the unsigned lower and upper selects relative to the schedule hit branch. Two-origin pointer reloads count all visits, including mixed outcomes. Eliminated copy traffic includes the source reads and private writes, excluding useful reads common to both versions.

| Case | Clipped boxes | Endpoint selects saved | Two-origin pointer reloads | Stack frame (B) | Code (B) | Copy traffic removed (B) | Extra ranges |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | 95 → 27 | 408 | 0 → 0 | 1,376 → 1,328 | 10,196 → 10,160 | 0 | 0 |
| md-grid/stock | 256 → 64 | 1,152 | 0 → 0 | 7,936 → 1,328 | 10,696 → 10,156 | 28,704 | 141 |
| md-grid/large | 801 → 216 | 3,510 | 0 → 0 | 7,920 → 1,312 | 10,756 → 10,144 | 89,424 | 467 |

## Verified lookup path

Counts cover an active origin through a schedule hit. They exclude misses and later numerical work. The last column shows separate stream pointer traffic in the shorter SIMD loop. All counted instructions match the measured primary binaries at both boundaries.

| Case | Hits | Instructions per hit | Stack bytes per hit | Pointer reload bytes in the shorter loop |
| --- | ---: | ---: | ---: | ---: |
| md-grid/small | 68 | 165 → 123 | 376 → 328 | 0 → 0 |
| md-grid/stock | 192 | 168 → 109 | 472 → 320 | 0 → 0 |
| md-grid/large | 585 | 177 → 120 | 432 → 312 | 0 → 0 |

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
| Complete call | 1.058× → 1.054× |
| Compiled entry | 1.115× → 1.120× |

Cases below the unrounded upper 95% bound at both boundaries went from 13/30 to 13/30.
