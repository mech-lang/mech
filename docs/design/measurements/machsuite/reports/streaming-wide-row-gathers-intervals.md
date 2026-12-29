# MachSuite matched confidence intervals

Previous compiler `7a97401cda` and new compiler `679bb88a76` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.353× → 1.327× | +2.0% | 1/10 | 1.509× → 1.516× | -0.5% | 0/10 |
| Stock | 1.215× → 1.221× | -0.6% | 4/10 | 1.228× → 1.223× | +0.4% | 4/10 |
| Large | 1.105× → 1.111× | -0.5% | 3/10 | 1.159× → 1.136× | +1.9% | 3/10 |
| Optimization | 1.220× → 1.216× | +0.3% | 8/30 | 1.290× → 1.282× | +0.6% | 7/30 |
| Holdout | 3.114× → 3.139× | -0.8% | 1/9 | 3.125× → 3.132× | -0.2% | 1/9 |
| All 39 | 1.515× → 1.514× | 0.0% | 9/39 | 1.582× → 1.576× | +0.4% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.216× | 2.266× | 1.950× to 2.700× | -2.2% | -25.5% to +19.3% |
| Stencil 2D, stock | 1.976× | 1.976× | 1.881× to 2.068× | 0.0% | -3.6% to +3.8% |
| SpMV CRS, stock | 1.983× | 1.958× | 1.717× to 2.312× | +1.3% | -17.5% to +15.4% |
| MD Grid, small | 1.740× | 1.716× | 1.627× to 2.011× | +1.4% | -13.8% to +17.7% |
| SpMV CRS, small | 1.588× | 1.589× | 1.528× to 1.750× | 0.0% | -8.5% to +4.7% |
| SpMV ELLPACK, small | 1.618× | 1.578× | 1.403× to 1.705× | +2.5% | -6.4% to +11.4% |
| MD Grid, stock | 1.503× | 1.545× | 1.334× to 1.570× | -2.7% | -11.4% to +11.3% |
| Radix Sort, small | 1.477× | 1.475× | 1.431× to 1.496× | +0.1% | -1.4% to +3.1% |
| Needleman–Wunsch, small | 1.578× | 1.467× | 1.425× to 1.588× | +7.5% | -6.9% to +14.6% |
| MD KNN, small | 1.472× | 1.431× | 1.374× to 1.500× | +2.9% | -0.5% to +7.1% |
| MD Grid, large | 1.426× | 1.423× | 1.301× to 1.447× | +0.2% | -13.5% to +7.8% |
| Backprop, large | 1.349× | 1.353× | 1.051× to 1.355× | -0.3% | -22.3% to +28.6% |
| Stencil 3D, large | 1.318× | 1.324× | 1.308× to 1.353× | -0.4% | -3.3% to +0.9% |
| Stencil 2D, large | 1.316× | 1.304× | 1.282× to 1.344× | +0.9% | -2.3% to +2.2% |
| Radix Sort, large | 1.294× | 1.302× | 1.283× to 1.326× | -0.6% | -2.5% to +2.2% |
| SpMV ELLPACK, large | 1.303× | 1.276× | 1.207× to 1.351× | +2.1% | -3.6% to +11.9% |
| Radix Sort, stock | 1.176× | 1.171× | 1.159× to 1.190× | +0.4% | -1.9% to +1.7% |
| Stencil 2D, small | 1.159× | 1.158× | 1.056× to 1.229× | 0.0% | -5.1% to +6.1% |
| Merge Sort, small | 1.169× | 1.146× | 1.131× to 1.167× | +2.1% | -0.5% to +5.2% |
| SpMV CRS, large | 1.107× | 1.135× | 1.069× to 1.224× | -2.5% | -10.6% to +7.8% |
| Backprop, small | 1.109× | 1.107× | 1.100× to 1.119× | +0.2% | -1.1% to +2.8% |
| Backprop, stock | 1.052× | 1.052× | 1.049× to 1.053× | +0.1% | -0.2% to +0.4% |
| MD KNN, stock | 0.889× | 0.920× ✓ | 0.877× to 0.946× | -3.3% | -6.5% to +1.3% |
| Stencil 3D, small | 0.891× | 0.862× ✓ | 0.800× to 0.933× | +3.4% | -6.5% to +14.5% |
| MD KNN, large | 0.812× | 0.843× ✓ | 0.817× to 0.877× | -3.7% | -7.2% to +0.2% |
| Merge Sort, stock | 0.833× | 0.825× ✓ | 0.815× to 0.837× | +1.0% | -0.8% to +2.7% |
| Needleman–Wunsch, stock | 0.784× | 0.794× ✓ | 0.782× to 0.802× | -1.2% | -2.5% to +0.5% |
| Merge Sort, large | 0.778× | 0.779× ✓ | 0.777× to 0.782× | -0.2% | -0.5% to +0.2% |
| Stencil 3D, stock | 0.746× | 0.737× ✓ | 0.721× to 0.757× | +1.3% | -3.4% to +3.9% |
| Needleman–Wunsch, large | 0.692× | 0.693× ✓ | 0.687× to 0.697× | -0.1% | -0.5% to +0.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.882× | 2.892× | 2.700× to 3.109× | -0.3% | -7.8% to +4.4% |
| Stencil 2D, stock | 2.496× | 2.437× | 2.333× to 2.535× | +2.4% | -2.3% to +6.2% |
| Stencil 2D, small | 2.306× | 2.279× | 2.050× to 2.468× | +1.2% | -2.5% to +9.1% |
| MD Grid, small | 1.708× | 1.906× | 1.670× to 2.000× | -10.4% | -16.6% to +4.8% |
| SpMV ELLPACK, small | 1.856× | 1.750× | 1.574× to 1.840× | +6.1% | -3.8% to +12.8% |
| Needleman–Wunsch, small | 1.736× | 1.733× | 1.699× to 1.764× | +0.2% | -1.8% to +2.3% |
| SpMV CRS, small | 1.554× | 1.537× | 1.474× to 1.630× | +1.1% | -5.8% to +8.1% |
| Stencil 2D, large | 1.529× | 1.527× | 1.495× to 1.557× | +0.1% | -1.8% to +2.2% |
| Radix Sort, small | 1.456× | 1.454× | 1.431× to 1.478× | +0.1% | -1.7% to +2.7% |
| SpMV CRS, large | 1.510× | 1.449× | 1.387× to 1.571× | +4.2% | -4.8% to +37.5% |
| MD Grid, stock | 1.423× | 1.439× | 1.267× to 1.496× | -1.1% | -14.7% to +17.6% |
| SpMV ELLPACK, large | 1.530× | 1.429× | 1.349× to 1.506× | +7.1% | -2.1% to +13.9% |
| MD Grid, large | 1.405× | 1.399× | 1.315× to 1.420× | +0.4% | -3.0% to +6.9% |
| Backprop, small | 1.373× | 1.379× | 1.311× to 1.386× | -0.5% | -18.0% to +4.4% |
| Radix Sort, large | 1.335× | 1.330× | 1.317× to 1.341× | +0.4% | -0.6% to +1.4% |
| Stencil 3D, large | 1.306× | 1.303× | 1.282× to 1.321× | +0.2% | -2.0% to +2.6% |
| MD KNN, small | 1.239× | 1.239× | 1.177× to 1.281× | 0.0% | -3.7% to +6.8% |
| SpMV CRS, stock | 1.264× | 1.236× | 1.179× to 1.339× | +2.3% | -4.7% to +10.9% |
| Radix Sort, stock | 1.232× | 1.226× | 1.213× to 1.243× | +0.5% | -1.2% to +1.7% |
| Stencil 3D, small | 1.145× | 1.197× | 1.103× to 1.324× | -4.4% | -14.3% to +4.5% |
| Merge Sort, small | 1.098× | 1.068× | 1.044× to 1.107× | +2.8% | -1.1% to +4.8% |
| Backprop, stock | 1.054× | 1.055× | 1.052× to 1.068× | -0.1% | -1.4% to +0.3% |
| Backprop, large | 1.046× | 1.046× | 1.045× to 1.049× | 0.0% | -0.4% to +0.1% |
| MD KNN, stock | 0.949× | 0.966× ✓ | 0.924× to 0.997× | -1.8% | -5.9% to +2.5% |
| Needleman–Wunsch, stock | 0.876× | 0.878× ✓ | 0.868× to 0.895× | -0.2% | -1.9% to +1.3% |
| Merge Sort, stock | 0.798× | 0.801× ✓ | 0.794× to 0.810× | -0.4% | -1.3% to +0.7% |
| Needleman–Wunsch, large | 0.788× | 0.791× ✓ | 0.786× to 0.798× | -0.4% | -0.9% to +0.1% |
| Merge Sort, large | 0.773× | 0.770× ✓ | 0.769× to 0.773× | +0.3% | -0.1% to +0.7% |
| MD KNN, large | 0.790× | 0.735× ✓ | 0.726× to 0.763× | +7.5% | +3.4% to +9.2% |
| Stencil 3D, stock | 0.697× | 0.679× ✓ | 0.670× to 0.694× | +2.7% | 0.0% to +3.9% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.422× | 9.429× | 9.133× to 9.636× | -0.1% | -1.8% to +1.6% |
| Viterbi | 8.180× | 8.206× | 8.155× to 8.425× | -0.3% | -0.5% to 0.0% |
| AES | 7.603× | 7.728× | 7.333× to 9.179× | -1.6% | -3.8% to +1.3% |
| FFT Transpose | 6.468× | 6.420× | 6.340× to 6.557× | +0.7% | -1.5% to +2.2% |
| BFS Queue | 2.720× | 2.835× | 2.738× to 2.995× | -4.0% | -9.2% to +0.3% |
| GEMM Blocked | 2.425× | 2.427× | 2.396× to 2.454× | -0.1% | -1.4% to +1.0% |
| BFS Bulk | 2.323× | 2.367× | 2.303× to 2.437× | -1.8% | -5.0% to +1.9% |
| KMP | 1.754× | 1.754× | 1.512× to 1.772× | 0.0% | -2.0% to +3.0% |
| GEMM Cubic | 0.270× | 0.270× ✓ | 0.268× to 0.275× | -0.1% | -1.2% to +0.8% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.128× | 9.101× | 8.953× to 9.339× | +0.3% | -1.5% to +1.6% |
| AES | 8.878× | 8.939× | 8.028× to 9.566× | -0.7% | -3.1% to +2.5% |
| Viterbi | 8.427× | 8.410× | 8.168× to 8.565× | +0.2% | -0.1% to +0.6% |
| FFT Transpose | 6.219× | 6.337× | 6.223× to 6.420× | -1.9% | -2.8% to +0.3% |
| BFS Queue | 2.701× | 2.711× | 2.588× to 2.861× | -0.3% | -6.0% to +4.9% |
| GEMM Blocked | 2.306× | 2.319× | 2.269× to 2.354× | -0.5% | -1.8% to +0.7% |
| BFS Bulk | 2.286× | 2.256× | 2.171× to 2.305× | +1.4% | -1.6% to +4.7% |
| KMP | 1.769× | 1.768× | 1.715× to 1.794× | 0.0% | -1.8% to +1.0% |
| GEMM Cubic | 0.266× | 0.267× ✓ | 0.265× to 0.269× | -0.4% | -1.2% to +1.5% |
