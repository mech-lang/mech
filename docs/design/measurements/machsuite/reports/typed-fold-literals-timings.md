# MachSuite timings for Mech `dceba88604`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `8ea848cc3d` and `dceba88604` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.115× → 1.109× | +0.5% | 11/30 | 1.171× → 1.180× | -0.8% | 10/30 |
| Frozen holdout | 3.230× → 3.231× | -0.1% | 1/9 | 3.270× → 3.296× | -0.8% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.806× → 2.782× | +0.9% | 2.874× → 3.030× | -5.1% |
| Stencil 2D, stock | 2.063× → 2.076× | -0.6% | 2.500× → 2.433× | +2.7% |
| SpMV CRS, stock | 1.661× → 1.686× | -1.5% | 1.264× → 1.480× | -14.6% |
| SpMV ELLPACK, small | 1.610× → 1.583× | +1.7% | 1.794× → 1.724× | +4.0% |
| MD Grid, small | 1.542× → 1.533× | +0.5% | 1.290× → 1.495× | -13.7% |
| SpMV CRS, small | 1.514× → 1.470× | +3.0% | 1.464× → 1.500× | -2.3% |
| Radix Sort, small | 1.472× → 1.469× | +0.2% | 1.437× → 1.436× | +0.1% |
| MD KNN, small | 1.357× → 1.343× | +1.0% | 1.182× → 1.182× | 0.0% |
| Stencil 2D, large | 1.328× → 1.331× | -0.3% | 1.547× → 1.535× | +0.8% |
| Radix Sort, large | 1.301× → 1.293× | +0.6% | 1.314× → 1.318× | -0.3% |
| Needleman–Wunsch, small | 1.246× → 1.288× | -3.2% | 1.398× → 1.413× | -1.1% |
| MD Grid, stock | 1.212× → 1.184× | +2.4% | 1.219× → 1.124× | +8.5% |
| Radix Sort, stock | 1.171× → 1.175× | -0.4% | 1.209× → 1.207× | +0.2% |
| SpMV ELLPACK, large | 1.239× → 1.147× | +8.1% | 1.994× → 1.970× | +1.2% |
| Stencil 3D, large | 1.158× → 1.143× | +1.4% | 1.123× → 1.127× | -0.4% |
| Merge Sort, small | 1.176× → 1.134× | +3.7% | 1.074× → 1.051× | +2.3% |
| SpMV CRS, large | 1.094× → 1.113× | -1.7% | 1.253× → 1.253× | 0.0% |
| MD Grid, large | 1.096× → 1.095× | +0.1% | 1.086× → 1.087× | -0.1% |
| Stencil 2D, small | 0.991× → 1.010× | -1.9% | 2.107× → 2.212× | -4.8% |
| Backprop, small | 0.987× → 0.974× ✓ | +1.3% | 0.975× → 0.969× ✓ | +0.6% |
| Backprop, stock | 0.950× → 0.950× ✓ | 0.0% | 0.947× → 0.947× ✓ | +0.1% |
| Backprop, large | 0.948× → 0.949× ✓ | -0.1% | 0.947× → 0.946× ✓ | +0.1% |
| MD KNN, stock | 0.925× → 0.925× ✓ | 0.0% | 0.850× → 0.835× ✓ | +1.7% |
| MD KNN, large | 0.849× → 0.835× ✓ | +1.6% | 0.776× → 0.789× ✓ | -1.7% |
| Merge Sort, stock | 0.824× → 0.826× ✓ | -0.3% | 0.820× → 0.819× ✓ | +0.1% |
| Stencil 3D, small | 0.813× → 0.791× ✓ | +2.8% | 1.253× → 1.227× | +2.2% |
| Merge Sort, large | 0.781× → 0.780× ✓ | 0.0% | 0.772× → 0.773× ✓ | -0.1% |
| Stencil 3D, stock | 0.677× → 0.696× ✓ | -2.8% | 0.610× → 0.620× ✓ | -1.6% |
| Needleman–Wunsch, stock | 0.539× → 0.536× ✓ | +0.6% | 0.588× → 0.585× ✓ | +0.4% |
| Needleman–Wunsch, large | 0.440× → 0.443× ✓ | -0.7% | 0.460× → 0.459× ✓ | +0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.629× → 11.823× | -1.6% | 15.055× → 15.388× | -2.2% |
| FFT | 9.198× → 9.213× | -0.2% | 8.844× → 8.851× | -0.1% |
| Viterbi | 8.457× → 8.374× | +1.0% | 8.465× → 8.485× | -0.2% |
| FFT Transpose | 6.494× → 6.517× | -0.4% | 6.518× → 6.403× | +1.8% |
| BFS Queue | 2.793× → 2.817× | -0.9% | 2.888× → 2.849× | +1.4% |
| BFS Bulk | 2.313× → 2.291× | +0.9% | 2.177× → 2.296× | -5.2% |
| GEMM Blocked | 2.192× → 2.185× | +0.3% | 2.056× → 2.062× | -0.3% |
| KMP | 1.744× → 1.751× | -0.4% | 1.749× → 1.773× | -1.3% |
| GEMM Cubic | 0.264× → 0.262× ✓ | +0.7% | 0.258× → 0.259× ✓ | -0.6% |

## Compiler evidence

Ordered floating folds supply constants with their exact F64 bits so the existing SIMD immediate selector can recognize them. The audited setup emits three vector immediates in place of three MOV, FMOV and DUP chains. The checked loads, comparisons, rounding and accumulation order are unchanged.

Only MD Grid and MD KNN emitted different objects. All 30 original and decoded optimization cases match strict Clang C. The 634 native tests, 498 linked recovery comparisons and 64 ordered memo checks pass.

