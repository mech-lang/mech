# MachSuite matched confidence intervals

Previous compiler `766e52b290` and new compiler `303a3c9371` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.642× → 1.637× | +0.3% | 0/10 | 1.855× → 1.852× | +0.2% | 0/10 |
| Stock | 1.564× → 1.559× | +0.3% | 1/10 | 1.591× → 1.593× | -0.1% | 1/10 |
| Large | 1.508× → 1.505× | +0.3% | 0/10 | 1.563× → 1.547× | +1.0% | 0/10 |
| Optimization | 1.570× → 1.566× | +0.3% | 1/30 | 1.665× → 1.659× | +0.4% | 1/30 |
| Holdout | 3.506× → 3.504× | +0.1% | 1/9 | 3.513× → 3.485× | +0.8% | 1/9 |
| All 39 | 1.890× → 1.886× | +0.2% | 2/39 | 1.978× → 1.969× | +0.5% | 2/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.463× | 2.462× | 2.280× to 2.612× | 0.0% | -2.5% to +3.7% |
| Radix Sort, small | 2.340× | 2.332× | 2.288× to 2.404× | +0.4% | -2.5% to +1.9% |
| Radix Sort, large | 2.176× | 2.181× | 2.149× to 2.230× | -0.2% | -3.6% to +0.6% |
| MD Grid, small | 2.104× | 2.104× | 2.068× to 2.227× | 0.0% | -6.2% to +6.7% |
| SpMV ELLPACK, stock | 2.044× | 2.053× | 1.965× to 2.224× | -0.4% | -8.3% to +6.1% |
| Merge Sort, small | 2.021× | 1.997× | 1.964× to 2.043× | +1.2% | -1.5% to +3.0% |
| Radix Sort, stock | 1.952× | 1.915× | 1.898× to 1.961× | +1.9% | +0.2% to +3.8% |
| MD KNN, small | 1.843× | 1.843× | 1.765× to 1.942× | 0.0% | -4.5% to +4.0% |
| SpMV ELLPACK, small | 1.728× | 1.728× | 1.644× to 1.827× | 0.0% | -7.1% to +5.0% |
| MD Grid, stock | 1.758× | 1.721× | 1.666× to 1.817× | +2.1% | -3.9% to +7.3% |
| SpMV CRS, stock | 1.689× | 1.706× | 1.597× to 1.793× | -1.0% | -5.8% to +6.4% |
| Needleman–Wunsch, small | 1.672× | 1.663× | 1.620× to 1.699× | +0.6% | -1.4% to +2.4% |
| Backprop, small | 1.649× | 1.647× | 1.611× to 1.652× | +0.1% | -0.3% to +2.3% |
| Backprop, stock | 1.640× | 1.637× | 1.633× to 1.641× | +0.2% | -0.1% to +0.5% |
| Backprop, large | 1.629× | 1.633× | 1.631× to 1.635× | -0.3% | -0.7% to 0.0% |
| Merge Sort, stock | 1.613× | 1.607× | 1.569× to 1.635× | +0.4% | -2.0% to +2.7% |
| MD Grid, large | 1.593× | 1.585× | 1.549× to 1.603× | +0.5% | -0.9% to +4.4% |
| SpMV ELLPACK, large | 1.609× | 1.581× | 1.532× to 1.637× | +1.7% | -2.0% to +3.5% |
| SpMV CRS, small | 1.544× | 1.575× | 1.433× to 1.746× | -2.0% | -12.3% to +10.1% |
| Merge Sort, large | 1.568× | 1.567× | 1.501× to 1.576× | +0.1% | -0.3% to +2.1% |
| Stencil 2D, large | 1.603× | 1.491× | 1.473× to 1.527× | +7.5% | +5.5% to +8.7% |
| SpMV CRS, large | 1.381× | 1.429× | 1.224× to 1.655× | -3.4% | -18.9% to +18.3% |
| Stencil 3D, large | 1.395× | 1.402× | 1.374× to 1.436× | -0.5% | -2.3% to +2.3% |
| MD KNN, large | 1.340× | 1.378× | 1.352× to 1.412× | -2.8% | -4.2% to -0.2% |
| MD KNN, stock | 1.328× | 1.353× | 1.324× to 1.382× | -1.8% | -4.0% to +0.4% |
| Needleman–Wunsch, stock | 1.082× | 1.088× | 1.063× to 1.101× | -0.6% | -2.5% to +1.3% |
| Stencil 2D, small | 1.103× | 1.072× | 1.000× to 1.177× | +2.9% | -7.2% to +8.0% |
| Needleman–Wunsch, large | 1.036× | 1.032× | 1.015× to 1.050× | +0.4% | -1.5% to +2.3% |
| Stencil 3D, small | 0.955× | 0.955× | 0.886× to 1.015× | 0.0% | -7.6% to +7.3% |
| Stencil 3D, stock | 0.788× | 0.771× ✓ | 0.764× to 0.792× | +2.3% | -0.2% to +5.0% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 3.118× | 2.948× | 2.800× to 3.034× | +5.8% | +2.2% to +10.4% |
| Stencil 2D, small | 2.500× | 2.611× | 2.318× to 2.883× | -4.2% | -12.2% to +3.4% |
| Radix Sort, small | 2.302× | 2.309× | 2.276× to 2.356× | -0.3% | -1.9% to +1.7% |
| Radix Sort, large | 2.183× | 2.179× | 2.141× to 2.211× | +0.2% | -1.1% to +2.0% |
| Needleman–Wunsch, small | 2.177× | 2.117× | 2.068× to 2.149× | +2.8% | +0.3% to +5.0% |
| MD Grid, small | 2.040× | 2.111× | 2.026× to 2.303× | -3.4% | -13.2% to +1.1% |
| Radix Sort, stock | 2.031× | 2.017× | 1.981× to 2.086× | +0.7% | -2.9% to +2.9% |
| Merge Sort, small | 1.907× | 1.910× | 1.883× to 1.936× | -0.2% | -1.9% to +1.9% |
| SpMV ELLPACK, stock | 1.962× | 1.895× | 1.826× to 2.042× | +3.5% | -2.5% to +6.1% |
| MD Grid, stock | 1.683× | 1.810× | 1.647× to 1.846× | -7.0% | -10.2% to +3.0% |
| Stencil 2D, large | 1.937× | 1.803× | 1.769× to 1.839× | +7.5% | +5.6% to +9.4% |
| MD KNN, small | 1.703× | 1.695× | 1.646× to 1.792× | +0.5% | -4.4% to +4.7% |
| SpMV ELLPACK, small | 1.714× | 1.678× | 1.517× to 1.821× | +2.1% | -5.9% to +8.9% |
| Backprop, stock | 1.640× | 1.642× | 1.635× to 1.644× | -0.1% | -1.1% to +0.3% |
| Backprop, large | 1.633× | 1.632× | 1.631× to 1.635× | 0.0% | -0.1% to +0.1% |
| Backprop, small | 1.611× | 1.626× | 1.610× to 1.647× | -0.9% | -3.1% to +1.9% |
| SpMV ELLPACK, large | 1.631× | 1.625× | 1.551× to 1.692× | +0.4% | -2.6% to +3.9% |
| SpMV CRS, large | 1.586× | 1.621× | 1.556× to 1.785× | -2.2% | -12.2% to +3.6% |
| Merge Sort, stock | 1.596× | 1.586× | 1.571× to 1.605× | +0.6% | -1.2% to +3.5% |
| MD Grid, large | 1.590× | 1.557× | 1.537× to 1.593× | +2.1% | -0.4% to +3.4% |
| Merge Sort, large | 1.501× | 1.499× | 1.437× to 1.520× | +0.2% | 0.0% to +4.6% |
| SpMV CRS, small | 1.500× | 1.446× | 1.379× to 1.622× | +3.7% | -4.5% to +7.7% |
| MD KNN, stock | 1.448× | 1.445× | 1.407× to 1.483× | +0.2% | -2.2% to +2.0% |
| SpMV CRS, stock | 1.388× | 1.439× | 1.340× to 1.552× | -3.6% | -11.3% to +7.2% |
| Stencil 3D, large | 1.389× | 1.389× | 1.369× to 1.405× | 0.0% | -1.8% to +1.9% |
| Stencil 3D, small | 1.405× | 1.378× | 1.275× to 1.459× | +2.0% | -4.6% to +10.0% |
| MD KNN, large | 1.359× | 1.306× | 1.288× to 1.342× | +4.0% | +0.2% to +6.0% |
| Needleman–Wunsch, stock | 1.276× | 1.297× | 1.283× to 1.322× | -1.7% | -2.5% to +1.5% |
| Needleman–Wunsch, large | 1.082× | 1.096× | 1.069× to 1.130× | -1.3% | -3.3% to +2.1% |
| Stencil 3D, stock | 0.741× | 0.734× ✓ | 0.718× to 0.746× | +0.9% | -0.9% to +3.9% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.184× | 9.226× | 9.024× to 9.345× | -0.5% | -1.6% to +1.9% |
| Viterbi | 8.617× | 8.625× | 8.523× to 8.691× | -0.1% | -0.6% to +0.8% |
| AES | 7.948× | 7.897× | 7.269× to 8.681× | +0.6% | -2.6% to +3.7% |
| FFT Transpose | 6.828× | 6.887× | 6.729× to 6.990× | -0.8% | -2.9% to +1.4% |
| BFS Queue | 3.695× | 3.700× | 3.542× to 3.862× | -0.1% | -3.7% to +4.5% |
| BFS Bulk | 2.934× | 2.978× | 2.884× to 3.120× | -1.5% | -6.1% to +2.4% |
| GEMM Blocked | 2.916× | 2.861× | 2.817× to 2.931× | +1.9% | -0.6% to +3.7% |
| KMP | 2.212× | 2.182× | 1.630× to 2.261× | +1.4% | -1.8% to +3.0% |
| GEMM Cubic | 0.267× | 0.267× ✓ | 0.264× to 0.279× | -0.3% | -2.6% to +1.3% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.450× | 9.381× | 8.933× to 10.301× | +0.7% | -2.9% to +4.5% |
| FFT | 9.290× | 9.206× | 8.966× to 9.437× | +0.9% | -0.7% to +2.9% |
| Viterbi | 8.685× | 8.631× | 8.560× to 8.721× | +0.6% | -0.1% to +1.3% |
| FFT Transpose | 6.693× | 6.679× | 6.540× to 6.786× | +0.2% | -2.2% to +2.0% |
| BFS Queue | 3.655× | 3.523× | 3.438× to 3.628× | +3.7% | +0.5% to +6.6% |
| GEMM Blocked | 2.781× | 2.793× | 2.720× to 2.846× | -0.4% | -2.9% to +1.8% |
| BFS Bulk | 2.728× | 2.706× | 2.605× to 2.790× | +0.8% | -3.2% to +5.4% |
| KMP | 2.202× | 2.183× | 1.810× to 2.260× | +0.9% | -1.9% to +3.5% |
| GEMM Cubic | 0.261× | 0.262× ✓ | 0.259× to 0.266× | -0.2% | -1.5% to +1.3% |
