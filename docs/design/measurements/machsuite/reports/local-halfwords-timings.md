# MachSuite timings for Mech `36ea9d0303`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `0dbca77db3` and `36ea9d0303` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.251× → 1.254× | -0.3% | 6/30 | 1.353× → 1.346× | +0.5% | 5/30 |
| Frozen holdout | 3.488× → 3.501× | -0.4% | 1/9 | 3.490× → 3.518× | -0.8% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 1.900× → 2.100× | -9.5% | 2.036× → 1.933× | +5.3% |
| SpMV CRS, stock | 1.992× → 2.099× | -5.1% | 1.804× → 1.804× | 0.0% |
| Stencil 2D, stock | 1.963× → 1.963× | 0.0% | 2.423× → 2.407× | +0.7% |
| MD KNN, small | 1.602× → 1.623× | -1.3% | 1.385× → 1.408× | -1.6% |
| Radix Sort, small | 1.592× → 1.574× | +1.2% | 1.606× → 1.596× | +0.6% |
| SpMV CRS, small | 1.532× → 1.532× | 0.0% | 1.691× → 1.653× | +2.3% |
| SpMV ELLPACK, small | 1.467× → 1.507× | -2.7% | 1.569× → 1.570× | 0.0% |
| Backprop, large | 1.479× → 1.480× | -0.1% | 1.420× → 1.421× | -0.1% |
| SpMV ELLPACK, stock | 1.483× → 1.450× | +2.3% | 1.787× → 1.747× | +2.2% |
| MD Grid, stock | 1.549× → 1.449× | +6.9% | 1.390× → 1.485× | -6.4% |
| Backprop, small | 1.439× → 1.438× | +0.1% | 1.435× → 1.434× | +0.1% |
| Backprop, stock | 1.425× → 1.426× | 0.0% | 1.426× → 1.426× | 0.0% |
| MD Grid, large | 1.540× → 1.408× | +9.3% | 1.508× → 1.426× | +5.7% |
| Needleman–Wunsch, small | 1.374× → 1.406× | -2.3% | 1.742× → 1.758× | -0.9% |
| Radix Sort, large | 1.399× → 1.398× | +0.1% | 1.397× → 1.396× | +0.1% |
| Stencil 2D, large | 1.314× → 1.316× | -0.1% | 1.511× → 1.524× | -0.8% |
| Stencil 3D, large | 1.309× → 1.290× | +1.4% | 1.303× → 1.308× | -0.3% |
| SpMV ELLPACK, large | 1.223× → 1.277× | -4.2% | 1.383× → 1.463× | -5.5% |
| Radix Sort, stock | 1.252× → 1.246× | +0.5% | 1.294× → 1.316× | -1.7% |
| Merge Sort, small | 1.182× → 1.176× | +0.5% | 1.087× → 1.075× | +1.1% |
| Stencil 2D, small | 1.132× → 1.132× | 0.0% | 2.793× → 2.587× | +8.0% |
| SpMV CRS, large | 1.072× → 1.124× | -4.6% | 1.618× → 1.486× | +8.9% |
| MD KNN, stock | 1.070× → 1.043× | +2.5% | 1.134× → 1.120× | +1.3% |
| MD KNN, large | 1.021× → 1.024× | -0.3% | 1.025× → 1.026× | -0.1% |
| Stencil 3D, small | 0.866× → 0.873× ✓ | -0.8% | 1.184× → 1.184× | 0.0% |
| Merge Sort, stock | 0.836× → 0.831× ✓ | +0.6% | 0.801× → 0.802× ✓ | -0.2% |
| Needleman–Wunsch, stock | 0.785× → 0.792× ✓ | -0.9% | 0.880× → 0.881× ✓ | -0.2% |
| Merge Sort, large | 0.776× → 0.778× ✓ | -0.2% | 0.767× → 0.770× ✓ | -0.5% |
| Stencil 3D, stock | 0.734× → 0.732× ✓ | +0.2% | 0.664× → 0.674× ✓ | -1.5% |
| Needleman–Wunsch, large | 0.701× → 0.704× ✓ | -0.4% | 0.738× → 0.736× ✓ | +0.3% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.342× → 9.360× | -0.2% | 9.184× → 9.236× | -0.6% |
| Viterbi | 8.565× → 8.561× | +0.1% | 8.651× → 8.629× | +0.3% |
| AES | 7.869× → 7.949× | -1.0% | 9.612× → 9.863× | -2.5% |
| FFT Transpose | 6.445× → 6.494× | -0.8% | 6.414× → 6.385× | +0.5% |
| BFS Queue | 3.572× → 3.595× | -0.7% | 3.681× → 3.662× | +0.5% |
| BFS Bulk | 2.956× → 3.031× | -2.5% | 2.661× → 2.739× | -2.9% |
| GEMM Blocked | 2.903× → 2.878× | +0.9% | 2.743× → 2.787× | -1.6% |
| KMP | 2.251× → 2.234× | +0.7% | 2.222× → 2.223× | 0.0% |
| GEMM Cubic | 0.273× → 0.273× ✓ | +0.2% | 0.263× → 0.265× ✓ | -0.7% |

## Compiler evidence

Small, bounded packed inputs can use an independent, 16-byte aligned stack slot within the existing 8 KiB scratch budget. Larger inputs keep the packed output layout and the separate allocation option. Every i32 operation, the i64 result, the checked recovery path and both timing boundaries are unchanged.

The only executable to change was small Stencil 2D, at both measurement boundaries. Its 3,906-byte packed bank moved out of temporary output storage. The stack frame is 3,920 bytes. The main loop took 119 instructions per 24 results, down from 120. The 1,236 vector loads, 4,392 vector multiplies and 46 scan instructions per 32 inputs were unchanged. The leaf shrank from 1,900 to 1,896 bytes. Matched root and leaf addresses and sampled leaf bytes were verified.

Small Stencil 2D entry moved from 2.793× to 2.587× (+8.0% speedup, paired 95% interval +1.1% to +16.3%). Complete calls stayed at 1.132× (+0.0%, −4.9% to +7.2%). The earlier small complete-call regression remains unresolved. We kept the entry improvement before qualifying or measuring holdout programs. The 29 other optimization cases and nine holdouts ran byte-identical comparators.

All 385 focused tests passed. The 1,544 linked comparisons covered failure and recovery. The 128 synthetic forms completed 12,288 comparisons across 5,937,792 scalar results. Placement checks examined 25,244,058 layouts and 50,399,140 row groups, including 19,779 exact boundaries. Both source and decoded programs matched strict Clang for all timed cases. All 3,744 measurement triplets passed the audit.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
