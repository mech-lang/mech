# MachSuite matched confidence intervals

Previous compiler `77d91e8137` and new compiler `766e52b290` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.701× → 1.671× | +1.8% | 0/10 | 1.884× → 1.853× | +1.7% | 0/10 |
| Stock | 1.605× → 1.564× | +2.6% | 1/10 | 1.628× → 1.582× | +2.9% | 1/10 |
| Large | 1.541× → 1.508× | +2.2% | 0/10 | 1.577× → 1.563× | +0.9% | 0/10 |
| Optimization | 1.614× → 1.579× | +2.2% | 1/30 | 1.691× → 1.661× | +1.8% | 1/30 |
| Holdout | 3.444× → 3.444× | 0.0% | 1/9 | 3.491× → 3.511× | -0.6% | 1/9 |
| All 39 | 1.923× → 1.891× | +1.7% | 2/39 | 1.999× → 1.974× | +1.3% | 2/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.487× | 2.506× | 2.402× to 2.609× | -0.8% | -4.5% to +2.8% |
| Radix Sort, small | 2.291× | 2.345× | 2.296× to 2.374× | -2.3% | -3.8% to -0.1% |
| MD Grid, small | 2.747× | 2.236× | 2.159× to 2.451× | +22.9% | +12.3% to +31.5% |
| Radix Sort, large | 2.202× | 2.205× | 2.144× to 2.244× | -0.1% | -0.8% to +0.6% |
| Merge Sort, small | 2.070× | 2.009× | 1.967× to 2.034× | +3.0% | +1.1% to +4.7% |
| Radix Sort, stock | 1.974× | 1.975× | 1.947× to 2.020× | 0.0% | -1.7% to +2.1% |
| SpMV ELLPACK, stock | 2.080× | 1.940× | 1.820× to 2.122× | +7.2% | -2.5% to +30.6% |
| MD KNN, small | 1.921× | 1.878× | 1.787× to 1.971× | +2.3% | -2.2% to +8.7% |
| SpMV ELLPACK, small | 1.731× | 1.820× | 1.649× to 1.879× | -4.9% | -8.1% to 0.0% |
| SpMV CRS, stock | 1.781× | 1.773× | 1.643× to 1.882× | +0.5% | -5.6% to +4.3% |
| MD Grid, stock | 2.116× | 1.757× | 1.665× to 1.846× | +20.4% | +13.3% to +34.8% |
| Needleman–Wunsch, small | 1.687× | 1.709× | 1.679× to 1.759× | -1.3% | -4.4% to +1.1% |
| SpMV CRS, small | 1.693× | 1.708× | 1.589× to 1.812× | -0.9% | -8.0% to +8.3% |
| Backprop, large | 1.632× | 1.633× | 1.631× to 1.635× | 0.0% | -0.2% to +0.2% |
| Backprop, stock | 1.633× | 1.631× | 1.611× to 1.641× | +0.2% | -1.1% to +1.5% |
| Stencil 2D, large | 1.607× | 1.609× | 1.577× to 1.645× | -0.1% | -2.3% to +1.3% |
| Merge Sort, stock | 1.640× | 1.607× | 1.562× to 1.627× | +2.1% | -0.4% to +3.3% |
| Backprop, small | 1.651× | 1.601× | 1.585× to 1.649× | +3.1% | -0.1% to +4.0% |
| MD Grid, large | 1.878× | 1.580× | 1.553× to 1.606× | +18.9% | +15.0% to +20.4% |
| SpMV ELLPACK, large | 1.559× | 1.575× | 1.531× to 1.652× | -1.0% | -5.1% to +1.0% |
| Merge Sort, large | 1.572× | 1.571× | 1.518× to 1.578× | +0.1% | -3.2% to +1.9% |
| Stencil 3D, large | 1.410× | 1.429× | 1.413× to 1.459× | -1.3% | -3.6% to +1.0% |
| MD KNN, large | 1.349× | 1.351× | 1.326× to 1.378× | -0.1% | -1.6% to +2.2% |
| SpMV CRS, large | 1.434× | 1.338× | 1.206× to 1.647× | +7.1% | -16.3% to +26.9% |
| MD KNN, stock | 1.309× | 1.324× | 1.290× to 1.375× | -1.1% | -3.4% to +2.8% |
| Needleman–Wunsch, stock | 1.084× | 1.082× | 1.065× to 1.106× | +0.2% | -1.8% to +1.8% |
| Needleman–Wunsch, large | 1.040× | 1.041× | 1.026× to 1.066× | 0.0% | -2.5% to +1.7% |
| Stencil 2D, small | 1.048× | 1.038× | 0.973× to 1.080× | +0.9% | -3.6% to +7.7% |
| Stencil 3D, small | 0.947× | 0.970× | 0.888× to 1.015× | -2.3% | -9.0% to +6.8% |
| Stencil 3D, stock | 0.774× | 0.779× ✓ | 0.761× to 0.798× | -0.6% | -4.0% to +2.9% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 3.035× | 3.112× | 2.992× to 3.222× | -2.5% | -3.8% to 0.0% |
| Radix Sort, small | 2.327× | 2.318× | 2.300× to 2.370× | +0.4% | -1.9% to +1.8% |
| Stencil 2D, small | 2.342× | 2.316× | 2.166× to 2.589× | +1.1% | -5.1% to +5.7% |
| Radix Sort, large | 2.249× | 2.245× | 2.164× to 2.272× | +0.2% | -0.8% to +2.1% |
| MD Grid, small | 2.624× | 2.106× | 2.042× to 2.328× | +24.6% | +12.1% to +32.6% |
| Needleman–Wunsch, small | 2.058× | 2.085× | 2.033× to 2.165× | -1.3% | -4.0% to +1.2% |
| Radix Sort, stock | 2.069× | 2.058× | 2.030× to 2.101× | +0.5% | -1.2% to +1.8% |
| SpMV ELLPACK, stock | 2.020× | 1.920× | 1.806× to 2.020× | +5.2% | +1.0% to +9.1% |
| Merge Sort, small | 1.918× | 1.909× | 1.852× to 1.942× | +0.5% | -1.6% to +2.6% |
| Stencil 2D, large | 1.881× | 1.894× | 1.877× to 1.935× | -0.7% | -2.4% to +0.6% |
| MD KNN, small | 1.722× | 1.754× | 1.674× to 1.819× | -1.8% | -4.5% to +3.7% |
| SpMV ELLPACK, small | 1.690× | 1.725× | 1.607× to 1.962× | -2.0% | -9.8% to +4.1% |
| MD Grid, stock | 2.078× | 1.710× | 1.623× to 1.794× | +21.5% | +15.5% to +28.7% |
| SpMV CRS, large | 1.592× | 1.676× | 1.557× to 1.986× | -5.0% | -19.4% to +2.7% |
| Backprop, large | 1.631× | 1.633× | 1.630× to 1.635× | -0.1% | -0.3% to +0.1% |
| SpMV CRS, small | 1.556× | 1.630× | 1.500× to 1.765× | -4.6% | -11.1% to +9.3% |
| Backprop, stock | 1.642× | 1.628× | 1.618× to 1.641× | +0.9% | +0.1% to +1.5% |
| Backprop, small | 1.608× | 1.599× | 1.577× to 1.637× | +0.6% | -1.4% to +3.3% |
| Merge Sort, stock | 1.608× | 1.581× | 1.541× to 1.610× | +1.7% | +0.6% to +2.8% |
| MD Grid, large | 1.819× | 1.577× | 1.563× to 1.632× | +15.3% | +11.7% to +18.3% |
| SpMV ELLPACK, large | 1.604× | 1.568× | 1.500× to 1.641× | +2.3% | -2.6% to +5.0% |
| Merge Sort, large | 1.521× | 1.521× | 1.479× to 1.565× | 0.0% | -1.9% to +3.2% |
| MD KNN, stock | 1.442× | 1.463× | 1.419× to 1.503× | -1.4% | -3.3% to +1.0% |
| Stencil 3D, large | 1.385× | 1.385× | 1.364× to 1.405× | 0.0% | -1.4% to +1.4% |
| Stencil 3D, small | 1.369× | 1.342× | 1.308× to 1.481× | +2.0% | -7.3% to +9.9% |
| MD KNN, large | 1.306× | 1.315× | 1.300× to 1.344× | -0.7% | -1.8% to +1.7% |
| SpMV CRS, stock | 1.372× | 1.313× | 1.264× to 1.381× | +4.5% | -0.7% to +12.8% |
| Needleman–Wunsch, stock | 1.280× | 1.286× | 1.257× to 1.311× | -0.5% | -2.3% to +1.0% |
| Needleman–Wunsch, large | 1.082× | 1.095× | 1.078× to 1.110× | -1.2% | -2.8% to +0.9% |
| Stencil 3D, stock | 0.742× | 0.736× ✓ | 0.721× to 0.757× | +0.9% | -2.4% to +2.8% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.302× | 9.295× | 9.119× to 9.537× | +0.1% | -1.7% to +2.1% |
| Viterbi | 8.584× | 8.528× | 8.244× to 8.638× | +0.7% | -0.2% to +1.5% |
| AES | 7.234× | 7.306× | 6.289× to 8.103× | -1.0% | -4.1% to +3.4% |
| FFT Transpose | 6.402× | 6.491× | 6.308× to 6.620× | -1.4% | -3.9% to +1.1% |
| BFS Queue | 3.759× | 3.792× | 3.636× to 3.913× | -0.9% | -4.9% to +3.3% |
| BFS Bulk | 3.066× | 2.969× | 2.874× to 3.069× | +3.3% | 0.0% to +7.8% |
| GEMM Blocked | 2.911× | 2.901× | 2.852× to 2.972× | +0.3% | -1.4% to +2.2% |
| KMP | 2.033× | 2.044× | 1.528× to 2.219× | -0.6% | -2.0% to +2.7% |
| GEMM Cubic | 0.270× | 0.271× ✓ | 0.265× to 0.277× | -0.3% | -1.2% to +2.0% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.334× | 9.200× | 8.485× to 9.953× | +1.5% | -2.5% to +5.9% |
| FFT | 9.061× | 9.177× | 8.923× to 9.463× | -1.3% | -2.9% to +1.2% |
| Viterbi | 8.721× | 8.722× | 8.629× to 8.817× | 0.0% | -0.8% to +0.4% |
| FFT Transpose | 6.393× | 6.361× | 6.117× to 6.561× | +0.5% | -1.6% to +2.6% |
| BFS Queue | 3.618× | 3.660× | 3.518× to 3.907× | -1.1% | -7.8% to +7.6% |
| BFS Bulk | 2.759× | 2.811× | 2.700× to 2.925× | -1.9% | -6.2% to +2.2% |
| GEMM Blocked | 2.771× | 2.772× | 2.717× to 2.828× | 0.0% | -1.9% to +1.8% |
| KMP | 2.195× | 2.236× | 1.691× to 2.300× | -1.8% | -3.2% to +0.4% |
| GEMM Cubic | 0.269× | 0.272× ✓ | 0.263× to 0.276× | -0.9% | -2.0% to +1.3% |
