# MachSuite matched confidence intervals

Previous compiler `906d14183a` and new compiler `1525078e2f` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.274× → 1.245× | +2.4% | 3/10 | 1.341× → 1.355× | -1.0% | 2/10 |
| Stock | 1.053× → 1.030× | +2.2% | 5/10 | 1.050× → 1.062× | -1.1% | 5/10 |
| Large | 0.908× → 0.912× | -0.5% | 5/10 | 0.962× → 0.990× | -2.8% | 6/10 |
| Optimization | 1.068× → 1.053× | +1.3% | 13/30 | 1.107× → 1.125× | -1.7% | 13/30 |
| Holdout | 3.248× → 3.236× | +0.4% | 1/9 | 3.266× → 3.279× | -0.4% | 1/9 |
| All 39 | 1.380× → 1.365× | +1.1% | 14/39 | 1.420× → 1.440× | -1.4% | 14/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.754× | 2.517× | 2.211× to 2.753× | +9.4% | -14.3% to +26.4% |
| Stencil 2D, stock | 2.024× | 1.952× | 1.781× to 2.044× | +3.7% | -0.3% to +8.0% |
| SpMV ELLPACK, small | 1.622× | 1.677× | 1.600× to 1.805× | -3.3% | -10.6% to +3.3% |
| SpMV CRS, stock | 1.606× | 1.630× | 1.380× to 1.710× | -1.4% | -6.7% to +8.8% |
| MD Grid, small | 1.738× | 1.519× | 1.429× to 1.688× | +14.4% | -0.5% to +22.4% |
| SpMV CRS, small | 1.615× | 1.514× | 1.437× to 1.645× | +6.6% | -3.7% to +13.4% |
| Radix Sort, small | 1.483× | 1.486× | 1.473× to 1.517× | -0.2% | -2.4% to +0.9% |
| MD KNN, small | 1.472× | 1.479× | 1.396× to 1.571× | -0.5% | -7.3% to +3.9% |
| Stencil 2D, large | 1.313× | 1.328× | 1.307× to 1.360× | -1.2% | -3.5% to +0.5% |
| Radix Sort, large | 1.314× | 1.317× | 1.289× to 1.328× | -0.3% | -1.5% to +2.4% |
| Needleman–Wunsch, small | 1.353× | 1.293× | 1.200× to 1.380× | +4.7% | -9.4% to +14.3% |
| SpMV ELLPACK, large | 1.296× | 1.249× | 1.148× to 1.311× | +3.8% | -3.4% to +13.4% |
| Radix Sort, stock | 1.193× | 1.190× | 1.177× to 1.205× | +0.2% | -1.2% to +1.5% |
| SpMV CRS, large | 1.114× | 1.171× | 1.107× to 1.477× | -4.9% | -23.4% to +2.4% |
| MD Grid, stock | 1.102× | 0.999× | 0.979× to 1.123× | +10.3% | -3.4% to +12.8% |
| Backprop, small | 0.988× | 0.985× ✓ | 0.981× to 0.990× | +0.2% | -1.1% to +0.7% |
| Stencil 2D, small | 1.009× | 0.971× | 0.862× to 1.049× | +3.9% | -3.7% to +11.3% |
| Backprop, stock | 0.950× | 0.952× ✓ | 0.949× to 0.953× | -0.2% | -0.4% to +0.1% |
| Backprop, large | 0.949× | 0.949× ✓ | 0.948× to 0.951× | 0.0% | -0.3% to +0.2% |
| Stencil 3D, small | 0.927× | 0.941× ✓ | 0.913× to 0.985× | -1.6% | -4.7% to +4.8% |
| Stencil 3D, large | 0.935× | 0.924× | 0.906× to 1.009× | +1.2% | -7.8% to +5.2% |
| Merge Sort, small | 0.908× | 0.905× ✓ | 0.876× to 0.926× | +0.3% | -2.6% to +4.3% |
| MD Grid, large | 0.900× | 0.905× ✓ | 0.873× to 0.912× | -0.6% | -4.8% to +3.1% |
| MD KNN, large | 0.852× | 0.861× ✓ | 0.845× to 0.882× | -1.0% | -4.5% to +1.5% |
| MD KNN, stock | 0.836× | 0.809× ✓ | 0.783× to 0.837× | +3.2% | -2.0% to +7.3% |
| Stencil 3D, stock | 0.579× | 0.582× ✓ | 0.565× to 0.610× | -0.5% | -5.9% to +6.1% |
| Merge Sort, stock | 0.570× | 0.578× ✓ | 0.568× to 0.589× | -1.3% | -3.2% to +1.4% |
| Needleman–Wunsch, stock | 0.541× | 0.546× ✓ | 0.534× to 0.557× | -0.9% | -3.0% to +1.4% |
| Merge Sort, large | 0.511× | 0.513× ✓ | 0.509× to 0.518× | -0.3% | -1.3% to +0.7% |
| Needleman–Wunsch, large | 0.437× | 0.443× ✓ | 0.435× to 0.449× | -1.2% | -2.3% to +0.2% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.752× | 2.623× | 1.812× to 2.949× | +4.9% | -10.1% to +53.5% |
| Stencil 2D, stock | 2.408× | 2.432× | 2.331× to 2.524× | -1.0% | -3.9% to +2.0% |
| Stencil 2D, small | 2.263× | 2.342× | 2.071× to 2.639× | -3.4% | -10.7% to +3.6% |
| SpMV ELLPACK, large | 1.966× | 1.931× | 1.820× to 2.112× | +1.8% | -8.0% to +10.1% |
| SpMV CRS, small | 1.537× | 1.648× | 1.571× to 1.731× | -6.7% | -10.9% to -2.3% |
| SpMV CRS, large | 1.250× | 1.601× | 1.417× to 1.738× | -21.9% | -31.0% to -6.9% |
| SpMV ELLPACK, small | 1.500× | 1.600× | 1.461× to 1.749× | -6.2% | -10.0% to +6.6% |
| SpMV CRS, stock | 1.347× | 1.558× | 1.385× to 1.750× | -13.6% | -24.4% to +6.8% |
| Stencil 2D, large | 1.525× | 1.532× | 1.510× to 1.576× | -0.4% | -2.7% to +1.4% |
| Radix Sort, small | 1.438× | 1.454× | 1.433× to 1.477× | -1.0% | -2.5% to +1.6% |
| MD Grid, small | 1.475× | 1.395× | 1.361× to 1.569× | +5.7% | -10.5% to +12.8% |
| Needleman–Wunsch, small | 1.385× | 1.376× | 1.339× to 1.427× | +0.7% | -3.5% to +9.6% |
| Radix Sort, large | 1.328× | 1.323× | 1.313× to 1.332× | +0.4% | 0.0% to +1.0% |
| MD KNN, small | 1.254× | 1.276× | 1.216× to 1.344× | -1.8% | -8.9% to +3.7% |
| Radix Sort, stock | 1.222× | 1.222× | 1.210× to 1.240× | 0.0% | -1.6% to +1.3% |
| Stencil 3D, small | 1.218× | 1.218× | 1.128× to 1.316× | 0.0% | -6.1% to +10.9% |
| MD Grid, stock | 1.050× | 1.055× | 1.006× to 1.080× | -0.5% | -6.6% to +5.2% |
| Backprop, small | 0.978× | 0.977× ✓ | 0.966× to 0.980× | +0.1% | -1.3% to +1.0% |
| Backprop, stock | 0.948× | 0.948× ✓ | 0.945× to 0.950× | -0.1% | -0.3% to +0.2% |
| Backprop, large | 0.947× | 0.947× ✓ | 0.945× to 0.949× | 0.0% | -0.2% to +0.3% |
| MD KNN, stock | 0.905× | 0.913× ✓ | 0.867× to 0.963× | -0.9% | -7.8% to +7.1% |
| Stencil 3D, large | 0.894× | 0.912× ✓ | 0.898× to 0.965× | -1.9% | -7.8% to +3.4% |
| MD Grid, large | 0.891× | 0.894× ✓ | 0.883× to 0.899× | -0.3% | -0.7% to +0.3% |
| MD KNN, large | 0.793× | 0.812× ✓ | 0.798× to 0.827× | -2.3% | -4.0% to -0.9% |
| Merge Sort, small | 0.822× | 0.799× ✓ | 0.781× to 0.834× | +3.0% | -2.1% to +6.0% |
| Needleman–Wunsch, stock | 0.592× | 0.585× ✓ | 0.577× to 0.604× | +1.3% | -2.1% to +2.4% |
| Merge Sort, stock | 0.553× | 0.555× ✓ | 0.544× to 0.562× | -0.5% | -2.6% to +2.0% |
| Stencil 3D, stock | 0.507× | 0.505× ✓ | 0.489× to 0.520× | +0.3% | -4.7% to +4.4% |
| Merge Sort, large | 0.503× | 0.504× ✓ | 0.502× to 0.506× | -0.3% | -0.9% to +1.2% |
| Needleman–Wunsch, large | 0.454× | 0.456× ✓ | 0.452× to 0.460× | -0.4% | -1.1% to +0.5% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.710× | 11.319× | 10.400× to 12.339× | +3.5% | -1.5% to +7.7% |
| FFT | 9.290× | 9.387× | 9.276× to 9.618× | -1.0% | -2.1% to -0.1% |
| Viterbi | 8.093× | 8.081× | 8.041× to 8.128× | +0.1% | -0.3% to +0.6% |
| FFT Transpose | 6.623× | 6.548× | 6.463× to 6.655× | +1.1% | -1.5% to +2.5% |
| BFS Queue | 2.676× | 2.684× | 2.611× to 2.780× | -0.3% | -3.5% to +5.1% |
| BFS Bulk | 2.431× | 2.423× | 2.324× to 2.485× | +0.4% | -3.4% to +4.7% |
| GEMM Blocked | 2.223× | 2.209× | 2.176× to 2.235× | +0.6% | -0.5% to +1.7% |
| KMP | 1.757× | 1.753× | 1.699× to 1.772× | +0.2% | -0.2% to +0.6% |
| GEMM Cubic | 0.272× | 0.275× ✓ | 0.272× to 0.278× | -1.1% | -2.3% to 0.0% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 14.339× | 14.489× | 13.192× to 16.112× | -1.0% | -3.4% to +4.8% |
| FFT | 8.990× | 9.000× | 8.917× to 9.108× | -0.1% | -1.3% to +0.8% |
| Viterbi | 8.123× | 8.118× | 8.065× to 8.144× | +0.1% | -0.5% to +0.5% |
| FFT Transpose | 6.427× | 6.406× | 6.330× to 6.531× | +0.3% | -0.8% to +2.0% |
| BFS Queue | 2.794× | 2.879× | 2.707× to 3.028× | -3.0% | -8.7% to +3.3% |
| BFS Bulk | 2.244× | 2.227× | 2.158× to 2.317× | +0.8% | -3.6% to +4.6% |
| GEMM Blocked | 2.117× | 2.138× | 2.098× to 2.174× | -1.0% | -2.2% to +0.4% |
| KMP | 1.737× | 1.741× | 1.705× to 1.768× | -0.2% | -0.7% to +0.2% |
| GEMM Cubic | 0.273× | 0.271× ✓ | 0.268× to 0.273× | +0.8% | -0.6% to +1.6% |
