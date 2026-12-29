# MachSuite matched confidence intervals

Previous compiler `301684338a` and new compiler `77d91e8137` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.742× → 1.700× | +2.5% | 1/10 | 1.948× → 1.902× | +2.4% | 0/10 |
| Stock | 1.662× → 1.572× | +5.8% | 1/10 | 1.705× → 1.617× | +5.4% | 1/10 |
| Large | 1.613× → 1.535× | +5.1% | 0/10 | 1.678× → 1.574× | +6.6% | 0/10 |
| Optimization | 1.672× → 1.600× | +4.5% | 2/30 | 1.773× → 1.692× | +4.8% | 1/30 |
| Holdout | 3.485× → 3.510× | -0.7% | 1/9 | 3.502× → 3.496× | +0.2% | 1/9 |
| All 39 | 1.981× → 1.919× | +3.2% | 3/39 | 2.074× → 2.000× | +3.7% | 2/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| MD Grid, small | 2.688× | 2.855× | 2.734× to 3.042× | -5.9% | -11.4% to +3.0% |
| Stencil 2D, stock | 2.454× | 2.405× | 2.280× to 2.571× | +2.0% | -0.8% to +5.2% |
| Radix Sort, small | 2.278× | 2.286× | 2.258× to 2.323× | -0.4% | -1.4% to +0.9% |
| Radix Sort, large | 2.155× | 2.156× | 2.147× to 2.171× | 0.0% | -0.8% to +0.4% |
| MD Grid, stock | 2.047× | 2.091× | 2.019× to 2.234× | -2.1% | -8.8% to +8.5% |
| Merge Sort, small | 1.976× | 1.970× | 1.955× to 2.009× | +0.3% | -1.0% to +2.1% |
| Radix Sort, stock | 1.962× | 1.954× | 1.926× to 2.001× | +0.4% | -1.0% to +1.9% |
| MD Grid, large | 1.869× | 1.922× | 1.833× to 2.003× | -2.7% | -8.2% to +4.0% |
| SpMV ELLPACK, stock | 1.933× | 1.899× | 1.784× to 2.174× | +1.8% | -12.0% to +10.0% |
| MD KNN, small | 1.794× | 1.894× | 1.828× to 1.958× | -5.2% | -8.8% to -2.3% |
| SpMV ELLPACK, small | 1.825× | 1.783× | 1.650× to 1.910× | +2.4% | -7.6% to +9.8% |
| Needleman–Wunsch, small | 2.463× | 1.779× | 1.693× to 1.855× | +38.4% | +32.9% to +45.5% |
| SpMV CRS, stock | 1.624× | 1.664× | 1.529× to 1.802× | -2.4% | -8.3% to +6.5% |
| Backprop, small | 1.653× | 1.654× | 1.649× to 1.662× | -0.1% | -0.6% to +0.4% |
| SpMV CRS, small | 1.594× | 1.641× | 1.493× to 1.758× | -2.8% | -9.1% to +9.8% |
| Backprop, stock | 1.639× | 1.639× | 1.636× to 1.642× | 0.0% | -0.1% to +0.2% |
| Backprop, large | 1.633× | 1.636× | 1.633× to 1.638× | -0.2% | -0.3% to 0.0% |
| SpMV ELLPACK, large | 1.606× | 1.628× | 1.552× to 1.684× | -1.3% | -4.0% to +2.0% |
| Stencil 2D, large | 1.623× | 1.614× | 1.586× to 1.648× | +0.5% | -1.0% to +1.5% |
| Merge Sort, stock | 1.592× | 1.587× | 1.567× to 1.633× | +0.3% | -1.8% to +1.4% |
| Merge Sort, large | 1.504× | 1.502× | 1.498× to 1.504× | +0.1% | -0.1% to +0.3% |
| Stencil 3D, large | 1.413× | 1.398× | 1.386× to 1.421× | +1.0% | -0.6% to +3.7% |
| SpMV CRS, large | 1.245× | 1.373× | 1.213× to 1.625× | -9.3% | -23.2% to +13.1% |
| MD KNN, large | 1.375× | 1.364× | 1.320× to 1.386× | +0.8% | -1.4% to +3.2% |
| MD KNN, stock | 1.355× | 1.348× | 1.311× to 1.380× | +0.5% | -1.8% to +2.9% |
| Needleman–Wunsch, stock | 1.886× | 1.086× | 1.075× to 1.111× | +73.6% | +70.2% to +75.3% |
| Needleman–Wunsch, large | 1.914× | 1.036× | 1.015× to 1.059× | +84.8% | +81.0% to +87.0% |
| Stencil 2D, small | 1.057× | 1.029× | 0.971× to 1.089× | +2.8% | -1.0% to +6.8% |
| Stencil 3D, small | 0.948× | 0.934× ✓ | 0.876× to 0.985× | +1.6% | -3.1% to +7.6% |
| Stencil 3D, stock | 0.780× | 0.777× ✓ | 0.764× to 0.796× | +0.4% | -3.6% to +3.1% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.967× | 3.009× | 2.900× to 3.095× | -1.4% | -3.8% to +1.4% |
| MD Grid, small | 2.575× | 2.762× | 2.560× to 2.899× | -6.8% | -11.5% to +0.3% |
| Stencil 2D, small | 2.445× | 2.388× | 2.264× to 2.587× | +2.4% | -3.4% to +7.1% |
| Radix Sort, small | 2.306× | 2.295× | 2.265× to 2.355× | +0.4% | -1.7% to +2.2% |
| Radix Sort, large | 2.175× | 2.183× | 2.162× to 2.194× | -0.4% | -0.9% to +0.5% |
| Needleman–Wunsch, small | 3.111× | 2.080× | 2.048× to 2.167× | +49.6% | +46.4% to +53.3% |
| Radix Sort, stock | 2.080× | 2.077× | 2.042× to 2.093× | +0.1% | -2.0% to +1.3% |
| SpMV ELLPACK, stock | 2.071× | 2.050× | 1.910× to 2.167× | +1.0% | -5.3% to +7.8% |
| MD Grid, stock | 1.963× | 1.953× | 1.920× to 1.997× | +0.5% | -2.4% to +9.8% |
| Stencil 2D, large | 1.926× | 1.918× | 1.881× to 1.947× | +0.4% | -0.7% to +1.2% |
| Merge Sort, small | 1.902× | 1.908× | 1.876× to 1.940× | -0.3% | -2.2% to +1.3% |
| MD Grid, large | 1.848× | 1.860× | 1.830× to 1.952× | -0.6% | -6.0% to +6.7% |
| MD KNN, small | 1.667× | 1.712× | 1.642× to 1.743× | -2.7% | -5.6% to +2.8% |
| SpMV ELLPACK, small | 1.604× | 1.656× | 1.552× to 1.785× | -3.1% | -8.1% to +4.5% |
| Backprop, small | 1.647× | 1.647× | 1.646× to 1.651× | 0.0% | -0.3% to +0.4% |
| Backprop, stock | 1.643× | 1.644× | 1.641× to 1.648× | -0.1% | -0.3% to +0.1% |
| Backprop, large | 1.632× | 1.632× | 1.631× to 1.634× | 0.0% | -0.1% to +0.1% |
| SpMV ELLPACK, large | 1.589× | 1.606× | 1.517× to 1.704× | -1.1% | -4.3% to +3.8% |
| Merge Sort, stock | 1.600× | 1.606× | 1.579× to 1.630× | -0.3% | -1.2% to +1.5% |
| SpMV CRS, small | 1.622× | 1.584× | 1.444× to 1.653× | +2.4% | -3.5% to +12.5% |
| SpMV CRS, large | 1.597× | 1.507× | 1.459× to 1.583× | +6.0% | +0.9% to +15.3% |
| Merge Sort, large | 1.496× | 1.498× | 1.495× to 1.501× | -0.1% | -0.4% to +0.1% |
| MD KNN, stock | 1.444× | 1.432× | 1.407× to 1.467× | +0.8% | -1.9% to +2.2% |
| SpMV CRS, stock | 1.390× | 1.420× | 1.365× to 1.560× | -2.1% | -11.4% to +5.0% |
| Stencil 3D, small | 1.282× | 1.397× | 1.317× to 1.447× | -8.2% | -13.6% to -1.8% |
| Stencil 3D, large | 1.379× | 1.386× | 1.364× to 1.409× | -0.5% | -1.7% to +0.4% |
| MD KNN, large | 1.336× | 1.327× | 1.301× to 1.349× | +0.7% | -1.4% to +3.0% |
| Needleman–Wunsch, stock | 2.145× | 1.222× | 1.208× to 1.237× | +75.5% | +72.5% to +77.0% |
| Needleman–Wunsch, large | 2.006× | 1.103× | 1.091× to 1.115× | +82.0% | +79.3% to +83.8% |
| Stencil 3D, stock | 0.731× | 0.744× ✓ | 0.727× to 0.764× | -1.8% | -4.7% to +0.5% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.423× | 9.420× | 9.276× to 9.505× | 0.0% | -0.9% to +1.6% |
| Viterbi | 8.378× | 8.318× | 8.254× to 8.545× | +0.7% | -0.4% to +2.7% |
| AES | 7.487× | 8.021× | 7.187× to 9.625× | -6.7% | -21.7% to 0.0% |
| FFT Transpose | 6.414× | 6.414× | 6.269× to 6.598× | 0.0% | -1.9% to +2.8% |
| BFS Queue | 3.803× | 3.714× | 3.513× to 3.859× | +2.4% | -4.4% to +8.3% |
| BFS Bulk | 2.979× | 3.029× | 2.901× to 3.181× | -1.6% | -6.0% to +3.3% |
| GEMM Blocked | 2.949× | 2.940× | 2.872× to 2.991× | +0.3% | -0.9% to +1.6% |
| KMP | 2.182× | 2.201× | 1.988× to 2.304× | -0.8% | -3.3% to +2.0% |
| GEMM Cubic | 0.274× | 0.276× ✓ | 0.271× to 0.277× | -0.6% | -1.2% to +1.1% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.277× | 9.308× | 8.592× to 10.000× | -0.3% | -5.3% to +4.5% |
| FFT | 9.261× | 9.190× | 9.053× to 9.465× | +0.8% | -1.1% to +2.2% |
| Viterbi | 8.394× | 8.446× | 8.269× to 8.586× | -0.6% | -2.1% to +0.9% |
| FFT Transpose | 6.418× | 6.405× | 6.268× to 6.621× | +0.2% | -2.4% to +1.7% |
| BFS Queue | 3.848× | 3.839× | 3.571× to 3.991× | +0.2% | -5.5% to +7.3% |
| GEMM Blocked | 2.816× | 2.799× | 2.748× to 2.845× | +0.6% | -1.1% to +2.1% |
| BFS Bulk | 2.646× | 2.618× | 2.484× to 2.740× | +1.1% | -1.5% to +8.1% |
| KMP | 2.188× | 2.188× | 1.767× to 2.270× | 0.0% | -1.9% to +3.3% |
| GEMM Cubic | 0.273× | 0.274× ✓ | 0.267× to 0.277× | -0.5% | -1.8% to +0.5% |
