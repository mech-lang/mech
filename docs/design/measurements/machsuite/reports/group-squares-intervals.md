# MachSuite matched confidence intervals

Previous compiler `f0f31cff3e` and new compiler `0bf4cc36bf` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.313× → 1.319× | -0.4% | 1/10 | 1.443× → 1.434× | +0.6% | 0/10 |
| Stock | 1.236× → 1.213× | +1.9% | 3/10 | 1.198× → 1.163× | +3.0% | 3/10 |
| Large | 1.084× → 1.088× | -0.3% | 3/10 | 1.151× → 1.149× | +0.1% | 3/10 |
| Optimization | 1.207× → 1.203× | +0.4% | 7/30 | 1.258× → 1.242× | +1.3% | 6/30 |
| Holdout | 3.304× → 3.298× | +0.2% | 1/9 | 3.330× → 3.327× | +0.1% | 1/9 |
| All 39 | 1.523× → 1.518× | +0.3% | 8/39 | 1.575× → 1.559× | +1.0% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.675× | 2.650× | 2.217× to 2.794× | +0.9% | -8.8% to +18.6% |
| Stencil 2D, stock | 1.988× | 1.963× | 1.852× to 2.046× | +1.3% | -1.3% to +4.1% |
| SpMV CRS, stock | 1.935× | 1.631× | 1.485× to 1.796× | +18.6% | +1.9% to +34.9% |
| MD Grid, small | 1.649× | 1.616× | 1.588× to 1.707× | +2.0% | -3.7% to +11.6% |
| SpMV ELLPACK, small | 1.600× | 1.615× | 1.493× to 1.704× | -0.9% | -5.1% to +6.4% |
| SpMV CRS, small | 1.630× | 1.569× | 1.469× to 1.641× | +3.9% | -3.9% to +12.3% |
| MD KNN, small | 1.503× | 1.561× | 1.463× to 1.638× | -3.7% | -8.4% to +2.9% |
| Radix Sort, small | 1.479× | 1.487× | 1.461× to 1.517× | -0.6% | -2.3% to +0.9% |
| Needleman–Wunsch, small | 1.481× | 1.462× | 1.376× to 1.597× | +1.3% | -10.8% to +14.4% |
| MD Grid, large | 1.374× | 1.414× | 1.334× to 1.439× | -2.8% | -9.9% to +6.3% |
| Stencil 3D, large | 1.323× | 1.321× | 1.297× to 1.343× | +0.1% | -2.1% to +2.3% |
| MD Grid, stock | 1.294× | 1.315× | 1.278× to 1.479× | -1.6% | -12.0% to +5.0% |
| Radix Sort, large | 1.301× | 1.313× | 1.287× to 1.331× | -0.9% | -3.2% to +2.6% |
| Stencil 2D, large | 1.305× | 1.298× | 1.277× to 1.323× | +0.5% | -0.7% to +2.5% |
| SpMV ELLPACK, large | 1.286× | 1.297× | 1.176× to 1.401× | -0.8% | -7.6% to +12.6% |
| Radix Sort, stock | 1.183× | 1.188× | 1.171× to 1.204× | -0.5% | -1.7% to +0.8% |
| Merge Sort, small | 1.143× | 1.155× | 1.123× to 1.180× | -1.0% | -5.3% to +3.1% |
| Backprop, small | 1.102× | 1.109× | 1.091× to 1.143× | -0.6% | -3.4% to +1.3% |
| SpMV CRS, large | 1.091× | 1.086× | 1.005× to 1.143× | +0.4% | -5.1% to +9.5% |
| Backprop, stock | 1.069× | 1.070× | 1.064× to 1.077× | -0.1% | -0.7% to +0.4% |
| Backprop, large | 1.066× | 1.056× | 1.054× to 1.060× | +0.9% | +0.6% to +1.2% |
| Stencil 2D, small | 1.053× | 1.054× | 0.964× to 1.132× | 0.0% | -5.7% to +9.1% |
| MD KNN, stock | 1.010× | 1.005× | 0.974× to 1.033× | +0.5% | -2.5% to +4.9% |
| MD KNN, large | 0.906× | 0.913× ✓ | 0.895× to 0.933× | -0.7% | -3.3% to +1.4% |
| Stencil 3D, small | 0.812× | 0.848× ✓ | 0.786× to 0.897× | -4.3% | -11.7% to +5.4% |
| Merge Sort, stock | 0.823× | 0.833× ✓ | 0.817× to 0.840× | -1.2% | -2.6% to +0.6% |
| Needleman–Wunsch, stock | 0.795× | 0.790× ✓ | 0.772× to 0.807× | +0.7% | -1.3% to +2.7% |
| Merge Sort, large | 0.777× | 0.775× ✓ | 0.772× to 0.778× | +0.3% | -0.2% to +1.0% |
| Stencil 3D, stock | 0.747× | 0.736× ✓ | 0.722× to 0.752× | +1.5% | -1.3% to +6.0% |
| Needleman–Wunsch, large | 0.691× | 0.694× ✓ | 0.681× to 0.702× | -0.4% | -1.6% to +1.3% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.360× | 2.401× | 2.307× to 2.450× | -1.7% | -4.1% to +1.8% |
| Stencil 2D, small | 2.389× | 2.333× | 2.000× to 2.560× | +2.4% | -5.6% to +8.9% |
| SpMV ELLPACK, stock | 2.440× | 1.860× | 1.602× to 2.817× | +31.2% | -25.0% to +68.0% |
| MD Grid, small | 1.672× | 1.697× | 1.620× to 1.939× | -1.5% | -14.0% to +14.4% |
| Needleman–Wunsch, small | 1.695× | 1.695× | 1.656× to 1.750× | 0.0% | -3.2% to +2.6% |
| SpMV ELLPACK, small | 1.542× | 1.525× | 1.407× to 1.621× | +1.1% | -10.7% to +12.8% |
| Stencil 2D, large | 1.508× | 1.517× | 1.497× to 1.549× | -0.6% | -2.7% to +0.8% |
| SpMV ELLPACK, large | 1.476× | 1.440× | 1.364× to 1.547× | +2.5% | -6.1% to +7.6% |
| SpMV CRS, small | 1.501× | 1.429× | 1.328× to 1.518× | +5.0% | -1.2% to +13.0% |
| SpMV CRS, large | 1.504× | 1.427× | 1.368× to 1.511× | +5.4% | -1.4% to +14.7% |
| Radix Sort, small | 1.429× | 1.418× | 1.392× to 1.451× | +0.8% | -1.3% to +2.9% |
| Radix Sort, large | 1.329× | 1.321× | 1.311× to 1.331× | +0.6% | -0.1% to +1.4% |
| MD Grid, large | 1.228× | 1.318× | 1.219× to 1.406× | -6.8% | -13.5% to +9.8% |
| MD KNN, small | 1.300× | 1.308× | 1.281× to 1.359× | -0.6% | -4.6% to +3.6% |
| Stencil 3D, large | 1.294× | 1.285× | 1.269× to 1.312× | +0.7% | -1.4% to +2.3% |
| SpMV CRS, stock | 1.294× | 1.255× | 1.196× to 1.360× | +3.1% | -7.4% to +12.9% |
| MD Grid, stock | 1.251× | 1.251× | 1.223× to 1.443× | 0.0% | -13.3% to +12.0% |
| Radix Sort, stock | 1.217× | 1.215× | 1.202× to 1.230× | +0.2% | -1.0% to +2.4% |
| Stencil 3D, small | 1.130× | 1.169× | 1.076× to 1.247× | -3.3% | -8.4% to +5.9% |
| Backprop, small | 1.115× | 1.089× | 1.078× to 1.104× | +2.4% | +1.0% to +3.6% |
| Backprop, stock | 1.068× | 1.063× | 1.060× to 1.067× | +0.4% | 0.0% to +0.8% |
| Merge Sort, small | 1.065× | 1.063× | 1.042× to 1.077× | +0.3% | -1.7% to +2.8% |
| Backprop, large | 1.064× | 1.061× | 1.054× to 1.065× | +0.2% | -0.2% to +1.0% |
| MD KNN, stock | 1.037× | 1.045× | 1.017× to 1.074× | -0.8% | -3.4% to +1.6% |
| MD KNN, large | 0.887× | 0.891× ✓ | 0.875× to 0.899× | -0.4% | -1.6% to +1.7% |
| Needleman–Wunsch, stock | 0.875× | 0.880× ✓ | 0.861× to 0.896× | -0.6% | -1.7% to +1.1% |
| Merge Sort, stock | 0.811× | 0.806× ✓ | 0.791× to 0.820× | +0.7% | -0.7% to +2.2% |
| Needleman–Wunsch, large | 0.793× | 0.794× ✓ | 0.775× to 0.802× | -0.1% | -1.9% to +1.6% |
| Merge Sort, large | 0.770× | 0.769× ✓ | 0.766× to 0.773× | +0.1% | -0.6% to +0.5% |
| Stencil 3D, stock | 0.685× | 0.675× ✓ | 0.667× to 0.687× | +1.5% | -2.2% to +3.7% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.800× | 11.839× | 10.864× to 12.820× | -0.3% | -3.5% to +3.2% |
| FFT | 9.405× | 9.419× | 9.080× to 9.612× | -0.1% | -1.9% to +1.5% |
| Viterbi | 8.365× | 8.342× | 8.126× to 8.455× | +0.3% | -0.3% to +0.9% |
| FFT Transpose | 6.449× | 6.401× | 6.310× to 6.577× | +0.7% | -1.8% to +3.5% |
| BFS Queue | 2.860× | 2.851× | 2.735× to 2.963× | +0.3% | -7.6% to +8.3% |
| GEMM Blocked | 2.409× | 2.432× | 2.405× to 2.474× | -1.0% | -1.5% to +0.2% |
| BFS Bulk | 2.390× | 2.363× | 2.310× to 2.452× | +1.1% | -3.1% to +5.6% |
| KMP | 1.756× | 1.747× | 1.686× to 1.772× | +0.5% | -0.3% to +3.1% |
| GEMM Cubic | 0.271× | 0.271× ✓ | 0.266× to 0.275× | +0.1% | -1.5% to +1.8% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.833× | 15.945× | 14.325× to 16.723× | -0.7% | -6.4% to +3.1% |
| FFT | 9.263× | 9.304× | 9.111× to 9.460× | -0.4% | -2.0% to +1.1% |
| Viterbi | 8.378× | 8.384× | 8.181× to 8.553× | -0.1% | -0.3% to +0.3% |
| FFT Transpose | 6.378× | 6.327× | 6.229× to 6.399× | +0.8% | -0.2% to +2.1% |
| BFS Queue | 2.674× | 2.756× | 2.621× to 2.876× | -3.0% | -8.4% to +3.5% |
| GEMM Blocked | 2.310× | 2.286× | 2.240× to 2.320× | +1.1% | -0.2% to +2.6% |
| BFS Bulk | 2.241× | 2.164× | 2.102× to 2.208× | +3.6% | +0.6% to +6.0% |
| KMP | 1.763× | 1.757× | 1.702× to 1.770× | +0.4% | -0.1% to +3.0% |
| GEMM Cubic | 0.263× | 0.265× ✓ | 0.262× to 0.267× | -0.8% | -2.2% to +0.7% |
