# MachSuite matched confidence intervals

Previous compiler `8ea848cc3d` and new compiler `dceba88604` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.242× → 1.231× | +0.9% | 2/10 | 1.364× → 1.383× | -1.4% | 1/10 |
| Stock | 1.137× → 1.139× | -0.2% | 5/10 | 1.122× → 1.133× | -0.9% | 5/10 |
| Large | 0.981× → 0.972× | +0.9% | 4/10 | 1.049× → 1.050× | 0.0% | 4/10 |
| Optimization | 1.115× → 1.109× | +0.5% | 11/30 | 1.171× → 1.180× | -0.8% | 10/30 |
| Holdout | 3.230× → 3.231× | -0.1% | 1/9 | 3.270× → 3.296× | -0.8% | 1/9 |
| All 39 | 1.425× → 1.419× | +0.4% | 12/39 | 1.484× → 1.496× | -0.8% | 11/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.806× | 2.782× | 2.646× to 2.958× | +0.9% | -3.3% to +6.6% |
| Stencil 2D, stock | 2.063× | 2.076× | 1.988× to 2.152× | -0.6% | -4.1% to +2.5% |
| SpMV CRS, stock | 1.661× | 1.686× | 1.478× to 1.791× | -1.5% | -6.6% to +2.5% |
| SpMV ELLPACK, small | 1.610× | 1.583× | 1.466× to 1.668× | +1.7% | -5.0% to +7.3% |
| MD Grid, small | 1.542× | 1.533× | 1.511× to 1.631× | +0.5% | -7.2% to +4.8% |
| SpMV CRS, small | 1.514× | 1.470× | 1.388× to 1.577× | +3.0% | -3.9% to +11.4% |
| Radix Sort, small | 1.472× | 1.469× | 1.442× to 1.492× | +0.2% | -1.6% to +3.0% |
| MD KNN, small | 1.357× | 1.343× | 1.278× to 1.428× | +1.0% | -4.0% to +6.0% |
| Stencil 2D, large | 1.328× | 1.331× | 1.293× to 1.378× | -0.3% | -3.6% to +1.1% |
| Radix Sort, large | 1.301× | 1.293× | 1.276× to 1.316× | +0.6% | -2.4% to +2.2% |
| Needleman–Wunsch, small | 1.246× | 1.288× | 1.137× to 1.357× | -3.2% | -12.5% to +13.5% |
| MD Grid, stock | 1.212× | 1.184× | 1.102× to 1.261× | +2.4% | -10.7% to +14.2% |
| Radix Sort, stock | 1.171× | 1.175× | 1.163× to 1.194× | -0.4% | -1.9% to +0.8% |
| SpMV ELLPACK, large | 1.239× | 1.147× | 1.090× to 1.234× | +8.1% | -3.6% to +20.9% |
| Stencil 3D, large | 1.158× | 1.143× | 1.112× to 1.175× | +1.4% | -1.6% to +4.8% |
| Merge Sort, small | 1.176× | 1.134× | 1.118× to 1.154× | +3.7% | +1.0% to +5.8% |
| SpMV CRS, large | 1.094× | 1.113× | 1.046× to 1.182× | -1.7% | -8.7% to +5.3% |
| MD Grid, large | 1.096× | 1.095× | 1.044× to 1.108× | +0.1% | -5.7% to +3.6% |
| Stencil 2D, small | 0.991× | 1.010× | 0.963× to 1.078× | -1.9% | -9.3% to +2.9% |
| Backprop, small | 0.987× | 0.974× ✓ | 0.969× to 0.985× | +1.3% | +0.1% to +2.0% |
| Backprop, stock | 0.950× | 0.950× ✓ | 0.945× to 0.953× | 0.0% | -0.4% to +0.4% |
| Backprop, large | 0.948× | 0.949× ✓ | 0.948× to 0.951× | -0.1% | -0.3% to +0.2% |
| MD KNN, stock | 0.925× | 0.925× ✓ | 0.860× to 0.961× | 0.0% | -7.2% to +8.6% |
| MD KNN, large | 0.849× | 0.835× ✓ | 0.822× to 0.846× | +1.6% | -0.6% to +3.4% |
| Merge Sort, stock | 0.824× | 0.826× ✓ | 0.820× to 0.839× | -0.3% | -2.2% to +1.7% |
| Stencil 3D, small | 0.813× | 0.791× ✓ | 0.765× to 0.855× | +2.8% | -5.3% to +9.6% |
| Merge Sort, large | 0.781× | 0.780× ✓ | 0.779× to 0.783× | 0.0% | -0.5% to +0.7% |
| Stencil 3D, stock | 0.677× | 0.696× ✓ | 0.676× to 0.716× | -2.8% | -5.4% to +1.1% |
| Needleman–Wunsch, stock | 0.539× | 0.536× ✓ | 0.526× to 0.547× | +0.6% | -1.1% to +2.9% |
| Needleman–Wunsch, large | 0.440× | 0.443× ✓ | 0.435× to 0.450× | -0.7% | -2.0% to +1.1% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.874× | 3.030× | 2.734× to 3.161× | -5.1% | -9.0% to +5.3% |
| Stencil 2D, stock | 2.500× | 2.433× | 2.341× to 2.567× | +2.7% | -2.6% to +6.0% |
| Stencil 2D, small | 2.107× | 2.212× | 2.105× to 2.528× | -4.8% | -11.4% to +2.5% |
| SpMV ELLPACK, large | 1.994× | 1.970× | 1.818× to 2.097× | +1.2% | -8.1% to +10.4% |
| SpMV ELLPACK, small | 1.794× | 1.724× | 1.621× to 1.946× | +4.0% | -6.3% to +11.2% |
| Stencil 2D, large | 1.547× | 1.535× | 1.503× to 1.563× | +0.8% | -1.5% to +2.8% |
| SpMV CRS, small | 1.464× | 1.500× | 1.428× to 1.629× | -2.3% | -7.8% to +5.0% |
| MD Grid, small | 1.290× | 1.495× | 1.388× to 1.648× | -13.7% | -21.5% to +2.5% |
| SpMV CRS, stock | 1.264× | 1.480× | 1.294× to 1.657× | -14.6% | -25.9% to +7.6% |
| Radix Sort, small | 1.437× | 1.436× | 1.418× to 1.467× | +0.1% | -2.1% to +1.9% |
| Needleman–Wunsch, small | 1.398× | 1.413× | 1.378× to 1.489× | -1.1% | -7.1% to +3.5% |
| Radix Sort, large | 1.314× | 1.318× | 1.310× to 1.326× | -0.3% | -1.4% to +0.5% |
| SpMV CRS, large | 1.253× | 1.253× | 1.122× to 1.385× | 0.0% | -11.5% to +18.2% |
| Stencil 3D, small | 1.253× | 1.227× | 1.158× to 1.292× | +2.2% | -4.2% to +9.1% |
| Radix Sort, stock | 1.209× | 1.207× | 1.190× to 1.229× | +0.2% | -1.4% to +2.0% |
| MD KNN, small | 1.182× | 1.182× | 1.147× to 1.235× | 0.0% | -6.3% to +3.9% |
| Stencil 3D, large | 1.123× | 1.127× | 1.113× to 1.139× | -0.4% | -2.7% to +1.6% |
| MD Grid, stock | 1.219× | 1.124× | 1.035× to 1.195× | +8.5% | -1.0% to +20.7% |
| MD Grid, large | 1.086× | 1.087× | 1.010× to 1.097× | -0.1% | -4.7% to +7.4% |
| Merge Sort, small | 1.074× | 1.051× | 1.036× to 1.083× | +2.3% | -0.6% to +4.5% |
| Backprop, small | 0.975× | 0.969× ✓ | 0.962× to 0.980× | +0.6% | -1.5% to +1.5% |
| Backprop, stock | 0.947× | 0.947× ✓ | 0.945× to 0.949× | +0.1% | -0.3% to +0.3% |
| Backprop, large | 0.947× | 0.946× ✓ | 0.943× to 0.947× | +0.1% | -0.1% to +0.3% |
| MD KNN, stock | 0.850× | 0.835× ✓ | 0.815× to 0.847× | +1.7% | 0.0% to +4.9% |
| Merge Sort, stock | 0.820× | 0.819× ✓ | 0.802× to 0.832× | +0.1% | -1.3% to +2.4% |
| MD KNN, large | 0.776× | 0.789× ✓ | 0.777× to 0.796× | -1.7% | -3.6% to 0.0% |
| Merge Sort, large | 0.772× | 0.773× ✓ | 0.772× to 0.776× | -0.1% | -0.6% to +0.3% |
| Stencil 3D, stock | 0.610× | 0.620× ✓ | 0.603× to 0.631× | -1.6% | -3.8% to +1.7% |
| Needleman–Wunsch, stock | 0.588× | 0.585× ✓ | 0.574× to 0.598× | +0.4% | -2.2% to +2.2% |
| Needleman–Wunsch, large | 0.460× | 0.459× ✓ | 0.454× to 0.465× | +0.2% | -0.8% to +1.2% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.629× | 11.823× | 11.465× to 13.099× | -1.6% | -5.3% to +2.0% |
| FFT | 9.198× | 9.213× | 8.932× to 9.427× | -0.2% | -1.3% to +0.9% |
| Viterbi | 8.457× | 8.374× | 8.328× to 8.460× | +1.0% | -0.2% to +1.6% |
| FFT Transpose | 6.494× | 6.517× | 6.402× to 6.685× | -0.4% | -2.2% to +2.2% |
| BFS Queue | 2.793× | 2.817× | 2.714× to 2.903× | -0.9% | -5.3% to +2.8% |
| BFS Bulk | 2.313× | 2.291× | 2.233× to 2.390× | +0.9% | -2.4% to +3.4% |
| GEMM Blocked | 2.192× | 2.185× | 2.154× to 2.224× | +0.3% | -1.4% to +2.2% |
| KMP | 1.744× | 1.751× | 1.625× to 1.794× | -0.4% | -2.3% to +1.1% |
| GEMM Cubic | 0.264× | 0.262× ✓ | 0.258× to 0.273× | +0.7% | -1.0% to +2.1% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.055× | 15.388× | 14.697× to 17.464× | -2.2% | -4.3% to +0.7% |
| FFT | 8.844× | 8.851× | 8.640× to 9.113× | -0.1% | -1.9% to +2.7% |
| Viterbi | 8.465× | 8.485× | 8.420× to 8.549× | -0.2% | -1.0% to +0.4% |
| FFT Transpose | 6.518× | 6.403× | 6.256× to 6.530× | +1.8% | -0.3% to +3.0% |
| BFS Queue | 2.888× | 2.849× | 2.686× to 3.010× | +1.4% | -9.5% to +7.0% |
| BFS Bulk | 2.177× | 2.296× | 2.175× to 2.455× | -5.2% | -11.6% to +2.2% |
| GEMM Blocked | 2.056× | 2.062× | 2.037× to 2.105× | -0.3% | -2.2% to +1.5% |
| KMP | 1.749× | 1.773× | 1.692× to 1.807× | -1.3% | -3.0% to +0.3% |
| GEMM Cubic | 0.258× | 0.259× ✓ | 0.257× to 0.269× | -0.6% | -1.7% to +0.6% |
