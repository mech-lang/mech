# MachSuite timings for Mech `2727cca3ee`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `5b8044f263` and `2727cca3ee` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.087× → 1.089× | -0.2% | 11/30 | 1.147× → 1.132× | +1.4% | 12/30 |
| Frozen holdout | 3.286× → 3.285× | 0.0% | 1/9 | 3.290× → 3.287× | +0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.234× → 2.692× | -17.0% | 2.466× → 2.476× | -0.4% |
| Stencil 2D, stock | 2.080× → 2.062× | +0.9% | 2.500× → 2.475× | +1.0% |
| SpMV CRS, stock | 1.661× → 1.782× | -6.8% | 1.432× → 1.431× | 0.0% |
| MD Grid, small | 1.639× → 1.689× | -2.9% | 1.438× → 1.466× | -1.9% |
| SpMV ELLPACK, small | 1.590× → 1.590× | 0.0% | 1.500× → 1.449× | +3.6% |
| Radix Sort, small | 1.485× → 1.503× | -1.2% | 1.461× → 1.443× | +1.3% |
| MD KNN, small | 1.493× → 1.493× | 0.0% | 1.284× → 1.254× | +2.4% |
| SpMV CRS, small | 1.459× → 1.417× | +2.9% | 1.466× → 1.449× | +1.2% |
| Radix Sort, large | 1.294× → 1.317× | -1.8% | 1.315× → 1.321× | -0.4% |
| SpMV ELLPACK, large | 1.247× → 1.306× | -4.5% | 2.077× → 2.030× | +2.3% |
| Needleman–Wunsch, small | 1.186× → 1.296× | -8.5% | 1.410× → 1.419× | -0.6% |
| Stencil 2D, large | 1.303× → 1.286× | +1.3% | 1.528× → 1.525× | +0.1% |
| MD Grid, stock | 1.189× → 1.203× | -1.2% | 1.165× → 1.210× | -3.8% |
| Radix Sort, stock | 1.177× → 1.178× | -0.1% | 1.221× → 1.222× | -0.1% |
| SpMV CRS, large | 1.152× → 1.166× | -1.2% | 1.257× → 1.426× | -11.9% |
| Stencil 2D, small | 1.067× → 1.105× | -3.4% | 2.333× → 2.277× | +2.5% |
| MD Grid, large | 1.087× → 1.090× | -0.3% | 1.093× → 1.095× | -0.2% |
| Merge Sort, small | 1.053× → 0.991× | +6.2% | 0.959× → 0.888× ✓ | +8.0% |
| Stencil 3D, large | 0.966× → 0.986× | -2.0% | 0.958× → 0.933× ✓ | +2.7% |
| Backprop, small | 0.983× → 0.985× ✓ | -0.3% | 0.975× → 0.974× ✓ | +0.1% |
| Backprop, stock | 0.949× → 0.950× ✓ | -0.2% | 0.947× → 0.948× ✓ | -0.1% |
| Backprop, large | 0.949× → 0.950× ✓ | -0.1% | 0.947× → 0.947× ✓ | 0.0% |
| Stencil 3D, small | 0.881× → 0.918× ✓ | -4.0% | 1.077× → 1.141× | -5.6% |
| MD KNN, large | 0.845× → 0.853× ✓ | -1.0% | 0.794× → 0.807× ✓ | -1.6% |
| MD KNN, stock | 0.833× → 0.802× ✓ | +3.9% | 0.921× → 0.907× ✓ | +1.6% |
| Merge Sort, stock | 0.734× → 0.619× ✓ | +18.5% | 0.712× → 0.596× ✓ | +19.5% |
| Stencil 3D, stock | 0.590× → 0.617× ✓ | -4.4% | 0.530× → 0.526× ✓ | +0.6% |
| Merge Sort, large | 0.694× → 0.548× ✓ | +26.7% | 0.687× → 0.541× ✓ | +27.0% |
| Needleman–Wunsch, stock | 0.544× → 0.538× ✓ | +1.0% | 0.591× → 0.587× ✓ | +0.8% |
| Needleman–Wunsch, large | 0.439× → 0.438× ✓ | +0.2% | 0.455× → 0.458× ✓ | -0.5% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 12.245× → 12.246× | 0.0% | 14.305× → 14.205× | +0.7% |
| FFT | 9.350× → 9.333× | +0.2% | 9.222× → 9.236× | -0.1% |
| Viterbi | 8.116× → 8.087× | +0.4% | 8.155× → 8.138× | +0.2% |
| FFT Transpose | 6.854× → 6.920× | -1.0% | 6.800× → 6.803× | 0.0% |
| BFS Queue | 2.747× → 2.751× | -0.2% | 2.807× → 2.922× | -3.9% |
| BFS Bulk | 2.378× → 2.365× | +0.5% | 2.203× → 2.144× | +2.8% |
| GEMM Blocked | 2.230× → 2.243× | -0.6% | 2.138× → 2.135× | +0.1% |
| KMP | 1.764× → 1.759× | +0.2% | 1.742× → 1.743× | -0.1% |
| GEMM Cubic | 0.273× → 0.271× ✓ | +0.6% | 0.268× → 0.265× ✓ | +1.2% |

