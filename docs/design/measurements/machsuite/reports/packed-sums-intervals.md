# MachSuite matched confidence intervals

Previous compiler `36ea9d0303` and new compiler `d1703f56a7` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.392× → 1.365× | +1.9% | 1/10 | 1.514× → 1.516× | -0.1% | 0/10 |
| Stock | 1.256× → 1.241× | +1.2% | 3/10 | 1.297× → 1.283× | +1.1% | 3/10 |
| Large | 1.138× → 1.161× | -2.0% | 2/10 | 1.211× → 1.222× | -0.8% | 3/10 |
| Optimization | 1.257× → 1.253× | +0.4% | 6/30 | 1.335× → 1.334× | 0.0% | 6/30 |
| Holdout | 3.568× → 3.562× | +0.2% | 1/9 | 3.551× → 3.546× | +0.1% | 1/9 |
| All 39 | 1.600× → 1.595× | +0.3% | 7/39 | 1.673× → 1.672× | +0.1% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 2.105× | 2.226× | 1.759× to 2.504× | -5.4% | -17.0% to +19.1% |
| MD Grid, small | 2.115× | 2.120× | 1.934× to 2.190× | -0.3% | -11.2% to +11.9% |
| Stencil 2D, stock | 1.963× | 1.932× | 1.863× to 2.018× | +1.6% | -3.2% to +3.2% |
| SpMV CRS, small | 1.570× | 1.601× | 1.463× to 1.766× | -1.9% | -7.7% to +8.0% |
| Radix Sort, small | 1.599× | 1.580× | 1.556× to 1.603× | +1.2% | -0.4% to +3.0% |
| MD Grid, stock | 1.466× | 1.552× | 1.470× to 1.637× | -5.6% | -11.6% to +5.6% |
| MD Grid, large | 1.364× | 1.535× | 1.453× to 1.553× | -11.1% | -12.6% to +2.7% |
| SpMV ELLPACK, small | 1.543× | 1.514× | 1.432× to 1.647× | +1.9% | -7.3% to +7.7% |
| Backprop, large | 1.480× | 1.481× | 1.479× to 1.483× | 0.0% | -0.2% to +0.1% |
| SpMV ELLPACK, stock | 1.504× | 1.479× | 1.369× to 1.596× | +1.7% | -6.1% to +12.6% |
| MD KNN, small | 1.546× | 1.439× | 1.389× to 1.514× | +7.4% | +0.9% to +11.9% |
| Backprop, small | 1.439× | 1.438× | 1.436× to 1.444× | 0.0% | -0.5% to +1.2% |
| Backprop, stock | 1.427× | 1.426× | 1.423× to 1.429× | +0.1% | -0.2% to +0.3% |
| Radix Sort, large | 1.391× | 1.389× | 1.380× to 1.400× | +0.1% | -1.0% to +0.7% |
| Needleman–Wunsch, small | 1.408× | 1.376× | 1.338× to 1.403× | +2.4% | 0.0% to +5.6% |
| Stencil 3D, large | 1.305× | 1.320× | 1.296× to 1.345× | -1.1% | -2.9% to +2.0% |
| Stencil 2D, large | 1.286× | 1.297× | 1.269× to 1.322× | -0.8% | -2.7% to +0.9% |
| SpMV ELLPACK, large | 1.251× | 1.293× | 1.187× to 1.351× | -3.2% | -11.3% to +5.7% |
| Radix Sort, stock | 1.261× | 1.259× | 1.243× to 1.268× | +0.2% | -0.9% to +1.5% |
| SpMV CRS, large | 1.067× | 1.178× | 1.085× to 1.394× | -9.4% | -21.8% to +1.2% |
| Merge Sort, small | 1.152× | 1.176× | 1.149× to 1.196× | -2.0% | -4.0% to +3.1% |
| MD KNN, stock | 1.225× | 1.026× | 0.991× to 1.085× | +19.3% | +6.3% to +36.8% |
| MD KNN, large | 1.062× | 1.002× | 0.988× to 1.012× | +6.0% | +4.4% to +7.7% |
| Stencil 2D, small | 1.048× | 0.991× | 0.925× to 1.088× | +5.8% | -4.5% to +13.4% |
| Merge Sort, stock | 0.834× | 0.835× ✓ | 0.821× to 0.847× | -0.2% | -1.4% to +1.1% |
| Stencil 3D, small | 0.879× | 0.833× ✓ | 0.794× to 0.924× | +5.5% | -6.6% to +12.4% |
| Needleman–Wunsch, stock | 0.801× | 0.797× ✓ | 0.789× to 0.812× | +0.5% | -1.4% to +2.3% |
| Merge Sort, large | 0.778× | 0.775× ✓ | 0.770× to 0.778× | +0.4% | -0.2% to +1.3% |
| Stencil 3D, stock | 0.726× | 0.717× ✓ | 0.698× to 0.732× | +1.3% | -1.8% to +5.0% |
| Needleman–Wunsch, large | 0.700× | 0.695× ✓ | 0.684× to 0.704× | +0.6% | -0.7% to +1.5% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.465× | 2.448× | 2.333× to 2.508× | +0.7% | -2.3% to +5.3% |
| Stencil 2D, small | 2.185× | 2.053× | 1.857× to 2.277× | +6.4% | -2.4% to +20.5% |
| MD Grid, small | 2.110× | 2.044× | 1.885× to 2.258× | +3.2% | -9.5% to +12.7% |
| SpMV ELLPACK, stock | 1.910× | 1.930× | 1.777× to 2.042× | -1.0% | -5.1% to +5.4% |
| SpMV CRS, stock | 1.790× | 1.820× | 1.731× to 1.940× | -1.6% | -9.1% to +4.5% |
| Needleman–Wunsch, small | 1.727× | 1.804× | 1.726× to 1.899× | -4.3% | -8.9% to 0.0% |
| Radix Sort, small | 1.568× | 1.587× | 1.565× to 1.633× | -1.2% | -4.1% to +1.1% |
| SpMV CRS, large | 1.472× | 1.569× | 1.466× to 1.808× | -6.2% | -18.4% to +2.3% |
| MD Grid, large | 1.497× | 1.519× | 1.343× to 1.531× | -1.4% | -12.6% to +13.0% |
| Stencil 2D, large | 1.498× | 1.504× | 1.486× to 1.528× | -0.4% | -1.7% to +1.1% |
| SpMV CRS, small | 1.491× | 1.491× | 1.411× to 1.556× | 0.0% | -6.0% to +9.7% |
| SpMV ELLPACK, small | 1.466× | 1.483× | 1.360× to 1.586× | -1.2% | -6.7% to +5.8% |
| SpMV ELLPACK, large | 1.461× | 1.442× | 1.381× to 1.518× | +1.3% | -2.9% to +11.6% |
| Backprop, small | 1.432× | 1.434× | 1.431× to 1.448× | -0.1% | -1.1% to +0.1% |
| Backprop, stock | 1.426× | 1.428× | 1.423× to 1.432× | -0.1% | -0.4% to +0.1% |
| Backprop, large | 1.423× | 1.421× | 1.418× to 1.423× | +0.1% | -0.1% to +0.3% |
| MD Grid, stock | 1.483× | 1.405× | 1.373× to 1.560× | +5.6% | -4.3% to +13.7% |
| Radix Sort, large | 1.395× | 1.387× | 1.379× to 1.398× | +0.5% | +0.1% to +1.6% |
| MD KNN, small | 1.356× | 1.333× | 1.258× to 1.389× | +1.7% | -2.8% to +7.8% |
| Stencil 3D, large | 1.313× | 1.323× | 1.292× to 1.342× | -0.8% | -2.9% to +1.5% |
| Radix Sort, stock | 1.303× | 1.297× | 1.283× to 1.317× | +0.4% | -0.9% to +1.8% |
| Stencil 3D, small | 1.132× | 1.158× | 1.079× to 1.184× | -2.2% | -5.5% to +8.2% |
| MD KNN, stock | 1.172× | 1.103× | 1.080× to 1.134× | +6.2% | +2.5% to +10.4% |
| Merge Sort, small | 1.056× | 1.086× | 1.053× to 1.110× | -2.7% | -5.4% to +1.9% |
| MD KNN, large | 0.972× | 0.986× ✓ | 0.968× to 1.000× | -1.4% | -3.2% to +0.8% |
| Needleman–Wunsch, stock | 0.896× | 0.898× ✓ | 0.887× to 0.918× | -0.3% | -2.2% to +1.4% |
| Merge Sort, stock | 0.806× | 0.797× ✓ | 0.790× to 0.813× | +1.2% | -0.7% to +2.1% |
| Merge Sort, large | 0.768× | 0.768× ✓ | 0.765× to 0.771× | 0.0% | -0.5% to +0.6% |
| Needleman–Wunsch, large | 0.726× | 0.725× ✓ | 0.716× to 0.732× | 0.0% | -0.9% to +1.1% |
| Stencil 3D, stock | 0.683× | 0.683× ✓ | 0.655× to 0.693× | 0.0% | -2.9% to +4.8% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.490× | 9.462× | 9.181× to 9.661× | +0.3% | -1.2% to +2.6% |
| AES | 8.853× | 8.711× | 8.059× to 9.558× | +1.6% | -3.2% to +5.0% |
| Viterbi | 8.365× | 8.361× | 8.304× to 8.630× | +0.1% | -0.2% to +0.4% |
| FFT Transpose | 6.789× | 6.729× | 6.629× to 6.911× | +0.9% | -1.0% to +2.0% |
| BFS Queue | 3.704× | 3.629× | 3.529× to 3.746× | +2.0% | -0.5% to +4.5% |
| BFS Bulk | 2.991× | 3.087× | 2.891× to 3.155× | -3.1% | -5.2% to +4.1% |
| GEMM Blocked | 2.926× | 2.907× | 2.870× to 2.963× | +0.6% | -1.4% to +1.8% |
| KMP | 2.244× | 2.264× | 2.196× to 2.315× | -0.9% | -2.6% to +1.0% |
| GEMM Cubic | 0.270× | 0.270× ✓ | 0.268× to 0.275× | 0.0% | -1.1% to +1.2% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.953× | 10.024× | 9.266× to 10.762× | -0.7% | -3.9% to +1.8% |
| FFT | 9.141× | 9.192× | 8.987× to 9.317× | -0.6% | -1.3% to +1.4% |
| Viterbi | 8.684× | 8.684× | 8.491× to 8.736× | 0.0% | -0.3% to +0.3% |
| FFT Transpose | 6.741× | 6.721× | 6.629× to 6.807× | +0.3% | -0.7% to +1.3% |
| BFS Queue | 3.608× | 3.566× | 3.491× to 3.713× | +1.2% | -2.4% to +5.7% |
| GEMM Blocked | 2.769× | 2.768× | 2.738× to 2.815× | 0.0% | -1.1% to +1.1% |
| BFS Bulk | 2.789× | 2.763× | 2.684× to 2.868× | +1.0% | -3.2% to +3.4% |
| KMP | 2.253× | 2.252× | 2.124× to 2.300× | 0.0% | -0.6% to +2.6% |
| GEMM Cubic | 0.268× | 0.269× ✓ | 0.264× to 0.272× | -0.2% | -2.0% to +2.0% |
