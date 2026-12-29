# MachSuite matched confidence intervals

Previous compiler `ceaae4b4a4` and new compiler `117add23f5` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.561× → 1.561× | 0.0% | 1/10 | 1.719× → 1.741× | -1.3% | 0/10 |
| Stock | 1.429× → 1.410× | +1.3% | 2/10 | 1.487× → 1.521× | -2.2% | 2/10 |
| Large | 1.348× → 1.369× | -1.5% | 1/10 | 1.463× → 1.416× | +3.3% | 1/10 |
| Optimization | 1.443× → 1.444× | -0.1% | 4/30 | 1.552× → 1.554× | -0.1% | 3/30 |
| Holdout | 3.551× → 3.546× | +0.1% | 1/9 | 3.565× → 3.554× | +0.3% | 1/9 |
| All 39 | 1.777× → 1.777× | 0.0% | 5/39 | 1.880× → 1.880× | 0.0% | 4/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.436× | 2.378× | 2.288× to 2.461× | +2.4% | -1.1% to +5.0% |
| MD Grid, small | 2.127× | 2.083× | 2.014× to 2.181× | +2.1% | -3.1% to +6.1% |
| Radix Sort, small | 2.008× | 2.052× | 2.020× to 2.078× | -2.1% | -3.1% to -0.1% |
| Merge Sort, small | 1.994× | 2.000× | 1.955× to 2.024× | -0.3% | -1.6% to +1.8% |
| Radix Sort, large | 1.830× | 1.831× | 1.821× to 1.844× | -0.1% | -0.4% to +0.6% |
| MD KNN, small | 1.738× | 1.746× | 1.674× to 1.799× | -0.4% | -3.7% to +3.0% |
| SpMV CRS, small | 1.655× | 1.733× | 1.576× to 1.836× | -4.5% | -9.5% to +2.7% |
| MD Grid, stock | 1.848× | 1.700× | 1.655× to 1.813× | +8.7% | +1.0% to +12.9% |
| Radix Sort, stock | 1.692× | 1.692× | 1.680× to 1.707× | 0.0% | -0.8% to +0.9% |
| Backprop, small | 1.655× | 1.663× | 1.654× to 1.671× | -0.5% | -1.1% to +0.8% |
| Backprop, stock | 1.647× | 1.643× | 1.639× to 1.647× | +0.2% | 0.0% to +0.4% |
| Backprop, large | 1.636× | 1.635× | 1.634× to 1.638× | 0.0% | -0.2% to +0.2% |
| SpMV CRS, stock | 1.619× | 1.635× | 1.526× to 1.706× | -1.0% | -5.8% to +8.3% |
| Merge Sort, stock | 1.610× | 1.610× | 1.597× to 1.628× | 0.0% | -0.5% to +0.5% |
| MD Grid, large | 1.607× | 1.558× | 1.526× to 1.666× | +3.2% | -5.5% to +9.3% |
| SpMV ELLPACK, stock | 1.578× | 1.552× | 1.454× to 1.664× | +1.7% | -4.2% to +7.6% |
| SpMV ELLPACK, small | 1.585× | 1.528× | 1.406× to 1.587× | +3.7% | -0.9% to +11.8% |
| Merge Sort, large | 1.502× | 1.503× | 1.500× to 1.506× | -0.1% | -0.2% to +0.1% |
| SpMV ELLPACK, large | 1.343× | 1.458× | 1.309× to 1.550× | -7.9% | -12.5% to +1.2% |
| SpMV CRS, large | 1.286× | 1.437× | 1.239× to 1.716× | -10.5% | -28.6% to +33.1% |
| Stencil 2D, large | 1.386× | 1.407× | 1.389× to 1.441× | -1.5% | -3.4% to +1.0% |
| Needleman–Wunsch, small | 1.395× | 1.381× | 1.343× to 1.413× | +1.0% | -1.2% to +4.5% |
| Stencil 3D, large | 1.326× | 1.319× | 1.293× to 1.342× | +0.5% | -1.4% to +7.2% |
| MD KNN, large | 1.222× | 1.211× | 1.196× to 1.254× | +0.9% | -2.6% to +4.1% |
| MD KNN, stock | 1.179× | 1.174× | 1.151× to 1.201× | +0.4% | -1.8% to +3.7% |
| Stencil 2D, small | 1.037× | 1.038× | 0.973× to 1.094× | 0.0% | -7.8% to +3.8% |
| Stencil 3D, small | 0.924× | 0.909× ✓ | 0.870× to 0.969× | +1.6% | -5.6% to +6.8% |
| Needleman–Wunsch, stock | 0.798× | 0.797× ✓ | 0.784× to 0.810× | +0.2% | -0.9% to +1.6% |
| Stencil 3D, stock | 0.731× | 0.725× ✓ | 0.705× to 0.749× | +0.9% | -2.6% to +3.9% |
| Needleman–Wunsch, large | 0.707× | 0.701× ✓ | 0.694× to 0.708× | +0.9% | -0.1% to +1.6% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.010× | 2.832× | 2.608× to 3.000× | -29.0% | -34.0% to -16.4% |
| Stencil 2D, stock | 2.856× | 2.780× | 2.664× to 2.879× | +2.7% | -2.1% to +5.2% |
| Stencil 2D, small | 2.315× | 2.316× | 2.101× to 2.587× | 0.0% | -8.7% to +9.5% |
| MD Grid, small | 2.006× | 2.132× | 2.019× to 2.262× | -5.9% | -11.6% to +2.0% |
| Radix Sort, small | 2.020× | 2.036× | 2.000× to 2.077× | -0.7% | -2.6% to +0.8% |
| Merge Sort, small | 1.905× | 1.899× | 1.884× to 1.926× | +0.3% | -1.4% to +1.6% |
| Radix Sort, large | 1.856× | 1.857× | 1.850× to 1.873× | -0.1% | -0.5% to +0.9% |
| Radix Sort, stock | 1.781× | 1.767× | 1.748× to 1.779× | +0.8% | -0.6% to +1.7% |
| Needleman–Wunsch, small | 1.748× | 1.748× | 1.700× to 1.841× | 0.0% | -5.0% to +4.2% |
| SpMV CRS, large | 1.690× | 1.683× | 1.604× to 2.225× | +0.4% | -24.5% to +30.5% |
| Backprop, small | 1.655× | 1.671× | 1.661× to 1.673× | -1.0% | -1.6% to +0.2% |
| MD Grid, large | 1.666× | 1.658× | 1.534× to 1.668× | +0.5% | -2.6% to +8.7% |
| Backprop, stock | 1.644× | 1.642× | 1.641× to 1.647× | +0.1% | -0.1% to +0.3% |
| Backprop, large | 1.635× | 1.634× | 1.632× to 1.637× | 0.0% | -0.1% to +0.2% |
| MD Grid, stock | 1.671× | 1.633× | 1.605× to 1.701× | +2.3% | -2.1% to +10.6% |
| SpMV ELLPACK, small | 1.625× | 1.624× | 1.474× to 1.723× | 0.0% | -7.5% to +12.8% |
| Stencil 2D, large | 1.596× | 1.598× | 1.583× to 1.628× | -0.1% | -1.3% to +1.5% |
| Merge Sort, stock | 1.589× | 1.596× | 1.577× to 1.606× | -0.4% | -1.0% to +0.3% |
| MD KNN, small | 1.545× | 1.561× | 1.515× to 1.618× | -1.0% | -5.3% to +4.5% |
| SpMV ELLPACK, large | 2.049× | 1.521× | 1.458× to 1.575× | +34.7% | +29.1% to +43.5% |
| Merge Sort, large | 1.499× | 1.497× | 1.496× to 1.499× | +0.1% | -0.1% to +0.2% |
| SpMV CRS, small | 1.465× | 1.447× | 1.403× to 1.607× | +1.3% | -7.0% to +7.5% |
| MD KNN, stock | 1.347× | 1.378× | 1.323× to 1.575× | -2.2% | -15.1% to +14.7% |
| SpMV CRS, stock | 1.461× | 1.353× | 1.298× to 1.420× | +8.0% | 0.0% to +26.1% |
| Stencil 3D, large | 1.299× | 1.293× | 1.278× to 1.320× | +0.5% | -1.6% to +2.0% |
| Stencil 3D, small | 1.184× | 1.250× | 1.154× to 1.351× | -5.3% | -11.8% to +6.7% |
| MD KNN, large | 1.135× | 1.124× | 1.112× to 1.147× | +1.0% | -1.9% to +2.9% |
| Needleman–Wunsch, stock | 0.882× | 0.885× ✓ | 0.876× to 0.898× | -0.2% | -1.1% to +0.8% |
| Needleman–Wunsch, large | 0.728× | 0.725× ✓ | 0.716× to 0.732× | +0.4% | -0.3% to +1.4% |
| Stencil 3D, stock | 0.681× | 0.674× ✓ | 0.668× to 0.689× | +1.0% | -2.0% to +3.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.374× | 9.395× | 9.108× to 9.539× | -0.2% | -1.6% to +2.6% |
| Viterbi | 8.664× | 8.661× | 8.434× to 8.708× | 0.0% | -0.2% to +0.2% |
| AES | 8.445× | 8.500× | 7.644× to 8.881× | -0.6% | -3.9% to +4.0% |
| FFT Transpose | 6.468× | 6.405× | 6.321× to 6.504× | +1.0% | -1.0% to +2.5% |
| BFS Queue | 3.627× | 3.668× | 3.573× to 3.822× | -1.1% | -4.5% to +1.7% |
| BFS Bulk | 3.118× | 3.083× | 2.965× to 3.173× | +1.1% | -1.7% to +4.2% |
| GEMM Blocked | 2.896× | 2.883× | 2.831× to 2.921× | +0.5% | -0.6% to +2.1% |
| KMP | 2.264× | 2.264× | 2.174× to 2.300× | 0.0% | -2.7% to +2.6% |
| GEMM Cubic | 0.273× | 0.271× ✓ | 0.267× to 0.274× | +0.5% | -0.7% to +1.5% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 10.531× | 10.686× | 9.863× to 11.292× | -1.5% | -5.6% to +0.7% |
| FFT | 9.413× | 9.462× | 9.201× to 9.577× | -0.5% | -2.0% to +0.7% |
| Viterbi | 8.546× | 8.551× | 8.374× to 8.751× | -0.1% | -0.3% to +0.2% |
| FFT Transpose | 6.440× | 6.460× | 6.281× to 6.544× | -0.3% | -1.2% to +1.1% |
| BFS Queue | 3.762× | 3.553× | 3.432× to 3.731× | +5.9% | 0.0% to +9.3% |
| GEMM Blocked | 2.777× | 2.767× | 2.704× to 2.785× | +0.4% | -0.4% to +1.7% |
| BFS Bulk | 2.728× | 2.763× | 2.703× to 2.824× | -1.3% | -3.9% to +1.9% |
| KMP | 2.237× | 2.243× | 2.152× to 2.305× | -0.3% | -2.0% to +2.0% |
| GEMM Cubic | 0.268× | 0.266× ✓ | 0.263× to 0.269× | +0.7% | -1.3% to +2.4% |
