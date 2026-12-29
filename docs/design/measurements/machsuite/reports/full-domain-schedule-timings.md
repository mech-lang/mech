# MachSuite timings for Mech `1525078e2f`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `906d14183a` and `1525078e2f` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.068× → 1.053× | +1.3% | 13/30 | 1.107× → 1.125× | -1.7% | 13/30 |
| Frozen holdout | 3.248× → 3.236× | +0.4% | 1/9 | 3.266× → 3.279× | -0.4% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.754× → 2.517× | +9.4% | 2.752× → 2.623× | +4.9% |
| Stencil 2D, stock | 2.024× → 1.952× | +3.7% | 2.408× → 2.432× | -1.0% |
| SpMV ELLPACK, small | 1.622× → 1.677× | -3.3% | 1.500× → 1.600× | -6.2% |
| SpMV CRS, stock | 1.606× → 1.630× | -1.4% | 1.347× → 1.558× | -13.6% |
| MD Grid, small | 1.738× → 1.519× | +14.4% | 1.475× → 1.395× | +5.7% |
| SpMV CRS, small | 1.615× → 1.514× | +6.6% | 1.537× → 1.648× | -6.7% |
| Radix Sort, small | 1.483× → 1.486× | -0.2% | 1.438× → 1.454× | -1.0% |
| MD KNN, small | 1.472× → 1.479× | -0.5% | 1.254× → 1.276× | -1.8% |
| Stencil 2D, large | 1.313× → 1.328× | -1.2% | 1.525× → 1.532× | -0.4% |
| Radix Sort, large | 1.314× → 1.317× | -0.3% | 1.328× → 1.323× | +0.4% |
| Needleman–Wunsch, small | 1.353× → 1.293× | +4.7% | 1.385× → 1.376× | +0.7% |
| SpMV ELLPACK, large | 1.296× → 1.249× | +3.8% | 1.966× → 1.931× | +1.8% |
| Radix Sort, stock | 1.193× → 1.190× | +0.2% | 1.222× → 1.222× | 0.0% |
| SpMV CRS, large | 1.114× → 1.171× | -4.9% | 1.250× → 1.601× | -21.9% |
| MD Grid, stock | 1.102× → 0.999× | +10.3% | 1.050× → 1.055× | -0.5% |
| Backprop, small | 0.988× → 0.985× ✓ | +0.2% | 0.978× → 0.977× ✓ | +0.1% |
| Stencil 2D, small | 1.009× → 0.971× | +3.9% | 2.263× → 2.342× | -3.4% |
| Backprop, stock | 0.950× → 0.952× ✓ | -0.2% | 0.948× → 0.948× ✓ | -0.1% |
| Backprop, large | 0.949× → 0.949× ✓ | 0.0% | 0.947× → 0.947× ✓ | 0.0% |
| Stencil 3D, small | 0.927× → 0.941× ✓ | -1.6% | 1.218× → 1.218× | 0.0% |
| Stencil 3D, large | 0.935× → 0.924× | +1.2% | 0.894× → 0.912× ✓ | -1.9% |
| Merge Sort, small | 0.908× → 0.905× ✓ | +0.3% | 0.822× → 0.799× ✓ | +3.0% |
| MD Grid, large | 0.900× → 0.905× ✓ | -0.6% | 0.891× → 0.894× ✓ | -0.3% |
| MD KNN, large | 0.852× → 0.861× ✓ | -1.0% | 0.793× → 0.812× ✓ | -2.3% |
| MD KNN, stock | 0.836× → 0.809× ✓ | +3.2% | 0.905× → 0.913× ✓ | -0.9% |
| Stencil 3D, stock | 0.579× → 0.582× ✓ | -0.5% | 0.507× → 0.505× ✓ | +0.3% |
| Merge Sort, stock | 0.570× → 0.578× ✓ | -1.3% | 0.553× → 0.555× ✓ | -0.5% |
| Needleman–Wunsch, stock | 0.541× → 0.546× ✓ | -0.9% | 0.592× → 0.585× ✓ | +1.3% |
| Merge Sort, large | 0.511× → 0.513× ✓ | -0.3% | 0.503× → 0.504× ✓ | -0.3% |
| Needleman–Wunsch, large | 0.437× → 0.443× ✓ | -1.2% | 0.454× → 0.456× ✓ | -0.4% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.710× → 11.319× | +3.5% | 14.339× → 14.489× | -1.0% |
| FFT | 9.290× → 9.387× | -1.0% | 8.990× → 9.000× | -0.1% |
| Viterbi | 8.093× → 8.081× | +0.1% | 8.123× → 8.118× | +0.1% |
| FFT Transpose | 6.623× → 6.548× | +1.1% | 6.427× → 6.406× | +0.3% |
| BFS Queue | 2.676× → 2.684× | -0.3% | 2.794× → 2.879× | -3.0% |
| BFS Bulk | 2.431× → 2.423× | +0.4% | 2.244× → 2.227× | +0.8% |
| GEMM Blocked | 2.223× → 2.209× | +0.6% | 2.117× → 2.138× | -1.0% |
| KMP | 1.757× → 1.753× | +0.2% | 1.737× → 1.741× | -0.2% |
| GEMM Cubic | 0.272× → 0.275× ✓ | -1.1% | 0.273× → 0.271× ✓ | +0.8% |

