# MachSuite timings for Mech `9de0620501`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `251991a1ce` and `9de0620501` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.111× → 1.117× | -0.5% | 11/30 | 1.200× → 1.184× | +1.4% | 10/30 |
| Frozen holdout | 3.272× → 3.268× | +0.1% | 1/9 | 3.316× → 3.334× | -0.5% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.894× → 2.935× | -1.4% | 3.029× → 2.912× | +4.0% |
| Stencil 2D, stock | 2.100× → 2.094× | +0.3% | 2.412× → 2.412× | 0.0% |
| SpMV ELLPACK, small | 1.603× → 1.644× | -2.5% | 1.863× → 1.863× | 0.0% |
| MD Grid, small | 1.541× → 1.637× | -5.9% | 1.414× → 1.417× | -0.2% |
| SpMV CRS, stock | 1.622× → 1.630× | -0.5% | 1.670× → 1.585× | +5.4% |
| SpMV CRS, small | 1.618× → 1.516× | +6.8% | 1.593× → 1.574× | +1.2% |
| MD KNN, small | 1.444× → 1.500× | -3.7% | 1.209× → 1.231× | -1.8% |
| Radix Sort, small | 1.482× → 1.482× | 0.0% | 1.441× → 1.444× | -0.2% |
| Stencil 2D, large | 1.328× → 1.338× | -0.8% | 1.530× → 1.525× | +0.3% |
| Radix Sort, large | 1.298× → 1.316× | -1.3% | 1.316× → 1.320× | -0.3% |
| MD Grid, stock | 1.225× → 1.295× | -5.4% | 1.221× → 1.108× | +10.2% |
| Needleman–Wunsch, small | 1.264× → 1.264× | 0.0% | 1.405× → 1.429× | -1.7% |
| SpMV ELLPACK, large | 1.209× → 1.260× | -4.1% | 1.983× → 1.919× | +3.3% |
| Radix Sort, stock | 1.177× → 1.177× | 0.0% | 1.223× → 1.226× | -0.2% |
| Stencil 3D, large | 1.130× → 1.131× | -0.1% | 1.130× → 1.147× | -1.5% |
| SpMV CRS, large | 1.075× → 1.131× | -5.0% | 1.419× → 1.250× | +13.5% |
| MD Grid, large | 1.101× → 1.097× | +0.3% | 1.085× → 1.086× | -0.1% |
| Merge Sort, small | 1.127× → 1.065× | +5.8% | 1.044× → 0.997× | +4.8% |
| Stencil 2D, small | 1.000× → 1.009× | -0.9% | 2.289× → 2.210× | +3.6% |
| Backprop, small | 0.986× → 0.973× ✓ | +1.3% | 0.970× → 0.978× ✓ | -0.8% |
| Backprop, stock | 0.950× → 0.950× ✓ | 0.0% | 0.946× → 0.948× ✓ | -0.3% |
| Backprop, large | 0.949× → 0.948× ✓ | +0.1% | 0.946× → 0.946× ✓ | 0.0% |
| Stencil 3D, small | 0.866× → 0.865× ✓ | 0.0% | 1.233× → 1.260× | -2.1% |
| MD KNN, large | 0.842× → 0.853× ✓ | -1.4% | 0.809× → 0.811× ✓ | -0.2% |
| MD KNN, stock | 0.792× → 0.806× ✓ | -1.8% | 0.916× → 0.927× ✓ | -1.2% |
| Merge Sort, stock | 0.789× → 0.770× ✓ | +2.5% | 0.765× → 0.748× ✓ | +2.2% |
| Merge Sort, large | 0.726× → 0.710× ✓ | +2.3% | 0.721× → 0.706× ✓ | +2.2% |
| Stencil 3D, stock | 0.692× → 0.684× ✓ | +1.2% | 0.638× → 0.622× ✓ | +2.4% |
| Needleman–Wunsch, stock | 0.542× → 0.548× ✓ | -1.0% | 0.603× → 0.600× ✓ | +0.3% |
| Needleman–Wunsch, large | 0.439× → 0.438× ✓ | +0.3% | 0.460× → 0.456× ✓ | +0.8% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 12.030× → 12.146× | -0.9% | 15.723× → 15.556× | +1.1% |
| FFT | 9.266× → 9.263× | 0.0% | 9.202× → 9.284× | -0.9% |
| Viterbi | 8.116× → 8.122× | -0.1% | 8.144× → 8.137× | +0.1% |
| FFT Transpose | 6.564× → 6.630× | -1.0% | 6.294× → 6.338× | -0.7% |
| BFS Queue | 2.804× → 2.703× | +3.7% | 2.972× → 3.061× | -2.9% |
| BFS Bulk | 2.369× → 2.387× | -0.7% | 2.209× → 2.209× | 0.0% |
| GEMM Blocked | 2.240× → 2.247× | -0.3% | 2.126× → 2.139× | -0.6% |
| KMP | 1.775× → 1.776× | 0.0% | 1.755× → 1.755× | 0.0% |
| GEMM Cubic | 0.274× → 0.273× ✓ | +0.3% | 0.267× → 0.269× ✓ | -0.9% |

