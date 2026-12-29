# MachSuite matched confidence intervals

Previous compiler `2fa8486465` and new compiler `b15abc64d0` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.601× → 1.615× | -0.8% | 1/10 | 1.830× → 1.804× | +1.5% | 0/10 |
| Stock | 1.535× → 1.511× | +1.6% | 2/10 | 1.528× → 1.500× | +1.8% | 2/10 |
| Large | 1.447× → 1.409× | +2.7% | 1/10 | 1.501× → 1.464× | +2.6% | 1/10 |
| Optimization | 1.526× → 1.509× | +1.1% | 4/30 | 1.613× → 1.582× | +2.0% | 3/30 |
| Holdout | 3.692× → 3.691× | 0.0% | 1/9 | 3.710× → 3.729× | -0.5% | 1/9 |
| All 39 | 1.871× → 1.855× | +0.9% | 5/39 | 1.955× → 1.928× | +1.4% | 4/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.423× | 2.410× | 2.304× to 2.494× | +0.5% | -2.1% to +5.4% |
| Radix Sort, small | 2.310× | 2.305× | 2.271× to 2.340× | +0.2% | -0.9% to +2.1% |
| Radix Sort, large | 2.145× | 2.145× | 2.135× to 2.159× | 0.0% | -0.7% to +0.6% |
| MD Grid, small | 2.058× | 2.094× | 2.052× to 2.192× | -1.7% | -7.7% to +3.3% |
| SpMV ELLPACK, stock | 2.060× | 2.035× | 1.899× to 2.291× | +1.2% | -10.9% to +10.1% |
| Radix Sort, stock | 1.979× | 1.986× | 1.961× to 2.027× | -0.4% | -1.0% to +1.1% |
| Merge Sort, small | 1.973× | 1.967× | 1.946× to 1.997× | +0.3% | -1.3% to +1.5% |
| MD KNN, small | 1.886× | 1.858× | 1.789× to 1.943× | +1.5% | -3.0% to +5.5% |
| MD Grid, stock | 1.754× | 1.803× | 1.702× to 1.872× | -2.7% | -7.2% to +5.7% |
| SpMV ELLPACK, small | 1.643× | 1.728× | 1.639× to 1.848× | -4.9% | -9.5% to +2.5% |
| SpMV CRS, stock | 1.609× | 1.703× | 1.565× to 1.873× | -5.5% | -13.9% to +1.4% |
| Backprop, small | 1.657× | 1.657× | 1.651× to 1.673× | 0.0% | -0.8% to +0.5% |
| Backprop, stock | 1.641× | 1.641× | 1.636× to 1.645× | 0.0% | -0.2% to +0.3% |
| Backprop, large | 1.636× | 1.634× | 1.633× to 1.637× | +0.1% | -0.1% to +0.2% |
| Merge Sort, stock | 1.614× | 1.613× | 1.575× to 1.627× | 0.0% | -1.8% to +2.0% |
| SpMV ELLPACK, large | 1.572× | 1.599× | 1.523× to 1.670× | -1.7% | -3.9% to +1.0% |
| MD Grid, large | 1.664× | 1.587× | 1.533× to 1.673× | +4.8% | -4.7% to +8.6% |
| SpMV CRS, small | 1.538× | 1.584× | 1.463× to 1.713× | -2.9% | -9.2% to +4.1% |
| Needleman–Wunsch, small | 1.553× | 1.581× | 1.527× to 1.626× | -1.8% | -5.0% to +2.7% |
| Merge Sort, large | 1.502× | 1.503× | 1.500× to 1.504× | 0.0% | -0.3% to +0.2% |
| Stencil 2D, large | 1.392× | 1.389× | 1.371× to 1.402× | +0.2% | -1.1% to +2.2% |
| MD KNN, large | 1.362× | 1.363× | 1.346× to 1.389× | -0.1% | -1.9% to +1.6% |
| MD KNN, stock | 1.339× | 1.337× | 1.300× to 1.363× | +0.2% | -2.0% to +2.4% |
| Stencil 3D, large | 1.321× | 1.324× | 1.290× to 1.373× | -0.2% | -4.4% to +2.2% |
| SpMV CRS, large | 1.244× | 1.311× | 1.200× to 1.693× | -5.1% | -26.5% to +9.1% |
| Stencil 2D, small | 1.074× | 1.037× | 0.965× to 1.130× | +3.5% | -5.1% to +9.8% |
| Stencil 3D, small | 0.897× | 0.919× ✓ | 0.863× to 0.963× | -2.4% | -10.9% to +4.2% |
| Needleman–Wunsch, stock | 0.997× | 0.805× ✓ | 0.791× to 0.812× | +23.8% | +22.7% to +25.6% |
| Stencil 3D, stock | 0.735× | 0.727× ✓ | 0.713× to 0.746× | +1.1% | -2.0% to +5.0% |
| Needleman–Wunsch, large | 0.936× | 0.702× ✓ | 0.693× to 0.712× | +33.4% | +31.4% to +35.1% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.711× | 2.777× | 2.710× to 2.858× | -2.4% | -4.7% to -0.3% |
| Stencil 2D, small | 2.500× | 2.389× | 2.270× to 2.590× | +4.6% | -3.5% to +10.9% |
| Radix Sort, small | 2.312× | 2.346× | 2.298× to 2.370× | -1.5% | -2.8% to +0.4% |
| Radix Sort, large | 2.173× | 2.175× | 2.166× to 2.193× | -0.1% | -0.6% to +0.2% |
| Radix Sort, stock | 2.055× | 2.057× | 2.027× to 2.075× | -0.1% | -1.1% to +0.6% |
| MD Grid, small | 2.039× | 1.984× | 1.950× to 2.158× | +2.8% | -6.3% to +10.7% |
| SpMV ELLPACK, stock | 2.039× | 1.940× | 1.853× to 2.106× | +5.1% | -1.0% to +10.0% |
| Needleman–Wunsch, small | 1.988× | 1.920× | 1.829× to 1.981× | +3.5% | +0.5% to +8.9% |
| Merge Sort, small | 1.911× | 1.885× | 1.867× to 1.917× | +1.4% | -0.3% to +2.8% |
| MD Grid, stock | 1.644× | 1.740× | 1.632× to 1.804× | -5.5% | -9.0% to +1.4% |
| MD KNN, small | 1.677× | 1.693× | 1.639× to 1.758× | -0.9% | -3.9% to +2.8% |
| SpMV ELLPACK, small | 1.679× | 1.660× | 1.534× to 1.785× | +1.1% | -4.9% to +7.8% |
| Backprop, small | 1.649× | 1.649× | 1.646× to 1.667× | 0.0% | -1.0% to +0.2% |
| Backprop, stock | 1.643× | 1.645× | 1.640× to 1.649× | -0.1% | -0.3% to +0.1% |
| Backprop, large | 1.633× | 1.635× | 1.633× to 1.637× | -0.1% | -0.2% to +0.1% |
| SpMV CRS, large | 1.611× | 1.625× | 1.576× to 1.718× | -0.9% | -6.2% to +9.4% |
| SpMV ELLPACK, large | 1.600× | 1.618× | 1.540× to 1.722× | -1.1% | -4.2% to +3.8% |
| Stencil 2D, large | 1.596× | 1.611× | 1.591× to 1.645× | -0.9% | -2.6% to +0.9% |
| Merge Sort, stock | 1.577× | 1.571× | 1.558× to 1.599× | +0.4% | -0.5% to +1.1% |
| MD Grid, large | 1.556× | 1.562× | 1.531× to 1.675× | -0.4% | -7.9% to +4.1% |
| SpMV CRS, small | 1.630× | 1.537× | 1.380× to 1.654× | +6.0% | -3.6% to +14.9% |
| Merge Sort, large | 1.498× | 1.497× | 1.495× to 1.499× | 0.0% | -0.1% to +0.1% |
| MD KNN, stock | 1.441× | 1.433× | 1.417× to 1.466× | +0.6% | -0.6% to +1.8% |
| SpMV CRS, stock | 1.336× | 1.365× | 1.299× to 1.476× | -2.1% | -9.9% to +2.1% |
| MD KNN, large | 1.346× | 1.351× | 1.320× to 1.364× | -0.4% | -2.6% to +1.9% |
| Stencil 3D, large | 1.296× | 1.299× | 1.277× to 1.327× | -0.2% | -1.9% to +1.6% |
| Stencil 3D, small | 1.243× | 1.270× | 1.167× to 1.306× | -2.1% | -6.3% to +4.6% |
| Needleman–Wunsch, stock | 1.099× | 0.873× ✓ | 0.866× to 0.892× | +25.8% | +23.8% to +27.9% |
| Needleman–Wunsch, large | 0.980× | 0.730× ✓ | 0.718× to 0.738× | +34.3% | +32.3% to +35.6% |
| Stencil 3D, stock | 0.676× | 0.678× ✓ | 0.655× to 0.689× | -0.2% | -2.7% to +3.3% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.569× | 11.800× | 11.005× to 12.374× | -2.0% | -3.9% to +2.0% |
| FFT | 9.263× | 9.291× | 9.122× to 9.523× | -0.3% | -1.7% to +1.4% |
| Viterbi | 8.573× | 8.569× | 8.371× to 8.645× | 0.0% | -0.2% to +0.3% |
| FFT Transpose | 6.906× | 6.885× | 6.769× to 7.000× | +0.3% | -1.5% to +2.4% |
| BFS Queue | 3.719× | 3.672× | 3.525× to 3.770× | +1.3% | -2.0% to +4.4% |
| BFS Bulk | 3.004× | 3.000× | 2.912× to 3.063× | +0.1% | -1.6% to +3.4% |
| GEMM Blocked | 2.939× | 2.963× | 2.918× to 2.995× | -0.8% | -2.4% to +0.9% |
| KMP | 2.242× | 2.217× | 2.177× to 2.269× | +1.1% | -1.2% to +2.0% |
| GEMM Cubic | 0.273× | 0.272× ✓ | 0.268× to 0.276× | +0.5% | -1.5% to +1.8% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.445× | 15.333× | 15.055× to 17.338× | +0.7% | -3.2% to +3.7% |
| FFT | 9.296× | 9.282× | 8.964× to 9.629× | +0.1% | -2.7% to +1.9% |
| Viterbi | 8.639× | 8.654× | 8.422× to 8.759× | -0.2% | -0.7% to +0.2% |
| FFT Transpose | 6.640× | 6.663× | 6.581× to 6.777× | -0.4% | -1.9% to +1.1% |
| BFS Queue | 3.600× | 3.727× | 3.580× to 3.939× | -3.4% | -8.7% to +0.5% |
| BFS Bulk | 2.729× | 2.751× | 2.680× to 2.795× | -0.8% | -3.1% to +2.2% |
| GEMM Blocked | 2.726× | 2.743× | 2.681× to 2.785× | -0.6% | -2.3% to +1.3% |
| KMP | 2.280× | 2.273× | 2.107× to 2.294× | +0.3% | -1.8% to +2.2% |
| GEMM Cubic | 0.265× | 0.266× ✓ | 0.261× to 0.268× | -0.5% | -1.9% to +1.7% |
