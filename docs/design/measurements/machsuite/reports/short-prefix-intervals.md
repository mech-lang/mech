# MachSuite matched confidence intervals

Previous compiler `fd726ea401` and new compiler `8da56f539a` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.451× → 1.435× | +1.1% | 1/10 | 1.643× → 1.609× | +2.1% | 0/10 |
| Stock | 1.311× → 1.282× | +2.3% | 3/10 | 1.339× → 1.329× | +0.8% | 3/10 |
| Large | 1.239× → 1.223× | +1.3% | 2/10 | 1.310× → 1.284× | +2.1% | 2/10 |
| Optimization | 1.331× → 1.310× | +1.6% | 6/30 | 1.423× → 1.400× | +1.7% | 5/30 |
| Holdout | 3.668× → 3.653× | +0.4% | 1/9 | 3.699× → 3.718× | -0.5% | 1/9 |
| All 39 | 1.682× → 1.660× | +1.3% | 7/39 | 1.774× → 1.754× | +1.2% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.223× | 2.247× | 2.022× to 2.355× | -1.1% | -3.5% to +1.7% |
| MD Grid, small | 2.133× | 2.122× | 2.058× to 2.235× | +0.5% | -5.2% to +8.8% |
| SpMV CRS, stock | 1.758× | 1.750× | 1.656× to 1.865× | +0.5% | -8.1% to +8.8% |
| Radix Sort, small | 2.000× | 1.721× | 1.693× to 1.753× | +16.2% | +14.6% to +18.0% |
| MD Grid, stock | 1.704× | 1.689× | 1.656× to 1.804× | +0.9% | -5.8% to +5.8% |
| MD KNN, small | 1.678× | 1.678× | 1.621× to 1.724× | 0.0% | -3.8% to +3.5% |
| Backprop, small | 1.653× | 1.659× | 1.653× to 1.674× | -0.4% | -1.3% to +0.2% |
| Backprop, stock | 1.644× | 1.640× | 1.636× to 1.645× | +0.3% | -0.1% to +0.5% |
| MD Grid, large | 1.635× | 1.634× | 1.550× to 1.685× | 0.0% | -6.5% to +8.0% |
| Backprop, large | 1.632× | 1.634× | 1.632× to 1.636× | -0.1% | -0.2% to +0.2% |
| Radix Sort, large | 1.843× | 1.564× | 1.549× to 1.581× | +17.8% | +16.4% to +19.0% |
| SpMV CRS, small | 1.500× | 1.559× | 1.386× to 1.682× | -3.8% | -12.8% to +6.5% |
| SpMV ELLPACK, small | 1.487× | 1.527× | 1.413× to 1.639× | -2.6% | -7.8% to +4.7% |
| SpMV ELLPACK, stock | 1.553× | 1.509× | 1.429× to 1.589× | +2.9% | -3.9% to +11.8% |
| Radix Sort, stock | 1.674× | 1.408× | 1.396× to 1.428× | +18.9% | +17.1% to +20.3% |
| Stencil 2D, large | 1.386× | 1.374× | 1.358× to 1.411× | +0.9% | -1.9% to +2.2% |
| Needleman–Wunsch, small | 1.387× | 1.361× | 1.346× to 1.391× | +1.9% | -0.7% to +3.9% |
| SpMV CRS, large | 1.282× | 1.349× | 1.231× to 1.646× | -5.0% | -22.5% to +15.2% |
| Stencil 3D, large | 1.316× | 1.326× | 1.297× to 1.349× | -0.8% | -3.0% to +2.5% |
| SpMV ELLPACK, large | 1.216× | 1.216× | 1.158× to 1.300× | 0.0% | -5.1% to +7.7% |
| Merge Sort, small | 1.181× | 1.172× | 1.151× to 1.200× | +0.8% | -3.2% to +4.1% |
| MD KNN, stock | 1.136× | 1.115× | 1.072× to 1.140× | +1.9% | -0.2% to +4.9% |
| MD KNN, large | 1.126× | 1.112× | 1.091× to 1.138× | +1.2% | -1.4% to +3.3% |
| Stencil 2D, small | 1.066× | 1.066× | 0.981× to 1.140× | 0.0% | -7.0% to +11.3% |
| Stencil 3D, small | 0.897× | 0.897× ✓ | 0.868× to 0.941× | 0.0% | -6.6% to +5.1% |
| Merge Sort, stock | 0.823× | 0.815× ✓ | 0.808× to 0.836× | +0.9% | -1.1% to +2.5% |
| Needleman–Wunsch, stock | 0.795× | 0.792× ✓ | 0.780× to 0.809× | +0.4% | -1.5% to +1.6% |
| Merge Sort, large | 0.776× | 0.776× ✓ | 0.773× to 0.781× | 0.0% | -0.9% to +0.6% |
| Stencil 3D, stock | 0.710× | 0.719× ✓ | 0.706× to 0.733× | -1.3% | -3.4% to +1.3% |
| Needleman–Wunsch, large | 0.700× | 0.697× ✓ | 0.687× to 0.705× | +0.4% | -0.6% to +1.6% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.681× | 2.697× | 2.655× to 2.783× | -0.6% | -3.6% to +2.5% |
| Stencil 2D, small | 2.473× | 2.420× | 2.143× to 2.611× | +2.2% | -6.5% to +8.7% |
| MD Grid, small | 2.089× | 2.039× | 1.969× to 2.138× | +2.5% | -3.0% to +7.1% |
| Needleman–Wunsch, small | 1.755× | 1.809× | 1.703× to 1.925× | -2.9% | -9.8% to +3.8% |
| MD Grid, stock | 1.645× | 1.799× | 1.659× to 1.848× | -8.5% | -11.2% to +0.8% |
| SpMV ELLPACK, stock | 1.811× | 1.774× | 1.670× to 1.919× | +2.1% | -3.5% to +7.6% |
| Radix Sort, small | 2.024× | 1.723× | 1.684× to 1.755× | +17.5% | +15.3% to +20.9% |
| Backprop, small | 1.654× | 1.649× | 1.646× to 1.660× | +0.3% | -0.2% to +1.2% |
| Backprop, stock | 1.647× | 1.646× | 1.642× to 1.650× | 0.0% | -0.2% to +0.3% |
| Backprop, large | 1.635× | 1.637× | 1.633× to 1.639× | -0.1% | -0.3% to +0.2% |
| SpMV CRS, large | 1.634× | 1.613× | 1.545× to 1.669× | +1.3% | -3.0% to +5.4% |
| Stencil 2D, large | 1.604× | 1.600× | 1.583× to 1.620× | +0.3% | -0.7% to +2.0% |
| Radix Sort, large | 1.871× | 1.596× | 1.588× to 1.609× | +17.2% | +16.2% to +17.9% |
| SpMV CRS, small | 1.519× | 1.593× | 1.431× to 1.629× | -4.6% | -7.9% to +4.9% |
| MD Grid, large | 1.657× | 1.568× | 1.523× to 1.680× | +5.7% | -7.4% to +8.8% |
| SpMV ELLPACK, small | 1.483× | 1.499× | 1.400× to 1.607× | -1.1% | -6.5% to +8.3% |
| MD KNN, small | 1.488× | 1.481× | 1.433× to 1.555× | +0.5% | -4.5% to +3.2% |
| SpMV ELLPACK, large | 1.424× | 1.471× | 1.353× to 1.653× | -3.1% | -13.9% to +3.7% |
| Radix Sort, stock | 1.773× | 1.470× | 1.443× to 1.490× | +20.6% | +19.6% to +22.9% |
| SpMV CRS, stock | 1.308× | 1.346× | 1.283× to 1.431× | -2.8% | -8.1% to +4.3% |
| Stencil 3D, large | 1.293× | 1.287× | 1.264× to 1.311× | +0.5% | -1.1% to +2.7% |
| MD KNN, stock | 1.236× | 1.241× | 1.208× to 1.253× | -0.5% | -2.0% to +1.4% |
| Stencil 3D, small | 1.277× | 1.211× | 1.129× to 1.270× | +5.4% | -2.1% to +18.2% |
| MD KNN, large | 1.092× | 1.088× | 1.077× to 1.113× | +0.4% | -1.9% to +1.7% |
| Merge Sort, small | 1.101× | 1.068× | 1.053× to 1.110× | +3.1% | -1.1% to +5.3% |
| Needleman–Wunsch, stock | 0.886× | 0.890× ✓ | 0.876× to 0.905× | -0.5% | -2.3% to +0.7% |
| Merge Sort, stock | 0.811× | 0.809× ✓ | 0.798× to 0.823× | +0.2% | -1.5% to +1.8% |
| Merge Sort, large | 0.767× | 0.769× ✓ | 0.765× to 0.771× | -0.3% | -0.6% to +0.6% |
| Needleman–Wunsch, large | 0.727× | 0.725× ✓ | 0.718× to 0.736× | +0.2% | -1.2% to +0.9% |
| Stencil 3D, stock | 0.687× | 0.685× ✓ | 0.672× to 0.701× | +0.2% | -2.1% to +2.7% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.581× | 11.427× | 10.614× to 12.765× | +1.3% | -2.3% to +4.8% |
| FFT | 9.292× | 9.333× | 9.184× to 9.599× | -0.4% | -2.0% to +0.9% |
| Viterbi | 8.594× | 8.582× | 8.321× to 8.640× | +0.1% | -0.2% to +0.4% |
| FFT Transpose | 6.792× | 6.850× | 6.593× to 6.914× | -0.8% | -3.2% to +2.5% |
| BFS Queue | 3.659× | 3.603× | 3.504× to 3.765× | +1.6% | -2.7% to +4.5% |
| BFS Bulk | 3.004× | 2.940× | 2.803× to 3.125× | +2.2% | -4.0% to +6.4% |
| GEMM Blocked | 2.896× | 2.879× | 2.824× to 2.931× | +0.6% | -1.3% to +1.5% |
| KMP | 2.249× | 2.243× | 2.150× to 2.299× | +0.3% | -2.2% to +4.1% |
| GEMM Cubic | 0.267× | 0.270× ✓ | 0.268× to 0.276× | -0.9% | -2.6% to +0.7% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.055× | 15.165× | 14.776× to 17.178× | -0.7% | -4.0% to +4.7% |
| FFT | 9.278× | 9.379× | 9.254× to 9.563× | -1.1% | -3.2% to +0.5% |
| Viterbi | 8.650× | 8.659× | 8.500× to 8.709× | -0.1% | -0.5% to +0.1% |
| FFT Transpose | 6.755× | 6.779× | 6.637× to 6.906× | -0.4% | -1.9% to +2.0% |
| BFS Queue | 3.686× | 3.629× | 3.527× to 3.745× | +1.6% | -3.1% to +4.1% |
| GEMM Blocked | 2.755× | 2.763× | 2.703× to 2.792× | -0.3% | -1.3% to +1.5% |
| BFS Bulk | 2.646× | 2.694× | 2.642× to 2.795× | -1.8% | -3.8% to +1.0% |
| KMP | 2.239× | 2.287× | 2.207× to 2.330× | -2.1% | -2.4% to +1.5% |
| GEMM Cubic | 0.264× | 0.263× ✓ | 0.260× to 0.268× | +0.3% | -1.3% to +1.5% |
