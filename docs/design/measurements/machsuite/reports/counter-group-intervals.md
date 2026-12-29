# MachSuite matched confidence intervals

Previous compiler `b15abc64d0` and new compiler `432610d49e` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.596× → 1.596× | 0.0% | 1/10 | 1.820× → 1.802× | +1.0% | 0/10 |
| Stock | 1.505× → 1.484× | +1.4% | 2/10 | 1.504× → 1.478× | +1.7% | 2/10 |
| Large | 1.408× → 1.407× | 0.0% | 1/10 | 1.458× → 1.449× | +0.6% | 1/10 |
| Optimization | 1.501× → 1.494× | +0.5% | 4/30 | 1.586× → 1.568× | +1.1% | 3/30 |
| Holdout | 3.664× → 3.681× | -0.4% | 1/9 | 3.695× → 3.704× | -0.2% | 1/9 |
| All 39 | 1.844× → 1.839× | +0.2% | 5/39 | 1.928× → 1.912× | +0.8% | 4/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.308× | 2.327× | 2.188× to 2.409× | -0.8% | -3.8% to +2.7% |
| Radix Sort, small | 2.271× | 2.149× | 2.120× to 2.195× | +5.7% | +3.6% to +8.8% |
| MD Grid, small | 2.115× | 2.095× | 1.989× to 2.182× | +0.9% | -4.2% to +8.3% |
| Merge Sort, small | 1.973× | 1.976× | 1.964× to 2.009× | -0.2% | -2.0% to +1.8% |
| Radix Sort, large | 2.153× | 1.938× | 1.927× to 1.950× | +11.1% | +10.7% to +11.6% |
| MD KNN, small | 1.856× | 1.906× | 1.832× to 1.985× | -2.6% | -7.3% to +0.8% |
| SpMV ELLPACK, stock | 2.016× | 1.901× | 1.776× to 2.000× | +6.0% | -3.3% to +21.9% |
| Radix Sort, stock | 1.983× | 1.813× | 1.794× to 1.847× | +9.4% | +8.2% to +10.2% |
| SpMV ELLPACK, small | 1.715× | 1.771× | 1.621× to 1.898× | -3.2% | -9.2% to +4.3% |
| MD Grid, stock | 1.748× | 1.754× | 1.676× to 1.831× | -0.3% | -7.4% to +5.6% |
| SpMV CRS, stock | 1.712× | 1.728× | 1.423× to 1.833× | -0.9% | -7.6% to +4.2% |
| MD Grid, large | 1.594× | 1.670× | 1.578× to 1.681× | -4.5% | -7.5% to +4.9% |
| Backprop, small | 1.654× | 1.653× | 1.648× to 1.662× | +0.1% | -0.5% to +0.6% |
| Backprop, stock | 1.642× | 1.642× | 1.638× to 1.645× | 0.0% | -0.2% to +0.3% |
| SpMV ELLPACK, large | 1.631× | 1.637× | 1.543× to 1.685× | -0.3% | -4.7% to +3.5% |
| Backprop, large | 1.634× | 1.633× | 1.632× to 1.636× | +0.1% | -0.1% to +0.1% |
| Merge Sort, stock | 1.627× | 1.627× | 1.598× to 1.657× | 0.0% | -1.5% to +0.7% |
| SpMV CRS, small | 1.530× | 1.530× | 1.408× to 1.701× | 0.0% | -8.8% to +6.1% |
| Merge Sort, large | 1.502× | 1.500× | 1.499× to 1.504× | +0.1% | 0.0% to +0.2% |
| Needleman–Wunsch, small | 1.430× | 1.408× | 1.366× to 1.447× | +1.5% | -0.8% to +4.0% |
| Stencil 2D, large | 1.380× | 1.390× | 1.361× to 1.414× | -0.7% | -2.2% to +1.0% |
| MD KNN, large | 1.355× | 1.359× | 1.335× to 1.386× | -0.3% | -2.2% to +2.2% |
| MD KNN, stock | 1.359× | 1.356× | 1.328× to 1.380× | +0.2% | -2.9% to +2.7% |
| SpMV CRS, large | 1.292× | 1.341× | 1.196× to 1.678× | -3.7% | -25.8% to +24.4% |
| Stencil 3D, large | 1.315× | 1.332× | 1.309× to 1.464× | -1.3% | -10.6% to +1.1% |
| Stencil 2D, small | 1.069× | 1.079× | 1.001× to 1.168× | -0.9% | -9.3% to +5.5% |
| Stencil 3D, small | 0.917× | 0.931× ✓ | 0.872× to 0.977× | -1.6% | -5.6% to +8.5% |
| Needleman–Wunsch, stock | 0.795× | 0.795× ✓ | 0.781× to 0.805× | +0.1% | -1.2% to +1.9% |
| Stencil 3D, stock | 0.746× | 0.740× ✓ | 0.717× to 0.764× | +0.9% | -2.7% to +5.6% |
| Needleman–Wunsch, large | 0.700× | 0.696× ✓ | 0.678× to 0.711× | +0.7% | -1.8% to +3.1% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.781× | 2.773× | 2.700× to 2.857× | +0.3% | -3.5% to +1.8% |
| Stencil 2D, small | 2.472× | 2.500× | 2.251× to 2.706× | -1.1% | -8.6% to +4.6% |
| Radix Sort, small | 2.331× | 2.123× | 2.088× to 2.165× | +9.8% | +6.8% to +11.0% |
| MD Grid, small | 2.022× | 1.967× | 1.919× to 2.022× | +2.8% | 0.0% to +5.9% |
| Radix Sort, large | 2.185× | 1.943× | 1.924× to 1.962× | +12.4% | +10.6% to +13.3% |
| Merge Sort, small | 1.955× | 1.940× | 1.910× to 1.982× | +0.8% | -1.3% to +2.9% |
| Radix Sort, stock | 2.063× | 1.878× | 1.847× to 1.907× | +9.8% | +8.2% to +11.6% |
| SpMV ELLPACK, stock | 1.859× | 1.849× | 1.740× to 1.991× | +0.5% | -5.3% to +8.5% |
| Needleman–Wunsch, small | 1.752× | 1.795× | 1.755× to 1.938× | -2.4% | -9.2% to +1.7% |
| MD KNN, small | 1.727× | 1.743× | 1.672× to 1.798× | -0.9% | -4.3% to +4.4% |
| SpMV ELLPACK, small | 1.758× | 1.740× | 1.524× to 1.861× | +1.0% | -7.6% to +9.3% |
| Backprop, small | 1.647× | 1.651× | 1.647× to 1.657× | -0.2% | -0.6% to +0.1% |
| Backprop, stock | 1.644× | 1.642× | 1.639× to 1.644× | +0.1% | -0.1% to +0.3% |
| Backprop, large | 1.632× | 1.633× | 1.632× to 1.637× | -0.1% | -0.3% to 0.0% |
| MD Grid, stock | 1.690× | 1.623× | 1.601× to 1.765× | +4.1% | -5.9% to +9.8% |
| MD Grid, large | 1.638× | 1.616× | 1.548× to 1.677× | +1.3% | -6.0% to +7.6% |
| SpMV CRS, large | 1.534× | 1.610× | 1.533× to 2.041× | -4.7% | -24.8% to +2.1% |
| Stencil 2D, large | 1.626× | 1.605× | 1.585× to 1.643× | +1.3% | -0.4% to +2.7% |
| Merge Sort, stock | 1.612× | 1.602× | 1.549× to 1.636× | +0.6% | -0.2% to +4.1% |
| SpMV CRS, small | 1.592× | 1.593× | 1.483× to 1.691× | 0.0% | -6.7% to +7.3% |
| SpMV ELLPACK, large | 1.601× | 1.589× | 1.515× to 1.693× | +0.7% | -4.6% to +5.0% |
| Merge Sort, large | 1.498× | 1.497× | 1.494× to 1.499× | +0.1% | -0.1% to +0.4% |
| MD KNN, stock | 1.488× | 1.468× | 1.453× to 1.514× | +1.4% | -1.9% to +2.7% |
| SpMV CRS, stock | 1.426× | 1.386× | 1.317× to 1.510× | +2.8% | -6.3% to +24.3% |
| MD KNN, large | 1.305× | 1.345× | 1.311× to 1.357× | -2.9% | -4.4% to +0.4% |
| Stencil 3D, large | 1.286× | 1.294× | 1.273× to 1.320× | -0.6% | -2.5% to +1.3% |
| Stencil 3D, small | 1.256× | 1.243× | 1.189× to 1.311× | +1.1% | -6.4% to +6.8% |
| Needleman–Wunsch, stock | 0.877× | 0.882× ✓ | 0.873× to 0.894× | -0.6% | -1.6% to +0.6% |
| Needleman–Wunsch, large | 0.739× | 0.742× ✓ | 0.731× to 0.753× | -0.3% | -2.0% to 0.0% |
| Stencil 3D, stock | 0.667× | 0.676× ✓ | 0.667× to 0.687× | -1.2% | -2.7% to +1.7% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.466× | 11.543× | 11.187× to 12.905× | -0.7% | -4.5% to +3.1% |
| FFT | 9.189× | 9.185× | 9.008× to 9.494× | 0.0% | -2.0% to +1.4% |
| Viterbi | 8.656× | 8.630× | 8.423× to 8.693× | +0.3% | -0.1% to +0.5% |
| FFT Transpose | 6.460× | 6.447× | 6.250× to 6.563× | +0.2% | -1.5% to +2.4% |
| BFS Queue | 3.704× | 3.722× | 3.586× to 3.882× | -0.5% | -4.5% to +2.7% |
| BFS Bulk | 3.080× | 3.107× | 2.974× to 3.175× | -0.9% | -3.8% to +3.5% |
| GEMM Blocked | 2.934× | 2.938× | 2.899× to 2.983× | -0.1% | -1.8% to +2.0% |
| KMP | 2.253× | 2.298× | 2.234× to 2.346× | -2.0% | -3.5% to +0.6% |
| GEMM Cubic | 0.268× | 0.269× ✓ | 0.265× to 0.274× | -0.4% | -1.9% to +1.3% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.000× | 14.833× | 13.322× to 15.056× | +1.1% | -0.7% to +3.8% |
| FFT | 9.411× | 9.411× | 9.165× to 9.538× | 0.0% | -2.9% to +1.3% |
| Viterbi | 8.633× | 8.639× | 8.387× to 8.726× | -0.1% | -0.6% to +0.3% |
| FFT Transpose | 6.351× | 6.370× | 6.254× to 6.508× | -0.3% | -2.0% to +2.4% |
| BFS Queue | 3.651× | 3.754× | 3.564× to 3.912× | -2.8% | -6.4% to +4.0% |
| GEMM Blocked | 2.755× | 2.774× | 2.730× to 2.827× | -0.7% | -3.0% to +0.9% |
| BFS Bulk | 2.726× | 2.722× | 2.629× to 2.804× | +0.2% | -3.2% to +2.3% |
| KMP | 2.280× | 2.270× | 2.205× to 2.316× | +0.4% | -1.9% to +1.6% |
| GEMM Cubic | 0.266× | 0.265× ✓ | 0.260× to 0.270× | +0.1% | -2.2% to +1.7% |