The four-placement estimates confirm complete-call gains for small MD Grid and small and stock MD KNN. Existing parity margins persist. Small MD Grid entry is 2.4% slower by point estimate and remains inconclusive. Selection was frozen using only optimization cases.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## MD Grid and MD KNN placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.542× → 1.533× | +0.5% (-7.2% to +4.8%) | +14.5% (+3.5% to +20.5%) | +2.6% (-3.5% to +12.0%) | +6.6% (-7.0% to +16.5%) | +5.9% (+0.8% to +9.4%) |
| md-grid/small | Compiled entry | 1.290× → 1.495× | -13.7% (-21.5% to +2.5%) | +11.4% (-1.2% to +16.7%) | -3.4% (-14.6% to +4.3%) | -2.5% (-12.7% to +5.7%) | -2.4% (-8.2% to +2.5%) |
| md/small | Complete call | 1.357× → 1.343× | +1.0% (-4.0% to +6.0%) | +4.6% (0.0% to +8.5%) | +3.6% (-3.9% to +8.0%) | +3.1% (-2.4% to +7.0%) | +3.1% (+0.2% to +5.1%) |
| md/small | Compiled entry | 1.182× → 1.182× | 0.0% (-6.3% to +3.9%) | +5.8% (-1.2% to +11.2%) | -5.2% (-10.6% to +3.1%) | +1.9% (-4.9% to +8.1%) | +0.5% (-2.8% to +3.3%) |
| md-grid/stock | Complete call | 1.212× → 1.184× | +2.4% (-10.7% to +14.2%) | +1.0% (-7.2% to +9.4%) | -3.4% (-13.0% to +6.6%) | -0.8% (-9.6% to +11.9%) | -0.2% (-6.0% to +5.1%) |
| md-grid/stock | Compiled entry | 1.219× → 1.124× | +8.5% (-1.0% to +20.7%) | -3.0% (-15.1% to +8.2%) | +0.1% (-11.5% to +14.3%) | +1.5% (-9.0% to +9.2%) | +1.7% (-4.3% to +6.7%) |
| md-grid/large | Complete call | 1.096× → 1.095× | +0.1% (-5.7% to +3.6%) | +0.1% (-1.6% to +9.7%) | 0.0% (-1.0% to +1.4%) | +0.4% (-2.5% to +6.2%) | +0.2% (-1.9% to +2.8%) |
| md-grid/large | Compiled entry | 1.086× → 1.087× | -0.1% (-4.7% to +7.4%) | -0.1% (-12.5% to +4.2%) | +0.4% (-6.6% to +13.6%) | +0.5% (-0.2% to +10.1%) | +0.2% (-3.7% to +4.9%) |
| md/stock | Complete call | 0.925× → 0.925× | 0.0% (-7.2% to +8.6%) | +1.6% (-1.6% to +5.7%) | 0.0% (-4.5% to +2.8%) | +10.5% (+4.7% to +14.9%) | +2.9% (+0.2% to +5.6%) |
| md/stock | Compiled entry | 0.850× → 0.835× | +1.7% (0.0% to +4.9%) | -1.0% (-2.4% to +2.1%) | +2.5% (-2.1% to +6.8%) | -7.1% (-10.2% to -3.7%) | -1.1% (-2.4% to +0.7%) |
| md/large | Complete call | 0.849× → 0.835× | +1.6% (-0.6% to +3.4%) | +1.0% (-1.7% to +4.0%) | +1.6% (-2.7% to +4.1%) | -1.5% (-5.0% to +2.2%) | +0.7% (-0.8% to +2.1%) |
| md/large | Compiled entry | 0.776× → 0.789× | -1.7% (-3.6% to 0.0%) | -3.2% (-6.0% to -1.3%) | -0.8% (-2.9% to +1.4%) | +2.2% (+0.1% to +4.3%) | -0.9% (-2.0% to 0.0%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.622× | 1.531× | +5.9% (+0.8% to +9.4%) |
| md-grid/small | Compiled entry | 1.467× | 1.503× | -2.4% (-8.2% to +2.5%) |
| md/small | Complete call | 1.426× | 1.384× | +3.1% (+0.2% to +5.1%) |
| md/small | Compiled entry | 1.243× | 1.236× | +0.5% (-2.8% to +3.3%) |
| md-grid/stock | Complete call | 1.218× | 1.221× | -0.2% (-6.0% to +5.1%) |
| md-grid/stock | Compiled entry | 1.195× | 1.175× | +1.7% (-4.3% to +6.7%) |
| md-grid/large | Complete call | 1.102× | 1.101× | +0.2% (-1.9% to +2.8%) |
| md-grid/large | Compiled entry | 1.093× | 1.091× | +0.2% (-3.7% to +4.9%) |
| md/stock | Complete call | 0.863× | 0.838× | +2.9% (+0.2% to +5.6%) |
| md/stock | Compiled entry | 0.843× | 0.852× | -1.1% (-2.4% to +0.7%) |
| md/large | Complete call | 0.810× | 0.804× | +0.7% (-0.8% to +2.1%) |
| md/large | Compiled entry | 0.756× | 0.763× | -0.9% (-2.0% to 0.0%) |

## Verified floating literal setup

| Case | Previous → new instructions |
| --- | ---: |
| md-grid/small | 9 → 3 |
| md/small | 9 → 3 |
| md-grid/stock | 9 → 3 |
| md-grid/large | 9 → 3 |
| md/stock | 9 → 3 |
| md/large | 9 → 3 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.115× → 1.109× |
| Compiled entry | 1.171× → 1.180× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 10/30.
