# MachSuite timings for Mech `bef5b707d6`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `f5713c28e1` and `bef5b707d6` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.063× → 1.059× | +0.4% | 14/30 | 1.103× → 1.122× | -1.6% | 13/30 |
| Frozen holdout | 3.139× → 3.135× | +0.1% | 1/9 | 3.134× → 3.125× | +0.3% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.594× → 2.431× | +6.7% | 2.269× → 2.546× | -10.9% |
| Stencil 2D, stock | 2.061× → 2.000× | +3.0% | 2.377× → 2.442× | -2.7% |
| SpMV CRS, stock | 1.653× → 1.677× | -1.4% | 1.472× → 1.556× | -5.5% |
| SpMV ELLPACK, small | 1.603× → 1.671× | -4.1% | 1.500× → 1.554× | -3.5% |
| MD Grid, small | 1.627× → 1.605× | +1.4% | 1.456× → 1.577× | -7.7% |
| MD KNN, small | 1.507× → 1.557× | -3.2% | 1.296× → 1.288× | +0.6% |
| SpMV CRS, small | 1.628× → 1.542× | +5.6% | 1.501× → 1.483× | +1.2% |
| Radix Sort, small | 1.477× → 1.457× | +1.4% | 1.439× → 1.432× | +0.5% |
| Stencil 2D, large | 1.315× → 1.322× | -0.5% | 1.549× → 1.534× | +1.0% |
| Radix Sort, large | 1.296× → 1.306× | -0.7% | 1.320× → 1.321× | -0.1% |
| Needleman–Wunsch, small | 1.338× → 1.282× | +4.4% | 1.373× → 1.403× | -2.2% |
| SpMV ELLPACK, large | 1.183× → 1.199× | -1.3% | 2.029× → 2.041× | -0.6% |
| MD Grid, stock | 1.216× → 1.199× | +1.4% | 1.060× → 1.054× | +0.6% |
| Radix Sort, stock | 1.183× → 1.185× | -0.2% | 1.208× → 1.213× | -0.4% |
| SpMV CRS, large | 1.095× → 1.109× | -1.3% | 1.287× → 1.327× | -3.0% |
| Backprop, small | 0.975× → 0.981× ✓ | -0.6% | 0.978× → 0.976× ✓ | +0.2% |
| MD Grid, large | 0.972× → 0.973× ✓ | -0.1% | 0.966× → 0.960× ✓ | +0.6% |
| Backprop, stock | 0.949× → 0.950× ✓ | -0.1% | 0.948× → 0.948× ✓ | 0.0% |
| Backprop, large | 0.950× → 0.948× ✓ | +0.1% | 0.947× → 0.947× ✓ | 0.0% |
| Stencil 3D, large | 0.947× → 0.939× ✓ | +0.9% | 0.915× → 0.911× ✓ | +0.5% |
| Stencil 2D, small | 0.938× → 0.938× | 0.0% | 2.158× → 2.263× | -4.6% |
| Merge Sort, small | 0.917× → 0.917× ✓ | 0.0% | 0.802× → 0.794× ✓ | +1.1% |
| Stencil 3D, small | 0.845× → 0.874× ✓ | -3.4% | 1.079× → 1.263× | -14.6% |
| MD KNN, large | 0.859× → 0.859× ✓ | 0.0% | 0.801× → 0.806× ✓ | -0.6% |
| MD KNN, stock | 0.841× → 0.819× ✓ | +2.6% | 0.894× → 0.913× ✓ | -2.1% |
| Stencil 3D, stock | 0.598× → 0.597× ✓ | +0.3% | 0.533× → 0.522× ✓ | +2.2% |
| Merge Sort, stock | 0.575× → 0.570× ✓ | +0.8% | 0.549× → 0.541× ✓ | +1.4% |
| Needleman–Wunsch, stock | 0.543× → 0.538× ✓ | +0.9% | 0.599× → 0.595× ✓ | +0.7% |
| Merge Sort, large | 0.511× → 0.511× ✓ | 0.0% | 0.505× → 0.503× ✓ | +0.4% |
| Needleman–Wunsch, large | 0.439× → 0.437× ✓ | +0.4% | 0.455× → 0.454× ✓ | +0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.030× → 9.155× | -1.4% | 8.940× → 8.933× | +0.1% |
| Viterbi | 8.465× → 8.378× | +1.0% | 8.367× → 8.396× | -0.4% |
| AES | 8.220× → 8.193× | +0.3% | 9.827× → 9.756× | +0.7% |
| FFT Transpose | 6.945× → 6.982× | -0.5% | 6.798× → 6.730× | +1.0% |
| BFS Queue | 2.864× → 2.903× | -1.3% | 2.832× → 2.841× | -0.3% |
| BFS Bulk | 2.381× → 2.333× | +2.1% | 2.243× → 2.226× | +0.8% |
| GEMM Blocked | 2.163× → 2.160× | +0.1% | 2.072× → 2.059× | +0.6% |
| KMP | 1.729× → 1.732× | -0.2% | 1.723× → 1.722× | 0.0% |
| GEMM Cubic | 0.266× → 0.263× ✓ | +1.0% | 0.258× → 0.258× ✓ | 0.0% |