## Compiler evidence

Where four disjoint ranges fit, four independent cursor choices share the same progress update and loop branch. Each range retains the original order and tie treatment. The compiler still writes the complete mirrored scratch and resumes ordinary execution at the first incomplete range.

All 120 combinations of optimization case, boundary and input form match the published compiler's output digest and storage trace. The four placements match the primary entry, two fixed entries and the first load in the main selection loop. Each layout receives equal weight.

The 638 focused tests, 21,120 independent span checks, 48 linked recovery checks, and all 30 original and decoded reference-output qualifications passed.

All six speedup intervals exclude zero, with the largest gains where more wide groups are reached. Small entry clears the parity test. The small complete call is 0.982× with upper bound 1.001× across four placements. Its speedup is confirmed but the margin below Clang remains inconclusive. The 30-instruction loop replaces two 16-instruction iterations and halves their progress branches. The input and scratch loads and stores are unchanged. No stack accesses occur in the wide loop. The extra path increases root code by 536 bytes with the same stack frame.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Merge Sort placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Paired loop matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| merge/small | Complete call | 1.053× → 0.991× | +6.2% (+2.0% to +11.1%) | +12.6% (+9.0% to +15.9%) | +8.5% (+5.7% to +14.2%) | +5.5% (+1.2% to +10.0%) | +8.2% (+6.4% to +10.5%) |
| merge/small | Compiled entry | 0.959× → 0.888× | +8.0% (+3.6% to +13.4%) | +9.5% (+6.3% to +13.4%) | +8.4% (+4.0% to +13.0%) | +7.5% (+4.8% to +11.0%) | +8.3% (+6.5% to +10.7%) |
| merge/stock | Complete call | 0.734× → 0.619× | +18.5% (+15.4% to +21.0%) | +18.5% (+17.1% to +21.5%) | +19.6% (+15.6% to +22.0%) | +19.6% (+17.7% to +21.3%) | +19.1% (+17.6% to +20.3%) |
| merge/stock | Compiled entry | 0.712× → 0.596× | +19.5% (+17.0% to +22.1%) | +19.4% (+17.0% to +22.7%) | +23.7% (+20.2% to +26.4%) | +21.0% (+18.1% to +23.8%) | +20.9% (+19.4% to +22.3%) |
| merge/large | Complete call | 0.694× → 0.548× | +26.7% (+25.9% to +27.5%) | +26.2% (+25.8% to +27.1%) | +26.6% (+25.6% to +27.3%) | +26.9% (+25.8% to +27.8%) | +26.6% (+26.2% to +27.0%) |
| merge/large | Compiled entry | 0.687× → 0.541× | +27.0% (+26.1% to +28.3%) | +27.4% (+26.5% to +28.2%) | +27.2% (+26.6% to +27.8%) | +27.0% (+26.0% to +28.6%) | +27.2% (+26.7% to +27.7%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| merge/small | Complete call | 1.062× | 0.982× | +8.2% (+6.4% to +10.5%) |
| merge/small | Compiled entry | 0.960× | 0.886× | +8.3% (+6.5% to +10.7%) |
| merge/stock | Complete call | 0.736× | 0.618× | +19.1% (+17.6% to +20.3%) |
| merge/stock | Compiled entry | 0.717× | 0.593× | +20.9% (+19.4% to +22.3%) |
| merge/large | Complete call | 0.694× | 0.548× | +26.6% (+26.2% to +27.0%) |
| merge/large | Compiled entry | 0.688× | 0.541× | +27.2% (+26.7% to +27.7%) |

## Multi-range selection loop

The table counts the instructions and progress branches of the reached wide selection iterations. Mirror copies, admission, tail ranges, and both shorter passes are outside these counts. Every selected output still reads its two ends and stores one word.

| Case | Affected cells | Branches before → after | Loop instructions before → after |
| --- | ---: | ---: | ---: |
| merge/small | 2,560 | 1,280 → 640 | 20,480 → 19,200 |
| merge/stock | 14,336 | 7,168 → 3,584 | 114,688 → 107,520 |
| merge/large | 73,728 | 36,864 → 18,432 | 589,824 → 552,960 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.087× → 1.089× |
| Compiled entry | 1.147× → 1.132× |

Cases below the unrounded upper 95% bound at both boundaries went from 11/30 to 10/30.
