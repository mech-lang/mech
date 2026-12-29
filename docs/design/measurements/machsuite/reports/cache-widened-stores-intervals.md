# MachSuite matched confidence intervals

Previous compiler `c41c965ef0` and new compiler `757c4da361` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.280× → 1.269× | +0.9% | 0/10 | 1.421× → 1.421× | 0.0% | 0/10 |
| Stock | 1.091× → 1.096× | -0.4% | 4/10 | 1.130× → 1.130× | +0.1% | 4/10 |
| Large | 1.007× → 1.003× | +0.4% | 3/10 | 1.032× → 1.029× | +0.3% | 3/10 |
| Optimization | 1.121× → 1.117× | +0.3% | 7/30 | 1.183× → 1.182× | +0.1% | 7/30 |
| Holdout | 3.137× → 3.148× | -0.3% | 1/9 | 3.174× → 3.140× | +1.1% | 1/9 |
| All 39 | 1.421× → 1.419× | +0.1% | 8/39 | 1.486× → 1.481× | +0.3% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.896× | 2.060× | 1.733× to 2.470× | -7.9% | -25.8% to +15.9% |
| Stencil 2D, stock | 2.097× | 2.043× | 1.953× to 2.171× | +2.7% | -2.8% to +5.9% |
| SpMV ELLPACK, small | 1.677× | 1.662× | 1.529× to 1.736× | +0.9% | -6.9% to +8.5% |
| SpMV CRS, small | 1.667× | 1.515× | 1.424× to 1.593× | +10.0% | 0.0% to +17.7% |
| Radix Sort, small | 1.474× | 1.472× | 1.452× to 1.495× | +0.1% | -1.5% to +2.2% |
| SpMV CRS, stock | 1.618× | 1.464× | 1.242× to 1.593× | +10.6% | +2.7% to +30.7% |
| MD KNN, small | 1.451× | 1.437× | 1.387× to 1.500× | +1.0% | -4.1% to +4.9% |
| MD Grid, small | 1.458× | 1.433× | 1.376× to 1.536× | +1.7% | -5.8% to +14.7% |
| SpMV ELLPACK, large | 1.391× | 1.380× | 1.301× to 1.481× | +0.8% | -7.2% to +7.1% |
| Stencil 3D, large | 1.320× | 1.338× | 1.311× to 1.366× | -1.4% | -3.5% to +1.7% |
| Radix Sort, large | 1.319× | 1.316× | 1.298× to 1.332× | +0.3% | -2.0% to +1.7% |
| Stencil 2D, large | 1.308× | 1.306× | 1.278× to 1.357× | +0.1% | -3.3% to +2.6% |
| MD Grid, stock | 1.204× | 1.294× | 1.229× to 1.320× | -7.0% | -14.2% to +0.2% |
| Radix Sort, stock | 1.188× | 1.179× | 1.169× to 1.197× | +0.8% | -0.6% to +1.8% |
| Merge Sort, small | 1.146× | 1.152× | 1.131× to 1.180× | -0.5% | -2.8% to +1.8% |
| Needleman–Wunsch, small | 1.137× | 1.139× | 1.115× to 1.163× | -0.2% | -3.9% to +2.1% |
| MD Grid, large | 1.092× | 1.084× | 0.965× to 1.095× | +0.7% | -0.1% to +13.5% |
| Stencil 2D, small | 1.046× | 1.073× | 0.992× to 1.135× | -2.5% | -5.9% to +9.9% |
| Backprop, small | 1.028× | 1.017× | 1.015× to 1.024× | +1.1% | +0.2% to +2.0% |
| Backprop, large | 1.000× | 1.002× | 0.998× to 1.003× | -0.2% | -0.3% to +0.2% |
| Backprop, stock | 1.002× | 1.001× | 1.000× to 1.004× | +0.1% | -0.3% to +0.3% |
| Stencil 3D, small | 0.970× | 0.992× | 0.904× to 1.061× | -2.3% | -10.1% to +8.2% |
| SpMV CRS, large | 1.056× | 0.967× | 0.817× to 1.133× | +9.2% | -10.2% to +32.8% |
| MD KNN, large | 0.862× | 0.904× ✓ | 0.854× to 0.928× | -4.6% | -7.2% to +1.6% |
| Merge Sort, stock | 0.834× | 0.835× ✓ | 0.826× to 0.848× | -0.1% | -2.2% to +2.1% |
| MD KNN, stock | 0.781× | 0.788× ✓ | 0.762× to 0.811× | -0.9% | -3.5% to +3.7% |
| Merge Sort, large | 0.779× | 0.780× ✓ | 0.777× to 0.783× | -0.2% | -0.6% to +0.4% |
| Stencil 3D, stock | 0.742× | 0.746× ✓ | 0.738× to 0.767× | -0.6% | -3.6% to +1.7% |
| Needleman–Wunsch, stock | 0.537× | 0.540× ✓ | 0.531× to 0.549× | -0.6% | -2.6% to +1.8% |
| Needleman–Wunsch, large | 0.439× | 0.439× ✓ | 0.434× to 0.445× | 0.0% | -1.4% to +1.8% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.515× | 2.515× | 2.300× to 2.750× | 0.0% | -11.3% to +13.0% |
| Stencil 2D, stock | 2.387× | 2.387× | 2.302× to 2.468× | 0.0% | -3.9% to +3.8% |
| SpMV ELLPACK, stock | 1.913× | 1.914× | 1.759× to 2.127× | 0.0% | -10.2% to +10.0% |
| SpMV ELLPACK, small | 1.725× | 1.724× | 1.562× to 1.807× | 0.0% | -6.9% to +8.5% |
| SpMV CRS, stock | 1.719× | 1.670× | 1.588× to 1.763× | +2.9% | -3.3% to +10.3% |
| SpMV CRS, small | 1.546× | 1.528× | 1.390× to 1.674× | +1.2% | -8.9% to +7.3% |
| Stencil 2D, large | 1.524× | 1.518× | 1.505× to 1.569× | +0.4% | -2.1% to +2.5% |
| Radix Sort, small | 1.436× | 1.434× | 1.409× to 1.461× | +0.1% | -1.4% to +1.7% |
| SpMV ELLPACK, large | 1.464× | 1.415× | 1.329× to 1.487× | +3.4% | -2.6% to +8.6% |
| Stencil 3D, small | 1.394× | 1.368× | 1.308× to 1.447× | +1.9% | -5.5% to +6.0% |
| Needleman–Wunsch, small | 1.380× | 1.368× | 1.333× to 1.390× | +0.9% | -2.0% to +3.0% |
| MD Grid, small | 1.353× | 1.358× | 1.302× to 1.491× | -0.4% | -9.2% to +8.1% |
| Radix Sort, large | 1.325× | 1.327× | 1.313× to 1.339× | -0.2% | -1.3% to +1.2% |
| Stencil 3D, large | 1.318× | 1.318× | 1.288× to 1.354× | 0.0% | -2.8% to +1.3% |
| MD KNN, small | 1.212× | 1.265× | 1.206× to 1.303× | -4.2% | -10.1% to +1.2% |
| Radix Sort, stock | 1.204× | 1.200× | 1.194× to 1.216× | +0.4% | -0.9% to +1.3% |
| SpMV CRS, large | 1.160× | 1.187× | 1.078× to 1.322× | -2.3% | -10.9% to +14.4% |
| MD Grid, stock | 1.111× | 1.166× | 1.048× to 1.232× | -4.7% | -14.1% to +16.7% |
| MD Grid, large | 1.078× | 1.082× | 1.076× to 1.095× | -0.4% | -5.9% to +0.2% |
| Merge Sort, small | 1.083× | 1.077× | 1.059× to 1.101× | +0.6% | -2.4% to +3.8% |
| Backprop, small | 1.023× | 1.022× | 1.011× to 1.030× | +0.1% | -1.3% to +1.7% |
| Backprop, large | 0.999× | 1.000× | 0.998× to 1.002× | 0.0% | -0.3% to +0.2% |
| Backprop, stock | 1.000× | 0.998× | 0.995× to 1.000× | +0.2% | -0.1% to +0.5% |
| MD KNN, stock | 0.957× | 0.932× ✓ | 0.888× to 0.989× | +2.7% | -7.5% to +8.1% |
| Merge Sort, stock | 0.811× | 0.810× ✓ | 0.799× to 0.825× | +0.1% | -1.6% to +1.9% |
| MD KNN, large | 0.794× | 0.788× ✓ | 0.780× to 0.804× | +0.9% | -2.0% to +2.7% |
| Merge Sort, large | 0.773× | 0.773× ✓ | 0.770× to 0.777× | 0.0% | -0.7% to +0.6% |
| Stencil 3D, stock | 0.701× | 0.696× ✓ | 0.678× to 0.719× | +0.7% | -3.0% to +4.1% |
| Needleman–Wunsch, stock | 0.596× | 0.604× ✓ | 0.591× to 0.615× | -1.4% | -2.5% to +1.1% |
| Needleman–Wunsch, large | 0.457× | 0.454× ✓ | 0.448× to 0.460× | +0.8% | -0.6% to +1.9% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.314× | 9.213× | 9.023× to 9.405× | +1.1% | 0.0% to +2.4% |
| Viterbi | 8.536× | 8.584× | 8.508× to 8.699× | -0.6% | -1.1% to 0.0% |
| AES | 7.838× | 7.917× | 7.166× to 8.844× | -1.0% | -3.9% to +2.6% |
| FFT Transpose | 6.907× | 6.862× | 6.740× to 7.021× | +0.7% | -2.6% to +3.4% |
| BFS Queue | 2.788× | 2.820× | 2.679× to 2.894× | -1.2% | -5.0% to +8.0% |
| BFS Bulk | 2.350× | 2.381× | 2.290× to 2.455× | -1.3% | -4.3% to +2.5% |
| GEMM Blocked | 2.298× | 2.296× | 2.260× to 2.352× | +0.1% | -2.5% to +2.2% |
| KMP | 1.729× | 1.731× | 1.696× to 1.782× | -0.2% | -2.0% to +0.8% |
| GEMM Cubic | 0.263× | 0.265× ✓ | 0.259× to 0.269× | -0.6% | -2.4% to +2.4% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.684× | 9.576× | 8.667× to 10.378× | +1.1% | -2.6% to +4.6% |
| FFT | 9.045× | 9.023× | 8.889× to 9.181× | +0.2% | -1.6% to +1.8% |
| Viterbi | 8.414× | 8.479× | 8.414× to 8.580× | -0.8% | -1.8% to +0.5% |
| FFT Transpose | 6.842× | 6.701× | 6.565× to 6.868× | +2.1% | -1.4% to +4.3% |
| BFS Queue | 2.794× | 2.745× | 2.625× to 2.902× | +1.8% | -4.8% to +7.5% |
| BFS Bulk | 2.487× | 2.398× | 2.341× to 2.507× | +3.7% | -3.3% to +9.7% |
| GEMM Blocked | 2.173× | 2.146× | 2.109× to 2.182× | +1.3% | -0.4% to +3.6% |
| KMP | 1.688× | 1.688× | 1.220× to 1.766× | 0.0% | -1.4% to +2.6% |
| GEMM Cubic | 0.255× | 0.254× ✓ | 0.252× to 0.257× | +0.4% | -1.1% to +1.5% |
