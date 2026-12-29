# MachSuite matched confidence intervals

Previous compiler `5c8b5ad9bf` and new compiler `ce6b15b845` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.300× → 1.301× | -0.1% | 1/10 | 1.374× → 1.381× | -0.5% | 0/10 |
| Stock | 1.181× → 1.157× | +2.1% | 4/10 | 1.098× → 1.086× | +1.1% | 4/10 |
| Large | 1.022× → 1.005× | +1.8% | 3/10 | 1.053× → 1.034× | +1.9% | 3/10 |
| Optimization | 1.162× → 1.148× | +1.3% | 8/30 | 1.167× → 1.158× | +0.8% | 7/30 |
| Holdout | 3.189× → 3.189× | 0.0% | 1/9 | 3.188× → 3.152× | +1.1% | 1/9 |
| All 39 | 1.467× → 1.453× | +1.0% | 9/39 | 1.472× → 1.459× | +0.9% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.602× | 2.152× | 2.008× to 2.741× | +20.9% | -9.1% to +39.3% |
| Stencil 2D, stock | 2.045× | 2.083× | 1.987× to 2.164× | -1.8% | -4.8% to +1.6% |
| SpMV CRS, stock | 2.008× | 2.057× | 1.760× to 2.352× | -2.4% | -17.2% to +17.3% |
| SpMV ELLPACK, small | 1.715× | 1.686× | 1.583× to 1.781× | +1.7% | -4.2% to +9.9% |
| SpMV CRS, small | 1.603× | 1.667× | 1.530× to 1.840× | -3.8% | -13.6% to +1.0% |
| MD Grid, small | 1.727× | 1.604× | 1.553× to 1.770× | +7.7% | -3.3% to +15.9% |
| Radix Sort, small | 1.462× | 1.471× | 1.442× to 1.505× | -0.6% | -2.6% to +2.4% |
| MD KNN, small | 1.404× | 1.404× | 1.366× to 1.471× | 0.0% | -4.0% to +5.1% |
| Stencil 3D, large | 1.338× | 1.351× | 1.328× to 1.376× | -0.9% | -2.9% to +1.9% |
| Needleman–Wunsch, small | 1.268× | 1.339× | 1.261× to 1.395× | -5.3% | -13.6% to +3.0% |
| SpMV ELLPACK, large | 1.297× | 1.330× | 1.237× to 1.416× | -2.4% | -7.8% to +7.7% |
| Stencil 2D, large | 1.306× | 1.311× | 1.293× to 1.350× | -0.4% | -2.9% to +0.9% |
| Radix Sort, large | 1.291× | 1.301× | 1.285× to 1.311× | -0.7% | -1.9% to +1.6% |
| MD Grid, stock | 1.359× | 1.276× | 1.184× to 1.327× | +6.5% | -9.0% to +12.1% |
| Radix Sort, stock | 1.179× | 1.165× | 1.143× to 1.204× | +1.3% | -0.8% to +3.4% |
| Merge Sort, small | 1.156× | 1.138× | 1.120× to 1.173× | +1.6% | -0.5% to +3.2% |
| SpMV CRS, large | 1.152× | 1.128× | 1.088× to 1.236× | +2.2% | -6.9% to +10.7% |
| Stencil 2D, small | 1.038× | 1.057× | 0.990× to 1.132× | -1.8% | -7.6% to +5.4% |
| Backprop, small | 1.053× | 1.054× | 1.050× to 1.064× | 0.0% | -1.0% to +1.1% |
| MD Grid, large | 1.241× | 1.040× | 0.993× to 1.105× | +19.3% | +12.1% to +25.2% |
| Backprop, stock | 1.030× | 1.031× | 1.026× to 1.035× | -0.1% | -0.5% to +0.5% |
| Backprop, large | 1.028× | 1.027× | 1.026× to 1.029× | +0.1% | -0.1% to +0.2% |
| MD KNN, stock | 0.917× | 0.916× ✓ | 0.881× to 0.945× | 0.0% | -4.2% to +3.9% |
| Stencil 3D, small | 0.880× | 0.880× ✓ | 0.821× to 0.947× | 0.0% | -10.7% to +11.8% |
| Merge Sort, stock | 0.837× | 0.835× ✓ | 0.822× to 0.855× | +0.1% | -1.9% to +2.1% |
| MD KNN, large | 0.837× | 0.820× ✓ | 0.808× to 0.830× | +2.0% | -0.5% to +3.6% |
| Merge Sort, large | 0.778× | 0.778× ✓ | 0.775× to 0.781× | 0.0% | -0.6% to +0.6% |
| Stencil 3D, stock | 0.724× | 0.731× ✓ | 0.715× to 0.742× | -1.1% | -3.0% to +2.0% |
| Needleman–Wunsch, stock | 0.542× | 0.542× ✓ | 0.529× to 0.556× | -0.1% | -2.5% to +1.8% |
| Needleman–Wunsch, large | 0.445× | 0.445× ✓ | 0.435× to 0.453× | +0.2% | -1.4% to +1.6% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.403× | 2.420× | 2.361× to 2.508× | -0.7% | -4.8% to +1.8% |
| Stencil 2D, small | 2.105× | 2.105× | 1.951× to 2.223× | 0.0% | -4.8% to +5.0% |
| SpMV ELLPACK, small | 1.673× | 1.725× | 1.566× to 1.929× | -3.0% | -12.9% to +8.9% |
| SpMV CRS, small | 1.607× | 1.589× | 1.428× to 1.749× | +1.1% | -11.3% to +12.5% |
| SpMV ELLPACK, stock | 1.539× | 1.549× | 1.415× to 1.728× | -0.6% | -11.6% to +7.9% |
| Stencil 2D, large | 1.541× | 1.510× | 1.484× to 1.549× | +2.1% | -0.6% to +3.0% |
| Radix Sort, small | 1.447× | 1.425× | 1.389× to 1.453× | +1.6% | -0.8% to +3.4% |
| SpMV ELLPACK, large | 1.411× | 1.417× | 1.326× to 1.491× | -0.4% | -5.0% to +5.6% |
| MD Grid, small | 1.376× | 1.390× | 1.289× to 1.536× | -1.0% | -10.6% to +15.2% |
| SpMV CRS, large | 1.417× | 1.375× | 1.270× to 1.430× | +3.0% | -3.0% to +40.9% |
| Needleman–Wunsch, small | 1.338× | 1.344× | 1.311× to 1.383× | -0.5% | -3.9% to +2.3% |
| Radix Sort, large | 1.321× | 1.327× | 1.319× to 1.337× | -0.4% | -1.7% to 0.0% |
| Stencil 3D, large | 1.284× | 1.301× | 1.286× to 1.320× | -1.3% | -2.4% to +0.5% |
| MD Grid, stock | 1.378× | 1.245× | 1.219× to 1.268× | +10.6% | +2.4% to +13.4% |
| SpMV CRS, stock | 1.243× | 1.243× | 1.198× to 1.313× | 0.0% | -6.8% to +4.0% |
| MD KNN, small | 1.197× | 1.227× | 1.185× to 1.273× | -2.5% | -6.0% to +2.5% |
| Radix Sort, stock | 1.220× | 1.205× | 1.179× to 1.233× | +1.2% | -0.3% to +3.7% |
| Stencil 3D, small | 1.173× | 1.173× | 1.117× to 1.216× | 0.0% | -5.4% to +4.7% |
| Merge Sort, small | 1.073× | 1.082× | 1.049× to 1.111× | -0.8% | -3.3% to +2.5% |
| MD Grid, large | 1.225× | 1.081× | 1.051× to 1.093× | +13.3% | +10.5% to +17.2% |
| Backprop, small | 1.059× | 1.056× | 1.049× to 1.065× | +0.3% | -0.7% to +1.5% |
| Backprop, stock | 1.029× | 1.029× | 1.026× to 1.031× | 0.0% | -0.3% to +0.4% |
| Backprop, large | 1.024× | 1.025× | 1.023× to 1.027× | -0.1% | -0.3% to +0.2% |
| MD KNN, stock | 0.945× | 0.942× ✓ | 0.918× to 0.971× | +0.3% | -2.4% to +4.3% |
| Merge Sort, stock | 0.811× | 0.814× ✓ | 0.796× to 0.830× | -0.4% | -2.1% to +1.2% |
| Merge Sort, large | 0.773× | 0.774× ✓ | 0.771× to 0.776× | -0.1% | -0.6% to +0.4% |
| MD KNN, large | 0.731× | 0.721× ✓ | 0.702× to 0.726× | +1.5% | -0.5% to +4.9% |
| Stencil 3D, stock | 0.687× | 0.682× ✓ | 0.671× to 0.701× | +0.7% | -2.9% to +2.0% |
| Needleman–Wunsch, stock | 0.607× | 0.607× ✓ | 0.592× to 0.614× | -0.1% | -2.1% to +2.5% |
| Needleman–Wunsch, large | 0.454× | 0.446× ✓ | 0.437× to 0.456× | +1.8% | +0.1% to +3.5% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.489× | 9.326× | 9.216× to 9.537× | +1.7% | -0.1% to +2.2% |
| AES | 8.812× | 8.891× | 8.111× to 9.529× | -0.9% | -4.5% to +3.3% |
| Viterbi | 8.174× | 8.186× | 8.121× to 8.248× | -0.1% | -0.6% to +0.7% |
| FFT Transpose | 6.533× | 6.530× | 6.398× to 6.721× | 0.0% | -2.3% to +1.9% |
| BFS Queue | 2.844× | 2.909× | 2.708× to 3.082× | -2.2% | -7.9% to +7.6% |
| GEMM Blocked | 2.431× | 2.416× | 2.367× to 2.468× | +0.6% | -1.6% to +2.2% |
| BFS Bulk | 2.471× | 2.403× | 2.282× to 2.555× | +2.8% | -5.7% to +7.7% |
| KMP | 1.620× | 1.629× | 1.159× to 1.731× | -0.5% | -1.5% to +0.5% |
| GEMM Cubic | 0.276× | 0.280× ✓ | 0.274× to 0.287× | -1.5% | -3.8% to +1.1% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 10.267× | 10.067× | 9.447× to 11.685× | +2.0% | -1.3% to +9.2% |
| FFT | 9.052× | 9.101× | 8.981× to 9.405× | -0.5% | -1.2% to +1.0% |
| Viterbi | 8.237× | 8.175× | 8.104× to 8.263× | +0.8% | -0.3% to +1.7% |
| FFT Transpose | 6.392× | 6.500× | 6.331× to 6.599× | -1.7% | -3.1% to -0.3% |
| BFS Queue | 2.722× | 2.666× | 2.461× to 2.925× | +2.1% | -6.2% to +11.8% |
| GEMM Blocked | 2.309× | 2.301× | 2.261× to 2.360× | +0.3% | -2.1% to +1.9% |
| BFS Bulk | 2.360× | 2.184× | 2.115× to 2.308× | +8.0% | +1.3% to +13.4% |
| KMP | 1.743× | 1.739× | 1.186× to 1.756× | +0.2% | -1.0% to +1.7% |
| GEMM Cubic | 0.269× | 0.271× ✓ | 0.266× to 0.276× | -0.8% | -2.3% to +2.0% |
