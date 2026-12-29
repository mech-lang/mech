# MachSuite matched confidence intervals

Previous compiler `c9e7c9fb9c` and new compiler `906d14183a` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.243× → 1.231× | +1.0% | 3/10 | 1.340× → 1.347× | -0.5% | 2/10 |
| Stock | 1.045× → 1.049× | -0.3% | 5/10 | 1.042× → 1.070× | -2.6% | 5/10 |
| Large | 0.912× → 0.906× | +0.6% | 6/10 | 0.992× → 0.976× | +1.7% | 6/10 |
| Optimization | 1.058× → 1.054× | +0.4% | 14/30 | 1.115× → 1.120× | -0.5% | 13/30 |
| Holdout | 3.132× → 3.159× | -0.8% | 1/9 | 3.111× → 3.133× | -0.7% | 1/9 |
| All 39 | 1.359× → 1.357× | +0.1% | 15/39 | 1.413× → 1.420× | -0.5% | 14/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.314× | 2.746× | 2.068× to 2.914× | -15.7% | -29.1% to +31.5% |
| Stencil 2D, stock | 2.080× | 2.110× | 2.042× to 2.177× | -1.5% | -4.8% to +2.9% |
| SpMV CRS, stock | 1.667× | 1.675× | 1.516× to 1.738× | -0.5% | -4.6% to +7.2% |
| MD Grid, small | 1.549× | 1.583× | 1.522× to 1.793× | -2.1% | -14.9% to +5.7% |
| SpMV ELLPACK, small | 1.579× | 1.553× | 1.440× to 1.710× | +1.7% | -7.7% to +11.6% |
| MD KNN, small | 1.507× | 1.521× | 1.459× to 1.564× | -0.9% | -4.1% to +5.4% |
| SpMV CRS, small | 1.471× | 1.513× | 1.428× to 1.604× | -2.8% | -6.4% to +7.7% |
| Radix Sort, small | 1.490× | 1.483× | 1.470× to 1.507× | +0.4% | -1.0% to +2.9% |
| Stencil 2D, large | 1.312× | 1.355× | 1.331× to 1.398× | -3.2% | -5.8% to -1.2% |
| Radix Sort, large | 1.308× | 1.272× | 1.261× to 1.321× | +2.9% | -1.2% to +3.8% |
| Needleman–Wunsch, small | 1.283× | 1.217× | 1.147× to 1.373× | +5.4% | -7.9% to +19.0% |
| SpMV ELLPACK, large | 1.217× | 1.211× | 1.176× to 1.301× | +0.4% | -5.7% to +7.7% |
| Radix Sort, stock | 1.181× | 1.178× | 1.167× to 1.190× | +0.2% | -0.5% to +1.3% |
| SpMV CRS, large | 1.163× | 1.140× | 1.094× to 1.238× | +2.0% | -8.0% to +15.9% |
| Stencil 2D, small | 1.055× | 1.009× | 0.948× to 1.092× | +4.5% | -3.5% to +10.9% |
| MD Grid, stock | 1.107× | 0.998× | 0.968× to 1.076× | +10.9% | -5.8% to +15.3% |
| Backprop, small | 0.986× | 0.981× ✓ | 0.972× to 0.987× | +0.6% | -0.3% to +1.4% |
| Stencil 3D, large | 0.940× | 0.955× ✓ | 0.915× to 0.980× | -1.6% | -5.6% to +4.3% |
| Backprop, large | 0.947× | 0.949× ✓ | 0.947× to 0.952× | -0.2% | -0.5% to +0.2% |
| Backprop, stock | 0.950× | 0.949× ✓ | 0.947× to 0.952× | +0.2% | -0.2% to +0.4% |
| Merge Sort, small | 0.900× | 0.909× ✓ | 0.880× to 0.941× | -1.0% | -5.1% to +2.9% |
| MD Grid, large | 0.933× | 0.905× ✓ | 0.820× to 0.910× | +3.1% | -5.9% to +13.5% |
| Stencil 3D, small | 0.907× | 0.871× ✓ | 0.812× to 0.986× | +4.1% | -10.0% to +14.8% |
| MD KNN, large | 0.873× | 0.852× ✓ | 0.838× to 0.868× | +2.5% | -0.3% to +4.3% |
| MD KNN, stock | 0.832× | 0.820× ✓ | 0.794× to 0.854× | +1.5% | -4.0% to +5.3% |
| Stencil 3D, stock | 0.610× | 0.588× ✓ | 0.569× to 0.607× | +3.8% | -1.8% to +8.2% |
| Merge Sort, stock | 0.570× | 0.572× ✓ | 0.567× to 0.582× | -0.3% | -2.6% to +2.3% |
| Needleman–Wunsch, stock | 0.540× | 0.538× ✓ | 0.533× to 0.546× | +0.2% | -1.3% to +2.0% |
| Merge Sort, large | 0.512× | 0.512× ✓ | 0.508× to 0.514× | +0.1% | -0.4% to +1.2% |
| Needleman–Wunsch, large | 0.440× | 0.439× ✓ | 0.434× to 0.445× | +0.1% | -0.7% to +1.2% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.551× | 2.679× | 1.890× to 2.926× | -4.8% | -23.6% to +37.3% |
| Stencil 2D, stock | 2.427× | 2.419× | 2.333× to 2.492× | +0.3% | -4.4% to +3.4% |
| Stencil 2D, small | 2.315× | 2.367× | 2.200× to 2.556× | -2.2% | -8.3% to +4.7% |
| SpMV ELLPACK, large | 2.076× | 1.988× | 1.828× to 2.079× | +4.4% | -2.2% to +12.5% |
| SpMV CRS, stock | 1.449× | 1.626× | 1.418× to 1.761× | -10.9% | -23.3% to +7.5% |
| Stencil 2D, large | 1.556× | 1.588× | 1.538× to 1.633× | -2.0% | -4.0% to +1.5% |
| SpMV ELLPACK, small | 1.548× | 1.532× | 1.420× to 1.666× | +1.1% | -8.0% to +11.1% |
| SpMV CRS, small | 1.474× | 1.525× | 1.388× to 1.808× | -3.3% | -9.8% to +4.7% |
| Radix Sort, small | 1.455× | 1.448× | 1.431× to 1.473× | +0.5% | -1.8% to +2.6% |
| Needleman–Wunsch, small | 1.418× | 1.439× | 1.406× to 1.594× | -1.5% | -11.6% to +10.6% |
| Radix Sort, large | 1.319× | 1.318× | 1.307× to 1.330× | +0.1% | -0.8% to +0.6% |
| MD Grid, small | 1.401× | 1.316× | 1.234× to 1.473× | +6.5% | -4.9% to +20.5% |
| Stencil 3D, small | 1.238× | 1.300× | 1.200× to 1.400× | -4.8% | -10.9% to +4.1% |
| SpMV CRS, large | 1.443× | 1.289× | 1.147× to 1.507× | +12.0% | -10.4% to +29.4% |
| MD KNN, small | 1.254× | 1.239× | 1.184× to 1.280× | +1.2% | -3.6% to +7.7% |
| Radix Sort, stock | 1.220× | 1.224× | 1.211× to 1.248× | -0.4% | -2.3% to +1.2% |
| MD Grid, stock | 0.981× | 1.017× | 0.934× to 1.051× | -3.5% | -7.7% to +14.6% |
| Backprop, small | 0.978× | 0.980× ✓ | 0.975× to 0.982× | -0.2% | -1.1% to +0.3% |
| Backprop, stock | 0.948× | 0.948× ✓ | 0.946× to 0.949× | +0.1% | -0.2% to +0.3% |
| Backprop, large | 0.947× | 0.947× ✓ | 0.945× to 0.948× | +0.1% | -0.1% to +0.3% |
| Stencil 3D, large | 0.910× | 0.918× ✓ | 0.894× to 0.945× | -0.8% | -4.7% to +2.8% |
| MD Grid, large | 0.922× | 0.898× ✓ | 0.892× to 0.903× | +2.7% | +2.3% to +3.4% |
| MD KNN, stock | 0.882× | 0.891× ✓ | 0.846× to 0.927× | -0.9% | -6.4% to +6.7% |
| Merge Sort, small | 0.805× | 0.822× ✓ | 0.787× to 0.840× | -2.2% | -4.5% to +2.3% |
| MD KNN, large | 0.823× | 0.809× ✓ | 0.799× to 0.820× | +1.7% | -1.0% to +3.2% |
| Needleman–Wunsch, stock | 0.588× | 0.593× ✓ | 0.584× to 0.603× | -0.8% | -2.1% to +1.2% |
| Merge Sort, stock | 0.560× | 0.557× ✓ | 0.550× to 0.565× | +0.4% | -2.5% to +2.9% |
| Stencil 3D, stock | 0.510× | 0.537× ✓ | 0.506× to 0.555× | -5.0% | -8.3% to +0.7% |
| Merge Sort, large | 0.502× | 0.502× ✓ | 0.501× to 0.506× | 0.0% | -0.8% to +0.5% |
| Needleman–Wunsch, large | 0.457× | 0.459× ✓ | 0.454× to 0.465× | -0.4% | -1.4% to +0.5% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.297× | 9.270× | 9.192× to 9.367× | +0.3% | -0.9% to +1.2% |
| AES | 8.192× | 8.191× | 7.523× to 9.115× | 0.0% | -4.0% to +2.6% |
| Viterbi | 8.119× | 8.111× | 8.057× to 8.149× | +0.1% | -0.5% to +0.4% |
| FFT Transpose | 6.670× | 6.597× | 6.494× to 6.715× | +1.1% | -1.2% to +2.6% |
| BFS Queue | 2.783× | 2.832× | 2.615× to 2.972× | -1.8% | -6.6% to +4.7% |
| BFS Bulk | 2.397× | 2.523× | 2.373× to 2.630× | -5.0% | -8.5% to +0.7% |
| GEMM Blocked | 2.235× | 2.237× | 2.217× to 2.263× | -0.1% | -0.9% to +0.9% |
| KMP | 1.743× | 1.746× | 1.550× to 1.774× | -0.2% | -0.6% to +0.5% |
| GEMM Cubic | 0.271× | 0.276× ✓ | 0.274× to 0.280× | -1.9% | -3.0% to -0.9% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.077× | 9.070× | 8.881× to 9.292× | +0.1% | -1.4% to +0.7% |
| AES | 8.977× | 9.009× | 8.808× to 9.866× | -0.3% | -3.1% to +3.5% |
| Viterbi | 8.141× | 8.162× | 8.114× to 8.190× | -0.3% | -0.5% to +0.2% |
| FFT Transpose | 6.435× | 6.361× | 6.236× to 6.556× | +1.2% | -0.5% to +3.3% |
| BFS Queue | 2.872× | 2.885× | 2.803× to 2.991× | -0.5% | -5.8% to +3.9% |
| BFS Bulk | 2.226× | 2.329× | 2.196× to 2.483× | -4.4% | -11.4% to +1.3% |
| GEMM Blocked | 2.132× | 2.149× | 2.119× to 2.167× | -0.8% | -1.4% to +0.8% |
| KMP | 1.747× | 1.752× | 1.676× to 1.784× | -0.2% | -0.6% to +0.1% |
| GEMM Cubic | 0.268× | 0.271× ✓ | 0.269× to 0.274× | -1.1% | -2.2% to 0.0% |
