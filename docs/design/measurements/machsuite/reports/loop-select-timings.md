# MachSuite timings for Mech `26824db469`

The optimization set contains 30 cases from ten kernels at small, stock, and large sizes. The frozen holdout contains nine stock cases. All 39 compiled and matched the reference outputs in source and decoded forms at both timing boundaries.

The previous and new ratios use fresh samples of `7c23727615` and `26824db469` on Apple M3 against strict Clang 23.1.4 C. Each case and boundary has 48 matched blocks. Speedup uses the paired Mech runtime ratio minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Complete call parity | Compiled entry Mech/C | Speedup | Entry parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 3.290× → 3.302× | -0.3% | 0/30 | 3.724× → 3.687× | +1.0% | 1/30 |
| Frozen holdout | 3.806× → 3.808× | -0.1% | 1/9 | 3.862× → 3.886× | -0.6% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Radix Sort, large | 12.539× → 12.582× | -0.3% | 12.623× → 12.648× | -0.2% |
| Radix Sort, small | 12.051× → 12.253× | -1.7% | 12.442× → 12.523× | -0.6% |
| Radix Sort, stock | 12.132× → 12.063× | +0.6% | 12.509× → 12.298× | +1.7% |
| Merge Sort, small | 7.637× → 7.586× | +0.7% | 7.570× → 7.523× | +0.6% |
| Merge Sort, stock | 6.701× → 6.685× | +0.2% | 6.782× → 6.790× | -0.1% |
| Merge Sort, large | 6.530× → 6.545× | -0.2% | 6.566× → 6.630× | -1.0% |
| Needleman–Wunsch, small | 6.281× → 6.132× | +2.4% | 8.031× → 7.638× | +5.1% |
| Needleman–Wunsch, large | 6.067× → 5.858× | +3.6% | 6.369× → 6.277× | +1.5% |
| Needleman–Wunsch, stock | 5.624× → 5.376× | +4.6% | 6.408× → 6.003× | +6.8% |
| MD Grid, small | 4.697× → 4.631× | +1.4% | 4.469× → 4.379× | +2.1% |
| MD Grid, stock | 3.714× → 3.750× | -1.0% | 3.652× → 3.644× | +0.2% |
| MD KNN, small | 3.404× → 3.468× | -1.8% | 3.339× → 3.429× | -2.6% |
| SpMV ELLPACK, large | 3.350× → 3.465× | -3.3% | 4.259× → 4.071× | +4.6% |
| MD Grid, large | 3.290× → 3.304× | -0.4% | 3.287× → 3.266× | +0.6% |
| SpMV ELLPACK, stock | 3.146× → 3.138× | +0.3% | 3.673× → 3.428× | +7.1% |
| MD KNN, large | 3.037× → 3.048× | -0.4% | 3.030× → 2.949× | +2.8% |
| Stencil 2D, stock | 2.910× → 2.962× | -1.7% | 3.483× → 3.467× | +0.5% |
| MD KNN, stock | 2.681× → 2.671× | +0.4% | 3.095× → 3.095× | 0.0% |
| SpMV ELLPACK, small | 2.456× → 2.658× | -7.6% | 3.069× → 3.068× | 0.0% |
| Backprop, stock | 2.087× → 2.083× | +0.2% | 2.027× → 2.038× | -0.6% |
| Backprop, large | 2.045× → 2.037× | +0.4% | 2.029× → 2.024× | +0.3% |
| SpMV CRS, small | 1.927× → 2.030× | -5.1% | 1.881× → 2.050× | -8.3% |
| Backprop, small | 2.025× → 2.025× | 0.0% | 2.059× → 2.046× | +0.7% |
| Stencil 2D, large | 1.985× → 1.985× | 0.0% | 2.399× → 2.397× | +0.1% |
| SpMV CRS, stock | 1.966× → 1.979× | -0.7% | 2.708× → 2.529× | +7.1% |
| Stencil 3D, large | 1.814× → 1.821× | -0.4% | 1.857× → 1.851× | +0.3% |
| SpMV CRS, large | 1.556× → 1.500× | +3.7% | 2.571× → 2.543× | +1.1% |
| Stencil 2D, small | 1.149× → 1.185× | -3.1% | 3.082× → 3.137× | -1.7% |
| Stencil 3D, small | 1.014× → 1.022× | -0.7% | 1.519× → 1.480× | +2.6% |
| Stencil 3D, stock | 0.981× → 0.976× | +0.5% | 0.959× → 0.952× ✓ | +0.7% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.300× → 9.311× | -0.1% | 9.112× → 9.137× | -0.3% |
| AES | 8.471× → 8.812× | -3.9% | 9.900× → 10.066× | -1.7% |
| Viterbi | 8.578× → 8.587× | -0.1% | 8.794× → 8.672× | +1.4% |
| FFT Transpose | 6.928× → 6.935× | -0.1% | 6.810× → 6.899× | -1.3% |
| BFS Queue | 4.945× → 4.792× | +3.2% | 5.175× → 5.123× | +1.0% |
| BFS Bulk | 4.186× → 4.292× | -2.5% | 3.952× → 3.961× | -0.2% |
| GEMM Blocked | 2.910× → 2.892× | +0.6% | 2.803× → 2.800× | +0.1% |
| KMP | 2.221× → 2.179× | +1.9% | 2.281× → 2.384× | -4.3% |
| GEMM Cubic | 0.267× → 0.266× ✓ | +0.5% | 0.270× → 0.271× ✓ | -0.3% |

## Needleman–Wunsch across both changes

The same run measured the compiler before the coordinate proof, `ce7d0405d5`. Needleman–Wunsch used the same linked entry addresses across all three Mech revisions. All six paired intervals versus that earlier revision are above zero gain.

| Size | Before both changes / C → new complete call / C | Speedup | Before both changes / C → new entry / C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Small | 6.347× → 6.132× | +3.5% | 8.486× → 7.638× | +11.1% |
| Stock | 5.996× → 5.376× | +11.5% | 6.967× → 6.003× | +16.1% |
| Large | 6.617× → 5.858× | +12.9% | 6.773× → 6.277× | +7.9% |

The select pass affects only the three Needleman–Wunsch optimization cases. The other 27 linked workers are byte-identical in both encodings and both timing boundaries. The complete-call mean of the three changed cases improves 3.5%. The mean of the unchanged 27 falls 0.8% in the same observations.

Stock Stencil 3D remains at identical machine code. Its new complete-call ratio is 0.976× and its upper 95% bound is exactly 1.000×. Its compiled-entry ratio is 0.952× with an upper bound of 0.968×.

[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
