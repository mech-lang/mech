# MachSuite matched confidence intervals

Previous compiler `0612dbb189` and new compiler `5123c09415` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.293× → 1.314× | -1.6% | 1/10 | 1.416× → 1.413× | +0.2% | 0/10 |
| Stock | 1.141× → 1.154× | -1.2% | 4/10 | 1.089× → 1.088× | +0.1% | 4/10 |
| Large | 1.011× → 1.016× | -0.4% | 3/10 | 1.037× → 1.017× | +1.9% | 3/10 |
| Optimization | 1.143× → 1.155× | -1.1% | 8/30 | 1.169× → 1.161× | +0.7% | 7/30 |
| Holdout | 3.182× → 3.195× | -0.4% | 1/9 | 3.133× → 3.144× | -0.3% | 1/9 |
| All 39 | 1.447× → 1.461× | -0.9% | 9/39 | 1.468× → 1.461× | +0.5% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.066× | 2.735× | 2.405× to 3.009× | -24.5% | -32.1% to +1.8% |
| Stencil 2D, stock | 1.963× | 1.938× | 1.880× to 2.057× | +1.3% | -4.6% to +3.9% |
| SpMV CRS, stock | 1.938× | 1.913× | 1.661× to 2.381× | +1.3% | -18.4% to +21.9% |
| SpMV ELLPACK, small | 1.629× | 1.843× | 1.615× to 1.958× | -11.6% | -16.1% to +1.8% |
| SpMV CRS, small | 1.677× | 1.693× | 1.538× to 1.778× | -1.0% | -8.9% to +8.6% |
| MD Grid, small | 1.609× | 1.645× | 1.539× to 1.775× | -2.2% | -12.5% to +10.8% |
| Radix Sort, small | 1.481× | 1.484× | 1.458× to 1.509× | -0.2% | -1.8% to +2.1% |
| MD KNN, small | 1.493× | 1.479× | 1.398× to 1.577× | +1.0% | -5.9% to +9.9% |
| SpMV ELLPACK, large | 1.396× | 1.391× | 1.309× to 1.462× | +0.4% | -5.8% to +8.1% |
| Stencil 2D, large | 1.316× | 1.330× | 1.313× to 1.356× | -1.0% | -2.9% to +0.4% |
| Stencil 3D, large | 1.326× | 1.324× | 1.290× to 1.376× | +0.1% | -3.4% to +2.9% |
| Needleman–Wunsch, small | 1.294× | 1.321× | 1.186× to 1.389× | -2.0% | -14.1% to +8.2% |
| Radix Sort, large | 1.286× | 1.311× | 1.283× to 1.333× | -2.0% | -3.2% to +1.5% |
| Radix Sort, stock | 1.175× | 1.168× | 1.152× to 1.197× | +0.6% | -1.0% to +2.3% |
| MD Grid, stock | 1.286× | 1.164× | 1.121× to 1.279× | +10.5% | -0.2% to +15.0% |
| SpMV CRS, large | 1.121× | 1.155× | 1.097× to 1.238× | -2.9% | -9.6% to +6.7% |
| Merge Sort, small | 1.165× | 1.153× | 1.126× to 1.189× | +1.0% | -2.5% to +4.2% |
| MD Grid, large | 1.092× | 1.097× | 1.013× to 1.105× | -0.5% | -5.9% to +6.9% |
| Backprop, small | 1.041× | 1.044× | 1.027× to 1.054× | -0.3% | -1.3% to +1.2% |
| Backprop, stock | 1.015× | 1.016× | 1.014× to 1.020× | -0.1% | -0.4% to +0.2% |
| Backprop, large | 1.012× | 1.013× | 1.011× to 1.015× | -0.1% | -0.4% to +0.2% |
| Stencil 2D, small | 1.009× | 1.000× | 0.946× to 1.065× | +0.9% | -7.2% to +7.6% |
| MD KNN, stock | 0.928× | 0.906× ✓ | 0.880× to 0.934× | +2.4% | -3.0% to +6.0% |
| Stencil 3D, small | 0.846× | 0.854× ✓ | 0.785× to 0.922× | -0.9% | -7.6% to +8.7% |
| Merge Sort, stock | 0.831× | 0.831× ✓ | 0.819× to 0.851× | +0.1% | -1.5% to +1.4% |
| MD KNN, large | 0.837× | 0.826× ✓ | 0.812× to 0.847× | +1.3% | -1.4% to +3.7% |
| Merge Sort, large | 0.780× | 0.778× ✓ | 0.776× to 0.784× | +0.3% | -0.7% to +0.6% |
| Stencil 3D, stock | 0.742× | 0.740× ✓ | 0.716× to 0.764× | +0.2% | -3.1% to +4.4% |
| Needleman–Wunsch, stock | 0.540× | 0.538× ✓ | 0.529× to 0.552× | +0.2% | -2.5% to +3.0% |
| Needleman–Wunsch, large | 0.443× | 0.443× ✓ | 0.435× to 0.451× | 0.0% | -1.8% to +1.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.442× | 2.417× | 2.312× to 2.482× | +1.0% | -2.7% to +5.4% |
| Stencil 2D, small | 2.277× | 2.250× | 1.999× to 2.527× | +1.2% | -5.7% to +9.2% |
| SpMV ELLPACK, small | 1.786× | 1.822× | 1.623× to 2.039× | -2.0% | -11.3% to +8.3% |
| SpMV CRS, small | 1.593× | 1.574× | 1.411× to 1.672× | +1.2% | -6.7% to +11.1% |
| SpMV ELLPACK, stock | 1.560× | 1.510× | 1.392× to 1.640× | +3.3% | -4.5% to +13.5% |
| MD Grid, small | 1.517× | 1.508× | 1.373× to 1.584× | +0.6% | -10.6% to +15.1% |
| Stencil 2D, large | 1.511× | 1.500× | 1.478× to 1.529× | +0.7% | -0.8% to +3.0% |
| SpMV CRS, large | 1.451× | 1.472× | 1.361× to 1.657× | -1.4% | -13.7% to +15.4% |
| Radix Sort, small | 1.431× | 1.467× | 1.443× to 1.498× | -2.5% | -4.2% to -0.4% |
| Needleman–Wunsch, small | 1.376× | 1.383× | 1.350× to 1.415× | -0.5% | -3.4% to +3.2% |
| Radix Sort, large | 1.319× | 1.323× | 1.312× to 1.335× | -0.3% | -1.2% to +0.5% |
| Stencil 3D, large | 1.299× | 1.298× | 1.277× to 1.334× | +0.1% | -2.5% to +1.7% |
| SpMV CRS, stock | 1.265× | 1.275× | 1.227× to 1.346× | -0.8% | -7.4% to +3.1% |
| MD Grid, stock | 1.225× | 1.244× | 1.203× to 1.300× | -1.6% | -10.9% to +3.8% |
| Radix Sort, stock | 1.212× | 1.232× | 1.201× to 1.252× | -1.6% | -3.2% to +0.6% |
| MD KNN, small | 1.274× | 1.203× | 1.176× to 1.258× | +5.8% | +1.3% to +10.2% |
| Stencil 3D, small | 1.163× | 1.189× | 1.119× to 1.264× | -2.2% | -7.6% to +6.7% |
| SpMV ELLPACK, large | 1.407× | 1.174× | 1.065× to 1.261× | +19.9% | +10.8% to +34.4% |
| Merge Sort, small | 1.082× | 1.085× | 1.061× to 1.106× | -0.3% | -2.8% to +2.6% |
| MD Grid, large | 1.083× | 1.051× | 0.951× to 1.096× | +3.0% | -5.9% to +14.4% |
| Backprop, small | 1.042× | 1.034× | 1.026× to 1.039× | +0.8% | -0.3% to +1.8% |
| Backprop, stock | 1.014× | 1.017× | 1.015× to 1.020× | -0.3% | -0.6% to 0.0% |
| Backprop, large | 1.011× | 1.009× | 1.007× to 1.012× | +0.2% | -0.1% to +0.4% |
| MD KNN, stock | 0.945× | 0.951× ✓ | 0.932× to 0.965× | -0.6% | -4.0% to +0.9% |
| Merge Sort, stock | 0.828× | 0.821× ✓ | 0.796× to 0.836× | +0.8% | -1.0% to +2.1% |
| Merge Sort, large | 0.773× | 0.772× ✓ | 0.770× to 0.776× | +0.2% | -0.3% to +0.5% |
| MD KNN, large | 0.717× | 0.724× ✓ | 0.713× to 0.734× | -1.0% | -2.8% to +1.5% |
| Stencil 3D, stock | 0.674× | 0.676× ✓ | 0.662× to 0.686× | -0.2% | -2.6% to +2.0% |
| Needleman–Wunsch, stock | 0.614× | 0.607× ✓ | 0.589× to 0.622× | +1.2% | -1.9% to +3.7% |
| Needleman–Wunsch, large | 0.448× | 0.450× ✓ | 0.445× to 0.458× | -0.4% | -2.1% to +1.3% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.346× | 9.261× | 9.076× to 9.408× | +0.9% | -0.4% to +2.3% |
| AES | 8.596× | 8.681× | 7.996× to 9.495× | -1.0% | -3.6% to +2.0% |
| Viterbi | 8.491× | 8.474× | 8.428× to 8.535× | +0.2% | -0.4% to +0.6% |
| FFT Transpose | 6.619× | 6.643× | 6.486× to 6.819× | -0.4% | -2.5% to +2.9% |
| BFS Queue | 2.932× | 3.009× | 2.765× to 3.145× | -2.6% | -8.8% to +5.8% |
| GEMM Blocked | 2.386× | 2.385× | 2.342× to 2.443× | 0.0% | -2.5% to +2.4% |
| BFS Bulk | 2.381× | 2.350× | 2.268× to 2.456× | +1.3% | -2.1% to +5.4% |
| KMP | 1.694× | 1.687× | 1.232× to 1.742× | +0.4% | -0.3% to +3.7% |
| GEMM Cubic | 0.262× | 0.269× ✓ | 0.263× to 0.273× | -2.5% | -3.8% to +0.5% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.098× | 9.171× | 8.949× to 9.364× | -0.8% | -2.2% to +0.6% |
| AES | 9.266× | 9.166× | 8.433× to 10.025× | +1.1% | -3.5% to +4.0% |
| Viterbi | 8.482× | 8.447× | 8.372× to 8.552× | +0.4% | -1.0% to +1.2% |
| FFT Transpose | 6.599× | 6.556× | 6.427× to 6.783× | +0.7% | -1.9% to +3.1% |
| BFS Queue | 2.701× | 2.730× | 2.581× to 2.816× | -1.1% | -4.9% to +3.9% |
| BFS Bulk | 2.230× | 2.302× | 2.200× to 2.375× | -3.1% | -5.4% to 0.0% |
| GEMM Blocked | 2.213× | 2.237× | 2.201× to 2.276× | -1.0% | -2.1% to +1.5% |
| KMP | 1.757× | 1.745× | 1.707× to 1.775× | +0.7% | -0.6% to +2.5% |
| GEMM Cubic | 0.263× | 0.262× ✓ | 0.256× to 0.265× | +0.3% | -2.2% to +2.7% |
