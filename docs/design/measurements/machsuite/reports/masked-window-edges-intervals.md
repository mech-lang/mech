# MachSuite matched confidence intervals

Previous compiler `155dd33a6b` and new compiler `5b8044f263` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.279× → 1.271× | +0.6% | 2/10 | 1.402× → 1.342× | +4.5% | 1/10 |
| Stock | 1.103× → 1.108× | -0.4% | 5/10 | 1.119× → 1.114× | +0.5% | 5/10 |
| Large | 0.992× → 0.970× | +2.3% | 5/10 | 1.061× → 1.036× | +2.4% | 5/10 |
| Optimization | 1.119× → 1.109× | +0.8% | 12/30 | 1.185× → 1.157× | +2.5% | 11/30 |
| Holdout | 3.155× → 3.148× | +0.2% | 1/9 | 3.115× → 3.123× | -0.3% | 1/9 |
| All 39 | 1.421× → 1.411× | +0.7% | 13/39 | 1.481× → 1.455× | +1.8% | 12/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.333× | 2.650× | 2.181× to 2.888× | -12.0% | -28.3% to +16.0% |
| Stencil 2D, stock | 2.093× | 2.137× | 2.037× to 2.215× | -2.1% | -6.8% to +1.8% |
| SpMV CRS, stock | 1.748× | 1.724× | 1.568× to 1.901× | +1.4% | -8.8% to +17.7% |
| SpMV CRS, small | 1.572× | 1.643× | 1.493× to 1.776× | -4.3% | -12.1% to +11.1% |
| MD Grid, small | 1.668× | 1.621× | 1.560× to 1.801× | +2.9% | -9.0% to +11.2% |
| MD KNN, small | 1.591× | 1.605× | 1.507× to 1.672× | -0.9% | -5.7% to +5.5% |
| SpMV ELLPACK, small | 1.600× | 1.587× | 1.450× to 1.829× | +0.8% | -6.5% to +10.2% |
| Radix Sort, small | 1.506× | 1.511× | 1.494× to 1.528× | -0.3% | -2.7% to +2.0% |
| Needleman–Wunsch, small | 1.339× | 1.339× | 1.176× to 1.409× | 0.0% | -8.0% to +15.1% |
| Radix Sort, large | 1.287× | 1.311× | 1.296× to 1.327× | -1.8% | -3.4% to -0.4% |
| Stencil 2D, large | 1.313× | 1.302× | 1.279× to 1.356× | +0.8% | -2.7% to +2.6% |
| SpMV ELLPACK, large | 1.275× | 1.302× | 1.219× to 1.376× | -2.0% | -6.9% to +4.1% |
| MD Grid, stock | 1.257× | 1.253× | 1.125× to 1.316× | +0.4% | -13.8% to +12.6% |
| SpMV CRS, large | 1.327× | 1.224× | 1.127× to 1.500× | +8.4% | -20.4% to +29.5% |
| Radix Sort, stock | 1.192× | 1.192× | 1.175× to 1.205× | 0.0% | -1.2% to +1.3% |
| MD Grid, large | 1.101× | 1.099× | 1.091× to 1.111× | +0.2% | -4.8% to +0.7% |
| Merge Sort, small | 1.021× | 1.035× | 1.012× to 1.056× | -1.4% | -4.2% to +2.9% |
| Stencil 2D, small | 0.964× | 0.982× | 0.905× to 1.056× | -1.8% | -8.5% to +6.6% |
| Backprop, small | 0.985× | 0.979× ✓ | 0.971× to 0.985× | +0.7% | -0.3% to +1.5% |
| Stencil 3D, large | 1.138× | 0.962× ✓ | 0.935× to 0.986× | +18.3% | +15.5% to +25.7% |
| Backprop, large | 0.949× | 0.950× ✓ | 0.948× to 0.952× | -0.1% | -0.4% to +0.1% |
| Backprop, stock | 0.950× | 0.949× ✓ | 0.947× to 0.952× | 0.0% | -0.3% to +0.3% |
| MD KNN, large | 0.870× | 0.859× ✓ | 0.844× to 0.873× | +1.2% | -0.8% to +3.4% |
| MD KNN, stock | 0.824× | 0.815× ✓ | 0.784× to 0.844× | +1.1% | -2.0% to +4.1% |
| Stencil 3D, small | 0.900× | 0.807× ✓ | 0.771× to 0.893× | +11.5% | 0.0% to +16.7% |
| Merge Sort, stock | 0.743× | 0.744× ✓ | 0.732× to 0.758× | -0.2% | -1.8% to +1.7% |
| Merge Sort, large | 0.697× | 0.700× ✓ | 0.693× to 0.702× | -0.5% | -0.9% to +0.4% |
| Stencil 3D, stock | 0.660× | 0.600× ✓ | 0.582× to 0.641× | +10.1% | +4.6% to +15.5% |
| Needleman–Wunsch, stock | 0.543× | 0.551× ✓ | 0.540× to 0.565× | -1.5% | -3.7% to +0.5% |
| Needleman–Wunsch, large | 0.449× | 0.448× ✓ | 0.443× to 0.455× | +0.2% | -0.9% to +1.8% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.362× | 2.743× | 2.234× to 3.144× | -13.9% | -38.6% to +22.6% |
| Stencil 2D, stock | 2.436× | 2.389× | 2.299× to 2.533× | +2.0% | -2.9% to +7.3% |
| Stencil 2D, small | 2.263× | 2.289× | 2.047× to 2.528× | -1.1% | -5.5% to +7.1% |
| SpMV ELLPACK, large | 1.932× | 1.983× | 1.868× to 2.114× | -2.6% | -8.6% to +8.0% |
| SpMV CRS, stock | 1.471× | 1.556× | 1.273× to 1.704× | -5.5% | -14.7% to +14.9% |
| SpMV ELLPACK, small | 1.600× | 1.550× | 1.344× to 1.684× | +3.2% | -5.0% to +11.1% |
| Stencil 2D, large | 1.547× | 1.528× | 1.508× to 1.582× | +1.2% | -1.9% to +2.5% |
| SpMV CRS, small | 1.558× | 1.525× | 1.407× to 1.714× | +2.2% | -8.4% to +14.4% |
| Radix Sort, small | 1.475× | 1.454× | 1.432× to 1.470× | +1.5% | 0.0% to +3.8% |
| MD Grid, small | 1.649× | 1.439× | 1.375× to 1.506× | +14.6% | -1.9% to +22.9% |
| Needleman–Wunsch, small | 1.417× | 1.411× | 1.383× to 1.471× | +0.4% | -3.7% to +9.2% |
| SpMV CRS, large | 1.514× | 1.405× | 1.342× to 1.480× | +7.7% | -3.4% to +24.0% |
| Radix Sort, large | 1.318× | 1.329× | 1.323× to 1.339× | -0.8% | -1.4% to -0.3% |
| MD KNN, small | 1.314× | 1.232× | 1.194× to 1.311× | +6.7% | 0.0% to +11.6% |
| Radix Sort, stock | 1.228× | 1.214× | 1.198× to 1.229× | +1.2% | -0.3% to +2.8% |
| MD Grid, stock | 1.209× | 1.160× | 1.035× to 1.223× | +4.2% | -10.9% to +17.4% |
| MD Grid, large | 1.085× | 1.082× | 1.004× to 1.089× | +0.3% | -1.0% to +8.0% |
| Stencil 3D, small | 1.256× | 1.000× | 0.951× to 1.105× | +25.6% | +12.8% to +33.4% |
| Merge Sort, small | 0.938× | 0.985× | 0.953× to 1.009× | -4.8% | -8.3% to -0.6% |
| Backprop, small | 0.977× | 0.977× ✓ | 0.967× to 0.980× | 0.0% | -0.7% to +0.7% |
| Backprop, stock | 0.948× | 0.950× ✓ | 0.945× to 0.953× | -0.2% | -0.7% to +0.3% |
| Backprop, large | 0.948× | 0.946× ✓ | 0.944× to 0.951× | +0.2% | -0.3% to +0.6% |
| Stencil 3D, large | 1.130× | 0.946× ✓ | 0.923× to 0.988× | +19.4% | +14.2% to +22.9% |
| MD KNN, stock | 0.955× | 0.930× ✓ | 0.888× to 0.989× | +2.7% | -6.4% to +7.8% |
| MD KNN, large | 0.808× | 0.809× ✓ | 0.791× to 0.828× | -0.1% | -1.9% to +2.5% |
| Merge Sort, stock | 0.730× | 0.722× ✓ | 0.715× to 0.730× | +1.0% | -0.8% to +2.8% |
| Merge Sort, large | 0.693× | 0.694× ✓ | 0.687× to 0.696× | -0.2% | -0.8% to +0.6% |
| Needleman–Wunsch, stock | 0.604× | 0.605× ✓ | 0.595× to 0.613× | -0.1% | -1.4% to +1.6% |
| Stencil 3D, stock | 0.615× | 0.531× ✓ | 0.520× to 0.556× | +15.8% | +10.4% to +19.9% |
| Needleman–Wunsch, large | 0.465× | 0.462× ✓ | 0.455× to 0.470× | +0.8% | -0.6% to +1.9% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.255× | 9.242× | 9.023× to 9.367× | +0.1% | -1.1% to +0.9% |
| AES | 8.806× | 8.917× | 8.271× to 9.475× | -1.2% | -4.0% to +3.2% |
| Viterbi | 8.106× | 8.100× | 8.056× to 8.150× | +0.1% | -0.5% to +0.4% |
| FFT Transpose | 6.525× | 6.582× | 6.467× to 6.744× | -0.9% | -3.0% to +1.5% |
| BFS Queue | 2.818× | 2.768× | 2.669× to 2.853× | +1.8% | -3.0% to +6.6% |
| BFS Bulk | 2.387× | 2.365× | 2.297× to 2.439× | +0.9% | -1.8% to +3.2% |
| GEMM Blocked | 2.223× | 2.204× | 2.189× to 2.235× | +0.9% | -0.3% to +2.0% |
| KMP | 1.753× | 1.748× | 1.720× to 1.768× | +0.3% | -0.5% to +0.7% |
| GEMM Cubic | 0.274× | 0.274× ✓ | 0.271× to 0.277× | +0.1% | -0.9% to +1.1% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.567× | 9.467× | 8.852× to 10.283× | +1.1% | -4.1% to +4.0% |
| FFT | 9.177× | 9.187× | 8.857× to 9.310× | -0.1% | -1.4% to +1.5% |
| Viterbi | 8.159× | 8.153× | 8.124× to 8.181× | +0.1% | -0.3% to +0.3% |
| FFT Transpose | 6.500× | 6.465× | 6.324× to 6.596× | +0.5% | -1.2% to +1.7% |
| BFS Queue | 2.698× | 2.865× | 2.708× to 3.033× | -5.8% | -10.9% to +3.6% |
| GEMM Blocked | 2.123× | 2.142× | 2.067× to 2.182× | -0.9% | -2.0% to 0.0% |
| BFS Bulk | 2.209× | 2.137× | 2.084× to 2.237× | +3.4% | -1.6% to +6.4% |
| KMP | 1.758× | 1.758× | 1.734× to 1.777× | 0.0% | -0.3% to +0.3% |
| GEMM Cubic | 0.266× | 0.268× ✓ | 0.266× to 0.269× | -0.5% | -1.3% to +0.7% |
