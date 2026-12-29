# MachSuite timings for Mech `5b8044f263`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `155dd33a6b` and `5b8044f263` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.119× → 1.109× | +0.8% | 12/30 | 1.185× → 1.157× | +2.5% | 11/30 |
| Frozen holdout | 3.155× → 3.148× | +0.2% | 1/9 | 3.115× → 3.123× | -0.3% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.333× → 2.650× | -12.0% | 2.362× → 2.743× | -13.9% |
| Stencil 2D, stock | 2.093× → 2.137× | -2.1% | 2.436× → 2.389× | +2.0% |
| SpMV CRS, stock | 1.748× → 1.724× | +1.4% | 1.471× → 1.556× | -5.5% |
| SpMV CRS, small | 1.572× → 1.643× | -4.3% | 1.558× → 1.525× | +2.2% |
| MD Grid, small | 1.668× → 1.621× | +2.9% | 1.649× → 1.439× | +14.6% |
| MD KNN, small | 1.591× → 1.605× | -0.9% | 1.314× → 1.232× | +6.7% |
| SpMV ELLPACK, small | 1.600× → 1.587× | +0.8% | 1.600× → 1.550× | +3.2% |
| Radix Sort, small | 1.506× → 1.511× | -0.3% | 1.475× → 1.454× | +1.5% |
| Needleman–Wunsch, small | 1.339× → 1.339× | 0.0% | 1.417× → 1.411× | +0.4% |
| Radix Sort, large | 1.287× → 1.311× | -1.8% | 1.318× → 1.329× | -0.8% |
| Stencil 2D, large | 1.313× → 1.302× | +0.8% | 1.547× → 1.528× | +1.2% |
| SpMV ELLPACK, large | 1.275× → 1.302× | -2.0% | 1.932× → 1.983× | -2.6% |
| MD Grid, stock | 1.257× → 1.253× | +0.4% | 1.209× → 1.160× | +4.2% |
| SpMV CRS, large | 1.327× → 1.224× | +8.4% | 1.514× → 1.405× | +7.7% |
| Radix Sort, stock | 1.192× → 1.192× | 0.0% | 1.228× → 1.214× | +1.2% |
| MD Grid, large | 1.101× → 1.099× | +0.2% | 1.085× → 1.082× | +0.3% |
| Merge Sort, small | 1.021× → 1.035× | -1.4% | 0.938× → 0.985× | -4.8% |
| Stencil 2D, small | 0.964× → 0.982× | -1.8% | 2.263× → 2.289× | -1.1% |
| Backprop, small | 0.985× → 0.979× ✓ | +0.7% | 0.977× → 0.977× ✓ | 0.0% |
| Stencil 3D, large | 1.138× → 0.962× ✓ | +18.3% | 1.130× → 0.946× ✓ | +19.4% |
| Backprop, large | 0.949× → 0.950× ✓ | -0.1% | 0.948× → 0.946× ✓ | +0.2% |
| Backprop, stock | 0.950× → 0.949× ✓ | 0.0% | 0.948× → 0.950× ✓ | -0.2% |
| MD KNN, large | 0.870× → 0.859× ✓ | +1.2% | 0.808× → 0.809× ✓ | -0.1% |
| MD KNN, stock | 0.824× → 0.815× ✓ | +1.1% | 0.955× → 0.930× ✓ | +2.7% |
| Stencil 3D, small | 0.900× → 0.807× ✓ | +11.5% | 1.256× → 1.000× | +25.6% |
| Merge Sort, stock | 0.743× → 0.744× ✓ | -0.2% | 0.730× → 0.722× ✓ | +1.0% |
| Merge Sort, large | 0.697× → 0.700× ✓ | -0.5% | 0.693× → 0.694× ✓ | -0.2% |
| Stencil 3D, stock | 0.660× → 0.600× ✓ | +10.1% | 0.615× → 0.531× ✓ | +15.8% |
| Needleman–Wunsch, stock | 0.543× → 0.551× ✓ | -1.5% | 0.604× → 0.605× ✓ | -0.1% |
| Needleman–Wunsch, large | 0.449× → 0.448× ✓ | +0.2% | 0.465× → 0.462× ✓ | +0.8% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.255× → 9.242× | +0.1% | 9.177× → 9.187× | -0.1% |
| AES | 8.806× → 8.917× | -1.2% | 9.567× → 9.467× | +1.1% |
| Viterbi | 8.106× → 8.100× | +0.1% | 8.159× → 8.153× | +0.1% |
| FFT Transpose | 6.525× → 6.582× | -0.9% | 6.500× → 6.465× | +0.5% |
| BFS Queue | 2.818× → 2.768× | +1.8% | 2.698× → 2.865× | -5.8% |
| BFS Bulk | 2.387× → 2.365× | +0.9% | 2.209× → 2.137× | +3.4% |
| GEMM Blocked | 2.223× → 2.204× | +0.9% | 2.123× → 2.142× | -0.9% |
| KMP | 1.753× → 1.748× | +0.3% | 1.758× → 1.758× | 0.0% |
| GEMM Cubic | 0.274× → 0.274× ✓ | +0.1% | 0.266× → 0.268× ✓ | -0.5% |

