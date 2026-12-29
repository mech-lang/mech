# MachSuite matched confidence intervals

Previous compiler `d010195f68` and new compiler `4b2568542d` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.586× → 1.591× | -0.3% | 1/10 | 1.772× → 1.766× | +0.3% | 0/10 |
| Stock | 1.443× → 1.450× | -0.4% | 2/10 | 1.441× → 1.490× | -3.3% | 2/10 |
| Large | 1.443× → 1.356× | +6.4% | 1/10 | 1.446× → 1.479× | -2.2% | 1/10 |
| Optimization | 1.490× → 1.462× | +1.9% | 4/30 | 1.546× → 1.573× | -1.7% | 3/30 |
| Holdout | 3.549× → 3.554× | -0.1% | 1/9 | 3.531× → 3.519× | +0.3% | 1/9 |
| All 39 | 1.820× → 1.795× | +1.4% | 5/39 | 1.870× → 1.894× | -1.3% | 4/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.454× | 2.440× | 2.281× to 2.500× | +0.5% | -2.1% to +6.4% |
| MD Grid, small | 2.130× | 2.164× | 2.075× to 2.289× | -1.6% | -7.1% to +6.5% |
| Radix Sort, small | 2.036× | 2.042× | 2.002× to 2.093× | -0.3% | -2.0% to +1.7% |
| Merge Sort, small | 1.976× | 2.003× | 1.953× to 2.042× | -1.4% | -2.7% to +0.6% |
| MD KNN, small | 1.854× | 1.854× | 1.798× to 1.970× | 0.0% | -5.6% to +4.0% |
| Radix Sort, large | 1.844× | 1.851× | 1.838× to 1.881× | -0.4% | -1.2% to +0.3% |
| SpMV CRS, stock | 1.698× | 1.815× | 1.621× to 1.932× | -6.5% | -13.3% to +2.0% |
| MD Grid, stock | 1.722× | 1.747× | 1.705× to 1.806× | -1.5% | -4.7% to +5.2% |
| Radix Sort, stock | 1.726× | 1.728× | 1.700× to 1.764× | -0.1% | -2.5% to +1.7% |
| SpMV CRS, small | 1.676× | 1.725× | 1.580× to 1.806× | -2.8% | -12.7% to +7.6% |
| Backprop, small | 1.647× | 1.650× | 1.646× to 1.653× | -0.2% | -2.5% to +0.2% |
| Backprop, stock | 1.638× | 1.639× | 1.630× to 1.643× | 0.0% | -0.2% to +0.5% |
| Backprop, large | 1.631× | 1.633× | 1.632× to 1.635× | -0.1% | -0.3% to 0.0% |
| Merge Sort, stock | 1.632× | 1.626× | 1.588× to 1.647× | +0.4% | -1.5% to +2.6% |
| SpMV ELLPACK, small | 1.757× | 1.600× | 1.513× to 1.720× | +9.8% | +0.9% to +14.6% |
| MD Grid, large | 1.581× | 1.585× | 1.551× to 1.667× | -0.3% | -5.2% to +3.0% |
| Merge Sort, large | 1.507× | 1.507× | 1.502× to 1.575× | 0.0% | -0.2% to +0.3% |
| SpMV ELLPACK, stock | 1.578× | 1.491× | 1.417× to 1.589× | +5.8% | -2.2% to +11.8% |
| Stencil 2D, large | 1.405× | 1.415× | 1.387× to 1.449× | -0.7% | -4.0% to +2.0% |
| Needleman–Wunsch, small | 1.379× | 1.386× | 1.359× to 1.420× | -0.5% | -3.1% to +1.5% |
| MD KNN, large | 1.364× | 1.349× | 1.327× to 1.392× | +1.1% | -2.3% to +3.5% |
| MD KNN, stock | 1.307× | 1.333× | 1.309× to 1.365× | -2.0% | -3.8% to +1.3% |
| SpMV ELLPACK, large | 2.170× | 1.308× | 1.227× to 1.405× | +66.0% | +53.9% to +76.5% |
| Stencil 3D, large | 1.324× | 1.300× | 1.279× to 1.327× | +1.9% | -0.3% to +3.1% |
| SpMV CRS, large | 1.427× | 1.281× | 1.219× to 1.621× | +11.4% | -17.8% to +31.2% |
| Stencil 2D, small | 1.079× | 1.138× | 1.048× to 1.206× | -5.2% | -9.6% to +4.3% |
| Stencil 3D, small | 0.881× | 0.881× ✓ | 0.841× to 0.940× | 0.0% | -5.8% to +4.3% |
| Needleman–Wunsch, stock | 0.800× | 0.804× ✓ | 0.791× to 0.813× | -0.5% | -1.4% to +1.0% |
| Stencil 3D, stock | 0.719× | 0.720× ✓ | 0.706× to 0.748× | -0.2% | -4.5% to +1.8% |
| Needleman–Wunsch, large | 0.697× | 0.700× ✓ | 0.689× to 0.712× | -0.5% | -2.0% to +1.3% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.700× | 2.733× | 2.680× to 2.853× | -1.2% | -3.3% to +0.6% |
| Stencil 2D, small | 2.616× | 2.527× | 2.217× to 2.645× | +3.5% | -6.8% to +11.0% |
| SpMV ELLPACK, large | 1.819× | 2.084× | 1.977× to 2.158× | -12.7% | -19.1% to +4.1% |
| MD Grid, small | 2.025× | 2.034× | 1.978× to 2.118× | -0.4% | -4.6% to +2.9% |
| Radix Sort, small | 2.029× | 2.027× | 2.000× to 2.063× | +0.1% | -1.4% to +1.6% |
| SpMV ELLPACK, stock | 1.510× | 1.980× | 1.900× to 2.227× | -23.7% | -31.2% to -19.6% |
| Merge Sort, small | 1.939× | 1.927× | 1.864× to 1.963× | +0.6% | -1.3% to +2.4% |
| Radix Sort, large | 1.867× | 1.867× | 1.857× to 1.888× | 0.0% | -0.4% to +0.5% |
| Radix Sort, stock | 1.811× | 1.785× | 1.748× to 1.815× | +1.5% | -0.4% to +3.5% |
| Needleman–Wunsch, small | 1.694× | 1.707× | 1.662× to 1.772× | -0.7% | -3.2% to +3.2% |
| MD Grid, stock | 1.670× | 1.684× | 1.640× to 1.782× | -0.8% | -6.7% to +2.6% |
| Backprop, small | 1.643× | 1.647× | 1.627× to 1.651× | -0.2% | -0.5% to +0.7% |
| MD KNN, small | 1.723× | 1.646× | 1.591× to 1.677× | +4.7% | +0.9% to +8.1% |
| Backprop, stock | 1.642× | 1.640× | 1.633× to 1.643× | +0.1% | -0.2% to +0.5% |
| Backprop, large | 1.631× | 1.632× | 1.631× to 1.634× | -0.1% | -0.3% to 0.0% |
| SpMV CRS, large | 1.493× | 1.620× | 1.528× to 1.816× | -7.8% | -16.8% to -1.9% |
| SpMV CRS, small | 1.539× | 1.616× | 1.491× to 1.720× | -4.8% | -11.6% to +5.0% |
| Stencil 2D, large | 1.615× | 1.612× | 1.588× to 1.645× | +0.1% | -1.2% to +1.5% |
| MD Grid, large | 1.597× | 1.594× | 1.547× to 1.640× | +0.1% | -3.9% to +5.4% |
| Merge Sort, stock | 1.579× | 1.584× | 1.546× to 1.613× | -0.3% | -2.3% to +2.2% |
| SpMV ELLPACK, small | 1.633× | 1.550× | 1.483× to 1.678× | +5.4% | 0.0% to +8.5% |
| Merge Sort, large | 1.498× | 1.498× | 1.495× to 1.563× | 0.0% | -0.1% to +0.2% |
| MD KNN, stock | 1.468× | 1.485× | 1.446× to 1.515× | -1.2% | -2.7% to +1.2% |
| SpMV CRS, stock | 1.363× | 1.412× | 1.346× to 1.549× | -3.5% | -12.4% to +6.5% |
| MD KNN, large | 1.318× | 1.321× | 1.298× to 1.342× | -0.2% | -2.4% to +1.5% |
| Stencil 3D, large | 1.311× | 1.311× | 1.285× to 1.328× | 0.0% | -1.7% to +1.4% |
| Stencil 3D, small | 1.216× | 1.270× | 1.189× to 1.342× | -4.2% | -9.4% to +2.3% |
| Needleman–Wunsch, stock | 0.900× | 0.898× ✓ | 0.878× to 0.915× | +0.2% | -2.5% to +2.0% |
| Needleman–Wunsch, large | 0.724× | 0.731× ✓ | 0.722× to 0.742× | -1.0% | -2.6% to +1.1% |
| Stencil 3D, stock | 0.672× | 0.677× ✓ | 0.665× to 0.695× | -0.7% | -3.4% to +1.5% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.288× | 9.170× | 8.972× to 9.394× | +1.3% | -1.3% to +3.3% |
| Viterbi | 8.658× | 8.666× | 8.581× to 8.765× | -0.1% | -0.3% to +0.4% |
| AES | 8.389× | 8.333× | 7.738× to 9.244× | +0.7% | -3.2% to +5.1% |
| FFT Transpose | 6.716× | 6.887× | 6.690× to 6.989× | -2.5% | -4.2% to -1.2% |
| BFS Queue | 3.709× | 3.705× | 3.597× to 3.824× | +0.1% | -3.0% to +2.6% |
| BFS Bulk | 2.991× | 3.005× | 2.887× to 3.142× | -0.4% | -6.0% to +3.3% |
| GEMM Blocked | 2.935× | 2.931× | 2.877× to 2.980× | +0.1% | -2.3% to +2.1% |
| KMP | 2.256× | 2.256× | 2.172× to 2.329× | 0.0% | -2.9% to +2.2% |
| GEMM Cubic | 0.268× | 0.269× ✓ | 0.264× to 0.273× | -0.4% | -2.4% to +1.2% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.712× | 9.783× | 9.100× to 10.762× | -0.7% | -4.9% to +2.2% |
| FFT | 9.239× | 9.368× | 9.095× to 9.567× | -1.4% | -2.8% to +1.0% |
| Viterbi | 8.635× | 8.641× | 8.478× to 8.745× | -0.1% | -0.5% to +0.3% |
| FFT Transpose | 6.640× | 6.620× | 6.492× to 6.748× | +0.3% | -2.4% to +1.8% |
| BFS Queue | 3.762× | 3.690× | 3.592× to 3.797× | +1.9% | -2.3% to +7.2% |
| GEMM Blocked | 2.738× | 2.738× | 2.690× to 2.777× | 0.0% | -2.3% to +1.8% |
| BFS Bulk | 2.734× | 2.681× | 2.618× to 2.725× | +2.0% | -1.0% to +3.6% |
| KMP | 2.258× | 2.232× | 2.177× to 2.301× | +1.2% | -1.8% to +3.4% |
| GEMM Cubic | 0.261× | 0.261× ✓ | 0.258× to 0.270× | -0.1% | -2.7% to +1.8% |
