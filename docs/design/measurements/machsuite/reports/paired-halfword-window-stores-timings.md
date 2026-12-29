# MachSuite timings for Mech `d9f0ce5388`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `6093e48721` and `d9f0ce5388` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.164× → 1.147× | +1.5% | 9/30 | 1.213× → 1.210× | +0.2% | 6/30 |
| Frozen holdout | 3.163× → 3.149× | +0.4% | 1/9 | 3.138× → 3.122× | +0.5% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.018× → 2.024× | -0.3% | 2.366× → 2.398× | -1.3% |
| SpMV ELLPACK, stock | 1.950× → 1.967× | -0.9% | 2.735× → 2.902× | -5.7% |
| SpMV CRS, stock | 2.007× → 1.899× | +5.7% | 1.254× → 1.349× | -7.0% |
| MD Grid, small | 1.882× → 1.852× | +1.6% | 1.609× → 1.598× | +0.7% |
| SpMV CRS, small | 1.618× → 1.619× | -0.1% | 1.611× → 1.629× | -1.1% |
| SpMV ELLPACK, small | 1.680× → 1.596× | +5.2% | 1.673× → 1.621× | +3.2% |
| MD KNN, small | 1.500× → 1.528× | -1.8% | 1.321× → 1.313× | +0.6% |
| Radix Sort, small | 1.499× → 1.494× | +0.3% | 1.455× → 1.459× | -0.2% |
| MD Grid, stock | 1.367× → 1.387× | -1.5% | 1.338× → 1.163× | +15.1% |
| Stencil 2D, large | 1.325× → 1.315× | +0.8% | 1.565× → 1.553× | +0.8% |
| Radix Sort, large | 1.282× → 1.289× | -0.6% | 1.320× → 1.324× | -0.3% |
| Needleman–Wunsch, small | 1.360× → 1.285× | +5.8% | 1.372× → 1.412× | -2.8% |
| Stencil 3D, large | 1.335× → 1.283× | +4.0% | 1.315× → 1.327× | -0.9% |
| SpMV ELLPACK, large | 1.294× → 1.273× | +1.6% | 1.485× → 1.480× | +0.4% |
| MD Grid, large | 1.235× → 1.242× | -0.6% | 1.234× → 1.234× | 0.0% |
| SpMV CRS, large | 1.330× → 1.203× | +10.6% | 1.507× → 1.445× | +4.3% |
| Radix Sort, stock | 1.177× → 1.172× | +0.4% | 1.216× → 1.218× | -0.2% |
| Merge Sort, small | 1.183× → 1.166× | +1.5% | 1.089× → 1.080× | +0.8% |
| Backprop, small | 1.071× → 1.068× | +0.2% | 1.071× → 1.067× | +0.4% |
| Backprop, stock | 1.035× → 1.033× | +0.1% | 1.032× → 1.033× | -0.1% |
| Backprop, large | 1.028× → 1.027× | 0.0% | 1.026× → 1.025× | +0.1% |
| Stencil 2D, small | 1.017× → 0.931× ✓ | +9.3% | 2.525× → 2.314× | +9.1% |
| MD KNN, stock | 0.914× → 0.909× ✓ | +0.5% | 0.955× → 0.975× | -2.0% |
| MD KNN, large | 0.838× → 0.838× ✓ | 0.0% | 0.748× → 0.742× ✓ | +0.8% |
| Stencil 3D, small | 0.856× → 0.835× ✓ | +2.6% | 1.116× → 1.195× | -6.6% |
| Merge Sort, stock | 0.829× → 0.828× ✓ | +0.2% | 0.817× → 0.808× ✓ | +1.1% |
| Merge Sort, large | 0.776× → 0.779× ✓ | -0.3% | 0.775× → 0.775× ✓ | +0.1% |
| Stencil 3D, stock | 0.725× → 0.720× ✓ | +0.7% | 0.677× → 0.693× ✓ | -2.4% |
| Needleman–Wunsch, stock | 0.536× → 0.539× ✓ | -0.6% | 0.591× → 0.585× ✓ | +1.1% |
| Needleman–Wunsch, large | 0.443× → 0.439× ✓ | +0.9% | 0.455× → 0.454× ✓ | +0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.262× → 9.089× | +1.9% | 9.169× → 9.073× | +1.1% |
| Viterbi | 8.486× → 8.538× | -0.6% | 8.495× → 8.492× | 0.0% |
| AES | 7.703× → 7.578× | +1.6% | 9.467× → 9.333× | +1.4% |
| FFT Transpose | 6.559× → 6.533× | +0.4% | 6.406× → 6.413× | -0.1% |
| BFS Queue | 3.018× → 2.926× | +3.1% | 2.664× → 2.608× | +2.1% |
| GEMM Blocked | 2.410× → 2.396× | +0.6% | 2.322× → 2.302× | +0.9% |
| BFS Bulk | 2.368× → 2.368× | 0.0% | 2.237× → 2.263× | -1.2% |
| KMP | 1.707× → 1.766× | -3.3% | 1.727× → 1.710× | +1.0% |
| GEMM Cubic | 0.271× → 0.271× ✓ | +0.2% | 0.261× → 0.263× ✓ | -0.4% |

## Compiler evidence

The two-pack path uses six adjacent paired stores per 24 main-loop results and removes eighteen continuing instructions. Arithmetic, loads, and the output extent stay exact. The earlier code is byte-identical in all 27 other cases, including the three Stencil 3D objects.

Small Stencil 2D complete call has a primary 95% upper bound of 0.990×. Its alternate complete-call gain was 16.1% at 0x2e80. Small compiled entry improved 14.3% at 0x2e00 and lost 10.9% at 0x2e80. Exact linked entry and helper addresses were matched. The cause of the entry placement sensitivity remains open.

All 628 focused tests and 1,544 exact linked calls passed. All 30 original and decoded programs matched C. The holdout was opened after freezing selection. Stock MD's unchanged entry binary has a fresh upper confidence bound of exactly 1×.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Native instructions

| Case | Previous → new instructions | Previous vector stores | New paired vector stores |
| --- | ---: | ---: | ---: |
| stencil2d/large | 127 → 109 | 12 | 6 |
| stencil2d/small | 119 → 101 | 12 | 6 |
| stencil2d/stock | 123 → 105 | 12 | 6 |

## Separate fixed-address diagnostics

| Size | Boundary | Primary speedup | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| stencil2d/small | Complete call | +9.3% (+1.7% to +16.5%) | +0.8% (-5.9% to +3.7%) | +16.1% (+6.1% to +23.6%) |
| stencil2d/small | Compiled entry | +9.1% (0.0% to +21.0%) | +14.3% (+5.8% to +22.5%) | -10.9% (-15.8% to -3.4%) |
| stencil2d/stock | Complete call | -0.3% (-3.0% to +3.3%) | +0.3% (-3.2% to +4.2%) | +0.6% (-2.9% to +4.9%) |
| stencil2d/stock | Compiled entry | -1.3% (-3.4% to +2.1%) | +2.0% (-1.0% to +5.5%) | -0.6% (-4.1% to +3.4%) |
| stencil2d/large | Complete call | +0.8% (-1.9% to +2.9%) | +1.8% (-0.9% to +3.6%) | +0.5% (-0.9% to +1.9%) |
| stencil2d/large | Compiled entry | +0.8% (-1.6% to +3.2%) | +0.1% (-1.4% to +2.1%) | +0.1% (-1.5% to +2.5%) |
