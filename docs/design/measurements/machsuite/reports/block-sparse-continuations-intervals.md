# MachSuite matched confidence intervals

Previous compiler `c74edc3245` and new compiler `e1a42d5ca8` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.270× → 1.281× | -0.9% | 2/10 | 1.391× → 1.367× | +1.7% | 1/10 |
| Stock | 1.076× → 1.073× | +0.3% | 5/10 | 1.061× → 1.088× | -2.5% | 5/10 |
| Large | 0.992× → 0.973× | +1.9% | 4/10 | 1.046× → 1.049× | -0.3% | 4/10 |
| Optimization | 1.107× → 1.102× | +0.4% | 11/30 | 1.155× → 1.160× | -0.4% | 10/30 |
| Holdout | 3.109× → 3.115× | -0.2% | 1/9 | 3.071× → 3.095× | -0.8% | 1/9 |
| All 39 | 1.404× → 1.401× | +0.3% | 12/39 | 1.448× → 1.455× | -0.5% | 11/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.091× | 2.071× | 1.905× to 2.175× | +0.9% | -5.3% to +6.0% |
| SpMV ELLPACK, stock | 1.802× | 1.874× | 1.710× to 2.000× | -3.8% | -9.5% to +5.5% |
| SpMV CRS, stock | 1.642× | 1.716× | 1.557× to 1.896× | -4.3% | -12.7% to +1.9% |
| SpMV CRS, small | 1.645× | 1.710× | 1.532× to 1.832× | -3.8% | -13.1% to +6.8% |
| MD Grid, small | 1.571× | 1.661× | 1.589× to 1.819× | -5.4% | -13.8% to +2.0% |
| SpMV ELLPACK, small | 1.764× | 1.556× | 1.433× to 1.662× | +13.4% | +6.9% to +21.9% |
| Radix Sort, small | 1.526× | 1.493× | 1.477× to 1.540× | +2.2% | -1.5% to +4.2% |
| MD KNN, small | 1.486× | 1.486× | 1.438× to 1.580× | 0.0% | -5.7% to +4.9% |
| Radix Sort, large | 1.326× | 1.350× | 1.318× to 1.366× | -1.8% | -3.8% to +0.6% |
| Needleman–Wunsch, small | 1.180× | 1.339× | 1.197× to 1.433× | -11.9% | -19.9% to +6.1% |
| Stencil 2D, large | 1.324× | 1.299× | 1.269× to 1.349× | +1.9% | -0.1% to +3.6% |
| SpMV ELLPACK, large | 1.225× | 1.219× | 1.159× to 1.318× | +0.5% | -7.3% to +8.8% |
| SpMV CRS, large | 1.384× | 1.192× | 1.132× to 1.524× | +16.1% | -20.3% to +34.2% |
| Radix Sort, stock | 1.189× | 1.172× | 1.161× to 1.188× | +1.5% | -0.4% to +2.6% |
| MD Grid, stock | 1.276× | 1.153× | 1.114× to 1.295× | +10.7% | -4.7% to +15.3% |
| Stencil 3D, large | 1.148× | 1.141× | 1.095× to 1.164× | +0.6% | -1.8% to +2.9% |
| Merge Sort, small | 1.087× | 1.090× | 1.049× to 1.130× | -0.3% | -4.7% to +3.5% |
| MD Grid, large | 1.045× | 1.056× | 1.027× to 1.092× | -1.0% | -5.4% to +0.5% |
| Stencil 2D, small | 1.049× | 1.020× | 0.960× to 1.123× | +2.9% | -6.4% to +11.8% |
| Backprop, small | 0.945× | 0.950× ✓ | 0.930× to 0.991× | -0.6% | -2.5% to +1.3% |
| Backprop, stock | 0.946× | 0.950× ✓ | 0.930× to 0.958× | -0.4% | -1.5% to +1.6% |
| Backprop, large | 0.939× | 0.938× ✓ | 0.934× to 0.947× | +0.1% | -0.5% to +0.6% |
| Stencil 3D, small | 0.831× | 0.862× ✓ | 0.819× to 0.919× | -3.6% | -11.1% to +5.6% |
| MD KNN, large | 0.870× | 0.849× ✓ | 0.840× to 0.880× | +2.4% | -1.9% to +4.1% |
| MD KNN, stock | 0.815× | 0.808× ✓ | 0.774× to 0.835× | +0.9% | -2.7% to +5.8% |
| Merge Sort, stock | 0.764× | 0.766× ✓ | 0.754× to 0.773× | -0.2% | -1.3% to +1.0% |
| Merge Sort, large | 0.712× | 0.710× ✓ | 0.692× to 0.730× | +0.2% | -2.8% to +3.8% |
| Stencil 3D, stock | 0.684× | 0.697× ✓ | 0.676× to 0.712× | -1.9% | -4.5% to +1.2% |
| Needleman–Wunsch, stock | 0.549× | 0.546× ✓ | 0.535× to 0.553× | +0.5% | -1.4% to +2.6% |
| Needleman–Wunsch, large | 0.443× | 0.440× ✓ | 0.437× to 0.447× | +0.7% | -0.8% to +2.6% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.475× | 2.390× | 2.325× to 2.517× | +3.5% | -2.8% to +7.2% |
| Stencil 2D, small | 2.106× | 2.132× | 2.000× to 2.411× | -1.2% | -9.3% to +5.0% |
| SpMV ELLPACK, large | 2.031× | 1.915× | 1.600× to 2.038× | +6.0% | -3.1% to +26.3% |
| SpMV ELLPACK, stock | 1.465× | 1.782× | 1.612× to 1.922× | -17.8% | -24.7% to -8.1% |
| SpMV CRS, small | 1.500× | 1.630× | 1.501× to 1.778× | -8.0% | -14.9% to +1.2% |
| SpMV CRS, stock | 1.586× | 1.576× | 1.426× to 1.745× | +0.6% | -18.5% to +13.9% |
| SpMV ELLPACK, small | 1.697× | 1.571× | 1.441× to 1.709× | +8.0% | -1.0% to +17.9% |
| Stencil 2D, large | 1.556× | 1.569× | 1.517× to 1.597× | -0.8% | -2.0% to +0.8% |
| Radix Sort, small | 1.452× | 1.472× | 1.449× to 1.500× | -1.3% | -3.2% to +1.3% |
| Needleman–Wunsch, small | 1.483× | 1.432× | 1.392× to 1.513× | +3.5% | -4.6% to +10.1% |
| MD Grid, small | 1.650× | 1.422× | 1.379× to 1.458× | +16.1% | +3.5% to +21.7% |
| SpMV CRS, large | 1.268× | 1.394× | 1.248× to 1.534× | -9.1% | -20.5% to +2.4% |
| Radix Sort, large | 1.342× | 1.327× | 1.301× to 1.387× | +1.2% | -3.2% to +3.4% |
| MD KNN, small | 1.234× | 1.226× | 1.161× to 1.289× | +0.6% | -4.8% to +7.9% |
| Radix Sort, stock | 1.214× | 1.219× | 1.207× to 1.238× | -0.4% | -1.6% to +1.0% |
| MD Grid, stock | 1.218× | 1.209× | 1.151× to 1.229× | +0.8% | -11.4% to +5.0% |
| Stencil 3D, small | 1.203× | 1.176× | 1.136× to 1.302× | +2.3% | -7.7% to +8.4% |
| Stencil 3D, large | 1.131× | 1.142× | 1.118× to 1.170× | -0.9% | -3.6% to +0.9% |
| MD Grid, large | 1.057× | 1.061× | 1.048× to 1.078× | -0.3% | -1.4% to +0.3% |
| Merge Sort, small | 0.997× | 1.000× | 0.988× to 1.031× | -0.3% | -3.7% to +2.2% |
| Backprop, small | 0.959× | 0.968× ✓ | 0.924× to 0.988× | -1.0% | -2.2% to +0.2% |
| Backprop, large | 0.948× | 0.942× ✓ | 0.934× to 0.950× | +0.5% | -0.4% to +1.0% |
| Backprop, stock | 0.938× | 0.939× ✓ | 0.922× to 0.951× | -0.1% | -1.2% to +1.6% |
| MD KNN, stock | 0.843× | 0.916× ✓ | 0.862× to 0.956× | -7.9% | -14.4% to +2.0% |
| MD KNN, large | 0.800× | 0.801× ✓ | 0.791× to 0.817× | -0.1% | -2.3% to +1.4% |
| Merge Sort, stock | 0.738× | 0.740× ✓ | 0.730× to 0.750× | -0.2% | -1.6% to +1.7% |
| Merge Sort, large | 0.701× | 0.691× ✓ | 0.682× to 0.704× | +1.5% | 0.0% to +5.6% |
| Stencil 3D, stock | 0.616× | 0.621× ✓ | 0.606× to 0.638× | -0.8% | -3.8% to +3.1% |
| Needleman–Wunsch, stock | 0.590× | 0.594× ✓ | 0.583× to 0.610× | -0.7% | -3.5% to +2.7% |
| Needleman–Wunsch, large | 0.458× | 0.459× ✓ | 0.452× to 0.464× | -0.1% | -1.4% to +1.7% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.223× | 9.276× | 9.086× to 9.499× | -0.6% | -2.3% to +0.7% |
| AES | 8.222× | 8.333× | 7.817× to 8.739× | -1.3% | -6.5% to +0.7% |
| Viterbi | 8.056× | 7.992× | 7.942× to 8.062× | +0.8% | -0.1% to +1.4% |
| FFT Transpose | 6.441× | 6.490× | 6.415× to 6.660× | -0.8% | -2.4% to +0.6% |
| BFS Queue | 2.674× | 2.670× | 2.615× to 2.781× | +0.2% | -3.1% to +2.5% |
| BFS Bulk | 2.450× | 2.405× | 2.324× to 2.477× | +1.9% | -1.8% to +5.2% |
| GEMM Blocked | 2.244× | 2.256× | 2.227× to 2.287× | -0.5% | -1.7% to +0.7% |
| KMP | 1.731× | 1.733× | 1.649× to 1.785× | -0.1% | -0.9% to +0.6% |
| GEMM Cubic | 0.271× | 0.274× ✓ | 0.268× to 0.277× | -1.3% | -2.2% to +0.6% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 8.734× | 9.166× | 8.867× to 9.933× | -4.7% | -6.5% to -0.4% |
| FFT | 8.979× | 9.039× | 8.889× to 9.316× | -0.7% | -1.7% to +0.2% |
| Viterbi | 8.022× | 8.058× | 8.005× to 8.154× | -0.4% | -1.4% to +0.3% |
| FFT Transpose | 6.352× | 6.385× | 6.278× to 6.577× | -0.5% | -3.2% to +1.6% |
| BFS Queue | 2.813× | 2.822× | 2.689× to 3.019× | -0.3% | -8.2% to +6.6% |
| BFS Bulk | 2.190× | 2.186× | 2.109× to 2.349× | +0.2% | -5.4% to +8.7% |
| GEMM Blocked | 2.144× | 2.136× | 2.101× to 2.158× | +0.4% | -0.7% to +1.2% |
| KMP | 1.739× | 1.742× | 1.697× to 1.777× | -0.2% | -1.8% to +0.5% |
| GEMM Cubic | 0.265× | 0.266× ✓ | 0.264× to 0.272× | -0.6% | -1.6% to +0.6% |
