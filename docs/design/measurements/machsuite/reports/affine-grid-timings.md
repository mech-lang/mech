# MachSuite timings for Mech `77d91e8137`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `301684338a` and `77d91e8137` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.672× → 1.600× | +4.5% | 2/30 | 1.773× → 1.692× | +4.8% | 1/30 |
| Frozen holdout | 3.485× → 3.510× | -0.7% | 1/9 | 3.502× → 3.496× | +0.2% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 2.688× → 2.855× | -5.9% | 2.575× → 2.762× | -6.8% |
| Stencil 2D, stock | 2.454× → 2.405× | +2.0% | 2.967× → 3.009× | -1.4% |
| Radix Sort, small | 2.278× → 2.286× | -0.4% | 2.306× → 2.295× | +0.4% |
| Radix Sort, large | 2.155× → 2.156× | 0.0% | 2.175× → 2.183× | -0.4% |
| MD Grid, stock | 2.047× → 2.091× | -2.1% | 1.963× → 1.953× | +0.5% |
| Merge Sort, small | 1.976× → 1.970× | +0.3% | 1.902× → 1.908× | -0.3% |
| Radix Sort, stock | 1.962× → 1.954× | +0.4% | 2.080× → 2.077× | +0.1% |
| MD Grid, large | 1.869× → 1.922× | -2.7% | 1.848× → 1.860× | -0.6% |
| SpMV ELLPACK, stock | 1.933× → 1.899× | +1.8% | 2.071× → 2.050× | +1.0% |
| MD KNN, small | 1.794× → 1.894× | -5.2% | 1.667× → 1.712× | -2.7% |
| SpMV ELLPACK, small | 1.825× → 1.783× | +2.4% | 1.604× → 1.656× | -3.1% |
| Needleman–Wunsch, small | 2.463× → 1.779× | +38.4% | 3.111× → 2.080× | +49.6% |
| SpMV CRS, stock | 1.624× → 1.664× | -2.4% | 1.390× → 1.420× | -2.1% |
| Backprop, small | 1.653× → 1.654× | -0.1% | 1.647× → 1.647× | 0.0% |
| SpMV CRS, small | 1.594× → 1.641× | -2.8% | 1.622× → 1.584× | +2.4% |
| Backprop, stock | 1.639× → 1.639× | 0.0% | 1.643× → 1.644× | -0.1% |
| Backprop, large | 1.633× → 1.636× | -0.2% | 1.632× → 1.632× | 0.0% |
| SpMV ELLPACK, large | 1.606× → 1.628× | -1.3% | 1.589× → 1.606× | -1.1% |
| Stencil 2D, large | 1.623× → 1.614× | +0.5% | 1.926× → 1.918× | +0.4% |
| Merge Sort, stock | 1.592× → 1.587× | +0.3% | 1.600× → 1.606× | -0.3% |
| Merge Sort, large | 1.504× → 1.502× | +0.1% | 1.496× → 1.498× | -0.1% |
| Stencil 3D, large | 1.413× → 1.398× | +1.0% | 1.379× → 1.386× | -0.5% |
| SpMV CRS, large | 1.245× → 1.373× | -9.3% | 1.597× → 1.507× | +6.0% |
| MD KNN, large | 1.375× → 1.364× | +0.8% | 1.336× → 1.327× | +0.7% |
| MD KNN, stock | 1.355× → 1.348× | +0.5% | 1.444× → 1.432× | +0.8% |
| Needleman–Wunsch, stock | 1.886× → 1.086× | +73.6% | 2.145× → 1.222× | +75.5% |
| Needleman–Wunsch, large | 1.914× → 1.036× | +84.8% | 2.006× → 1.103× | +82.0% |
| Stencil 2D, small | 1.057× → 1.029× | +2.8% | 2.445× → 2.388× | +2.4% |
| Stencil 3D, small | 0.948× → 0.934× ✓ | +1.6% | 1.282× → 1.397× | -8.2% |
| Stencil 3D, stock | 0.780× → 0.777× ✓ | +0.4% | 0.731× → 0.744× ✓ | -1.8% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.423× → 9.420× | 0.0% | 9.261× → 9.190× | +0.8% |
| Viterbi | 8.378× → 8.318× | +0.7% | 8.394× → 8.446× | -0.6% |
| AES | 7.487× → 8.021× | -6.7% | 9.277× → 9.308× | -0.3% |
| FFT Transpose | 6.414× → 6.414× | 0.0% | 6.418× → 6.405× | +0.2% |
| BFS Queue | 3.803× → 3.714× | +2.4% | 3.848× → 3.839× | +0.2% |
| BFS Bulk | 2.979× → 3.029× | -1.6% | 2.646× → 2.618× | +1.1% |
| GEMM Blocked | 2.949× → 2.940× | +0.3% | 2.816× → 2.799× | +0.6% |
| KMP | 2.182× → 2.201× | -0.8% | 2.188× → 2.188× | 0.0% |
| GEMM Cubic | 0.274× → 0.276× ✓ | -0.6% | 0.273× → 0.274× ✓ | -0.5% |

## Compiler evidence

The compiler splits eligible integer comprehensions into disjoint rectangles. It proves the coordinate ranges and arithmetic bounds before generating the fills. All cells are still written, with the original allocation, guards, failure recovery and publication. No benchmark source, input data, host or C settings changed.

Across the three Needleman–Wunsch sizes, complete calls improved from 2.072× to 1.260× C (+64.4%) and compiled entries from 2.374× to 1.410× (+68.4%). Each paired speedup interval favors the change. Large complete calls are close at 1.036× C, with a 95% interval of 1.015× to 1.059×. It remains above parity. The remaining 27 optimization executables and all nine holdouts are byte-identical between the two builds at each boundary. This includes the observed slowdowns for small MD KNN complete and small Stencil 3D entry.

The initializer fell from 49.6–50.8% to 6.9–10.1% of compiled-entry diagnostic samples across the two sample periods and three sizes. The helper went from 192 instructions to 43, 41 and 43 for small, stock and large. The two unsigned division instructions in the per-cell path disappeared. The helper bytes matched the corresponding timed workers. The timed entry addresses matched in all six comparisons. The internal helper address matched in five and shifted by 128 bytes for stock compiled entry. The small and stock entry stack frame grew from 496 to 512 bytes. Large stayed at 512 bytes.

The first version changed retry accounting after an injected allocation denial. It was corrected before timing. The measured version passed all 369 focused tests, 102 comparisons of Needleman–Wunsch outputs and recovery, and 48 comparisons on synthetic grids. All 39 cases matched C from original and decoded inputs. The execution order, medians and worker hashes were verified for 3,744 triplets. Two vendored instruction layout test failures and a separate managed word-collection accounting discrepancy are known on earlier parents.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
