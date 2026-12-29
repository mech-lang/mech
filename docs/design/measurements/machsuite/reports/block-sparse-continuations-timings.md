# MachSuite timings for Mech `e1a42d5ca8`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `c74edc3245` and `e1a42d5ca8` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.107× → 1.102× | +0.4% | 11/30 | 1.155× → 1.160× | -0.4% | 10/30 |
| Frozen holdout | 3.109× → 3.115× | -0.2% | 1/9 | 3.071× → 3.095× | -0.8% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.091× → 2.071× | +0.9% | 2.475× → 2.390× | +3.5% |
| SpMV ELLPACK, stock | 1.802× → 1.874× | -3.8% | 1.465× → 1.782× | -17.8% |
| SpMV CRS, stock | 1.642× → 1.716× | -4.3% | 1.586× → 1.576× | +0.6% |
| SpMV CRS, small | 1.645× → 1.710× | -3.8% | 1.500× → 1.630× | -8.0% |
| MD Grid, small | 1.571× → 1.661× | -5.4% | 1.650× → 1.422× | +16.1% |
| SpMV ELLPACK, small | 1.764× → 1.556× | +13.4% | 1.697× → 1.571× | +8.0% |
| Radix Sort, small | 1.526× → 1.493× | +2.2% | 1.452× → 1.472× | -1.3% |
| MD KNN, small | 1.486× → 1.486× | 0.0% | 1.234× → 1.226× | +0.6% |
| Radix Sort, large | 1.326× → 1.350× | -1.8% | 1.342× → 1.327× | +1.2% |
| Needleman–Wunsch, small | 1.180× → 1.339× | -11.9% | 1.483× → 1.432× | +3.5% |
| Stencil 2D, large | 1.324× → 1.299× | +1.9% | 1.556× → 1.569× | -0.8% |
| SpMV ELLPACK, large | 1.225× → 1.219× | +0.5% | 2.031× → 1.915× | +6.0% |
| SpMV CRS, large | 1.384× → 1.192× | +16.1% | 1.268× → 1.394× | -9.1% |
| Radix Sort, stock | 1.189× → 1.172× | +1.5% | 1.214× → 1.219× | -0.4% |
| MD Grid, stock | 1.276× → 1.153× | +10.7% | 1.218× → 1.209× | +0.8% |
| Stencil 3D, large | 1.148× → 1.141× | +0.6% | 1.131× → 1.142× | -0.9% |
| Merge Sort, small | 1.087× → 1.090× | -0.3% | 0.997× → 1.000× | -0.3% |
| MD Grid, large | 1.045× → 1.056× | -1.0% | 1.057× → 1.061× | -0.3% |
| Stencil 2D, small | 1.049× → 1.020× | +2.9% | 2.106× → 2.132× | -1.2% |
| Backprop, small | 0.945× → 0.950× ✓ | -0.6% | 0.959× → 0.968× ✓ | -1.0% |
| Backprop, stock | 0.946× → 0.950× ✓ | -0.4% | 0.938× → 0.939× ✓ | -0.1% |
| Backprop, large | 0.939× → 0.938× ✓ | +0.1% | 0.948× → 0.942× ✓ | +0.5% |
| Stencil 3D, small | 0.831× → 0.862× ✓ | -3.6% | 1.203× → 1.176× | +2.3% |
| MD KNN, large | 0.870× → 0.849× ✓ | +2.4% | 0.800× → 0.801× ✓ | -0.1% |
| MD KNN, stock | 0.815× → 0.808× ✓ | +0.9% | 0.843× → 0.916× ✓ | -7.9% |
| Merge Sort, stock | 0.764× → 0.766× ✓ | -0.2% | 0.738× → 0.740× ✓ | -0.2% |
| Merge Sort, large | 0.712× → 0.710× ✓ | +0.2% | 0.701× → 0.691× ✓ | +1.5% |
| Stencil 3D, stock | 0.684× → 0.697× ✓ | -1.9% | 0.616× → 0.621× ✓ | -0.8% |
| Needleman–Wunsch, stock | 0.549× → 0.546× ✓ | +0.5% | 0.590× → 0.594× ✓ | -0.7% |
| Needleman–Wunsch, large | 0.443× → 0.440× ✓ | +0.7% | 0.458× → 0.459× ✓ | -0.1% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.223× → 9.276× | -0.6% | 8.979× → 9.039× | -0.7% |
| AES | 8.222× → 8.333× | -1.3% | 8.734× → 9.166× | -4.7% |
| Viterbi | 8.056× → 7.992× | +0.8% | 8.022× → 8.058× | -0.4% |
| FFT Transpose | 6.441× → 6.490× | -0.8% | 6.352× → 6.385× | -0.5% |
| BFS Queue | 2.674× → 2.670× | +0.2% | 2.813× → 2.822× | -0.3% |
| BFS Bulk | 2.450× → 2.405× | +1.9% | 2.190× → 2.186× | +0.2% |
| GEMM Blocked | 2.244× → 2.256× | -0.5% | 2.144× → 2.136× | +0.4% |
| KMP | 1.731× → 1.733× | -0.1% | 1.739× → 1.742× | -0.2% |
| GEMM Cubic | 0.271× → 0.274× ✓ | -1.3% | 0.265× → 0.266× ✓ | -0.6% |

