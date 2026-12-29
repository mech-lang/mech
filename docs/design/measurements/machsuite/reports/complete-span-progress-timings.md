# MachSuite timings for Mech `c74edc3245`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `9de0620501` and `c74edc3245` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.121× → 1.116× | +0.4% | 11/30 | 1.181× → 1.177× | +0.4% | 10/30 |
| Frozen holdout | 3.136× → 3.137× | 0.0% | 1/9 | 3.114× → 3.129× | -0.5% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.048× → 3.024× | +0.8% | 2.727× → 2.746× | -0.7% |
| Stencil 2D, stock | 2.137× → 2.087× | +2.4% | 2.334× → 2.373× | -1.7% |
| MD Grid, small | 1.556× → 1.703× | -8.6% | 1.427× → 1.429× | -0.2% |
| SpMV ELLPACK, small | 1.654× → 1.668× | -0.8% | 1.730× → 1.603× | +7.9% |
| SpMV CRS, small | 1.514× → 1.618× | -6.4% | 1.569× → 1.483× | +5.8% |
| SpMV CRS, stock | 1.701× → 1.598× | +6.4% | 1.315× → 1.426× | -7.8% |
| MD KNN, small | 1.571× → 1.550× | +1.4% | 1.280× → 1.280× | 0.0% |
| Radix Sort, small | 1.478× → 1.474× | +0.3% | 1.438× → 1.442× | -0.2% |
| Needleman–Wunsch, small | 1.236× → 1.341× | -7.8% | 1.401× → 1.434× | -2.3% |
| Stencil 2D, large | 1.345× → 1.333× | +0.9% | 1.548× → 1.524× | +1.5% |
| Radix Sort, large | 1.288× → 1.315× | -2.1% | 1.307× → 1.315× | -0.6% |
| SpMV ELLPACK, large | 1.204× → 1.214× | -0.8% | 1.949× → 1.915× | +1.8% |
| Radix Sort, stock | 1.190× → 1.183× | +0.6% | 1.230× → 1.226× | +0.3% |
| Stencil 3D, large | 1.144× → 1.158× | -1.2% | 1.100× → 1.111× | -0.9% |
| MD Grid, stock | 1.263× → 1.141× | +10.7% | 1.221× → 1.171× | +4.2% |
| SpMV CRS, large | 1.277× → 1.107× | +15.3% | 1.438× → 1.403× | +2.5% |
| MD Grid, large | 1.087× → 1.091× | -0.3% | 1.083× → 1.086× | -0.3% |
| Merge Sort, small | 1.071× → 1.086× | -1.4% | 1.024× → 0.988× | +3.6% |
| Backprop, small | 0.975× → 0.985× ✓ | -1.0% | 0.978× → 0.976× ✓ | +0.1% |
| Stencil 2D, small | 1.009× → 0.963× | +4.9% | 2.333× → 2.333× | 0.0% |
| Backprop, stock | 0.950× → 0.951× ✓ | -0.1% | 0.947× → 0.948× ✓ | -0.1% |
| Backprop, large | 0.949× → 0.949× ✓ | 0.0% | 0.946× → 0.946× ✓ | 0.0% |
| MD KNN, large | 0.843× → 0.851× ✓ | -0.9% | 0.809× → 0.810× ✓ | -0.1% |
| Stencil 3D, small | 0.862× → 0.826× ✓ | +4.4% | 1.256× → 1.244× | +1.0% |
| MD KNN, stock | 0.798× → 0.803× ✓ | -0.6% | 0.898× → 0.915× ✓ | -1.9% |
| Merge Sort, stock | 0.765× → 0.761× ✓ | +0.5% | 0.753× → 0.743× ✓ | +1.3% |
| Merge Sort, large | 0.710× → 0.704× ✓ | +0.9% | 0.704× → 0.696× ✓ | +1.3% |
| Stencil 3D, stock | 0.684× → 0.699× ✓ | -2.1% | 0.622× → 0.633× ✓ | -1.8% |
| Needleman–Wunsch, stock | 0.542× → 0.554× ✓ | -2.2% | 0.604× → 0.600× ✓ | +0.6% |
| Needleman–Wunsch, large | 0.446× → 0.439× ✓ | +1.7% | 0.458× → 0.460× ✓ | -0.4% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.274× → 9.297× | -0.3% | 9.107× → 9.023× | +0.9% |
| AES | 8.260× → 8.339× | -0.9% | 9.700× → 9.533× | +1.8% |
| Viterbi | 8.076× → 8.076× | 0.0% | 8.098× → 8.111× | -0.2% |
| FFT Transpose | 6.623× → 6.568× | +0.8% | 6.394× → 6.502× | -1.7% |
| BFS Queue | 2.777× → 2.750× | +1.0% | 2.746× → 2.862× | -4.1% |
| BFS Bulk | 2.396× → 2.408× | -0.5% | 2.252× → 2.244× | +0.4% |
| GEMM Blocked | 2.223× → 2.237× | -0.6% | 2.092× → 2.096× | -0.2% |
| KMP | 1.756× → 1.754× | +0.1% | 1.740× → 1.741× | -0.1% |
| GEMM Cubic | 0.276× → 0.276× ✓ | +0.1% | 0.268× → 0.270× ✓ | -1.0% |

