# MachSuite matched confidence intervals

Previous compiler `5b8044f263` and new compiler `2727cca3ee` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.255× → 1.271× | -1.2% | 2/10 | 1.347× → 1.333× | +1.0% | 2/10 |
| Stock | 1.072× → 1.082× | -0.9% | 5/10 | 1.093× → 1.074× | +1.8% | 5/10 |
| Large | 0.954× → 0.940× | +1.4% | 4/10 | 1.026× → 1.012× | +1.4% | 5/10 |
| Optimization | 1.087× → 1.089× | -0.2% | 11/30 | 1.147× → 1.132× | +1.4% | 12/30 |
| Holdout | 3.286× → 3.285× | 0.0% | 1/9 | 3.290× → 3.287× | +0.1% | 1/9 |
| All 39 | 1.403× → 1.405× | -0.2% | 12/39 | 1.463× → 1.447× | +1.1% | 13/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.234× | 2.692× | 2.144× to 2.936× | -17.0% | -25.7% to +17.3% |
| Stencil 2D, stock | 2.080× | 2.062× | 1.930× to 2.153× | +0.9% | -2.9% to +3.4% |
| SpMV CRS, stock | 1.661× | 1.782× | 1.597× to 1.944× | -6.8% | -14.3% to +4.9% |
| MD Grid, small | 1.639× | 1.689× | 1.539× to 1.806× | -2.9% | -9.7% to +9.7% |
| SpMV ELLPACK, small | 1.590× | 1.590× | 1.481× to 1.745× | 0.0% | -8.4% to +7.9% |
| Radix Sort, small | 1.485× | 1.503× | 1.469× to 1.522× | -1.2% | -2.6% to +1.4% |
| MD KNN, small | 1.493× | 1.493× | 1.447× to 1.557× | 0.0% | -4.8% to +4.9% |
| SpMV CRS, small | 1.459× | 1.417× | 1.352× to 1.592× | +2.9% | -4.6% to +9.8% |
| Radix Sort, large | 1.294× | 1.317× | 1.290× to 1.326× | -1.8% | -3.2% to +0.5% |
| SpMV ELLPACK, large | 1.247× | 1.306× | 1.221× to 1.373× | -4.5% | -10.8% to +6.4% |
| Needleman–Wunsch, small | 1.186× | 1.296× | 1.193× to 1.380× | -8.5% | -15.1% to +7.9% |
| Stencil 2D, large | 1.303× | 1.286× | 1.267× to 1.323× | +1.3% | -2.1% to +3.5% |
| MD Grid, stock | 1.189× | 1.203× | 1.117× to 1.276× | -1.2% | -11.5% to +11.5% |
| Radix Sort, stock | 1.177× | 1.178× | 1.166× to 1.195× | -0.1% | -1.8% to +1.8% |
| SpMV CRS, large | 1.152× | 1.166× | 1.084× to 1.437× | -1.2% | -20.7% to +11.7% |
| Stencil 2D, small | 1.067× | 1.105× | 1.009× to 1.147× | -3.4% | -6.9% to +3.7% |
| MD Grid, large | 1.087× | 1.090× | 0.985× to 1.099× | -0.3% | -10.2% to +9.6% |
| Merge Sort, small | 1.053× | 0.991× | 0.953× to 1.035× | +6.2% | +2.0% to +11.1% |
| Stencil 3D, large | 0.966× | 0.986× | 0.956× to 1.020× | -2.0% | -4.8% to +1.8% |
| Backprop, small | 0.983× | 0.985× ✓ | 0.976× to 0.990× | -0.3% | -1.5% to +0.9% |
| Backprop, stock | 0.949× | 0.950× ✓ | 0.949× to 0.952× | -0.2% | -0.3% to +0.1% |
| Backprop, large | 0.949× | 0.950× ✓ | 0.947× to 0.951× | -0.1% | -0.3% to +0.3% |
| Stencil 3D, small | 0.881× | 0.918× ✓ | 0.861× to 0.969× | -4.0% | -10.6% to +2.5% |
| MD KNN, large | 0.845× | 0.853× ✓ | 0.839× to 0.872× | -1.0% | -3.6% to +1.8% |
| MD KNN, stock | 0.833× | 0.802× ✓ | 0.786× to 0.827× | +3.9% | -0.3% to +7.0% |
| Merge Sort, stock | 0.734× | 0.619× ✓ | 0.610× to 0.632× | +18.5% | +15.4% to +21.0% |
| Stencil 3D, stock | 0.590× | 0.617× ✓ | 0.585× to 0.635× | -4.4% | -8.1% to +2.2% |
| Merge Sort, large | 0.694× | 0.548× ✓ | 0.545× to 0.551× | +26.7% | +25.9% to +27.5% |
| Needleman–Wunsch, stock | 0.544× | 0.538× ✓ | 0.534× to 0.552× | +1.0% | -1.6% to +3.3% |
| Needleman–Wunsch, large | 0.439× | 0.438× ✓ | 0.434× to 0.447× | +0.2% | -1.6% to +1.3% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.466× | 2.476× | 1.775× to 2.979× | -0.4% | -33.1% to +53.6% |
| Stencil 2D, stock | 2.500× | 2.475× | 2.385× to 2.550× | +1.0% | -3.9% to +5.1% |
| Stencil 2D, small | 2.333× | 2.277× | 1.952× to 2.409× | +2.5% | -3.4% to +9.0% |
| SpMV ELLPACK, large | 2.077× | 2.030× | 1.846× to 2.158× | +2.3% | -4.6% to +13.2% |
| Stencil 2D, large | 1.528× | 1.525× | 1.513× to 1.554× | +0.1% | -2.1% to +1.4% |
| MD Grid, small | 1.438× | 1.466× | 1.412× to 1.645× | -1.9% | -12.6% to +14.1% |
| SpMV ELLPACK, small | 1.500× | 1.449× | 1.400× to 1.607× | +3.6% | -6.5% to +7.3% |
| SpMV CRS, small | 1.466× | 1.449× | 1.345× to 1.554× | +1.2% | -5.8% to +12.5% |
| Radix Sort, small | 1.461× | 1.443× | 1.424× to 1.480× | +1.3% | -2.6% to +3.3% |
| SpMV CRS, stock | 1.432× | 1.431× | 1.264× to 1.663× | 0.0% | -14.3% to +24.3% |
| SpMV CRS, large | 1.257× | 1.426× | 1.247× to 1.565× | -11.9% | -19.0% to +5.2% |
| Needleman–Wunsch, small | 1.410× | 1.419× | 1.373× to 1.495× | -0.6% | -6.1% to +6.3% |
| Radix Sort, large | 1.315× | 1.321× | 1.313× to 1.330× | -0.4% | -0.9% to +0.2% |
| MD KNN, small | 1.284× | 1.254× | 1.199× to 1.303× | +2.4% | -3.5% to +10.4% |
| Radix Sort, stock | 1.221× | 1.222× | 1.211× to 1.231× | -0.1% | -1.0% to +1.2% |
| MD Grid, stock | 1.165× | 1.210× | 1.048× to 1.242× | -3.8% | -16.3% to +13.0% |
| Stencil 3D, small | 1.077× | 1.141× | 1.027× to 1.243× | -5.6% | -16.5% to +8.9% |
| MD Grid, large | 1.093× | 1.095× | 1.010× to 1.101× | -0.2% | -10.9% to +5.0% |
| Backprop, small | 0.975× | 0.974× ✓ | 0.967× to 0.977× | +0.1% | -1.3% to +0.8% |
| Backprop, stock | 0.947× | 0.948× ✓ | 0.946× to 0.950× | -0.1% | -0.6% to +0.1% |
| Backprop, large | 0.947× | 0.947× ✓ | 0.945× to 0.948× | 0.0% | -0.1% to +0.2% |
| Stencil 3D, large | 0.958× | 0.933× ✓ | 0.910× to 0.949× | +2.7% | 0.0% to +5.3% |
| MD KNN, stock | 0.921× | 0.907× ✓ | 0.870× to 0.952× | +1.6% | -8.0% to +8.7% |
| Merge Sort, small | 0.959× | 0.888× ✓ | 0.853× to 0.911× | +8.0% | +3.6% to +13.4% |
| MD KNN, large | 0.794× | 0.807× ✓ | 0.795× to 0.818× | -1.6% | -4.1% to +0.5% |
| Merge Sort, stock | 0.712× | 0.596× ✓ | 0.583× to 0.609× | +19.5% | +17.0% to +22.1% |
| Needleman–Wunsch, stock | 0.591× | 0.587× ✓ | 0.579× to 0.595× | +0.8% | -1.1% to +3.0% |
| Merge Sort, large | 0.687× | 0.541× ✓ | 0.537× to 0.545× | +27.0% | +26.1% to +28.3% |
| Stencil 3D, stock | 0.530× | 0.526× ✓ | 0.505× to 0.545× | +0.6% | -3.1% to +4.7% |
| Needleman–Wunsch, large | 0.455× | 0.458× ✓ | 0.454× to 0.462× | -0.5% | -1.3% to -0.1% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 12.245× | 12.246× | 11.220× to 13.417× | 0.0% | -3.4% to +3.6% |
| FFT | 9.350× | 9.333× | 9.109× to 9.553× | +0.2% | -1.0% to +1.1% |
| Viterbi | 8.116× | 8.087× | 8.037× to 8.136× | +0.4% | -0.2% to +0.7% |
| FFT Transpose | 6.854× | 6.920× | 6.804× to 7.039× | -1.0% | -2.9% to +0.7% |
| BFS Queue | 2.747× | 2.751× | 2.646× to 2.875× | -0.2% | -4.4% to +4.7% |
| BFS Bulk | 2.378× | 2.365× | 2.277× to 2.430× | +0.5% | -3.3% to +3.4% |
| GEMM Blocked | 2.230× | 2.243× | 2.226× to 2.271× | -0.6% | -1.2% to +0.3% |
| KMP | 1.764× | 1.759× | 1.736× to 1.773× | +0.2% | -0.2% to +0.6% |
| GEMM Cubic | 0.273× | 0.271× ✓ | 0.270× to 0.275× | +0.6% | -0.3% to +1.6% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 14.305× | 14.205× | 13.191× to 16.055× | +0.7% | -2.4% to +3.6% |
| FFT | 9.222× | 9.236× | 8.937× to 9.323× | -0.1% | -1.1% to +0.7% |
| Viterbi | 8.155× | 8.138× | 8.097× to 8.173× | +0.2% | -0.1% to +0.7% |
| FFT Transpose | 6.800× | 6.803× | 6.642× to 6.905× | 0.0% | -1.4% to +2.8% |
| BFS Queue | 2.807× | 2.922× | 2.787× to 3.070× | -3.9% | -8.8% to +1.6% |
| BFS Bulk | 2.203× | 2.144× | 2.065× to 2.279× | +2.8% | -3.4% to +6.3% |
| GEMM Blocked | 2.138× | 2.135× | 2.103× to 2.160× | +0.1% | -0.7% to +0.8% |
| KMP | 1.742× | 1.743× | 1.489× to 1.764× | -0.1% | -0.4% to +0.3% |
| GEMM Cubic | 0.268× | 0.265× ✓ | 0.263× to 0.267× | +1.2% | 0.0% to +2.7% |