## Compiler evidence

When an edge copies a value already read by the interior expression, a full vector row can select the original edge lanes after arithmetic. The proof covers each extra input cell, the footprint of each private bank, and the lifetime of any packed input in a result backing.

The fallback to the original word-width computation runs before publication on an out-of-range input. All 30 optimization cases passed the strict Clang check from original and decoded programs. The native shape tests cover 1,008 cases, with 1,832 linked status and recovery comparisons.

All changed cases have 48 paired blocks at each boundary in each of four matched placements. Counts below follow instruction replay on the frozen inputs.

Five of six four-placement speedup intervals are positive. Small complete calls are inconclusive. Large entry clears the parity bound. Large complete calls have a point ratio of 0.989× and an upper 95% bound of 1.006×, so the four-placement test does not establish joint parity there. Small entry remains above one. The primary placement alone clears both bounds on large. The first parallel run had a retained-map control-budget assertion that was also recorded on an earlier compiler. The same test passed in three independent isolated checks, and 631 serial checks and all six additional tests passed. Both logs are archived.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Stencil 3D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| stencil3d/small | Complete call | 0.900× → 0.807× | +11.5% (0.0% to +16.7%) | -1.7% (-8.3% to +11.4%) | -9.3% (-13.7% to -1.7%) | +0.8% (-6.8% to +9.5%) | 0.0% (-3.8% to +4.3%) |
| stencil3d/small | Compiled entry | 1.256× → 1.000× | +25.6% (+12.8% to +33.4%) | +19.2% (+9.7% to +26.0%) | +13.2% (+5.0% to +22.2%) | -4.0% (-11.9% to +2.0%) | +13.0% (+7.3% to +16.0%) |
| stencil3d/stock | Complete call | 0.660× → 0.600× | +10.1% (+4.6% to +15.5%) | +10.9% (+7.6% to +17.9%) | +14.9% (+10.0% to +19.7%) | +13.4% (+8.4% to +17.9%) | +12.3% (+10.2% to +15.2%) |
| stencil3d/stock | Compiled entry | 0.615× → 0.531× | +15.8% (+10.4% to +19.9%) | +17.2% (+14.4% to +20.1%) | +15.5% (+12.6% to +19.4%) | +14.4% (+10.2% to +17.5%) | +15.7% (+13.6% to +17.4%) |
| stencil3d/large | Complete call | 1.138× → 0.962× | +18.3% (+15.5% to +25.7%) | +17.8% (+15.9% to +21.2%) | +17.0% (+12.3% to +19.7%) | +13.8% (+8.2% to +16.9%) | +16.7% (+14.9% to +19.0%) |
| stencil3d/large | Compiled entry | 1.130× → 0.946× | +19.4% (+14.2% to +22.9%) | +20.1% (+18.0% to +21.9%) | +19.5% (+17.7% to +21.6%) | +18.6% (+15.8% to +21.4%) | +19.4% (+17.7% to +20.7%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| stencil3d/small | Complete call | 0.863× | 0.862× | 0.0% (-3.8% to +4.3%) | 0.895× |
| stencil3d/small | Compiled entry | 1.230× | 1.089× | +13.0% (+7.3% to +16.0%) | 1.129× |
| stencil3d/stock | Complete call | 0.688× | 0.612× | +12.3% (+10.2% to +15.2%) | 0.626× |
| stencil3d/stock | Compiled entry | 0.625× | 0.540× | +15.7% (+13.6% to +17.4%) | 0.549× |
| stencil3d/large | Complete call | 1.154× | 0.989× | +16.7% (+14.9% to +19.0%) | 1.006× |
| stencil3d/large | Compiled entry | 1.131× | 0.947× | +19.4% (+17.7% to +20.7%) | 0.960× |

## Complete rows

| Case | Reached instructions | Separate edge reads removed | Result cells written | Packed bytes read |
| --- | ---: | ---: | ---: | ---: |
| stencil3d/small | 15,487 → 10,624 | 392 | 2,048 → 2,048 | 32,928 → 21,952 |
| stencil3d/stock | 86,406 → 86,354 | 1,800 | 18,184 → 16,384 | 201,600 → 201,600 |
| stencil3d/large | 208,709 → 198,637 | 2,888 | 41,288 → 38,400 | 485,184 → 485,184 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.119× → 1.109× |
| Compiled entry | 1.185× → 1.157× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 11/30.
