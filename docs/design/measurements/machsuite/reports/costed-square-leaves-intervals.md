# MachSuite matched confidence intervals

Previous compiler `2ea9ea2783` and new compiler `3c59716bdd` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.301× → 1.312× | -0.9% | 1/10 | 1.430× → 1.428× | +0.1% | 0/10 |
| Stock | 1.150× → 1.175× | -2.2% | 4/10 | 1.171× → 1.184× | -1.1% | 4/10 |
| Large | 1.070× → 1.065× | +0.5% | 3/10 | 1.121× → 1.117× | +0.4% | 3/10 |
| Optimization | 1.170× → 1.180× | -0.9% | 8/30 | 1.234× → 1.236× | -0.2% | 7/30 |
| Holdout | 3.293× → 3.277× | +0.5% | 1/9 | 3.282× → 3.280× | +0.1% | 1/9 |
| All 39 | 1.485× → 1.494× | -0.6% | 9/39 | 1.546× → 1.548× | -0.1% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.050× | 1.994× | 1.893× to 2.104× | +2.8% | -1.9% to +4.5% |
| SpMV ELLPACK, stock | 1.863× | 1.957× | 1.801× to 2.071× | -4.8% | -8.7% to +3.7% |
| MD Grid, small | 1.717× | 1.924× | 1.701× to 2.011× | -10.7% | -15.0% to +4.8% |
| SpMV CRS, stock | 1.725× | 1.842× | 1.710× to 2.144× | -6.4% | -19.1% to +8.7% |
| SpMV ELLPACK, small | 1.572× | 1.543× | 1.452× to 1.710× | +1.9% | -7.0% to +10.2% |
| Needleman–Wunsch, small | 1.564× | 1.526× | 1.435× to 1.631× | +2.5% | -5.6% to +8.9% |
| SpMV CRS, small | 1.501× | 1.501× | 1.457× to 1.631× | 0.0% | -5.8% to +5.0% |
| MD KNN, small | 1.383× | 1.447× | 1.380× to 1.486× | -4.4% | -7.3% to +6.9% |
| Radix Sort, small | 1.449× | 1.444× | 1.431× to 1.485× | +0.3% | -2.4% to +2.0% |
| MD Grid, stock | 1.233× | 1.357× | 1.201× to 1.439× | -9.1% | -16.1% to +15.4% |
| Stencil 2D, large | 1.326× | 1.352× | 1.309× to 1.398× | -1.9% | -5.2% to +1.0% |
| SpMV ELLPACK, large | 1.314× | 1.330× | 1.242× to 1.400× | -1.2% | -9.6% to +6.5% |
| Stencil 3D, large | 1.314× | 1.306× | 1.286× to 1.344× | +0.6% | -2.6% to +2.6% |
| Radix Sort, large | 1.287× | 1.285× | 1.275× to 1.299× | +0.1% | -1.0% to +1.5% |
| Radix Sort, stock | 1.170× | 1.196× | 1.170× to 1.216× | -2.2% | -4.0% to -0.1% |
| MD Grid, large | 1.240× | 1.185× | 1.093× to 1.232× | +4.6% | +0.6% to +13.1% |
| Merge Sort, small | 1.156× | 1.147× | 1.124× to 1.181× | +0.8% | -2.1% to +3.7% |
| SpMV CRS, large | 1.177× | 1.131× | 1.065× to 1.417× | +4.1% | -11.4% to +25.0% |
| Backprop, small | 1.063× | 1.055× | 1.052× to 1.059× | +0.8% | +0.1% to +2.1% |
| Stencil 2D, small | 1.038× | 1.028× | 0.963× to 1.098× | +0.9% | -4.6% to +7.7% |
| Backprop, stock | 1.032× | 1.026× | 1.025× to 1.030× | +0.6% | +0.2% to +0.9% |
| Backprop, large | 1.029× | 1.026× | 1.025× to 1.028× | +0.2% | 0.0% to +0.4% |
| MD KNN, stock | 0.892× | 0.883× ✓ | 0.865× to 0.903× | +1.1% | -1.9% to +4.0% |
| Stencil 3D, small | 0.857× | 0.857× ✓ | 0.803× to 0.894× | 0.0% | -4.3% to +8.2% |
| MD KNN, large | 0.827× | 0.843× ✓ | 0.807× to 0.867× | -2.0% | -4.9% to +1.8% |
| Merge Sort, stock | 0.819× | 0.827× ✓ | 0.814× to 0.842× | -1.0% | -2.4% to +0.9% |
| Merge Sort, large | 0.777× | 0.778× ✓ | 0.774× to 0.781× | -0.1% | -0.7% to +0.4% |
| Needleman–Wunsch, stock | 0.775× | 0.778× ✓ | 0.765× to 0.793× | -0.3% | -1.6% to +1.3% |
| Stencil 3D, stock | 0.726× | 0.740× ✓ | 0.717× to 0.767× | -1.9% | -5.7% to +2.7% |
| Needleman–Wunsch, large | 0.693× | 0.692× ✓ | 0.676× to 0.701× | +0.2% | -1.3% to +2.5% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.470× | 2.807× | 2.160× to 3.083× | -12.0% | -26.6% to +24.8% |
| Stencil 2D, stock | 2.500× | 2.417× | 2.353× to 2.521× | +3.4% | -1.7% to +5.6% |
| Stencil 2D, small | 2.389× | 2.361× | 2.206× to 2.530× | +1.2% | -4.7% to +6.2% |
| Needleman–Wunsch, small | 1.735× | 1.695× | 1.662× to 1.730× | +2.4% | -0.4% to +4.4% |
| SpMV ELLPACK, small | 1.572× | 1.607× | 1.483× to 1.732× | -2.2% | -6.5% to +7.8% |
| MD Grid, small | 1.573× | 1.571× | 1.534× to 1.610× | +0.2% | -2.7% to +18.9% |
| SpMV CRS, small | 1.527× | 1.563× | 1.428× to 1.654× | -2.3% | -9.1% to +12.8% |
| Stencil 2D, large | 1.522× | 1.552× | 1.527× to 1.609× | -1.9% | -4.1% to -0.3% |
| Radix Sort, small | 1.449× | 1.449× | 1.423× to 1.476× | 0.0% | -2.1% to +2.2% |
| SpMV CRS, large | 1.458× | 1.444× | 1.366× to 1.548× | +1.0% | -11.9% to +15.3% |
| SpMV ELLPACK, large | 1.437× | 1.385× | 1.300× to 1.517× | +3.7% | -5.0% to +10.2% |
| Radix Sort, large | 1.332× | 1.328× | 1.311× to 1.336× | +0.3% | -0.5% to +1.4% |
| Stencil 3D, large | 1.303× | 1.305× | 1.276× to 1.331× | -0.1% | -2.5% to +2.4% |
| MD KNN, small | 1.231× | 1.246× | 1.200× to 1.312× | -1.2% | -4.9% to +3.2% |
| MD Grid, large | 1.197× | 1.220× | 1.151× to 1.231× | -1.9% | -7.6% to +4.0% |
| Radix Sort, stock | 1.213× | 1.214× | 1.192× to 1.237× | -0.1% | -2.5% to +1.6% |
| SpMV CRS, stock | 1.211× | 1.211× | 1.170× to 1.314× | 0.0% | -8.1% to +4.8% |
| MD Grid, stock | 1.162× | 1.155× | 1.126× to 1.341× | +0.6% | -14.4% to +18.0% |
| Stencil 3D, small | 1.128× | 1.103× | 1.052× to 1.184× | +2.3% | -5.5% to +8.1% |
| Merge Sort, small | 1.072× | 1.069× | 1.036× to 1.105× | +0.3% | -2.8% to +4.0% |
| Backprop, small | 1.057× | 1.049× | 1.044× to 1.055× | +0.8% | +0.2% to +1.4% |
| Backprop, stock | 1.036× | 1.027× | 1.025× to 1.030× | +0.9% | +0.5% to +1.2% |
| Backprop, large | 1.029× | 1.023× | 1.021× to 1.024× | +0.6% | +0.4% to +0.7% |
| MD KNN, stock | 0.932× | 0.938× ✓ | 0.920× to 0.966× | -0.6% | -4.1% to +2.7% |
| Needleman–Wunsch, stock | 0.883× | 0.876× ✓ | 0.863× to 0.892× | +0.8% | -0.8% to +2.4% |
| Merge Sort, stock | 0.804× | 0.807× ✓ | 0.795× to 0.819× | -0.3% | -1.5% to +1.2% |
| Needleman–Wunsch, large | 0.806× | 0.806× ✓ | 0.782× to 0.815× | 0.0% | -2.2% to +3.1% |
| Merge Sort, large | 0.771× | 0.767× ✓ | 0.766× to 0.771× | +0.5% | -0.2% to +0.9% |
| MD KNN, large | 0.740× | 0.728× ✓ | 0.721× to 0.746× | +1.6% | -0.9% to +5.0% |
| Stencil 3D, stock | 0.673× | 0.693× ✓ | 0.666× to 0.711× | -2.9% | -5.2% to +2.5% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.916× | 11.685× | 10.853× to 12.653× | +2.0% | 0.0% to +5.0% |
| FFT | 9.351× | 9.291× | 9.132× to 9.553× | +0.6% | -2.0% to +2.6% |
| Viterbi | 8.501× | 8.495× | 8.374× to 8.639× | +0.1% | -0.5% to +0.7% |
| FFT Transpose | 6.677× | 6.762× | 6.626× to 6.934× | -1.3% | -3.0% to +1.4% |
| BFS Queue | 2.799× | 2.757× | 2.673× to 2.828× | +1.5% | -3.5% to +11.3% |
| GEMM Blocked | 2.385× | 2.370× | 2.316× to 2.403× | +0.6% | -0.5% to +2.9% |
| BFS Bulk | 2.348× | 2.322× | 2.233× to 2.389× | +1.1% | -1.7% to +4.3% |
| KMP | 1.743× | 1.711× | 1.669× to 1.753× | +1.8% | -0.4% to +3.2% |
| GEMM Cubic | 0.263× | 0.269× ✓ | 0.261× to 0.272× | -2.0% | -3.4% to +0.3% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 14.272× | 14.023× | 13.721× to 15.832× | +1.8% | -2.1% to +5.1% |
| FFT | 9.217× | 9.207× | 8.979× to 9.355× | +0.1% | -1.3% to +2.3% |
| Viterbi | 8.500× | 8.478× | 8.414× to 8.533× | +0.3% | -0.2% to +0.6% |
| FFT Transpose | 6.593× | 6.492× | 6.387× to 6.694× | +1.6% | -1.0% to +3.0% |
| BFS Queue | 2.581× | 2.656× | 2.468× to 2.746× | -2.8% | -6.3% to +4.7% |
| GEMM Blocked | 2.306× | 2.302× | 2.257× to 2.327× | +0.2% | -1.0% to +1.6% |
| BFS Bulk | 2.200× | 2.182× | 2.110× to 2.211× | +0.8% | -1.2% to +3.2% |
| KMP | 1.747× | 1.768× | 1.693× to 1.798× | -1.2% | -2.1% to +2.4% |
| GEMM Cubic | 0.262× | 0.262× ✓ | 0.258× to 0.267× | -0.1% | -2.2% to +1.7% |
