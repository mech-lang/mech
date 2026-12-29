# MachSuite matched confidence intervals

Previous compiler `7916521099` and new compiler `373fe61225` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.395× → 1.411× | -1.2% | 1/10 | 1.565× → 1.555× | +0.6% | 0/10 |
| Stock | 1.252× → 1.237× | +1.2% | 3/10 | 1.302× → 1.297× | +0.4% | 3/10 |
| Large | 1.163× → 1.160× | +0.3% | 2/10 | 1.238× → 1.227× | +0.9% | 2/10 |
| Optimization | 1.267× → 1.265× | +0.1% | 6/30 | 1.361× → 1.353× | +0.6% | 5/30 |
| Holdout | 3.553× → 3.547× | +0.2% | 1/9 | 3.560× → 3.538× | +0.6% | 1/9 |
| All 39 | 1.607× → 1.605× | +0.1% | 7/39 | 1.699× → 1.689× | +0.6% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.108× | 2.101× | 1.988× to 2.209× | +0.3% | -2.6% to +3.3% |
| MD Grid, small | 1.880× | 1.994× | 1.826× to 2.218× | -5.7% | -15.7% to +6.5% |
| SpMV CRS, stock | 2.093× | 1.992× | 1.819× to 2.295× | +5.1% | -17.7% to +25.4% |
| SpMV CRS, small | 1.576× | 1.653× | 1.569× to 1.843× | -4.6% | -13.5% to +3.9% |
| Radix Sort, small | 1.601× | 1.596× | 1.555× to 1.642× | +0.3% | -2.6% to +2.9% |
| SpMV ELLPACK, small | 1.583× | 1.569× | 1.398× to 1.656× | +0.9% | -4.3% to +13.7% |
| MD KNN, small | 1.591× | 1.535× | 1.467× to 1.662× | +3.6% | -4.7% to +9.4% |
| MD Grid, stock | 1.520× | 1.494× | 1.446× to 1.614× | +1.8% | -7.0% to +9.0% |
| Backprop, large | 1.479× | 1.481× | 1.480× to 1.483× | -0.2% | -0.3% to +0.1% |
| Backprop, small | 1.437× | 1.442× | 1.432× to 1.453× | -0.4% | -1.2% to +0.7% |
| Needleman–Wunsch, small | 1.418× | 1.434× | 1.408× to 1.462× | -1.1% | -3.6% to +1.3% |
| Backprop, stock | 1.427× | 1.426× | 1.423× to 1.429× | +0.1% | -0.1% to +0.2% |
| SpMV ELLPACK, stock | 1.446× | 1.395× | 1.310× to 1.563× | +3.6% | -5.1% to +8.0% |
| MD Grid, large | 1.436× | 1.391× | 1.347× to 1.451× | +3.2% | -6.1% to +12.6% |
| Radix Sort, large | 1.391× | 1.381× | 1.374× to 1.393× | +0.8% | -0.4% to +1.4% |
| Stencil 2D, large | 1.385× | 1.378× | 1.349× to 1.404× | +0.5% | -2.1% to +1.8% |
| Stencil 3D, large | 1.301× | 1.337× | 1.301× to 1.411× | -2.7% | -8.0% to +0.8% |
| Radix Sort, stock | 1.264× | 1.274× | 1.249× to 1.294× | -0.8% | -2.0% to +0.4% |
| SpMV ELLPACK, large | 1.220× | 1.251× | 1.146× to 1.327× | -2.5% | -9.8% to +13.3% |
| SpMV CRS, large | 1.123× | 1.197× | 1.104× to 1.267× | -6.2% | -13.5% to +3.9% |
| Merge Sort, small | 1.196× | 1.176× | 1.133× to 1.211× | +1.8% | -1.5% to +5.8% |
| Stencil 2D, small | 1.057× | 1.122× | 1.037× to 1.211× | -5.9% | -14.5% to +0.9% |
| MD KNN, stock | 1.142× | 1.083× | 1.040× to 1.135× | +5.5% | +1.5% to +10.0% |
| MD KNN, large | 1.148× | 1.029× | 1.017× to 1.049× | +11.5% | +8.9% to +13.7% |
| Stencil 3D, small | 0.908× | 0.908× ✓ | 0.855× to 0.969× | 0.0% | -10.3% to +5.4% |
| Merge Sort, stock | 0.831× | 0.837× ✓ | 0.827× to 0.848× | -0.6% | -2.0% to +1.1% |
| Needleman–Wunsch, stock | 0.789× | 0.797× ✓ | 0.777× to 0.808× | -1.0% | -2.3% to +1.3% |
| Merge Sort, large | 0.772× | 0.776× ✓ | 0.772× to 0.781× | -0.5% | -1.1% to +0.3% |
| Stencil 3D, stock | 0.724× | 0.735× ✓ | 0.722× to 0.771× | -1.5% | -6.5% to +1.3% |
| Needleman–Wunsch, large | 0.699× | 0.702× ✓ | 0.696× to 0.714× | -0.4% | -1.1% to +0.5% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.618× | 2.542× | 2.471× to 2.678× | +3.0% | -2.3% to +6.7% |
| Stencil 2D, small | 2.527× | 2.528× | 2.315× to 2.766× | 0.0% | -6.4% to +4.6% |
| MD Grid, small | 1.924× | 2.151× | 1.899× to 2.221× | -10.5% | -14.4% to +5.9% |
| SpMV CRS, stock | 1.910× | 1.800× | 1.680× to 1.901× | +6.1% | -3.3% to +24.4% |
| SpMV ELLPACK, stock | 1.807× | 1.779× | 1.685× to 1.879× | +1.6% | -3.2% to +6.4% |
| Needleman–Wunsch, small | 1.757× | 1.766× | 1.703× to 1.852× | -0.5% | -6.1% to +4.3% |
| Stencil 2D, large | 1.600× | 1.600× | 1.579× to 1.646× | 0.0% | -2.5% to +1.9% |
| Radix Sort, small | 1.566× | 1.572× | 1.539× to 1.603× | -0.4% | -2.6% to +2.6% |
| MD Grid, stock | 1.409× | 1.545× | 1.386× to 1.569× | -8.7% | -11.4% to +6.9% |
| SpMV ELLPACK, small | 1.491× | 1.526× | 1.404× to 1.607× | -2.3% | -6.9% to +6.4% |
| SpMV CRS, small | 1.611× | 1.518× | 1.463× to 1.641× | +6.1% | -4.7% to +19.6% |
| MD Grid, large | 1.469× | 1.511× | 1.395× to 1.529× | -2.8% | -10.4% to +5.3% |
| SpMV CRS, large | 1.601× | 1.496× | 1.382× to 1.678× | +7.0% | -5.7% to +27.5% |
| SpMV ELLPACK, large | 1.447× | 1.441× | 1.353× to 1.670× | +0.4% | -13.5% to +12.8% |
| Backprop, small | 1.434× | 1.430× | 1.426× to 1.445× | +0.3% | -0.4% to +1.7% |
| Backprop, stock | 1.429× | 1.426× | 1.423× to 1.429× | +0.2% | -0.1% to +0.5% |
| Backprop, large | 1.421× | 1.420× | 1.418× to 1.422× | +0.1% | -0.1% to +0.2% |
| Radix Sort, large | 1.380× | 1.387× | 1.374× to 1.403× | -0.5% | -1.8% to +0.7% |
| MD KNN, small | 1.474× | 1.376× | 1.329× to 1.431× | +7.1% | +4.3% to +11.4% |
| Radix Sort, stock | 1.310× | 1.306× | 1.287× to 1.317× | +0.4% | -0.7% to +1.9% |
| Stencil 3D, large | 1.305× | 1.296× | 1.278× to 1.325× | +0.7% | -1.8% to +2.2% |
| MD KNN, stock | 1.207× | 1.185× | 1.156× to 1.223× | +1.9% | -1.9% to +6.0% |
| Stencil 3D, small | 1.184× | 1.132× | 1.080× to 1.203× | +4.6% | -2.3% to +8.4% |
| Merge Sort, small | 1.095× | 1.062× | 1.041× to 1.083× | +3.1% | 0.0% to +5.1% |
| MD KNN, large | 1.091× | 1.036× | 1.027× to 1.062× | +5.4% | +2.6% to +7.0% |
| Needleman–Wunsch, stock | 0.884× | 0.893× ✓ | 0.879× to 0.908× | -1.0% | -2.4% to +0.9% |
| Merge Sort, stock | 0.807× | 0.803× ✓ | 0.794× to 0.820× | +0.5% | -1.4% to +2.3% |
| Merge Sort, large | 0.770× | 0.770× ✓ | 0.768× to 0.772× | 0.0% | -0.4% to +0.4% |
| Needleman–Wunsch, large | 0.722× | 0.726× ✓ | 0.720× to 0.736× | -0.6% | -1.9% to +0.3% |
| Stencil 3D, stock | 0.683× | 0.680× ✓ | 0.670× to 0.692× | +0.5% | -3.1% to +5.2% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.351× | 9.361× | 9.089× to 9.509× | -0.1% | -1.5% to +2.3% |
| Viterbi | 8.631× | 8.628× | 8.405× to 8.674× | 0.0% | -0.2% to +0.3% |
| AES | 8.277× | 8.223× | 7.895× to 8.916× | +0.7% | -3.2% to +4.1% |
| FFT Transpose | 6.796× | 6.755× | 6.684× to 6.898× | +0.6% | -0.8% to +1.8% |
| BFS Queue | 3.721× | 3.590× | 3.477× to 3.749× | +3.6% | +0.5% to +6.9% |
| BFS Bulk | 2.965× | 3.048× | 2.917× to 3.126× | -2.7% | -5.5% to +2.4% |
| GEMM Blocked | 2.934× | 2.947× | 2.888× to 2.999× | -0.4% | -1.9% to +1.3% |
| KMP | 2.246× | 2.245× | 2.155× to 2.337× | 0.0% | -2.1% to +2.5% |
| GEMM Cubic | 0.273× | 0.274× ✓ | 0.270× to 0.276× | -0.2% | -1.3% to +0.9% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.954× | 9.704× | 8.733× to 10.149× | +2.6% | -0.7% to +7.6% |
| FFT | 9.375× | 9.368× | 9.161× to 9.544× | +0.1% | -2.1% to +1.4% |
| Viterbi | 8.661× | 8.647× | 8.492× to 8.721× | +0.2% | 0.0% to +0.4% |
| FFT Transpose | 6.698× | 6.731× | 6.635× to 6.865× | -0.5% | -2.3% to +0.9% |
| BFS Queue | 3.676× | 3.578× | 3.482× to 3.721× | +2.8% | -3.0% to +5.4% |
| GEMM Blocked | 2.774× | 2.762× | 2.717× to 2.788× | +0.4% | -1.0% to +1.9% |
| BFS Bulk | 2.714× | 2.739× | 2.681× to 2.823× | -0.9% | -3.3% to +1.1% |
| KMP | 2.292× | 2.267× | 2.211× to 2.308× | +1.1% | -0.1% to +3.5% |
| GEMM Cubic | 0.267× | 0.268× ✓ | 0.266× to 0.272× | -0.2% | -2.2% to +0.8% |
