# MachSuite matched confidence intervals

Previous compiler `ecfbedb055` and new compiler `419c3d3e14` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.384× → 1.379× | +0.3% | 1/10 | 1.499× → 1.487× | +0.8% | 0/10 |
| Stock | 1.262× → 1.275× | -1.0% | 3/10 | 1.208× → 1.216× | -0.7% | 3/10 |
| Large | 1.124× → 1.123× | +0.1% | 3/10 | 1.191× → 1.169× | +1.9% | 3/10 |
| Optimization | 1.252× → 1.254× | -0.2% | 7/30 | 1.292× → 1.284× | +0.7% | 6/30 |
| Holdout | 3.579× → 3.585× | -0.2% | 1/9 | 3.529× → 3.527× | 0.0% | 1/9 |
| All 39 | 1.596× → 1.598× | -0.2% | 8/39 | 1.629× → 1.621× | +0.5% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.628× | 2.679× | 2.426× to 2.885× | -1.9% | -27.8% to +11.4% |
| Stencil 2D, stock | 1.901× | 1.963× | 1.852× to 2.026× | -3.2% | -6.0% to +2.6% |
| SpMV CRS, stock | 1.738× | 1.910× | 1.713× to 2.160× | -9.0% | -19.7% to +4.8% |
| MD Grid, small | 1.931× | 1.862× | 1.763× to 2.088× | +3.7% | -7.5% to +11.5% |
| SpMV ELLPACK, small | 1.667× | 1.708× | 1.583× to 1.800× | -2.4% | -6.5% to +7.0% |
| Needleman–Wunsch, small | 1.607× | 1.619× | 1.562× to 1.679× | -0.7% | -6.4% to +3.9% |
| SpMV CRS, small | 1.626× | 1.610× | 1.531× to 1.765× | +1.0% | -5.8% to +8.1% |
| MD Grid, stock | 1.529× | 1.574× | 1.455× to 1.643× | -2.8% | -9.9% to +10.6% |
| MD Grid, large | 1.483× | 1.520× | 1.330× to 1.531× | -2.4% | -12.5% to +13.1% |
| MD KNN, small | 1.487× | 1.500× | 1.418× to 1.577× | -0.9% | -4.4% to +5.5% |
| Radix Sort, small | 1.462× | 1.457× | 1.425× to 1.491× | +0.3% | -2.1% to +3.0% |
| SpMV ELLPACK, large | 1.315× | 1.348× | 1.219× to 1.400× | -2.4% | -6.0% to +9.0% |
| Stencil 3D, large | 1.342× | 1.332× | 1.318× to 1.395× | +0.8% | -4.1% to +2.8% |
| Radix Sort, large | 1.290× | 1.309× | 1.284× to 1.329× | -1.4% | -3.3% to +0.9% |
| Stencil 2D, large | 1.294× | 1.298× | 1.277× to 1.316× | -0.3% | -2.1% to +2.7% |
| Backprop, small | 1.351× | 1.248× | 1.241× to 1.256× | +8.3% | +7.4% to +9.2% |
| Backprop, stock | 1.325× | 1.224× | 1.221× to 1.228× | +8.3% | +8.0% to +8.5% |
| Backprop, large | 1.320× | 1.218× | 1.215× to 1.220× | +8.3% | +8.1% to +8.6% |
| Radix Sort, stock | 1.178× | 1.179× | 1.165× to 1.192× | -0.1% | -1.6% to +1.2% |
| SpMV CRS, large | 1.130× | 1.145× | 1.058× to 1.279× | -1.3% | -12.2% to +12.3% |
| Merge Sort, small | 1.142× | 1.136× | 1.106× to 1.156× | +0.5% | -1.6% to +4.3% |
| Stencil 2D, small | 1.098× | 1.117× | 1.038× to 1.216× | -1.7% | -9.6% to +5.4% |
| MD KNN, stock | 1.048× | 1.033× | 1.005× to 1.072× | +1.4% | -2.9% to +4.0% |
| MD KNN, large | 0.921× | 0.921× ✓ | 0.903× to 0.931× | 0.0% | -3.3% to +3.7% |
| Stencil 3D, small | 0.831× | 0.868× ✓ | 0.802× to 0.927× | -4.2% | -11.1% to +8.6% |
| Merge Sort, stock | 0.819× | 0.823× ✓ | 0.815× to 0.838× | -0.5% | -2.6% to +1.0% |
| Needleman–Wunsch, stock | 0.799× | 0.796× ✓ | 0.783× to 0.807× | +0.4% | -1.1% to +1.6% |
| Merge Sort, large | 0.776× | 0.776× ✓ | 0.773× to 0.781× | +0.1% | -0.6% to +0.5% |
| Stencil 3D, stock | 0.723× | 0.733× ✓ | 0.713× to 0.786× | -1.3% | -7.9% to +2.7% |
| Needleman–Wunsch, large | 0.689× | 0.690× ✓ | 0.682× to 0.699× | -0.1% | -1.2% to +0.8% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.442× | 2.358× | 2.281× to 2.425× | +3.5% | -0.7% to +6.9% |
| SpMV ELLPACK, stock | 1.773× | 2.151× | 1.583× to 2.634× | -17.5% | -33.2% to +30.0% |
| Stencil 2D, small | 2.314× | 2.131× | 1.975× to 2.389× | +8.6% | -2.4% to +17.9% |
| MD Grid, small | 1.851× | 1.876× | 1.836× to 2.116× | -1.3% | -12.4% to +2.7% |
| Needleman–Wunsch, small | 1.725× | 1.691× | 1.656× to 1.735× | +2.0% | -1.6% to +3.9% |
| SpMV CRS, small | 1.556× | 1.592× | 1.518× to 1.679× | -2.3% | -7.8% to +4.9% |
| SpMV ELLPACK, small | 1.552× | 1.586× | 1.452× to 1.759× | -2.2% | -9.2% to +5.8% |
| Stencil 2D, large | 1.521× | 1.526× | 1.489× to 1.547× | -0.3% | -1.3% to +2.4% |
| SpMV ELLPACK, large | 1.442× | 1.477× | 1.364× to 1.566× | -2.4% | -8.9% to +4.9% |
| Radix Sort, small | 1.446× | 1.449× | 1.434× to 1.479× | -0.2% | -2.0% to +0.9% |
| MD Grid, stock | 1.447× | 1.433× | 1.414× to 1.641× | +0.9% | -10.5% to +13.1% |
| SpMV CRS, large | 1.403× | 1.361× | 1.289× to 1.639× | +3.1% | -14.8% to +11.9% |
| MD Grid, large | 1.494× | 1.334× | 1.317× to 1.509× | +12.0% | -1.4% to +13.7% |
| Radix Sort, large | 1.326× | 1.321× | 1.316× to 1.328× | +0.4% | -0.1% to +0.9% |
| Stencil 3D, large | 1.296× | 1.300× | 1.271× to 1.327× | -0.3% | -2.4% to +1.9% |
| MD KNN, small | 1.341× | 1.288× | 1.269× to 1.343× | +4.1% | -0.6% to +7.6% |
| SpMV CRS, stock | 1.269× | 1.269× | 1.212× to 1.360× | 0.0% | -9.4% to +10.2% |
| Backprop, small | 1.345× | 1.248× | 1.240× to 1.257× | +7.8% | +7.0% to +8.6% |
| Backprop, large | 1.317× | 1.242× | 1.240× to 1.246× | +6.0% | +5.7% to +6.2% |
| Stencil 3D, small | 1.158× | 1.237× | 1.135× to 1.290× | -6.4% | -12.2% to +1.1% |
| Backprop, stock | 1.326× | 1.223× | 1.220× to 1.226× | +8.5% | +8.3% to +8.7% |
| Radix Sort, stock | 1.215× | 1.214× | 1.205× to 1.232× | +0.1% | -1.8% to +1.3% |
| Merge Sort, small | 1.062× | 1.077× | 1.053× to 1.092× | -1.4% | -3.3% to +0.8% |
| MD KNN, stock | 1.074× | 1.065× | 1.037× to 1.091× | +0.8% | -1.8% to +4.6% |
| MD KNN, large | 0.895× | 0.887× ✓ | 0.869× to 0.902× | +0.9% | -1.0% to +3.3% |
| Needleman–Wunsch, stock | 0.882× | 0.875× ✓ | 0.866× to 0.890× | +0.8% | -1.1% to +2.0% |
| Merge Sort, stock | 0.810× | 0.805× ✓ | 0.795× to 0.815× | +0.7% | -0.6% to +2.3% |
| Needleman–Wunsch, large | 0.801× | 0.801× ✓ | 0.788× to 0.809× | 0.0% | -0.8% to +1.1% |
| Merge Sort, large | 0.772× | 0.769× ✓ | 0.767× to 0.773× | +0.4% | -0.1% to +0.9% |
| Stencil 3D, stock | 0.673× | 0.690× ✓ | 0.668× to 0.707× | -2.4% | -5.4% to +1.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.480× | 9.498× | 9.266× to 9.654× | -0.2% | -3.8% to +0.9% |
| AES | 8.969× | 8.968× | 8.225× to 9.828× | 0.0% | -3.3% to +3.9% |
| Viterbi | 8.385× | 8.396× | 8.111× to 8.525× | -0.1% | -0.6% to +0.4% |
| FFT Transpose | 6.554× | 6.644× | 6.494× to 6.804× | -1.3% | -2.5% to +0.9% |
| BFS Queue | 3.654× | 3.673× | 3.602× to 3.781× | -0.5% | -3.0% to +1.9% |
| BFS Bulk | 3.031× | 3.039× | 2.948× to 3.141× | -0.3% | -3.1% to +1.9% |
| GEMM Blocked | 2.966× | 2.968× | 2.918× to 3.003× | -0.1% | -1.9% to +1.2% |
| KMP | 2.314× | 2.287× | 2.182× to 2.329× | +1.2% | -0.5% to +2.2% |
| GEMM Cubic | 0.271× | 0.271× ✓ | 0.269× to 0.275× | 0.0% | -1.0% to +1.4% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 10.077× | 10.112× | 9.002× to 11.874× | -0.3% | -3.8% to +3.2% |
| FFT | 9.208× | 9.194× | 9.057× to 9.289× | +0.1% | -0.6% to +1.2% |
| Viterbi | 8.472× | 8.453× | 8.292× to 8.537× | +0.2% | -0.3% to +0.7% |
| FFT Transpose | 6.724× | 6.697× | 6.581× to 6.766× | +0.4% | -0.6% to +2.5% |
| BFS Queue | 3.417× | 3.389× | 3.299× to 3.569× | +0.8% | -2.2% to +3.0% |
| GEMM Blocked | 2.810× | 2.836× | 2.782× to 2.877× | -0.9% | -2.4% to +1.4% |
| BFS Bulk | 2.687× | 2.678× | 2.590× to 2.781× | +0.3% | -2.5% to +3.0% |
| KMP | 2.336× | 2.347× | 2.307× to 2.369× | -0.5% | -1.5% to +1.2% |
| GEMM Cubic | 0.266× | 0.266× ✓ | 0.263× to 0.270× | +0.3% | -1.2% to +1.5% |
