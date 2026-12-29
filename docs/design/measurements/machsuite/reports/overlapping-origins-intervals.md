# MachSuite matched confidence intervals

Previous compiler `dd83ff7962` and new compiler `c0ab28bd25` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.243× → 1.285× | -3.2% | 3/10 | 1.336× → 1.346× | -0.7% | 2/10 |
| Stock | 1.085× → 1.081× | +0.3% | 5/10 | 1.098× → 1.067× | +2.9% | 5/10 |
| Large | 0.944× → 0.927× | +1.8% | 4/10 | 0.998× → 0.994× | +0.4% | 6/10 |
| Optimization | 1.084× → 1.088× | -0.4% | 12/30 | 1.136× → 1.126× | +0.9% | 13/30 |
| Holdout | 3.138× → 3.148× | -0.3% | 1/9 | 3.123× → 3.151× | -0.9% | 1/9 |
| All 39 | 1.385× → 1.390× | -0.4% | 13/39 | 1.434× → 1.428× | +0.4% | 14/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.718× | 2.846× | 2.353× to 2.990× | -4.5% | -21.7% to +12.5% |
| Stencil 2D, stock | 2.031× | 2.037× | 1.988× to 2.152× | -0.3% | -3.9% to +2.2% |
| MD Grid, small | 1.539× | 1.834× | 1.694× to 1.894× | -16.1% | -22.3% to -6.3% |
| SpMV CRS, stock | 1.715× | 1.765× | 1.633× to 1.915× | -2.9% | -10.0% to +4.1% |
| SpMV ELLPACK, small | 1.588× | 1.644× | 1.506× to 1.809× | -3.4% | -11.7% to +4.4% |
| SpMV CRS, small | 1.492× | 1.579× | 1.397× to 1.701× | -5.5% | -13.2% to +11.8% |
| MD KNN, small | 1.560× | 1.504× | 1.444× to 1.557× | +3.8% | -1.9% to +7.6% |
| Radix Sort, small | 1.482× | 1.487× | 1.465× to 1.508× | -0.3% | -2.0% to +1.7% |
| Stencil 2D, large | 1.321× | 1.309× | 1.279× to 1.357× | +0.9% | -2.0% to +4.5% |
| Radix Sort, large | 1.287× | 1.309× | 1.292× to 1.326× | -1.7% | -3.5% to +0.2% |
| Needleman–Wunsch, small | 1.279× | 1.300× | 1.212× to 1.344× | -1.6% | -8.8% to +8.0% |
| SpMV ELLPACK, large | 1.208× | 1.255× | 1.150× to 1.322× | -3.7% | -9.3% to +6.7% |
| Radix Sort, stock | 1.179× | 1.187× | 1.175× to 1.202× | -0.7% | -2.0% to +0.4% |
| MD Grid, stock | 1.280× | 1.114× | 1.060× to 1.169× | +14.8% | +7.2% to +21.0% |
| SpMV CRS, large | 1.339× | 1.108× | 1.064× to 1.217× | +20.8% | -2.1% to +41.9% |
| Stencil 2D, small | 1.000× | 1.056× | 0.964× to 1.115× | -5.3% | -10.1% to +3.7% |
| Stencil 3D, large | 0.991× | 1.004× | 0.983× to 1.075× | -1.3% | -7.7% to +2.3% |
| MD Grid, large | 1.055× | 0.996× | 0.966× to 1.004× | +6.0% | +5.4% to +9.3% |
| Backprop, small | 0.977× | 0.983× ✓ | 0.970× to 0.988× | -0.6% | -1.6% to +1.0% |
| Backprop, stock | 0.950× | 0.950× ✓ | 0.946× to 0.953× | 0.0% | -0.4% to +0.4% |
| Backprop, large | 0.948× | 0.949× ✓ | 0.947× to 0.950× | -0.1% | -0.2% to +0.1% |
| Merge Sort, small | 0.964× | 0.944× ✓ | 0.935× to 0.976× | +2.2% | -4.0% to +6.0% |
| Stencil 3D, small | 0.867× | 0.903× ✓ | 0.866× to 0.955× | -4.1% | -10.5% to +6.4% |
| MD KNN, large | 0.841× | 0.848× ✓ | 0.834× to 0.865× | -0.8% | -3.0% to +1.4% |
| MD KNN, stock | 0.812× | 0.808× ✓ | 0.782× to 0.831× | +0.6% | -3.0% to +3.9% |
| Stencil 3D, stock | 0.607× | 0.630× ✓ | 0.593× to 0.651× | -3.6% | -8.2% to +2.6% |
| Merge Sort, stock | 0.627× | 0.613× ✓ | 0.604× to 0.626× | +2.3% | -0.4% to +3.9% |
| Merge Sort, large | 0.549× | 0.548× ✓ | 0.545× to 0.552× | +0.1% | -0.5% to +0.9% |
| Needleman–Wunsch, stock | 0.537× | 0.545× ✓ | 0.530× to 0.552× | -1.4% | -3.5% to +1.4% |
| Needleman–Wunsch, large | 0.444× | 0.443× ✓ | 0.439× to 0.447× | +0.2% | -1.0% to +1.1% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.878× | 2.586× | 1.816× to 2.918× | +11.3% | -10.7% to +58.1% |
| Stencil 2D, stock | 2.467× | 2.483× | 2.381× to 2.559× | -0.7% | -3.2% to +3.2% |
| Stencil 2D, small | 2.210× | 2.393× | 2.315× to 2.645× | -7.7% | -13.1% to -1.1% |
| SpMV ELLPACK, large | 1.951× | 1.874× | 1.755× to 1.988× | +4.1% | -2.1% to +8.9% |
| SpMV CRS, small | 1.619× | 1.673× | 1.536× to 1.768× | -3.2% | -11.6% to +9.1% |
| Stencil 2D, large | 1.556× | 1.588× | 1.538× to 1.635× | -2.0% | -5.1% to +1.5% |
| SpMV ELLPACK, small | 1.517× | 1.483× | 1.354× to 1.608× | +2.3% | -5.6% to +9.4% |
| MD Grid, small | 1.507× | 1.446× | 1.387× to 1.489× | +4.2% | -1.7% to +17.0% |
| Radix Sort, small | 1.468× | 1.437× | 1.422× to 1.466× | +2.1% | -0.1% to +3.7% |
| SpMV CRS, large | 1.340× | 1.429× | 1.327× to 1.657× | -6.2% | -18.0% to +8.8% |
| Needleman–Wunsch, small | 1.431× | 1.392× | 1.355× to 1.443× | +2.8% | -2.6% to +10.3% |
| Radix Sort, large | 1.311× | 1.299× | 1.293× to 1.321× | +0.9% | -0.6% to +1.5% |
| SpMV CRS, stock | 1.425× | 1.283× | 1.176× to 1.544× | +11.0% | -13.7% to +37.0% |
| MD KNN, small | 1.218× | 1.233× | 1.194× to 1.288× | -1.2% | -5.3% to +3.6% |
| Radix Sort, stock | 1.222× | 1.218× | 1.208× to 1.224× | +0.4% | -0.8% to +1.2% |
| MD Grid, stock | 1.208× | 1.145× | 1.051× to 1.161× | +5.5% | -5.4% to +14.0% |
| Stencil 3D, small | 1.026× | 1.077× | 1.038× to 1.135× | -4.7% | -9.5% to +2.4% |
| MD Grid, large | 1.044× | 0.983× ✓ | 0.920× to 0.991× | +6.3% | +5.3% to +13.5% |
| Backprop, small | 0.974× | 0.978× ✓ | 0.974× to 0.980× | -0.4% | -1.6% to 0.0% |
| Backprop, large | 0.947× | 0.947× ✓ | 0.946× to 0.949× | 0.0% | -0.1% to +0.1% |
| Backprop, stock | 0.948× | 0.945× ✓ | 0.942× to 0.947× | +0.3% | 0.0% to +0.6% |
| Stencil 3D, large | 0.932× | 0.913× ✓ | 0.904× to 0.931× | +2.1% | -0.2% to +3.7% |
| MD KNN, stock | 0.916× | 0.897× ✓ | 0.833× to 0.980× | +2.2% | -10.2% to +10.3% |
| Merge Sort, small | 0.869× | 0.875× ✓ | 0.864× to 0.905× | -0.7% | -5.3% to +1.4% |
| MD KNN, large | 0.798× | 0.813× ✓ | 0.804× to 0.823× | -1.8% | -3.1% to 0.0% |
| Merge Sort, stock | 0.591× | 0.595× ✓ | 0.585× to 0.608× | -0.7% | -2.7% to +2.3% |
| Needleman–Wunsch, stock | 0.599× | 0.595× ✓ | 0.584× to 0.605× | +0.6% | -1.2% to +2.3% |
| Stencil 3D, stock | 0.557× | 0.556× ✓ | 0.527× to 0.578× | +0.3% | -4.0% to +4.4% |
| Merge Sort, large | 0.543× | 0.540× ✓ | 0.538× to 0.543× | +0.5% | -0.2% to +0.9% |
| Needleman–Wunsch, large | 0.461× | 0.459× ✓ | 0.451× to 0.465× | +0.5% | -0.9% to +1.4% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.294× | 9.355× | 9.221× to 9.467× | -0.7% | -1.9% to +1.5% |
| AES | 8.528× | 8.500× | 7.954× to 9.138× | +0.3% | -2.6% to +3.9% |
| Viterbi | 8.125× | 8.114× | 8.070× to 8.153× | +0.1% | -0.3% to +0.6% |
| FFT Transpose | 6.491× | 6.525× | 6.444× to 6.642× | -0.5% | -2.3% to +0.7% |
| BFS Queue | 2.815× | 2.843× | 2.734× to 2.961× | -1.0% | -4.7% to +2.8% |
| BFS Bulk | 2.390× | 2.416× | 2.348× to 2.489× | -1.1% | -3.9% to +2.5% |
| GEMM Blocked | 2.229× | 2.226× | 2.191× to 2.242× | +0.2% | -0.6% to +1.5% |
| KMP | 1.734× | 1.740× | 1.267× to 1.766× | -0.3% | -3.3% to +1.5% |
| GEMM Cubic | 0.271× | 0.271× ✓ | 0.268× to 0.275× | +0.1% | -1.3% to +2.1% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.266× | 9.600× | 8.758× to 10.274× | -3.5% | -5.8% to -1.1% |
| FFT | 9.044× | 9.054× | 8.913× to 9.208× | -0.1% | -0.9% to +1.0% |
| Viterbi | 8.161× | 8.160× | 8.110× to 8.208× | 0.0% | -0.5% to +0.6% |
| FFT Transpose | 6.424× | 6.421× | 6.322× to 6.592× | 0.0% | -0.9% to +1.2% |
| BFS Queue | 2.879× | 2.944× | 2.767× to 3.171× | -2.2% | -11.5% to +4.3% |
| BFS Bulk | 2.231× | 2.265× | 2.177× to 2.391× | -1.5% | -6.6% to +5.0% |
| GEMM Blocked | 2.154× | 2.148× | 2.128× to 2.161× | +0.3% | -0.6% to +1.4% |
| KMP | 1.743× | 1.740× | 1.724× to 1.769× | +0.1% | -0.2% to +0.6% |
| GEMM Cubic | 0.267× | 0.269× ✓ | 0.267× to 0.273× | -1.0% | -2.4% to +1.2% |