## Compiler evidence

Both spans have equal length. One offset from the end locates both output cells and both low input cells. The two exclusive high cursors update independently with unshifted subtraction. The emitted loop retains four loads and two stores per paired visit.

All 30 original and decoded optimization cases match strict Clang C. The native suite, 392 independent backend checks, 16,320 span checks and 48 linked recovery comparisons pass.

The four preplanned placements confirm gains at both boundaries for each Merge Sort size. The stock and large cases retain strict parity at every placement. The small complete-call and compiled-entry upper bounds are 1.102× and 1.015× in the pooled comparisons. Selection was recorded before timing the frozen holdout.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Merge Sort placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| merge/small | Complete call | 1.127× → 1.065× | +5.8% (+1.9% to +8.1%) | +4.4% (+0.3% to +9.3%) | +3.0% (+0.8% to +7.8%) | +2.2% (-1.6% to +3.8%) | +3.8% (+1.9% to +5.6%) |
| merge/small | Compiled entry | 1.044× → 0.997× | +4.8% (+0.9% to +7.9%) | +2.1% (0.0% to +3.8%) | +2.9% (0.0% to +5.6%) | +3.9% (+0.9% to +6.1%) | +3.4% (+1.7% to +4.6%) |
| merge/stock | Complete call | 0.789× → 0.770× | +2.5% (+0.7% to +4.3%) | +2.2% (+0.7% to +3.7%) | +3.1% (+0.9% to +4.6%) | +2.0% (+0.9% to +4.2%) | +2.4% (+1.6% to +3.3%) |
| merge/stock | Compiled entry | 0.765× → 0.748× | +2.2% (+0.8% to +4.3%) | +3.5% (+1.8% to +4.3%) | +3.1% (+0.9% to +4.5%) | -0.2% (-2.2% to +1.7%) | +2.1% (+1.2% to +2.9%) |
| merge/large | Complete call | 0.726× → 0.710× | +2.3% (+1.6% to +2.7%) | +2.6% (+2.1% to +3.0%) | +2.3% (+2.1% to +2.9%) | +2.4% (+1.7% to +3.0%) | +2.4% (+2.2% to +2.7%) |
| merge/large | Compiled entry | 0.721× → 0.706× | +2.2% (+1.7% to +2.9%) | +2.2% (+1.7% to +2.6%) | +2.3% (+2.0% to +2.7%) | +2.3% (+1.9% to +2.8%) | +2.2% (+2.0% to +2.5%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| merge/small | Complete call | 1.130× | 1.088× | +3.8% (+1.9% to +5.6%) |
| merge/small | Compiled entry | 1.036× | 1.002× | +3.4% (+1.7% to +4.6%) |
| merge/stock | Complete call | 0.779× | 0.761× | +2.4% (+1.6% to +3.3%) |
| merge/stock | Compiled entry | 0.759× | 0.743× | +2.1% (+1.2% to +2.9%) |
| merge/large | Complete call | 0.728× | 0.711× | +2.4% (+2.2% to +2.7%) |
| merge/large | Compiled entry | 0.722× | 0.706× | +2.2% (+2.0% to +2.5%) |

## Verified continuing loop

| Case | Instructions for two outputs | Comparisons of input values |
| --- | ---: | ---: |
| merge/small | 24 → 16 | 2 → 2 |
| merge/stock | 24 → 16 | 2 → 2 |
| merge/large | 24 → 16 | 2 → 2 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.111× → 1.117× |
| Compiled entry | 1.200× → 1.184× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 10/30.
