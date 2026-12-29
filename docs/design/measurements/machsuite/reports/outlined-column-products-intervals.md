# MachSuite matched confidence intervals

Previous compiler `fcaf78cded` and new compiler `a1917dacaa` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.301× → 1.294× | +0.6% | 1/10 | 1.390× → 1.400× | -0.7% | 0/10 |
| Stock | 1.172× → 1.146× | +2.2% | 4/10 | 1.081× → 1.084× | -0.3% | 4/10 |
| Large | 0.995× → 0.998× | -0.3% | 3/10 | 1.044× → 1.042× | +0.2% | 3/10 |
| Optimization | 1.149× → 1.140× | +0.8% | 8/30 | 1.162× → 1.165× | -0.3% | 7/30 |
| Holdout | 3.191× → 3.174× | +0.5% | 1/9 | 3.099× → 3.108× | -0.3% | 1/9 |
| All 39 | 1.454× → 1.443× | +0.8% | 9/39 | 1.457× → 1.461× | -0.3% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.759× | 2.725× | 2.107× to 2.928× | +1.2% | -19.8% to +32.9% |
| Stencil 2D, stock | 1.951× | 1.963× | 1.857× to 2.093× | -0.6% | -4.0% to +3.2% |
| SpMV CRS, small | 1.546× | 1.713× | 1.588× to 1.888× | -9.7% | -17.2% to -0.9% |
| SpMV ELLPACK, small | 1.729× | 1.700× | 1.611× to 1.824× | +1.7% | -5.6% to +9.4% |
| SpMV CRS, stock | 1.951× | 1.685× | 1.554× to 1.951× | +15.8% | -2.7% to +25.8% |
| MD Grid, small | 1.564× | 1.542× | 1.500× to 1.695× | +1.4% | -7.9% to +14.1% |
| MD KNN, small | 1.472× | 1.479× | 1.426× to 1.551× | -0.5% | -4.8% to +5.9% |
| Radix Sort, small | 1.483× | 1.455× | 1.432× to 1.481× | +2.0% | -1.0% to +4.4% |
| Stencil 3D, large | 1.350× | 1.343× | 1.333× to 1.404× | +0.5% | -4.0% to +3.2% |
| Stencil 2D, large | 1.315× | 1.305× | 1.276× to 1.342× | +0.8% | -2.3% to +3.6% |
| SpMV ELLPACK, large | 1.271× | 1.298× | 1.195× to 1.375× | -2.1% | -7.3% to +8.7% |
| Needleman–Wunsch, small | 1.340× | 1.290× | 1.222× to 1.348× | +3.8% | -2.2% to +12.1% |
| Radix Sort, large | 1.274× | 1.288× | 1.279× to 1.321× | -1.1% | -3.4% to 0.0% |
| MD Grid, stock | 1.263× | 1.235× | 1.110× to 1.282× | +2.3% | -10.4% to +14.3% |
| Radix Sort, stock | 1.179× | 1.176× | 1.159× to 1.203× | +0.3% | -1.5% to +1.9% |
| Merge Sort, small | 1.179× | 1.161× | 1.135× to 1.220× | +1.5% | -3.7% to +3.9% |
| MD Grid, large | 1.092× | 1.099× | 1.087× to 1.115× | -0.6% | -4.5% to +0.5% |
| SpMV CRS, large | 1.042× | 1.046× | 1.004× to 1.125× | -0.4% | -7.8% to +12.1% |
| Backprop, small | 1.057× | 1.041× | 1.033× to 1.053× | +1.5% | +0.1% to +3.3% |
| Stencil 2D, small | 1.046× | 1.019× | 0.946× to 1.107× | +2.7% | -4.2% to +9.4% |
| Backprop, stock | 1.025× | 1.016× | 1.013× to 1.020× | +0.9% | +0.4% to +1.2% |
| Backprop, large | 1.022× | 1.013× | 1.010× to 1.015× | +0.9% | +0.6% to +1.2% |
| MD KNN, stock | 0.920× | 0.899× ✓ | 0.875× to 0.922× | +2.4% | -0.8% to +6.1% |
| Stencil 3D, small | 0.874× | 0.859× ✓ | 0.801× to 0.886× | +1.7% | -2.5% to +13.7% |
| MD KNN, large | 0.822× | 0.833× ✓ | 0.818× to 0.853× | -1.3% | -4.4% to +0.8% |
| Merge Sort, stock | 0.830× | 0.830× ✓ | 0.820× to 0.847× | 0.0% | -1.6% to +1.9% |
| Merge Sort, large | 0.783× | 0.780× ✓ | 0.777× to 0.783× | +0.4% | -0.4% to +0.8% |
| Stencil 3D, stock | 0.738× | 0.732× ✓ | 0.719× to 0.757× | +0.9% | -3.2% to +2.8% |
| Needleman–Wunsch, stock | 0.540× | 0.539× ✓ | 0.529× to 0.550× | +0.1% | -1.8% to +2.3% |
| Needleman–Wunsch, large | 0.442× | 0.441× ✓ | 0.427× to 0.447× | +0.3% | -1.2% to +2.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.328× | 2.393× | 2.295× to 2.467× | -2.7% | -5.7% to +1.8% |
| Stencil 2D, small | 2.223× | 2.306× | 2.164× to 2.514× | -3.6% | -10.2% to +10.0% |
| SpMV ELLPACK, small | 1.655× | 1.810× | 1.634× to 1.930× | -8.6% | -14.6% to +1.0% |
| SpMV CRS, small | 1.593× | 1.629× | 1.452× to 1.749× | -2.2% | -8.7% to +11.6% |
| SpMV ELLPACK, stock | 1.656× | 1.562× | 1.479× to 1.785× | +6.0% | -8.3% to +12.5% |
| Stencil 2D, large | 1.527× | 1.512× | 1.488× to 1.551× | +1.0% | -1.9% to +3.1% |
| SpMV CRS, large | 1.399× | 1.454× | 1.315× to 1.578× | -3.8% | -13.3% to +5.3% |
| Radix Sort, small | 1.440× | 1.438× | 1.400× to 1.471× | +0.1% | -1.6% to +2.8% |
| SpMV ELLPACK, large | 1.476× | 1.411× | 1.361× to 1.538× | +4.6% | -4.6% to +12.0% |
| MD Grid, small | 1.440× | 1.409× | 1.358× to 1.503× | +2.2% | -5.2% to +10.0% |
| Needleman–Wunsch, small | 1.358× | 1.370× | 1.318× to 1.422× | -0.9% | -4.8% to +3.2% |
| Radix Sort, large | 1.325× | 1.323× | 1.306× to 1.337× | +0.2% | -1.3% to +1.2% |
| Stencil 3D, large | 1.314× | 1.309× | 1.296× to 1.325× | +0.3% | -1.8% to +1.6% |
| SpMV CRS, stock | 1.240× | 1.250× | 1.192× to 1.365× | -0.8% | -8.6% to +4.9% |
| Radix Sort, stock | 1.227× | 1.232× | 1.201× to 1.258× | -0.4% | -1.2% to +2.8% |
| MD KNN, small | 1.256× | 1.225× | 1.164× to 1.308× | +2.5% | -3.7% to +9.2% |
| MD Grid, stock | 1.135× | 1.223× | 1.100× to 1.258× | -7.2% | -13.4% to +10.5% |
| Stencil 3D, small | 1.158× | 1.132× | 1.091× to 1.162× | +2.3% | -2.3% to +6.9% |
| MD Grid, large | 1.086× | 1.087× | 0.958× to 1.099× | -0.1% | -3.6% to +13.4% |
| Merge Sort, small | 1.072× | 1.066× | 1.050× to 1.096× | +0.6% | -2.2% to +2.5% |
| Backprop, small | 1.049× | 1.038× | 1.030× to 1.048× | +1.0% | -0.2% to +2.6% |
| Backprop, stock | 1.022× | 1.015× | 1.011× to 1.018× | +0.7% | +0.4% to +1.1% |
| Backprop, large | 1.017× | 1.012× | 1.009× to 1.013× | +0.5% | +0.2% to +0.9% |
| MD KNN, stock | 0.940× | 0.932× ✓ | 0.901× to 0.949× | +0.9% | -2.1% to +3.7% |
| Merge Sort, stock | 0.831× | 0.825× ✓ | 0.806× to 0.834× | +0.7% | -1.0% to +2.0% |
| Merge Sort, large | 0.772× | 0.774× ✓ | 0.772× to 0.776× | -0.2% | -0.7% to +0.4% |
| MD KNN, large | 0.722× | 0.718× ✓ | 0.706× to 0.741× | +0.6% | -2.7% to +2.2% |
| Stencil 3D, stock | 0.680× | 0.677× ✓ | 0.663× to 0.686× | +0.5% | -1.0% to +3.0% |
| Needleman–Wunsch, stock | 0.600× | 0.601× ✓ | 0.591× to 0.608× | -0.1% | -1.2% to +2.2% |
| Needleman–Wunsch, large | 0.454× | 0.457× ✓ | 0.446× to 0.472× | -0.8% | -2.6% to +1.8% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.314× | 9.318× | 9.200× to 9.600× | 0.0% | -1.8% to +1.1% |
| Viterbi | 8.612× | 8.609× | 8.435× to 8.731× | 0.0% | -1.5% to +1.0% |
| AES | 7.901× | 7.954× | 7.598× to 8.511× | -0.7% | -2.6% to +2.0% |
| FFT Transpose | 6.762× | 6.707× | 6.541× to 6.889× | +0.8% | -2.3% to +3.6% |
| BFS Queue | 2.958× | 2.788× | 2.644× to 2.910× | +6.1% | -0.3% to +13.2% |
| BFS Bulk | 2.422× | 2.500× | 2.409× to 2.599× | -3.1% | -6.5% to +0.6% |
| GEMM Blocked | 2.391× | 2.380× | 2.345× to 2.418× | +0.5% | -1.1% to +1.4% |
| KMP | 1.722× | 1.716× | 1.592× to 1.749× | +0.3% | -1.0% to +3.1% |
| GEMM Cubic | 0.271× | 0.269× ✓ | 0.262× to 0.277× | +1.0% | -1.5% to +2.6% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.188× | 9.191× | 9.049× to 9.524× | 0.0% | -1.4% to +2.4% |
| AES | 8.664× | 8.664× | 8.062× to 9.366× | 0.0% | -2.5% to +3.3% |
| Viterbi | 8.464× | 8.432× | 8.367× to 8.533× | +0.4% | -0.7% to +1.2% |
| FFT Transpose | 6.675× | 6.610× | 6.476× to 6.750× | +1.0% | -0.9% to +3.1% |
| BFS Queue | 2.630× | 2.687× | 2.538× to 2.871× | -2.1% | -7.6% to +4.3% |
| GEMM Blocked | 2.238× | 2.257× | 2.212× to 2.302× | -0.8% | -2.7% to +0.6% |
| BFS Bulk | 2.197× | 2.215× | 2.149× to 2.283× | -0.8% | -3.6% to +2.0% |
| KMP | 1.727× | 1.730× | 1.643× to 1.773× | -0.2% | -1.4% to +1.6% |
| GEMM Cubic | 0.263× | 0.262× ✓ | 0.255× to 0.270× | +0.1% | -1.2% to +2.3% |
