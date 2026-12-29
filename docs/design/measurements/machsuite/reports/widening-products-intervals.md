# MachSuite matched confidence intervals

Previous compiler `0f7155cd57` and new compiler `0dbca77db3` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.378× → 1.373× | +0.3% | 1/10 | 1.550× → 1.545× | +0.3% | 0/10 |
| Stock | 1.229× → 1.257× | -2.2% | 3/10 | 1.282× → 1.286× | -0.3% | 3/10 |
| Large | 1.151× → 1.153× | -0.2% | 2/10 | 1.231× → 1.233× | -0.2% | 2/10 |
| Optimization | 1.249× → 1.258× | -0.7% | 6/30 | 1.347× → 1.348× | -0.1% | 5/30 |
| Holdout | 3.673× → 3.682× | -0.3% | 1/9 | 3.723× → 3.758× | -0.9% | 1/9 |
| All 39 | 1.602× → 1.612× | -0.6% | 7/39 | 1.703× → 1.708× | -0.3% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 1.892× | 2.223× | 1.826× to 2.479× | -14.9% | -25.6% to +6.1% |
| Stencil 2D, stock | 2.049× | 2.000× | 1.896× to 2.118× | +2.4% | -0.3% to +5.2% |
| MD Grid, small | 1.908× | 1.853× | 1.814× to 1.975× | +3.0% | -4.4% to +6.4% |
| MD Grid, stock | 1.561× | 1.637× | 1.586× to 1.679× | -4.7% | -10.0% to +1.3% |
| Radix Sort, small | 1.580× | 1.601× | 1.569× to 1.617× | -1.4% | -2.4% to +0.9% |
| MD KNN, small | 1.585× | 1.585× | 1.524× to 1.667× | 0.0% | -4.5% to +3.6% |
| SpMV CRS, small | 1.688× | 1.578× | 1.468× to 1.714× | +7.0% | -3.6% to +16.7% |
| MD Grid, large | 1.369× | 1.531× | 1.338× to 1.551× | -10.6% | -13.0% to +9.3% |
| SpMV ELLPACK, stock | 1.448× | 1.496× | 1.353× to 1.626× | -3.2% | -10.1% to +8.3% |
| SpMV ELLPACK, small | 1.473× | 1.486× | 1.403× to 1.594× | -0.9% | -5.5% to +5.6% |
| Backprop, large | 1.482× | 1.480× | 1.478× to 1.483× | +0.1% | -0.1% to +0.2% |
| Backprop, small | 1.438× | 1.441× | 1.435× to 1.453× | -0.2% | -0.9% to +0.9% |
| Backprop, stock | 1.426× | 1.426× | 1.423× to 1.430× | 0.0% | -0.2% to +0.3% |
| Needleman–Wunsch, small | 1.362× | 1.388× | 1.361× to 1.411× | -1.9% | -3.0% to +1.9% |
| Radix Sort, large | 1.388× | 1.385× | 1.376× to 1.401× | +0.2% | -0.9% to +0.9% |
| Stencil 3D, large | 1.315× | 1.318× | 1.292× to 1.335× | -0.2% | -2.4% to +1.4% |
| Stencil 2D, large | 1.392× | 1.308× | 1.269× to 1.340× | +6.4% | +4.2% to +8.3% |
| SpMV ELLPACK, large | 1.304× | 1.261× | 1.187× to 1.339× | +3.4% | -3.3% to +11.1% |
| Radix Sort, stock | 1.256× | 1.258× | 1.245× to 1.269× | -0.2% | -0.9% to +1.3% |
| Merge Sort, small | 1.181× | 1.172× | 1.142× to 1.205× | +0.8% | -2.0% to +4.4% |
| Stencil 2D, small | 1.019× | 1.134× | 1.074× to 1.231× | -10.2% | -18.5% to -4.3% |
| SpMV CRS, large | 1.082× | 1.097× | 1.048× to 1.215× | -1.3% | -11.3% to +7.3% |
| MD KNN, stock | 1.038× | 1.052× | 1.024× to 1.080× | -1.4% | -4.0% to +1.6% |
| MD KNN, large | 1.031× | 1.024× | 1.017× to 1.045× | +0.7% | -1.5% to +2.8% |
| Merge Sort, stock | 0.835× | 0.832× ✓ | 0.819× to 0.843× | +0.3% | -1.2% to +1.7% |
| Stencil 3D, small | 0.880× | 0.813× ✓ | 0.768× to 0.867× | +8.2% | -1.8% to +17.0% |
| Needleman–Wunsch, stock | 0.798× | 0.788× ✓ | 0.778× to 0.802× | +1.3% | -0.9% to +2.7% |
| Merge Sort, large | 0.777× | 0.777× ✓ | 0.773× to 0.779× | +0.1% | -0.4% to +0.6% |
| Stencil 3D, stock | 0.723× | 0.728× ✓ | 0.713× to 0.752× | -0.6% | -4.3% to +1.8% |
| Needleman–Wunsch, large | 0.700× | 0.699× ✓ | 0.690× to 0.708× | +0.1% | -0.6% to +0.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.541× | 2.704× | 2.381× to 2.969× | -6.0% | -15.7% to 0.0% |
| Stencil 2D, stock | 2.608× | 2.442× | 2.352× to 2.526× | +6.8% | +4.0% to +10.7% |
| MD Grid, small | 1.950× | 1.923× | 1.877× to 2.220× | +1.4% | -10.9% to +13.0% |
| SpMV ELLPACK, stock | 1.778× | 1.827× | 1.620× to 1.959× | -2.6% | -7.9% to +4.5% |
| SpMV CRS, stock | 1.778× | 1.769× | 1.711× to 1.880× | +0.5% | -5.2% to +4.4% |
| Needleman–Wunsch, small | 1.806× | 1.747× | 1.697× to 1.793× | +3.4% | -0.9% to +7.6% |
| Radix Sort, small | 1.580× | 1.573× | 1.542× to 1.598× | +0.4% | -1.4% to +2.8% |
| SpMV CRS, large | 1.521× | 1.569× | 1.490× to 1.833× | -3.1% | -17.4% to +4.5% |
| Stencil 2D, large | 1.631× | 1.539× | 1.513× to 1.557× | +6.0% | +4.7% to +7.9% |
| SpMV ELLPACK, small | 1.483× | 1.535× | 1.417× to 1.637× | -3.3% | -9.0% to +4.8% |
| MD Grid, stock | 1.428× | 1.520× | 1.388× to 1.618× | -6.1% | -14.1% to +10.4% |
| MD Grid, large | 1.523× | 1.503× | 1.342× to 1.538× | +1.4% | -9.4% to +13.2% |
| SpMV ELLPACK, large | 1.432× | 1.491× | 1.394× to 1.678× | -4.0% | -13.6% to +2.5% |
| SpMV CRS, small | 1.482× | 1.464× | 1.361× to 1.558× | +1.3% | -6.0% to +12.2% |
| Backprop, small | 1.431× | 1.431× | 1.428× to 1.436× | 0.0% | -0.4% to +0.3% |
| Backprop, stock | 1.424× | 1.425× | 1.422× to 1.428× | 0.0% | -0.2% to +0.2% |
| Backprop, large | 1.423× | 1.419× | 1.418× to 1.423× | +0.3% | -0.1% to +0.4% |
| MD KNN, small | 1.420× | 1.389× | 1.318× to 1.423× | +2.2% | -1.1% to +7.9% |
| Radix Sort, large | 1.402× | 1.389× | 1.380× to 1.397× | +1.0% | -0.2% to +1.7% |
| Stencil 3D, large | 1.292× | 1.310× | 1.288× to 1.334× | -1.4% | -3.4% to +0.6% |
| Radix Sort, stock | 1.307× | 1.302× | 1.291× to 1.314× | +0.4% | -0.7% to +1.3% |
| Stencil 3D, small | 1.158× | 1.145× | 1.077× to 1.247× | +1.2% | -8.7% to +9.5% |
| MD KNN, stock | 1.137× | 1.129× | 1.099× to 1.145× | +0.7% | -0.3% to +2.5% |
| Merge Sort, small | 1.092× | 1.059× | 1.050× to 1.080× | +3.1% | +0.3% to +5.3% |
| MD KNN, large | 1.021× | 1.030× | 1.015× to 1.050× | -0.9% | -2.6% to +0.8% |
| Needleman–Wunsch, stock | 0.885× | 0.883× ✓ | 0.871× to 0.896× | +0.2% | -1.4% to +1.9% |
| Merge Sort, stock | 0.800× | 0.804× ✓ | 0.798× to 0.819× | -0.5% | -1.9% to +1.2% |
| Merge Sort, large | 0.771× | 0.772× ✓ | 0.767× to 0.775× | -0.2% | -0.6% to +0.6% |
| Needleman–Wunsch, large | 0.726× | 0.729× ✓ | 0.722× to 0.734× | -0.5% | -1.1% to +0.3% |
| Stencil 3D, stock | 0.677× | 0.693× ✓ | 0.676× to 0.708× | -2.4% | -4.5% to +2.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.541× | 11.926× | 10.865× to 13.383× | -3.2% | -6.9% to +2.3% |
| FFT | 9.347× | 9.323× | 9.165× to 9.533× | +0.3% | -1.6% to +1.9% |
| Viterbi | 8.474× | 8.478× | 8.313× to 8.669× | -0.1% | -0.3% to +0.1% |
| FFT Transpose | 6.774× | 6.775× | 6.662× to 6.923× | 0.0% | -1.9% to +1.9% |
| BFS Queue | 3.536× | 3.604× | 3.478× to 3.763× | -1.9% | -4.4% to +2.5% |
| BFS Bulk | 3.164× | 3.066× | 2.929× to 3.164× | +3.2% | -2.6% to +7.9% |
| GEMM Blocked | 2.894× | 2.908× | 2.856× to 2.980× | -0.5% | -2.4% to +0.7% |
| KMP | 2.250× | 2.254× | 2.135× to 2.283× | -0.2% | -2.7% to +0.8% |
| GEMM Cubic | 0.270× | 0.269× ✓ | 0.266× to 0.272× | +0.2% | -1.2% to +1.3% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.000× | 15.556× | 14.322× to 16.167× | -3.6% | -6.6% to +0.4% |
| FFT | 9.298× | 9.384× | 9.200× to 9.516× | -0.9% | -2.3% to +0.6% |
| Viterbi | 8.683× | 8.673× | 8.514× to 8.751× | +0.1% | -0.2% to +0.4% |
| FFT Transpose | 6.702× | 6.699× | 6.556× to 6.801× | +0.1% | -1.2% to +2.1% |
| BFS Queue | 3.656× | 3.754× | 3.549× to 4.000× | -2.6% | -9.2% to +3.1% |
| BFS Bulk | 2.737× | 2.781× | 2.637× to 2.862× | -1.6% | -4.0% to +2.8% |
| GEMM Blocked | 2.769× | 2.767× | 2.710× to 2.811× | +0.1% | -1.4% to +1.5% |
| KMP | 2.268× | 2.269× | 2.218× to 2.314× | -0.1% | -0.8% to +1.7% |
| GEMM Cubic | 0.270× | 0.269× ✓ | 0.264× to 0.273× | +0.4% | -2.5% to +2.1% |
