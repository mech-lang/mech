# MachSuite matched confidence intervals

Previous compiler `62d189e6a5` and new compiler `2ea9ea2783` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.323× → 1.310× | +1.0% | 1/10 | 1.417× → 1.421× | -0.3% | 0/10 |
| Stock | 1.168× → 1.155× | +1.1% | 4/10 | 1.210× → 1.168× | +3.6% | 4/10 |
| Large | 1.070× → 1.062× | +0.7% | 3/10 | 1.103× → 1.116× | -1.2% | 3/10 |
| Optimization | 1.182× → 1.171× | +0.9% | 8/30 | 1.236× → 1.228× | +0.7% | 7/30 |
| Holdout | 3.311× → 3.315× | -0.1% | 1/9 | 3.314× → 3.315× | 0.0% | 1/9 |
| All 39 | 1.499× → 1.489× | +0.7% | 9/39 | 1.552× → 1.544× | +0.5% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 1.975× | 1.988× | 1.914× to 2.096× | -0.6% | -5.4% to +2.8% |
| SpMV ELLPACK, stock | 1.863× | 1.923× | 1.802× to 2.018× | -3.1% | -5.2% to +1.8% |
| SpMV CRS, stock | 2.033× | 1.785× | 1.650× to 2.073× | +13.9% | 0.0% to +26.4% |
| MD Grid, small | 1.850× | 1.677× | 1.644× to 1.872× | +10.3% | -5.5% to +17.3% |
| SpMV ELLPACK, small | 1.480× | 1.535× | 1.459× to 1.675× | -3.6% | -9.6% to +2.7% |
| Needleman–Wunsch, small | 1.580× | 1.512× | 1.429× to 1.581× | +4.5% | -2.1% to +11.6% |
| MD KNN, small | 1.485× | 1.478× | 1.372× to 1.569× | +0.5% | -5.6% to +8.8% |
| SpMV CRS, small | 1.544× | 1.457× | 1.360× to 1.577× | +5.9% | +0.9% to +12.3% |
| Radix Sort, small | 1.458× | 1.453× | 1.434× to 1.477× | +0.3% | -1.8% to +2.1% |
| Stencil 2D, large | 1.296× | 1.320× | 1.286× to 1.368× | -1.8% | -4.8% to +0.7% |
| SpMV ELLPACK, large | 1.326× | 1.294× | 1.212× to 1.346× | +2.5% | -2.4% to +8.9% |
| Stencil 3D, large | 1.294× | 1.293× | 1.258× to 1.324× | 0.0% | -1.9% to +2.7% |
| Radix Sort, large | 1.287× | 1.280× | 1.268× to 1.306× | +0.6% | -1.3% to +2.1% |
| MD Grid, stock | 1.207× | 1.248× | 1.159× to 1.396× | -3.3% | -14.7% to +18.2% |
| MD Grid, large | 1.231× | 1.227× | 1.165× to 1.244× | +0.3% | -5.9% to +5.8% |
| Radix Sort, stock | 1.170× | 1.168× | 1.153× to 1.184× | +0.1% | -1.1% to +1.4% |
| Merge Sort, small | 1.146× | 1.164× | 1.125× to 1.184× | -1.5% | -4.3% to +2.6% |
| SpMV CRS, large | 1.198× | 1.129× | 1.077× to 1.185× | +6.1% | -0.8% to +35.4% |
| Stencil 2D, small | 1.101× | 1.101× | 1.009× to 1.170× | 0.0% | -9.9% to +8.0% |
| Backprop, small | 1.067× | 1.065× | 1.060× to 1.076× | +0.2% | -0.8% to +0.9% |
| Backprop, large | 1.036× | 1.031× | 1.030× to 1.034× | +0.5% | +0.1% to +0.7% |
| Backprop, stock | 1.038× | 1.029× | 1.027× to 1.033× | +0.9% | +0.5% to +1.2% |
| Stencil 3D, small | 0.844× | 0.896× ✓ | 0.821× to 0.945× | -5.8% | -12.3% to +4.5% |
| MD KNN, stock | 0.925× | 0.881× ✓ | 0.864× to 0.909× | +5.0% | -0.3% to +7.9% |
| MD KNN, large | 0.832× | 0.840× ✓ | 0.821× to 0.863× | -1.0% | -4.1% to +2.1% |
| Merge Sort, stock | 0.818× | 0.812× ✓ | 0.804× to 0.832× | +0.8% | -0.8% to +2.6% |
| Needleman–Wunsch, stock | 0.784× | 0.784× ✓ | 0.774× to 0.798× | 0.0% | -1.3% to +2.0% |
| Merge Sort, large | 0.776× | 0.776× ✓ | 0.773× to 0.780× | 0.0% | -0.7% to +0.6% |
| Stencil 3D, stock | 0.726× | 0.739× ✓ | 0.723× to 0.754× | -1.7% | -4.3% to +0.4% |
| Needleman–Wunsch, large | 0.694× | 0.691× ✓ | 0.667× to 0.698× | +0.4% | -0.3% to +4.0% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.427× | 2.435× | 2.388× to 2.551× | -0.3% | -4.6% to +3.4% |
| Stencil 2D, small | 2.158× | 2.367× | 2.157× to 2.667× | -8.9% | -14.3% to +2.5% |
| SpMV ELLPACK, stock | 2.711× | 2.160× | 1.914× to 2.816× | +25.5% | -14.0% to +46.0% |
| Needleman–Wunsch, small | 1.738× | 1.708× | 1.655× to 1.745× | +1.8% | -0.4% to +4.3% |
| SpMV CRS, small | 1.593× | 1.556× | 1.448× to 1.711× | +2.4% | -7.0% to +9.5% |
| SpMV CRS, large | 1.406× | 1.553× | 1.347× to 1.794× | -9.5% | -21.5% to +4.1% |
| MD Grid, small | 1.522× | 1.545× | 1.503× to 1.828× | -1.4% | -16.6% to +3.9% |
| Stencil 2D, large | 1.530× | 1.532× | 1.513× to 1.576× | -0.1% | -2.7% to +1.1% |
| SpMV ELLPACK, small | 1.491× | 1.526× | 1.434× to 1.678× | -2.2% | -8.7% to +7.8% |
| Radix Sort, small | 1.434× | 1.434× | 1.414× to 1.464× | 0.0% | -2.1% to +2.8% |
| SpMV ELLPACK, large | 1.402× | 1.402× | 1.334× to 1.530× | 0.0% | -7.9% to +7.2% |
| Radix Sort, large | 1.323× | 1.322× | 1.315× to 1.330× | +0.1% | -0.6% to +0.4% |
| Stencil 3D, large | 1.304× | 1.309× | 1.275× to 1.337× | -0.4% | -2.5% to +1.8% |
| SpMV CRS, stock | 1.288× | 1.231× | 1.145× to 1.301× | +4.7% | -3.1% to +17.6% |
| MD Grid, stock | 1.329× | 1.227× | 1.121× to 1.346× | +8.3% | -12.2% to +20.7% |
| MD KNN, small | 1.250× | 1.220× | 1.164× to 1.288× | +2.5% | -2.4% to +9.0% |
| Radix Sort, stock | 1.214× | 1.210× | 1.188× to 1.236× | +0.3% | -2.2% to +2.1% |
| Stencil 3D, small | 1.158× | 1.158× | 1.077× to 1.206× | 0.0% | -4.6% to +4.7% |
| MD Grid, large | 1.104× | 1.121× | 1.072× to 1.234× | -1.5% | -11.8% to +13.6% |
| Backprop, small | 1.068× | 1.060× | 1.056× to 1.070× | +0.8% | -0.2% to +1.3% |
| Merge Sort, small | 1.083× | 1.056× | 1.038× to 1.089× | +2.5% | -1.9% to +5.1% |
| Backprop, stock | 1.046× | 1.038× | 1.035× to 1.042× | +0.8% | +0.3% to +1.2% |
| Backprop, large | 1.035× | 1.029× | 1.027× to 1.030× | +0.6% | +0.4% to +0.9% |
| MD KNN, stock | 0.938× | 0.946× ✓ | 0.922× to 0.977× | -0.9% | -3.8% to +3.0% |
| Needleman–Wunsch, stock | 0.899× | 0.897× ✓ | 0.879× to 0.908× | +0.2% | -1.0% to +1.9% |
| Merge Sort, stock | 0.805× | 0.812× ✓ | 0.796× to 0.823× | -0.8% | -2.4% to +0.9% |
| Needleman–Wunsch, large | 0.798× | 0.793× ✓ | 0.772× to 0.804× | +0.6% | -0.2% to +3.3% |
| Merge Sort, large | 0.772× | 0.771× ✓ | 0.768× to 0.774× | +0.1% | -0.4% to +0.7% |
| MD KNN, large | 0.726× | 0.733× ✓ | 0.715× to 0.747× | -0.9% | -3.2% to +2.4% |
| Stencil 3D, stock | 0.693× | 0.689× ✓ | 0.679× to 0.701× | +0.5% | -1.2% to +3.6% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 12.107× | 11.954× | 10.997× to 13.209× | +1.3% | -3.2% to +4.2% |
| FFT | 9.460× | 9.360× | 9.082× to 9.567× | +1.1% | -1.2% to +3.5% |
| Viterbi | 8.474× | 8.479× | 8.387× to 8.600× | -0.1% | -0.8% to +0.3% |
| FFT Transpose | 6.482× | 6.505× | 6.299× to 6.630× | -0.3% | -2.1% to +1.7% |
| BFS Queue | 2.846× | 2.949× | 2.718× to 3.174× | -3.5% | -11.8% to +6.0% |
| BFS Bulk | 2.367× | 2.438× | 2.319× to 2.536× | -2.9% | -7.3% to +1.3% |
| GEMM Blocked | 2.430× | 2.406× | 2.362× to 2.433× | +1.0% | -0.8% to +1.6% |
| KMP | 1.729× | 1.692× | 1.630× to 1.756× | +2.2% | -1.7% to +3.5% |
| GEMM Cubic | 0.269× | 0.268× ✓ | 0.263× to 0.272× | +0.3% | -1.2% to +2.3% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.723× | 15.444× | 13.740× to 15.944× | +1.8% | -2.5% to +4.4% |
| FFT | 9.253× | 9.212× | 9.041× to 9.457× | +0.5% | -1.9% to +1.8% |
| Viterbi | 8.409× | 8.406× | 8.198× to 8.589× | 0.0% | -0.7% to +0.5% |
| FFT Transpose | 6.385× | 6.308× | 6.171× to 6.396× | +1.2% | 0.0% to +3.8% |
| BFS Queue | 2.639× | 2.676× | 2.560× to 2.796× | -1.4% | -6.2% to +3.3% |
| GEMM Blocked | 2.307× | 2.306× | 2.282× to 2.326× | 0.0% | -1.0% to +0.8% |
| BFS Bulk | 2.227× | 2.249× | 2.157× to 2.351× | -1.0% | -4.9% to +3.7% |
| KMP | 1.709× | 1.744× | 1.573× to 1.810× | -2.0% | -4.0% to +0.2% |
| GEMM Cubic | 0.266× | 0.265× ✓ | 0.262× to 0.267× | +0.5% | -0.8% to +1.7% |
