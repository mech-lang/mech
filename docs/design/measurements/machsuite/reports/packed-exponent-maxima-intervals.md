# MachSuite matched confidence intervals

Previous compiler `679bb88a76` and new compiler `406cc3d11a` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.329× → 1.343× | -1.1% | 1/10 | 1.485× → 1.466× | +1.3% | 0/10 |
| Stock | 1.183× → 1.208× | -2.1% | 4/10 | 1.223× → 1.233× | -0.8% | 4/10 |
| Large | 1.126× → 1.085× | +3.8% | 3/10 | 1.134× → 1.143× | -0.8% | 3/10 |
| Optimization | 1.210× → 1.207× | +0.2% | 8/30 | 1.272× → 1.274× | -0.1% | 7/30 |
| Holdout | 3.128× → 3.120× | +0.2% | 1/9 | 3.103× → 3.077× | +0.8% | 1/9 |
| All 39 | 1.506× → 1.503× | +0.2% | 9/39 | 1.563× → 1.561× | +0.1% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.050× | 2.380× | 2.051× to 2.727× | -13.9% | -32.1% to +18.4% |
| Stencil 2D, stock | 1.964× | 1.982× | 1.552× to 2.049× | -0.9% | -4.4% to +1.9% |
| SpMV CRS, stock | 1.682× | 1.734× | 1.594× to 1.991× | -3.0% | -13.5% to +17.3% |
| SpMV ELLPACK, small | 1.618× | 1.684× | 1.525× to 1.797× | -3.9% | -12.1% to +2.5% |
| MD Grid, small | 1.693× | 1.679× | 1.610× to 1.967× | +0.8% | -14.3% to +6.4% |
| SpMV CRS, small | 1.696× | 1.665× | 1.544× to 1.734× | +1.9% | -5.4% to +12.9% |
| Needleman–Wunsch, small | 1.551× | 1.604× | 1.448× to 1.659× | -3.3% | -10.5% to +6.6% |
| Radix Sort, small | 1.473× | 1.495× | 1.472× to 1.507× | -1.5% | -2.9% to +0.9% |
| MD Grid, stock | 1.514× | 1.459× | 1.288× to 1.512× | +3.8% | -3.8% to +19.6% |
| MD KNN, small | 1.411× | 1.418× | 1.369× to 1.521× | -0.5% | -9.2% to +2.0% |
| MD Grid, large | 1.414× | 1.408× | 1.355× to 1.426× | +0.5% | -7.6% to +5.6% |
| Stencil 2D, large | 1.315× | 1.320× | 1.289× to 1.362× | -0.4% | -4.7% to +2.9% |
| Stencil 3D, large | 1.337× | 1.301× | 1.276× to 1.324× | +2.7% | -0.6% to +6.6% |
| Radix Sort, large | 1.315× | 1.299× | 1.286× to 1.314× | +1.2% | -0.6% to +3.2% |
| SpMV CRS, large | 1.230× | 1.244× | 1.089× to 1.433× | -1.1% | -16.0% to +24.8% |
| SpMV ELLPACK, large | 1.337× | 1.227× | 1.167× to 1.340× | +9.0% | -4.1% to +14.5% |
| Radix Sort, stock | 1.173× | 1.172× | 1.154× to 1.203× | +0.1% | -2.5% to +1.5% |
| Merge Sort, small | 1.162× | 1.144× | 1.118× to 1.173× | +1.5% | -1.8% to +6.0% |
| Backprop, small | 1.109× | 1.106× | 1.096× to 1.120× | +0.3% | -1.1% to +1.6% |
| Stencil 2D, small | 1.074× | 1.101× | 1.034× to 1.169× | -2.5% | -8.7% to +5.5% |
| Backprop, stock | 1.054× | 1.050× | 1.047× to 1.063× | +0.4% | -0.9% to +0.6% |
| Backprop, large | 1.345× | 1.046× | 1.044× to 1.053× | +28.6% | +0.4% to +29.3% |
| MD KNN, stock | 0.875× | 0.922× ✓ | 0.889× to 0.969× | -5.1% | -10.0% to -1.1% |
| Stencil 3D, small | 0.826× | 0.855× ✓ | 0.814× to 0.926× | -3.4% | -11.1% to +6.9% |
| MD KNN, large | 0.849× | 0.842× ✓ | 0.831× to 0.857× | +0.8% | -2.0% to +3.5% |
| Merge Sort, stock | 0.830× | 0.832× ✓ | 0.820× to 0.847× | -0.3% | -2.0% to +1.4% |
| Needleman–Wunsch, stock | 0.780× | 0.789× ✓ | 0.779× to 0.802× | -1.1% | -2.6% to +1.2% |
| Merge Sort, large | 0.783× | 0.779× ✓ | 0.777× to 0.783× | +0.4% | -0.3% to +0.8% |
| Stencil 3D, stock | 0.747× | 0.746× ✓ | 0.724× to 0.796× | +0.2% | -6.3% to +4.4% |
| Needleman–Wunsch, large | 0.683× | 0.687× ✓ | 0.682× to 0.698× | -0.6% | -1.9% to 0.0% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.858× | 2.858× | 2.655× to 3.047× | 0.0% | -7.1% to +7.2% |
| Stencil 2D, small | 2.291× | 2.345× | 2.139× to 2.646× | -2.3% | -7.5% to +9.7% |
| Stencil 2D, stock | 2.374× | 2.341× | 2.244× to 2.444× | +1.4% | -4.0% to +5.0% |
| MD Grid, small | 1.717× | 1.887× | 1.665× to 2.036× | -9.0% | -16.9% to +9.6% |
| Needleman–Wunsch, small | 1.741× | 1.726× | 1.680× to 1.772× | +0.9% | -1.6% to +3.2% |
| SpMV ELLPACK, small | 1.566× | 1.617× | 1.508× to 1.793× | -3.1% | -12.3% to +8.3% |
| Stencil 2D, large | 1.549× | 1.530× | 1.512× to 1.579× | +1.2% | -1.1% to +4.1% |
| SpMV CRS, small | 1.567× | 1.516× | 1.427× to 1.690× | +3.3% | -7.3% to +11.2% |
| SpMV ELLPACK, large | 1.452× | 1.488× | 1.385× to 1.608× | -2.4% | -10.6% to +6.7% |
| MD Grid, stock | 1.412× | 1.481× | 1.347× to 1.519× | -4.6% | -15.9% to +4.6% |
| SpMV CRS, large | 1.383× | 1.459× | 1.329× to 1.631× | -5.2% | -16.5% to +10.2% |
| Radix Sort, small | 1.446× | 1.434× | 1.403× to 1.490× | +0.8% | -3.2% to +3.8% |
| MD Grid, large | 1.392× | 1.409× | 1.380× to 1.427× | -1.2% | -4.2% to +1.1% |
| Radix Sort, large | 1.321× | 1.319× | 1.311× to 1.325× | +0.2% | -0.4% to +0.8% |
| Stencil 3D, large | 1.286× | 1.308× | 1.275× to 1.331× | -1.7% | -3.0% to +1.3% |
| SpMV CRS, stock | 1.265× | 1.294× | 1.226× to 1.412× | -2.3% | -12.1% to +6.0% |
| MD KNN, small | 1.243× | 1.280× | 1.189× to 1.333× | -2.9% | -8.0% to +3.2% |
| Radix Sort, stock | 1.232× | 1.216× | 1.203× to 1.243× | +1.3% | -1.0% to +2.6% |
| Stencil 3D, small | 1.180× | 1.166× | 1.100× to 1.243× | +1.1% | -4.1% to +9.2% |
| Backprop, small | 1.377× | 1.087× | 1.070× to 1.097× | +26.7% | +14.2% to +28.9% |
| Backprop, stock | 1.055× | 1.061× | 1.051× to 1.102× | -0.6% | -4.2% to +0.4% |
| Merge Sort, small | 1.065× | 1.053× | 1.035× to 1.083× | +1.1% | -1.3% to +4.5% |
| Backprop, large | 1.043× | 1.048× | 1.045× to 1.054× | -0.4% | -1.1% to 0.0% |
| MD KNN, stock | 0.944× | 0.964× ✓ | 0.930× to 0.980× | -2.0% | -4.0% to +1.2% |
| Needleman–Wunsch, stock | 0.887× | 0.882× ✓ | 0.867× to 0.894× | +0.6% | -0.9% to +2.0% |
| Merge Sort, stock | 0.818× | 0.811× ✓ | 0.803× to 0.824× | +0.9% | -0.7% to +3.3% |
| Needleman–Wunsch, large | 0.792× | 0.792× ✓ | 0.786× to 0.810× | 0.0% | -1.2% to +0.7% |
| Merge Sort, large | 0.773× | 0.773× ✓ | 0.770× to 0.778× | 0.0% | -0.6% to +0.4% |
| MD KNN, large | 0.745× | 0.736× ✓ | 0.731× to 0.746× | +1.2% | -0.8% to +3.2% |
| Stencil 3D, stock | 0.696× | 0.713× ✓ | 0.692× to 0.728× | -2.4% | -4.7% to +0.7% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.282× | 9.229× | 9.066× to 9.450× | +0.6% | -1.1% to +1.5% |
| Viterbi | 8.141× | 8.142× | 8.099× to 8.265× | 0.0% | -0.4% to +0.5% |
| AES | 7.499× | 7.738× | 6.458× to 8.549× | -3.1% | -6.4% to -0.3% |
| FFT Transpose | 6.390× | 6.349× | 6.230× to 6.479× | +0.6% | -1.6% to +2.0% |
| BFS Queue | 2.924× | 2.834× | 2.693× to 3.018× | +3.2% | -3.6% to +11.3% |
| GEMM Blocked | 2.407× | 2.416× | 2.375× to 2.444× | -0.4% | -1.8% to +0.6% |
| BFS Bulk | 2.338× | 2.325× | 2.258× to 2.410× | +0.5% | -2.9% to +3.6% |
| KMP | 1.756× | 1.752× | 1.658× to 1.783× | +0.2% | -1.6% to +1.5% |
| GEMM Cubic | 0.274× | 0.272× ✓ | 0.270× to 0.279× | +0.6% | -1.1% to +1.9% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.101× | 9.115× | 8.990× to 9.232× | -0.1% | -1.2% to +0.5% |
| AES | 9.340× | 8.808× | 7.423× to 9.600× | +6.0% | +1.4% to +12.1% |
| Viterbi | 8.252× | 8.259× | 8.172× to 8.480× | -0.1% | -0.5% to +0.4% |
| FFT Transpose | 6.182× | 6.176× | 6.049× to 6.301× | +0.1% | -2.0% to +1.4% |
| BFS Queue | 2.539× | 2.504× | 2.430× to 2.605× | +1.4% | -3.7% to +4.6% |
| GEMM Blocked | 2.310× | 2.305× | 2.233× to 2.339× | +0.2% | -0.9% to +1.1% |
| BFS Bulk | 2.210× | 2.236× | 2.178× to 2.294× | -1.1% | -3.6% to +3.1% |
| KMP | 1.771× | 1.760× | 1.703× to 1.775× | +0.7% | -0.1% to +3.9% |
| GEMM Cubic | 0.267× | 0.266× ✓ | 0.264× to 0.269× | +0.6% | -0.8% to +1.7% |
