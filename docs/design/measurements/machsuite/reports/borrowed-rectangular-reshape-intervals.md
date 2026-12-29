# MachSuite matched confidence intervals

Previous compiler `40630f7eed` and new compiler `02a3f24571` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.296× → 1.284× | +0.9% | 2/10 | 1.433× → 1.402× | +2.1% | 1/10 |
| Stock | 1.151× → 1.154× | -0.2% | 5/10 | 1.174× → 1.165× | +0.8% | 5/10 |
| Large | 0.992× → 0.983× | +0.9% | 4/10 | 1.070× → 1.068× | +0.1% | 4/10 |
| Optimization | 1.140× → 1.134× | +0.5% | 11/30 | 1.216× → 1.204× | +1.0% | 10/30 |
| Holdout | 3.133× → 3.119× | +0.4% | 1/9 | 3.158× → 3.163× | -0.1% | 1/9 |
| All 39 | 1.439× → 1.432× | +0.5% | 12/39 | 1.516× → 1.505× | +0.7% | 11/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.078× | 3.061× | 2.791× to 3.257× | +0.6% | -4.3% to +8.4% |
| Stencil 2D, stock | 2.093× | 2.062× | 1.907× to 2.157× | +1.5% | -4.4% to +6.4% |
| MD Grid, small | 1.661× | 1.757× | 1.576× to 1.851× | -5.5% | -12.3% to +8.2% |
| SpMV CRS, stock | 1.528× | 1.622× | 1.539× to 1.802× | -5.8% | -12.2% to 0.0% |
| SpMV ELLPACK, small | 1.648× | 1.580× | 1.440× to 1.688× | +4.3% | -2.5% to +17.8% |
| SpMV CRS, small | 1.647× | 1.573× | 1.457× to 1.741× | +4.7% | -5.6% to +14.3% |
| Radix Sort, small | 1.493× | 1.500× | 1.470× to 1.541× | -0.5% | -2.1% to +1.2% |
| MD KNN, small | 1.550× | 1.500× | 1.417× to 1.551× | +3.3% | -1.9% to +8.9% |
| Stencil 2D, large | 1.318× | 1.327× | 1.301× to 1.354× | -0.7% | -2.9% to +1.0% |
| Needleman–Wunsch, small | 1.283× | 1.318× | 1.231× to 1.411× | -2.7% | -13.1% to +7.0% |
| Radix Sort, large | 1.322× | 1.299× | 1.274× to 1.320× | +1.7% | -0.7% to +3.5% |
| MD Grid, stock | 1.279× | 1.291× | 1.134× to 1.337× | -0.9% | -9.4% to +12.6% |
| Stencil 3D, large | 1.250× | 1.257× | 1.239× to 1.291× | -0.6% | -2.8% to +1.3% |
| SpMV ELLPACK, large | 1.240× | 1.224× | 1.174× to 1.307× | +1.3% | -8.2% to +9.8% |
| Radix Sort, stock | 1.212× | 1.199× | 1.170× to 1.220× | +1.1% | -1.4% to +3.7% |
| Merge Sort, small | 1.185× | 1.167× | 1.143× to 1.209× | +1.6% | -2.0% to +3.7% |
| SpMV CRS, large | 1.160× | 1.102× | 1.058× to 1.198× | +5.3% | -4.9% to +25.5% |
| MD Grid, large | 1.083× | 1.095× | 1.036× to 1.111× | -1.1% | -6.2% to +5.7% |
| Backprop, small | 1.001× | 0.984× ✓ | 0.968× to 0.987× | +1.7% | +0.8% to +4.1% |
| Stencil 2D, small | 0.918× | 0.964× | 0.929× to 1.039× | -4.8% | -10.2% to +3.9% |
| Backprop, large | 0.978× | 0.947× ✓ | 0.945× to 0.949× | +3.2% | +3.0% to +3.5% |
| Backprop, stock | 0.977× | 0.946× ✓ | 0.943× to 0.949× | +3.3% | +2.8% to +3.6% |
| Stencil 3D, small | 0.919× | 0.853× ✓ | 0.806× to 0.897× | +7.7% | -2.5% to +15.7% |
| Merge Sort, stock | 0.858× | 0.847× ✓ | 0.827× to 0.857× | +1.3% | -0.4% to +2.6% |
| MD KNN, stock | 0.797× | 0.809× ✓ | 0.778× to 0.826× | -1.5% | -3.9% to +3.1% |
| MD KNN, large | 0.796× | 0.809× ✓ | 0.791× to 0.835× | -1.6% | -4.7% to +2.5% |
| Merge Sort, large | 0.783× | 0.779× ✓ | 0.777× to 0.783× | +0.5% | 0.0% to +0.9% |
| Stencil 3D, stock | 0.727× | 0.736× ✓ | 0.722× to 0.766× | -1.3% | -5.0% to +1.3% |
| Needleman–Wunsch, stock | 0.552× | 0.553× ✓ | 0.539× to 0.564× | -0.1% | -2.3% to +2.8% |
| Needleman–Wunsch, large | 0.448× | 0.443× ✓ | 0.434× to 0.452× | +1.1% | -0.6% to +3.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.083× | 3.031× | 2.776× to 3.260× | +1.7% | -4.9% to +8.1% |
| Stencil 2D, stock | 2.459× | 2.450× | 2.368× to 2.517× | +0.3% | -2.0% to +2.7% |
| Stencil 2D, small | 2.157× | 2.078× | 1.894× to 2.308× | +3.8% | -2.4% to +13.3% |
| SpMV ELLPACK, large | 1.929× | 1.988× | 1.910× to 2.097× | -3.0% | -8.6% to +2.4% |
| SpMV ELLPACK, small | 1.797× | 1.797× | 1.650× to 1.960× | 0.0% | -7.5% to +12.2% |
| SpMV CRS, small | 1.653× | 1.730× | 1.561× to 1.883× | -4.4% | -11.3% to +2.3% |
| SpMV CRS, stock | 1.549× | 1.530× | 1.334× to 1.765× | +1.3% | -18.0% to +16.9% |
| Stencil 2D, large | 1.541× | 1.516× | 1.494× to 1.549× | +1.7% | -0.6% to +2.8% |
| Radix Sort, small | 1.460× | 1.448× | 1.430× to 1.482× | +0.8% | -1.1% to +2.4% |
| SpMV CRS, large | 1.387× | 1.415× | 1.241× to 1.662× | -2.0% | -21.6% to +14.6% |
| Needleman–Wunsch, small | 1.531× | 1.406× | 1.351× to 1.475× | +9.0% | -3.0% to +17.7% |
| MD Grid, small | 1.412× | 1.403× | 1.298× to 1.541× | +0.6% | -11.1% to +15.5% |
| Radix Sort, large | 1.325× | 1.320× | 1.308× to 1.328× | +0.4% | -0.4% to +1.3% |
| MD KNN, small | 1.307× | 1.269× | 1.227× to 1.320× | +3.0% | -3.0% to +6.7% |
| Stencil 3D, large | 1.222× | 1.226× | 1.207× to 1.251× | -0.4% | -2.5% to +1.2% |
| MD Grid, stock | 1.192× | 1.198× | 1.074× to 1.233× | -0.4% | -10.5% to +10.6% |
| Radix Sort, stock | 1.217× | 1.193× | 1.166× to 1.218× | +2.1% | -0.2% to +4.0% |
| Stencil 3D, small | 1.253× | 1.187× | 1.101× to 1.270× | +5.6% | -3.3% to +13.6% |
| MD Grid, large | 1.091× | 1.090× | 1.078× to 1.106× | +0.1% | -1.4% to +0.8% |
| Merge Sort, small | 1.090× | 1.087× | 1.051× to 1.114× | +0.3% | -2.5% to +3.4% |
| Backprop, small | 1.008× | 0.976× ✓ | 0.960× to 0.978× | +3.3% | +2.9% to +4.7% |
| Backprop, large | 0.974× | 0.947× ✓ | 0.944× to 0.948× | +2.9% | +2.7% to +3.3% |
| Backprop, stock | 0.977× | 0.945× ✓ | 0.940× to 0.948× | +3.4% | +2.8% to +3.9% |
| MD KNN, stock | 0.939× | 0.930× ✓ | 0.888× to 0.965× | +0.9% | -3.6% to +5.9% |
| Merge Sort, stock | 0.829× | 0.832× ✓ | 0.812× to 0.845× | -0.4% | -1.4% to +1.3% |
| Merge Sort, large | 0.775× | 0.773× ✓ | 0.770× to 0.774× | +0.3% | 0.0% to +0.7% |
| MD KNN, large | 0.774× | 0.764× ✓ | 0.752× to 0.784× | +1.3% | -1.8% to +3.3% |
| Stencil 3D, stock | 0.646× | 0.662× ✓ | 0.651× to 0.669× | -2.5% | -3.5% to +1.2% |
| Needleman–Wunsch, stock | 0.593× | 0.585× ✓ | 0.580× to 0.597× | +1.3% | -0.7% to +2.3% |
| Needleman–Wunsch, large | 0.460× | 0.461× ✓ | 0.449× to 0.472× | -0.2% | -2.7% to +2.1% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.381× | 9.432× | 9.154× to 9.567× | -0.5% | -1.0% to +0.5% |
| Viterbi | 8.139× | 8.127× | 8.066× to 8.164× | +0.2% | -0.2% to +0.5% |
| AES | 7.714× | 7.619× | 7.477× to 8.496× | +1.3% | -2.1% to +4.0% |
| FFT Transpose | 6.682× | 6.577× | 6.482× to 6.690× | +1.6% | +0.2% to +2.8% |
| BFS Queue | 2.802× | 2.793× | 2.690× to 2.892× | +0.3% | -3.5% to +4.8% |
| BFS Bulk | 2.418× | 2.393× | 2.300× to 2.533× | +1.0% | -5.5% to +5.7% |
| GEMM Blocked | 2.252× | 2.249× | 2.225× to 2.274× | +0.2% | -0.7% to +1.0% |
| KMP | 1.761× | 1.760× | 1.743× to 1.776× | 0.0% | -0.3% to +0.3% |
| GEMM Cubic | 0.275× | 0.275× ✓ | 0.272× to 0.277× | -0.1% | -1.5% to +1.1% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.733× | 9.733× | 8.533× to 9.867× | 0.0% | -2.1% to +1.4% |
| FFT | 9.043× | 8.984× | 8.788× to 9.135× | +0.7% | -0.1% to +1.4% |
| Viterbi | 8.132× | 8.148× | 8.121× to 8.178× | -0.2% | -0.5% to 0.0% |
| FFT Transpose | 6.550× | 6.385× | 6.312× to 6.608× | +2.6% | -1.4% to +3.6% |
| BFS Queue | 2.891× | 3.046× | 2.836× to 3.218× | -5.1% | -11.9% to +3.9% |
| BFS Bulk | 2.251× | 2.247× | 2.170× to 2.393× | +0.2% | -7.0% to +5.1% |
| GEMM Blocked | 2.146× | 2.148× | 2.105× to 2.166× | -0.1% | -0.7% to +0.6% |
| KMP | 1.757× | 1.754× | 1.660× to 1.777× | +0.2% | -0.1% to +0.4% |
| GEMM Cubic | 0.272× | 0.270× ✓ | 0.269× to 0.271× | +0.8% | -0.5% to +1.7% |
