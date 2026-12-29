# MachSuite matched confidence intervals

Previous compiler `0dbca77db3` and new compiler `36ea9d0303` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.379× → 1.401× | -1.5% | 1/10 | 1.597× → 1.574× | +1.4% | 0/10 |
| Stock | 1.235× → 1.227× | +0.7% | 3/10 | 1.267× → 1.274× | -0.6% | 3/10 |
| Large | 1.148× → 1.148× | 0.0% | 2/10 | 1.225× → 1.217× | +0.7% | 2/10 |
| Optimization | 1.251× → 1.254× | -0.3% | 6/30 | 1.353× → 1.346× | +0.5% | 5/30 |
| Holdout | 3.488× → 3.501× | -0.4% | 1/9 | 3.490× → 3.518× | -0.8% | 1/9 |
| All 39 | 1.585× → 1.590× | -0.3% | 7/39 | 1.684× → 1.681× | +0.2% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| MD Grid, small | 1.900× | 2.100× | 1.912× to 2.195× | -9.5% | -15.7% to +6.8% |
| SpMV CRS, stock | 1.992× | 2.099× | 1.758× to 2.517× | -5.1% | -21.0% to +12.9% |
| Stencil 2D, stock | 1.963× | 1.963× | 1.869× to 2.019× | 0.0% | -2.2% to +2.9% |
| MD KNN, small | 1.602× | 1.623× | 1.549× to 1.697× | -1.3% | -7.3% to +3.2% |
| Radix Sort, small | 1.592× | 1.574× | 1.554× to 1.603× | +1.2% | -0.3% to +2.7% |
| SpMV CRS, small | 1.532× | 1.532× | 1.463× to 1.616× | 0.0% | -5.0% to +6.2% |
| SpMV ELLPACK, small | 1.467× | 1.507× | 1.377× to 1.707× | -2.7% | -7.8% to +3.7% |
| Backprop, large | 1.479× | 1.480× | 1.479× to 1.481× | -0.1% | -0.2% to +0.1% |
| SpMV ELLPACK, stock | 1.483× | 1.450× | 1.389× to 1.625× | +2.3% | -6.9% to +11.5% |
| MD Grid, stock | 1.549× | 1.449× | 1.413× to 1.614× | +6.9% | -7.7% to +13.4% |
| Backprop, small | 1.439× | 1.438× | 1.433× to 1.456× | +0.1% | -1.2% to +1.3% |
| Backprop, stock | 1.425× | 1.426× | 1.424× to 1.429× | 0.0% | -0.3% to +0.2% |
| MD Grid, large | 1.540× | 1.408× | 1.350× to 1.528× | +9.3% | +0.5% to +14.2% |
| Needleman–Wunsch, small | 1.374× | 1.406× | 1.377× to 1.444× | -2.3% | -4.3% to -0.3% |
| Radix Sort, large | 1.399× | 1.398× | 1.387× to 1.407× | +0.1% | -0.8% to +1.0% |
| Stencil 2D, large | 1.314× | 1.316× | 1.284× to 1.361× | -0.1% | -3.2% to +2.2% |
| Stencil 3D, large | 1.309× | 1.290× | 1.272× to 1.324× | +1.4% | -1.7% to +6.9% |
| SpMV ELLPACK, large | 1.223× | 1.277× | 1.232× to 1.342× | -4.2% | -11.0% to +2.9% |
| Radix Sort, stock | 1.252× | 1.246× | 1.234× to 1.263× | +0.5% | -1.1% to +1.1% |
| Merge Sort, small | 1.182× | 1.176× | 1.130× to 1.195× | +0.5% | -3.0% to +5.0% |
| Stencil 2D, small | 1.132× | 1.132× | 1.057× to 1.186× | 0.0% | -4.9% to +7.2% |
| SpMV CRS, large | 1.072× | 1.124× | 1.019× to 1.257× | -4.6% | -14.4% to +7.1% |
| MD KNN, stock | 1.070× | 1.043× | 1.029× to 1.069× | +2.5% | 0.0% to +4.6% |
| MD KNN, large | 1.021× | 1.024× | 1.009× to 1.039× | -0.3% | -2.2% to +1.9% |
| Stencil 3D, small | 0.866× | 0.873× ✓ | 0.826× to 0.918× | -0.8% | -8.5% to +7.3% |
| Merge Sort, stock | 0.836× | 0.831× ✓ | 0.818× to 0.848× | +0.6% | -0.5% to +2.2% |
| Needleman–Wunsch, stock | 0.785× | 0.792× ✓ | 0.781× to 0.806× | -0.9% | -2.4% to +1.2% |
| Merge Sort, large | 0.776× | 0.778× ✓ | 0.774× to 0.780× | -0.2% | -0.8% to +0.6% |
| Stencil 3D, stock | 0.734× | 0.732× ✓ | 0.708× to 0.746× | +0.2% | -2.6% to +4.0% |
| Needleman–Wunsch, large | 0.701× | 0.704× ✓ | 0.691× to 0.711× | -0.4% | -1.6% to +1.2% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.793× | 2.587× | 2.342× to 2.748× | +8.0% | +1.1% to +16.3% |
| Stencil 2D, stock | 2.423× | 2.407× | 2.315× to 2.475× | +0.7% | -2.1% to +3.6% |
| MD Grid, small | 2.036× | 1.933× | 1.864× to 2.160× | +5.3% | -6.3% to +17.2% |
| SpMV CRS, stock | 1.804× | 1.804× | 1.687× to 1.914× | 0.0% | -4.6% to +7.4% |
| Needleman–Wunsch, small | 1.742× | 1.758× | 1.723× to 1.823× | -0.9% | -4.0% to +1.8% |
| SpMV ELLPACK, stock | 1.787× | 1.747× | 1.676× to 1.853× | +2.2% | -3.9% to +5.7% |
| SpMV CRS, small | 1.691× | 1.653× | 1.555× to 1.739× | +2.3% | -9.3% to +7.3% |
| Radix Sort, small | 1.606× | 1.596× | 1.572× to 1.633× | +0.6% | -2.5% to +3.4% |
| SpMV ELLPACK, small | 1.569× | 1.570× | 1.416× to 1.679× | 0.0% | -8.7% to +9.5% |
| Stencil 2D, large | 1.511× | 1.524× | 1.498× to 1.557× | -0.8% | -3.2% to +1.7% |
| SpMV CRS, large | 1.618× | 1.486× | 1.433× to 1.583× | +8.9% | -2.3% to +37.7% |
| MD Grid, stock | 1.390× | 1.485× | 1.379× to 1.569× | -6.4% | -11.6% to +2.5% |
| SpMV ELLPACK, large | 1.383× | 1.463× | 1.378× to 1.578× | -5.5% | -10.7% to +2.4% |
| Backprop, small | 1.435× | 1.434× | 1.431× to 1.451× | +0.1% | -1.4% to +1.2% |
| Backprop, stock | 1.426× | 1.426× | 1.424× to 1.430× | 0.0% | -0.2% to +0.2% |
| MD Grid, large | 1.508× | 1.426× | 1.340× to 1.528× | +5.7% | -8.1% to +12.9% |
| Backprop, large | 1.420× | 1.421× | 1.418× to 1.424× | -0.1% | -0.3% to +0.3% |
| MD KNN, small | 1.385× | 1.408× | 1.354× to 1.469× | -1.6% | -5.4% to +2.3% |
| Radix Sort, large | 1.397× | 1.396× | 1.385× to 1.409× | +0.1% | -1.1% to +1.1% |
| Radix Sort, stock | 1.294× | 1.316× | 1.291× to 1.333× | -1.7% | -3.0% to +0.6% |
| Stencil 3D, large | 1.303× | 1.308× | 1.282× to 1.331× | -0.3% | -1.8% to +1.8% |
| Stencil 3D, small | 1.184× | 1.184× | 1.090× to 1.237× | 0.0% | -6.3% to +7.1% |
| MD KNN, stock | 1.134× | 1.120× | 1.099× to 1.155× | +1.3% | -1.5% to +4.3% |
| Merge Sort, small | 1.087× | 1.075× | 1.051× to 1.123× | +1.1% | -3.5% to +5.1% |
| MD KNN, large | 1.025× | 1.026× | 1.015× to 1.040× | -0.1% | -2.4% to +1.8% |
| Needleman–Wunsch, stock | 0.880× | 0.881× ✓ | 0.871× to 0.893× | -0.2% | -1.6% to +1.2% |
| Merge Sort, stock | 0.801× | 0.802× ✓ | 0.796× to 0.827× | -0.2% | -2.0% to +1.7% |
| Merge Sort, large | 0.767× | 0.770× ✓ | 0.768× to 0.773× | -0.5% | -0.8% to 0.0% |
| Needleman–Wunsch, large | 0.738× | 0.736× ✓ | 0.722× to 0.743× | +0.3% | -0.6% to +1.3% |
| Stencil 3D, stock | 0.664× | 0.674× ✓ | 0.663× to 0.698× | -1.5% | -4.5% to +0.5% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.342× | 9.360× | 9.126× to 9.586× | -0.2% | -1.7% to +2.2% |
| Viterbi | 8.565× | 8.561× | 8.502× to 8.634× | +0.1% | -0.6% to +0.8% |
| AES | 7.869× | 7.949× | 7.389× to 8.717× | -1.0% | -6.4% to +2.0% |
| FFT Transpose | 6.445× | 6.494× | 6.353× to 6.614× | -0.8% | -3.5% to +1.3% |
| BFS Queue | 3.572× | 3.595× | 3.505× to 3.764× | -0.7% | -4.1% to +1.7% |
| BFS Bulk | 2.956× | 3.031× | 2.966× to 3.116× | -2.5% | -5.1% to +0.3% |
| GEMM Blocked | 2.903× | 2.878× | 2.845× to 2.941× | +0.9% | -0.8% to +2.2% |
| KMP | 2.251× | 2.234× | 2.145× to 2.309× | +0.7% | -1.2% to +4.6% |
| GEMM Cubic | 0.273× | 0.273× ✓ | 0.267× to 0.282× | +0.2% | -1.6% to +1.3% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.612× | 9.863× | 8.934× to 10.762× | -2.5% | -5.6% to +4.1% |
| FFT | 9.184× | 9.236× | 9.083× to 9.386× | -0.6% | -2.1% to +0.8% |
| Viterbi | 8.651× | 8.629× | 8.485× to 8.690× | +0.3% | -0.1% to +0.7% |
| FFT Transpose | 6.414× | 6.385× | 6.236× to 6.593× | +0.5% | -2.7% to +2.4% |
| BFS Queue | 3.681× | 3.662× | 3.509× to 3.810× | +0.5% | -4.6% to +4.1% |
| GEMM Blocked | 2.743× | 2.787× | 2.697× to 2.833× | -1.6% | -2.8% to +1.5% |
| BFS Bulk | 2.661× | 2.739× | 2.635× to 2.835× | -2.9% | -5.0% to -0.3% |
| KMP | 2.222× | 2.223× | 2.100× to 2.294× | 0.0% | -2.3% to +2.1% |
| GEMM Cubic | 0.263× | 0.265× ✓ | 0.260× to 0.271× | -0.7% | -1.2% to +1.1% |
