# MachSuite timings for Mech `fb38ba76d9`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `d3a38ad9eb` and `fb38ba76d9` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 2.267× → 2.244× | +1.0% | 1/30 | 2.515× → 2.490× | +1.0% | 1/30 |
| Frozen holdout | 3.566× → 3.558× | +0.2% | 1/9 | 3.527× → 3.527× | 0.0% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 4.562× → 4.717× | -3.3% | 4.515× → 4.433× | +1.9% |
| Radix Sort, small | 4.171× → 4.146× | +0.6% | 4.289× → 4.266× | +0.5% |
| Radix Sort, large | 4.030× → 4.129× | -2.4% | 4.233× → 4.135× | +2.4% |
| Radix Sort, stock | 3.851× → 3.885× | -0.9% | 3.960× → 3.967× | -0.2% |
| MD Grid, stock | 3.759× → 3.435× | +9.4% | 3.799× → 3.290× | +15.5% |
| SpMV ELLPACK, stock | 3.399× → 3.314× | +2.6% | 3.324× → 3.275× | +1.5% |
| SpMV ELLPACK, large | 3.335× → 3.313× | +0.7% | 3.970× → 4.170× | -4.8% |
| MD KNN, small | 2.979× → 3.000× | -0.7% | 2.992× → 3.000× | -0.3% |
| Stencil 2D, stock | 2.954× → 2.967× | -0.4% | 3.487× → 3.471× | +0.5% |
| MD Grid, large | 3.338× → 2.924× | +14.2% | 3.179× → 2.833× | +12.2% |
| MD KNN, large | 2.728× → 2.712× | +0.6% | 2.692× → 2.660× | +1.2% |
| Needleman–Wunsch, small | 2.585× → 2.671× | -3.2% | 3.471× → 3.465× | +0.2% |
| SpMV ELLPACK, small | 2.647× → 2.590× | +2.2% | 3.163× → 3.270× | -3.3% |
| MD KNN, stock | 2.376× → 2.384× | -0.3% | 2.618× → 2.601× | +0.7% |
| SpMV CRS, stock | 2.293× → 2.260× | +1.4% | 2.959× → 2.632× | +12.4% |
| Stencil 2D, large | 2.057× → 2.064× | -0.3% | 2.479× → 2.483× | -0.2% |
| Merge Sort, small | 2.037× → 2.019× | +0.9% | 1.966× → 1.939× | +1.4% |
| SpMV CRS, small | 2.079× → 1.969× | +5.6% | 2.037× → 2.111× | -3.5% |
| Needleman–Wunsch, large | 1.869× → 1.882× | -0.7% | 2.003× → 1.999× | +0.2% |
| Stencil 3D, large | 1.858× → 1.849× | +0.5% | 1.872× → 1.876× | -0.2% |
| Needleman–Wunsch, stock | 1.848× → 1.841× | +0.4% | 2.126× → 2.129× | -0.2% |
| Backprop, small | 1.656× → 1.641× | +0.9% | 1.656× → 1.653× | +0.2% |
| SpMV CRS, large | 1.624× → 1.620× | +0.3% | 2.532× → 2.581× | -1.9% |
| Backprop, large | 1.634× → 1.616× | +1.1% | 1.637× → 1.618× | +1.2% |
| Backprop, stock | 1.628× → 1.615× | +0.8% | 1.639× → 1.622× | +1.1% |
| Merge Sort, stock | 1.618× → 1.595× | +1.5% | 1.590× → 1.595× | -0.3% |
| Merge Sort, large | 1.489× → 1.485× | +0.3% | 1.476× → 1.498× | -1.5% |
| Stencil 2D, small | 1.222× → 1.263× | -3.2% | 2.791× → 2.845× | -1.9% |
| Stencil 3D, small | 1.077× → 1.023× | +5.2% | 1.500× → 1.527× | -1.7% |
| Stencil 3D, stock | 0.968× → 0.974× ✓ | -0.7% | 0.958× → 0.956× ✓ | +0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.253× → 9.253× | 0.0% | 9.202× → 9.105× | +1.1% |
| AES | 8.516× → 8.745× | -2.6% | 9.100× → 8.900× | +2.2% |
| Viterbi | 8.460× → 8.427× | +0.4% | 8.474× → 8.493× | -0.2% |
| FFT Transpose | 6.896× → 6.831× | +1.0% | 6.750× → 6.757× | -0.1% |
| BFS Queue | 3.693× → 3.693× | 0.0% | 3.576× → 3.747× | -4.6% |
| GEMM Blocked | 3.000× → 3.012× | -0.4% | 2.843× → 2.816× | +0.9% |
| BFS Bulk | 3.000× → 2.970× | +1.0% | 2.790× → 2.803× | -0.5% |
| KMP | 2.196× → 2.155× | +1.9% | 2.310× → 2.261× | +2.1% |
| GEMM Cubic | 0.278× → 0.275× ✓ | +0.9% | 0.269× → 0.271× ✓ | -0.8% |

## Compiler evidence

The compiler derives checked contiguous ranges, invariant indexed reads, read-only ownership and the ordered arithmetic from the typed source. In MD Grid the admitted loop has three input loads and no stack accesses per interaction. The same proof admits three Backprop bias norms. The other 24 optimization workers and nine holdout workers are byte-identical.

Stock and large MD Grid and large Backprop have supported speedups at both timing boundaries. Small MD Grid’s complete-call estimate is 3.3% slower, with a matched change interval spanning zero. The exact-object profile shows the new per-range admission still runs on 1,371 empty small-grid ranges out of 2,565. The compiler was selected before holdout timing.

All 39 cases match the audited outputs in original and decoded forms. The 358 focused tests, 2,432 direct floating comparisons, 162 linked MD Grid comparisons and 114 linked Backprop recovery comparisons passed.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
