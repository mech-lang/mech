# MachSuite matched confidence intervals

Previous compiler `303a3c9371` and new compiler `c1f0a3b3eb` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.599× → 1.626× | -1.7% | 1/10 | 1.869× → 1.823× | +2.5% | 0/10 |
| Stock | 1.554× → 1.555× | -0.1% | 1/10 | 1.580× → 1.585× | -0.3% | 1/10 |
| Large | 1.489× → 1.479× | +0.6% | 0/10 | 1.545× → 1.529× | +1.0% | 0/10 |
| Optimization | 1.547× → 1.552× | -0.4% | 2/30 | 1.659× → 1.641× | +1.1% | 1/30 |
| Holdout | 3.525× → 3.525× | 0.0% | 1/9 | 3.522× → 3.497× | +0.7% | 1/9 |
| All 39 | 1.870× → 1.876× | -0.3% | 3/39 | 1.974× → 1.954× | +1.0% | 2/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.460× | 2.391× | 2.211× to 2.530× | +2.9% | +1.0% to +6.3% |
| Radix Sort, small | 2.284× | 2.286× | 2.232× to 2.305× | -0.1% | -1.8% to +2.5% |
| Radix Sort, large | 2.166× | 2.158× | 2.146× to 2.178× | +0.3% | -0.4% to +1.0% |
| MD Grid, small | 2.126× | 2.128× | 2.039× to 2.239× | -0.1% | -7.6% to +4.9% |
| SpMV ELLPACK, stock | 1.966× | 2.035× | 1.892× to 2.362× | -3.4% | -16.2% to +5.8% |
| Radix Sort, stock | 1.990× | 1.986× | 1.950× to 2.035× | +0.2% | -1.6% to +1.9% |
| Merge Sort, small | 1.964× | 1.973× | 1.935× to 2.012× | -0.5% | -2.4% to +1.5% |
| MD KNN, small | 1.835× | 1.913× | 1.792× to 1.985× | -4.1% | -6.7% to +1.1% |
| SpMV ELLPACK, small | 1.681× | 1.797× | 1.686× to 1.883× | -6.5% | -11.6% to 0.0% |
| SpMV CRS, stock | 1.739× | 1.756× | 1.641× to 1.877× | -1.0% | -10.5% to +7.4% |
| MD Grid, stock | 1.665× | 1.732× | 1.665× to 1.821× | -3.9% | -8.4% to +0.6% |
| Needleman–Wunsch, small | 1.675× | 1.671× | 1.613× to 1.710× | +0.3% | -3.0% to +3.0% |
| Backprop, small | 1.648× | 1.649× | 1.646× to 1.651× | -0.1% | -0.2% to +0.2% |
| Backprop, stock | 1.641× | 1.641× | 1.638× to 1.644× | 0.0% | -0.1% to +0.2% |
| SpMV ELLPACK, large | 1.588× | 1.637× | 1.555× to 1.666× | -3.0% | -5.0% to +2.1% |
| Backprop, large | 1.634× | 1.634× | 1.632× to 1.635× | 0.0% | -0.2% to +0.2% |
| Merge Sort, stock | 1.611× | 1.605× | 1.575× to 1.636× | +0.4% | -1.1% to +2.4% |
| MD Grid, large | 1.593× | 1.577× | 1.533× to 1.629× | +1.0% | -2.5% to +6.1% |
| Merge Sort, large | 1.504× | 1.505× | 1.504× to 1.558× | -0.1% | -0.3% to +0.1% |
| Stencil 2D, large | 1.497× | 1.460× | 1.425× to 1.488× | +2.5% | +0.7% to +5.0% |
| SpMV CRS, small | 1.514× | 1.453× | 1.372× to 1.573× | +4.2% | -3.0% to +8.5% |
| MD KNN, large | 1.360× | 1.374× | 1.351× to 1.401× | -1.1% | -3.7% to +0.8% |
| Stencil 3D, large | 1.390× | 1.369× | 1.346× to 1.410× | +1.6% | -1.2% to +3.7% |
| MD KNN, stock | 1.320× | 1.312× | 1.285× to 1.335× | +0.5% | -2.2% to +3.0% |
| SpMV CRS, large | 1.330× | 1.286× | 1.197× to 1.654× | +3.4% | -23.5% to +24.7% |
| Stencil 2D, small | 1.028× | 1.122× | 1.055× to 1.176× | -8.3% | -15.0% to -1.8% |
| Needleman–Wunsch, stock | 1.089× | 1.088× | 1.070× to 1.100× | +0.1% | -1.1% to +1.5% |
| Needleman–Wunsch, large | 1.056× | 1.037× | 1.016× to 1.054× | +1.8% | -0.4% to +3.8% |
| Stencil 3D, small | 0.864× | 0.871× ✓ | 0.830× to 0.924× | -0.9% | -6.0% to +8.1% |
| Stencil 3D, stock | 0.776× | 0.748× ✓ | 0.740× to 0.766× | +3.6% | +0.8% to +7.3% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.884× | 2.817× | 2.737× to 2.900× | +2.4% | -0.3% to +5.1% |
| Radix Sort, small | 2.324× | 2.318× | 2.291× to 2.344× | +0.2% | -1.8% to +1.3% |
| Stencil 2D, small | 2.622× | 2.298× | 2.125× to 2.499× | +14.1% | +4.6% to +20.8% |
| Radix Sort, large | 2.175× | 2.180× | 2.167× to 2.193× | -0.2% | -0.7% to +0.3% |
| Needleman–Wunsch, small | 2.058× | 2.067× | 2.055× to 2.109× | -0.4% | -2.2% to +0.9% |
| Radix Sort, stock | 2.065× | 2.065× | 2.032× to 2.102× | 0.0% | -1.6% to +1.1% |
| MD Grid, small | 2.102× | 2.040× | 1.983× to 2.140× | +3.1% | -2.5% to +9.2% |
| SpMV ELLPACK, stock | 1.970× | 2.030× | 1.848× to 2.162× | -3.0% | -7.1% to +5.5% |
| Merge Sort, small | 1.922× | 1.916× | 1.889× to 1.937× | +0.3% | -1.6% to +1.7% |
| Stencil 2D, large | 1.773× | 1.737× | 1.717× to 1.764× | +2.1% | +0.9% to +3.4% |
| MD KNN, small | 1.727× | 1.703× | 1.636× to 1.790× | +1.4% | -2.7% to +4.6% |
| MD Grid, stock | 1.631× | 1.685× | 1.623× to 1.810× | -3.2% | -9.7% to +0.1% |
| SpMV ELLPACK, small | 1.696× | 1.678× | 1.516× to 1.778× | +1.1% | -7.3% to +7.6% |
| Backprop, small | 1.646× | 1.649× | 1.646× to 1.654× | -0.2% | -0.5% to +0.1% |
| Backprop, stock | 1.647× | 1.647× | 1.644× to 1.650× | 0.0% | -0.3% to +0.1% |
| Backprop, large | 1.633× | 1.634× | 1.632× to 1.637× | -0.1% | -0.3% to +0.1% |
| SpMV ELLPACK, large | 1.614× | 1.615× | 1.535× to 1.700× | 0.0% | -3.0% to +4.5% |
| Merge Sort, stock | 1.614× | 1.598× | 1.561× to 1.631× | +1.0% | -0.9% to +2.5% |
| MD Grid, large | 1.608× | 1.583× | 1.536× to 1.631× | +1.5% | -3.0% to +5.6% |
| SpMV CRS, large | 1.559× | 1.524× | 1.460× to 1.633× | +2.2% | -3.0% to +10.4% |
| Merge Sort, large | 1.499× | 1.495× | 1.493× to 1.528× | +0.3% | 0.0% to +0.4% |
| MD KNN, stock | 1.445× | 1.450× | 1.420× to 1.491× | -0.4% | -2.7% to +1.2% |
| Stencil 3D, small | 1.387× | 1.414× | 1.290× to 1.486× | -1.9% | -8.2% to +8.2% |
| SpMV CRS, small | 1.536× | 1.410× | 1.334× to 1.528× | +8.9% | 0.0% to +14.4% |
| SpMV CRS, stock | 1.350× | 1.410× | 1.350× to 1.469× | -4.3% | -9.7% to +1.5% |
| Stencil 3D, large | 1.390× | 1.335× | 1.316× to 1.357× | +4.1% | +2.4% to +5.2% |
| MD KNN, large | 1.323× | 1.317× | 1.296× to 1.330× | +0.5% | -1.3% to +2.3% |
| Needleman–Wunsch, stock | 1.298× | 1.293× | 1.281× to 1.327× | +0.4% | -1.0% to +1.5% |
| Needleman–Wunsch, large | 1.106× | 1.106× | 1.090× to 1.116× | 0.0% | -0.6% to +1.3% |
| Stencil 3D, stock | 0.755× | 0.721× ✓ | 0.707× to 0.744× | +4.6% | +0.9% to +7.3% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.326× | 9.344× | 9.162× to 9.529× | -0.2% | -1.9% to +1.6% |
| Viterbi | 8.632× | 8.626× | 8.458× to 8.680× | +0.1% | -0.3% to +0.2% |
| AES | 8.306× | 8.167× | 7.506× to 8.756× | +1.7% | -4.0% to +4.8% |
| FFT Transpose | 6.739× | 6.755× | 6.601× to 6.866× | -0.2% | -1.3% to +1.9% |
| BFS Queue | 3.607× | 3.643× | 3.573× to 3.771× | -1.0% | -3.0% to +1.7% |
| BFS Bulk | 2.978× | 2.948× | 2.797× to 3.061× | +1.0% | -3.7% to +6.4% |
| GEMM Blocked | 2.883× | 2.893× | 2.840× to 2.960× | -0.4% | -1.9% to +1.6% |
| KMP | 2.236× | 2.260× | 1.871× to 2.289× | -1.0% | -2.6% to +2.6% |
| GEMM Cubic | 0.269× | 0.269× ✓ | 0.264× to 0.274× | 0.0% | -1.7% to +1.6% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.846× | 9.668× | 8.934× to 10.494× | +1.8% | -0.4% to +5.4% |
| FFT | 9.255× | 9.314× | 9.062× to 9.621× | -0.6% | -2.6% to +0.9% |
| Viterbi | 8.461× | 8.454× | 8.374× to 8.670× | +0.1% | -0.3% to +0.3% |
| FFT Transpose | 6.700× | 6.714× | 6.639× to 6.847× | -0.2% | -2.5% to +1.0% |
| BFS Queue | 3.675× | 3.642× | 3.471× to 3.748× | +0.9% | -2.3% to +5.0% |
| GEMM Blocked | 2.753× | 2.758× | 2.703× to 2.811× | -0.2% | -2.4% to +1.6% |
| BFS Bulk | 2.713× | 2.669× | 2.567× to 2.718× | +1.6% | 0.0% to +5.2% |
| KMP | 2.199× | 2.159× | 1.807× to 2.238× | +1.9% | -0.1% to +4.3% |
| GEMM Cubic | 0.267× | 0.265× ✓ | 0.260× to 0.271× | +1.1% | -1.9% to +2.7% |
