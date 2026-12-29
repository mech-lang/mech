# MachSuite matched confidence intervals

Previous compiler `117add23f5` and new compiler `15c40902f2` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.564× → 1.531× | +2.1% | 1/10 | 1.736× → 1.701× | +2.0% | 0/10 |
| Stock | 1.421× → 1.390× | +2.2% | 2/10 | 1.534× → 1.495× | +2.6% | 2/10 |
| Large | 1.403× → 1.388× | +1.1% | 1/10 | 1.421× → 1.379× | +3.0% | 1/10 |
| Optimization | 1.461× → 1.435× | +1.8% | 4/30 | 1.559× → 1.520× | +2.6% | 3/30 |
| Holdout | 3.681× → 3.680× | 0.0% | 1/9 | 3.712× → 3.701× | +0.3% | 1/9 |
| All 39 | 1.808× → 1.783× | +1.4% | 5/39 | 1.904× → 1.866× | +2.0% | 4/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.385× | 2.392× | 2.299× to 2.462× | -0.3% | -3.1% to +3.8% |
| MD Grid, small | 2.100× | 2.131× | 2.028× to 2.231× | -1.4% | -6.6% to +4.5% |
| Radix Sort, small | 2.045× | 2.038× | 2.003× to 2.060× | +0.3% | -0.7% to +2.4% |
| SpMV ELLPACK, large | 2.027× | 2.022× | 1.949× to 2.153× | +0.3% | -4.9% to +3.5% |
| Radix Sort, large | 1.843× | 1.844× | 1.835× to 1.857× | -0.1% | -0.7% to +0.7% |
| MD KNN, small | 1.755× | 1.741× | 1.664× to 1.808× | +0.8% | -2.5% to +3.8% |
| MD Grid, stock | 1.765× | 1.737× | 1.684× to 1.795× | +1.6% | -3.1% to +7.1% |
| SpMV CRS, stock | 1.662× | 1.719× | 1.579× to 1.831× | -3.4% | -9.7% to +1.0% |
| Radix Sort, stock | 1.705× | 1.709× | 1.692× to 1.726× | -0.2% | -1.4% to +1.1% |
| SpMV ELLPACK, small | 1.695× | 1.680× | 1.595× to 1.806× | +0.9% | -5.8% to +8.7% |
| Backprop, small | 1.667× | 1.671× | 1.651× to 1.676× | -0.2% | -1.1% to +1.2% |
| Backprop, stock | 1.642× | 1.640× | 1.638× to 1.644× | +0.1% | -0.2% to +0.3% |
| Backprop, large | 1.636× | 1.636× | 1.634× to 1.638× | 0.0% | -0.2% to +0.2% |
| SpMV ELLPACK, stock | 1.602× | 1.627× | 1.495× to 1.774× | -1.6% | -11.7% to +9.5% |
| SpMV CRS, small | 1.472× | 1.559× | 1.411× to 1.749× | -5.6% | -15.2% to +6.4% |
| MD Grid, large | 1.555× | 1.555× | 1.526× to 1.674× | 0.0% | -7.2% to +2.9% |
| Merge Sort, small | 2.012× | 1.525× | 1.504× to 1.561× | +31.9% | +29.1% to +33.7% |
| SpMV CRS, large | 1.300× | 1.443× | 1.219× to 1.628× | -9.9% | -22.6% to +9.5% |
| Stencil 2D, large | 1.425× | 1.431× | 1.385× to 1.504× | -0.4% | -6.5% to +2.9% |
| Needleman–Wunsch, small | 1.382× | 1.401× | 1.371× to 1.440× | -1.3% | -3.8% to +1.5% |
| Stencil 3D, large | 1.304× | 1.326× | 1.311× to 1.380× | -1.7% | -5.0% to +0.5% |
| MD KNN, large | 1.224× | 1.236× | 1.208× to 1.254× | -0.9% | -3.6% to +2.1% |
| Merge Sort, stock | 1.635× | 1.235× | 1.216× to 1.246× | +32.4% | +30.8% to +33.4% |
| Merge Sort, large | 1.505× | 1.182× | 1.180× to 1.184× | +27.3% | +27.1% to +27.5% |
| MD KNN, stock | 1.163× | 1.166× | 1.144× to 1.203× | -0.2% | -3.2% to +3.3% |
| Stencil 2D, small | 1.076× | 1.086× | 1.029× to 1.149× | -0.9% | -9.0% to +7.1% |
| Stencil 3D, small | 0.932× | 0.924× ✓ | 0.886× to 0.993× | +0.8% | -7.0% to +5.9% |
| Needleman–Wunsch, stock | 0.789× | 0.792× ✓ | 0.780× to 0.806× | -0.4% | -2.0% to +0.6% |
| Stencil 3D, stock | 0.714× | 0.725× ✓ | 0.712× to 0.763× | -1.5% | -6.3% to +2.4% |
| Needleman–Wunsch, large | 0.701× | 0.700× ✓ | 0.689× to 0.707× | +0.1% | -0.9% to +1.6% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.880× | 2.930× | 2.745× to 3.158× | -1.7% | -8.9% to +5.1% |
| Stencil 2D, stock | 2.717× | 2.767× | 2.682× to 2.840× | -1.8% | -4.2% to +1.2% |
| Stencil 2D, small | 2.513× | 2.513× | 2.314× to 2.675× | 0.0% | -6.5% to +7.0% |
| Radix Sort, small | 2.038× | 2.029× | 1.993× to 2.043× | +0.4% | -0.8% to +2.1% |
| MD Grid, small | 1.994× | 2.005× | 1.967× to 2.044× | -0.6% | -2.9% to +2.9% |
| Radix Sort, large | 1.875× | 1.863× | 1.849× to 1.873× | +0.6% | -0.1% to +1.3% |
| Needleman–Wunsch, small | 1.758× | 1.801× | 1.758× to 1.845× | -2.4% | -5.4% to +2.8% |
| Radix Sort, stock | 1.799× | 1.776× | 1.756× to 1.800× | +1.3% | +0.1% to +2.0% |
| MD Grid, stock | 1.745× | 1.727× | 1.630× to 1.823× | +1.1% | -7.0% to +7.9% |
| Backprop, small | 1.658× | 1.669× | 1.651× to 1.672× | -0.7% | -1.2% to +0.9% |
| SpMV CRS, large | 1.611× | 1.667× | 1.592× to 1.849× | -3.3% | -12.8% to +20.6% |
| Backprop, stock | 1.643× | 1.643× | 1.640× to 1.645× | 0.0% | -0.3% to +0.1% |
| Backprop, large | 1.635× | 1.633× | 1.632× to 1.637× | +0.1% | -0.2% to +0.2% |
| MD Grid, large | 1.668× | 1.626× | 1.557× to 1.676× | +2.6% | -5.4% to +7.2% |
| Stencil 2D, large | 1.626× | 1.609× | 1.586× to 1.638× | +1.1% | -0.5% to +2.1% |
| MD KNN, small | 1.570× | 1.609× | 1.546× to 1.649× | -2.4% | -5.9% to +1.0% |
| SpMV CRS, small | 1.481× | 1.537× | 1.455× to 1.630× | -3.7% | -9.2% to +4.9% |
| SpMV ELLPACK, small | 1.516× | 1.484× | 1.403× to 1.745× | +2.2% | -4.1% to +9.9% |
| SpMV ELLPACK, large | 1.547× | 1.484× | 1.325× to 1.549× | +4.2% | -1.6% to +16.2% |
| Merge Sort, small | 1.934× | 1.469× | 1.446× to 1.488× | +31.7% | +29.7% to +34.2% |
| MD KNN, stock | 1.405× | 1.442× | 1.311× to 1.559× | -2.6% | -12.1% to +14.5% |
| SpMV CRS, stock | 1.346× | 1.308× | 1.269× to 1.398× | +2.9% | -4.9% to +15.8% |
| Stencil 3D, large | 1.307× | 1.300× | 1.276× to 1.312× | +0.6% | -0.7% to +2.3% |
| Stencil 3D, small | 1.224× | 1.224× | 1.143× to 1.297× | 0.0% | -7.3% to +7.8% |
| Merge Sort, stock | 1.592× | 1.212× | 1.200× to 1.229× | +31.4% | +29.8% to +32.2% |
| Merge Sort, large | 1.497× | 1.176× | 1.175× to 1.179× | +27.3% | +27.0% to +27.4% |
| MD KNN, large | 1.135× | 1.129× | 1.108× to 1.140× | +0.5% | -1.4% to +3.3% |
| Needleman–Wunsch, stock | 0.895× | 0.898× ✓ | 0.874× to 0.911× | -0.3% | -2.0% to +1.5% |
| Needleman–Wunsch, large | 0.732× | 0.733× ✓ | 0.722× to 0.740× | -0.2% | -1.4% to +0.7% |
| Stencil 3D, stock | 0.666× | 0.667× ✓ | 0.661× to 0.689× | -0.3% | -3.2% to +1.5% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.609× | 11.610× | 10.792× to 12.529× | 0.0% | -3.6% to +3.3% |
| FFT | 9.138× | 9.041× | 8.947× to 9.368× | +1.1% | -0.7% to +2.2% |
| Viterbi | 8.599× | 8.604× | 8.398× to 8.694× | -0.1% | -0.2% to +0.4% |
| FFT Transpose | 6.703× | 6.710× | 6.608× to 6.915× | -0.1% | -2.4% to +2.7% |
| BFS Queue | 3.820× | 3.769× | 3.590× to 3.880× | +1.4% | -2.6% to +5.7% |
| BFS Bulk | 3.004× | 3.039× | 2.914× to 3.098× | -1.2% | -4.8% to +2.4% |
| GEMM Blocked | 2.891× | 2.917× | 2.887× to 2.957× | -0.9% | -2.2% to +0.6% |
| KMP | 2.272× | 2.266× | 2.118× to 2.314× | +0.3% | -1.3% to +4.4% |
| GEMM Cubic | 0.269× | 0.270× ✓ | 0.266× to 0.277× | -0.1% | -2.4% to +1.8% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.223× | 15.279× | 13.639× to 15.667× | -0.4% | -2.6% to +3.3% |
| FFT | 9.148× | 9.101× | 8.907× to 9.238× | +0.5% | -1.1% to +2.8% |
| Viterbi | 8.543× | 8.540× | 8.373× to 8.705× | 0.0% | -0.4% to +0.4% |
| FFT Transpose | 6.743× | 6.692× | 6.578× to 6.808× | +0.8% | -1.6% to +2.9% |
| BFS Queue | 3.596× | 3.606× | 3.437× to 3.784× | -0.3% | -4.6% to +3.5% |
| GEMM Blocked | 2.785× | 2.775× | 2.712× to 2.840× | +0.3% | -1.7% to +2.0% |
| BFS Bulk | 2.754× | 2.728× | 2.687× to 2.809× | +1.0% | -2.2% to +2.1% |
| KMP | 2.270× | 2.239× | 2.186× to 2.284× | +1.4% | -0.5% to +3.0% |
| GEMM Cubic | 0.267× | 0.268× ✓ | 0.264× to 0.271× | -0.5% | -2.0% to +2.5% |
