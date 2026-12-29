# MachSuite timings for Mech `732d85e000`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `979026382d` and `732d85e000` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 2.732× → 2.500× | +9.3% | 0/30 | 3.033× → 2.779× | +9.1% | 1/30 |
| Frozen holdout | 3.688× → 3.685× | +0.1% | 1/9 | 3.705× → 3.720× | -0.4% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Merge Sort, small | 5.090× → 5.105× | -0.3% | 5.105× → 5.028× | +1.5% |
| MD Grid, small | 4.739× → 4.685× | +1.2% | 4.388× → 4.323× | +1.5% |
| Merge Sort, stock | 4.525× → 4.490× | +0.8% | 4.505× → 4.478× | +0.6% |
| Merge Sort, large | 4.273× → 4.255× | +0.4% | 4.306× → 4.315× | -0.2% |
| Radix Sort, small | 4.224× → 4.206× | +0.4% | 4.288× → 4.261× | +0.6% |
| Radix Sort, large | 4.017× → 4.031× | -0.3% | 4.105× → 4.082× | +0.6% |
| Radix Sort, stock | 3.849× → 3.883× | -0.9% | 3.976× → 3.995× | -0.5% |
| MD Grid, stock | 3.726× → 3.709× | +0.5% | 3.707× → 3.693× | +0.4% |
| SpMV ELLPACK, large | 3.163× → 3.332× | -5.1% | 4.109× → 4.103× | +0.1% |
| MD Grid, large | 3.330× → 3.321× | +0.3% | 3.286× → 3.296× | -0.3% |
| SpMV ELLPACK, stock | 3.266× → 3.292× | -0.8% | 3.406× → 3.248× | +4.9% |
| MD KNN, small | 2.984× → 2.949× | +1.2% | 2.899× → 2.853× | +1.6% |
| MD KNN, large | 2.680× → 2.727× | -1.7% | 2.707× → 2.710× | -0.1% |
| Stencil 2D, stock | 2.773× → 2.688× | +3.2% | 3.508× → 3.586× | -2.2% |
| SpMV ELLPACK, small | 2.749× → 2.661× | +3.3% | 2.932× → 2.949× | -0.6% |
| Needleman–Wunsch, small | 5.363× → 2.495× | +114.9% | 6.867× → 3.429× | +100.3% |
| SpMV CRS, stock | 2.350× → 2.416× | -2.7% | 2.705× → 2.950× | -8.3% |
| MD KNN, stock | 2.361× → 2.399× | -1.6% | 2.692× → 2.686× | +0.2% |
| Stencil 2D, large | 2.077× → 2.056× | +1.1% | 2.509× → 2.518× | -0.4% |
| Needleman–Wunsch, large | 5.256× → 1.930× | +172.4% | 5.493× → 2.006× | +173.9% |
| Needleman–Wunsch, stock | 4.760× → 1.881× | +153.1% | 5.430× → 2.111× | +157.2% |
| Stencil 3D, large | 1.875× → 1.876× | -0.1% | 1.884× → 1.885× | -0.1% |
| SpMV CRS, small | 1.891× → 1.875× | +0.8% | 1.964× → 1.964× | 0.0% |
| Backprop, small | 1.688× → 1.707× | -1.1% | 1.653× → 1.662× | -0.5% |
| Backprop, stock | 1.659× → 1.655× | +0.3% | 1.663× → 1.661× | +0.1% |
| Backprop, large | 1.641× → 1.644× | -0.2% | 1.648× → 1.650× | -0.1% |
| SpMV CRS, large | 1.611× → 1.551× | +3.8% | 2.551× → 2.486× | +2.6% |
| Stencil 2D, small | 1.206× → 1.245× | -3.1% | 3.028× → 3.139× | -3.5% |
| Stencil 3D, small | 1.078× → 1.094× | -1.5% | 1.493× → 1.493× | 0.0% |
| Stencil 3D, stock | 0.985× → 0.995× | -1.0% | 0.945× → 0.945× ✓ | 0.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.554× → 11.283× | +2.4% | 14.889× → 14.833× | +0.4% |
| FFT | 9.249× → 9.242× | +0.1% | 9.238× → 9.119× | +1.3% |
| Viterbi | 8.490× → 8.482× | +0.1% | 8.480× → 8.535× | -0.6% |
| FFT Transpose | 6.808× → 6.784× | +0.4% | 6.708× → 6.670× | +0.6% |
| BFS Queue | 3.687× → 3.673× | +0.4% | 3.598× → 3.699× | -2.7% |
| BFS Bulk | 2.996× → 3.040× | -1.5% | 2.740× → 2.735× | +0.2% |
| GEMM Blocked | 2.982× → 3.025× | -1.4% | 2.841× → 2.839× | 0.0% |
| KMP | 2.235× → 2.234× | 0.0% | 2.232× → 2.304× | -3.1% |
| GEMM Cubic | 0.277× → 0.277× ✓ | +0.2% | 0.269× → 0.267× ✓ | +0.6% |

## Compiler evidence

Needleman–Wunsch uses sequences of 65, 128, and 257 elements. The emitted checked score-row loop carries the prior score and diagonal between columns. It loads the row sequence byte once per admitted row. The other 27 optimization cases and all nine frozen holdout cases used byte-identical linked workers. The revision was selected on exact recovery tests and six supported optimization-set speedups before holdout timing.

All 39 cases produced the audited results in original and decoded form. The 358 focused tests, 5,040 direct score-row comparisons, and 102 linked Needleman–Wunsch output and recovery comparisons passed. Direct comparisons cover padded row strides, alternate rewards and ties, backing aliases, short spans, exact overflow origins, and allocation denial.

Stock Stencil 3D measures 0.995× on complete calls with a 95% upper bound of 1.010×. Its compiled entry is 0.945× with an upper bound of 0.970×. Neither linked worker changed.

The checked Needleman–Wunsch row body uses 36 AArch64 instructions and two stack reloads per cell. The stock entry is 7,376 code bytes versus 6,284, and its frame is 512 bytes versus 384. Exact-object sampling puts 49.9–51.7% of execution samples in score table initialization. The largest remaining optimization gap is small Merge Sort at 5.105× on complete calls. Its two-cursor merge body receives 73.1–79.5% of execution samples across all three sizes and two sample periods.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
