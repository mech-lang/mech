# MachSuite matched confidence intervals

Previous compiler `0c3efcc96d` and new compiler `6fddb01d70` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.405× → 1.409× | -0.3% | 1/10 | 1.593× → 1.589× | +0.2% | 0/10 |
| Stock | 1.263× → 1.247× | +1.2% | 3/10 | 1.287× → 1.283× | +0.3% | 3/10 |
| Large | 1.214× → 1.214× | 0.0% | 2/10 | 1.259× → 1.256× | +0.2% | 2/10 |
| Optimization | 1.291× → 1.288× | +0.3% | 6/30 | 1.372× → 1.368× | +0.3% | 5/30 |
| Holdout | 3.636× → 3.640× | -0.1% | 1/9 | 3.716× → 3.721× | -0.1% | 1/9 |
| All 39 | 1.640× → 1.637× | +0.2% | 7/39 | 1.727× → 1.724× | +0.2% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.152× | 2.215× | 2.108× to 2.302× | -2.8% | -4.8% to 0.0% |
| MD Grid, small | 2.128× | 1.978× | 1.868× to 2.199× | +7.6% | -5.5% to +15.5% |
| MD KNN, small | 1.631× | 1.674× | 1.569× to 1.754× | -2.5% | -6.6% to +4.5% |
| SpMV CRS, stock | 1.732× | 1.661× | 1.472× to 1.842× | +4.3% | -3.9% to +12.9% |
| SpMV CRS, small | 1.552× | 1.626× | 1.460× to 1.734× | -4.6% | -14.1% to +2.8% |
| Backprop, small | 1.668× | 1.605× | 1.601× to 1.620× | +3.9% | +2.5% to +4.4% |
| Backprop, stock | 1.639× | 1.597× | 1.594× to 1.601× | +2.6% | +2.4% to +2.8% |
| Backprop, large | 1.637× | 1.590× | 1.588× to 1.592× | +2.9% | +2.8% to +3.1% |
| Radix Sort, small | 1.566× | 1.581× | 1.554× to 1.611× | -0.9% | -2.3% to +1.6% |
| MD Grid, stock | 1.615× | 1.557× | 1.462× to 1.648× | +3.8% | -7.4% to +11.0% |
| MD Grid, large | 1.519× | 1.527× | 1.381× to 1.547× | -0.6% | -11.7% to +7.1% |
| SpMV CRS, large | 1.451× | 1.507× | 1.264× to 1.640× | -3.7% | -23.8% to +23.6% |
| SpMV ELLPACK, small | 1.473× | 1.474× | 1.359× to 1.557× | 0.0% | -5.9% to +6.6% |
| SpMV ELLPACK, stock | 1.492× | 1.459× | 1.381× to 1.590× | +2.2% | -5.8% to +8.5% |
| Needleman–Wunsch, small | 1.397× | 1.397× | 1.367× to 1.428× | 0.0% | -2.3% to +2.4% |
| Radix Sort, large | 1.398× | 1.396× | 1.384× to 1.410× | +0.1% | -1.0% to +0.9% |
| Stencil 2D, large | 1.377× | 1.353× | 1.331× to 1.412× | +1.8% | -2.0% to +4.0% |
| Stencil 3D, large | 1.317× | 1.347× | 1.318× to 1.440× | -2.2% | -9.1% to -0.1% |
| Radix Sort, stock | 1.271× | 1.263× | 1.248× to 1.273× | +0.6% | -0.6% to +1.6% |
| SpMV ELLPACK, large | 1.263× | 1.222× | 1.170× to 1.299× | +3.4% | -6.1% to +11.1% |
| Merge Sort, small | 1.166× | 1.175× | 1.136× to 1.219× | -0.8% | -4.6% to +3.3% |
| MD KNN, large | 1.117× | 1.131× | 1.113× to 1.145× | -1.2% | -2.6% to +0.7% |
| MD KNN, stock | 1.152× | 1.123× | 1.110× to 1.150× | +2.6% | +0.4% to +3.7% |
| Stencil 2D, small | 1.057× | 1.094× | 1.027× to 1.144× | -3.4% | -8.7% to +4.5% |
| Stencil 3D, small | 0.841× | 0.856× ✓ | 0.806× to 0.915× | -1.8% | -6.8% to +6.5% |
| Merge Sort, stock | 0.827× | 0.828× ✓ | 0.817× to 0.844× | -0.1% | -2.2% to +1.5% |
| Needleman–Wunsch, stock | 0.787× | 0.794× ✓ | 0.782× to 0.803× | -0.9% | -1.8% to +0.9% |
| Merge Sort, large | 0.777× | 0.777× ✓ | 0.775× to 0.780× | 0.0% | -0.5% to +0.5% |
| Stencil 3D, stock | 0.736× | 0.733× ✓ | 0.710× to 0.757× | +0.4% | -2.5% to +3.8% |
| Needleman–Wunsch, large | 0.694× | 0.697× ✓ | 0.691× to 0.703× | -0.5% | -1.2% to +0.3% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.588× | 2.764× | 2.422× to 2.942× | -6.4% | -11.1% to +2.2% |
| Stencil 2D, stock | 2.500× | 2.476× | 2.419× to 2.573× | +1.0% | -1.9% to +5.2% |
| MD Grid, small | 2.071× | 1.984× | 1.875× to 2.166× | +4.4% | -8.3% to +11.5% |
| SpMV ELLPACK, stock | 2.010× | 1.869× | 1.752× to 1.990× | +7.6% | +1.1% to +13.5% |
| Needleman–Wunsch, small | 1.736× | 1.733× | 1.710× to 1.812× | +0.2% | -3.7% to +4.9% |
| Radix Sort, small | 1.623× | 1.607× | 1.568× to 1.640× | +0.9% | -1.3% to +3.8% |
| Backprop, small | 1.657× | 1.602× | 1.597× to 1.618× | +3.4% | +2.2% to +4.5% |
| Stencil 2D, large | 1.609× | 1.601× | 1.585× to 1.639× | +0.5% | -0.7% to +2.6% |
| Backprop, stock | 1.644× | 1.597× | 1.594× to 1.600× | +3.0% | +2.7% to +3.2% |
| Backprop, large | 1.637× | 1.590× | 1.588× to 1.592× | +2.9% | +2.8% to +3.0% |
| SpMV CRS, large | 1.589× | 1.528× | 1.480× to 1.599× | +4.0% | -0.9% to +10.0% |
| SpMV CRS, small | 1.501× | 1.518× | 1.380× to 1.636× | -1.1% | -6.7% to +12.3% |
| MD Grid, large | 1.516× | 1.513× | 1.503× to 1.531× | +0.2% | -1.5% to +1.4% |
| MD KNN, small | 1.530× | 1.507× | 1.448× to 1.561× | +1.5% | -1.9% to +5.7% |
| SpMV ELLPACK, large | 1.423× | 1.488× | 1.388× to 1.601× | -4.4% | -10.1% to +3.9% |
| SpMV ELLPACK, small | 1.404× | 1.485× | 1.364× to 1.600× | -5.4% | -12.5% to +4.8% |
| SpMV CRS, stock | 1.398× | 1.476× | 1.370× to 1.750× | -5.3% | -19.4% to +4.0% |
| Radix Sort, large | 1.388× | 1.393× | 1.387× to 1.405× | -0.4% | -1.2% to +0.6% |
| MD Grid, stock | 1.379× | 1.393× | 1.378× to 1.581× | -1.0% | -12.9% to +0.5% |
| Radix Sort, stock | 1.306× | 1.310× | 1.302× to 1.326× | -0.3% | -1.4% to +0.3% |
| Stencil 3D, large | 1.299× | 1.302× | 1.287× to 1.325× | -0.2% | -1.9% to +2.3% |
| MD KNN, stock | 1.236× | 1.233× | 1.197× to 1.259× | +0.2% | -2.5% to +2.8% |
| Stencil 3D, small | 1.189× | 1.148× | 1.027× to 1.200× | +3.5% | -3.4% to +14.1% |
| MD KNN, large | 1.093× | 1.099× | 1.078× to 1.113× | -0.5% | -2.1% to +1.3% |
| Merge Sort, small | 1.098× | 1.077× | 1.065× to 1.092× | +1.9% | -0.8% to +4.4% |
| Needleman–Wunsch, stock | 0.884× | 0.889× ✓ | 0.872× to 0.908× | -0.5% | -2.1% to +1.7% |
| Merge Sort, stock | 0.817× | 0.810× ✓ | 0.801× to 0.821× | +0.9% | -1.2% to +2.2% |
| Merge Sort, large | 0.771× | 0.770× ✓ | 0.769× to 0.773× | 0.0% | -0.4% to +0.4% |
| Needleman–Wunsch, large | 0.730× | 0.730× ✓ | 0.722× to 0.735× | 0.0% | -0.7% to +1.0% |
| Stencil 3D, stock | 0.672× | 0.683× ✓ | 0.669× to 0.697× | -1.7% | -3.8% to +1.5% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 10.577× | 10.685× | 9.933× to 11.628× | -1.0% | -3.0% to +2.8% |
| FFT | 9.253× | 9.239× | 9.087× to 9.431× | +0.1% | -0.8% to +1.3% |
| Viterbi | 8.428× | 8.414× | 8.270× to 8.667× | +0.2% | -0.2% to +0.3% |
| FFT Transpose | 6.811× | 6.731× | 6.636× to 6.835× | +1.2% | +0.2% to +2.5% |
| BFS Queue | 3.685× | 3.690× | 3.572× to 3.778× | -0.1% | -3.3% to +2.7% |
| BFS Bulk | 2.996× | 3.013× | 2.891× to 3.096× | -0.6% | -3.7% to +3.7% |
| GEMM Blocked | 2.938× | 2.946× | 2.913× to 2.983× | -0.3% | -1.8% to +0.7% |
| KMP | 2.212× | 2.221× | 1.582× to 2.262× | -0.4% | -0.8% to +0.4% |
| GEMM Cubic | 0.275× | 0.276× ✓ | 0.272× to 0.279× | -0.2% | -1.1% to +1.4% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.333× | 15.500× | 13.505× to 15.835× | -1.1% | -3.9% to +2.6% |
| FFT | 9.421× | 9.359× | 9.168× to 9.524× | +0.7% | -0.6% to +1.8% |
| Viterbi | 8.365× | 8.363× | 8.311× to 8.607× | 0.0% | -0.3% to +0.3% |
| FFT Transpose | 6.762× | 6.745× | 6.673× to 6.915× | +0.2% | -1.8% to +1.7% |
| BFS Queue | 3.597× | 3.574× | 3.473× to 3.788× | +0.6% | -4.0% to +4.8% |
| GEMM Blocked | 2.787× | 2.789× | 2.761× to 2.825× | -0.1% | -1.1% to +0.9% |
| BFS Bulk | 2.754× | 2.776× | 2.660× to 2.849× | -0.8% | -3.1% to +2.0% |
| KMP | 2.239× | 2.235× | 2.118× to 2.271× | +0.2% | -0.1% to +1.4% |
| GEMM Cubic | 0.268× | 0.270× ✓ | 0.267× to 0.273× | -1.0% | -2.2% to +0.7% |
