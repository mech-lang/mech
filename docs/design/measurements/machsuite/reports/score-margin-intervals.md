# MachSuite matched confidence intervals

Previous compiler `387a1cfa2c` and new compiler `2fa8486465` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.659× → 1.623× | +2.3% | 1/10 | 1.818× → 1.818× | 0.0% | 0/10 |
| Stock | 1.542× → 1.538× | +0.3% | 1/10 | 1.542× → 1.548× | -0.4% | 1/10 |
| Large | 1.451× → 1.442× | +0.6% | 1/10 | 1.534× → 1.511× | +1.6% | 0/10 |
| Optimization | 1.549× → 1.533× | +1.0% | 3/30 | 1.626× → 1.620× | +0.4% | 1/30 |
| Holdout | 3.505× → 3.509× | -0.1% | 1/9 | 3.523× → 3.506× | +0.5% | 1/9 |
| All 39 | 1.870× → 1.855× | +0.8% | 4/39 | 1.944× → 1.936× | +0.4% | 2/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.296× | 2.321× | 2.151× to 2.468× | -1.1% | -4.7% to +2.2% |
| Radix Sort, small | 2.307× | 2.299× | 2.267× to 2.336× | +0.4% | -1.1% to +1.4% |
| Radix Sort, large | 2.152× | 2.156× | 2.143× to 2.176× | -0.2% | -1.2% to +0.6% |
| MD Grid, small | 2.097× | 2.086× | 2.033× to 2.216× | +0.5% | -6.3% to +7.3% |
| Radix Sort, stock | 1.990× | 2.004× | 1.968× to 2.039× | -0.7% | -2.6% to +0.8% |
| Merge Sort, small | 1.991× | 1.991× | 1.965× to 2.018× | 0.0% | -2.1% to +2.0% |
| SpMV ELLPACK, stock | 2.000× | 1.966× | 1.817× to 2.216× | +1.7% | -10.0% to +8.8% |
| MD KNN, small | 1.857× | 1.829× | 1.744× to 1.900× | +1.5% | -2.3% to +4.0% |
| SpMV CRS, stock | 1.798× | 1.824× | 1.694× to 1.922× | -1.4% | -8.8% to +3.9% |
| MD Grid, stock | 1.692× | 1.736× | 1.697× to 1.787× | -2.5% | -5.9% to +4.5% |
| SpMV ELLPACK, small | 1.829× | 1.700× | 1.589× to 1.854× | +7.6% | 0.0% to +13.8% |
| Backprop, small | 1.659× | 1.656× | 1.651× to 1.664× | +0.2% | -0.7% to +1.2% |
| Backprop, stock | 1.642× | 1.641× | 1.637× to 1.645× | +0.1% | -0.2% to +0.4% |
| SpMV CRS, small | 1.636× | 1.636× | 1.485× to 1.719× | 0.0% | -10.1% to +16.1% |
| Backprop, large | 1.636× | 1.633× | 1.632× to 1.635× | +0.2% | 0.0% to +0.3% |
| Merge Sort, stock | 1.601× | 1.610× | 1.569× to 1.658× | -0.5% | -1.8% to +2.2% |
| SpMV ELLPACK, large | 1.535× | 1.594× | 1.543× to 1.647× | -3.7% | -5.9% to +0.7% |
| MD Grid, large | 1.572× | 1.592× | 1.529× to 1.674× | -1.3% | -7.6% to +4.5% |
| Needleman–Wunsch, small | 1.853× | 1.540× | 1.516× to 1.577× | +20.3% | +10.3% to +25.3% |
| Merge Sort, large | 1.502× | 1.501× | 1.499× to 1.504× | +0.1% | -0.1% to +0.2% |
| Stencil 2D, large | 1.417× | 1.396× | 1.364× to 1.456× | +1.5% | -2.0% to +4.2% |
| MD KNN, large | 1.365× | 1.369× | 1.348× to 1.391× | -0.3% | -2.5% to +1.3% |
| MD KNN, stock | 1.331× | 1.352× | 1.318× to 1.397× | -1.6% | -4.2% to +1.3% |
| Stencil 3D, large | 1.305× | 1.305× | 1.287× to 1.325× | 0.0% | -1.8% to +3.6% |
| SpMV CRS, large | 1.236× | 1.245× | 1.173× to 1.554× | -0.7% | -21.3% to +34.1% |
| Stencil 2D, small | 1.048× | 1.077× | 1.038× to 1.157× | -2.7% | -8.8% to +6.3% |
| Needleman–Wunsch, stock | 1.084× | 0.988× | 0.975× to 1.004× | +9.7% | +8.3% to +10.6% |
| Stencil 3D, small | 0.918× | 0.948× ✓ | 0.881× to 0.985× | -3.1% | -7.4% to +3.4% |
| Needleman–Wunsch, large | 1.040× | 0.936× ✓ | 0.919× to 0.948× | +11.1% | +8.0% to +13.1% |
| Stencil 3D, stock | 0.722× | 0.727× ✓ | 0.702× to 0.756× | -0.7% | -4.4% to +5.6% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.738× | 2.738× | 2.689× to 2.880× | 0.0% | -3.5% to +1.8% |
| Stencil 2D, small | 2.500× | 2.583× | 2.289× to 2.762× | -3.2% | -10.6% to +6.9% |
| Radix Sort, small | 2.288× | 2.298× | 2.269× to 2.345× | -0.4% | -2.2% to +0.9% |
| Radix Sort, large | 2.174× | 2.168× | 2.153× to 2.185× | +0.3% | -0.8% to +0.8% |
| Radix Sort, stock | 2.048× | 2.043× | 2.023× to 2.071× | +0.3% | -2.3% to +1.3% |
| MD Grid, small | 2.005× | 2.036× | 1.978× to 2.100× | -1.5% | -4.2% to +2.8% |
| SpMV ELLPACK, stock | 1.904× | 2.019× | 1.899× to 2.143× | -5.7% | -10.6% to -1.9% |
| Needleman–Wunsch, small | 2.102× | 1.938× | 1.901× to 1.975× | +8.4% | +5.5% to +10.6% |
| Merge Sort, small | 1.899× | 1.917× | 1.893× to 1.967× | -0.9% | -3.2% to +0.9% |
| MD Grid, stock | 1.633× | 1.749× | 1.621× to 1.810× | -6.6% | -10.1% to +6.1% |
| SpMV ELLPACK, small | 1.667× | 1.700× | 1.565× to 1.789× | -2.0% | -5.9% to +7.5% |
| MD KNN, small | 1.708× | 1.685× | 1.620× to 1.750× | +1.4% | -1.8% to +6.5% |
| Backprop, small | 1.651× | 1.651× | 1.648× to 1.658× | 0.0% | -0.4% to +0.9% |
| SpMV ELLPACK, large | 1.625× | 1.643× | 1.571× to 1.674× | -1.1% | -3.2% to +3.0% |
| Backprop, stock | 1.642× | 1.642× | 1.639× to 1.644× | 0.0% | -0.2% to +0.2% |
| Backprop, large | 1.634× | 1.633× | 1.632× to 1.636× | +0.1% | -0.1% to +0.2% |
| Stencil 2D, large | 1.642× | 1.614× | 1.580× to 1.648× | +1.7% | -0.7% to +4.2% |
| SpMV CRS, large | 1.614× | 1.607× | 1.531× to 1.672× | +0.4% | -4.7% to +8.8% |
| Merge Sort, stock | 1.598× | 1.602× | 1.573× to 1.611× | -0.3% | -1.8% to +1.2% |
| SpMV CRS, small | 1.518× | 1.574× | 1.428× to 1.698× | -3.6% | -10.9% to +3.7% |
| MD Grid, large | 1.677× | 1.570× | 1.529× to 1.673× | +6.8% | -0.2% to +9.7% |
| Merge Sort, large | 1.497× | 1.498× | 1.495× to 1.501× | -0.1% | -0.3% to +0.1% |
| MD KNN, stock | 1.466× | 1.463× | 1.429× to 1.525× | +0.2% | -4.0% to +1.9% |
| SpMV CRS, stock | 1.379× | 1.369× | 1.290× to 1.540× | +0.7% | -11.7% to +8.9% |
| MD KNN, large | 1.328× | 1.337× | 1.318× to 1.350× | -0.7% | -1.7% to +1.3% |
| Stencil 3D, large | 1.312× | 1.314× | 1.295× to 1.326× | -0.1% | -1.3% to +0.9% |
| Stencil 3D, small | 1.205× | 1.179× | 1.128× to 1.257× | +2.2% | -6.2% to +9.1% |
| Needleman–Wunsch, stock | 1.224× | 1.115× | 1.101× to 1.127× | +9.8% | +8.7% to +11.6% |
| Needleman–Wunsch, large | 1.079× | 0.993× | 0.982× to 1.002× | +8.6% | +7.0% to +11.2% |
| Stencil 3D, stock | 0.670× | 0.682× ✓ | 0.662× to 0.693× | -1.7% | -4.1% to +2.2% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.533× | 9.233× | 8.973× to 9.537× | +3.2% | -0.1% to +4.9% |
| Viterbi | 8.568× | 8.567× | 8.416× to 8.624× | 0.0% | -0.3% to +0.3% |
| AES | 7.817× | 7.922× | 7.453× to 8.756× | -1.3% | -5.2% to +2.7% |
| FFT Transpose | 6.385× | 6.407× | 6.252× to 6.547× | -0.3% | -2.5% to +2.3% |
| BFS Queue | 3.604× | 3.696× | 3.590× to 3.794× | -2.5% | -4.4% to +0.9% |
| BFS Bulk | 3.066× | 3.089× | 2.912× to 3.168× | -0.7% | -4.2% to +3.6% |
| GEMM Blocked | 2.906× | 2.960× | 2.892× to 2.991× | -1.8% | -2.9% to -0.4% |
| KMP | 2.243× | 2.205× | 2.041× to 2.263× | +1.7% | -1.9% to +3.6% |
| GEMM Cubic | 0.272× | 0.269× ✓ | 0.265× to 0.276× | +0.9% | -1.9% to +2.2% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 10.024× | 9.989× | 9.400× to 10.839× | +0.4% | -3.8% to +4.0% |
| FFT | 9.367× | 9.231× | 9.042× to 9.428× | +1.5% | -0.2% to +2.4% |
| Viterbi | 8.695× | 8.685× | 8.609× to 8.728× | +0.1% | -0.3% to +0.5% |
| FFT Transpose | 6.378× | 6.378× | 6.293× to 6.519× | 0.0% | -1.8% to +1.6% |
| BFS Queue | 3.634× | 3.607× | 3.498× to 3.708× | +0.8% | -3.3% to +2.3% |
| BFS Bulk | 2.694× | 2.746× | 2.635× to 2.853× | -1.9% | -5.1% to +2.0% |
| GEMM Blocked | 2.715× | 2.686× | 2.652× to 2.779× | +1.1% | -1.8% to +2.6% |
| KMP | 2.254× | 2.224× | 2.160× to 2.285× | +1.4% | -1.0% to +3.7% |
| GEMM Cubic | 0.268× | 0.265× ✓ | 0.263× to 0.271× | +1.0% | -0.7% to +1.8% |
