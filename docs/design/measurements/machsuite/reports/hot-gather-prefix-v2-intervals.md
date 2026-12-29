# MachSuite matched confidence intervals

Previous compiler `5463751d11` and new compiler `e6c5107c5c` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.342× → 1.331× | +0.9% | 1/10 | 1.477× → 1.469× | +0.6% | 0/10 |
| Stock | 1.183× → 1.170× | +1.1% | 3/10 | 1.151× → 1.162× | -1.0% | 3/10 |
| Large | 1.162× → 1.119× | +3.9% | 3/10 | 1.151× → 1.147× | +0.3% | 3/10 |
| Optimization | 1.227× → 1.203× | +2.0% | 7/30 | 1.251× → 1.251× | 0.0% | 6/30 |
| Holdout | 3.297× → 3.269× | +0.8% | 1/9 | 3.281× → 3.282× | 0.0% | 1/9 |
| All 39 | 1.541× → 1.515× | +1.7% | 8/39 | 1.562× → 1.563× | 0.0% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 1.963× | 1.975× | 1.913× to 2.076× | -0.6% | -2.5% to +1.3% |
| SpMV CRS, stock | 1.837× | 1.871× | 1.755× to 2.000× | -1.8% | -8.0% to +17.1% |
| SpMV CRS, small | 1.643× | 1.677× | 1.531× to 1.774× | -2.0% | -10.4% to +4.0% |
| MD Grid, small | 1.580× | 1.644× | 1.586× to 1.755× | -3.9% | -9.9% to +3.6% |
| SpMV ELLPACK, stock | 1.869× | 1.631× | 1.491× to 1.770× | +14.6% | +5.6% to +23.7% |
| SpMV ELLPACK, small | 1.647× | 1.617× | 1.474× to 1.701× | +1.9% | -4.5% to +9.1% |
| MD KNN, small | 1.612× | 1.583× | 1.528× to 1.657× | +1.8% | -4.4% to +6.5% |
| Needleman–Wunsch, small | 1.530× | 1.534× | 1.431× to 1.608× | -0.3% | -6.3% to +8.4% |
| Radix Sort, small | 1.460× | 1.482× | 1.447× to 1.492× | -1.5% | -3.1% to +0.7% |
| MD Grid, large | 1.387× | 1.413× | 1.311× to 1.440× | -1.8% | -12.7% to +5.3% |
| Backprop, large | 1.349× | 1.351× | 1.055× to 1.356× | -0.2% | -21.9% to +27.9% |
| Stencil 2D, large | 1.326× | 1.337× | 1.296× to 1.357× | -0.8% | -2.1% to +1.9% |
| MD Grid, stock | 1.333× | 1.335× | 1.295× to 1.475× | -0.2% | -10.9% to +7.3% |
| SpMV ELLPACK, large | 1.910× | 1.325× | 1.245× to 1.418× | +44.2% | +36.0% to +54.8% |
| Stencil 3D, large | 1.317× | 1.300× | 1.262× to 1.318× | +1.3% | -1.2% to +3.9% |
| Radix Sort, large | 1.299× | 1.293× | 1.279× to 1.313× | +0.5% | -1.3% to +3.2% |
| Radix Sort, stock | 1.165× | 1.167× | 1.153× to 1.180× | -0.1% | -1.1% to +1.4% |
| Merge Sort, small | 1.149× | 1.152× | 1.119× to 1.171× | -0.3% | -2.6% to +2.7% |
| Backprop, small | 1.143× | 1.103× | 1.086× to 1.124× | +3.6% | +0.4% to +23.0% |
| SpMV CRS, large | 1.127× | 1.102× | 1.052× to 1.150× | +2.2% | -3.5% to +11.6% |
| Backprop, stock | 1.049× | 1.049× | 1.047× to 1.052× | 0.0% | -0.2% to +0.3% |
| MD KNN, stock | 1.043× | 1.031× | 1.000× to 1.056× | +1.2% | -2.8% to +6.3% |
| Stencil 2D, small | 1.045× | 1.018× | 0.982× to 1.096× | +2.7% | -1.8% to +7.2% |
| MD KNN, large | 0.927× | 0.919× ✓ | 0.901× to 0.940× | +0.8% | -2.2% to +2.8% |
| Stencil 3D, small | 0.897× | 0.838× ✓ | 0.761× to 0.940× | +7.0% | -3.5% to +17.1% |
| Merge Sort, stock | 0.822× | 0.820× ✓ | 0.811× to 0.839× | +0.3% | -1.6% to +1.7% |
| Needleman–Wunsch, stock | 0.787× | 0.783× ✓ | 0.772× to 0.793× | +0.5% | -0.4% to +1.9% |
| Merge Sort, large | 0.775× | 0.776× ✓ | 0.773× to 0.780× | -0.1% | -0.7% to +0.7% |
| Stencil 3D, stock | 0.727× | 0.739× ✓ | 0.727× to 0.764× | -1.5% | -4.7% to +0.9% |
| Needleman–Wunsch, large | 0.685× | 0.686× ✓ | 0.673× to 0.693× | -0.1% | -1.9% to +1.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.369× | 2.393× | 2.312× to 2.517× | -1.0% | -5.6% to +3.2% |
| Stencil 2D, small | 2.264× | 2.369× | 2.200× to 2.598× | -4.4% | -10.9% to +2.4% |
| SpMV ELLPACK, stock | 1.737× | 1.879× | 1.755× to 1.979× | -7.5% | -14.0% to -3.2% |
| MD Grid, small | 1.726× | 1.724× | 1.631× to 1.939× | +0.2% | -10.6% to +14.6% |
| Needleman–Wunsch, small | 1.731× | 1.709× | 1.687× to 1.733× | +1.3% | -1.1% to +2.5% |
| SpMV ELLPACK, large | 1.458× | 1.667× | 1.425× to 1.988× | -12.5% | -26.7% to +0.8% |
| Stencil 2D, large | 1.532× | 1.517× | 1.481× to 1.547× | +1.0% | -1.8% to +2.6% |
| SpMV CRS, small | 1.463× | 1.481× | 1.357× to 1.592× | -1.2% | -8.0% to +9.1% |
| Radix Sort, small | 1.434× | 1.440× | 1.424× to 1.457× | -0.5% | -1.7% to +0.7% |
| SpMV ELLPACK, small | 1.616× | 1.433× | 1.354× to 1.525× | +12.8% | +4.4% to +20.0% |
| Backprop, small | 1.376× | 1.358× | 1.121× to 1.374× | +1.3% | -11.3% to +22.2% |
| MD KNN, small | 1.313× | 1.336× | 1.282× to 1.391× | -1.7% | -4.9% to +3.5% |
| Radix Sort, large | 1.324× | 1.324× | 1.309× to 1.329× | 0.0% | -0.9% to +1.0% |
| Stencil 3D, large | 1.324× | 1.311× | 1.286× to 1.338× | +1.0% | -1.3% to +2.5% |
| SpMV CRS, large | 1.315× | 1.308× | 1.226× to 1.419× | +0.5% | -6.4% to +14.9% |
| MD Grid, stock | 1.283× | 1.272× | 1.235× to 1.411× | +0.8% | -8.4% to +13.5% |
| SpMV CRS, stock | 1.231× | 1.231× | 1.173× to 1.353× | 0.0% | -8.7% to +8.1% |
| MD Grid, large | 1.370× | 1.211× | 1.196× to 1.368× | +13.1% | -4.4% to +16.7% |
| Radix Sort, stock | 1.206× | 1.202× | 1.193× to 1.210× | +0.3% | -0.7% to +1.8% |
| Stencil 3D, small | 1.128× | 1.128× | 1.077× to 1.221× | 0.0% | -6.5% to +5.8% |
| Merge Sort, small | 1.060× | 1.069× | 1.048× to 1.089× | -0.8% | -3.5% to +1.4% |
| MD KNN, stock | 1.042× | 1.056× | 1.039× to 1.085× | -1.3% | -3.7% to +1.6% |
| Backprop, stock | 1.055× | 1.055× | 1.052× to 1.062× | 0.0% | -0.7% to +1.2% |
| Backprop, large | 1.045× | 1.044× | 1.043× to 1.046× | +0.1% | -0.1% to +0.2% |
| MD KNN, large | 0.895× | 0.888× ✓ | 0.881× to 0.905× | +0.8% | -1.8% to +2.3% |
| Needleman–Wunsch, stock | 0.882× | 0.881× ✓ | 0.873× to 0.893× | +0.1% | -1.0% to +1.4% |
| Merge Sort, stock | 0.808× | 0.800× ✓ | 0.794× to 0.817× | +1.1% | -1.1% to +1.9% |
| Needleman–Wunsch, large | 0.797× | 0.796× ✓ | 0.791× to 0.806× | +0.1% | -0.3% to +0.5% |
| Merge Sort, large | 0.773× | 0.770× ✓ | 0.768× to 0.773× | +0.4% | -0.2% to +0.8% |
| Stencil 3D, stock | 0.663× | 0.677× ✓ | 0.655× to 0.695× | -1.9% | -5.0% to +3.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.519× | 11.260× | 10.612× to 12.570× | +2.3% | -1.3% to +5.8% |
| FFT | 9.467× | 9.261× | 9.086× to 9.479× | +2.2% | 0.0% to +3.6% |
| Viterbi | 8.459× | 8.376× | 8.280× to 8.494× | +1.0% | -0.2% to +1.8% |
| FFT Transpose | 6.474× | 6.461× | 6.338× to 6.567× | +0.2% | -2.0% to +1.8% |
| BFS Queue | 2.809× | 2.809× | 2.689× to 3.005× | 0.0% | -7.5% to +6.5% |
| GEMM Blocked | 2.404× | 2.443× | 2.407× to 2.473× | -1.6% | -3.4% to -0.1% |
| BFS Bulk | 2.348× | 2.321× | 2.224× to 2.385× | +1.1% | -2.0% to +3.9% |
| KMP | 1.758× | 1.741× | 1.713× to 1.807× | +1.0% | -2.4% to +3.1% |
| GEMM Cubic | 0.277× | 0.273× ✓ | 0.266× to 0.277× | +1.4% | +0.1% to +2.4% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.000× | 15.389× | 13.806× to 17.341× | -2.5% | -5.4% to +0.7% |
| FFT | 9.253× | 9.228× | 9.102× to 9.452× | +0.3% | -1.7% to +1.4% |
| Viterbi | 8.383× | 8.401× | 8.316× to 8.489× | -0.2% | -0.8% to +0.5% |
| FFT Transpose | 6.438× | 6.317× | 6.235× to 6.447× | +1.9% | -0.6% to +3.5% |
| BFS Queue | 2.650× | 2.612× | 2.524× to 2.704× | +1.5% | -3.4% to +5.7% |
| BFS Bulk | 2.239× | 2.266× | 2.209× to 2.312× | -1.2% | -3.3% to +2.9% |
| GEMM Blocked | 2.234× | 2.228× | 2.202× to 2.282× | +0.3% | -1.7% to +2.0% |
| KMP | 1.676× | 1.711× | 1.252× to 1.760× | -2.1% | -3.8% to +1.3% |
| GEMM Cubic | 0.265× | 0.260× ✓ | 0.257× to 0.269× | +1.8% | +0.4% to +2.8% |
