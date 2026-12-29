# MachSuite matched confidence intervals

Previous compiler `d7bb5b5fa0` and new compiler `54ac4bcea9` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.372× → 1.375× | -0.2% | 1/10 | 1.500× → 1.496× | +0.2% | 0/10 |
| Stock | 1.233× → 1.226× | +0.6% | 3/10 | 1.276× → 1.280× | -0.3% | 3/10 |
| Large | 1.127× → 1.131× | -0.3% | 3/10 | 1.209× → 1.211× | -0.1% | 3/10 |
| Optimization | 1.240× → 1.240× | 0.0% | 7/30 | 1.323× → 1.324× | -0.1% | 6/30 |
| Holdout | 3.555× → 3.545× | +0.3% | 1/9 | 3.473× → 3.483× | -0.3% | 1/9 |
| All 39 | 1.582× → 1.580× | +0.1% | 8/39 | 1.653× → 1.655× | -0.1% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 2.167× | 2.150× | 2.000× to 2.516× | +0.8% | -18.6% to +13.8% |
| Stencil 2D, stock | 1.931× | 1.931× | 1.813× to 2.039× | 0.0% | -2.8% to +3.2% |
| MD Grid, small | 1.901× | 1.879× | 1.824× to 2.028× | +1.2% | -6.2% to +11.7% |
| MD KNN, small | 1.557× | 1.579× | 1.529× to 1.667× | -1.4% | -7.1% to +2.3% |
| SpMV ELLPACK, small | 1.479× | 1.578× | 1.486× to 1.720× | -6.2% | -13.3% to -0.9% |
| Radix Sort, small | 1.567× | 1.577× | 1.552× to 1.597× | -0.6% | -2.2% to +1.5% |
| SpMV CRS, small | 1.501× | 1.547× | 1.441× to 1.722× | -2.9% | -14.5% to +5.1% |
| MD Grid, stock | 1.427× | 1.478× | 1.444× to 1.592× | -3.4% | -10.3% to -0.1% |
| Needleman–Wunsch, small | 1.540× | 1.469× | 1.387× to 1.528× | +4.9% | -1.6% to +12.1% |
| MD Grid, large | 1.458× | 1.461× | 1.342× to 1.509× | -0.2% | -8.8% to +9.9% |
| Backprop, small | 1.435× | 1.440× | 1.435× to 1.444× | -0.3% | -0.8% to 0.0% |
| Backprop, stock | 1.429× | 1.418× | 1.412× to 1.420× | +0.8% | +0.6% to +1.1% |
| SpMV ELLPACK, stock | 1.501× | 1.417× | 1.328× to 1.561× | +5.9% | -4.3% to +12.1% |
| Backprop, large | 1.421× | 1.405× | 1.404× to 1.409× | +1.1% | +0.9% to +1.2% |
| Radix Sort, large | 1.366× | 1.364× | 1.346× to 1.391× | +0.1% | -1.8% to +2.3% |
| Stencil 3D, large | 1.297× | 1.310× | 1.287× to 1.339× | -1.0% | -3.2% to +2.5% |
| Stencil 2D, large | 1.287× | 1.288× | 1.263× to 1.322× | -0.1% | -2.5% to +2.4% |
| SpMV ELLPACK, large | 1.293× | 1.282× | 1.220× to 1.358× | +0.8% | -8.2% to +10.8% |
| Radix Sort, stock | 1.267× | 1.246× | 1.225× to 1.268× | +1.7% | -0.2% to +3.1% |
| Merge Sort, small | 1.154× | 1.151× | 1.122× to 1.187× | +0.3% | -4.1% to +3.7% |
| SpMV CRS, large | 1.121× | 1.140× | 1.047× to 1.308× | -1.7% | -14.6% to +13.5% |
| MD KNN, stock | 1.063× | 1.044× | 1.012× to 1.077× | +1.9% | -2.7% to +4.2% |
| Stencil 2D, small | 1.056× | 1.009× | 0.920× to 1.102× | +4.7% | 0.0% to +12.7% |
| MD KNN, large | 0.909× | 0.924× ✓ | 0.907× to 0.934× | -1.6% | -3.4% to +1.3% |
| Stencil 3D, small | 0.854× | 0.861× ✓ | 0.812× to 0.910× | -0.9% | -7.4% to +5.5% |
| Merge Sort, stock | 0.825× | 0.838× ✓ | 0.818× to 0.853× | -1.5% | -2.6% to +1.1% |
| Needleman–Wunsch, stock | 0.780× | 0.787× ✓ | 0.774× to 0.802× | -0.9% | -2.4% to +1.0% |
| Merge Sort, large | 0.774× | 0.774× ✓ | 0.771× to 0.777× | +0.1% | -0.5% to +0.7% |
| Stencil 3D, stock | 0.735× | 0.726× ✓ | 0.715× to 0.741× | +1.3% | -1.8% to +6.4% |
| Needleman–Wunsch, large | 0.687× | 0.694× ✓ | 0.680× to 0.707× | -1.0% | -2.9% to +1.3% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.375× | 2.383× | 2.287× to 2.417× | -0.3% | -2.5% to +3.6% |
| Stencil 2D, small | 2.056× | 2.112× | 1.976× to 2.364× | -2.7% | -7.5% to +4.0% |
| SpMV ELLPACK, stock | 2.010× | 1.978× | 1.867× to 2.108× | +1.6% | -5.5% to +5.9% |
| SpMV CRS, stock | 1.824× | 1.912× | 1.740× to 2.020× | -4.6% | -11.0% to +6.7% |
| MD Grid, small | 1.992× | 1.882× | 1.819× to 2.039× | +5.8% | -4.5% to +18.8% |
| Needleman–Wunsch, small | 1.663× | 1.718× | 1.673× to 1.784× | -3.2% | -6.6% to +0.7% |
| SpMV ELLPACK, small | 1.579× | 1.544× | 1.410× to 1.608× | +2.2% | -2.3% to +8.3% |
| Stencil 2D, large | 1.509× | 1.532× | 1.494× to 1.564× | -1.5% | -3.6% to +1.4% |
| Radix Sort, small | 1.508× | 1.530× | 1.491× to 1.547× | -1.4% | -2.4% to +0.7% |
| SpMV CRS, large | 1.513× | 1.493× | 1.432× to 1.906× | +1.4% | -21.5% to +7.5% |
| SpMV CRS, small | 1.509× | 1.491× | 1.362× to 1.611× | +1.2% | -7.0% to +10.5% |
| SpMV ELLPACK, large | 1.457× | 1.481× | 1.427× to 1.557× | -1.7% | -6.3% to +3.8% |
| MD Grid, large | 1.445× | 1.476× | 1.424× to 1.510× | -2.1% | -5.4% to +4.2% |
| MD Grid, stock | 1.415× | 1.436× | 1.405× to 1.613× | -1.5% | -12.5% to +3.5% |
| Backprop, small | 1.438× | 1.433× | 1.425× to 1.448× | +0.4% | -0.5% to +0.9% |
| Backprop, stock | 1.425× | 1.411× | 1.408× to 1.415× | +1.0% | +0.8% to +1.2% |
| Backprop, large | 1.420× | 1.407× | 1.406× to 1.409× | +1.0% | +0.8% to +1.1% |
| Radix Sort, large | 1.368× | 1.377× | 1.357× to 1.400× | -0.6% | -2.3% to +0.7% |
| MD KNN, small | 1.354× | 1.323× | 1.288× to 1.398× | +2.3% | -4.4% to +5.3% |
| Radix Sort, stock | 1.293× | 1.289× | 1.274× to 1.318× | +0.3% | -2.0% to +1.6% |
| Stencil 3D, large | 1.296× | 1.278× | 1.265× to 1.290× | +1.4% | +0.2% to +2.8% |
| Stencil 3D, small | 1.145× | 1.158× | 1.076× to 1.222× | -1.1% | -6.7% to +7.3% |
| Merge Sort, small | 1.054× | 1.063× | 1.039× to 1.103× | -0.9% | -4.6% to +3.4% |
| MD KNN, stock | 1.040× | 1.045× | 1.017× to 1.085× | -0.5% | -4.2% to +2.8% |
| Needleman–Wunsch, stock | 0.884× | 0.894× ✓ | 0.881× to 0.905× | -1.2% | -2.2% to +0.3% |
| MD KNN, large | 0.890× | 0.890× ✓ | 0.875× to 0.901× | 0.0% | -1.3% to +2.0% |
| Merge Sort, stock | 0.798× | 0.802× ✓ | 0.793× to 0.830× | -0.6% | -2.2% to +1.2% |
| Needleman–Wunsch, large | 0.805× | 0.799× ✓ | 0.773× to 0.810× | +0.8% | -2.3% to +3.1% |
| Merge Sort, large | 0.770× | 0.770× ✓ | 0.768× to 0.771× | 0.0% | -0.6% to +0.2% |
| Stencil 3D, stock | 0.689× | 0.671× ✓ | 0.662× to 0.706× | +2.7% | -2.1% to +4.5% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.423× | 9.388× | 9.241× to 9.592× | +0.4% | -2.0% to +2.0% |
| AES | 8.910× | 8.910× | 7.948× to 9.495× | 0.0% | -2.6% to +4.1% |
| Viterbi | 8.495× | 8.484× | 8.147× to 8.568× | +0.1% | -0.4% to +0.6% |
| FFT Transpose | 6.394× | 6.458× | 6.385× to 6.579× | -1.0% | -2.7% to +0.7% |
| BFS Queue | 3.646× | 3.604× | 3.481× to 3.742× | +1.2% | -2.8% to +4.2% |
| BFS Bulk | 3.030× | 3.008× | 2.892× to 3.145× | +0.7% | -3.1% to +3.0% |
| GEMM Blocked | 2.941× | 2.946× | 2.911× to 2.990× | -0.2% | -2.1% to +0.9% |
| KMP | 2.244× | 2.244× | 1.847× to 2.303× | 0.0% | -2.2% to +1.7% |
| GEMM Cubic | 0.273× | 0.269× ✓ | 0.266× to 0.274× | +1.3% | -0.8% to +2.7% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.775× | 9.632× | 8.634× to 9.970× | +1.5% | -2.6% to +5.1% |
| FFT | 9.342× | 9.482× | 9.223× to 9.574× | -1.5% | -2.7% to +0.4% |
| Viterbi | 8.246× | 8.273× | 8.217× to 8.477× | -0.3% | -1.1% to +0.2% |
| FFT Transpose | 6.451× | 6.448× | 6.308× to 6.537× | +0.1% | -1.0% to +1.6% |
| BFS Queue | 3.456× | 3.420× | 3.315× to 3.576× | +1.1% | -2.6% to +4.0% |
| GEMM Blocked | 2.762× | 2.755× | 2.699× to 2.792× | +0.3% | -1.1% to +2.1% |
| BFS Bulk | 2.609× | 2.691× | 2.601× to 2.781× | -3.1% | -5.8% to +1.2% |
| KMP | 2.283× | 2.297× | 2.263× to 2.353× | -0.6% | -1.9% to +1.6% |
| GEMM Cubic | 0.266× | 0.266× ✓ | 0.263× to 0.270× | +0.3% | -1.3% to +2.2% |
