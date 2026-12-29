# MachSuite matched confidence intervals

Previous compiler `2727cca3ee` and new compiler `dd83ff7962` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.268× → 1.245× | +1.8% | 3/10 | 1.359× → 1.375× | -1.2% | 2/10 |
| Stock | 1.072× → 1.067× | +0.5% | 5/10 | 1.089× → 1.085× | +0.3% | 5/10 |
| Large | 0.949× → 0.940× | +1.0% | 4/10 | 1.011× → 0.992× | +1.9% | 5/10 |
| Optimization | 1.089× → 1.077× | +1.1% | 12/30 | 1.143× → 1.140× | +0.3% | 12/30 |
| Holdout | 3.268× → 3.264× | +0.1% | 1/9 | 3.298× → 3.324× | -0.8% | 1/9 |
| All 39 | 1.403× → 1.391× | +0.9% | 13/39 | 1.460× → 1.459× | +0.1% | 13/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.521× | 2.687× | 2.135× to 2.936× | -6.2% | -24.3% to +25.9% |
| Stencil 2D, stock | 2.013× | 2.037× | 1.965× to 2.121× | -1.2% | -4.6% to +1.5% |
| SpMV CRS, stock | 1.568× | 1.621× | 1.396× to 1.874× | -3.3% | -16.6% to +7.5% |
| SpMV ELLPACK, small | 1.587× | 1.587× | 1.487× to 1.736× | 0.0% | -10.6% to +5.2% |
| MD Grid, small | 1.640× | 1.569× | 1.480× to 1.640× | +4.5% | -2.6% to +19.9% |
| SpMV CRS, small | 1.566× | 1.565× | 1.471× to 1.735× | 0.0% | -8.3% to +5.6% |
| MD KNN, small | 1.567× | 1.524× | 1.444× to 1.584× | +2.8% | -1.4% to +9.4% |
| Radix Sort, small | 1.473× | 1.473× | 1.453× to 1.503× | 0.0% | -2.0% to +2.9% |
| Stencil 2D, large | 1.334× | 1.336× | 1.295× to 1.405× | -0.1% | -4.7% to +4.0% |
| Radix Sort, large | 1.301× | 1.313× | 1.282× to 1.335× | -0.8% | -3.5% to +1.8% |
| SpMV ELLPACK, large | 1.251× | 1.284× | 1.232× to 1.369× | -2.5% | -9.9% to +2.1% |
| Needleman–Wunsch, small | 1.364× | 1.231× | 1.148× to 1.397× | +10.8% | -2.9% to +18.2% |
| Radix Sort, stock | 1.188× | 1.188× | 1.173× to 1.207× | 0.0% | -1.8% to +1.1% |
| MD Grid, stock | 1.290× | 1.134× | 1.087× to 1.260× | +13.8% | +1.4% to +18.7% |
| SpMV CRS, large | 1.241× | 1.132× | 1.064× to 1.245× | +9.6% | -7.3% to +35.3% |
| MD Grid, large | 1.104× | 1.052× | 1.043× to 1.059× | +4.9% | +4.2% to +5.7% |
| Stencil 3D, large | 1.010× | 1.011× | 0.980× to 1.093× | -0.1% | -8.3% to +5.0% |
| Backprop, small | 0.987× | 0.986× ✓ | 0.975× to 0.990× | +0.1% | -0.4% to +1.2% |
| Stencil 2D, small | 1.009× | 0.973× | 0.901× to 1.058× | +3.7% | -3.7% to +12.7% |
| Merge Sort, small | 0.950× | 0.959× ✓ | 0.930× to 0.991× | -0.9% | -6.0% to +4.9% |
| Backprop, large | 0.950× | 0.950× ✓ | 0.948× to 0.951× | 0.0% | -0.2% to +0.2% |
| Backprop, stock | 0.951× | 0.950× ✓ | 0.948× to 0.954× | +0.1% | -0.3% to +0.4% |
| Stencil 3D, small | 0.884× | 0.906× ✓ | 0.841× to 0.970× | -2.4% | -10.1% to +8.7% |
| MD KNN, large | 0.859× | 0.870× ✓ | 0.854× to 0.874× | -1.2% | -3.5% to +1.0% |
| MD KNN, stock | 0.811× | 0.809× ✓ | 0.773× to 0.827× | +0.3% | -4.0% to +4.8% |
| Merge Sort, stock | 0.630× | 0.636× ✓ | 0.622× to 0.651× | -0.9% | -3.8% to +1.5% |
| Stencil 3D, stock | 0.607× | 0.593× ✓ | 0.574× to 0.616× | +2.4% | -2.6% to +7.6% |
| Needleman–Wunsch, stock | 0.558× | 0.553× ✓ | 0.542× to 0.558× | +0.9% | -1.1% to +3.4% |
| Merge Sort, large | 0.550× | 0.551× ✓ | 0.546× to 0.553× | -0.1% | -0.5% to +0.7% |
| Needleman–Wunsch, large | 0.441× | 0.438× ✓ | 0.434× to 0.445× | +0.7% | -0.3% to +1.6% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.500× | 2.596× | 1.750× to 2.923× | -3.7% | -38.8% to +43.2% |
| Stencil 2D, stock | 2.456× | 2.415× | 2.307× to 2.470× | +1.7% | -0.7% to +6.5% |
| Stencil 2D, small | 2.100× | 2.175× | 1.957× to 2.341× | -3.4% | -8.9% to +8.3% |
| SpMV ELLPACK, large | 2.135× | 1.936× | 1.810× to 2.071× | +10.3% | +2.6% to +18.6% |
| MD Grid, small | 1.626× | 1.730× | 1.663× to 1.762× | -6.0% | -17.0% to -0.6% |
| SpMV CRS, small | 1.702× | 1.562× | 1.464× to 1.643× | +9.0% | 0.0% to +16.3% |
| Stencil 2D, large | 1.512× | 1.544× | 1.517× to 1.595× | -2.0% | -5.1% to -0.3% |
| SpMV ELLPACK, small | 1.500× | 1.534× | 1.415× to 1.679× | -2.2% | -9.6% to +6.9% |
| Radix Sort, small | 1.445× | 1.456× | 1.427× to 1.476× | -0.8% | -2.3% to +3.0% |
| Needleman–Wunsch, small | 1.456× | 1.444× | 1.392× to 1.518× | +0.8% | -6.2% to +7.9% |
| SpMV CRS, stock | 1.408× | 1.417× | 1.250× to 1.611× | -0.6% | -17.7% to +22.4% |
| Radix Sort, large | 1.323× | 1.328× | 1.317× to 1.345× | -0.4% | -1.4% to +1.1% |
| MD KNN, small | 1.247× | 1.277× | 1.239× to 1.354× | -2.3% | -8.5% to +2.3% |
| SpMV CRS, large | 1.367× | 1.272× | 1.135× to 1.373× | +7.5% | -2.5% to +22.5% |
| MD Grid, stock | 1.259× | 1.242× | 1.205× to 1.257× | +1.4% | -11.8% to +5.2% |
| Radix Sort, stock | 1.233× | 1.223× | 1.205× to 1.236× | +0.9% | -0.7% to +2.2% |
| Stencil 3D, small | 1.090× | 1.154× | 1.075× to 1.200× | -5.6% | -11.1% to +5.7% |
| MD Grid, large | 1.091× | 1.043× | 1.017× to 1.049× | +4.6% | +3.7% to +7.4% |
| Backprop, small | 0.980× | 0.979× ✓ | 0.973× to 0.986× | +0.1% | -1.7% to +0.7% |
| Backprop, large | 0.949× | 0.948× ✓ | 0.945× to 0.950× | +0.1% | -0.2% to +0.4% |
| Backprop, stock | 0.946× | 0.945× ✓ | 0.941× to 0.948× | +0.1% | -0.2% to +0.3% |
| Stencil 3D, large | 0.918× | 0.936× ✓ | 0.902× to 0.970× | -2.0% | -5.8% to 0.0% |
| MD KNN, stock | 0.978× | 0.927× ✓ | 0.874× to 0.980× | +5.5% | -1.7% to +12.7% |
| Merge Sort, small | 0.880× | 0.886× ✓ | 0.852× to 0.924× | -0.7% | -3.9% to +4.4% |
| MD KNN, large | 0.804× | 0.796× ✓ | 0.786× to 0.822× | +1.0% | -2.0% to +2.5% |
| Merge Sort, stock | 0.615× | 0.600× ✓ | 0.591× to 0.611× | +2.5% | -0.6% to +5.1% |
| Needleman–Wunsch, stock | 0.589× | 0.592× ✓ | 0.583× to 0.606× | -0.4% | -3.0% to +1.4% |
| Merge Sort, large | 0.544× | 0.541× ✓ | 0.539× to 0.546× | +0.6% | -0.4% to +1.7% |
| Stencil 3D, stock | 0.520× | 0.539× ✓ | 0.518× to 0.554× | -3.7% | -6.7% to +0.6% |
| Needleman–Wunsch, large | 0.459× | 0.459× ✓ | 0.452× to 0.465× | 0.0% | -0.9% to +1.5% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 12.108× | 12.185× | 11.007× to 12.376× | -0.6% | -3.7% to +3.8% |
| FFT | 9.261× | 9.308× | 9.209× to 9.513× | -0.5% | -1.5% to +0.5% |
| Viterbi | 8.139× | 8.140× | 8.120× to 8.164× | 0.0% | -0.3% to +0.2% |
| FFT Transpose | 6.582× | 6.547× | 6.400× to 6.711× | +0.5% | -1.5% to +2.0% |
| BFS Queue | 2.800× | 2.727× | 2.635× to 2.819× | +2.7% | -1.1% to +9.2% |
| BFS Bulk | 2.377× | 2.377× | 2.339× to 2.419× | 0.0% | -1.8% to +2.2% |
| GEMM Blocked | 2.226× | 2.244× | 2.214× to 2.266× | -0.8% | -1.5% to +0.7% |
| KMP | 1.751× | 1.756× | 1.679× to 1.784× | -0.3% | -0.8% to +0.4% |
| GEMM Cubic | 0.273× | 0.273× ✓ | 0.271× to 0.277× | +0.1% | -1.5% to +0.9% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.555× | 16.109× | 15.443× to 16.749× | -3.4% | -5.5% to 0.0% |
| FFT | 8.997× | 9.027× | 8.907× to 9.212× | -0.3% | -1.1% to +0.6% |
| Viterbi | 8.168× | 8.163× | 8.121× to 8.195× | +0.1% | -0.2% to +0.3% |
| FFT Transpose | 6.455× | 6.402× | 6.319× to 6.509× | +0.8% | -0.8% to +2.9% |
| BFS Queue | 2.830× | 3.028× | 2.825× to 3.188× | -6.5% | -11.8% to +1.9% |
| BFS Bulk | 2.289× | 2.228× | 2.144× to 2.359× | +2.8% | -3.4% to +5.8% |
| GEMM Blocked | 2.124× | 2.132× | 2.101× to 2.156× | -0.4% | -0.8% to +0.5% |
| KMP | 1.695× | 1.694× | 1.199× to 1.767× | +0.1% | -0.2% to +0.3% |
| GEMM Cubic | 0.268× | 0.267× ✓ | 0.265× to 0.272× | +0.3% | -1.4% to +1.4% |
