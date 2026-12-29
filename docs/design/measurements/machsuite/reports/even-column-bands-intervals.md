# MachSuite matched confidence intervals

Previous compiler `a1917dacaa` and new compiler `0612dbb189` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.293× → 1.288× | +0.4% | 1/10 | 1.389× → 1.398× | -0.6% | 0/10 |
| Stock | 1.167× → 1.162× | +0.4% | 4/10 | 1.070× → 1.089× | -1.7% | 4/10 |
| Large | 1.014× → 1.011× | +0.3% | 3/10 | 1.031× → 1.039× | -0.8% | 3/10 |
| Optimization | 1.152× → 1.148× | +0.4% | 8/30 | 1.153× → 1.165× | -1.1% | 7/30 |
| Holdout | 3.186× → 3.172× | +0.5% | 1/9 | 3.132× → 3.102× | +1.0% | 1/9 |
| All 39 | 1.457× → 1.452× | +0.4% | 9/39 | 1.452× → 1.461× | -0.6% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.377× | 2.476× | 2.085× to 2.746× | -4.0% | -21.0% to +17.1% |
| Stencil 2D, stock | 2.006× | 2.063× | 1.964× to 2.098× | -2.8% | -5.6% to +1.2% |
| SpMV CRS, stock | 2.151× | 1.841× | 1.736× to 1.983× | +16.9% | +4.0% to +33.6% |
| SpMV ELLPACK, small | 1.629× | 1.671× | 1.558× to 1.795× | -2.5% | -8.2% to +0.8% |
| MD Grid, small | 1.665× | 1.616× | 1.548× to 1.869× | +3.0% | -12.7% to +15.6% |
| SpMV CRS, small | 1.688× | 1.610× | 1.500× to 1.734× | +4.8% | -5.3% to +15.3% |
| MD KNN, small | 1.499× | 1.522× | 1.439× to 1.567× | -1.5% | -6.6% to +3.5% |
| Radix Sort, small | 1.480× | 1.459× | 1.441× to 1.482× | +1.4% | -0.1% to +3.0% |
| SpMV ELLPACK, large | 1.359× | 1.375× | 1.294× to 1.466× | -1.2% | -8.3% to +6.6% |
| Stencil 3D, large | 1.335× | 1.308× | 1.293× to 1.361× | +2.1% | -2.0% to +4.3% |
| Radix Sort, large | 1.296× | 1.297× | 1.279× to 1.337× | 0.0% | -2.1% to +1.4% |
| MD Grid, stock | 1.270× | 1.292× | 1.261× to 1.317× | -1.8% | -13.4% to +0.4% |
| Stencil 2D, large | 1.289× | 1.289× | 1.275× to 1.325× | 0.0% | -2.5% to +2.0% |
| Needleman–Wunsch, small | 1.175× | 1.231× | 1.171× to 1.330× | -4.5% | -12.0% to +8.6% |
| SpMV CRS, large | 1.264× | 1.196× | 1.091× to 1.461× | +5.7% | -14.9% to +32.1% |
| Radix Sort, stock | 1.179× | 1.185× | 1.170× to 1.194× | -0.5% | -1.5% to +1.4% |
| Merge Sort, small | 1.180× | 1.180× | 1.138× to 1.212× | 0.0% | -4.6% to +3.7% |
| MD Grid, large | 1.045× | 1.046× | 0.976× to 1.103× | 0.0% | -5.9% to +9.2% |
| Backprop, stock | 1.011× | 1.015× | 1.012× to 1.019× | -0.3% | -0.7% to +0.1% |
| Backprop, small | 1.036× | 1.014× | 1.004× to 1.039× | +2.2% | -0.4% to +3.8% |
| Backprop, large | 1.011× | 1.012× | 1.009× to 1.014× | -0.1% | -0.4% to +0.4% |
| Stencil 2D, small | 1.019× | 1.000× | 0.952× to 1.095× | +1.9% | -7.0% to +6.1% |
| MD KNN, stock | 0.903× | 0.903× ✓ | 0.868× to 0.930× | 0.0% | -2.9% to +6.5% |
| Stencil 3D, small | 0.877× | 0.885× ✓ | 0.818× to 0.938× | -0.9% | -6.9% to +11.1% |
| Merge Sort, stock | 0.835× | 0.844× ✓ | 0.834× to 0.861× | -1.1% | -2.8% to +0.9% |
| MD KNN, large | 0.819× | 0.840× ✓ | 0.809× to 0.867× | -2.5% | -5.1% to +2.0% |
| Merge Sort, large | 0.780× | 0.780× ✓ | 0.775× to 0.813× | 0.0% | -0.5% to +1.2% |
| Stencil 3D, stock | 0.736× | 0.744× ✓ | 0.727× to 0.755× | -1.1% | -3.7% to +2.2% |
| Needleman–Wunsch, stock | 0.542× | 0.542× ✓ | 0.533× to 0.554× | +0.1% | -1.9% to +3.3% |
| Needleman–Wunsch, large | 0.445× | 0.448× ✓ | 0.439× to 0.455× | -0.7% | -2.2% to +1.6% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.299× | 2.339× | 2.302× to 2.434× | -1.7% | -4.4% to 0.0% |
| Stencil 2D, small | 2.277× | 2.112× | 1.950× to 2.250× | +7.8% | 0.0% to +14.7% |
| SpMV ELLPACK, small | 1.732× | 1.697× | 1.604× to 1.815× | +2.1% | -4.2% to +10.4% |
| SpMV CRS, small | 1.611× | 1.556× | 1.414× to 1.639× | +3.5% | -5.7% to +12.2% |
| SpMV ELLPACK, stock | 1.471× | 1.549× | 1.467× to 1.716× | -5.1% | -14.6% to +3.4% |
| Stencil 2D, large | 1.513× | 1.521× | 1.500× to 1.562× | -0.6% | -2.2% to +1.3% |
| SpMV ELLPACK, large | 1.444× | 1.481× | 1.430× to 1.580× | -2.5% | -10.3% to +0.9% |
| Radix Sort, small | 1.443× | 1.466× | 1.440× to 1.511× | -1.5% | -4.7% to +0.6% |
| MD Grid, small | 1.431× | 1.466× | 1.392× to 1.672× | -2.3% | -14.4% to +5.9% |
| Needleman–Wunsch, small | 1.344× | 1.344× | 1.325× to 1.381× | 0.0% | -2.5% to +1.8% |
| SpMV CRS, large | 1.373× | 1.338× | 1.259× to 1.541× | +2.6% | -11.2% to +13.2% |
| Radix Sort, large | 1.317× | 1.328× | 1.311× to 1.338× | -0.8% | -1.5% to +0.4% |
| MD KNN, small | 1.178× | 1.318× | 1.273× to 1.364× | -10.6% | -13.8% to -5.4% |
| Stencil 3D, large | 1.283× | 1.309× | 1.283× to 1.326× | -2.0% | -3.1% to 0.0% |
| SpMV CRS, stock | 1.255× | 1.296× | 1.224× to 1.341× | -3.1% | -7.8% to +4.8% |
| MD Grid, stock | 1.214× | 1.253× | 1.148× to 1.282× | -3.1% | -13.2% to +4.5% |
| Radix Sort, stock | 1.222× | 1.221× | 1.186× to 1.237× | +0.1% | -1.1% to +1.7% |
| Stencil 3D, small | 1.132× | 1.184× | 1.131× to 1.270× | -4.5% | -10.9% to +3.5% |
| Merge Sort, small | 1.102× | 1.102× | 1.077× to 1.121× | 0.0% | -2.3% to +3.4% |
| MD Grid, large | 1.037× | 1.080× | 1.031× to 1.100× | -4.0% | -6.3% to +4.3% |
| Backprop, small | 1.035× | 1.031× | 1.020× to 1.040× | +0.3% | -1.1% to +1.4% |
| Backprop, stock | 1.010× | 1.010× | 1.006× to 1.013× | 0.0% | -0.7% to +0.5% |
| Backprop, large | 1.008× | 1.008× | 1.005× to 1.011× | -0.1% | -0.5% to +0.3% |
| MD KNN, stock | 0.925× | 0.936× ✓ | 0.912× to 0.967× | -1.2% | -3.3% to +0.9% |
| Merge Sort, stock | 0.817× | 0.821× ✓ | 0.805× to 0.837× | -0.4% | -2.3% to +1.6% |
| Merge Sort, large | 0.778× | 0.779× ✓ | 0.772× to 0.809× | -0.2% | -5.1% to +0.5% |
| MD KNN, large | 0.725× | 0.724× ✓ | 0.713× to 0.751× | +0.1% | -1.8% to +1.8% |
| Stencil 3D, stock | 0.677× | 0.689× ✓ | 0.679× to 0.706× | -1.7% | -4.5% to +0.2% |
| Needleman–Wunsch, stock | 0.606× | 0.611× ✓ | 0.585× to 0.618× | -0.8% | -2.7% to +4.0% |
| Needleman–Wunsch, large | 0.455× | 0.457× ✓ | 0.453× to 0.466× | -0.5% | -1.9% to +1.3% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.509× | 9.552× | 9.258× to 9.678× | -0.5% | -1.3% to +0.3% |
| AES | 8.388× | 8.472× | 7.943× to 9.138× | -1.0% | -4.1% to +1.3% |
| Viterbi | 8.300× | 8.255× | 8.142× to 8.365× | +0.5% | -0.2% to +1.6% |
| FFT Transpose | 6.407× | 6.333× | 6.209× to 6.537× | +1.2% | -2.1% to +3.0% |
| BFS Queue | 2.933× | 2.829× | 2.695× to 3.200× | +3.7% | -8.8% to +11.2% |
| GEMM Blocked | 2.414× | 2.420× | 2.379× to 2.453× | -0.2% | -1.7% to +2.3% |
| BFS Bulk | 2.363× | 2.345× | 2.265× to 2.437× | +0.8% | -3.1% to +5.8% |
| KMP | 1.748× | 1.750× | 1.716× to 1.792× | -0.1% | -1.1% to +1.2% |
| GEMM Cubic | 0.273× | 0.273× ✓ | 0.269× to 0.277× | -0.2% | -1.4% to +1.6% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.266× | 9.333× | 8.496× to 9.989× | -0.7% | -2.9% to +3.3% |
| FFT | 9.113× | 9.209× | 8.966× to 9.320× | -1.0% | -2.2% to +0.2% |
| Viterbi | 8.295× | 8.232× | 8.167× to 8.395× | +0.8% | -0.5% to +2.0% |
| FFT Transpose | 6.261× | 6.291× | 6.167× to 6.413× | -0.5% | -2.4% to +1.6% |
| BFS Queue | 2.741× | 2.540× | 2.430× to 2.722× | +7.9% | -0.6% to +15.8% |
| GEMM Blocked | 2.312× | 2.289× | 2.250× to 2.314× | +1.0% | -0.1% to +1.7% |
| BFS Bulk | 2.247× | 2.229× | 2.138× to 2.284× | +0.8% | -2.2% to +3.9% |
| KMP | 1.710× | 1.706× | 1.401× to 1.749× | +0.3% | -0.8% to +1.8% |
| GEMM Cubic | 0.271× | 0.270× ✓ | 0.265× to 0.273× | +0.4% | -0.6% to +1.8% |
