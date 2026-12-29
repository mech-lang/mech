# MachSuite matched confidence intervals

Previous compiler `5123c09415` and new compiler `c41c965ef0` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.279× → 1.294× | -1.1% | 1/10 | 1.408× → 1.431× | -1.6% | 0/10 |
| Stock | 1.124× → 1.115× | +0.8% | 4/10 | 1.122× → 1.115× | +0.7% | 4/10 |
| Large | 1.003× → 1.025× | -2.2% | 3/10 | 1.020× → 1.003× | +1.6% | 4/10 |
| Optimization | 1.130× → 1.139× | -0.8% | 8/30 | 1.172× → 1.170× | +0.2% | 8/30 |
| Holdout | 3.192× → 3.187× | +0.1% | 1/9 | 3.173× → 3.155× | +0.6% | 1/9 |
| All 39 | 1.436× → 1.444× | -0.6% | 9/39 | 1.475× → 1.471× | +0.3% | 9/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.096× | 2.090× | 1.988× to 2.162× | +0.3% | -3.3% to +3.4% |
| SpMV ELLPACK, stock | 2.063× | 2.054× | 1.867× to 2.163× | +0.4% | -6.8% to +7.1% |
| SpMV CRS, small | 1.735× | 1.719× | 1.626× to 1.829× | +0.9% | -7.3% to +7.5% |
| SpMV CRS, stock | 1.680× | 1.697× | 1.582× to 1.941× | -1.0% | -12.8% to +5.1% |
| SpMV ELLPACK, small | 1.709× | 1.584× | 1.472× to 1.656× | +7.9% | +0.9% to +18.4% |
| SpMV ELLPACK, large | 1.362× | 1.519× | 1.441× to 1.678× | -10.3% | -18.7% to -3.7% |
| Radix Sort, small | 1.492× | 1.501× | 1.484× to 1.524× | -0.6% | -2.9% to +0.9% |
| MD Grid, small | 1.546× | 1.462× | 1.381× to 1.602× | +5.7% | -7.4% to +18.5% |
| MD KNN, small | 1.408× | 1.429× | 1.372× to 1.493× | -1.5% | -6.4% to +4.8% |
| Needleman–Wunsch, small | 1.125× | 1.388× | 1.347× to 1.415× | -18.9% | -21.6% to -15.1% |
| Stencil 3D, large | 1.302× | 1.328× | 1.310× to 1.349× | -1.9% | -3.5% to +0.5% |
| Radix Sort, large | 1.292× | 1.311× | 1.287× to 1.348× | -1.5% | -4.2% to +0.4% |
| Stencil 2D, large | 1.301× | 1.296× | 1.277× to 1.322× | +0.4% | -1.7% to +2.3% |
| SpMV CRS, large | 1.096× | 1.231× | 1.091× to 1.519× | -10.9% | -29.2% to +5.8% |
| MD Grid, stock | 1.208× | 1.219× | 1.077× to 1.249× | -0.9% | -10.3% to +11.7% |
| Merge Sort, small | 1.151× | 1.187× | 1.155× to 1.205× | -3.0% | -6.1% to -0.2% |
| Radix Sort, stock | 1.178× | 1.180× | 1.158× to 1.199× | -0.2% | -1.4% to +1.9% |
| MD Grid, large | 1.089× | 1.089× | 1.068× to 1.101× | 0.0% | -0.8% to +1.8% |
| Backprop, small | 1.043× | 1.018× | 1.012× to 1.034× | +2.5% | +0.9% to +3.8% |
| Backprop, stock | 1.019× | 1.002× | 0.997× to 1.005× | +1.7% | +1.3% to +2.2% |
| Backprop, large | 1.012× | 1.001× | 0.998× to 1.002× | +1.2% | +1.0% to +1.4% |
| Stencil 2D, small | 1.000× | 1.000× | 0.961× to 1.048× | 0.0% | -6.4% to +9.8% |
| Stencil 3D, small | 0.901× | 0.917× ✓ | 0.857× to 0.984× | -1.7% | -9.5% to +9.3% |
| Merge Sort, stock | 0.824× | 0.831× ✓ | 0.824× to 0.852× | -0.8% | -3.1% to +0.1% |
| MD KNN, stock | 0.898× | 0.826× ✓ | 0.807× to 0.855× | +8.8% | +5.4% to +12.2% |
| MD KNN, large | 0.822× | 0.805× ✓ | 0.796× to 0.822× | +2.1% | -0.4% to +4.0% |
| Merge Sort, large | 0.780× | 0.779× ✓ | 0.776× to 0.781× | +0.1% | -0.1% to +0.6% |
| Stencil 3D, stock | 0.748× | 0.751× ✓ | 0.739× to 0.776× | -0.4% | -3.4% to +3.8% |
| Needleman–Wunsch, stock | 0.551× | 0.549× ✓ | 0.535× to 0.562× | +0.5% | -2.0% to +3.5% |
| Needleman–Wunsch, large | 0.444× | 0.443× ✓ | 0.434× to 0.452× | +0.2% | -2.0% to +2.4% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.361× | 2.444× | 2.157× to 2.657× | -3.4% | -11.9% to +7.3% |
| Stencil 2D, stock | 2.378× | 2.394× | 2.318× to 2.508× | -0.7% | -5.2% to +2.8% |
| SpMV ELLPACK, stock | 1.827× | 1.923× | 1.821× to 2.088× | -5.0% | -11.0% to -0.5% |
| SpMV ELLPACK, small | 1.673× | 1.724× | 1.604× to 1.846× | -3.0% | -9.4% to +6.0% |
| SpMV CRS, stock | 1.577× | 1.673× | 1.615× to 1.755× | -5.7% | -11.5% to +1.2% |
| SpMV CRS, small | 1.629× | 1.593× | 1.500× to 1.704× | +2.3% | -4.6% to +8.3% |
| MD Grid, small | 1.254× | 1.583× | 1.428× to 1.679× | -20.8% | -26.3% to -11.2% |
| Stencil 2D, large | 1.544× | 1.518× | 1.493× to 1.538× | +1.7% | +0.6% to +3.9% |
| Radix Sort, small | 1.440× | 1.437× | 1.414× to 1.456× | +0.2% | -1.9% to +2.4% |
| Needleman–Wunsch, small | 1.618× | 1.352× | 1.314× to 1.387× | +19.7% | +16.4% to +24.3% |
| Stencil 3D, small | 1.213× | 1.333× | 1.263× to 1.413× | -9.0% | -16.7% to 0.0% |
| Radix Sort, large | 1.329× | 1.326× | 1.313× to 1.333× | +0.3% | -0.6% to +0.8% |
| Stencil 3D, large | 1.306× | 1.300× | 1.279× to 1.319× | +0.5% | -1.8% to +2.1% |
| Radix Sort, stock | 1.204× | 1.205× | 1.191× to 1.226× | -0.1% | -1.7% to +1.2% |
| MD KNN, small | 1.204× | 1.174× | 1.135× to 1.223× | +2.6% | -2.5% to +6.7% |
| SpMV ELLPACK, large | 1.113× | 1.137× | 1.069× to 1.236× | -2.1% | -10.6% to +4.4% |
| MD Grid, stock | 1.164× | 1.129× | 1.018× to 1.231× | +3.1% | -9.8% to +17.2% |
| SpMV CRS, large | 1.440× | 1.119× | 1.000× to 1.655× | +28.7% | -17.1% to +45.6% |
| Merge Sort, small | 1.075× | 1.093× | 1.063× to 1.129× | -1.7% | -5.3% to +1.1% |
| MD Grid, large | 1.096× | 1.091× | 1.050× to 1.097× | +0.5% | -0.5% to +4.3% |
| Backprop, small | 1.038× | 1.019× | 1.009× to 1.030× | +1.9% | +0.5% to +3.4% |
| Backprop, stock | 1.013× | 1.000× | 0.996× to 1.003× | +1.3% | +1.0% to +1.8% |
| Backprop, large | 1.013× | 0.998× ✓ | 0.995× to 1.000× | +1.5% | +1.1% to +1.8% |
| MD KNN, stock | 0.951× | 0.843× ✓ | 0.796× to 0.891× | +12.9% | +7.5% to +17.5% |
| Merge Sort, stock | 0.820× | 0.812× ✓ | 0.803× to 0.838× | +1.0% | -0.9% to +3.5% |
| MD KNN, large | 0.724× | 0.804× ✓ | 0.780× to 0.821× | -9.9% | -12.1% to -6.9% |
| Merge Sort, large | 0.773× | 0.775× ✓ | 0.773× to 0.777× | -0.2% | -0.6% to +0.1% |
| Stencil 3D, stock | 0.703× | 0.691× ✓ | 0.680× to 0.703× | +1.7% | -1.0% to +4.7% |
| Needleman–Wunsch, stock | 0.595× | 0.600× ✓ | 0.590× to 0.615× | -0.8% | -3.2% to +0.7% |
| Needleman–Wunsch, large | 0.454× | 0.459× ✓ | 0.449× to 0.466× | -0.9% | -2.5% to +0.6% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.280× | 9.273× | 9.122× to 9.448× | +0.1% | -1.2% to +1.2% |
| AES | 9.181× | 9.181× | 8.887× to 10.071× | 0.0% | -3.7% to +4.3% |
| Viterbi | 8.243× | 8.215× | 8.109× to 8.334× | +0.3% | -0.3% to +1.5% |
| FFT Transpose | 6.744× | 6.872× | 6.748× to 7.000× | -1.9% | -3.6% to -0.3% |
| BFS Queue | 2.654× | 2.702× | 2.611× to 2.808× | -1.8% | -5.8% to +1.1% |
| BFS Bulk | 2.356× | 2.360× | 2.273× to 2.437× | -0.2% | -3.0% to +5.1% |
| GEMM Blocked | 2.442× | 2.322× | 2.281× to 2.348× | +5.1% | +3.5% to +7.8% |
| KMP | 1.737× | 1.741× | 1.705× to 1.776× | -0.2% | -0.9% to +1.1% |
| GEMM Cubic | 0.274× | 0.274× ✓ | 0.269× to 0.276× | 0.0% | -1.4% to +1.3% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 10.239× | 10.239× | 9.009× to 10.594× | 0.0% | -3.8% to +2.9% |
| FFT | 9.295× | 9.295× | 9.070× to 9.456× | 0.0% | -0.9% to +1.4% |
| Viterbi | 8.279× | 8.256× | 8.148× to 8.359× | +0.3% | -0.6% to +1.6% |
| FFT Transpose | 6.665× | 6.720× | 6.550× to 6.851× | -0.8% | -3.2% to +0.9% |
| BFS Queue | 2.671× | 2.576× | 2.476× to 2.731× | +3.7% | -2.1% to +8.5% |
| GEMM Blocked | 2.302× | 2.208× | 2.166× to 2.240× | +4.3% | +2.8% to +5.3% |
| BFS Bulk | 2.160× | 2.183× | 2.140× to 2.261× | -1.0% | -4.4% to +1.4% |
| KMP | 1.741× | 1.750× | 1.689× to 1.794× | -0.6% | -2.7% to -0.1% |
| GEMM Cubic | 0.268× | 0.270× ✓ | 0.266× to 0.273× | -0.7% | -1.8% to +0.7% |