## Compiler evidence

Each pair computes an ordered prefix. A 64-bit mask records which rows still need their checked suffix. Only the private output stores intermediate values. The streamed schedule for larger working sets is unchanged.

All 30 original and decoded optimization programs match strict Clang C. The 635 focused tests, 58,624 raw comparisons and 1,428 linked checks pass. The experiment includes 2,880 primary, 384 fixed-entry and 192 matched-load triplets.

The four-placement comparison confirms improvements in both complete calls and small compiled entry. Stock entry is inconclusive across the four layouts. The primary and matched-load entries slowed down while the 0x2e00 placement improved. The streamed path for large inputs retained its exact executable. Selection was frozen before holdout qualification.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## ELLPACK placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First indirect load matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ellpack/small | Complete call | 1.764× → 1.556× | +13.4% (+6.9% to +21.9%) | -4.4% (-10.0% to +1.5%) | +6.4% (-5.9% to +18.5%) | +6.3% (-5.2% to +13.3%) | +5.2% (+0.2% to +9.1%) |
| ellpack/small | Compiled entry | 1.697× → 1.571× | +8.0% (-1.0% to +17.9%) | +10.2% (+4.9% to +19.1%) | -1.9% (-8.8% to +7.6%) | +1.8% (-7.1% to +10.4%) | +4.4% (+0.7% to +9.1%) |
| ellpack/stock | Complete call | 1.802× → 1.874× | -3.8% (-9.5% to +5.5%) | +56.2% (+28.0% to +86.4%) | +7.5% (+0.9% to +35.1%) | -2.1% (-17.3% to +8.0%) | +12.1% (+5.1% to +20.8%) |
| ellpack/stock | Compiled entry | 1.465× → 1.782× | -17.8% (-24.7% to -8.1%) | +27.6% (+16.8% to +34.7%) | +3.7% (-3.0% to +10.2%) | -12.6% (-20.0% to -1.3%) | -1.2% (-5.1% to +3.3%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| ellpack/small | Complete call | 1.817× | 1.727× | +5.2% (+0.2% to +9.1%) |
| ellpack/small | Compiled entry | 1.797× | 1.721× | +4.4% (+0.7% to +9.1%) |
| ellpack/stock | Complete call | 2.052× | 1.830× | +12.1% (+5.1% to +20.8%) |
| ellpack/stock | Compiled entry | 1.646× | 1.667× | -1.2% (-5.1% to +3.3%) |

## Reached work on the frozen inputs

The numerical instruction trace checks raw outputs and replays memory addresses. The indexed reads exclude the initial scalar read used for signed-zero classification. The partial output updates incur one extra read and store each.

| Case | Branches | SIMD to integer moves | Indexed reads | Partial output updates | Leaf instructions executed |
| --- | ---: | ---: | ---: | ---: | ---: |
| ellpack/small | 1,177 → 699 | 156 → 9 | 932 → 1,096 | 0 → 18 | 11,066 → 11,568 |
| ellpack/stock | 2,504 → 1,550 | 385 → 16 | 2,322 → 2,426 | 0 → 75 | 24,544 → 24,987 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.107× → 1.102× |
| Compiled entry | 1.155× → 1.160× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 10/30.
