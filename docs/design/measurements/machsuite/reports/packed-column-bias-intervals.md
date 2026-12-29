# MachSuite matched confidence intervals

Previous compiler `1af4d5922d` and new compiler `40630f7eed` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.300× → 1.296× | +0.4% | 1/10 | 1.407× → 1.399× | +0.5% | 1/10 |
| Stock | 1.146× → 1.155× | -0.8% | 5/10 | 1.178× → 1.177× | +0.1% | 5/10 |
| Large | 1.001× → 0.989× | +1.2% | 4/10 | 1.068× → 1.073× | -0.5% | 4/10 |
| Optimization | 1.143× → 1.140× | +0.3% | 10/30 | 1.210× → 1.209× | +0.1% | 10/30 |
| Holdout | 3.180× → 3.181× | 0.0% | 1/9 | 3.124× → 3.147× | -0.7% | 1/9 |
| All 39 | 1.447× → 1.444× | +0.2% | 11/39 | 1.506× → 1.508× | -0.1% | 11/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.957× | 3.016× | 2.865× to 3.215× | -1.9% | -4.9% to +2.3% |
| Stencil 2D, stock | 2.019× | 2.088× | 1.965× to 2.197× | -3.3% | -5.1% to 0.0% |
| MD Grid, small | 1.741× | 1.790× | 1.594× to 1.836× | -2.7% | -11.3% to +13.2% |
| SpMV CRS, stock | 1.694× | 1.630× | 1.568× to 1.865× | +4.0% | -10.2% to +11.3% |
| SpMV ELLPACK, small | 1.615× | 1.629× | 1.514× to 1.763× | -0.9% | -7.3% to +7.2% |
| SpMV CRS, small | 1.577× | 1.593× | 1.516× to 1.781× | -1.0% | -14.0% to +8.0% |
| MD KNN, small | 1.552× | 1.537× | 1.443× to 1.621× | +1.0% | -4.7% to +7.0% |
| Radix Sort, small | 1.507× | 1.514× | 1.476× to 1.539× | -0.5% | -2.4% to +2.1% |
| Needleman–Wunsch, small | 1.263× | 1.349× | 1.224× to 1.411× | -6.4% | -12.5% to +5.5% |
| MD Grid, stock | 1.192× | 1.301× | 1.163× to 1.334× | -8.4% | -14.2% to +2.0% |
| Stencil 2D, large | 1.291× | 1.299× | 1.267× to 1.341× | -0.7% | -3.2% to +2.3% |
| Radix Sort, large | 1.313× | 1.294× | 1.277× to 1.326× | +1.4% | -2.3% to +3.3% |
| SpMV ELLPACK, large | 1.225× | 1.291× | 1.200× to 1.382× | -5.1% | -10.8% to +5.1% |
| Stencil 3D, large | 1.256× | 1.250× | 1.216× to 1.277× | +0.5% | -1.6% to +5.7% |
| Radix Sort, stock | 1.205× | 1.195× | 1.175× to 1.223× | +0.9% | -1.3% to +2.2% |
| SpMV CRS, large | 1.268× | 1.161× | 1.093× to 1.328× | +9.2% | -6.2% to +34.8% |
| Merge Sort, small | 1.158× | 1.139× | 1.114× to 1.176× | +1.6% | -1.1% to +4.1% |
| MD Grid, large | 1.095× | 1.029× | 0.968× to 1.097× | +6.4% | -0.2% to +13.0% |
| Backprop, small | 1.020× | 0.996× | 0.984× to 1.008× | +2.4% | +1.0% to +3.7% |
| Backprop, large | 0.992× | 0.975× ✓ | 0.973× to 0.977× | +1.7% | +1.4% to +1.9% |
| Backprop, stock | 0.991× | 0.974× ✓ | 0.970× to 0.978× | +1.8% | +1.4% to +2.2% |
| Stencil 2D, small | 1.009× | 0.933× | 0.891× to 1.039× | +8.1% | -3.8% to +14.5% |
| Stencil 3D, small | 0.886× | 0.863× ✓ | 0.827× to 0.906× | +2.7% | -4.2% to +9.1% |
| Merge Sort, stock | 0.853× | 0.846× ✓ | 0.823× to 0.867× | +0.8% | -1.1% to +2.9% |
| MD KNN, large | 0.809× | 0.811× ✓ | 0.786× to 0.835× | -0.2% | -3.4% to +2.7% |
| MD KNN, stock | 0.807× | 0.800× ✓ | 0.779× to 0.828× | +0.9% | -2.4% to +5.6% |
| Merge Sort, large | 0.783× | 0.781× ✓ | 0.778× to 0.785× | +0.3% | -0.4% to +0.8% |
| Stencil 3D, stock | 0.717× | 0.732× ✓ | 0.715× to 0.748× | -2.0% | -4.2% to +0.4% |
| Needleman–Wunsch, stock | 0.549× | 0.551× ✓ | 0.540× to 0.576× | -0.3% | -4.0% to +1.4% |
| Needleman–Wunsch, large | 0.444× | 0.446× ✓ | 0.436× to 0.455× | -0.3% | -2.5% to +1.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.010× | 2.908× | 2.700× to 3.177× | +3.5% | -4.9% to +9.7% |
| Stencil 2D, stock | 2.386× | 2.386× | 2.317× to 2.466× | 0.0% | -2.4% to +5.0% |
| Stencil 2D, small | 2.221× | 2.195× | 1.926× to 2.412× | +1.2% | -6.3% to +8.0% |
| SpMV ELLPACK, large | 1.907× | 1.925× | 1.813× to 2.062× | -0.9% | -6.3% to +7.8% |
| SpMV ELLPACK, small | 1.873× | 1.837× | 1.690× to 2.000× | +2.0% | -7.4% to +9.0% |
| SpMV CRS, stock | 1.618× | 1.667× | 1.423× to 1.726× | -3.0% | -13.4% to +14.4% |
| SpMV CRS, large | 1.437× | 1.514× | 1.338× to 1.743× | -5.1% | -20.0% to +17.5% |
| Stencil 2D, large | 1.527× | 1.513× | 1.493× to 1.532× | +1.0% | -0.3% to +2.0% |
| SpMV CRS, small | 1.518× | 1.482× | 1.410× to 1.655× | +2.5% | -4.8% to +8.7% |
| Radix Sort, small | 1.465× | 1.470× | 1.443× to 1.494× | -0.4% | -2.1% to +1.9% |
| Needleman–Wunsch, small | 1.396× | 1.433× | 1.380× to 1.481× | -2.6% | -6.5% to +1.1% |
| Radix Sort, large | 1.319× | 1.322× | 1.310× to 1.336× | -0.3% | -1.3% to +0.9% |
| MD Grid, small | 1.357× | 1.309× | 1.250× to 1.508× | +3.6% | -11.1% to +18.0% |
| MD KNN, small | 1.254× | 1.300× | 1.246× to 1.351× | -3.6% | -9.0% to +1.2% |
| Stencil 3D, large | 1.224× | 1.233× | 1.212× to 1.278× | -0.7% | -4.1% to +1.0% |
| Stencil 3D, small | 1.250× | 1.222× | 1.139× to 1.278× | +2.3% | -4.4% to +10.6% |
| Radix Sort, stock | 1.211× | 1.217× | 1.176× to 1.239× | -0.5% | -2.2% to +3.2% |
| MD Grid, stock | 1.189× | 1.183× | 1.048× to 1.214× | +0.6% | -9.2% to +14.1% |
| Merge Sort, small | 1.098× | 1.113× | 1.085× to 1.139× | -1.4% | -4.9% to +1.7% |
| MD Grid, large | 1.080× | 1.079× | 1.039× to 1.089× | 0.0% | -3.6% to +3.9% |
| Backprop, small | 1.008× | 0.989× ✓ | 0.986× to 0.994× | +1.9% | +1.0% to +3.4% |
| Backprop, stock | 0.990× | 0.977× ✓ | 0.974× to 0.981× | +1.4% | +0.7% to +1.7% |
| Backprop, large | 0.991× | 0.975× ✓ | 0.973× to 0.978× | +1.7% | +1.4% to +1.9% |
| MD KNN, stock | 0.939× | 0.939× ✓ | 0.895× to 0.976× | 0.0% | -4.8% to +5.3% |
| Merge Sort, stock | 0.830× | 0.824× ✓ | 0.805× to 0.835× | +0.7% | -1.0% to +2.4% |
| Merge Sort, large | 0.774× | 0.772× ✓ | 0.768× to 0.790× | +0.2% | -0.1% to +0.9% |
| MD KNN, large | 0.758× | 0.758× ✓ | 0.736× to 0.774× | 0.0% | -3.7% to +3.4% |
| Stencil 3D, stock | 0.665× | 0.672× ✓ | 0.657× to 0.681× | -1.0% | -2.9% to +2.0% |
| Needleman–Wunsch, stock | 0.601× | 0.603× ✓ | 0.584× to 0.611× | -0.4% | -1.8% to +1.5% |
| Needleman–Wunsch, large | 0.456× | 0.458× ✓ | 0.450× to 0.469× | -0.4% | -2.4% to +0.9% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.352× | 9.176× | 8.908× to 9.588× | +1.9% | -1.2% to +4.7% |
| AES | 8.412× | 8.689× | 7.692× to 9.634× | -3.2% | -6.6% to +2.6% |
| Viterbi | 8.451× | 8.456× | 8.209× to 8.582× | -0.1% | -0.5% to +0.2% |
| FFT Transpose | 7.041× | 7.071× | 6.924× to 7.203× | -0.4% | -2.7% to +1.4% |
| BFS Queue | 2.813× | 2.878× | 2.732× to 2.971× | -2.3% | -5.6% to +5.9% |
| BFS Bulk | 2.433× | 2.397× | 2.339× to 2.513× | +1.5% | -4.0% to +5.5% |
| GEMM Blocked | 2.195× | 2.215× | 2.162× to 2.244× | -0.9% | -2.9% to +2.3% |
| KMP | 1.745× | 1.709× | 1.678× to 1.770× | +2.1% | -0.9% to +4.1% |
| GEMM Cubic | 0.271× | 0.268× ✓ | 0.262× to 0.272× | +1.2% | -0.7% to +3.0% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.134× | 9.266× | 8.728× to 9.953× | -1.4% | -4.9% to +1.8% |
| FFT | 9.055× | 9.127× | 8.907× to 9.248× | -0.8% | -3.5% to +1.4% |
| Viterbi | 8.432× | 8.436× | 8.184× to 8.551× | -0.1% | -0.5% to +0.5% |
| FFT Transpose | 6.808× | 6.855× | 6.756× to 6.986× | -0.7% | -2.6% to +0.8% |
| BFS Queue | 2.826× | 2.788× | 2.647× to 3.024× | +1.4% | -8.5% to +10.4% |
| BFS Bulk | 2.266× | 2.266× | 2.203× to 2.372× | 0.0% | -5.1% to +6.4% |
| GEMM Blocked | 2.113× | 2.129× | 2.077× to 2.150× | -0.8% | -2.0% to +1.2% |
| KMP | 1.705× | 1.740× | 1.687× to 1.787× | -2.0% | -4.4% to +1.2% |
| GEMM Cubic | 0.259× | 0.265× ✓ | 0.256× to 0.266× | -2.2% | -3.7% to +0.8% |
