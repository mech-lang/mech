# MachSuite matched confidence intervals

Previous compiler `9e412bf69c` and new compiler `5463751d11` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.344× → 1.347× | -0.2% | 1/10 | 1.522× → 1.501× | +1.4% | 0/10 |
| Stock | 1.166× → 1.176× | -0.8% | 3/10 | 1.163× → 1.164× | -0.1% | 3/10 |
| Large | 1.146× → 1.152× | -0.4% | 3/10 | 1.143× → 1.172× | -2.5% | 3/10 |
| Optimization | 1.216× → 1.222× | -0.5% | 7/30 | 1.265× → 1.270× | -0.4% | 6/30 |
| Holdout | 3.311× → 3.290× | +0.6% | 1/9 | 3.308× → 3.321× | -0.4% | 1/9 |
| All 39 | 1.532× → 1.535× | -0.2% | 8/39 | 1.579× → 1.585× | -0.4% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, large | 1.839× | 2.106× | 1.945× to 2.259× | -12.7% | -23.6% to -1.4% |
| Stencil 2D, stock | 1.937× | 1.943× | 1.878× to 2.040× | -0.3% | -3.2% to +3.3% |
| SpMV ELLPACK, stock | 1.641× | 1.863× | 1.763× to 1.958× | -11.9% | -18.2% to -5.1% |
| SpMV CRS, small | 1.645× | 1.725× | 1.563× to 1.800× | -4.7% | -10.1% to +10.8% |
| MD Grid, small | 1.677× | 1.705× | 1.586× to 1.944× | -1.7% | -12.9% to +10.4% |
| SpMV CRS, stock | 1.728× | 1.696× | 1.559× to 1.886× | +1.9% | -8.7% to +24.5% |
| SpMV ELLPACK, small | 1.672× | 1.657× | 1.543× to 1.772× | +0.9% | -5.8% to +9.5% |
| MD KNN, small | 1.579× | 1.579× | 1.521× to 1.637× | 0.0% | -3.7% to +4.5% |
| Needleman–Wunsch, small | 1.546× | 1.551× | 1.430× to 1.596× | -0.3% | -6.7% to +9.6% |
| Radix Sort, small | 1.474× | 1.484× | 1.457× to 1.514× | -0.7% | -3.4% to +2.1% |
| MD Grid, large | 1.308× | 1.347× | 1.252× to 1.387× | -2.9% | -9.0% to +6.5% |
| Stencil 3D, large | 1.310× | 1.313× | 1.283× to 1.354× | -0.2% | -3.5% to +2.0% |
| Stencil 2D, large | 1.311× | 1.304× | 1.281× to 1.337× | +0.5% | -2.1% to +2.4% |
| Radix Sort, large | 1.305× | 1.290× | 1.277× to 1.318× | +1.2% | -1.0% to +2.2% |
| MD Grid, stock | 1.316× | 1.276× | 1.246× to 1.325× | +3.1% | -0.6% to +15.2% |
| Radix Sort, stock | 1.193× | 1.189× | 1.172× to 1.208× | +0.3% | -1.8% to +2.1% |
| Backprop, large | 1.328× | 1.189× | 1.050× to 1.348× | +11.7% | -21.0% to +28.2% |
| Merge Sort, small | 1.171× | 1.156× | 1.132× to 1.190× | +1.3% | -2.5% to +5.5% |
| SpMV CRS, large | 1.132× | 1.127× | 1.047× to 1.411× | +0.4% | -20.5% to +21.3% |
| Backprop, small | 1.094× | 1.090× | 1.072× to 1.105× | +0.4% | -2.2% to +6.4% |
| MD KNN, stock | 1.051× | 1.066× | 1.024× to 1.142× | -1.4% | -8.4% to +3.3% |
| Backprop, stock | 1.047× | 1.046× | 1.043× to 1.050× | +0.1% | -0.2% to +0.5% |
| Stencil 2D, small | 1.019× | 1.019× | 0.965× to 1.085× | 0.0% | -5.3% to +5.5% |
| MD KNN, large | 0.910× | 0.925× ✓ | 0.903× to 0.946× | -1.6% | -3.9% to +0.8% |
| Stencil 3D, small | 0.885× | 0.862× ✓ | 0.800× to 0.909× | +2.7% | -5.1% to +12.5% |
| Merge Sort, stock | 0.843× | 0.844× ✓ | 0.829× to 0.855× | -0.1% | -2.1% to +1.4% |
| Needleman–Wunsch, stock | 0.792× | 0.800× ✓ | 0.784× to 0.813× | -0.9% | -2.7% to +1.0% |
| Merge Sort, large | 0.776× | 0.775× ✓ | 0.770× to 0.779× | +0.1% | -0.5% to +0.8% |
| Stencil 3D, stock | 0.732× | 0.720× ✓ | 0.704× to 0.741× | +1.8% | -1.7% to +8.9% |
| Needleman–Wunsch, large | 0.684× | 0.681× ✓ | 0.673× to 0.704× | +0.5% | -1.6% to +1.5% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.406× | 2.398× | 2.319× to 2.458× | +0.4% | -3.5% to +4.7% |
| Stencil 2D, small | 2.212× | 2.107× | 2.052× to 2.333× | +5.0% | -2.3% to +10.7% |
| MD Grid, small | 2.045× | 1.887× | 1.653× to 2.051× | +8.4% | -7.1% to +25.3% |
| Needleman–Wunsch, small | 1.774× | 1.761× | 1.717× to 1.809× | +0.7% | -1.8% to +3.8% |
| SpMV ELLPACK, stock | 1.814× | 1.706× | 1.588× to 1.891× | +6.3% | +0.5% to +13.8% |
| SpMV ELLPACK, small | 1.552× | 1.689× | 1.541× to 1.804× | -8.2% | -11.8% to +1.1% |
| SpMV CRS, large | 1.451× | 1.597× | 1.361× to 1.817× | -9.1% | -20.0% to +8.2% |
| Stencil 2D, large | 1.536× | 1.558× | 1.521× to 1.602× | -1.4% | -3.0% to +0.3% |
| SpMV CRS, small | 1.592× | 1.537× | 1.392× to 1.840× | +3.6% | -13.7% to +15.0% |
| Radix Sort, small | 1.472× | 1.454× | 1.435× to 1.491× | +1.3% | -1.6% to +3.1% |
| SpMV ELLPACK, large | 1.262× | 1.427× | 1.363× to 1.599× | -11.5% | -21.8% to -5.2% |
| MD Grid, large | 1.354× | 1.386× | 1.325× to 1.412× | -2.3% | -11.8% to +2.5% |
| MD Grid, stock | 1.273× | 1.358× | 1.233× to 1.464× | -6.2% | -13.9% to +12.0% |
| Radix Sort, large | 1.323× | 1.333× | 1.322× to 1.347× | -0.8% | -1.9% to 0.0% |
| MD KNN, small | 1.360× | 1.328× | 1.271× to 1.381× | +2.4% | -1.8% to +8.4% |
| Backprop, small | 1.318× | 1.311× | 1.088× to 1.371× | +0.5% | -15.3% to +22.1% |
| Stencil 3D, large | 1.301× | 1.301× | 1.282× to 1.319× | 0.0% | -1.9% to +1.6% |
| SpMV CRS, stock | 1.260× | 1.241× | 1.216× to 1.333× | +1.6% | -5.9% to +7.2% |
| Radix Sort, stock | 1.207× | 1.214× | 1.198× to 1.249× | -0.6% | -2.0% to +1.2% |
| Stencil 3D, small | 1.190× | 1.189× | 1.132× to 1.278× | 0.0% | -6.5% to +9.4% |
| Merge Sort, small | 1.075× | 1.060× | 1.027× to 1.096× | +1.4% | -2.2% to +4.6% |
| MD KNN, stock | 1.049× | 1.058× | 1.037× to 1.090× | -0.8% | -2.9% to +1.6% |
| Backprop, stock | 1.052× | 1.049× | 1.044× to 1.055× | +0.3% | -0.4% to +1.1% |
| Backprop, large | 1.043× | 1.045× | 1.043× to 1.047× | -0.1% | -0.5% to +0.1% |
| MD KNN, large | 0.889× | 0.893× ✓ | 0.878× to 0.909× | -0.4% | -2.3% to +1.7% |
| Needleman–Wunsch, stock | 0.877× | 0.886× ✓ | 0.869× to 0.902× | -1.0% | -2.7% to +1.0% |
| Merge Sort, stock | 0.813× | 0.808× ✓ | 0.797× to 0.827× | +0.7% | -2.2% to +1.5% |
| Needleman–Wunsch, large | 0.811× | 0.800× ✓ | 0.776× to 0.816× | +1.4% | -1.0% to +3.7% |
| Merge Sort, large | 0.772× | 0.768× ✓ | 0.765× to 0.770× | +0.5% | +0.2% to +1.0% |
| Stencil 3D, stock | 0.681× | 0.689× ✓ | 0.675× to 0.703× | -1.2% | -4.1% to +1.4% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 12.944× | 12.364× | 11.246× to 12.833× | +4.7% | -0.6% to +7.6% |
| FFT | 9.270× | 9.221× | 9.115× to 9.373× | +0.5% | -1.2% to +2.2% |
| Viterbi | 8.301× | 8.296× | 8.221× to 8.371× | +0.1% | -0.8% to +0.7% |
| FFT Transpose | 6.431× | 6.395× | 6.240× to 6.610× | +0.6% | -2.5% to +2.9% |
| BFS Queue | 2.828× | 2.884× | 2.719× to 3.065× | -1.9% | -9.7% to +11.0% |
| GEMM Blocked | 2.443× | 2.445× | 2.407× to 2.488× | -0.1% | -2.3% to +1.5% |
| BFS Bulk | 2.371× | 2.366× | 2.278× to 2.493× | +0.2% | -4.6% to +3.6% |
| KMP | 1.679× | 1.661× | 1.199× to 1.775× | +1.1% | -1.0% to +2.2% |
| GEMM Cubic | 0.271× | 0.270× ✓ | 0.263× to 0.276× | +0.7% | -0.9% to +2.2% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.500× | 15.555× | 13.971× to 16.337× | -0.4% | -3.2% to +2.5% |
| FFT | 9.174× | 9.277× | 9.135× to 9.427× | -1.1% | -2.0% to +1.2% |
| Viterbi | 8.403× | 8.328× | 8.262× to 8.404× | +0.9% | +0.4% to +1.5% |
| FFT Transpose | 6.342× | 6.368× | 6.156× to 6.597× | -0.4% | -2.9% to +3.1% |
| BFS Queue | 2.704× | 2.689× | 2.568× to 2.952× | +0.5% | -9.0% to +6.0% |
| GEMM Blocked | 2.290× | 2.290× | 2.260× to 2.313× | 0.0% | -0.6% to +2.2% |
| BFS Bulk | 2.175× | 2.227× | 2.175× to 2.384× | -2.4% | -7.5% to +0.8% |
| KMP | 1.727× | 1.726× | 1.654× to 1.768× | 0.0% | -0.4% to +0.8% |
| GEMM Cubic | 0.269× | 0.271× ✓ | 0.270× to 0.274× | -0.9% | -1.6% to +1.7% |
