# MachSuite matched confidence intervals

Previous compiler `527da6d673` and new compiler `ff41a9cf89` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.435× → 1.421× | +1.0% | 1/10 | 1.585× → 1.592× | -0.4% | 0/10 |
| Stock | 1.268× → 1.253× | +1.2% | 3/10 | 1.296× → 1.277× | +1.5% | 3/10 |
| Large | 1.224× → 1.197× | +2.3% | 2/10 | 1.264× → 1.264× | 0.0% | 2/10 |
| Optimization | 1.306× → 1.287× | +1.5% | 6/30 | 1.374× → 1.370× | +0.3% | 5/30 |
| Holdout | 3.564× → 3.569× | -0.1% | 1/9 | 3.546× → 3.556× | -0.3% | 1/9 |
| All 39 | 1.647× → 1.628× | +1.1% | 7/39 | 1.710× → 1.707× | +0.2% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.024× | 2.024× | 1.619× to 2.126× | 0.0% | -2.3% to +1.5% |
| MD Grid, small | 1.898× | 1.967× | 1.862× to 2.164× | -3.5% | -14.2% to +3.6% |
| SpMV CRS, stock | 1.746× | 1.713× | 1.552× to 1.834× | +1.9% | -5.5% to +8.5% |
| Backprop, small | 1.668× | 1.667× | 1.652× to 1.673× | +0.1% | -0.8% to +1.1% |
| Backprop, stock | 1.644× | 1.646× | 1.640× to 1.648× | -0.1% | -0.3% to +0.3% |
| Backprop, large | 1.635× | 1.638× | 1.636× to 1.640× | -0.2% | -0.4% to 0.0% |
| SpMV CRS, small | 1.681× | 1.636× | 1.487× to 1.749× | +2.8% | -6.4% to +14.1% |
| MD KNN, small | 1.617× | 1.630× | 1.588× to 1.723× | -0.8% | -5.6% to +4.2% |
| Radix Sort, small | 1.667× | 1.622× | 1.594× to 1.652× | +2.8% | -0.3% to +4.9% |
| SpMV ELLPACK, small | 1.600× | 1.543× | 1.445× to 1.676× | +3.7% | -6.7% to +9.6% |
| SpMV ELLPACK, stock | 1.548× | 1.513× | 1.426× to 1.610× | +2.3% | -3.4% to +7.7% |
| MD Grid, stock | 1.599× | 1.490× | 1.446× to 1.644× | +7.3% | -6.7% to +13.4% |
| MD Grid, large | 1.555× | 1.450× | 1.336× to 1.551× | +7.2% | +0.1% to +16.3% |
| Needleman–Wunsch, small | 1.435× | 1.393× | 1.366× to 1.421× | +3.0% | +0.2% to +5.8% |
| Radix Sort, large | 1.400× | 1.387× | 1.380× to 1.397× | +1.0% | +0.4% to +1.7% |
| Stencil 2D, large | 1.389× | 1.377× | 1.348× to 1.420× | +0.9% | -1.7% to +3.3% |
| SpMV ELLPACK, large | 1.223× | 1.331× | 1.176× to 1.407× | -8.2% | -13.3% to +3.9% |
| Stencil 3D, large | 1.305× | 1.328× | 1.297× to 1.347× | -1.7% | -3.0% to +0.1% |
| Radix Sort, stock | 1.296× | 1.320× | 1.309× to 1.342× | -1.9% | -3.1% to -0.6% |
| SpMV CRS, large | 1.593× | 1.242× | 1.188× to 1.619× | +28.2% | -18.7% to +36.1% |
| Merge Sort, small | 1.183× | 1.160× | 1.142× to 1.204× | +2.0% | -2.8% to +4.6% |
| MD KNN, stock | 1.164× | 1.140× | 1.117× to 1.164× | +2.1% | -1.3% to +4.7% |
| MD KNN, large | 1.122× | 1.126× | 1.101× to 1.139× | -0.3% | -2.4% to +2.5% |
| Stencil 2D, small | 1.138× | 1.088× | 1.030× to 1.140× | +4.5% | -1.7% to +12.0% |
| Stencil 3D, small | 0.836× | 0.873× ✓ | 0.814× to 0.926× | -4.3% | -9.9% to +0.9% |
| Merge Sort, stock | 0.840× | 0.838× ✓ | 0.826× to 0.847× | +0.1% | -1.1% to +1.4% |
| Needleman–Wunsch, stock | 0.791× | 0.793× ✓ | 0.778× to 0.804× | -0.2% | -1.7% to +1.2% |
| Merge Sort, large | 0.776× | 0.778× ✓ | 0.775× to 0.780× | -0.1% | -0.6% to +0.3% |
| Stencil 3D, stock | 0.745× | 0.740× ✓ | 0.726× to 0.770× | +0.7% | -4.0% to +3.8% |
| Needleman–Wunsch, large | 0.692× | 0.690× ✓ | 0.685× to 0.705× | +0.3% | 0.0% to +0.8% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.575× | 2.558× | 2.468× to 2.608× | +0.6% | -1.9% to +3.3% |
| Stencil 2D, small | 2.417× | 2.500× | 2.211× to 2.816× | -3.3% | -10.3% to +5.9% |
| MD Grid, small | 2.056× | 2.033× | 1.889× to 2.263× | +1.1% | -16.0% to +16.3% |
| SpMV ELLPACK, stock | 1.817× | 1.836× | 1.729× to 1.940× | -1.1% | -5.7% to +4.8% |
| Needleman–Wunsch, small | 1.780× | 1.726× | 1.679× to 1.785× | +3.2% | -0.5% to +9.9% |
| SpMV CRS, small | 1.596× | 1.674× | 1.592× to 1.808× | -4.6% | -12.1% to +1.2% |
| Backprop, small | 1.665× | 1.653× | 1.648× to 1.671× | +0.7% | -1.1% to +1.4% |
| Backprop, stock | 1.645× | 1.647× | 1.643× to 1.651× | -0.1% | -0.3% to +0.2% |
| Backprop, large | 1.637× | 1.637× | 1.635× to 1.638× | 0.0% | -0.1% to +0.2% |
| Radix Sort, small | 1.613× | 1.621× | 1.578× to 1.645× | -0.5% | -2.8% to +2.1% |
| Stencil 2D, large | 1.620× | 1.618× | 1.583× to 1.640× | +0.1% | -1.6% to +3.5% |
| SpMV CRS, large | 1.588× | 1.595× | 1.504× to 1.687× | -0.4% | -6.5% to +17.7% |
| SpMV ELLPACK, small | 1.517× | 1.535× | 1.434× to 1.684× | -1.2% | -8.7% to +4.6% |
| MD Grid, large | 1.512× | 1.519× | 1.325× to 1.530× | -0.4% | -11.8% to +14.2% |
| MD KNN, small | 1.455× | 1.447× | 1.394× to 1.477× | +0.5% | -2.1% to +5.4% |
| SpMV ELLPACK, large | 1.417× | 1.423× | 1.366× to 1.494× | -0.4% | -6.5% to +4.4% |
| Radix Sort, large | 1.428× | 1.418× | 1.402× to 1.430× | +0.7% | -0.2% to +2.4% |
| MD Grid, stock | 1.451× | 1.399× | 1.381× to 1.562× | +3.7% | -9.0% to +11.9% |
| Radix Sort, stock | 1.346× | 1.341× | 1.331× to 1.351× | +0.4% | -0.4% to +1.1% |
| SpMV CRS, stock | 1.425× | 1.302× | 1.264× to 1.509× | +9.4% | -6.1% to +24.1% |
| Stencil 3D, large | 1.306× | 1.300× | 1.284× to 1.323× | +0.5% | -1.1% to +2.1% |
| MD KNN, stock | 1.246× | 1.237× | 1.214× to 1.257× | +0.7% | -1.8% to +3.9% |
| Stencil 3D, small | 1.103× | 1.102× | 1.050× to 1.173× | 0.0% | -4.6% to +8.3% |
| MD KNN, large | 1.093× | 1.102× | 1.084× to 1.119× | -0.8% | -2.5% to +1.4% |
| Merge Sort, small | 1.083× | 1.083× | 1.062× to 1.101× | 0.0% | -2.4% to +2.2% |
| Needleman–Wunsch, stock | 0.900× | 0.895× ✓ | 0.880× to 0.905× | +0.6% | -0.9% to +1.6% |
| Merge Sort, stock | 0.819× | 0.813× ✓ | 0.799× to 0.826× | +0.8% | -2.2% to +2.7% |
| Merge Sort, large | 0.771× | 0.771× ✓ | 0.768× to 0.773× | 0.0% | -0.4% to +0.7% |
| Needleman–Wunsch, large | 0.733× | 0.730× ✓ | 0.725× to 0.738× | +0.4% | -0.1% to +0.8% |
| Stencil 3D, stock | 0.680× | 0.677× ✓ | 0.664× to 0.697× | +0.5% | -2.4% to +3.7% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.468× | 9.441× | 9.224× to 9.542× | +0.3% | -0.6% to +1.6% |
| AES | 8.288× | 8.539× | 8.086× to 9.121× | -2.9% | -5.2% to 0.0% |
| Viterbi | 8.404× | 8.410× | 8.294× to 8.706× | -0.1% | -0.2% to +0.1% |
| FFT Transpose | 6.849× | 6.802× | 6.693× to 6.952× | +0.7% | -1.7% to +1.7% |
| BFS Queue | 3.705× | 3.733× | 3.590× to 3.913× | -0.7% | -2.7% to +3.0% |
| BFS Bulk | 3.031× | 3.013× | 2.913× to 3.160× | +0.6% | -3.6% to +4.2% |
| GEMM Blocked | 2.941× | 2.941× | 2.913× to 2.979× | 0.0% | -1.1% to +1.1% |
| KMP | 2.247× | 2.249× | 1.894× to 2.284× | -0.1% | -0.8% to +1.8% |
| GEMM Cubic | 0.277× | 0.274× ✓ | 0.269× to 0.276× | +1.1% | -0.2% to +2.0% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.784× | 9.891× | 9.033× to 10.917× | -1.1% | -4.5% to +1.9% |
| FFT | 9.425× | 9.463× | 9.356× to 9.583× | -0.4% | -1.7% to +0.9% |
| Viterbi | 8.420× | 8.408× | 8.341× to 8.689× | +0.1% | -0.1% to +0.3% |
| FFT Transpose | 6.693× | 6.720× | 6.625× to 6.851× | -0.4% | -1.9% to +1.2% |
| BFS Queue | 3.636× | 3.627× | 3.518× to 3.811× | +0.3% | -4.9% to +3.6% |
| GEMM Blocked | 2.789× | 2.804× | 2.750× to 2.850× | -0.5% | -1.9% to +0.6% |
| BFS Bulk | 2.734× | 2.747× | 2.704× to 2.804× | -0.5% | -3.2% to +2.2% |
| KMP | 2.275× | 2.272× | 2.148× to 2.332× | +0.1% | -0.2% to +1.0% |
| GEMM Cubic | 0.270× | 0.271× ✓ | 0.266× to 0.274× | -0.2% | -1.4% to +1.5% |
