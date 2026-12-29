# MachSuite timings for Mech `a588543fb1`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `fb38ba76d9` and `a588543fb1` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 2.240× → 2.216× | +1.1% | 1/30 | 2.482× → 2.467× | +0.6% | 1/30 |
| Frozen holdout | 3.519× → 3.508× | +0.3% | 1/9 | 3.518× → 3.538× | -0.6% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Radix Sort, small | 4.221× → 4.207× | +0.3% | 4.243× → 4.194× | +1.2% |
| Radix Sort, large | 4.153× → 4.151× | +0.1% | 4.189× → 4.187× | 0.0% |
| MD Grid, small | 4.627× → 4.081× | +13.4% | 4.354× → 4.037× | +7.9% |
| Radix Sort, stock | 3.879× → 3.913× | -0.9% | 4.027× → 4.024× | +0.1% |
| SpMV ELLPACK, large | 3.397× → 3.420× | -0.7% | 4.369× → 4.006× | +9.1% |
| SpMV ELLPACK, stock | 3.247× → 3.221× | +0.8% | 3.320× → 3.220× | +3.1% |
| MD Grid, stock | 3.395× → 3.185× | +6.6% | 3.266× → 3.181× | +2.7% |
| MD KNN, small | 2.936× → 2.943× | -0.2% | 2.946× → 2.953× | -0.3% |
| Stencil 2D, stock | 2.853× → 2.847× | +0.2% | 3.614× → 3.614× | 0.0% |
| MD KNN, large | 2.721× → 2.726× | -0.2% | 2.655× → 2.668× | -0.5% |
| MD Grid, large | 2.838× → 2.724× | +4.2% | 2.826× → 2.703× | +4.5% |
| Needleman–Wunsch, small | 2.608× → 2.672× | -2.4% | 3.412× → 3.408× | +0.1% |
| SpMV ELLPACK, small | 2.709× → 2.652× | +2.2% | 3.296× → 3.185× | +3.5% |
| MD KNN, stock | 2.389× → 2.337× | +2.2% | 2.665× → 2.624× | +1.5% |
| SpMV CRS, stock | 2.350× → 2.333× | +0.7% | 2.486× → 2.554× | -2.7% |
| Stencil 2D, large | 2.030× → 2.030× | 0.0% | 2.437× → 2.437× | 0.0% |
| Merge Sort, small | 1.997× → 2.006× | -0.5% | 1.936× → 1.951× | -0.8% |
| Needleman–Wunsch, large | 1.932× → 1.889× | +2.2% | 1.993× → 2.018× | -1.2% |
| Needleman–Wunsch, stock | 1.880× → 1.889× | -0.5% | 2.082× → 2.125× | -2.0% |
| Stencil 3D, large | 1.837× → 1.842× | -0.3% | 1.862× → 1.863× | -0.1% |
| SpMV CRS, small | 1.824× → 1.780× | +2.5% | 2.018× → 2.037× | -0.9% |
| Backprop, stock | 1.647× → 1.644× | +0.2% | 1.641× → 1.652× | -0.6% |
| Backprop, small | 1.652× → 1.641× | +0.7% | 1.592× → 1.614× | -1.4% |
| Backprop, large | 1.629× → 1.639× | -0.6% | 1.629× → 1.637× | -0.5% |
| Merge Sort, stock | 1.606× → 1.599× | +0.5% | 1.589× → 1.564× | +1.6% |
| SpMV CRS, large | 1.567× → 1.586× | -1.2% | 2.389× → 2.368× | +0.9% |
| Merge Sort, large | 1.547× → 1.549× | -0.1% | 1.469× → 1.525× | -3.7% |
| Stencil 2D, small | 1.207× → 1.132× | +6.6% | 3.055× → 3.028× | +0.9% |
| Stencil 3D, small | 1.068× → 1.091× | -2.0% | 1.535× → 1.590× | -3.5% |
| Stencil 3D, stock | 0.967× → 0.968× ✓ | -0.2% | 0.971× → 0.963× ✓ | +0.9% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.365× → 9.440× | -0.8% | 9.178× → 9.255× | -0.8% |
| Viterbi | 8.568× → 8.567× | 0.0% | 8.547× → 8.543× | 0.0% |
| AES | 7.818× → 7.870× | -0.7% | 9.561× → 9.774× | -2.2% |
| FFT Transpose | 6.527× → 6.520× | +0.1% | 6.231× → 6.371× | -2.2% |
| BFS Queue | 3.622× → 3.654× | -0.9% | 3.722× → 3.810× | -2.3% |
| GEMM Blocked | 3.020× → 2.991× | +1.0% | 2.818× → 2.816× | +0.1% |
| BFS Bulk | 2.983× → 2.930× | +1.8% | 2.759× → 2.697× | +2.3% |
| KMP | 2.214× → 2.183× | +1.4% | 2.222× → 2.252× | -1.3% |
| GEMM Cubic | 0.280× → 0.277× ✓ | +0.9% | 0.275× → 0.271× ✓ | +1.6% |

## Compiler evidence

The checked floating fold now branches before span validation for empty ranges. The small MD Grid entry bypasses 39 validation instructions on each of its 1,371 empty ranges. All three MD Grid sizes show confirmed gains at both timing boundaries.

We retained the MD Grid gains alongside two supported Backprop losses of about 0.6% on stock compiled entry and large complete calls. Equal-placement profiles of stock Backprop found identical emitted bias-loop instructions and no samples inside those loops. The exact cause of the Backprop losses remains open.

Twenty-four optimization cases and all nine holdout cases use byte-identical workers. Holdout measurements follow the frozen selection. All 39 cases match their audited outputs in original and decoded form. The 358 focused tests, 2,432 direct comparisons, 162 native MD Grid comparisons and 114 native Backprop comparisons passed.

Each set has one case at joint parity across both timing boundaries. Stock Stencil 3D clears parity for optimization and GEMM Cubic clears it for holdout.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