## Compiler evidence

The final single span uses the same relative positions as the paired path. Its reached loop uses one value comparison, one high-cursor update and one offset advance per output. The paired loop retains its 16-instruction body.

The 634 focused tests, 16,320 independent span checks, 48 linked recovery checks, and all 30 original and decoded reference-output qualifications passed.

The four preplanned placements confirm compiled-entry gains at all three sizes and a complete-call gain for large. The complete-call intervals for small and stock overlap zero. Stock and large retain strict parity at both boundaries in every placement. Small has pooled upper bounds of 1.098× complete and 1.019× entry. Selection was recorded before timing the frozen holdout.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Merge Sort placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| merge/small | Complete call | 1.071× → 1.086× | -1.4% (-4.6% to +1.6%) | -0.5% (-4.2% to +4.7%) | +2.2% (-0.6% to +6.0%) | +1.4% (-2.0% to +3.1%) | +0.4% (-1.3% to +2.1%) |
| merge/small | Compiled entry | 1.024× → 0.988× | +3.6% (-0.3% to +7.2%) | +2.1% (0.0% to +4.2%) | +1.2% (-1.8% to +4.2%) | +2.1% (0.0% to +4.4%) | +2.2% (+0.9% to +3.7%) |
| merge/stock | Complete call | 0.765× → 0.761× | +0.5% (-1.6% to +1.9%) | +1.7% (+0.5% to +3.8%) | +1.0% (-1.1% to +2.7%) | +0.1% (-1.5% to +2.2%) | +0.8% (-0.1% to +1.7%) |
| merge/stock | Compiled entry | 0.753× → 0.743× | +1.3% (-0.1% to +3.1%) | +1.0% (-0.2% to +3.3%) | +3.1% (+1.4% to +4.6%) | +0.1% (-1.3% to +2.3%) | +1.4% (+0.7% to +2.4%) |
| merge/large | Complete call | 0.710× → 0.704× | +0.9% (+0.5% to +1.5%) | +1.2% (+0.9% to +1.7%) | +1.2% (+0.8% to +1.6%) | +0.7% (+0.3% to +1.2%) | +1.0% (+0.8% to +1.3%) |
| merge/large | Compiled entry | 0.704× → 0.696× | +1.3% (+0.8% to +1.8%) | +1.5% (+1.2% to +1.8%) | +1.3% (+0.9% to +1.6%) | +1.1% (+0.8% to +1.4%) | +1.3% (+1.1% to +1.5%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| merge/small | Complete call | 1.087× | 1.083× | +0.4% (-1.3% to +2.1%) |
| merge/small | Compiled entry | 1.027× | 1.005× | +2.2% (+0.9% to +3.7%) |
| merge/stock | Complete call | 0.762× | 0.756× | +0.8% (-0.1% to +1.7%) |
| merge/stock | Compiled entry | 0.743× | 0.733× | +1.4% (+0.7% to +2.4%) |
| merge/large | Complete call | 0.710× | 0.703× | +1.0% (+0.8% to +1.3%) |
| merge/large | Compiled entry | 0.705× | 0.696× | +1.3% (+1.1% to +1.5%) |

## Verified continuing loop

| Case | Instructions for one output | Comparisons of input values |
| --- | ---: | ---: |
| merge/small | 18 → 9 | 3 → 1 |
| merge/stock | 18 → 9 | 3 → 1 |
| merge/large | 18 → 9 | 3 → 1 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.121× → 1.116× |
| Compiled entry | 1.181× → 1.177× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 10/30.
