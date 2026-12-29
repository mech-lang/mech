# MachSuite matched confidence intervals

Previous compiler `3c59716bdd` and new compiler `61ee3e910e` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.329× → 1.315× | +1.0% | 1/10 | 1.472× → 1.443× | +2.0% | 0/10 |
| Stock | 1.160× → 1.153× | +0.6% | 4/10 | 1.151× → 1.148× | +0.2% | 4/10 |
| Large | 1.055× → 1.046× | +0.9% | 3/10 | 1.092× → 1.101× | -0.7% | 3/10 |
| Optimization | 1.176× → 1.166× | +0.8% | 8/30 | 1.228× → 1.222× | +0.5% | 7/30 |
| Holdout | 3.138× → 3.168× | -0.9% | 1/9 | 3.123× → 3.116× | +0.2% | 1/9 |
| All 39 | 1.475× → 1.469× | +0.4% | 9/39 | 1.523× → 1.516× | +0.4% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| MD Grid, small | 1.803× | 1.974× | 1.666× to 2.099× | -8.7% | -17.7% to +13.1% |
| Stencil 2D, stock | 1.950× | 1.926× | 1.707× to 2.039× | +1.3% | -1.8% to +4.8% |
| SpMV ELLPACK, stock | 1.846× | 1.812× | 1.712× to 1.914× | +1.9% | -2.8% to +5.3% |
| SpMV CRS, stock | 1.715× | 1.715× | 1.357× to 1.992× | 0.0% | -15.2% to +11.2% |
| SpMV CRS, small | 1.576× | 1.576× | 1.429× to 1.704× | 0.0% | -9.2% to +10.0% |
| SpMV ELLPACK, small | 1.558× | 1.558× | 1.465× to 1.656× | 0.0% | -7.1% to +3.9% |
| Radix Sort, small | 1.473× | 1.496× | 1.469× to 1.543× | -1.5% | -3.8% to +1.3% |
| MD KNN, small | 1.435× | 1.406× | 1.367× to 1.507× | +2.1% | -5.5% to +6.3% |
| Needleman–Wunsch, small | 1.561× | 1.394× | 1.321× to 1.485× | +12.0% | +3.2% to +18.7% |
| MD Grid, stock | 1.352× | 1.375× | 1.211× to 1.434× | -1.7% | -15.8% to +18.2% |
| Stencil 2D, large | 1.299× | 1.304× | 1.275× to 1.332× | -0.4% | -2.0% to +2.8% |
| Stencil 3D, large | 1.315× | 1.288× | 1.273× to 1.322× | +2.1% | -0.8% to +4.1% |
| Radix Sort, large | 1.320× | 1.285× | 1.275× to 1.301× | +2.7% | +0.8% to +4.3% |
| MD Grid, large | 1.194× | 1.183× | 1.098× to 1.224× | +0.9% | -3.3% to +7.8% |
| Radix Sort, stock | 1.187× | 1.182× | 1.168× to 1.205× | +0.4% | -1.4% to +1.9% |
| SpMV ELLPACK, large | 1.258× | 1.179× | 1.130× to 1.302× | +6.7% | -4.4% to +12.0% |
| Merge Sort, small | 1.131× | 1.143× | 1.120× to 1.183× | -1.1% | -4.2% to +1.4% |
| SpMV CRS, large | 1.157× | 1.142× | 1.078× to 1.191× | +1.3% | -2.6% to +6.8% |
| Stencil 2D, small | 1.086× | 1.096× | 1.009× to 1.135× | -0.8% | -6.9% to +8.3% |
| Backprop, small | 1.052× | 1.046× | 1.026× to 1.051× | +0.6% | 0.0% to +2.6% |
| Backprop, stock | 1.027× | 1.027× | 1.023× to 1.029× | +0.1% | -0.3% to +0.4% |
| Backprop, large | 1.027× | 1.026× | 1.025× to 1.027× | +0.1% | -0.2% to +0.4% |
| MD KNN, stock | 0.889× | 0.911× ✓ | 0.886× to 0.948× | -2.4% | -5.5% to +1.1% |
| Merge Sort, stock | 0.846× | 0.838× ✓ | 0.819× to 0.860× | +0.9% | -1.6% to +3.1% |
| Stencil 3D, small | 0.908× | 0.831× ✓ | 0.771× to 0.875× | +9.3% | +2.7% to +19.2% |
| MD KNN, large | 0.797× | 0.820× ✓ | 0.804× to 0.858× | -2.7% | -6.9% to +1.0% |
| Merge Sort, large | 0.776× | 0.774× ✓ | 0.772× to 0.794× | +0.3% | -0.4% to +1.1% |
| Stencil 3D, stock | 0.728× | 0.744× ✓ | 0.716× to 0.766× | -2.1% | -4.8% to +2.2% |
| Needleman–Wunsch, stock | 0.793× | 0.731× ✓ | 0.718× to 0.750× | +8.5% | +5.7% to +10.3% |
| Needleman–Wunsch, large | 0.688× | 0.703× ✓ | 0.691× to 0.716× | -2.1% | -3.8% to -1.3% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.492× | 2.484× | 2.363× to 2.577× | +0.3% | -4.4% to +4.3% |
| Stencil 2D, small | 2.333× | 2.417× | 2.263× to 2.764× | -3.4% | -11.8% to +4.6% |
| SpMV ELLPACK, stock | 2.000× | 2.011× | 1.810× to 2.378× | -0.5% | -17.3% to +27.2% |
| Needleman–Wunsch, small | 2.038× | 1.633× | 1.586× to 1.661× | +24.8% | +20.4% to +27.7% |
| MD Grid, small | 1.569× | 1.618× | 1.537× to 1.852× | -3.0% | -15.6% to +12.8% |
| SpMV ELLPACK, small | 1.660× | 1.607× | 1.475× to 1.731× | +3.3% | -1.0% to +11.1% |
| Stencil 2D, large | 1.555× | 1.544× | 1.502× to 1.576× | +0.7% | -1.2% to +2.4% |
| SpMV CRS, small | 1.528× | 1.492× | 1.429× to 1.692× | +2.4% | -6.9% to +7.6% |
| Radix Sort, small | 1.460× | 1.474× | 1.452× to 1.496× | -1.0% | -2.7% to +1.1% |
| SpMV CRS, large | 1.414× | 1.443× | 1.305× to 1.629× | -2.0% | -16.7% to +8.3% |
| SpMV ELLPACK, large | 1.381× | 1.417× | 1.368× to 1.506× | -2.5% | -8.1% to +2.1% |
| Radix Sort, large | 1.329× | 1.331× | 1.315× to 1.343× | -0.1% | -1.1% to +1.2% |
| Stencil 3D, large | 1.284× | 1.290× | 1.277× to 1.312× | -0.5% | -1.8% to +0.8% |
| MD KNN, small | 1.219× | 1.234× | 1.206× to 1.292× | -1.3% | -4.9% to +1.3% |
| SpMV CRS, stock | 1.194× | 1.223× | 1.157× to 1.326× | -2.4% | -7.6% to +5.9% |
| Radix Sort, stock | 1.220× | 1.216× | 1.199× to 1.242× | +0.3% | -1.4% to +1.8% |
| Stencil 3D, small | 1.233× | 1.205× | 1.096× to 1.250× | +2.3% | -3.3% to +9.7% |
| MD Grid, stock | 1.160× | 1.178× | 1.123× to 1.371× | -1.6% | -16.3% to +15.7% |
| MD Grid, large | 1.155× | 1.165× | 1.143× to 1.233× | -0.8% | -7.8% to +4.1% |
| Merge Sort, small | 1.093× | 1.109× | 1.070× to 1.147× | -1.4% | -5.6% to +1.7% |
| Backprop, small | 1.053× | 1.050× | 1.043× to 1.055× | +0.3% | -0.2% to +1.1% |
| Backprop, stock | 1.024× | 1.029× | 1.024× to 1.031× | -0.5% | -1.0% to +0.1% |
| Backprop, large | 1.024× | 1.024× | 1.022× to 1.026× | -0.1% | -0.2% to +0.2% |
| MD KNN, stock | 0.939× | 0.945× ✓ | 0.921× to 0.974× | -0.6% | -3.0% to +2.8% |
| Merge Sort, stock | 0.819× | 0.817× ✓ | 0.802× to 0.829× | +0.1% | -1.4% to +2.2% |
| Needleman–Wunsch, stock | 0.875× | 0.813× ✓ | 0.790× to 0.828× | +7.7% | +6.3% to +9.7% |
| Merge Sort, large | 0.770× | 0.772× ✓ | 0.768× to 0.784× | -0.2% | -0.7% to +0.4% |
| Needleman–Wunsch, large | 0.716× | 0.725× ✓ | 0.704× to 0.743× | -1.3% | -3.0% to +0.8% |
| MD KNN, large | 0.716× | 0.721× ✓ | 0.712× to 0.733× | -0.7% | -2.6% to +0.6% |
| Stencil 3D, stock | 0.702× | 0.704× ✓ | 0.682× to 0.714× | -0.2% | -3.3% to +3.5% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.210× | 9.270× | 9.139× to 9.466× | -0.6% | -2.3% to +1.4% |
| Viterbi | 8.446× | 8.495× | 8.348× to 8.649× | -0.6% | -1.9% to +0.8% |
| AES | 8.002× | 8.159× | 6.979× to 8.722× | -1.9% | -5.6% to +3.0% |
| FFT Transpose | 6.533× | 6.490× | 6.266× to 6.633× | +0.7% | -1.6% to +2.2% |
| BFS Queue | 2.845× | 2.822× | 2.712× to 3.145× | +0.8% | -11.5% to +6.6% |
| BFS Bulk | 2.344× | 2.479× | 2.282× to 2.558× | -5.4% | -8.6% to +3.2% |
| GEMM Blocked | 2.389× | 2.391× | 2.344× to 2.447× | -0.1% | -1.8% to +2.5% |
| KMP | 1.713× | 1.725× | 1.619× to 1.775× | -0.7% | -3.4% to +2.7% |
| GEMM Cubic | 0.266× | 0.267× ✓ | 0.264× to 0.275× | -0.4% | -1.9% to +1.9% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.330× | 9.294× | 8.925× to 9.531× | +0.4% | -1.7% to +2.3% |
| AES | 8.840× | 8.903× | 7.945× to 9.400× | -0.7% | -2.8% to +5.6% |
| Viterbi | 8.443× | 8.488× | 8.346× to 8.581× | -0.5% | -1.6% to +0.9% |
| FFT Transpose | 6.239× | 6.249× | 6.057× to 6.500× | -0.2% | -2.8% to +4.6% |
| BFS Queue | 2.653× | 2.626× | 2.472× to 2.830× | +1.0% | -6.2% to +9.2% |
| GEMM Blocked | 2.289× | 2.287× | 2.251× to 2.330× | +0.1% | -2.3% to +2.4% |
| BFS Bulk | 2.298× | 2.250× | 2.177× to 2.331× | +2.1% | -1.6% to +5.9% |
| KMP | 1.735× | 1.731× | 1.676× to 1.773× | +0.3% | -1.0% to +4.2% |
| GEMM Cubic | 0.268× | 0.270× ✓ | 0.258× to 0.274× | -0.7% | -2.3% to +1.2% |
