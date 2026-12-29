# MachSuite matched confidence intervals

Previous compiler `373fe61225` and new compiler `e319c0b5ab` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.396× → 1.397× | -0.1% | 1/10 | 1.542× → 1.572× | -1.9% | 0/10 |
| Stock | 1.272× → 1.249× | +1.9% | 3/10 | 1.312× → 1.291× | +1.7% | 3/10 |
| Large | 1.154× → 1.152× | +0.2% | 2/10 | 1.229× → 1.232× | -0.2% | 2/10 |
| Optimization | 1.270× → 1.262× | +0.6% | 6/30 | 1.355× → 1.357× | -0.2% | 5/30 |
| Holdout | 3.582× → 3.579× | +0.1% | 1/9 | 3.529× → 3.537× | -0.2% | 1/9 |
| All 39 | 1.614× → 1.605× | +0.5% | 7/39 | 1.690× → 1.693× | -0.2% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.150× | 2.100× | 2.012× to 2.188× | +2.4% | -1.2% to +5.1% |
| SpMV CRS, stock | 2.203× | 2.081× | 1.794× to 2.330× | +5.9% | -10.5% to +29.8% |
| MD Grid, small | 1.942× | 1.930× | 1.861× to 2.089× | +0.6% | -6.3% to +11.0% |
| SpMV CRS, small | 1.569× | 1.616× | 1.499× to 1.796× | -2.9% | -12.7% to +3.9% |
| SpMV ELLPACK, small | 1.571× | 1.599× | 1.460× to 1.719× | -1.8% | -7.7% to +3.8% |
| Radix Sort, small | 1.581× | 1.582× | 1.559× to 1.606× | -0.1% | -1.5% to +3.3% |
| SpMV ELLPACK, stock | 1.542× | 1.576× | 1.457× to 1.687× | -2.2% | -11.6% to +14.0% |
| MD KNN, small | 1.575× | 1.561× | 1.507× to 1.647× | +0.9% | -4.4% to +4.7% |
| Backprop, large | 1.479× | 1.483× | 1.480× to 1.484× | -0.2% | -0.4% to 0.0% |
| MD Grid, stock | 1.520× | 1.475× | 1.428× to 1.524× | +3.1% | -3.2% to +13.4% |
| Backprop, small | 1.437× | 1.438× | 1.434× to 1.459× | 0.0% | -1.4% to +0.8% |
| Backprop, stock | 1.426× | 1.425× | 1.423× to 1.428× | 0.0% | -0.2% to +0.6% |
| Needleman–Wunsch, small | 1.405× | 1.417× | 1.383× to 1.441× | -0.8% | -2.9% to +2.0% |
| MD Grid, large | 1.420× | 1.405× | 1.351× to 1.459× | +1.1% | -6.5% to +11.0% |
| Stencil 2D, large | 1.380× | 1.392× | 1.365× to 1.419× | -0.9% | -2.9% to +1.5% |
| Radix Sort, large | 1.390× | 1.387× | 1.378× to 1.398× | +0.2% | -0.4% to +1.3% |
| Stencil 3D, large | 1.308× | 1.321× | 1.298× to 1.344× | -1.0% | -3.0% to +1.3% |
| Radix Sort, stock | 1.270× | 1.275× | 1.260× to 1.294× | -0.4% | -2.1% to +0.9% |
| SpMV ELLPACK, large | 1.246× | 1.262× | 1.158× to 1.330× | -1.3% | -9.0% to +9.5% |
| Merge Sort, small | 1.180× | 1.186× | 1.158× to 1.219× | -0.5% | -4.5% to +2.6% |
| Stencil 2D, small | 1.158× | 1.158× | 1.047× to 1.200× | 0.0% | -10.1% to +7.1% |
| MD KNN, large | 1.062× | 1.072× | 1.031× to 1.101× | -0.9% | -3.5% to +3.8% |
| MD KNN, stock | 1.133× | 1.065× | 1.034× to 1.102× | +6.4% | +2.9% to +9.5% |
| SpMV CRS, large | 1.111× | 1.049× | 0.981× to 1.098× | +6.0% | -3.6% to +16.9% |
| Merge Sort, stock | 0.834× | 0.832× ✓ | 0.819× to 0.851× | +0.2% | -1.4% to +2.1% |
| Stencil 3D, small | 0.853× | 0.824× ✓ | 0.797× to 0.894× | +3.5% | -5.4% to +10.9% |
| Needleman–Wunsch, stock | 0.794× | 0.794× ✓ | 0.782× to 0.807× | -0.1% | -1.7% to +1.7% |
| Merge Sort, large | 0.775× | 0.776× ✓ | 0.774× to 0.779× | -0.2% | -0.6% to +0.3% |
| Stencil 3D, stock | 0.738× | 0.711× ✓ | 0.695× to 0.725× | +3.8% | +0.9% to +8.9% |
| Needleman–Wunsch, large | 0.698× | 0.703× ✓ | 0.697× to 0.710× | -0.8% | -1.9% to +0.6% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.389× | 2.555× | 2.326× to 2.713× | -6.5% | -12.5% to 0.0% |
| Stencil 2D, stock | 2.537× | 2.529× | 2.483× to 2.638× | +0.3% | -2.6% to +4.7% |
| MD Grid, small | 1.904× | 2.155× | 2.011× to 2.271× | -11.6% | -16.3% to +1.6% |
| SpMV ELLPACK, stock | 1.843× | 1.823× | 1.680× to 1.989× | +1.1% | -3.6% to +8.4% |
| SpMV CRS, stock | 2.030× | 1.820× | 1.735× to 1.910× | +11.5% | -1.6% to +20.0% |
| Needleman–Wunsch, small | 1.775× | 1.793× | 1.702× to 1.919× | -1.0% | -7.5% to +5.4% |
| Stencil 2D, large | 1.616× | 1.612× | 1.583× to 1.647× | +0.3% | -1.5% to +2.0% |
| SpMV CRS, large | 1.556× | 1.590× | 1.500× to 1.817× | -2.2% | -13.5% to +30.3% |
| SpMV ELLPACK, small | 1.590× | 1.589× | 1.431× to 1.685× | 0.0% | -7.5% to +9.8% |
| Radix Sort, small | 1.590× | 1.583× | 1.561× to 1.633× | +0.4% | -2.7% to +2.0% |
| SpMV CRS, small | 1.482× | 1.482× | 1.394× to 1.578× | 0.0% | -7.1% to +7.7% |
| MD Grid, large | 1.458× | 1.471× | 1.337× to 1.527× | -0.9% | -9.5% to +10.5% |
| SpMV ELLPACK, large | 1.434× | 1.446× | 1.355× to 1.548× | -0.8% | -7.1% to +6.9% |
| MD Grid, stock | 1.389× | 1.431× | 1.383× to 1.562× | -2.9% | -10.9% to +1.3% |
| Backprop, small | 1.429× | 1.428× | 1.426× to 1.435× | +0.1% | -0.3% to +1.0% |
| Backprop, stock | 1.427× | 1.426× | 1.424× to 1.429× | +0.1% | -0.3% to +0.3% |
| Backprop, large | 1.419× | 1.419× | 1.417× to 1.424× | 0.0% | -0.3% to +0.2% |
| Radix Sort, large | 1.402× | 1.403× | 1.386× to 1.422× | -0.1% | -1.3% to +0.9% |
| MD KNN, small | 1.411× | 1.364× | 1.323× to 1.414× | +3.4% | -0.6% to +6.8% |
| Stencil 3D, large | 1.310× | 1.299× | 1.281× to 1.312× | +0.8% | -0.7% to +3.5% |
| Radix Sort, stock | 1.303× | 1.293× | 1.275× to 1.318× | +0.7% | -1.1% to +2.1% |
| Stencil 3D, small | 1.147× | 1.174× | 1.116× to 1.284× | -2.3% | -10.4% to +3.6% |
| MD KNN, stock | 1.244× | 1.163× | 1.131× to 1.198× | +6.9% | +3.4% to +9.1% |
| Merge Sort, small | 1.089× | 1.092× | 1.063× to 1.137× | -0.3% | -4.5% to +3.6% |
| MD KNN, large | 1.035× | 1.024× | 1.009× to 1.043× | +1.1% | -0.5% to +3.1% |
| Needleman–Wunsch, stock | 0.894× | 0.890× ✓ | 0.869× to 0.903× | +0.5% | -1.1% to +2.0% |
| Merge Sort, stock | 0.812× | 0.824× ✓ | 0.807× to 0.837× | -1.4% | -3.1% to +0.1% |
| Merge Sort, large | 0.771× | 0.768× ✓ | 0.766× to 0.776× | +0.4% | -0.3% to +0.9% |
| Needleman–Wunsch, large | 0.720× | 0.725× ✓ | 0.711× to 0.735× | -0.7% | -2.1% to +1.2% |
| Stencil 3D, stock | 0.685× | 0.680× ✓ | 0.670× to 0.698× | +0.7% | -2.4% to +3.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.372× | 9.352× | 9.153× to 9.462× | +0.2% | -2.0% to +1.7% |
| AES | 9.004× | 8.739× | 8.222× to 9.511× | +3.0% | -0.3% to +5.4% |
| Viterbi | 8.585× | 8.580× | 8.302× to 8.659× | +0.1% | -0.2% to +0.3% |
| FFT Transpose | 6.526× | 6.510× | 6.364× to 6.622× | +0.2% | -1.6% to +2.3% |
| BFS Queue | 3.639× | 3.680× | 3.589× to 3.854× | -1.1% | -5.1% to +4.5% |
| BFS Bulk | 3.160× | 3.164× | 3.013× to 3.262× | -0.1% | -4.7% to +4.2% |
| GEMM Blocked | 2.948× | 2.961× | 2.907× to 3.005× | -0.4% | -1.9% to +1.1% |
| KMP | 2.257× | 2.264× | 2.189× to 2.316× | -0.3% | -2.3% to +0.6% |
| GEMM Cubic | 0.268× | 0.271× ✓ | 0.268× to 0.276× | -0.9% | -2.2% to +0.5% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.390× | 9.393× | 9.188× to 9.543× | 0.0% | -1.1% to +1.5% |
| AES | 9.333× | 9.234× | 8.783× to 10.148× | +1.1% | -2.2% to +2.9% |
| Viterbi | 8.600× | 8.606× | 8.357× to 8.746× | -0.1% | -0.4% to +0.2% |
| FFT Transpose | 6.446× | 6.487× | 6.429× to 6.587× | -0.6% | -2.1% to +0.9% |
| BFS Queue | 3.681× | 3.857× | 3.735× to 3.990× | -4.6% | -8.2% to -1.5% |
| GEMM Blocked | 2.802× | 2.800× | 2.771× to 2.818× | +0.1% | -0.9% to +1.9% |
| BFS Bulk | 2.782× | 2.729× | 2.653× to 2.803× | +1.9% | -1.9% to +5.5% |
| KMP | 2.283× | 2.277× | 2.218× to 2.302× | +0.3% | -0.2% to +2.0% |
| GEMM Cubic | 0.267× | 0.267× ✓ | 0.264× to 0.271× | +0.1% | -1.6% to +1.0% |
