# MachSuite matched confidence intervals

Previous compiler `9de0620501` and new compiler `c74edc3245` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.261× → 1.282× | -1.6% | 2/10 | 1.402× → 1.381× | +1.5% | 1/10 |
| Stock | 1.136× → 1.118× | +1.6% | 5/10 | 1.117× → 1.126× | -0.8% | 5/10 |
| Large | 0.983× → 0.971× | +1.2% | 4/10 | 1.053× → 1.048× | +0.5% | 4/10 |
| Optimization | 1.121× → 1.116× | +0.4% | 11/30 | 1.181× → 1.177× | +0.4% | 10/30 |
| Holdout | 3.136× → 3.137× | 0.0% | 1/9 | 3.114× → 3.129× | -0.5% | 1/9 |
| All 39 | 1.421× → 1.417× | +0.3% | 12/39 | 1.477× → 1.474× | +0.2% | 11/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.048× | 3.024× | 2.788× to 3.120× | +0.8% | -5.1% to +4.5% |
| Stencil 2D, stock | 2.137× | 2.087× | 1.976× to 2.140× | +2.4% | -1.8% to +6.8% |
| MD Grid, small | 1.556× | 1.703× | 1.557× to 1.826× | -8.6% | -15.5% to +5.7% |
| SpMV ELLPACK, small | 1.654× | 1.668× | 1.542× to 1.791× | -0.8% | -8.0% to +9.0% |
| SpMV CRS, small | 1.514× | 1.618× | 1.514× to 1.743× | -6.4% | -12.9% to +1.9% |
| SpMV CRS, stock | 1.701× | 1.598× | 1.508× to 1.685× | +6.4% | +1.0% to +17.2% |
| MD KNN, small | 1.571× | 1.550× | 1.455× to 1.605× | +1.4% | -3.1% to +9.0% |
| Radix Sort, small | 1.478× | 1.474× | 1.452× to 1.511× | +0.3% | -2.0% to +2.5% |
| Needleman–Wunsch, small | 1.236× | 1.341× | 1.259× to 1.398× | -7.8% | -14.7% to +3.9% |
| Stencil 2D, large | 1.345× | 1.333× | 1.313× to 1.384× | +0.9% | -3.1% to +3.8% |
| Radix Sort, large | 1.288× | 1.315× | 1.283× to 1.328× | -2.1% | -3.0% to +0.5% |
| SpMV ELLPACK, large | 1.204× | 1.214× | 1.128× to 1.301× | -0.8% | -5.8% to +6.6% |
| Radix Sort, stock | 1.190× | 1.183× | 1.174× to 1.193× | +0.6% | -0.6% to +1.8% |
| Stencil 3D, large | 1.144× | 1.158× | 1.130× to 1.174× | -1.2% | -4.1% to +2.2% |
| MD Grid, stock | 1.263× | 1.141× | 1.093× to 1.275× | +10.7% | -6.5% to +16.9% |
| SpMV CRS, large | 1.277× | 1.107× | 1.052× to 1.192× | +15.3% | +3.5% to +39.3% |
| MD Grid, large | 1.087× | 1.091× | 1.085× to 1.102× | -0.3% | -1.3% to +0.7% |
| Merge Sort, small | 1.071× | 1.086× | 1.065× to 1.109× | -1.4% | -4.6% to +1.6% |
| Backprop, small | 0.975× | 0.985× ✓ | 0.975× to 0.988× | -1.0% | -1.6% to +0.1% |
| Stencil 2D, small | 1.009× | 0.963× | 0.895× to 1.070× | +4.9% | -2.8% to +15.4% |
| Backprop, stock | 0.950× | 0.951× ✓ | 0.950× to 0.954× | -0.1% | -0.5% to +0.2% |
| Backprop, large | 0.949× | 0.949× ✓ | 0.947× to 0.951× | 0.0% | -0.3% to +0.2% |
| MD KNN, large | 0.843× | 0.851× ✓ | 0.835× to 0.858× | -0.9% | -2.7% to +2.2% |
| Stencil 3D, small | 0.862× | 0.826× ✓ | 0.786× to 0.914× | +4.4% | -7.1% to +10.9% |
| MD KNN, stock | 0.798× | 0.803× ✓ | 0.763× to 0.822× | -0.6% | -3.5% to +4.4% |
| Merge Sort, stock | 0.765× | 0.761× ✓ | 0.751× to 0.774× | +0.5% | -1.6% to +1.9% |
| Merge Sort, large | 0.710× | 0.704× ✓ | 0.701× to 0.706× | +0.9% | +0.5% to +1.5% |
| Stencil 3D, stock | 0.684× | 0.699× ✓ | 0.671× to 0.723× | -2.1% | -5.0% to +3.5% |
| Needleman–Wunsch, stock | 0.542× | 0.554× ✓ | 0.538× to 0.561× | -2.2% | -3.5% to +1.0% |
| Needleman–Wunsch, large | 0.446× | 0.439× ✓ | 0.433× to 0.444× | +1.7% | +0.3% to +2.5% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.727× | 2.746× | 2.579× to 2.934× | -0.7% | -6.2% to +8.9% |
| Stencil 2D, stock | 2.334× | 2.373× | 2.315× to 2.488× | -1.7% | -4.9% to +2.0% |
| Stencil 2D, small | 2.333× | 2.333× | 2.100× to 2.470× | 0.0% | -4.9% to +6.1% |
| SpMV ELLPACK, large | 1.949× | 1.915× | 1.804× to 2.036× | +1.8% | -3.8% to +11.6% |
| SpMV ELLPACK, small | 1.730× | 1.603× | 1.478× to 1.800× | +7.9% | -2.9% to +14.0% |
| Stencil 2D, large | 1.548× | 1.524× | 1.500× to 1.576× | +1.5% | -1.6% to +3.9% |
| SpMV CRS, small | 1.569× | 1.483× | 1.388× to 1.636× | +5.8% | -8.9% to +13.6% |
| Radix Sort, small | 1.438× | 1.442× | 1.428× to 1.466× | -0.2% | -1.9% to +0.7% |
| Needleman–Wunsch, small | 1.401× | 1.434× | 1.361× to 1.503× | -2.3% | -7.3% to +3.1% |
| MD Grid, small | 1.427× | 1.429× | 1.388× to 1.601× | -0.2% | -9.0% to +10.7% |
| SpMV CRS, stock | 1.315× | 1.426× | 1.167× to 1.584× | -7.8% | -19.3% to +22.3% |
| SpMV CRS, large | 1.438× | 1.403× | 1.282× to 1.599× | +2.5% | -12.8% to +19.9% |
| Radix Sort, large | 1.307× | 1.315× | 1.307× to 1.321× | -0.6% | -1.3% to +0.1% |
| MD KNN, small | 1.280× | 1.280× | 1.257× to 1.318× | 0.0% | -4.1% to +5.4% |
| Stencil 3D, small | 1.256× | 1.244× | 1.200× to 1.402× | +1.0% | -13.0% to +7.3% |
| Radix Sort, stock | 1.230× | 1.226× | 1.212× to 1.236× | +0.3% | -0.7% to +1.9% |
| MD Grid, stock | 1.221× | 1.171× | 1.032× to 1.222× | +4.2% | -1.6% to +19.3% |
| Stencil 3D, large | 1.100× | 1.111× | 1.084× to 1.134× | -0.9% | -2.7% to +2.0% |
| MD Grid, large | 1.083× | 1.086× | 1.080× to 1.093× | -0.3% | -0.6% to +0.1% |
| Merge Sort, small | 1.024× | 0.988× | 0.965× to 1.015× | +3.6% | -0.3% to +7.2% |
| Backprop, small | 0.978× | 0.976× ✓ | 0.964× to 0.978× | +0.1% | -0.1% to +1.5% |
| Backprop, stock | 0.947× | 0.948× ✓ | 0.946× to 0.950× | -0.1% | -0.4% to +0.1% |
| Backprop, large | 0.946× | 0.946× ✓ | 0.944× to 0.948× | 0.0% | -0.2% to +0.2% |
| MD KNN, stock | 0.898× | 0.915× ✓ | 0.858× to 0.947× | -1.9% | -7.7% to +6.1% |
| MD KNN, large | 0.809× | 0.810× ✓ | 0.800× to 0.826× | -0.1% | -2.3% to +2.2% |
| Merge Sort, stock | 0.753× | 0.743× ✓ | 0.731× to 0.753× | +1.3% | -0.1% to +3.1% |
| Merge Sort, large | 0.704× | 0.696× ✓ | 0.693× to 0.698× | +1.3% | +0.8% to +1.8% |
| Stencil 3D, stock | 0.622× | 0.633× ✓ | 0.615× to 0.656× | -1.8% | -5.3% to +1.9% |
| Needleman–Wunsch, stock | 0.604× | 0.600× ✓ | 0.587× to 0.607× | +0.6% | -1.8% to +2.4% |
| Needleman–Wunsch, large | 0.458× | 0.460× ✓ | 0.455× to 0.466× | -0.4% | -1.5% to +0.6% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.274× | 9.297× | 9.075× to 9.446× | -0.3% | -1.4% to +1.1% |
| AES | 8.260× | 8.339× | 7.852× to 9.068× | -0.9% | -3.4% to +2.5% |
| Viterbi | 8.076× | 8.076× | 8.054× to 8.114× | 0.0% | -0.5% to +0.4% |
| FFT Transpose | 6.623× | 6.568× | 6.408× to 6.690× | +0.8% | -2.3% to +3.4% |
| BFS Queue | 2.777× | 2.750× | 2.580× to 2.992× | +1.0% | -6.8% to +5.2% |
| BFS Bulk | 2.396× | 2.408× | 2.312× to 2.455× | -0.5% | -1.8% to +4.1% |
| GEMM Blocked | 2.223× | 2.237× | 2.218× to 2.257× | -0.6% | -1.2% to +0.1% |
| KMP | 1.756× | 1.754× | 1.738× to 1.769× | +0.1% | -0.1% to +0.4% |
| GEMM Cubic | 0.276× | 0.276× ✓ | 0.273× to 0.277× | +0.1% | -0.8% to +1.2% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.700× | 9.533× | 8.777× to 10.060× | +1.8% | -1.4% to +4.3% |
| FFT | 9.107× | 9.023× | 8.915× to 9.151× | +0.9% | -0.2% to +1.4% |
| Viterbi | 8.098× | 8.111× | 8.072× to 8.142× | -0.2% | -0.4% to +0.2% |
| FFT Transpose | 6.394× | 6.502× | 6.302× to 6.607× | -1.7% | -3.2% to +1.4% |
| BFS Queue | 2.746× | 2.862× | 2.699× to 3.000× | -4.1% | -10.4% to +6.7% |
| BFS Bulk | 2.252× | 2.244× | 2.203× to 2.327× | +0.4% | -3.6% to +5.6% |
| GEMM Blocked | 2.092× | 2.096× | 2.077× to 2.118× | -0.2% | -0.6% to +0.5% |
| KMP | 1.740× | 1.741× | 1.685× to 1.769× | -0.1% | -0.4% to +0.3% |
| GEMM Cubic | 0.268× | 0.270× ✓ | 0.268× to 0.272× | -1.0% | -1.5% to +0.2% |
