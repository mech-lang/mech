# MachSuite timings for Mech `7599f3b665`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `a588543fb1` and `7599f3b665` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 2.227× → 2.155× | +3.3% | 0/30 | 2.480× → 2.366× | +4.8% | 1/30 |
| Frozen holdout | 3.189× → 3.226× | -1.1% | 1/9 | 3.480× → 3.473× | +0.2% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 4.140× → 4.105× | +0.8% | 4.085× → 3.884× | +5.2% |
| SpMV ELLPACK, stock | 3.438× → 3.661× | -6.1% | 3.270× → 3.370× | -3.0% |
| SpMV ELLPACK, large | 3.269× → 3.307× | -1.2% | 4.189× → 4.103× | +2.1% |
| MD Grid, stock | 3.085× → 3.128× | -1.4% | 3.168× → 2.964× | +6.9% |
| MD KNN, small | 2.944× → 2.972× | -1.0% | 2.908× → 2.892× | +0.5% |
| Radix Sort, small | 4.258× → 2.948× | +44.4% | 4.210× → 2.882× | +46.1% |
| Stencil 2D, stock | 2.802× → 2.847× | -1.6% | 3.568× → 3.474× | +2.7% |
| MD Grid, large | 2.834× → 2.841× | -0.2% | 2.834× → 2.832× | +0.1% |
| Radix Sort, large | 4.046× → 2.751× | +47.1% | 4.103× → 2.779× | +47.6% |
| MD KNN, large | 2.749× → 2.737× | +0.4% | 2.702× → 2.702× | 0.0% |
| SpMV ELLPACK, small | 2.621× → 2.649× | -1.1% | 3.182× → 3.201× | -0.6% |
| Needleman–Wunsch, small | 2.590× → 2.590× | 0.0% | 3.420× → 3.363× | +1.7% |
| Radix Sort, stock | 3.819× → 2.578× | +48.1% | 3.987× → 2.682× | +48.6% |
| MD KNN, stock | 2.391× → 2.371× | +0.8% | 2.625× → 2.643× | -0.7% |
| SpMV CRS, stock | 2.358× → 2.341× | +0.7% | 2.810× → 2.590× | +8.5% |
| Stencil 2D, large | 2.032× → 2.030× | +0.1% | 2.550× → 2.527× | +0.9% |
| SpMV CRS, small | 1.893× → 2.030× | -6.7% | 1.982× → 2.000× | -0.9% |
| Merge Sort, small | 2.009× → 1.988× | +1.1% | 1.927× → 1.936× | -0.5% |
| Needleman–Wunsch, large | 1.891× → 1.904× | -0.7% | 2.001× → 1.999× | +0.1% |
| Needleman–Wunsch, stock | 1.903× → 1.884× | +1.0% | 2.152× → 2.110× | +2.0% |
| Stencil 3D, large | 1.839× → 1.851× | -0.6% | 1.880× → 1.880× | 0.0% |
| Backprop, stock | 1.729× → 1.718× | +0.6% | 1.640× → 1.646× | -0.4% |
| Backprop, small | 1.667× → 1.663× | +0.2% | 1.656× → 1.645× | +0.6% |
| Backprop, large | 1.641× → 1.637× | +0.2% | 1.644× → 1.650× | -0.4% |
| Merge Sort, stock | 1.602× → 1.610× | -0.5% | 1.573× → 1.574× | 0.0% |
| SpMV CRS, large | 1.624× → 1.595× | +1.8% | 2.444× → 2.423× | +0.9% |
| Merge Sort, large | 1.477× → 1.477× | 0.0% | 1.494× → 1.494× | 0.0% |
| Stencil 2D, small | 1.204× → 1.233× | -2.4% | 2.950× → 2.976× | -0.9% |
| Stencil 3D, small | 1.038× → 1.061× | -2.1% | 1.547× → 1.533× | +0.9% |
| Stencil 3D, stock | 1.002× → 0.982× | +2.0% | 0.948× → 0.950× ✓ | -0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 8.917× → 8.920× | 0.0% | 8.893× → 8.967× | -0.8% |
| Viterbi | 8.471× → 8.460× | +0.1% | 8.494× → 8.481× | +0.1% |
| FFT Transpose | 5.565× → 5.487× | +1.4% | 5.587× → 5.645× | -1.0% |
| AES | 4.000× → 4.111× | -2.7% | 8.929× → 8.953× | -0.3% |
| BFS Queue | 3.617× → 3.672× | -1.5% | 3.676× → 3.459× | +6.3% |
| BFS Bulk | 3.130× → 3.292× | -4.9% | 2.987× → 3.064× | -2.5% |
| GEMM Blocked | 2.973× → 2.991× | -0.6% | 2.889× → 2.889× | 0.0% |
| KMP | 2.174× → 2.197× | -1.1% | 2.295× → 2.280× | +0.6% |
| GEMM Cubic | 0.278× → 0.280× ✓ | -0.9% | 0.273× → 0.274× ✓ | -0.3% |

## Compiler evidence

A checked segmented prefix now uses one initialized private span. The successful inner path has nine instructions, one current-cell load, one store, and zero stack accesses. For stock Radix the source and reached instructions imply 5,760 → 2,048 count-array loads per pass. The compiler carries the previous prefix in a register and replays the first untouched cell if an addition would overflow.

All six Radix speedup intervals are positive. The other 27 optimization cases and all nine frozen holdout cases have byte-identical workers. Stock Stencil 3D measured 0.982× on complete calls with an upper 95% bound of 1.005×, which puts it outside the strict parity count this time.

All 39 cases qualified against their audited outputs in original and decoded forms. The 358 focused tests, 8,316 direct comparisons and 444 linked Radix recovery comparisons passed. The selection was frozen before holdout timing.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
