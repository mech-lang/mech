# MachSuite matched confidence intervals

Previous compiler `f5713c28e1` and new compiler `bef5b707d6` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.245× → 1.244× | +0.1% | 3/10 | 1.314× → 1.355× | -3.0% | 2/10 |
| Stock | 1.066× → 1.051× | +1.4% | 5/10 | 1.042× → 1.061× | -1.7% | 5/10 |
| Large | 0.906× → 0.908× | -0.3% | 6/10 | 0.981× → 0.982× | -0.2% | 6/10 |
| Optimization | 1.063× → 1.059× | +0.4% | 14/30 | 1.103× → 1.122× | -1.6% | 13/30 |
| Holdout | 3.139× → 3.135× | +0.1% | 1/9 | 3.134× → 3.125× | +0.3% | 1/9 |
| All 39 | 1.365× → 1.360× | +0.3% | 15/39 | 1.404× → 1.421× | -1.2% | 14/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.594× | 2.431× | 1.921× to 2.772× | +6.7% | -12.8% to +39.7% |
| Stencil 2D, stock | 2.061× | 2.000× | 1.845× to 2.141× | +3.0% | -1.8% to +7.5% |
| SpMV CRS, stock | 1.653× | 1.677× | 1.588× to 1.806× | -1.4% | -7.7% to +4.8% |
| SpMV ELLPACK, small | 1.603× | 1.671× | 1.555× to 1.791× | -4.1% | -12.7% to +2.6% |
| MD Grid, small | 1.627× | 1.605× | 1.519× to 1.733× | +1.4% | -9.2% to +8.3% |
| MD KNN, small | 1.507× | 1.557× | 1.457× to 1.614× | -3.2% | -7.4% to +4.8% |
| SpMV CRS, small | 1.628× | 1.542× | 1.383× to 1.646× | +5.6% | -4.6% to +16.7% |
| Radix Sort, small | 1.477× | 1.457× | 1.439× to 1.474× | +1.4% | -0.2% to +3.3% |
| Stencil 2D, large | 1.315× | 1.322× | 1.299× to 1.374× | -0.5% | -4.3% to +1.4% |
| Radix Sort, large | 1.296× | 1.306× | 1.278× to 1.323× | -0.7% | -2.9% to +1.9% |
| Needleman–Wunsch, small | 1.338× | 1.282× | 1.210× to 1.358× | +4.4% | -3.7% to +11.0% |
| SpMV ELLPACK, large | 1.183× | 1.199× | 1.127× to 1.288× | -1.3% | -9.4% to +14.4% |
| MD Grid, stock | 1.216× | 1.199× | 1.145× to 1.214× | +1.4% | -3.3% to +5.9% |
| Radix Sort, stock | 1.183× | 1.185× | 1.173× to 1.198× | -0.2% | -1.2% to +1.2% |
| SpMV CRS, large | 1.095× | 1.109× | 1.051× to 1.330× | -1.3% | -14.7% to +9.0% |
| Backprop, small | 0.975× | 0.981× ✓ | 0.973× to 0.988× | -0.6% | -1.8% to +0.6% |
| MD Grid, large | 0.972× | 0.973× ✓ | 0.963× to 0.978× | -0.1% | -0.9% to +1.1% |
| Backprop, stock | 0.949× | 0.950× ✓ | 0.948× to 0.951× | -0.1% | -0.3% to +0.1% |
| Backprop, large | 0.950× | 0.948× ✓ | 0.947× to 0.950× | +0.1% | -0.1% to +0.4% |
| Stencil 3D, large | 0.947× | 0.939× ✓ | 0.915× to 0.973× | +0.9% | -3.1% to +9.7% |
| Stencil 2D, small | 0.938× | 0.938× | 0.852× to 1.050× | 0.0% | -10.7% to +13.0% |
| Merge Sort, small | 0.917× | 0.917× ✓ | 0.882× to 0.934× | 0.0% | -4.5% to +4.0% |
| Stencil 3D, small | 0.845× | 0.874× ✓ | 0.808× to 0.931× | -3.4% | -11.5% to +3.6% |
| MD KNN, large | 0.859× | 0.859× ✓ | 0.846× to 0.876× | 0.0% | -2.2% to +2.1% |
| MD KNN, stock | 0.841× | 0.819× ✓ | 0.777× to 0.852× | +2.6% | -1.7% to +7.9% |
| Stencil 3D, stock | 0.598× | 0.597× ✓ | 0.557× to 0.629× | +0.3% | -5.7% to +7.4% |
| Merge Sort, stock | 0.575× | 0.570× ✓ | 0.566× to 0.578× | +0.8% | -1.6% to +2.5% |
| Needleman–Wunsch, stock | 0.543× | 0.538× ✓ | 0.530× to 0.547× | +0.9% | -0.7% to +3.1% |
| Merge Sort, large | 0.511× | 0.511× ✓ | 0.507× to 0.514× | 0.0% | -0.8% to +0.9% |
| Needleman–Wunsch, large | 0.439× | 0.437× ✓ | 0.433× to 0.442× | +0.4% | -0.6% to +1.2% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.269× | 2.546× | 2.059× to 2.848× | -10.9% | -34.8% to +21.4% |
| Stencil 2D, stock | 2.377× | 2.442× | 2.349× to 2.550× | -2.7% | -5.5% to +1.7% |
| Stencil 2D, small | 2.158× | 2.263× | 2.101× to 2.393× | -4.6% | -9.1% to +5.0% |
| SpMV ELLPACK, large | 2.029× | 2.041× | 1.907× to 2.175× | -0.6% | -9.2% to +9.5% |
| MD Grid, small | 1.456× | 1.577× | 1.449× to 1.673× | -7.7% | -14.5% to +3.9% |
| SpMV CRS, stock | 1.472× | 1.556× | 1.299× to 1.651× | -5.5% | -19.5% to +16.7% |
| SpMV ELLPACK, small | 1.500× | 1.554× | 1.423× to 1.642× | -3.5% | -10.2% to +7.1% |
| Stencil 2D, large | 1.549× | 1.534× | 1.515× to 1.561× | +1.0% | -1.9% to +2.8% |
| SpMV CRS, small | 1.501× | 1.483× | 1.414× to 1.648× | +1.2% | -6.5% to +9.5% |
| Radix Sort, small | 1.439× | 1.432× | 1.413× to 1.462× | +0.5% | -1.2% to +3.1% |
| Needleman–Wunsch, small | 1.373× | 1.403× | 1.365× to 1.462× | -2.2% | -5.8% to +3.1% |
| SpMV CRS, large | 1.287× | 1.327× | 1.243× to 1.581× | -3.0% | -19.2% to +6.3% |
| Radix Sort, large | 1.320× | 1.321× | 1.310× to 1.331× | -0.1% | -0.8% to +0.7% |
| MD KNN, small | 1.296× | 1.288× | 1.227× to 1.351× | +0.6% | -5.3% to +6.1% |
| Stencil 3D, small | 1.079× | 1.263× | 1.176× to 1.361× | -14.6% | -20.0% to -6.7% |
| Radix Sort, stock | 1.208× | 1.213× | 1.202× to 1.232× | -0.4% | -2.0% to +0.7% |
| MD Grid, stock | 1.060× | 1.054× | 1.029× to 1.147× | +0.6% | -8.8% to +8.0% |
| Backprop, small | 0.978× | 0.976× ✓ | 0.963× to 0.980× | +0.2% | -1.1% to +1.6% |
| MD Grid, large | 0.966× | 0.960× ✓ | 0.894× to 0.967× | +0.6% | -0.1% to +7.9% |
| Backprop, stock | 0.948× | 0.948× ✓ | 0.946× to 0.950× | 0.0% | -0.2% to +0.2% |
| Backprop, large | 0.947× | 0.947× ✓ | 0.945× to 0.948× | 0.0% | -0.2% to +0.3% |
| MD KNN, stock | 0.894× | 0.913× ✓ | 0.852× to 0.966× | -2.1% | -8.5% to +9.0% |
| Stencil 3D, large | 0.915× | 0.911× ✓ | 0.888× to 0.934× | +0.5% | -2.4% to +4.1% |
| MD KNN, large | 0.801× | 0.806× ✓ | 0.796× to 0.817× | -0.6% | -2.3% to +1.0% |
| Merge Sort, small | 0.802× | 0.794× ✓ | 0.782× to 0.811× | +1.1% | -1.8% to +4.5% |
| Needleman–Wunsch, stock | 0.599× | 0.595× ✓ | 0.583× to 0.604× | +0.7% | -0.9% to +2.4% |
| Merge Sort, stock | 0.549× | 0.541× ✓ | 0.533× to 0.551× | +1.4% | -0.5% to +3.5% |
| Stencil 3D, stock | 0.533× | 0.522× ✓ | 0.503× to 0.540× | +2.2% | -1.8% to +6.5% |
| Merge Sort, large | 0.505× | 0.503× ✓ | 0.501× to 0.510× | +0.4% | -1.2% to +0.9% |
| Needleman–Wunsch, large | 0.455× | 0.454× ✓ | 0.450× to 0.459× | +0.2% | -0.9% to +1.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.030× | 9.155× | 8.971× to 9.330× | -1.4% | -2.9% to +0.3% |
| Viterbi | 8.465× | 8.378× | 8.240× to 8.466× | +1.0% | -0.5% to +2.6% |
| AES | 8.220× | 8.193× | 7.578× to 8.844× | +0.3% | -2.3% to +3.3% |
| FFT Transpose | 6.945× | 6.982× | 6.796× to 7.055× | -0.5% | -2.7% to +1.8% |
| BFS Queue | 2.864× | 2.903× | 2.762× to 2.956× | -1.3% | -5.1% to +2.6% |
| BFS Bulk | 2.381× | 2.333× | 2.267× to 2.419× | +2.1% | -0.9% to +6.8% |
| GEMM Blocked | 2.163× | 2.160× | 2.133× to 2.208× | +0.1% | -1.8% to +1.7% |
| KMP | 1.729× | 1.732× | 1.670× to 1.764× | -0.2% | -1.4% to +2.1% |
| GEMM Cubic | 0.266× | 0.263× ✓ | 0.260× to 0.271× | +1.0% | -1.0% to +1.8% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.827× | 9.756× | 8.967× to 10.148× | +0.7% | -3.2% to +3.7% |
| FFT | 8.940× | 8.933× | 8.801× to 9.147× | +0.1% | -0.9% to +1.2% |
| Viterbi | 8.367× | 8.396× | 8.305× to 8.481× | -0.4% | -1.4% to +0.6% |
| FFT Transpose | 6.798× | 6.730× | 6.609× to 6.857× | +1.0% | -1.3% to +2.6% |
| BFS Queue | 2.832× | 2.841× | 2.740× to 3.023× | -0.3% | -7.0% to +5.2% |
| BFS Bulk | 2.243× | 2.226× | 2.135× to 2.342× | +0.8% | -3.8% to +4.2% |
| GEMM Blocked | 2.072× | 2.059× | 2.031× to 2.090× | +0.6% | -0.1% to +1.9% |
| KMP | 1.723× | 1.722× | 1.670× to 1.752× | 0.0% | -0.6% to +1.6% |
| GEMM Cubic | 0.258× | 0.258× ✓ | 0.255× to 0.268× | 0.0% | -1.9% to +1.4% |
