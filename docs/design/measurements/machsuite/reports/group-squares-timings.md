# MachSuite timings for Mech `0bf4cc36bf`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `f0f31cff3e` and `0bf4cc36bf` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.207× → 1.203× | +0.4% | 7/30 | 1.258× → 1.242× | +1.3% | 6/30 |
| Frozen holdout | 3.304× → 3.298× | +0.2% | 1/9 | 3.330× → 3.327× | +0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.675× → 2.650× | +0.9% | 2.440× → 1.860× | +31.2% |
| Stencil 2D, stock | 1.988× → 1.963× | +1.3% | 2.360× → 2.401× | -1.7% |
| SpMV CRS, stock | 1.935× → 1.631× | +18.6% | 1.294× → 1.255× | +3.1% |
| MD Grid, small | 1.649× → 1.616× | +2.0% | 1.672× → 1.697× | -1.5% |
| SpMV ELLPACK, small | 1.600× → 1.615× | -0.9% | 1.542× → 1.525× | +1.1% |
| SpMV CRS, small | 1.630× → 1.569× | +3.9% | 1.501× → 1.429× | +5.0% |
| MD KNN, small | 1.503× → 1.561× | -3.7% | 1.300× → 1.308× | -0.6% |
| Radix Sort, small | 1.479× → 1.487× | -0.6% | 1.429× → 1.418× | +0.8% |
| Needleman–Wunsch, small | 1.481× → 1.462× | +1.3% | 1.695× → 1.695× | 0.0% |
| MD Grid, large | 1.374× → 1.414× | -2.8% | 1.228× → 1.318× | -6.8% |
| Stencil 3D, large | 1.323× → 1.321× | +0.1% | 1.294× → 1.285× | +0.7% |
| MD Grid, stock | 1.294× → 1.315× | -1.6% | 1.251× → 1.251× | 0.0% |
| Radix Sort, large | 1.301× → 1.313× | -0.9% | 1.329× → 1.321× | +0.6% |
| Stencil 2D, large | 1.305× → 1.298× | +0.5% | 1.508× → 1.517× | -0.6% |
| SpMV ELLPACK, large | 1.286× → 1.297× | -0.8% | 1.476× → 1.440× | +2.5% |
| Radix Sort, stock | 1.183× → 1.188× | -0.5% | 1.217× → 1.215× | +0.2% |
| Merge Sort, small | 1.143× → 1.155× | -1.0% | 1.065× → 1.063× | +0.3% |
| Backprop, small | 1.102× → 1.109× | -0.6% | 1.115× → 1.089× | +2.4% |
| SpMV CRS, large | 1.091× → 1.086× | +0.4% | 1.504× → 1.427× | +5.4% |
| Backprop, stock | 1.069× → 1.070× | -0.1% | 1.068× → 1.063× | +0.4% |
| Backprop, large | 1.066× → 1.056× | +0.9% | 1.064× → 1.061× | +0.2% |
| Stencil 2D, small | 1.053× → 1.054× | 0.0% | 2.389× → 2.333× | +2.4% |
| MD KNN, stock | 1.010× → 1.005× | +0.5% | 1.037× → 1.045× | -0.8% |
| MD KNN, large | 0.906× → 0.913× ✓ | -0.7% | 0.887× → 0.891× ✓ | -0.4% |
| Stencil 3D, small | 0.812× → 0.848× ✓ | -4.3% | 1.130× → 1.169× | -3.3% |
| Merge Sort, stock | 0.823× → 0.833× ✓ | -1.2% | 0.811× → 0.806× ✓ | +0.7% |
| Needleman–Wunsch, stock | 0.795× → 0.790× ✓ | +0.7% | 0.875× → 0.880× ✓ | -0.6% |
| Merge Sort, large | 0.777× → 0.775× ✓ | +0.3% | 0.770× → 0.769× ✓ | +0.1% |
| Stencil 3D, stock | 0.747× → 0.736× ✓ | +1.5% | 0.685× → 0.675× ✓ | +1.5% |
| Needleman–Wunsch, large | 0.691× → 0.694× ✓ | -0.4% | 0.793× → 0.794× ✓ | -0.1% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.800× → 11.839× | -0.3% | 15.833× → 15.945× | -0.7% |
| FFT | 9.405× → 9.419× | -0.1% | 9.263× → 9.304× | -0.4% |
| Viterbi | 8.365× → 8.342× | +0.3% | 8.378× → 8.384× | -0.1% |
| FFT Transpose | 6.449× → 6.401× | +0.7% | 6.378× → 6.327× | +0.8% |
| BFS Queue | 2.860× → 2.851× | +0.3% | 2.674× → 2.756× | -3.0% |
| GEMM Blocked | 2.409× → 2.432× | -1.0% | 2.310× → 2.286× | +1.1% |
| BFS Bulk | 2.390× → 2.363× | +1.1% | 2.241× → 2.164× | +3.6% |
| KMP | 1.756× → 1.747× | +0.5% | 1.763× → 1.757× | +0.4% |
| GEMM Cubic | 0.271× → 0.271× ✓ | +0.1% | 0.263× → 0.265× ✓ | -0.8% |

## Compiler evidence

The compiler now recognizes full rectangular updates whose two vector indices are the quotient and remainder of the same row-major position. It proves that the input width matches and the count is divisible by the new group width. The checked runtime guards still verify the current source geometry and operand spans. An odd tail is added before the next group. Partial reductions and invalid inputs keep their checked behavior.

A direct call trace on a separate untimed link confirmed that 832-cell and 192-cell reduction passes disappeared. The previous change removed the 4,096-cell pass. This change saves an additional 41,984, 166,912 and 333,824 F64 rereads on small, stock and large. Three bias scans totaling 131 cells per example remain. The new root shrank from 71,872 to 71,688 bytes and the frame increased from 5,344 to 5,360 bytes.

Large Backprop complete calls gained 0.9% (+0.6% to +1.2%). Small entry gained 2.4% (+1.0% to +3.6%). Stock entry gained 0.4% with a lower bound of +0.045% before rounding. Small and stock complete calls moved −0.6% and −0.1% with both intervals spanning zero. Large entry was inconclusive. All of these comparisons used fresh parent results. No new case crossed parity.

Selection was frozen on optimization data before measuring the nine holdouts. All other 27 optimization cases and all nine holdouts kept identical executables. No performance change in them is attributed to the compiler. The timings use strict Clang C, the same thin host, all 48 scheduled blocks and matched addresses for changed Mech entries. The 95% intervals are per comparison.

All 628 focused release tests passed, including the direct regrouped row test. The original and decoded probes matched all 8,460 parent outcomes over eight fully covered layouts and two prefix controls. Each size and form matched all weight and bias words, allocation behavior, failure origins, retries and release under both storage policies.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
