# MachSuite matched confidence intervals

Previous compiler `4b2568542d` and new compiler `ceaae4b4a4` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.580× → 1.561× | +1.2% | 0/10 | 1.750× → 1.726× | +1.3% | 0/10 |
| Stock | 1.443× → 1.438× | +0.4% | 2/10 | 1.492× → 1.473× | +1.3% | 2/10 |
| Large | 1.377× → 1.361× | +1.2% | 1/10 | 1.418× → 1.403× | +1.0% | 1/10 |
| Optimization | 1.464× → 1.451× | +0.9% | 3/30 | 1.547× → 1.528× | +1.2% | 3/30 |
| Holdout | 3.655× → 3.663× | -0.2% | 1/9 | 3.720× → 3.707× | +0.3% | 1/9 |
| All 39 | 1.808× → 1.796× | +0.7% | 4/39 | 1.894× → 1.875× | +1.0% | 4/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.298× | 2.298× | 2.166× to 2.417× | 0.0% | -2.7% to +3.0% |
| MD Grid, small | 2.139× | 2.158× | 2.031× to 2.312× | -0.9% | -7.7% to +6.6% |
| Radix Sort, small | 2.005× | 2.003× | 1.974× to 2.037× | +0.1% | -1.9% to +1.7% |
| Merge Sort, small | 1.988× | 2.000× | 1.961× to 2.036× | -0.6% | -2.3% to +1.5% |
| SpMV CRS, stock | 1.731× | 1.857× | 1.710× to 1.965× | -6.8% | -12.3% to +1.0% |
| Radix Sort, large | 1.839× | 1.834× | 1.818× to 1.843× | +0.3% | -0.3% to +1.3% |
| MD Grid, stock | 1.759× | 1.827× | 1.720× to 1.868× | -3.7% | -8.3% to +5.7% |
| Radix Sort, stock | 1.718× | 1.715× | 1.691× to 1.740× | +0.2% | -0.6% to +1.3% |
| SpMV CRS, small | 1.610× | 1.673× | 1.547× to 1.870× | -3.8% | -13.5% to +6.0% |
| Backprop, small | 1.656× | 1.654× | 1.650× to 1.662× | +0.2% | -0.3% to +0.7% |
| Backprop, stock | 1.637× | 1.639× | 1.635× to 1.643× | -0.1% | -0.3% to +0.2% |
| Backprop, large | 1.635× | 1.633× | 1.631× to 1.634× | +0.2% | 0.0% to +0.3% |
| SpMV ELLPACK, small | 1.686× | 1.600× | 1.500× to 1.704× | +5.3% | -2.5% to +12.7% |
| MD Grid, large | 1.666× | 1.600× | 1.543× to 1.675× | +4.1% | -4.4% to +8.7% |
| Merge Sort, stock | 1.592× | 1.594× | 1.586× to 1.603× | -0.1% | -0.5% to +0.3% |
| MD KNN, small | 1.873× | 1.591× | 1.542× to 1.683× | +17.7% | +10.1% to +20.7% |
| SpMV ELLPACK, stock | 1.573× | 1.557× | 1.429× to 1.793× | +1.0% | -8.6% to +13.2% |
| SpMV ELLPACK, large | 1.554× | 1.533× | 1.443× to 1.593× | +1.4% | -1.4% to +5.4% |
| Merge Sort, large | 1.503× | 1.504× | 1.502× to 1.508× | -0.1% | -0.3% to +0.1% |
| Stencil 2D, large | 1.405× | 1.400× | 1.385× to 1.496× | +0.4% | -5.6% to +2.6% |
| Needleman–Wunsch, small | 1.380× | 1.396× | 1.359× to 1.438× | -1.2% | -4.1% to +2.0% |
| SpMV CRS, large | 1.220× | 1.356× | 1.183× to 1.701× | -10.1% | -28.0% to +10.8% |
| Stencil 3D, large | 1.302× | 1.282× | 1.260× to 1.330× | +1.5% | -1.8% to +5.1% |
| MD KNN, stock | 1.373× | 1.211× | 1.171× to 1.240× | +13.4% | +10.2% to +16.5% |
| MD KNN, large | 1.356× | 1.163× | 1.147× to 1.184× | +16.6% | +13.6% to +18.8% |
| Stencil 2D, small | 1.102× | 1.056× | 0.965× to 1.111× | +4.4% | -1.6% to +11.7% |
| Stencil 3D, small | 0.886× | 0.955× | 0.894× to 1.007× | -7.2% | -12.9% to +1.6% |
| Needleman–Wunsch, stock | 0.800× | 0.795× ✓ | 0.788× to 0.805× | +0.6% | -1.1% to +2.0% |
| Stencil 3D, stock | 0.725× | 0.723× ✓ | 0.708× to 0.781× | +0.2% | -6.9% to +3.3% |
| Needleman–Wunsch, large | 0.694× | 0.695× ✓ | 0.686× to 0.701× | -0.2% | -1.0% to +0.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.750× | 2.775× | 2.662× to 2.904× | -0.9% | -4.7% to +1.8% |
| Stencil 2D, small | 2.417× | 2.556× | 2.367× to 2.750× | -5.5% | -13.4% to -2.2% |
| MD Grid, small | 2.069× | 2.058× | 1.986× to 2.226× | +0.5% | -7.8% to +11.4% |
| Radix Sort, small | 2.042× | 2.027× | 2.000× to 2.055× | +0.8% | -0.6% to +2.3% |
| SpMV ELLPACK, stock | 1.918× | 2.011× | 1.865× to 2.149× | -4.6% | -9.1% to +3.1% |
| Merge Sort, small | 1.917× | 1.911× | 1.896× to 1.940× | +0.3% | -0.9% to +1.9% |
| Radix Sort, large | 1.863× | 1.861× | 1.851× to 1.873× | +0.1% | -0.5% to +0.7% |
| Radix Sort, stock | 1.762× | 1.768× | 1.752× to 1.790× | -0.3% | -1.4% to +0.8% |
| Needleman–Wunsch, small | 1.735× | 1.717× | 1.670× to 1.757× | +1.1% | -1.2% to +5.1% |
| MD Grid, stock | 1.746× | 1.672× | 1.621× to 1.791× | +4.4% | -6.9% to +10.3% |
| Backprop, small | 1.648× | 1.654× | 1.649× to 1.671× | -0.3% | -1.4% to +1.2% |
| Backprop, stock | 1.644× | 1.644× | 1.641× to 1.647× | 0.0% | -0.2% to +0.2% |
| Backprop, large | 1.636× | 1.632× | 1.631× to 1.634× | +0.3% | +0.1% to +0.3% |
| Stencil 2D, large | 1.631× | 1.614× | 1.585× to 1.634× | +1.1% | -0.3% to +3.1% |
| Merge Sort, stock | 1.593× | 1.589× | 1.571× to 1.608× | +0.3% | -0.5% to +0.7% |
| SpMV CRS, large | 1.520× | 1.568× | 1.503× to 1.669× | -3.0% | -8.9% to +3.1% |
| MD Grid, large | 1.547× | 1.552× | 1.531× to 1.667× | -0.4% | -8.0% to +3.7% |
| SpMV ELLPACK, small | 1.500× | 1.500× | 1.434× to 1.649× | 0.0% | -6.4% to +6.9% |
| Merge Sort, large | 1.498× | 1.498× | 1.495× to 1.499× | 0.0% | -0.1% to +0.2% |
| SpMV CRS, small | 1.574× | 1.481× | 1.414× to 1.599× | +6.3% | 0.0% to +15.4% |
| MD KNN, small | 1.717× | 1.481× | 1.433× to 1.546× | +16.0% | +11.2% to +19.2% |
| SpMV ELLPACK, large | 1.483× | 1.465× | 1.424× to 1.524× | +1.2% | -3.9% to +5.6% |
| SpMV CRS, stock | 1.404× | 1.413× | 1.339× to 1.533× | -0.7% | -10.5% to +8.7% |
| Stencil 3D, large | 1.308× | 1.317× | 1.291× to 1.331× | -0.7% | -1.8% to +1.1% |
| MD KNN, stock | 1.497× | 1.303× | 1.263× to 1.352× | +14.9% | +10.5% to +16.9% |
| Stencil 3D, small | 1.184× | 1.236× | 1.166× to 1.324× | -4.3% | -9.2% to +4.4% |
| MD KNN, large | 1.313× | 1.167× | 1.152× to 1.182× | +12.5% | +10.6% to +13.8% |
| Needleman–Wunsch, stock | 0.889× | 0.890× ✓ | 0.879× to 0.903× | -0.1% | -1.4% to +1.2% |
| Needleman–Wunsch, large | 0.734× | 0.737× ✓ | 0.729× to 0.745× | -0.3% | -1.1% to +0.7% |
| Stencil 3D, stock | 0.689× | 0.682× ✓ | 0.672× to 0.707× | +1.0% | -2.4% to +4.9% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 10.720× | 10.756× | 10.034× to 11.800× | -0.3% | -3.2% to +3.1% |
| FFT | 9.354× | 9.320× | 9.126× to 9.496× | +0.4% | -1.5% to +1.9% |
| Viterbi | 8.387× | 8.405× | 8.280× to 8.608× | -0.2% | -0.4% to +0.1% |
| FFT Transpose | 6.753× | 6.757× | 6.653× to 6.907× | 0.0% | -2.4% to +1.6% |
| BFS Queue | 3.845× | 3.812× | 3.687× to 3.968× | +0.9% | -2.5% to +3.9% |
| BFS Bulk | 3.079× | 3.106× | 3.004× to 3.225× | -0.9% | -5.6% to +2.7% |
| GEMM Blocked | 2.910× | 2.915× | 2.866× to 2.966× | -0.2% | -2.3% to +1.4% |
| KMP | 2.231× | 2.224× | 2.133× to 2.276× | +0.3% | -0.5% to +1.3% |
| GEMM Cubic | 0.266× | 0.271× ✓ | 0.268× to 0.275× | -1.8% | -3.2% to +0.5% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.279× | 15.223× | 13.589× to 15.779× | +0.4% | -2.8% to +3.3% |
| FFT | 9.201× | 9.286× | 9.143× to 9.502× | -0.9% | -3.5% to +0.7% |
| Viterbi | 8.413× | 8.419× | 8.353× to 8.713× | -0.1% | -0.3% to +0.1% |
| FFT Transpose | 6.708× | 6.648× | 6.546× to 6.790× | +0.9% | -0.7% to +2.7% |
| BFS Queue | 3.758× | 3.697× | 3.572× to 3.836× | +1.6% | -2.5% to +6.9% |
| GEMM Blocked | 2.806× | 2.785× | 2.716× to 2.818× | +0.7% | -0.6% to +2.3% |
| BFS Bulk | 2.717× | 2.700× | 2.669× to 2.786× | +0.6% | -2.7% to +3.2% |
| KMP | 2.240× | 2.240× | 2.085× to 2.290× | 0.0% | -1.9% to +1.1% |
| GEMM Cubic | 0.268× | 0.269× ✓ | 0.266× to 0.272× | -0.2% | -2.1% to +1.4% |
