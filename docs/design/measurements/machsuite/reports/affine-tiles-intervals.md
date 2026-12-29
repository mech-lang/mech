# MachSuite matched confidence intervals

Previous compiler `419c3d3e14` and new compiler `4aec4a6f63` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.360× → 1.364× | -0.3% | 1/10 | 1.510× → 1.497× | +0.9% | 0/10 |
| Stock | 1.261× → 1.259× | +0.1% | 3/10 | 1.215× → 1.224× | -0.8% | 3/10 |
| Large | 1.119× → 1.118× | +0.1% | 3/10 | 1.179× → 1.182× | -0.2% | 3/10 |
| Optimization | 1.243× → 1.243× | 0.0% | 7/30 | 1.293× → 1.294× | 0.0% | 6/30 |
| Holdout | 3.450× → 3.374× | +2.3% | 1/9 | 3.434× → 3.416× | +0.5% | 1/9 |
| All 39 | 1.573× → 1.565× | +0.5% | 8/39 | 1.620× → 1.619× | +0.1% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.598× | 2.647× | 2.484× to 2.896× | -1.9% | -19.9% to +3.4% |
| Stencil 2D, stock | 1.994× | 1.974× | 1.842× to 2.052× | +1.0% | -0.9% to +4.3% |
| MD Grid, small | 1.867× | 1.920× | 1.867× to 2.075× | -2.7% | -10.5% to +1.7% |
| SpMV CRS, stock | 1.921× | 1.801× | 1.613× to 2.105× | +6.6% | -11.6% to +19.4% |
| SpMV ELLPACK, small | 1.757× | 1.729× | 1.642× to 1.801× | +1.6% | -5.0% to +7.9% |
| MD KNN, small | 1.572× | 1.607× | 1.496× to 1.683× | -2.2% | -6.0% to +6.2% |
| MD Grid, stock | 1.466× | 1.557× | 1.440× to 1.685× | -5.9% | -13.8% to +5.3% |
| SpMV CRS, small | 1.501× | 1.515× | 1.433× to 1.622× | -0.9% | -7.6% to +8.3% |
| MD Grid, large | 1.517× | 1.509× | 1.389× to 1.535× | +0.5% | -2.0% to +9.0% |
| Needleman–Wunsch, small | 1.478× | 1.497× | 1.434× to 1.598× | -1.2% | -11.9% to +5.2% |
| Radix Sort, small | 1.475× | 1.483× | 1.452× to 1.512× | -0.6% | -2.9% to +1.5% |
| SpMV ELLPACK, large | 1.357× | 1.374× | 1.312× to 1.419× | -1.2% | -7.1% to +4.5% |
| Stencil 3D, large | 1.322× | 1.345× | 1.306× to 1.372× | -1.7% | -3.7% to +8.4% |
| Stencil 2D, large | 1.293× | 1.295× | 1.282× to 1.323× | -0.1% | -2.2% to +1.5% |
| Radix Sort, large | 1.303× | 1.289× | 1.278× to 1.306× | +1.1% | -1.3% to +3.1% |
| Backprop, small | 1.261× | 1.239× | 1.227× to 1.246× | +1.8% | +0.7% to +3.0% |
| Backprop, stock | 1.222× | 1.203× | 1.201× to 1.206× | +1.5% | +1.3% to +1.8% |
| Backprop, large | 1.216× | 1.195× | 1.193× to 1.198× | +1.7% | +1.5% to +1.9% |
| Radix Sort, stock | 1.200× | 1.177× | 1.163× to 1.189× | +1.9% | +0.5% to +3.0% |
| Merge Sort, small | 1.136× | 1.133× | 1.112× to 1.173× | +0.3% | -2.8% to +3.1% |
| SpMV CRS, large | 1.120× | 1.096× | 1.049× to 1.227× | +2.2% | -8.5% to +7.8% |
| Stencil 2D, small | 1.018× | 1.018× | 0.949× to 1.095× | 0.0% | -7.6% to +5.6% |
| MD KNN, stock | 1.007× | 1.012× | 0.981× to 1.048× | -0.5% | -3.9% to +3.2% |
| MD KNN, large | 0.924× | 0.934× ✓ | 0.920× to 0.945× | -1.0% | -3.0% to +0.6% |
| Stencil 3D, small | 0.879× | 0.871× ✓ | 0.800× to 0.894× | +0.9% | -3.4% to +7.4% |
| Merge Sort, stock | 0.816× | 0.826× ✓ | 0.817× to 0.838× | -1.3% | -2.0% to +0.1% |
| Needleman–Wunsch, stock | 0.781× | 0.789× ✓ | 0.775× to 0.799× | -0.9% | -1.8% to +0.5% |
| Merge Sort, large | 0.775× | 0.778× ✓ | 0.774× to 0.780× | -0.3% | -0.8% to +0.2% |
| Stencil 3D, stock | 0.740× | 0.732× ✓ | 0.710× to 0.771× | +1.1% | -4.7% to +5.5% |
| Needleman–Wunsch, large | 0.689× | 0.688× ✓ | 0.680× to 0.692× | +0.2% | -0.7% to +1.0% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.367× | 2.408× | 2.342× to 2.491× | -1.7% | -4.4% to +2.8% |
| Stencil 2D, small | 2.445× | 2.333× | 2.158× to 2.619× | +4.8% | -5.6% to +9.7% |
| SpMV ELLPACK, stock | 2.170× | 2.277× | 1.872× to 3.064× | -4.7% | -35.4% to +43.8% |
| MD Grid, small | 1.950× | 1.887× | 1.849× to 2.174× | +3.4% | -10.9% to +16.3% |
| Needleman–Wunsch, small | 1.705× | 1.675× | 1.655× to 1.703× | +1.8% | 0.0% to +4.0% |
| SpMV CRS, small | 1.593× | 1.629× | 1.509× to 1.735× | -2.2% | -6.7% to +4.7% |
| SpMV ELLPACK, small | 1.579× | 1.596× | 1.449× to 1.750× | -1.1% | -9.4% to +7.8% |
| Stencil 2D, large | 1.527× | 1.531× | 1.502× to 1.559× | -0.3% | -1.7% to +1.6% |
| MD Grid, large | 1.513× | 1.509× | 1.430× to 1.525× | +0.2% | -1.3% to +6.0% |
| SpMV CRS, large | 1.394× | 1.493× | 1.366× to 1.686× | -6.6% | -18.2% to +3.0% |
| MD Grid, stock | 1.423× | 1.462× | 1.419× to 1.603× | -2.7% | -11.4% to +7.3% |
| Radix Sort, small | 1.459× | 1.434× | 1.414× to 1.458× | +1.8% | -0.5% to +4.2% |
| SpMV ELLPACK, large | 1.390× | 1.367× | 1.325× to 1.432× | +1.7% | -3.3% to +6.6% |
| Radix Sort, large | 1.322× | 1.326× | 1.318× to 1.333× | -0.3% | -0.9% to +0.3% |
| MD KNN, small | 1.303× | 1.303× | 1.263× to 1.352× | 0.0% | -2.3% to +3.0% |
| Stencil 3D, large | 1.302× | 1.302× | 1.280× to 1.330× | 0.0% | -1.8% to +1.6% |
| Backprop, small | 1.250× | 1.228× | 1.223× to 1.236× | +1.8% | +1.0% to +2.7% |
| Radix Sort, stock | 1.219× | 1.222× | 1.209× to 1.234× | -0.2% | -1.6% to +0.7% |
| SpMV CRS, stock | 1.211× | 1.211× | 1.111× to 1.286× | 0.0% | -6.7% to +12.7% |
| Backprop, stock | 1.223× | 1.203× | 1.199× to 1.206× | +1.7% | +1.2% to +2.1% |
| Backprop, large | 1.217× | 1.192× | 1.192× to 1.196× | +2.1% | +1.7% to +2.3% |
| Stencil 3D, small | 1.189× | 1.189× | 1.108× to 1.263× | 0.0% | -6.5% to +7.1% |
| Merge Sort, small | 1.068× | 1.080× | 1.056× to 1.098× | -1.1% | -4.1% to +2.2% |
| MD KNN, stock | 1.080× | 1.074× | 1.057× to 1.103× | +0.5% | -2.6% to +5.3% |
| MD KNN, large | 0.903× | 0.897× ✓ | 0.880× to 0.910× | +0.7% | -1.2% to +3.0% |
| Needleman–Wunsch, stock | 0.876× | 0.885× ✓ | 0.873× to 0.900× | -1.0% | -2.3% to +1.1% |
| Merge Sort, stock | 0.804× | 0.812× ✓ | 0.801× to 0.822× | -1.0% | -1.6% to +0.6% |
| Needleman–Wunsch, large | 0.796× | 0.794× ✓ | 0.789× to 0.799× | +0.2% | -0.2% to +1.1% |
| Merge Sort, large | 0.772× | 0.769× ✓ | 0.767× to 0.773× | +0.3% | -0.2% to +0.6% |
| Stencil 3D, stock | 0.696× | 0.684× ✓ | 0.672× to 0.695× | +1.7% | -1.7% to +3.9% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.360× | 9.227× | 9.050× to 9.509× | +1.4% | -0.6% to +2.9% |
| Viterbi | 8.031× | 8.103× | 8.029× to 8.242× | -0.9% | -1.8% to +0.8% |
| AES | 6.999× | 7.142× | 6.001× to 8.295× | -2.0% | -18.4% to +15.0% |
| FFT Transpose | 6.792× | 6.761× | 6.561× to 6.934× | +0.5% | -3.0% to +3.2% |
| BFS Queue | 3.690× | 3.598× | 3.200× to 3.911× | +2.6% | -4.9% to +5.8% |
| BFS Bulk | 3.278× | 3.303× | 2.985× to 3.420× | -0.8% | -6.8% to +3.1% |
| GEMM Blocked | 2.964× | 2.446× | 2.400× to 2.492× | +21.2% | +19.3% to +23.0% |
| KMP | 1.979× | 1.970× | 1.547× to 2.207× | +0.5% | -1.2% to +2.0% |
| GEMM Cubic | 0.273× | 0.274× ✓ | 0.270× to 0.280× | -0.2% | -1.9% to +2.0% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.117× | 9.116× | 8.838× to 9.364× | 0.0% | -1.8% to +2.0% |
| AES | 7.905× | 8.929× | 7.277× to 10.079× | -11.5% | -18.2% to +8.5% |
| Viterbi | 8.160× | 8.102× | 7.991× to 8.250× | +0.7% | -0.8% to +1.7% |
| FFT Transpose | 6.672× | 6.675× | 6.339× to 6.827× | 0.0% | -2.7% to +2.8% |
| BFS Queue | 3.474× | 3.513× | 3.279× to 3.629× | -1.1% | -3.6% to +5.6% |
| BFS Bulk | 2.711× | 2.784× | 2.450× to 2.898× | -2.6% | -7.7% to +2.6% |
| KMP | 2.339× | 2.342× | 2.117× to 2.411× | -0.1% | -3.5% to +1.4% |
| GEMM Blocked | 2.811× | 2.306× | 2.263× to 2.358× | +21.9% | +20.4% to +23.7% |
| GEMM Cubic | 0.273× | 0.272× ✓ | 0.267× to 0.276× | +0.4% | -1.0% to +1.8% |
