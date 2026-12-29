# MachSuite timings for Mech `65b59988d4`

The optimization set has 30 cases across ten kernels and three input sizes. The holdout has nine stock cases. Each timing boundary uses strict Clang 23.1.4 C and 48 matched blocks on Apple M3.

The ratios compare the preceding pushed compiler `e53dacfbec` with `65b59988d4` in one fresh measurement per partition. Speedup is the paired previous-to-new Mech runtime ratio minus one. A check means the upper 95% confidence bound for Mech/C is below 1×.

| Set | Complete call Mech/C | Speedup | Complete call parity | Compiled entry Mech/C | Speedup | Compiled entry parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 3.716× → 3.480× | +6.8% | 0/30 | 4.162× → 3.868× | +7.6% | 1/30 |
| Frozen holdout | 4.354× → 4.386× | -0.7% | 1/9 | 4.388× → 4.472× | -1.9% | 1/9 |

Stock Stencil 3D has a complete-call ratio of 0.974× with a 95% upper bound of 1.002×. Its entry ratio is 0.953× with a 0.972× upper bound. GEMM Cubic meets both boundaries on the holdout.

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Radix Sort, large | 12.968× → 12.740× | +1.8% | 13.116× → 12.944× | +1.3% |
| Radix Sort, small | 12.443× → 12.359× | +0.7% | 12.694× → 12.482× | +1.7% |
| Radix Sort, stock | 11.956× → 12.009× | -0.4% | 12.424× → 12.343× | +0.6% |
| Merge Sort, small | 7.683× → 7.656× | +0.4% | 7.675× → 7.764× | -1.1% |
| Merge Sort, stock | 6.767× → 6.791× | -0.3% | 6.790× → 6.904× | -1.7% |
| Merge Sort, large | 6.557× → 6.568× | -0.2% | 6.505× → 6.520× | -0.2% |
| Needleman–Wunsch, large | 6.157× → 6.528× | -5.7% | 6.459× → 6.856× | -5.8% |
| Needleman–Wunsch, small | 6.066× → 6.254× | -3.0% | 8.288× → 8.364× | -0.9% |
| Needleman–Wunsch, stock | 5.676× → 5.800× | -2.1% | 6.493× → 6.884× | -5.7% |
| MD Grid, small | 4.876× → 4.848× | +0.6% | 4.780× → 4.543× | +5.2% |
| MD Grid, stock | 3.828× → 3.900× | -1.8% | 3.756× → 3.826× | -1.8% |
| SpMV ELLPACK, large | 5.067× → 3.789× | +33.7% | 5.976× → 4.381× | +36.4% |
| MD KNN, small | 4.180× → 3.712× | +12.6% | 4.093× → 3.685× | +11.1% |
| SpMV ELLPACK, stock | 4.497× → 3.710× | +21.2% | 4.749× → 4.038× | +17.6% |
| MD KNN, large | 3.491× → 3.394× | +2.8% | 3.489× → 3.441× | +1.4% |
| MD Grid, large | 3.463× → 3.392× | +2.1% | 3.479× → 3.410× | +2.0% |
| SpMV ELLPACK, small | 3.689× → 3.072× | +20.1% | 3.900× → 3.300× | +18.2% |
| MD KNN, stock | 3.071× → 3.000× | +2.4% | 3.519× → 3.449× | +2.0% |
| Stencil 2D, stock | 2.896× → 2.824× | +2.5% | 3.501× → 3.518× | -0.5% |
| SpMV CRS, stock | 2.016× → 2.657× | -24.1% | 2.630× → 2.640× | -0.4% |
| Backprop, small | 3.481× → 2.117× | +64.4% | 3.469× → 2.115× | +64.0% |
| Backprop, stock | 3.524× → 2.113× | +66.8% | 3.521× → 2.109× | +66.9% |
| Backprop, large | 3.457× → 2.101× | +64.6% | 3.468× → 2.079× | +66.8% |
| Stencil 2D, large | 2.055× → 2.044× | +0.5% | 2.549× → 2.544× | +0.2% |
| SpMV CRS, large | 1.812× → 1.891× | -4.2% | 2.558× → 2.587× | -1.1% |
| SpMV CRS, small | 1.800× → 1.828× | -1.5% | 2.199× → 2.159× | +1.8% |
| Stencil 3D, large | 1.837× → 1.828× | +0.5% | 1.892× → 1.882× | +0.6% |
| Stencil 2D, small | 1.247× → 1.178× | +5.9% | 2.918× → 3.053× | -4.4% |
| Stencil 3D, small | 1.008× → 1.061× | -5.0% | 1.513× → 1.513× | +0.0% |
| Stencil 3D, stock | 0.977× → 0.974× | +0.3% | 0.962× → 0.953× ✓ | +0.9% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 12.415× → 12.493× | -0.6% | 16.221× → 16.557× | -2.0% |
| FFT | 9.521× → 9.326× | +2.1% | 9.335× → 9.268× | +0.7% |
| Viterbi | 8.575× → 9.046× | -5.2% | 8.396× → 8.859× | -5.2% |
| FFT Transpose | 7.395× → 7.160× | +3.3% | 7.288× → 7.295× | -0.1% |
| BFS Queue | 6.374× → 6.223× | +2.4% | 6.237× → 6.168× | +1.1% |
| BFS Bulk | 5.233× → 6.026× | -13.2% | 5.260× → 6.070× | -13.3% |
| GEMM Blocked | 3.019× → 3.045× | -0.9% | 2.817× → 2.795× | +0.8% |
| KMP | 2.704× → 2.497× | +8.3% | 2.573× → 2.538× | +1.4% |
| GEMM Cubic | 0.276× → 0.279× ✓ | -1.4% | 0.274× → 0.272× ✓ | +0.7% |

All 39 cases passed the reference output checks at both boundaries from source and decoded bytecode. The holdout ran after the optimization selection was frozen. The selection retains Backprop and ELLPACK's gains and records the stock SpMV CRS and Needleman–Wunsch regressions.

[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
