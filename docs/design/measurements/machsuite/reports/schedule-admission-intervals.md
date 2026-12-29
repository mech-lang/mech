# MachSuite matched confidence intervals

Previous compiler `16d8b4a02e` and new compiler `c9e7c9fb9c` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.270× → 1.273× | -0.2% | 3/10 | 1.358× → 1.331× | +2.0% | 2/10 |
| Stock | 1.054× → 1.059× | -0.5% | 5/10 | 1.055× → 1.068× | -1.2% | 5/10 |
| Large | 0.925× → 0.916× | +0.9% | 6/10 | 0.988× → 0.989× | -0.1% | 6/10 |
| Optimization | 1.074× → 1.073× | +0.1% | 14/30 | 1.123× → 1.120× | +0.2% | 13/30 |
| Holdout | 3.136× → 3.131× | +0.2% | 1/9 | 3.124× → 3.120× | +0.1% | 1/9 |
| All 39 | 1.375× → 1.374× | +0.1% | 15/39 | 1.422× → 1.419× | +0.2% | 14/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.674× | 2.625× | 2.138× to 2.827× | +1.9% | -15.5% to +28.8% |
| Stencil 2D, stock | 1.948× | 2.006× | 1.859× to 2.131× | -2.9% | -7.4% to +4.2% |
| SpMV ELLPACK, small | 1.602× | 1.794× | 1.620× to 1.885× | -10.7% | -14.3% to +0.8% |
| SpMV CRS, stock | 1.661× | 1.725× | 1.599× to 1.918× | -3.7% | -12.8% to +6.7% |
| MD KNN, small | 1.623× | 1.637× | 1.528× to 1.731× | -0.9% | -7.8% to +6.2% |
| SpMV CRS, small | 1.572× | 1.600× | 1.493× to 1.800× | -1.8% | -12.0% to +9.2% |
| MD Grid, small | 1.736× | 1.522× | 1.486× to 1.685× | +14.1% | +1.9% to +18.1% |
| Radix Sort, small | 1.481× | 1.499× | 1.480× to 1.530× | -1.2% | -2.8% to +1.2% |
| Stencil 2D, large | 1.306× | 1.329× | 1.299× to 1.348× | -1.7% | -3.9% to +0.8% |
| Needleman–Wunsch, small | 1.268× | 1.312× | 1.242× to 1.354× | -3.3% | -10.8% to +6.6% |
| Radix Sort, large | 1.300× | 1.287× | 1.270× to 1.314× | +0.9% | -1.5% to +3.4% |
| SpMV ELLPACK, large | 1.299× | 1.272× | 1.128× to 1.372× | +2.1% | -4.3% to +14.4% |
| SpMV CRS, large | 1.212× | 1.212× | 1.119× to 1.491× | 0.0% | -18.5% to +22.9% |
| Radix Sort, stock | 1.192× | 1.187× | 1.172× to 1.199× | +0.4% | -1.3% to +2.5% |
| MD Grid, stock | 1.148× | 1.181× | 1.160× to 1.198× | -2.7% | -9.8% to -0.4% |
| Backprop, small | 0.989× | 0.988× ✓ | 0.982× to 0.990× | +0.1% | -0.2% to +0.7% |
| Stencil 2D, small | 0.982× | 0.982× | 0.948× to 1.064× | 0.0% | -11.2% to +3.6% |
| Backprop, stock | 0.951× | 0.951× ✓ | 0.949× to 0.953× | 0.0% | -0.2% to +0.2% |
| Backprop, large | 0.949× | 0.949× ✓ | 0.948× to 0.951× | 0.0% | -0.2% to +0.3% |
| MD Grid, large | 0.980× | 0.927× ✓ | 0.859× to 0.936× | +5.7% | +4.5% to +13.8% |
| Stencil 3D, large | 0.945× | 0.921× ✓ | 0.904× to 0.963× | +2.6% | -3.1% to +6.8% |
| Merge Sort, small | 0.944× | 0.905× ✓ | 0.888× to 0.926× | +4.3% | +0.3% to +10.0% |
| Stencil 3D, small | 0.897× | 0.905× ✓ | 0.849× to 0.985× | -0.8% | -9.0% to +9.6% |
| MD KNN, large | 0.858× | 0.860× ✓ | 0.847× to 0.877× | -0.3% | -2.7% to +1.6% |
| MD KNN, stock | 0.821× | 0.806× ✓ | 0.783× to 0.848× | +1.8% | -4.0% to +6.0% |
| Merge Sort, stock | 0.577× | 0.582× ✓ | 0.574× to 0.588× | -1.0% | -2.5% to +1.0% |
| Stencil 3D, stock | 0.585× | 0.572× ✓ | 0.556× to 0.592× | +2.2% | -1.1% to +7.8% |
| Needleman–Wunsch, stock | 0.545× | 0.548× ✓ | 0.533× to 0.564× | -0.4% | -2.5% to +1.7% |
| Merge Sort, large | 0.513× | 0.512× ✓ | 0.510× to 0.515× | +0.2% | -0.5% to +0.8% |
| Needleman–Wunsch, large | 0.443× | 0.442× ✓ | 0.437× to 0.449× | +0.1% | -0.6% to +1.0% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.496× | 2.593× | 2.250× to 2.875× | -3.8% | -21.2% to +12.3% |
| Stencil 2D, stock | 2.476× | 2.460× | 2.349× to 2.575× | +0.7% | -4.9% to +6.2% |
| Stencil 2D, small | 2.251× | 2.101× | 2.026× to 2.277× | +7.1% | 0.0% to +14.3% |
| SpMV ELLPACK, large | 1.925× | 2.029× | 1.821× to 2.113× | -5.1% | -11.9% to +5.0% |
| SpMV CRS, small | 1.500× | 1.590× | 1.466× to 1.722× | -5.6% | -13.5% to +2.4% |
| Stencil 2D, large | 1.556× | 1.581× | 1.550× to 1.627× | -1.6% | -4.0% to +0.3% |
| SpMV ELLPACK, small | 1.600× | 1.567× | 1.424× to 1.749× | +2.1% | -6.1% to +12.2% |
| SpMV CRS, stock | 1.380× | 1.518× | 1.333× to 1.629× | -9.1% | -20.2% to +13.0% |
| Radix Sort, small | 1.451× | 1.470× | 1.448× to 1.496× | -1.3% | -3.3% to +1.2% |
| SpMV CRS, large | 1.425× | 1.404× | 1.259× to 1.694× | +1.5% | -17.7% to +35.9% |
| Needleman–Wunsch, small | 1.422× | 1.395× | 1.356× to 1.438× | +1.9% | -2.1% to +6.4% |
| MD Grid, small | 1.484× | 1.359× | 1.307× to 1.439× | +9.2% | +1.8% to +22.2% |
| Radix Sort, large | 1.317× | 1.324× | 1.313× to 1.333× | -0.6% | -1.4% to +0.1% |
| MD KNN, small | 1.235× | 1.303× | 1.220× to 1.348× | -5.3% | -8.5% to +1.2% |
| Radix Sort, stock | 1.213× | 1.214× | 1.206× to 1.224× | -0.1% | -1.2% to +0.7% |
| Stencil 3D, small | 1.295× | 1.154× | 1.097× to 1.237× | +12.2% | +2.2% to +17.8% |
| MD Grid, stock | 1.155× | 1.096× | 0.976× to 1.123× | +5.4% | -5.7% to +18.4% |
| Backprop, small | 0.980× | 0.976× ✓ | 0.966× to 0.980× | +0.4% | 0.0% to +1.5% |
| Backprop, stock | 0.949× | 0.949× ✓ | 0.947× to 0.950× | +0.1% | -0.2% to +0.3% |
| Backprop, large | 0.947× | 0.947× ✓ | 0.946× to 0.949× | 0.0% | -0.2% to +0.3% |
| MD KNN, stock | 0.900× | 0.931× ✓ | 0.864× to 0.958× | -3.3% | -8.6% to +6.3% |
| MD Grid, large | 0.970× | 0.923× ✓ | 0.912× to 0.928× | +5.1% | +4.6% to +5.5% |
| Stencil 3D, large | 0.907× | 0.905× ✓ | 0.874× to 0.936× | +0.2% | -3.0% to +4.1% |
| MD KNN, large | 0.822× | 0.817× ✓ | 0.806× to 0.828× | +0.6% | -1.9% to +2.4% |
| Merge Sort, small | 0.824× | 0.815× ✓ | 0.788× to 0.832× | +1.1% | -2.1% to +5.6% |
| Needleman–Wunsch, stock | 0.592× | 0.599× ✓ | 0.592× to 0.607× | -1.3% | -2.6% to +0.2% |
| Merge Sort, stock | 0.560× | 0.559× ✓ | 0.549× to 0.566× | +0.3% | -1.5% to +2.8% |
| Stencil 3D, stock | 0.507× | 0.508× ✓ | 0.490× to 0.517× | -0.3% | -2.9% to +4.4% |
| Merge Sort, large | 0.503× | 0.504× ✓ | 0.502× to 0.508× | -0.3% | -1.1% to +0.5% |
| Needleman–Wunsch, large | 0.456× | 0.458× ✓ | 0.454× to 0.465× | -0.5% | -1.4% to +0.5% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.320× | 9.290× | 9.100× to 9.473× | +0.3% | -0.6% to +1.1% |
| AES | 8.138× | 8.191× | 7.846× to 9.181× | -0.6% | -2.6% to +2.3% |
| Viterbi | 8.074× | 8.061× | 8.025× to 8.084× | +0.2% | -0.3% to +0.5% |
| FFT Transpose | 6.604× | 6.667× | 6.538× to 6.745× | -0.9% | -2.4% to +2.1% |
| BFS Queue | 2.848× | 2.803× | 2.708× to 2.858× | +1.6% | -3.3% to +4.9% |
| BFS Bulk | 2.380× | 2.367× | 2.276× to 2.414× | +0.5% | -2.3% to +5.8% |
| GEMM Blocked | 2.244× | 2.239× | 2.211× to 2.263× | +0.2% | -0.7% to +1.6% |
| KMP | 1.743× | 1.743× | 1.712× to 1.763× | 0.0% | -0.5% to +0.3% |
| GEMM Cubic | 0.274× | 0.273× ✓ | 0.271× to 0.278× | +0.2% | -1.1% to +1.1% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.533× | 9.666× | 9.009× to 10.488× | -1.4% | -5.1% to +1.4% |
| FFT | 9.278× | 9.316× | 9.057× to 9.460× | -0.4% | -1.1% to +0.5% |
| Viterbi | 8.111× | 8.127× | 8.087× to 8.159× | -0.2% | -0.5% to +0.3% |
| FFT Transpose | 6.412× | 6.390× | 6.296× to 6.503× | +0.3% | -1.7% to +2.7% |
| BFS Queue | 2.876× | 2.857× | 2.736× to 3.060× | +0.6% | -6.2% to +7.1% |
| BFS Bulk | 2.226× | 2.205× | 2.144× to 2.284× | +1.0% | -3.0% to +5.1% |
| GEMM Blocked | 2.066× | 2.057× | 2.023× to 2.120× | +0.5% | -0.6% to +1.0% |
| KMP | 1.740× | 1.736× | 1.207× to 1.764× | +0.2% | -0.2% to +0.4% |
| GEMM Cubic | 0.267× | 0.266× ✓ | 0.265× to 0.270× | +0.5% | -0.8% to +1.2% |
