# MachSuite timings for Mech `a0fc1a7245`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `7599f3b665` and `a0fc1a7245` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 2.125× → 2.099× | +1.2% | 0/30 | 2.388× → 2.339× | +2.1% | 1/30 |
| Frozen holdout | 3.707× → 3.711× | -0.1% | 1/9 | 3.723× → 3.695× | +0.8% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 4.212× → 4.277× | -1.5% | 4.132× → 4.050× | +2.0% |
| SpMV ELLPACK, stock | 3.585× → 3.784× | -5.2% | 3.083× → 3.370× | -8.5% |
| SpMV ELLPACK, large | 3.395× → 3.660× | -7.2% | 4.391× → 4.120× | +6.6% |
| MD Grid, stock | 3.240× → 3.098× | +4.6% | 3.150× → 3.134× | +0.5% |
| MD KNN, small | 2.973× → 2.932× | +1.4% | 2.939× → 2.962× | -0.8% |
| MD Grid, large | 2.780× → 2.806× | -0.9% | 2.800× → 2.807× | -0.3% |
| MD KNN, large | 2.739× → 2.717× | +0.8% | 2.712× → 2.711× | 0.0% |
| Needleman–Wunsch, small | 2.616× → 2.640× | -0.9% | 3.439× → 3.390× | +1.4% |
| SpMV ELLPACK, small | 2.459× → 2.551× | -3.6% | 3.338× → 3.101× | +7.7% |
| Stencil 2D, stock | 2.481× → 2.536× | -2.2% | 3.475× → 3.543× | -1.9% |
| Radix Sort, small | 2.926× → 2.352× | +24.4% | 2.993× → 2.406× | +24.4% |
| MD KNN, stock | 2.325× → 2.328× | -0.1% | 2.657× → 2.657× | 0.0% |
| SpMV CRS, stock | 2.289× → 2.320× | -1.3% | 2.777× → 2.651× | +4.8% |
| Radix Sort, large | 2.713× → 2.131× | +27.3% | 2.791× → 2.173× | +28.4% |
| SpMV CRS, small | 1.865× → 2.029× | -8.1% | 2.088× → 2.070× | +0.8% |
| Radix Sort, stock | 2.613× → 2.022× | +29.2% | 2.668× → 2.059× | +29.5% |
| Merge Sort, small | 2.000× → 2.012× | -0.6% | 1.922× → 1.943× | -1.1% |
| Stencil 2D, large | 1.981× → 1.993× | -0.6% | 2.419× → 2.410× | +0.4% |
| Needleman–Wunsch, large | 1.912× → 1.925× | -0.7% | 1.989× → 1.949× | +2.1% |
| Needleman–Wunsch, stock | 1.840× → 1.863× | -1.3% | 2.109× → 2.104× | +0.2% |
| Stencil 3D, large | 1.842× → 1.828× | +0.8% | 1.841× → 1.851× | -0.6% |
| SpMV CRS, large | 1.596× → 1.731× | -7.8% | 2.497× → 3.000× | -16.8% |
| Backprop, stock | 1.716× → 1.698× | +1.0% | 1.628× → 1.611× | +1.1% |
| Backprop, large | 1.639× → 1.642× | -0.2% | 1.628× → 1.641× | -0.8% |
| Backprop, small | 1.629× → 1.623× | +0.4% | 1.606× → 1.607× | -0.1% |
| Merge Sort, stock | 1.618× → 1.616× | +0.1% | 1.597× → 1.632× | -2.1% |
| Merge Sort, large | 1.506× → 1.499× | +0.4% | 1.506× → 1.502× | +0.3% |
| Stencil 2D, small | 1.138× → 1.156× | -1.6% | 3.076× → 3.052× | +0.8% |
| Stencil 3D, small | 1.044× → 1.037× | +0.7% | 1.487× → 1.564× | -4.9% |
| Stencil 3D, stock | 0.985× → 0.984× | +0.2% | 0.975× → 0.958× ✓ | +1.7% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 12.686× → 13.114× | -3.3% | 15.237× → 14.888× | +2.3% |
| FFT | 9.191× → 9.184× | +0.1% | 8.983× → 8.973× | +0.1% |
| Viterbi | 8.593× → 8.579× | +0.2% | 8.568× → 8.562× | +0.1% |
| FFT Transpose | 6.418× → 6.249× | +2.7% | 6.115× → 6.171× | -0.9% |
| BFS Queue | 3.746× → 3.790× | -1.2% | 3.768× → 3.736× | +0.9% |
| BFS Bulk | 3.043× → 3.026× | +0.6% | 2.782× → 2.735× | +1.7% |
| GEMM Blocked | 2.954× → 2.949× | +0.2% | 2.848× → 2.831× | +0.6% |
| KMP | 2.208× → 2.213× | -0.2% | 2.334× → 2.323× | +0.5% |
| GEMM Cubic | 0.276× → 0.276× ✓ | 0.0% | 0.275× → 0.271× ✓ | +1.7% |

## Compiler evidence

The histogram uses the same key and address proof as stable scatter. The compiler validates the input and counter spans once. A failed key conversion or saturated counter resumes checked execution at the first unfinished item. For the frozen, nonnegative Radix inputs the admitted path drops from 57 to 24 instructions per item, with stack accesses falling from four to two.

All six Radix gains are supported by the matched intervals. The other 27 optimization cases and all nine frozen holdout cases use byte-identical workers. Stock Stencil 3D measures 0.984× on complete calls with a 1.003× upper 95% bound.

All 39 cases passed the audited output checks in original and decoded form. The 358 focused tests, 14,400 direct histogram and scatter comparisons and 444 Radix replay comparisons passed. The compiler was selected before holdout timing.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
