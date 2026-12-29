# MachSuite matched confidence intervals

Previous compiler `4b8e69b7b4` and new compiler `e9f3c44efe` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.359× → 1.386× | -1.9% | 1/10 | 1.502× → 1.525× | -1.5% | 0/10 |
| Stock | 1.244× → 1.220× | +2.0% | 3/10 | 1.216× → 1.225× | -0.7% | 3/10 |
| Large | 1.148× → 1.182× | -2.9% | 3/10 | 1.219× → 1.195× | +2.0% | 3/10 |
| Optimization | 1.247× → 1.260× | -1.0% | 7/30 | 1.306× → 1.307× | -0.1% | 6/30 |
| Holdout | 3.466× → 3.473× | -0.2% | 1/9 | 3.485× → 3.479× | +0.2% | 1/9 |
| All 39 | 1.579× → 1.592× | -0.8% | 8/39 | 1.638× → 1.638× | 0.0% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, large | 1.467× | 2.005× | 1.830× to 2.123× | -26.8% | -30.9% to -19.4% |
| Stencil 2D, stock | 2.000× | 2.000× | 1.881× to 2.057× | 0.0% | -2.9% to +3.2% |
| MD Grid, small | 1.876× | 1.956× | 1.863× to 2.120× | -4.1% | -12.3% to +6.7% |
| SpMV CRS, stock | 1.794× | 1.885× | 1.680× to 2.210× | -4.8% | -18.0% to +12.0% |
| SpMV ELLPACK, small | 1.433× | 1.609× | 1.500× to 1.824× | -10.9% | -17.5% to -0.9% |
| SpMV ELLPACK, stock | 1.850× | 1.584× | 1.483× to 1.715× | +16.8% | +7.7% to +24.2% |
| MD KNN, small | 1.531× | 1.552× | 1.507× to 1.659× | -1.4% | -8.0% to +3.2% |
| MD Grid, large | 1.525× | 1.515× | 1.343× to 1.536× | +0.7% | -4.7% to +13.7% |
| Needleman–Wunsch, small | 1.587× | 1.494× | 1.421× to 1.602× | +6.2% | -2.7% to +11.0% |
| Radix Sort, small | 1.475× | 1.480× | 1.445× to 1.503× | -0.3% | -2.1% to +3.1% |
| SpMV CRS, small | 1.514× | 1.456× | 1.370× to 1.558× | +3.9% | -6.6% to +9.8% |
| Backprop, small | 1.443× | 1.449× | 1.441× to 1.458× | -0.4% | -1.1% to +0.4% |
| MD Grid, stock | 1.534× | 1.443× | 1.423× to 1.509× | +6.3% | -1.4% to +15.3% |
| Backprop, stock | 1.417× | 1.418× | 1.415× to 1.423× | -0.1% | -0.4% to +0.2% |
| Backprop, large | 1.408× | 1.408× | 1.407× to 1.410× | 0.0% | -0.1% to +0.3% |
| Radix Sort, large | 1.290× | 1.301× | 1.289× to 1.320× | -0.8% | -2.6% to +1.1% |
| Stencil 3D, large | 1.305× | 1.296× | 1.278× to 1.320× | +0.7% | -1.5% to +3.3% |
| Stencil 2D, large | 1.294× | 1.283× | 1.253× to 1.312× | +0.9% | -1.1% to +3.0% |
| Radix Sort, stock | 1.181× | 1.182× | 1.163× to 1.202× | -0.1% | -1.7% to +1.6% |
| SpMV CRS, large | 1.165× | 1.150× | 1.062× to 1.259× | +1.3% | -8.1% to +10.7% |
| Merge Sort, small | 1.145× | 1.148× | 1.118× to 1.186× | -0.3% | -4.8% to +3.4% |
| Stencil 2D, small | 1.047× | 1.076× | 0.963× to 1.134× | -2.6% | -8.3% to +9.8% |
| MD KNN, stock | 1.067× | 1.045× | 1.000× to 1.083× | +2.1% | -1.1% to +6.7% |
| Stencil 3D, small | 0.853× | 0.927× ✓ | 0.878× to 0.956× | -7.9% | -12.5% to -3.2% |
| MD KNN, large | 0.915× | 0.924× ✓ | 0.901× to 0.949× | -1.0% | -3.9% to +2.3% |
| Merge Sort, stock | 0.828× | 0.830× ✓ | 0.822× to 0.840× | -0.2% | -1.6% to +0.9% |
| Needleman–Wunsch, stock | 0.798× | 0.787× ✓ | 0.778× to 0.796× | +1.3% | +0.1% to +3.0% |
| Merge Sort, large | 0.779× | 0.778× ✓ | 0.774× to 0.781× | +0.2% | -0.5% to +0.7% |
| Stencil 3D, stock | 0.739× | 0.739× ✓ | 0.729× to 0.759× | 0.0% | -3.8% to +3.2% |
| Needleman–Wunsch, large | 0.696× | 0.698× ✓ | 0.689× to 0.705× | -0.4% | -0.9% to +0.4% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.361× | 2.402× | 2.299× to 2.526× | -1.7% | -5.0% to +2.1% |
| Stencil 2D, small | 2.210× | 2.262× | 1.977× to 2.529× | -2.3% | -6.8% to +6.2% |
| SpMV ELLPACK, stock | 1.840× | 1.880× | 1.784× to 2.001× | -2.1% | -7.3% to +1.6% |
| MD Grid, small | 1.876× | 1.879× | 1.842× to 1.978× | -0.1% | -6.0% to +5.8% |
| Needleman–Wunsch, small | 1.756× | 1.728× | 1.685× to 1.820× | +1.6% | -3.4% to +4.0% |
| SpMV CRS, small | 1.546× | 1.619× | 1.500× to 1.827× | -4.5% | -14.6% to +3.5% |
| SpMV ELLPACK, small | 1.467× | 1.584× | 1.470× to 1.714× | -7.4% | -12.8% to -1.0% |
| Stencil 2D, large | 1.547× | 1.545× | 1.521× to 1.572× | +0.1% | -1.5% to +1.2% |
| MD Grid, large | 1.511× | 1.516× | 1.496× to 1.530× | -0.3% | -7.2% to +0.9% |
| Radix Sort, small | 1.436× | 1.453× | 1.418× to 1.475× | -1.2% | -2.9% to +2.0% |
| MD Grid, stock | 1.435× | 1.450× | 1.398× to 1.646× | -1.0% | -13.8% to +14.8% |
| Backprop, small | 1.434× | 1.445× | 1.437× to 1.458× | -0.7% | -1.7% to +0.3% |
| SpMV CRS, large | 1.391× | 1.433× | 1.347× to 1.625× | -2.9% | -13.7% to +3.6% |
| Backprop, stock | 1.416× | 1.413× | 1.410× to 1.418× | +0.2% | -0.2% to +0.4% |
| Backprop, large | 1.407× | 1.406× | 1.405× to 1.410× | 0.0% | -0.3% to +0.2% |
| MD KNN, small | 1.379× | 1.364× | 1.298× to 1.418× | +1.1% | -1.6% to +4.6% |
| Radix Sort, large | 1.330× | 1.329× | 1.321× to 1.334× | +0.1% | -0.6% to +0.5% |
| SpMV ELLPACK, large | 1.685× | 1.327× | 1.245× to 1.391× | +26.9% | +12.4% to +40.8% |
| Stencil 3D, large | 1.280× | 1.288× | 1.275× to 1.323× | -0.7% | -2.7% to +1.1% |
| SpMV CRS, stock | 1.243× | 1.243× | 1.183× to 1.314× | 0.0% | -6.1% to +5.6% |
| Radix Sort, stock | 1.225× | 1.232× | 1.209× to 1.245× | -0.6% | -2.1% to +1.7% |
| Stencil 3D, small | 1.175× | 1.175× | 1.108× to 1.234× | 0.0% | -6.4% to +4.5% |
| Merge Sort, small | 1.062× | 1.077× | 1.050× to 1.093× | -1.4% | -3.0% to +1.4% |
| MD KNN, stock | 1.068× | 1.059× | 1.033× to 1.094× | +0.8% | -3.4% to +2.7% |
| MD KNN, large | 0.893× | 0.908× ✓ | 0.897× to 0.917× | -1.6% | -2.9% to +0.1% |
| Needleman–Wunsch, stock | 0.881× | 0.884× ✓ | 0.872× to 0.900× | -0.3% | -2.0% to +1.8% |
| Merge Sort, stock | 0.810× | 0.815× ✓ | 0.806× to 0.824× | -0.5% | -2.0% to +0.6% |
| Needleman–Wunsch, large | 0.799× | 0.794× ✓ | 0.787× to 0.801× | +0.6% | -0.1% to +1.2% |
| Merge Sort, large | 0.773× | 0.770× ✓ | 0.769× to 0.773× | +0.4% | 0.0% to +0.9% |
| Stencil 3D, stock | 0.690× | 0.701× ✓ | 0.668× to 0.726× | -1.7% | -5.3% to +3.9% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.374× | 9.480× | 9.258× to 9.619× | -1.1% | -2.8% to +1.1% |
| Viterbi | 8.178× | 8.174× | 8.133× to 8.347× | +0.1% | -0.5% to +0.6% |
| AES | 7.733× | 7.587× | 6.952× to 8.440× | +1.9% | -2.4% to +6.2% |
| FFT Transpose | 6.371× | 6.381× | 6.221× to 6.535× | -0.1% | -2.1% to +1.8% |
| BFS Queue | 3.469× | 3.523× | 3.411× to 3.702× | -1.5% | -4.5% to +2.1% |
| BFS Bulk | 3.039× | 3.000× | 2.912× to 3.164× | +1.3% | -3.1% to +3.6% |
| GEMM Blocked | 2.932× | 2.956× | 2.923× to 2.990× | -0.8% | -2.3% to +0.8% |
| KMP | 2.282× | 2.310× | 2.242× to 2.340× | -1.2% | -2.6% to +0.8% |
| GEMM Cubic | 0.271× | 0.272× ✓ | 0.269× to 0.276× | -0.2% | -1.7% to +1.9% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.534× | 9.467× | 8.808× to 10.878× | +0.7% | -3.1% to +4.3% |
| FFT | 9.279× | 9.372× | 9.125× to 9.690× | -1.0% | -3.0% to +0.9% |
| Viterbi | 8.454× | 8.450× | 8.252× to 8.543× | 0.0% | -0.2% to +0.6% |
| FFT Transpose | 6.254× | 6.282× | 6.082× to 6.453× | -0.5% | -2.2% to +1.0% |
| BFS Queue | 3.403× | 3.407× | 3.306× to 3.549× | -0.1% | -3.0% to +2.4% |
| GEMM Blocked | 2.825× | 2.783× | 2.753× to 2.841× | +1.5% | -0.4% to +2.4% |
| BFS Bulk | 2.698× | 2.724× | 2.621× to 2.815× | -1.0% | -4.6% to +2.3% |
| KMP | 2.307× | 2.306× | 2.243× to 2.355× | 0.0% | -1.5% to +1.1% |
| GEMM Cubic | 0.271× | 0.266× ✓ | 0.263× to 0.273× | +1.9% | -1.1% to +2.9% |
