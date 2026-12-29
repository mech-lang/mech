# MachSuite timings for Mech `155dd33a6b`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `e1a42d5ca8` and `155dd33a6b` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.119× → 1.109× | +0.9% | 11/30 | 1.189× → 1.172× | +1.5% | 10/30 |
| Frozen holdout | 3.284× → 3.290× | -0.2% | 1/9 | 3.322× → 3.323× | 0.0% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.790× → 2.562× | +8.9% | 2.690× → 2.870× | -6.3% |
| Stencil 2D, stock | 1.988× → 2.075× | -4.2% | 2.386× → 2.410× | -1.0% |
| SpMV CRS, stock | 1.687× → 1.728× | -2.4% | 1.490× → 1.520× | -2.0% |
| MD Grid, small | 1.805× → 1.564× | +15.4% | 1.617× → 1.408× | +14.9% |
| SpMV CRS, small | 1.515× → 1.557× | -2.7% | 1.630× → 1.629× | 0.0% |
| SpMV ELLPACK, small | 1.661× → 1.520× | +9.3% | 1.621× → 1.518× | +6.8% |
| MD KNN, small | 1.486× → 1.507× | -1.4% | 1.216× → 1.231× | -1.2% |
| Radix Sort, small | 1.482× → 1.485× | -0.2% | 1.439× → 1.456× | -1.2% |
| Stencil 2D, large | 1.350× → 1.335× | +1.2% | 1.519× → 1.534× | -1.0% |
| Needleman–Wunsch, small | 1.320× → 1.318× | +0.2% | 1.506× → 1.441× | +4.6% |
| Radix Sort, large | 1.303× → 1.289× | +1.0% | 1.328× → 1.329× | -0.1% |
| SpMV CRS, large | 1.398× → 1.239× | +12.9% | 1.590× → 1.382× | +15.1% |
| SpMV ELLPACK, large | 1.218× → 1.234× | -1.3% | 2.049× → 2.056× | -0.3% |
| MD Grid, stock | 1.142× → 1.227× | -7.0% | 1.183× → 1.174× | +0.8% |
| Radix Sort, stock | 1.199× → 1.185× | +1.2% | 1.213× → 1.219× | -0.5% |
| Stencil 3D, large | 1.160× → 1.155× | +0.5% | 1.124× → 1.124× | 0.0% |
| MD Grid, large | 1.088× → 1.052× | +3.4% | 1.092× → 1.029× | +6.2% |
| Merge Sort, small | 1.054× → 1.036× | +1.7% | 1.021× → 0.985× | +3.7% |
| Backprop, small | 0.975× → 0.973× ✓ | +0.3% | 0.959× → 0.976× ✓ | -1.7% |
| Stencil 2D, small | 0.972× → 0.963× | +1.0% | 2.104× → 2.052× | +2.6% |
| Backprop, large | 0.949× → 0.947× ✓ | +0.2% | 0.944× → 0.943× ✓ | +0.2% |
| Backprop, stock | 0.949× → 0.947× ✓ | +0.2% | 0.941× → 0.945× ✓ | -0.3% |
| Stencil 3D, small | 0.840× → 0.931× ✓ | -9.8% | 1.253× → 1.280× | -2.1% |
| MD KNN, large | 0.836× → 0.834× ✓ | +0.4% | 0.789× → 0.787× ✓ | +0.3% |
| MD KNN, stock | 0.803× → 0.825× ✓ | -2.6% | 0.922× → 0.857× ✓ | +7.5% |
| Merge Sort, stock | 0.759× → 0.740× ✓ | +2.5% | 0.741× → 0.730× ✓ | +1.5% |
| Merge Sort, large | 0.702× → 0.698× ✓ | +0.5% | 0.695× → 0.688× ✓ | +1.0% |
| Stencil 3D, stock | 0.688× → 0.672× ✓ | +2.4% | 0.631× → 0.621× ✓ | +1.6% |
| Needleman–Wunsch, stock | 0.548× → 0.543× ✓ | +0.8% | 0.588× → 0.588× ✓ | 0.0% |
| Needleman–Wunsch, large | 0.444× → 0.452× ✓ | -1.7% | 0.458× → 0.461× ✓ | -0.6% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.839× → 11.993× | -1.3% | 15.279× → 15.223× | +0.4% |
| FFT | 9.416× → 9.374× | +0.4% | 8.920× → 9.098× | -2.0% |
| Viterbi | 8.387× → 8.395× | -0.1% | 8.456× → 8.423× | +0.4% |
| FFT Transpose | 6.550× → 6.694× | -2.1% | 6.558× → 6.523× | +0.5% |
| BFS Queue | 2.784× → 2.765× | +0.7% | 2.967× → 3.005× | -1.2% |
| BFS Bulk | 2.474× → 2.460× | +0.5% | 2.277× → 2.273× | +0.2% |
| GEMM Blocked | 2.219× → 2.212× | +0.3% | 2.083× → 2.123× | -1.9% |
| KMP | 1.754× → 1.747× | +0.4% | 1.749× → 1.693× | +3.3% |
| GEMM Cubic | 0.271× → 0.272× ✓ | -0.5% | 0.265× → 0.265× ✓ | +0.2% |

