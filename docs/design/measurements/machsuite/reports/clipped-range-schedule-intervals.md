# MachSuite matched confidence intervals

Previous compiler `d783ccff09` and new compiler `16702c159e` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.350× → 1.338× | +1.0% | 1/10 | 1.485× → 1.463× | +1.5% | 0/10 |
| Stock | 1.197× → 1.202× | -0.4% | 4/10 | 1.201× → 1.182× | +1.7% | 4/10 |
| Large | 1.088× → 1.091× | -0.3% | 3/10 | 1.139× → 1.140× | 0.0% | 3/10 |
| Optimization | 1.207× → 1.206× | +0.1% | 8/30 | 1.267× → 1.254× | +1.0% | 7/30 |
| Holdout | 3.197× → 3.188× | +0.3% | 1/9 | 3.147× → 3.165× | -0.6% | 1/9 |
| All 39 | 1.511× → 1.509× | +0.1% | 9/39 | 1.563× → 1.552× | +0.7% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 1.895× | 2.057× | 1.707× to 2.262× | -7.8% | -17.8% to +11.7% |
| SpMV ELLPACK, stock | 1.933× | 2.025× | 1.877× to 2.158× | -4.6% | -9.8% to +2.1% |
| Stencil 2D, stock | 1.994× | 1.976× | 1.928× to 2.074× | +0.9% | -2.9% to +4.1% |
| MD Grid, small | 1.955× | 1.850× | 1.702× to 2.081× | +5.7% | -7.7% to +19.1% |
| Needleman–Wunsch, small | 1.627× | 1.637× | 1.530× to 1.691× | -0.6% | -6.5% to +10.3% |
| SpMV CRS, small | 1.580× | 1.594× | 1.486× to 1.738× | -0.9% | -10.0% to +7.7% |
| SpMV ELLPACK, small | 1.553× | 1.527× | 1.402× to 1.671× | +1.7% | -3.5% to +8.8% |
| MD KNN, small | 1.528× | 1.507× | 1.455× to 1.558× | +1.4% | -4.6% to +5.8% |
| Radix Sort, small | 1.496× | 1.499× | 1.473× to 1.534× | -0.2% | -2.6% to +2.4% |
| SpMV CRS, large | 1.196× | 1.435× | 1.140× to 1.533× | -16.6% | -24.1% to +15.3% |
| Stencil 2D, large | 1.338× | 1.325× | 1.292× to 1.379× | +1.0% | -3.2% to +3.4% |
| MD Grid, stock | 1.479× | 1.317× | 1.251× to 1.408× | +12.3% | -3.0% to +20.7% |
| Stencil 3D, large | 1.294× | 1.310× | 1.284× to 1.337× | -1.3% | -3.2% to +1.1% |
| Radix Sort, large | 1.292× | 1.295× | 1.285× to 1.319× | -0.3% | -1.9% to +0.8% |
| SpMV ELLPACK, large | 1.300× | 1.274× | 1.214× to 1.358× | +2.1% | -4.4% to +10.2% |
| MD Grid, large | 1.408× | 1.228× | 1.181× to 1.280× | +14.6% | +8.0% to +18.3% |
| Radix Sort, stock | 1.180× | 1.180× | 1.160× to 1.206× | +0.1% | -1.7% to +2.1% |
| Merge Sort, small | 1.164× | 1.173× | 1.144× to 1.196× | -0.8% | -4.8% to +3.6% |
| Backprop, small | 1.087× | 1.080× | 1.076× to 1.098× | +0.6% | -1.7% to +1.7% |
| Backprop, stock | 1.051× | 1.051× | 1.045× to 1.059× | 0.0% | -0.7% to +0.6% |
| Backprop, large | 1.042× | 1.042× | 1.040× to 1.043× | 0.0% | -0.2% to +0.3% |
| Stencil 2D, small | 1.055× | 1.027× | 0.981× to 1.090× | +2.7% | -4.3% to +9.1% |
| MD KNN, stock | 0.932× | 0.940× ✓ | 0.903× to 0.973× | -0.8% | -4.7% to +2.9% |
| Merge Sort, stock | 0.836× | 0.847× ✓ | 0.828× to 0.864× | -1.3% | -2.4% to +0.4% |
| Stencil 3D, small | 0.847× | 0.846× ✓ | 0.787× to 0.868× | 0.0% | -3.4% to +8.5% |
| MD KNN, large | 0.837× | 0.842× ✓ | 0.825× to 0.858× | -0.6% | -4.2% to +3.2% |
| Needleman–Wunsch, stock | 0.786× | 0.783× ✓ | 0.772× to 0.799× | +0.4% | -1.3% to +2.2% |
| Merge Sort, large | 0.776× | 0.780× ✓ | 0.777× to 0.784× | -0.5% | -1.3% to +0.3% |
| Stencil 3D, stock | 0.738× | 0.752× ✓ | 0.730× to 0.774× | -1.9% | -5.0% to +1.1% |
| Needleman–Wunsch, large | 0.699× | 0.689× ✓ | 0.678× to 0.704× | +1.4% | -1.4% to +2.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.333× | 2.500× | 2.190× to 2.725× | -6.7% | -11.8% to +6.2% |
| Stencil 2D, stock | 2.483× | 2.475× | 2.378× to 2.538× | +0.3% | -4.3% to +4.3% |
| SpMV ELLPACK, stock | 2.189× | 2.199× | 1.892× to 2.673× | -0.4% | -19.2% to +35.5% |
| Needleman–Wunsch, small | 1.775× | 1.794× | 1.742× to 1.859× | -1.1% | -4.2% to +2.9% |
| SpMV ELLPACK, small | 1.610× | 1.643× | 1.466× to 1.714× | -2.1% | -8.0% to +8.9% |
| SpMV CRS, large | 1.410× | 1.625× | 1.389× to 1.902× | -13.3% | -26.7% to +8.0% |
| MD Grid, small | 2.109× | 1.591× | 1.544× to 1.799× | +32.6% | +10.8% to +37.2% |
| Stencil 2D, large | 1.538× | 1.551× | 1.517× to 1.577× | -0.8% | -2.3% to +1.7% |
| SpMV ELLPACK, large | 1.497× | 1.509× | 1.431× to 1.583× | -0.8% | -5.4% to +6.6% |
| SpMV CRS, small | 1.483× | 1.500× | 1.434× to 1.656× | -1.2% | -10.3% to +9.2% |
| Radix Sort, small | 1.464× | 1.459× | 1.427× to 1.491× | +0.4% | -2.3% to +3.2% |
| MD Grid, stock | 1.455× | 1.331× | 1.184× to 1.385× | +9.3% | -8.0% to +26.0% |
| Radix Sort, large | 1.330× | 1.325× | 1.318× to 1.334× | +0.4% | -0.7% to +0.9% |
| Stencil 3D, large | 1.293× | 1.300× | 1.275× to 1.332× | -0.6% | -2.7% to +0.9% |
| MD KNN, small | 1.242× | 1.242× | 1.195× to 1.316× | 0.0% | -5.4% to +11.0% |
| Radix Sort, stock | 1.211× | 1.213× | 1.195× to 1.238× | -0.1% | -1.9% to +1.4% |
| SpMV CRS, stock | 1.302× | 1.208× | 1.170× to 1.386× | +7.8% | -8.7% to +16.8% |
| Stencil 3D, small | 1.132× | 1.198× | 1.077× to 1.297× | -5.5% | -10.6% to +6.0% |
| MD Grid, large | 1.390× | 1.192× | 1.142× to 1.265× | +16.6% | +7.1% to +22.1% |
| Merge Sort, small | 1.123× | 1.090× | 1.074× to 1.117× | +3.0% | -1.4% to +6.1% |
| Backprop, small | 1.085× | 1.080× | 1.068× to 1.087× | +0.4% | -0.9% to +1.9% |
| Backprop, stock | 1.048× | 1.048× | 1.044× to 1.053× | 0.0% | -0.5% to +0.4% |
| Backprop, large | 1.043× | 1.041× | 1.039× to 1.043× | +0.2% | -0.2% to +0.4% |
| MD KNN, stock | 0.974× | 0.966× ✓ | 0.940× to 1.000× | +0.9% | -1.8% to +4.5% |
| Needleman–Wunsch, stock | 0.863× | 0.858× ✓ | 0.845× to 0.880× | +0.6% | -1.3% to +2.3% |
| Merge Sort, stock | 0.818× | 0.824× ✓ | 0.804× to 0.840× | -0.7% | -2.4% to +1.2% |
| Needleman–Wunsch, large | 0.814× | 0.807× ✓ | 0.787× to 0.820× | +0.9% | -1.1% to +2.6% |
| Merge Sort, large | 0.773× | 0.772× ✓ | 0.770× to 0.775× | 0.0% | -0.3% to +0.8% |
| MD KNN, large | 0.724× | 0.730× ✓ | 0.713× to 0.744× | -0.8% | -3.0% to +1.5% |
| Stencil 3D, stock | 0.695× | 0.699× ✓ | 0.681× to 0.712× | -0.5% | -2.8% to +1.4% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.204× | 9.135× | 8.969× to 9.345× | +0.8% | -1.3% to +2.0% |
| Viterbi | 8.401× | 8.415× | 8.333× to 8.580× | -0.2% | -1.4% to +0.6% |
| AES | 7.971× | 7.924× | 4.166× to 10.106× | +0.6% | -19.0% to +21.1% |
| FFT Transpose | 6.446× | 6.323× | 6.083× to 6.646× | +2.0% | -1.8% to +4.0% |
| BFS Queue | 3.154× | 3.123× | 2.845× to 3.367× | +1.0% | -7.1% to +11.5% |
| BFS Bulk | 2.470× | 2.513× | 2.362× to 2.724× | -1.7% | -9.7% to +7.2% |
| GEMM Blocked | 2.378× | 2.369× | 2.344× to 2.410× | +0.4% | -0.9% to +2.2% |
| KMP | 1.735× | 1.714× | 1.620× to 1.761× | +1.2% | -0.9% to +2.8% |
| GEMM Cubic | 0.273× | 0.277× ✓ | 0.268× to 0.285× | -1.4% | -4.1% to +0.8% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 10.167× | 10.339× | 8.745× to 11.957× | -1.7% | -11.5% to +20.8% |
| FFT | 8.980× | 9.048× | 8.769× to 9.410× | -0.8% | -3.5% to +1.4% |
| Viterbi | 8.471× | 8.431× | 8.352× to 8.556× | +0.5% | -0.3% to +1.3% |
| FFT Transpose | 6.269× | 6.164× | 5.756× to 6.446× | +1.7% | -0.2% to +4.3% |
| BFS Queue | 2.646× | 2.750× | 2.655× to 2.964× | -3.8% | -10.9% to +2.5% |
| GEMM Blocked | 2.259× | 2.274× | 2.205× to 2.311× | -0.7% | -2.4% to +1.4% |
| BFS Bulk | 2.215× | 2.219× | 2.112× to 2.351× | -0.2% | -4.5% to +5.6% |
| KMP | 1.728× | 1.729× | 1.670× to 1.788× | 0.0% | -2.3% to +3.8% |
| GEMM Cubic | 0.273× | 0.273× ✓ | 0.263× to 0.275× | -0.1% | -0.9% to +1.8% |
