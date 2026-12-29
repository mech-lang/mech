# MachSuite matched confidence intervals

Previous compiler `6199f33732` and new compiler `8ea848cc3d` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.316× → 1.314× | +0.2% | 2/10 | 1.448× → 1.443× | +0.4% | 1/10 |
| Stock | 1.145× → 1.159× | -1.2% | 5/10 | 1.157× → 1.169× | -1.0% | 4/10 |
| Large | 1.010× → 1.005× | +0.5% | 4/10 | 1.067× → 1.078× | -1.1% | 4/10 |
| Optimization | 1.151× → 1.152× | -0.2% | 11/30 | 1.213× → 1.221× | -0.6% | 9/30 |
| Holdout | 3.226× → 3.228× | -0.1% | 1/9 | 3.298× → 3.301× | -0.1% | 1/9 |
| All 39 | 1.460× → 1.462× | -0.1% | 12/39 | 1.528× → 1.536× | -0.5% | 10/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.155× | 3.147× | 2.936× to 3.311× | +0.3% | -5.1% to +8.8% |
| Stencil 2D, stock | 2.012× | 2.029× | 1.897× to 2.229× | -0.9% | -7.8% to +3.9% |
| MD Grid, small | 1.795× | 1.789× | 1.757× to 1.887× | +0.3% | -10.3% to +3.4% |
| SpMV CRS, stock | 1.577× | 1.701× | 1.375× to 1.954× | -7.3% | -15.3% to +4.8% |
| SpMV ELLPACK, small | 1.763× | 1.658× | 1.500× to 1.785× | +6.3% | -4.8% to +11.8% |
| SpMV CRS, small | 1.555× | 1.555× | 1.414× to 1.796× | 0.0% | -13.6% to +12.3% |
| Radix Sort, small | 1.492× | 1.490× | 1.459× to 1.531× | +0.1% | -2.6% to +2.9% |
| MD KNN, small | 1.497× | 1.457× | 1.417× to 1.541× | +2.7% | -3.2% to +8.6% |
| SpMV CRS, large | 1.410× | 1.420× | 1.147× to 1.524× | -0.7% | -17.3% to +23.2% |
| Needleman–Wunsch, small | 1.372× | 1.361× | 1.260× to 1.429× | +0.8% | -4.4% to +12.3% |
| Stencil 2D, large | 1.306× | 1.338× | 1.284× to 1.438× | -2.4% | -8.0% to +4.3% |
| Radix Sort, large | 1.316× | 1.313× | 1.297× to 1.324× | +0.2% | -1.2% to +1.4% |
| MD Grid, stock | 1.269× | 1.280× | 1.172× to 1.328× | -0.9% | -8.1% to +9.3% |
| Radix Sort, stock | 1.186× | 1.207× | 1.174× to 1.221× | -1.7% | -3.2% to +1.1% |
| SpMV ELLPACK, large | 1.300× | 1.205× | 1.147× to 1.319× | +7.9% | -0.4% to +14.3% |
| Merge Sort, small | 1.178× | 1.170× | 1.143× to 1.215× | +0.7% | -2.6% to +3.3% |
| Stencil 3D, large | 1.157× | 1.164× | 1.108× to 1.239× | -0.6% | -6.1% to +4.6% |
| MD Grid, large | 1.069× | 1.096× | 1.077× to 1.104× | -2.4% | -7.3% to +0.2% |
| Stencil 2D, small | 1.047× | 1.093× | 0.964× to 1.187× | -4.3% | -15.0% to +9.4% |
| Backprop, small | 0.985× | 0.986× ✓ | 0.974× to 0.990× | -0.1% | -0.8% to +1.1% |
| Backprop, stock | 0.950× | 0.951× ✓ | 0.948× to 0.954× | -0.2% | -0.5% to +0.3% |
| Backprop, large | 0.950× | 0.948× ✓ | 0.945× to 0.951× | +0.2% | -0.2% to +0.5% |
| Stencil 3D, small | 0.854× | 0.891× ✓ | 0.845× to 0.954× | -4.1% | -8.0% to +6.6% |
| Merge Sort, stock | 0.852× | 0.854× ✓ | 0.843× to 0.870× | -0.3% | -2.8% to +1.2% |
| MD KNN, large | 0.852× | 0.830× ✓ | 0.817× to 0.848× | +2.6% | -2.0% to +9.6% |
| MD KNN, stock | 0.814× | 0.814× ✓ | 0.774× to 0.861× | 0.0% | -5.7% to +4.9% |
| Merge Sort, large | 0.787× | 0.786× ✓ | 0.778× to 0.797× | +0.2% | -1.4% to +1.0% |
| Stencil 3D, stock | 0.703× | 0.715× ✓ | 0.666× to 0.815× | -1.8% | -13.5% to +10.2% |
| Needleman–Wunsch, stock | 0.555× | 0.552× ✓ | 0.536× to 0.565× | +0.7% | -2.0% to +4.3% |
| Needleman–Wunsch, large | 0.447× | 0.443× ✓ | 0.436× to 0.452× | +0.9% | -1.1% to +2.2% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.913× | 2.962× | 2.717× to 3.275× | -1.6% | -13.6% to +6.8% |
| Stencil 2D, stock | 2.436× | 2.436× | 2.331× to 2.538× | 0.0% | -3.5% to +4.2% |
| Stencil 2D, small | 2.263× | 2.367× | 2.096× to 2.608× | -4.4% | -14.0% to +4.8% |
| SpMV ELLPACK, large | 2.023× | 1.925× | 1.735× to 2.062× | +5.1% | -2.2% to +22.1% |
| SpMV ELLPACK, small | 1.964× | 1.844× | 1.676× to 2.034× | +6.6% | -3.6% to +11.8% |
| SpMV CRS, stock | 1.491× | 1.648× | 1.473× to 1.855× | -9.6% | -21.7% to +6.0% |
| SpMV CRS, large | 1.407× | 1.620× | 1.437× to 1.700× | -13.2% | -25.1% to +8.1% |
| SpMV CRS, small | 1.607× | 1.607× | 1.458× to 1.755× | 0.0% | -7.7% to +14.5% |
| Stencil 2D, large | 1.548× | 1.542× | 1.494× to 1.631× | +0.4% | -4.7% to +3.7% |
| MD Grid, small | 1.505× | 1.519× | 1.371× to 1.590× | -0.9% | -10.3% to +10.2% |
| Radix Sort, small | 1.453× | 1.456× | 1.421× to 1.538× | -0.2% | -5.2% to +2.6% |
| Needleman–Wunsch, small | 1.557× | 1.437× | 1.389× to 1.583× | +8.3% | -3.1% to +17.8% |
| Radix Sort, large | 1.318× | 1.315× | 1.303× to 1.332× | +0.2% | -1.0% to +1.1% |
| MD KNN, small | 1.283× | 1.306× | 1.209× to 1.406× | -1.7% | -7.0% to +6.2% |
| Stencil 3D, small | 1.212× | 1.237× | 1.158× to 1.316× | -2.0% | -11.5% to +6.4% |
| Radix Sort, stock | 1.225× | 1.217× | 1.199× to 1.242× | +0.6% | -1.4% to +2.6% |
| MD Grid, stock | 1.193× | 1.175× | 1.063× to 1.237× | +1.5% | -10.0% to +11.8% |
| Stencil 3D, large | 1.135× | 1.162× | 1.124× to 1.202× | -2.4% | -5.4% to +1.4% |
| Merge Sort, small | 1.095× | 1.107× | 1.086× to 1.160× | -1.1% | -5.2% to +2.4% |
| MD Grid, large | 1.085× | 1.086× | 1.079× to 1.090× | 0.0% | -0.7% to +0.5% |
| MD KNN, stock | 0.956× | 0.981× | 0.934× to 1.022× | -2.5% | -6.7% to +3.6% |
| Backprop, small | 0.977× | 0.980× ✓ | 0.973× to 0.984× | -0.3% | -1.0% to +0.3% |
| Backprop, stock | 0.948× | 0.948× ✓ | 0.945× to 0.954× | 0.0% | -0.6% to +0.4% |
| Backprop, large | 0.947× | 0.947× ✓ | 0.946× to 0.950× | 0.0% | -0.3% to +0.3% |
| Merge Sort, stock | 0.835× | 0.824× ✓ | 0.816× to 0.834× | +1.4% | -0.1% to +2.7% |
| MD KNN, large | 0.792× | 0.800× ✓ | 0.762× to 0.852× | -1.0% | -7.9% to +5.1% |
| Merge Sort, large | 0.776× | 0.775× ✓ | 0.771× to 0.780× | +0.1% | -0.6% to +0.6% |
| Stencil 3D, stock | 0.623× | 0.608× ✓ | 0.592× to 0.624× | +2.4% | -0.6% to +9.9% |
| Needleman–Wunsch, stock | 0.590× | 0.601× ✓ | 0.583× to 0.618× | -1.8% | -4.8% to +3.3% |
| Needleman–Wunsch, large | 0.459× | 0.454× ✓ | 0.449× to 0.463× | +1.0% | -1.0% to +1.8% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 10.934× | 10.613× | 9.867× to 12.309× | +3.0% | -1.6% to +4.1% |
| FFT | 9.223× | 9.279× | 9.089× to 9.454× | -0.6% | -2.2% to +0.8% |
| Viterbi | 8.353× | 8.334× | 8.250× to 8.444× | +0.2% | -1.1% to +1.3% |
| FFT Transpose | 6.855× | 6.781× | 6.708× to 6.972× | +1.1% | -1.2% to +2.7% |
| BFS Queue | 2.756× | 2.775× | 2.695× to 2.853× | -0.7% | -3.6% to +3.6% |
| BFS Bulk | 2.341× | 2.471× | 2.351× to 2.564× | -5.3% | -8.7% to -0.6% |
| GEMM Blocked | 2.193× | 2.202× | 2.181× to 2.240× | -0.4% | -2.1% to +0.5% |
| KMP | 1.723× | 1.722× | 1.664× to 1.776× | 0.0% | -2.1% to +2.8% |
| GEMM Cubic | 0.269× | 0.263× ✓ | 0.259× to 0.268× | +2.2% | -0.5% to +4.0% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.611× | 15.444× | 13.590× to 15.889× | +1.1% | -2.8% to +4.4% |
| FFT | 9.050× | 9.004× | 8.868× to 9.241× | +0.5% | -1.9% to +2.9% |
| Viterbi | 8.430× | 8.418× | 8.318× to 8.491× | +0.1% | -0.5% to +1.0% |
| FFT Transpose | 6.608× | 6.750× | 6.647× to 6.858× | -2.1% | -3.4% to -0.5% |
| BFS Queue | 2.966× | 2.951× | 2.783× to 3.215× | +0.5% | -10.4% to +8.8% |
| BFS Bulk | 2.176× | 2.206× | 2.121× to 2.329× | -1.4% | -6.4% to +3.7% |
| GEMM Blocked | 2.073× | 2.060× | 2.032× to 2.116× | +0.6% | -2.1% to +2.3% |
| KMP | 1.718× | 1.715× | 1.683× to 1.754× | +0.2% | -0.6% to +2.0% |
| GEMM Cubic | 0.255× | 0.256× ✓ | 0.253× to 0.267× | -0.4% | -1.3% to +1.1% |
