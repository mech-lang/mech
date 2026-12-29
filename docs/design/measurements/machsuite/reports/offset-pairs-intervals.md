# MachSuite matched confidence intervals

Previous compiler `41b8dd4756` and new compiler `7916521099` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.383× → 1.378× | +0.3% | 1/10 | 1.541× → 1.562× | -1.4% | 0/10 |
| Stock | 1.230× → 1.234× | -0.3% | 3/10 | 1.283× → 1.288× | -0.4% | 3/10 |
| Large | 1.208× → 1.169× | +3.3% | 2/10 | 1.251× → 1.220× | +2.5% | 2/10 |
| Optimization | 1.271× → 1.257× | +1.1% | 6/30 | 1.352× → 1.349× | +0.3% | 5/30 |
| Holdout | 3.541× → 3.576× | -1.0% | 1/9 | 3.543× → 3.541× | +0.1% | 1/9 |
| All 39 | 1.610× → 1.600× | +0.6% | 7/39 | 1.689× → 1.686× | +0.2% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.106× | 2.112× | 2.060× to 2.203× | -0.3% | -2.7% to +2.7% |
| MD Grid, small | 1.892× | 1.833× | 1.807× to 1.931× | +3.2% | -3.4% to +8.9% |
| SpMV CRS, stock | 1.800× | 1.792× | 1.678× to 1.950× | +0.5% | -8.0% to +6.9% |
| SpMV CRS, small | 1.609× | 1.609× | 1.416× to 1.661× | 0.0% | -8.6% to +14.9% |
| MD Grid, stock | 1.466× | 1.605× | 1.481× to 1.670× | -8.6% | -12.7% to +2.5% |
| MD KNN, small | 1.671× | 1.601× | 1.549× to 1.656× | +4.4% | -0.9% to +8.9% |
| Radix Sort, small | 1.582× | 1.577× | 1.554× to 1.612× | +0.3% | -1.5% to +1.8% |
| SpMV ELLPACK, small | 1.564× | 1.550× | 1.421× to 1.642× | +0.9% | -3.7% to +9.3% |
| MD Grid, large | 1.508× | 1.522× | 1.433× to 1.540× | -0.9% | -6.8% to +4.5% |
| Backprop, large | 1.481× | 1.482× | 1.480× to 1.484× | 0.0% | -0.2% to +0.1% |
| Backprop, small | 1.436× | 1.446× | 1.436× to 1.458× | -0.7% | -1.5% to +0.1% |
| Backprop, stock | 1.427× | 1.427× | 1.423× to 1.429× | 0.0% | -0.2% to +0.4% |
| Needleman–Wunsch, small | 1.396× | 1.415× | 1.391× to 1.446× | -1.3% | -3.7% to +0.7% |
| Radix Sort, large | 1.398× | 1.395× | 1.384× to 1.409× | +0.2% | -1.2% to +1.1% |
| SpMV ELLPACK, stock | 1.471× | 1.395× | 1.323× to 1.500× | +5.4% | -2.3% to +11.2% |
| Stencil 2D, large | 1.359× | 1.365× | 1.347× to 1.396× | -0.5% | -1.6% to +1.1% |
| Stencil 3D, large | 1.309× | 1.299× | 1.269× to 1.321× | +0.8% | -1.3% to +3.4% |
| Radix Sort, stock | 1.276× | 1.274× | 1.253× to 1.290× | +0.2% | -1.6% to +0.9% |
| SpMV ELLPACK, large | 1.207× | 1.212× | 1.154× to 1.315× | -0.4% | -10.3% to +8.2% |
| Merge Sort, small | 1.168× | 1.165× | 1.141× to 1.193× | +0.2% | -2.7% to +5.1% |
| SpMV CRS, large | 1.628× | 1.150× | 1.098× to 1.238× | +41.6% | +9.5% to +52.5% |
| MD KNN, large | 1.111× | 1.126× | 1.108× to 1.140× | -1.3% | -2.9% to +1.6% |
| MD KNN, stock | 1.131× | 1.119× | 1.089× to 1.151× | +1.1% | -1.2% to +4.9% |
| Stencil 2D, small | 1.053× | 1.044× | 0.944× to 1.133× | +0.8% | -6.6% to +7.6% |
| Stencil 3D, small | 0.822× | 0.859× ✓ | 0.822× to 0.901× | -4.3% | -8.6% to +3.4% |
| Merge Sort, stock | 0.828× | 0.827× ✓ | 0.811× to 0.839× | +0.1% | -1.6% to +2.1% |
| Needleman–Wunsch, stock | 0.789× | 0.795× ✓ | 0.785× to 0.805× | -0.8% | -2.7% to +0.6% |
| Merge Sort, large | 0.776× | 0.776× ✓ | 0.773× to 0.781× | +0.1% | -0.6% to +0.5% |
| Stencil 3D, stock | 0.724× | 0.721× ✓ | 0.707× to 0.741× | +0.4% | -2.5% to +3.2% |
| Needleman–Wunsch, large | 0.702× | 0.702× ✓ | 0.696× to 0.708× | 0.0% | -0.6% to +0.8% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.444× | 2.583× | 2.308× to 2.777× | -5.4% | -13.1% to 0.0% |
| Stencil 2D, stock | 2.524× | 2.475× | 2.412× to 2.567× | +2.0% | -1.3% to +5.0% |
| MD Grid, small | 1.950× | 1.892× | 1.843× to 1.989× | +3.1% | -3.2% to +18.8% |
| Needleman–Wunsch, small | 1.760× | 1.794× | 1.751× to 1.869× | -1.9% | -5.6% to +5.2% |
| SpMV ELLPACK, stock | 1.837× | 1.750× | 1.646× to 1.875× | +5.0% | -0.5% to +9.2% |
| SpMV CRS, stock | 1.702× | 1.741× | 1.635× to 1.921× | -2.2% | -13.0% to +3.5% |
| Stencil 2D, large | 1.632× | 1.626× | 1.588× to 1.680× | +0.4% | -2.0% to +2.5% |
| Radix Sort, small | 1.582× | 1.611× | 1.573× to 1.630× | -1.8% | -4.0% to +2.3% |
| SpMV CRS, small | 1.587× | 1.552× | 1.448× to 1.751× | +2.2% | -8.3% to +11.9% |
| SpMV ELLPACK, small | 1.434× | 1.533× | 1.419× to 1.622× | -6.5% | -13.0% to +2.3% |
| MD Grid, stock | 1.386× | 1.480× | 1.400× to 1.594× | -6.4% | -13.0% to -0.3% |
| MD KNN, small | 1.444× | 1.474× | 1.426× to 1.539× | -2.0% | -5.5% to +3.1% |
| SpMV CRS, large | 1.681× | 1.438× | 1.371× to 1.725× | +16.9% | +1.6% to +33.8% |
| Backprop, small | 1.432× | 1.437× | 1.431× to 1.445× | -0.3% | -0.8% to +0.7% |
| Backprop, stock | 1.429× | 1.425× | 1.423× to 1.428× | +0.3% | 0.0% to +0.4% |
| SpMV ELLPACK, large | 1.434× | 1.423× | 1.343× to 1.494× | +0.8% | -6.3% to +14.6% |
| Backprop, large | 1.421× | 1.420× | 1.418× to 1.422× | 0.0% | -0.1% to +0.2% |
| MD Grid, large | 1.515× | 1.394× | 1.329× to 1.509× | +8.7% | -9.5% to +14.2% |
| Radix Sort, large | 1.392× | 1.390× | 1.380× to 1.404× | +0.1% | -0.9% to +1.1% |
| Radix Sort, stock | 1.298× | 1.299× | 1.291× to 1.307× | -0.1% | -0.7% to +1.3% |
| Stencil 3D, large | 1.283× | 1.284× | 1.269× to 1.305× | -0.1% | -1.8% to +0.9% |
| MD KNN, stock | 1.215× | 1.218× | 1.194× to 1.250× | -0.2% | -2.5% to +1.8% |
| Stencil 3D, small | 1.115× | 1.128× | 1.052× to 1.179× | -1.1% | -8.9% to +4.7% |
| MD KNN, large | 1.103× | 1.109× | 1.086× to 1.140× | -0.5% | -3.0% to +2.4% |
| Merge Sort, small | 1.083× | 1.080× | 1.059× to 1.112× | +0.3% | -2.7% to +2.5% |
| Needleman–Wunsch, stock | 0.898× | 0.896× ✓ | 0.887× to 0.910× | +0.3% | -1.4% to +1.2% |
| Merge Sort, stock | 0.808× | 0.810× ✓ | 0.797× to 0.827× | -0.3% | -1.6% to +2.3% |
| Merge Sort, large | 0.772× | 0.768× ✓ | 0.767× to 0.773× | +0.4% | -0.4% to +0.7% |
| Needleman–Wunsch, large | 0.729× | 0.729× ✓ | 0.725× to 0.735× | 0.0% | -0.6% to +0.5% |
| Stencil 3D, stock | 0.678× | 0.688× ✓ | 0.675× to 0.700× | -1.5% | -4.6% to +1.5% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.343× | 9.272× | 9.103× to 9.553× | +0.8% | -1.5% to +3.1% |
| Viterbi | 8.546× | 8.584× | 8.460× to 8.752× | -0.4% | -1.5% to +0.1% |
| AES | 8.083× | 8.167× | 7.532× to 8.755× | -1.0% | -4.0% to +2.8% |
| FFT Transpose | 6.827× | 6.857× | 6.672× to 7.000× | -0.4% | -2.5% to +2.3% |
| BFS Queue | 3.681× | 3.814× | 3.667× to 3.985× | -3.5% | -7.5% to +2.1% |
| BFS Bulk | 3.027× | 3.113× | 3.000× to 3.202× | -2.7% | -5.7% to +1.2% |
| GEMM Blocked | 2.899× | 2.906× | 2.859× to 2.976× | -0.2% | -2.1% to +1.5% |
| KMP | 2.239× | 2.241× | 2.171× to 2.293× | -0.1% | -3.0% to +2.1% |
| GEMM Cubic | 0.275× | 0.277× ✓ | 0.273× to 0.280× | -0.8% | -1.4% to +2.0% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.747× | 9.747× | 8.867× to 10.716× | 0.0% | -1.8% to +2.6% |
| FFT | 9.397× | 9.309× | 9.070× to 9.460× | +1.0% | -0.5% to +2.2% |
| Viterbi | 8.571× | 8.573× | 8.502× to 8.633× | 0.0% | -0.6% to +0.7% |
| FFT Transpose | 6.677× | 6.609× | 6.467× to 6.827× | +1.0% | -2.3% to +3.9% |
| BFS Queue | 3.638× | 3.648× | 3.523× to 3.751× | -0.3% | -2.5% to +3.5% |
| GEMM Blocked | 2.772× | 2.781× | 2.722× to 2.843× | -0.3% | -2.1% to +2.8% |
| BFS Bulk | 2.747× | 2.778× | 2.692× to 2.901× | -1.1% | -5.6% to +3.7% |
| KMP | 2.250× | 2.219× | 2.174× to 2.291× | +1.4% | -1.9% to +2.7% |
| GEMM Cubic | 0.269× | 0.273× ✓ | 0.264× to 0.277× | -1.2% | -2.9% to +0.6% |
