# MachSuite matched confidence intervals

Previous compiler `099c1ceb4c` and new compiler `95ee2f8f8c` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.285× → 1.270× | +1.2% | 1/10 | 1.426× → 1.462× | -2.5% | 0/10 |
| Stock | 1.133× → 1.132× | +0.1% | 4/10 | 1.146× → 1.172× | -2.2% | 5/10 |
| Large | 0.990× → 1.011× | -2.1% | 4/10 | 1.098× → 1.109× | -1.0% | 4/10 |
| Optimization | 1.130× → 1.133× | -0.3% | 9/30 | 1.215× → 1.238× | -1.9% | 9/30 |
| Holdout | 3.249× → 3.248× | 0.0% | 1/9 | 3.320× → 3.309× | +0.3% | 1/9 |
| All 39 | 1.442× → 1.445× | -0.2% | 10/39 | 1.532× → 1.554× | -1.4% | 10/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.959× | 2.911× | 2.692× to 3.167× | +1.7% | -4.6% to +9.1% |
| Stencil 2D, stock | 2.024× | 2.080× | 1.965× to 2.168× | -2.7% | -4.9% to 0.0% |
| MD Grid, small | 1.637× | 1.874× | 1.822× to 1.903× | -12.7% | -17.0% to -2.3% |
| SpMV CRS, stock | 1.405× | 1.559× | 1.346× to 1.755× | -9.9% | -17.8% to +5.6% |
| SpMV ELLPACK, small | 1.628× | 1.551× | 1.436× to 1.690× | +5.0% | -4.1% to +13.2% |
| MD KNN, small | 1.452× | 1.493× | 1.419× to 1.547× | -2.8% | -7.8% to +6.1% |
| Radix Sort, small | 1.507× | 1.492× | 1.468× to 1.515× | +1.0% | -1.8% to +3.0% |
| SpMV CRS, small | 1.501× | 1.444× | 1.365× to 1.583× | +3.9% | -3.6% to +9.8% |
| Stencil 2D, large | 1.348× | 1.352× | 1.321× to 1.386× | -0.2% | -2.5% to +3.6% |
| Radix Sort, large | 1.321× | 1.331× | 1.304× to 1.343× | -0.7% | -3.0% to +1.4% |
| SpMV ELLPACK, large | 1.227× | 1.257× | 1.199× to 1.366× | -2.4% | -10.1% to +4.6% |
| SpMV CRS, large | 1.081× | 1.252× | 1.043× to 1.343× | -13.7% | -27.1% to +4.8% |
| Stencil 3D, large | 1.246× | 1.249× | 1.222× to 1.301× | -0.2% | -4.0% to +4.0% |
| Needleman–Wunsch, small | 1.357× | 1.222× | 1.188× to 1.323× | +11.0% | -1.9% to +16.1% |
| Radix Sort, stock | 1.189× | 1.195× | 1.181× to 1.215× | -0.4% | -1.9% to +0.9% |
| Merge Sort, small | 1.182× | 1.156× | 1.138× to 1.185× | +2.3% | -1.5% to +4.4% |
| MD Grid, stock | 1.302× | 1.130× | 1.102× to 1.323× | +15.2% | -1.5% to +19.4% |
| MD Grid, large | 1.091× | 1.095× | 1.089× to 1.102× | -0.4% | -10.3% to +0.7% |
| Backprop, small | 1.032× | 1.035× | 1.027× to 1.043× | -0.4% | -1.2% to +0.5% |
| Backprop, stock | 0.997× | 0.996× | 0.992× to 1.000× | +0.1% | -0.4% to +0.4% |
| Backprop, large | 0.993× | 0.995× ✓ | 0.992× to 0.998× | -0.2% | -0.5% to +0.2% |
| Stencil 2D, small | 0.947× | 0.929× | 0.867× to 1.030× | +1.9% | -2.8% to +9.4% |
| Stencil 3D, small | 0.898× | 0.861× ✓ | 0.795× to 0.914× | +4.3% | -3.3% to +13.0% |
| MD KNN, large | 0.823× | 0.843× ✓ | 0.828× to 0.865× | -2.4% | -5.2% to +0.9% |
| Merge Sort, stock | 0.845× | 0.839× ✓ | 0.832× to 0.852× | +0.8% | -1.0% to +1.8% |
| MD KNN, stock | 0.799× | 0.797× ✓ | 0.763× to 0.826× | +0.3% | -4.3% to +5.6% |
| Merge Sort, large | 0.782× | 0.779× ✓ | 0.777× to 0.781× | +0.4% | 0.0% to +1.1% |
| Stencil 3D, stock | 0.733× | 0.743× ✓ | 0.711× to 0.765× | -1.3% | -5.4% to +3.1% |
| Needleman–Wunsch, stock | 0.541× | 0.549× ✓ | 0.534× to 0.557× | -1.5% | -3.6% to +1.5% |
| Needleman–Wunsch, large | 0.442× | 0.443× ✓ | 0.439× to 0.448× | -0.2% | -1.4% to +0.5% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.855× | 2.800× | 2.621× to 2.928× | +1.9% | -6.1% to +10.3% |
| Stencil 2D, stock | 2.368× | 2.480× | 2.378× to 2.596× | -4.5% | -8.0% to -0.7% |
| Stencil 2D, small | 2.326× | 2.380× | 2.215× to 2.586× | -2.3% | -7.9% to +4.8% |
| SpMV ELLPACK, large | 2.092× | 1.989× | 1.795× to 2.083× | +5.2% | -1.7% to +17.3% |
| SpMV ELLPACK, small | 1.809× | 1.844× | 1.724× to 1.930× | -1.9% | -10.0% to +9.8% |
| SpMV CRS, large | 1.490× | 1.804× | 1.455× to 1.973× | -17.4% | -29.8% to +7.8% |
| SpMV CRS, small | 1.516× | 1.584× | 1.452× to 1.750× | -4.2% | -15.2% to +3.3% |
| MD Grid, small | 1.429× | 1.569× | 1.372× to 1.637× | -8.9% | -19.5% to +7.7% |
| Needleman–Wunsch, small | 1.402× | 1.562× | 1.417× to 1.679× | -10.3% | -16.6% to +1.8% |
| Stencil 2D, large | 1.589× | 1.559× | 1.525× to 1.584× | +1.9% | -0.4% to +5.1% |
| Radix Sort, small | 1.476× | 1.454× | 1.436× to 1.483× | +1.5% | -1.4% to +4.2% |
| SpMV CRS, stock | 1.309× | 1.427× | 1.259× to 1.587× | -8.3% | -18.7% to +12.8% |
| Radix Sort, large | 1.326× | 1.321× | 1.310× to 1.328× | +0.4% | -0.1% to +1.2% |
| MD KNN, small | 1.263× | 1.301× | 1.237× to 1.346× | -2.9% | -6.2% to +1.8% |
| Stencil 3D, large | 1.262× | 1.271× | 1.216× to 1.295× | -0.7% | -3.3% to +3.4% |
| Stencil 3D, small | 1.308× | 1.257× | 1.127× to 1.325× | +4.1% | -3.1% to +16.5% |
| MD Grid, stock | 1.168× | 1.236× | 1.172× to 1.257× | -5.5% | -15.3% to +4.4% |
| Radix Sort, stock | 1.213× | 1.229× | 1.215× to 1.239× | -1.3% | -2.2% to +0.1% |
| MD Grid, large | 1.082× | 1.083× | 1.073× to 1.090× | -0.1% | -0.7% to +0.6% |
| Merge Sort, small | 1.088× | 1.076× | 1.059× to 1.103× | +1.1% | -2.2% to +4.4% |
| Backprop, small | 1.024× | 1.022× | 1.017× to 1.026× | +0.2% | -0.3% to +0.9% |
| Backprop, stock | 0.996× | 0.994× ✓ | 0.991× to 0.996× | +0.2% | -0.1% to +0.4% |
| Backprop, large | 0.992× | 0.993× ✓ | 0.991× to 0.995× | -0.1% | -0.3% to +0.1% |
| MD KNN, stock | 0.929× | 0.972× ✓ | 0.926× to 1.000× | -4.4% | -7.8% to +3.6% |
| Merge Sort, stock | 0.824× | 0.829× ✓ | 0.815× to 0.839× | -0.6% | -1.6% to +1.0% |
| MD KNN, large | 0.800× | 0.778× ✓ | 0.764× to 0.796× | +2.9% | -2.0% to +7.7% |
| Merge Sort, large | 0.773× | 0.773× ✓ | 0.770× to 0.777× | 0.0% | -0.6% to +0.7% |
| Stencil 3D, stock | 0.682× | 0.677× ✓ | 0.663× to 0.702× | +0.7% | -2.8% to +3.3% |
| Needleman–Wunsch, stock | 0.602× | 0.598× ✓ | 0.590× to 0.610× | +0.6% | -2.0% to +2.3% |
| Needleman–Wunsch, large | 0.461× | 0.462× ✓ | 0.455× to 0.470× | -0.3% | -2.0% to +1.2% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.686× | 11.993× | 11.177× to 12.668× | -2.6% | -4.7% to +3.0% |
| FFT | 9.247× | 9.142× | 8.977× to 9.417× | +1.2% | -0.6% to +2.4% |
| Viterbi | 8.263× | 8.286× | 8.141× to 8.526× | -0.3% | -0.6% to +0.2% |
| FFT Transpose | 6.850× | 6.823× | 6.675× to 6.933× | +0.4% | -1.0% to +2.2% |
| BFS Queue | 2.714× | 2.742× | 2.632× to 2.886× | -1.0% | -5.7% to +2.1% |
| BFS Bulk | 2.336× | 2.301× | 2.237× to 2.398× | +1.5% | -2.6% to +4.8% |
| GEMM Blocked | 2.226× | 2.210× | 2.174× to 2.244× | +0.7% | -0.6% to +1.9% |
| KMP | 1.713× | 1.708× | 1.318× to 1.756× | +0.3% | -3.0% to +1.5% |
| GEMM Cubic | 0.272× | 0.272× ✓ | 0.268× to 0.275× | +0.1% | -0.9% to +1.1% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.555× | 15.388× | 13.590× to 15.777× | +1.1% | -1.8% to +5.1% |
| FFT | 9.027× | 9.041× | 8.891× to 9.366× | -0.2% | -2.2% to +1.7% |
| Viterbi | 8.449× | 8.465× | 8.209× to 8.535× | -0.2% | -0.6% to +0.2% |
| FFT Transpose | 6.763× | 6.679× | 6.520× to 6.830× | +1.3% | -0.2% to +2.6% |
| BFS Queue | 2.798× | 2.802× | 2.662× to 3.015× | -0.2% | -7.1% to +6.9% |
| BFS Bulk | 2.233× | 2.185× | 2.086× to 2.310× | +2.2% | -3.7% to +8.9% |
| GEMM Blocked | 2.132× | 2.144× | 2.106× to 2.162× | -0.6% | -1.4% to +0.8% |
| KMP | 1.736× | 1.737× | 1.644× to 1.765× | -0.1% | -2.5% to +3.9% |
| GEMM Cubic | 0.264× | 0.265× ✓ | 0.263× to 0.266× | -0.4% | -1.4% to +0.9% |