## Compiler evidence

Even heights and a bounded expression size admit a pair of consecutive updates. Each loop iteration now replaces both row parameters. All input addresses, extracts and ordered arithmetic stay the same, as do the checked boundaries and scratch lifetime.

The fallback to the original word-width computation runs before publication on an out-of-range input. All 30 optimization cases passed the strict Clang check from original and decoded programs. The native shape tests cover 1,008 cases, with 1,832 linked status and recovery comparisons.

All changed cases have 48 paired blocks at each boundary in each of four matched placements. Counts below follow instruction replay on the frozen inputs.

The four matched placements support the stock improvement at both boundaries and the small loss at both boundaries. Keep the stock result and split off one-vector rows in the next change. Large is inconclusive. A separate same-buffer crossover with the exact arithmetic leaves reverses the direction on warm calls at both aligned loop addresses (small about +0.9%, stock about −2.4%). Cold intervals overlap zero. The thin-host result cannot be attributed solely to the shorter instruction sequence. These 1,152 diagnostic pairs are excluded from the score.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Stencil 3D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| stencil3d/small | Complete call | 0.845× → 0.874× | -3.4% (-11.5% to +3.6%) | -10.5% (-16.7% to -5.3%) | -1.8% (-10.7% to +2.8%) | -1.6% (-9.2% to +4.0%) | -4.4% (-8.6% to -1.8%) |
| stencil3d/small | Compiled entry | 1.079× → 1.263× | -14.6% (-20.0% to -6.7%) | +1.1% (-4.5% to +10.2%) | -5.5% (-12.7% to +4.4%) | -14.5% (-19.3% to -6.2%) | -8.6% (-11.5% to -4.3%) |
| stencil3d/stock | Complete call | 0.598× → 0.597× | +0.3% (-5.7% to +7.4%) | +8.7% (+0.3% to +16.6%) | +3.3% (-1.0% to +9.1%) | +8.8% (-4.4% to +13.4%) | +5.2% (+0.9% to +8.3%) |
| stencil3d/stock | Compiled entry | 0.533× → 0.522× | +2.2% (-1.8% to +6.5%) | +1.9% (-1.6% to +8.0%) | +1.6% (-2.5% to +4.8%) | +3.6% (-1.8% to +7.3%) | +2.3% (+0.3% to +4.5%) |
| stencil3d/large | Complete call | 0.947× → 0.939× | +0.9% (-3.1% to +9.7%) | +1.8% (-0.1% to +5.5%) | +0.4% (-4.6% to +6.4%) | +2.5% (-4.2% to +5.8%) | +1.4% (-0.8% to +4.2%) |
| stencil3d/large | Compiled entry | 0.915× → 0.911× | +0.5% (-2.4% to +4.1%) | -2.5% (-6.4% to +1.6%) | +1.8% (-0.8% to +4.8%) | -3.5% (-6.9% to -1.6%) | -1.0% (-2.5% to +0.7%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| stencil3d/small | Complete call | 0.833× | 0.871× | -4.4% (-8.6% to -1.8%) | 0.901× |
| stencil3d/small | Compiled entry | 1.131× | 1.238× | -8.6% (-11.5% to -4.3%) | 1.291× |
| stencil3d/stock | Complete call | 0.627× | 0.596× | +5.2% (+0.9% to +8.3%) | 0.619× |
| stencil3d/stock | Compiled entry | 0.533× | 0.520× | +2.3% (+0.3% to +4.5%) | 0.531× |
| stencil3d/large | Complete call | 0.963× | 0.949× | +1.4% (-0.8% to +4.2%) | 0.967× |
| stencil3d/large | Compiled entry | 0.908× | 0.917× | -1.0% (-2.5% to +0.7%) | 0.930× |

## Complete rows

| Case | Reached instructions | Arithmetic loop iterations | Result cells written | Packed bytes read |
| --- | ---: | ---: | ---: | ---: |
| stencil3d/small | 11,646 → 10,962 | 196 → 98 | 2,048 → 2,048 | 9,856 → 9,856 |
| stencil3d/stock | 88,214 → 84,614 | 900 → 450 | 16,384 → 16,384 | 88,320 → 88,320 |
| stencil3d/large | 201,601 → 194,381 | 1,444 → 722 | 38,400 → 38,400 | 211,584 → 211,584 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.063× → 1.059× |
| Compiled entry | 1.103× → 1.122× |

Cases below the unrounded upper 95% bound at both boundaries went from 12/30 to 13/30.
