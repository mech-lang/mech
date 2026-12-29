# MachSuite matched confidence intervals

Previous compiler `24f58af79b` and new compiler `840011beba` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.418× → 1.436× | -1.2% | 1/10 | 1.550× → 1.562× | -0.8% | 0/10 |
| Stock | 1.229× → 1.207× | +1.8% | 3/10 | 1.298× → 1.286× | +0.9% | 3/10 |
| Large | 1.140× → 1.140× | 0.0% | 3/10 | 1.245× → 1.228× | +1.3% | 3/10 |
| Optimization | 1.257× → 1.255× | +0.2% | 7/30 | 1.358× → 1.351× | +0.5% | 6/30 |
| Holdout | 3.620× → 3.632× | -0.3% | 1/9 | 3.659× → 3.651× | +0.2% | 1/9 |
| All 39 | 1.605× → 1.604× | +0.1% | 8/39 | 1.707× → 1.700× | +0.4% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| MD Grid, small | 1.932× | 2.156× | 1.867× to 2.262× | -10.4% | -16.8% to +5.6% |
| Stencil 2D, stock | 2.138× | 2.107× | 1.994× to 2.197× | +1.5% | -3.2% to +3.6% |
| SpMV CRS, small | 1.665× | 1.756× | 1.547× to 1.908× | -5.2% | -16.1% to +7.4% |
| SpMV CRS, stock | 1.910× | 1.662× | 1.421× to 1.992× | +15.0% | -4.4% to +27.3% |
| MD KNN, small | 1.646× | 1.659× | 1.580× to 1.723× | -0.8% | -5.9% to +8.0% |
| Needleman–Wunsch, small | 1.670× | 1.583× | 1.495× to 1.636× | +5.5% | -1.7% to +12.9% |
| SpMV ELLPACK, small | 1.553× | 1.540× | 1.402× to 1.632× | +0.8% | -7.8% to +12.0% |
| MD Grid, large | 1.520× | 1.520× | 1.506× to 1.545× | 0.0% | -6.2% to +0.5% |
| Radix Sort, small | 1.519× | 1.489× | 1.472× to 1.515× | +2.0% | -0.7% to +3.7% |
| SpMV ELLPACK, stock | 1.463× | 1.488× | 1.371× to 1.653× | -1.7% | -9.3% to +6.3% |
| MD Grid, stock | 1.558× | 1.487× | 1.445× to 1.664× | +4.8% | -10.1% to +13.2% |
| Backprop, small | 1.453× | 1.454× | 1.450× to 1.457× | -0.1% | -0.5% to +0.2% |
| Backprop, stock | 1.421× | 1.420× | 1.419× to 1.422× | +0.1% | -0.2% to +0.3% |
| Backprop, large | 1.411× | 1.412× | 1.411× to 1.414× | 0.0% | -0.2% to +0.1% |
| Stencil 2D, large | 1.335× | 1.352× | 1.314× to 1.384× | -1.3% | -3.2% to +1.9% |
| Stencil 3D, large | 1.304× | 1.310× | 1.292× to 1.341× | -0.4% | -2.9% to +2.0% |
| Radix Sort, large | 1.307× | 1.305× | 1.282× to 1.328× | +0.1% | -2.2% to +2.1% |
| SpMV ELLPACK, large | 1.283× | 1.256× | 1.185× to 1.341× | +2.2% | -2.5% to +8.3% |
| Merge Sort, small | 1.215× | 1.194× | 1.166× to 1.222× | +1.7% | -1.0% to +6.5% |
| SpMV CRS, large | 1.163× | 1.177× | 0.974× to 1.266× | -1.2% | -9.3% to +34.9% |
| Radix Sort, stock | 1.192× | 1.175× | 1.165× to 1.192× | +1.4% | -0.5% to +2.5% |
| MD KNN, stock | 1.028× | 1.056× | 1.021× to 1.090× | -2.6% | -5.6% to +1.1% |
| Stencil 2D, small | 1.065× | 1.037× | 0.963× to 1.102× | +2.7% | -7.2% to +10.9% |
| MD KNN, large | 0.946× | 0.944× ✓ | 0.924× to 0.961× | +0.2% | -2.7% to +2.5% |
| Stencil 3D, small | 0.841× | 0.906× ✓ | 0.846× to 0.971× | -7.2% | -15.4% to -1.6% |
| Merge Sort, stock | 0.844× | 0.838× ✓ | 0.831× to 0.844× | +0.8% | -0.5% to +1.7% |
| Needleman–Wunsch, stock | 0.793× | 0.799× ✓ | 0.789× to 0.827× | -0.7% | -3.5% to +1.3% |
| Merge Sort, large | 0.779× | 0.780× ✓ | 0.775× to 0.783× | -0.2% | -0.7% to +0.6% |
| Stencil 3D, stock | 0.723× | 0.718× ✓ | 0.707× to 0.734× | +0.7% | -1.8% to +3.1% |
| Needleman–Wunsch, large | 0.693× | 0.688× ✓ | 0.682× to 0.694× | +0.8% | +0.1% to +1.2% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.557× | 2.516× | 2.419× to 2.655× | +1.6% | -3.7% to +6.3% |
| Stencil 2D, small | 2.317× | 2.318× | 2.109× to 2.589× | 0.0% | -7.7% to +10.0% |
| MD Grid, small | 2.052× | 2.219× | 1.836× to 2.265× | -7.5% | -17.3% to +17.7% |
| SpMV ELLPACK, stock | 1.903× | 1.874× | 1.757× to 2.020× | +1.6% | -4.4% to +7.9% |
| Needleman–Wunsch, small | 1.789× | 1.813× | 1.778× to 1.861× | -1.3% | -3.3% to +0.7% |
| SpMV CRS, small | 1.678× | 1.696× | 1.537× to 1.786× | -1.1% | -10.0% to +6.8% |
| MD Grid, stock | 1.618× | 1.654× | 1.427× to 1.669× | -2.1% | -13.6% to +12.7% |
| SpMV CRS, stock | 1.815× | 1.621× | 1.509× to 1.812× | +12.0% | 0.0% to +24.5% |
| SpMV CRS, large | 1.871× | 1.619× | 1.408× to 2.076× | +15.6% | -21.6% to +41.4% |
| Stencil 2D, large | 1.592× | 1.567× | 1.537× to 1.596× | +1.6% | -0.7% to +3.9% |
| MD Grid, large | 1.498× | 1.505× | 1.436× to 1.521× | -0.5% | -2.2% to +4.5% |
| SpMV ELLPACK, large | 1.456× | 1.491× | 1.402× to 1.893× | -2.3% | -22.8% to +5.3% |
| Radix Sort, small | 1.473× | 1.471× | 1.437× to 1.514× | +0.1% | -3.4% to +2.9% |
| Backprop, small | 1.448× | 1.451× | 1.446× to 1.455× | -0.2% | -0.5% to +0.2% |
| SpMV ELLPACK, small | 1.484× | 1.433× | 1.366× to 1.518× | +3.5% | -2.1% to +10.7% |
| Backprop, stock | 1.418× | 1.417× | 1.413× to 1.420× | +0.1% | -0.2% to +0.3% |
| Backprop, large | 1.412× | 1.411× | 1.409× to 1.413× | +0.1% | -0.1% to +0.2% |
| MD KNN, small | 1.348× | 1.379× | 1.314× to 1.455× | -2.2% | -7.8% to +2.9% |
| Radix Sort, large | 1.316× | 1.318× | 1.305× to 1.327× | -0.2% | -0.7% to +0.7% |
| Stencil 3D, large | 1.314× | 1.311× | 1.284× to 1.335× | +0.2% | -2.0% to +2.6% |
| Radix Sort, stock | 1.216× | 1.225× | 1.206× to 1.236× | -0.7% | -2.0% to +1.4% |
| Stencil 3D, small | 1.194× | 1.156× | 1.075× to 1.223× | +3.3% | -3.3% to +11.9% |
| Merge Sort, small | 1.103× | 1.123× | 1.099× to 1.150× | -1.8% | -5.1% to +1.6% |
| MD KNN, stock | 1.081× | 1.098× | 1.072× to 1.118× | -1.5% | -3.5% to +0.5% |
| MD KNN, large | 0.919× | 0.917× ✓ | 0.903× to 0.937× | +0.2% | -1.6% to +2.2% |
| Needleman–Wunsch, stock | 0.901× | 0.902× ✓ | 0.888× to 0.919× | -0.1% | -1.6% to +1.8% |
| Merge Sort, stock | 0.824× | 0.820× ✓ | 0.812× to 0.827× | +0.4% | -1.2% to +1.6% |
| Needleman–Wunsch, large | 0.791× | 0.792× ✓ | 0.787× to 0.799× | -0.2% | -0.9% to +0.5% |
| Merge Sort, large | 0.773× | 0.774× ✓ | 0.770× to 0.779× | -0.1% | -0.9% to +0.4% |
| Stencil 3D, stock | 0.685× | 0.693× ✓ | 0.679× to 0.709× | -1.2% | -3.6% to +1.5% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 10.899× | 10.935× | 9.723× to 12.454× | -0.3% | -7.2% to +3.5% |
| FFT | 9.185× | 9.224× | 9.084× to 9.452× | -0.4% | -1.1% to +0.4% |
| Viterbi | 8.141× | 8.152× | 8.069× to 8.177× | -0.1% | -0.4% to +0.2% |
| FFT Transpose | 6.485× | 6.429× | 6.197× to 6.526× | +0.9% | -1.5% to +2.9% |
| BFS Queue | 3.543× | 3.587× | 3.436× to 3.768× | -1.2% | -5.2% to +2.9% |
| BFS Bulk | 3.060× | 3.090× | 2.987× to 3.281× | -1.0% | -6.5% to +4.4% |
| GEMM Blocked | 2.961× | 2.963× | 2.949× to 2.994× | -0.1% | -1.1% to +0.7% |
| KMP | 2.299× | 2.295× | 2.086× to 2.327× | +0.2% | -0.5% to +0.6% |
| GEMM Cubic | 0.274× | 0.276× ✓ | 0.274× to 0.279× | -0.8% | -2.2% to +0.4% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 14.588× | 14.588× | 13.100× to 15.721× | 0.0% | -3.4% to +10.6% |
| FFT | 9.190× | 9.233× | 9.052× to 9.381× | -0.5% | -1.3% to +0.2% |
| Viterbi | 8.178× | 8.176× | 8.143× to 8.225× | 0.0% | -0.5% to +0.3% |
| FFT Transpose | 6.296× | 6.299× | 6.227× to 6.497× | 0.0% | -2.6% to +1.0% |
| BFS Queue | 3.496× | 3.474× | 3.269× to 3.633× | +0.6% | -3.0% to +5.5% |
| GEMM Blocked | 2.883× | 2.871× | 2.823× to 2.922× | +0.4% | -1.5% to +2.0% |
| BFS Bulk | 2.702× | 2.647× | 2.554× to 2.823× | +2.1% | -4.6% to +7.2% |
| KMP | 2.303× | 2.305× | 2.135× to 2.341× | -0.1% | -1.0% to +1.0% |
| GEMM Cubic | 0.272× | 0.273× ✓ | 0.269× to 0.274× | -0.5% | -1.1% to +1.2% |