## Compiler evidence

A counted range that can cover the entire domain retains shared bounds and stream addresses. This restores the pre-change small worker exactly. All other cases retain both original and decoded objects and complete-call and entry executables, including both strict subspans. Bounds checks, scratch requirements, arithmetic order and publication are unchanged.

Another 596 checks cover sparse and malformed inputs and recovery on the next valid call.

The original and decoded forms matched all 30 strict C references. Frozen Mech, Clang binary, C source, header, input and fixture hashes match across the optimization set. There were 512 direct and packed memo checks, including a three-origin span ending at the physical limit, plus 162 linked recovery checks.

An additional 570 paired replay checks vary empty, first-active and last-active grids with shortened spans. Status, origin, output bytes, allocation attempts, request counts, copied bytes and subsequent valid calls agree.

The complete-call change on small MD Grid was −0.20% (95% interval −3.62% to +1.84%), and entry changed −0.95% (−5.26% to +2.01%). This restores the pre-change machine code under the predeclared rule. Neither speed gain nor loss is resolved by this measurement. The stock and large improvements remain byte-identical.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## MD Grid placement controls

Individual placement columns use the 48 common blocks. The pooled effect uses all 192 blocks per placement from the prespecified schedule. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First division matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.738× → 1.519× | +14.4% (-0.5% to +22.4%) | -10.3% (-14.5% to -2.0%) | -10.2% (-15.9% to -3.9%) | -2.1% (-4.2% to +0.6%) | -0.2% (-3.6% to +1.8%) |
| md-grid/small | Compiled entry | 1.475× → 1.395× | +5.7% (-10.5% to +12.8%) | +3.1% (-3.7% to +18.5%) | +1.4% (-5.1% to +14.0%) | -9.8% (-12.7% to -7.6%) | -1.0% (-5.3% to +2.0%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.565× | 1.568× | -0.2% (-3.6% to +1.8%) | 1.6066× |
| md-grid/small | Compiled entry | 1.412× | 1.426× | -1.0% (-5.3% to +2.0%) | 1.4759× |

## Traversal work

Counts follow the admitted nonempty records on the frozen inputs. Member visits count a shared iteration once and omit any packing. Member order and all logical visits agree. Mixed guard lanes count all lanes of a group requiring further tests. Wide stack bytes count vector reloads on the common path of each wide iteration whose first comparisons permit vector arithmetic.

| Case | Groups of three | Single-origin traversals | Member visits | Mixed guard lanes | Wide loop instructions | Wide stack reads per iteration | Wide stack bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | 8 | 9 → 9 | 1,544 → 1,544 | 324 → 324 | 57 → 57 | 0 → 0 | 0 → 0 |

## Schedule construction

Counts use the checked origin and occupancy order in each frozen fixture and the location of the unsigned lower and upper selects relative to the schedule hit branch. Two-origin pointer reloads count all visits, including mixed outcomes. Eliminated copy traffic includes the source reads and private writes, excluding useful reads common to both versions.

| Case | Clipped boxes | Endpoint select change | Two-origin pointer reloads | Stack frame (B) | Code (B) | Copy traffic removed (B) | Extra ranges |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | 27 → 95 | 408 | 0 → 0 | 1,328 → 1,376 | 10,160 → 10,196 | 0 | 0 |

## Verified lookup path

Counts cover an active origin through a schedule hit. They exclude misses and later numerical work. The last column shows separate stream pointer traffic in the shorter SIMD loop. All counted instructions match the measured primary binaries at both boundaries.

| Case | Hits | Instructions per hit | Stack bytes per hit | Pointer reload bytes in the shorter loop |
| --- | ---: | ---: | ---: | ---: |
| md-grid/small | 68 | 123 → 165 | 328 → 376 | 0 → 0 |

## Common range transitions

The census includes only a wide group ending in a uniform update with another nonempty record following it. Counts exclude final exits and mixed guard continuations. Disassembly and timed words agree on the transition paths as well as the arithmetic loops.

| Case | Transitions | Instructions per transition | Total vector stack traffic in transitions (B) |
| --- | ---: | ---: | ---: |
| md-grid/small | 226 | 15 → 15 | 21,696 → 21,696 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.068× → 1.053× |
| Compiled entry | 1.107× → 1.125× |

Cases below the unrounded upper 95% bound at both boundaries went from 13/30 to 12/30.
