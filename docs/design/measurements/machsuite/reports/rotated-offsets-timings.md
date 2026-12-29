# MachSuite timings for Mech `24f58af79b`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `54ac4bcea9` and `24f58af79b` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.242× → 1.234× | +0.6% | 7/30 | 1.326× → 1.313× | +1.0% | 6/30 |
| Frozen holdout | 3.578× → 3.571× | +0.2% | 1/9 | 3.510× → 3.502× | +0.2% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 1.844× → 1.883× | -2.1% | 1.854× → 1.808× | +2.6% |
| Stencil 2D, stock | 1.893× → 1.881× | +0.6% | 2.347× → 2.430× | -3.4% |
| SpMV CRS, stock | 1.992× → 1.787× | +11.5% | 1.757× → 1.728× | +1.7% |
| MD KNN, small | 1.578× → 1.621× | -2.6% | 1.318× → 1.326× | -0.6% |
| MD Grid, stock | 1.501× → 1.590× | -5.6% | 1.497× → 1.457× | +2.8% |
| Needleman–Wunsch, small | 1.573× → 1.571× | +0.1% | 1.699× → 1.712× | -0.7% |
| SpMV CRS, small | 1.575× → 1.560× | +1.0% | 1.556× → 1.518× | +2.5% |
| SpMV ELLPACK, small | 1.527× → 1.555× | -1.8% | 1.578× → 1.473× | +7.1% |
| MD Grid, large | 1.513× → 1.515× | -0.2% | 1.503× → 1.485× | +1.2% |
| Radix Sort, small | 1.579× → 1.507× | +4.8% | 1.558× → 1.439× | +8.2% |
| Backprop, small | 1.444× → 1.440× | +0.2% | 1.434× → 1.432× | +0.2% |
| Backprop, stock | 1.417× → 1.417× | 0.0% | 1.417× → 1.415× | +0.2% |
| Backprop, large | 1.410× → 1.408× | +0.1% | 1.407× → 1.406× | 0.0% |
| SpMV ELLPACK, stock | 1.472× → 1.352× | +8.9% | 1.808× → 1.846× | -2.1% |
| SpMV ELLPACK, large | 1.300× → 1.316× | -1.2% | 1.463× → 1.494× | -2.0% |
| Stencil 3D, large | 1.310× → 1.314× | -0.3% | 1.304× → 1.304× | 0.0% |
| Radix Sort, large | 1.371× → 1.307× | +4.8% | 1.377× → 1.325× | +3.9% |
| Stencil 2D, large | 1.272× → 1.296× | -1.9% | 1.525× → 1.510× | +1.0% |
| Merge Sort, small | 1.127× → 1.186× | -5.0% | 1.077× → 1.065× | +1.1% |
| Radix Sort, stock | 1.239× → 1.185× | +4.6% | 1.300× → 1.222× | +6.4% |
| SpMV CRS, large | 1.169× → 1.125× | +4.0% | 1.493× → 1.557× | -4.1% |
| Stencil 2D, small | 1.038× → 1.029× | +0.9% | 2.305× → 2.278× | +1.2% |
| MD KNN, stock | 1.036× → 1.021× | +1.4% | 1.060× → 1.040× | +1.9% |
| MD KNN, large | 0.922× → 0.917× ✓ | +0.5% | 0.896× → 0.891× ✓ | +0.6% |
| Stencil 3D, small | 0.879× → 0.886× ✓ | -0.9% | 1.142× → 1.142× | 0.0% |
| Merge Sort, stock | 0.817× → 0.822× ✓ | -0.7% | 0.809× → 0.801× ✓ | +1.0% |
| Needleman–Wunsch, stock | 0.780× → 0.782× ✓ | -0.3% | 0.878× → 0.875× ✓ | +0.2% |
| Merge Sort, large | 0.777× → 0.776× ✓ | +0.1% | 0.771× → 0.772× ✓ | -0.2% |
| Stencil 3D, stock | 0.726× → 0.732× ✓ | -0.9% | 0.688× → 0.688× ✓ | 0.0% |
| Needleman–Wunsch, large | 0.695× → 0.696× ✓ | -0.2% | 0.793× → 0.796× ✓ | -0.3% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.386× → 9.278× | +1.2% | 9.277× → 9.238× | +0.4% |
| AES | 8.946× → 9.004× | -0.6% | 9.970× → 9.756× | +2.2% |
| Viterbi | 8.427× → 8.429× | 0.0% | 8.495× → 8.540× | -0.5% |
| FFT Transpose | 6.770× → 6.695× | +1.1% | 6.558× → 6.682× | -1.9% |
| BFS Queue | 3.670× → 3.707× | -1.0% | 3.472× → 3.467× | +0.1% |
| BFS Bulk | 3.048× → 3.026× | +0.7% | 2.641× → 2.623× | +0.7% |
| GEMM Blocked | 2.950× → 2.939× | +0.4% | 2.777× → 2.762× | +0.5% |
| KMP | 2.266× → 2.264× | +0.1% | 2.327× → 2.322× | +0.3% |
| GEMM Cubic | 0.268× → 0.268× ✓ | +0.2% | 0.265× → 0.264× ✓ | +0.3% |

## Compiler evidence

The compiler uses a checked runtime shift and a power-of-two stride to rotate selected bits directly into a counter byte offset on AArch64. This applies only when the source field and scaled mask fit within a word. Negative inputs still pass the original conversion check. Fixed shifts, unsupported strides, high shifts and mismatched updates keep their prior paths.

The generated histogram loop goes from 60 to 52 instructions per four items, with six stack accesses reduced to two. Scatter goes from 65 to 60 instructions and from five stack accesses to four. Both loops still perform the same checked data loads, stores and counter updates in order. Loop counts exclude setup, exits and failure paths.

The selected compiler tests passed 550 checks. The direct comparisons verified 100,800 outcomes on original and decoded programs, including negative inputs, wrapped and fixed shifts, collisions, overflowing counters and incompatible bucket updates. All 444 linked failure and retry checks matched. Only the three Radix Sort optimization executables changed.

Radix Sort complete calls improved on small from 1.579× to 1.507× (+4.8%), on stock from 1.239× to 1.185× (+4.6%) and on large from 1.371× to 1.307× (+4.8%). The corresponding entries improved from 1.558× to 1.439× (+8.2%), 1.300× to 1.222× (+6.4%) and 1.377× to 1.325× (+3.9%). All six paired speedup intervals excluded zero. All three sizes still trail strict Clang at both boundaries.

The measured loop instructions matched the sampled code at both boundaries. The two loops accounted for 62.0% to 68.5% of the original entry samples and 59.8% to 66.6% after the change. Selection preceded holdout qualification. All remaining 27 optimization cases and all nine holdout cases used unchanged binaries. The audit verified 3,744 matched timing triplets.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