## Compiler evidence

The compiler keeps the four source words of a short reflected range in registers. Each choice retains the unconsumed prefix or suffix, including ties. The observable mirrored scratch writes still occur. The wider paired loop retains its 16 instructions and the single loop retains nine.

All 120 combinations of optimization case, boundary and input form match the published compiler's output digest and storage trace. The four placements match the primary entry, two fixed entries and the wider paired loop. Each layout receives equal weight.

The 636 focused tests, 16,320 independent span checks, 48 linked recovery checks, and all 30 original and decoded reference-output qualifications passed.

Retain the change. All six speedup intervals favor the new schedule across four placements. The small compiled-entry estimate is below C, but its upper bound is 1.001×. The small complete call remains above C. For Merge Sort both C timers bracket the same in-place function. Mech’s complete call includes binding, heap setup and cleanup. The compiled entry still includes both payload requests and the input copy.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Merge Sort placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Paired loop matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| merge/small | Complete call | 1.054× → 1.036× | +1.7% (-2.2% to +4.1%) | +5.1% (+1.1% to +9.6%) | +0.8% (-1.9% to +4.6%) | +5.2% (+0.3% to +10.1%) | +3.2% (+1.4% to +5.3%) |
| merge/small | Compiled entry | 1.021× → 0.985× | +3.7% (-0.3% to +6.9%) | +3.8% (0.0% to +8.4%) | +4.7% (+0.9% to +8.7%) | 0.0% (-2.7% to +3.1%) | +3.0% (+1.2% to +4.9%) |
| merge/stock | Complete call | 0.759× → 0.740× | +2.5% (+0.9% to +4.2%) | +3.3% (+1.0% to +5.6%) | +1.4% (-0.9% to +3.4%) | +4.7% (+2.9% to +6.4%) | +3.0% (+2.0% to +4.0%) |
| merge/stock | Compiled entry | 0.741× → 0.730× | +1.5% (-0.3% to +4.9%) | +3.1% (+1.6% to +5.3%) | +1.9% (0.0% to +4.2%) | +3.8% (+2.0% to +5.4%) | +2.6% (+1.7% to +3.8%) |
| merge/large | Complete call | 0.702× → 0.698× | +0.5% (+0.1% to +1.2%) | +1.5% (+0.7% to +2.1%) | +0.9% (+0.3% to +1.4%) | +0.4% (-0.5% to +1.1%) | +0.8% (+0.5% to +1.1%) |
| merge/large | Compiled entry | 0.695× → 0.688× | +1.0% (+0.6% to +1.5%) | +1.4% (+0.7% to +1.9%) | +0.9% (+0.4% to +1.3%) | +0.5% (-1.2% to +1.4%) | +1.0% (+0.5% to +1.3%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| merge/small | Complete call | 1.120× | 1.085× | +3.2% (+1.4% to +5.3%) |
| merge/small | Compiled entry | 1.017× | 0.987× | +3.0% (+1.2% to +4.9%) |
| merge/stock | Complete call | 0.766× | 0.743× | +3.0% (+2.0% to +4.0%) |
| merge/stock | Compiled entry | 0.744× | 0.725× | +2.6% (+1.7% to +3.8%) |
| merge/large | Complete call | 0.703× | 0.697× | +0.8% (+0.5% to +1.1%) |
| merge/large | Compiled entry | 0.696× | 0.690× | +1.0% (+0.5% to +1.3%) |

## Four-cell pass

The new 27-instruction loop contains two pair loads from the input, four pair stores, six compare instructions including loop control, and nine conditional selects. Three logical choices remain. The table counts scratch read traffic only. Both arrays still receive every required store.

| Case | Groups | Indexed scratch words before → after | Read bytes removed |
| --- | ---: | ---: | ---: |
| merge/small | 128 | 1,024 → 0 | 8,192 |
| merge/stock | 512 | 4,096 → 0 | 32,768 |
| merge/large | 2,048 | 16,384 → 0 | 131,072 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.119× → 1.109× |
| Compiled entry | 1.189× → 1.172× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 10/30.
