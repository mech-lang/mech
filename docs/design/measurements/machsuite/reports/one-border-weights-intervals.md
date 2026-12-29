# MachSuite matched confidence intervals

Previous compiler `8e1d980dc5` and new compiler `16d8b4a02e` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.292× → 1.280× | +0.9% | 3/10 | 1.353× → 1.388× | -2.5% | 2/10 |
| Stock | 1.063× → 1.072× | -0.8% | 5/10 | 1.081× → 1.091× | -0.9% | 5/10 |
| Large | 0.958× → 0.947× | +1.1% | 5/10 | 0.995× → 1.006× | -1.2% | 6/10 |
| Optimization | 1.096× → 1.091× | +0.4% | 13/30 | 1.133× → 1.151× | -1.5% | 13/30 |
| Holdout | 3.156× → 3.159× | -0.1% | 1/9 | 3.160× → 3.186× | -0.8% | 1/9 |
| All 39 | 1.399× → 1.395× | +0.3% | 14/39 | 1.436× → 1.455× | -1.4% | 14/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.421× | 2.651× | 2.098× to 2.983× | -8.7% | -25.6% to +13.3% |
| Stencil 2D, stock | 2.110× | 2.110× | 1.994× to 2.231× | 0.0% | -3.7% to +2.7% |
| SpMV CRS, stock | 1.825× | 1.737× | 1.622× to 1.968× | +5.0% | -9.6% to +23.6% |
| SpMV ELLPACK, small | 1.706× | 1.679× | 1.532× to 1.755× | +1.6% | -3.2% to +8.8% |
| SpMV CRS, small | 1.609× | 1.653× | 1.536× to 1.816× | -2.7% | -10.6% to +6.6% |
| MD Grid, small | 1.629× | 1.651× | 1.530× to 1.681× | -1.3% | -9.6% to +7.2% |
| Radix Sort, small | 1.540× | 1.513× | 1.485× to 1.559× | +1.8% | -1.4% to +3.2% |
| MD KNN, small | 1.493× | 1.500× | 1.446× to 1.579× | -0.5% | -4.8% to +7.4% |
| SpMV CRS, large | 1.532× | 1.417× | 1.126× to 1.578× | +8.1% | -15.5% to +36.3% |
| Stencil 2D, large | 1.345× | 1.388× | 1.342× to 1.451× | -3.1% | -7.0% to +1.3% |
| Radix Sort, large | 1.320× | 1.313× | 1.289× to 1.322× | +0.5% | -1.9% to +2.1% |
| SpMV ELLPACK, large | 1.338× | 1.292× | 1.211× to 1.344× | +3.6% | -6.9% to +6.5% |
| Needleman–Wunsch, small | 1.408× | 1.257× | 1.192× to 1.384× | +12.0% | -1.5% to +18.7% |
| MD Grid, stock | 1.150× | 1.198× | 1.185× to 1.222× | -3.9% | -7.5% to -1.1% |
| Radix Sort, stock | 1.185× | 1.180× | 1.167× to 1.194× | +0.5% | -0.6% to +1.5% |
| Stencil 2D, small | 1.048× | 1.077× | 0.982× to 1.143× | -2.7% | -8.2% to +7.2% |
| Backprop, small | 0.987× | 0.987× ✓ | 0.985× to 0.988× | 0.0% | -0.4% to +0.2% |
| MD Grid, large | 0.974× | 0.977× ✓ | 0.970× to 0.984× | -0.3% | -6.8% to +0.1% |
| Stencil 3D, large | 0.971× | 0.966× | 0.940× to 1.003× | +0.6% | -4.0% to +4.2% |
| Backprop, stock | 0.952× | 0.951× ✓ | 0.948× to 0.953× | 0.0% | -0.1% to +0.3% |
| Backprop, large | 0.949× | 0.949× ✓ | 0.947× to 0.951× | 0.0% | -0.3% to +0.2% |
| Stencil 3D, small | 0.921× | 0.928× ✓ | 0.875× to 0.978× | -0.8% | -9.7% to +6.2% |
| Merge Sort, small | 0.938× | 0.918× ✓ | 0.894× to 0.941× | +2.2% | -2.0% to +5.2% |
| MD KNN, large | 0.879× | 0.860× ✓ | 0.851× to 0.882× | +2.1% | -2.0% to +4.0% |
| MD KNN, stock | 0.815× | 0.829× ✓ | 0.803× to 0.858× | -1.7% | -5.7% to +2.3% |
| Merge Sort, stock | 0.586× | 0.581× ✓ | 0.574× to 0.591× | +0.9% | -1.4% to +3.0% |
| Stencil 3D, stock | 0.570× | 0.570× ✓ | 0.557× to 0.586× | 0.0% | -3.5% to +4.7% |
| Needleman–Wunsch, stock | 0.559× | 0.557× ✓ | 0.547× to 0.569× | +0.3% | -2.3% to +2.4% |
| Merge Sort, large | 0.511× | 0.512× ✓ | 0.510× to 0.515× | -0.2% | -0.9% to +0.5% |
| Needleman–Wunsch, large | 0.444× | 0.442× ✓ | 0.437× to 0.445× | +0.3% | -0.8% to +1.4% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.704× | 2.713× | 2.026× to 2.962× | -0.4% | -17.7% to +30.1% |
| Stencil 2D, stock | 2.418× | 2.441× | 2.353× to 2.516× | -1.0% | -4.1% to +4.2% |
| Stencil 2D, small | 2.315× | 2.342× | 2.095× to 2.513× | -1.1% | -7.3% to +9.3% |
| SpMV ELLPACK, large | 1.891× | 1.994× | 1.859× to 2.166× | -5.2% | -13.5% to +6.8% |
| SpMV CRS, stock | 1.546× | 1.704× | 1.535× to 1.811× | -9.2% | -25.0% to +3.0% |
| SpMV CRS, small | 1.642× | 1.660× | 1.518× to 1.778× | -1.1% | -8.4% to +11.4% |
| SpMV CRS, large | 1.570× | 1.609× | 1.361× to 1.791× | -2.4% | -18.2% to +16.1% |
| SpMV ELLPACK, small | 1.444× | 1.587× | 1.455× to 1.785× | -9.0% | -14.0% to 0.0% |
| Stencil 2D, large | 1.550× | 1.573× | 1.525× to 1.595× | -1.5% | -2.8% to +2.6% |
| Needleman–Wunsch, small | 1.429× | 1.518× | 1.399× to 1.662× | -5.9% | -13.7% to +1.7% |
| MD Grid, small | 1.459× | 1.500× | 1.446× to 1.527× | -2.7% | -15.9% to +1.1% |
| Radix Sort, small | 1.445× | 1.490× | 1.452× to 1.507× | -3.0% | -4.7% to +1.5% |
| Radix Sort, large | 1.329× | 1.325× | 1.312× to 1.331× | +0.3% | -0.4% to +1.4% |
| MD KNN, small | 1.291× | 1.261× | 1.209× to 1.319× | +2.4% | -4.0% to +8.0% |
| Stencil 3D, small | 1.184× | 1.236× | 1.148× to 1.276× | -4.2% | -7.3% to +5.4% |
| Radix Sort, stock | 1.220× | 1.219× | 1.212× to 1.234× | +0.1% | -1.5% to +1.4% |
| MD Grid, stock | 1.162× | 1.179× | 1.167× to 1.198× | -1.4% | -6.5% to -0.1% |
| Backprop, small | 0.979× | 0.979× ✓ | 0.976× to 0.981× | +0.1% | -0.3% to +0.3% |
| MD Grid, large | 0.968× | 0.968× ✓ | 0.962× to 0.975× | 0.0% | -0.7% to +0.6% |
| Backprop, stock | 0.951× | 0.950× ✓ | 0.948× to 0.952× | +0.1% | -0.2% to +0.3% |
| Backprop, large | 0.948× | 0.947× ✓ | 0.945× to 0.949× | +0.1% | -0.3% to +0.4% |
| Stencil 3D, large | 0.890× | 0.913× ✓ | 0.888× to 0.937× | -2.5% | -5.8% to +2.4% |
| MD KNN, stock | 0.923× | 0.879× ✓ | 0.846× to 0.940× | +5.0% | -3.8% to +12.1% |
| Merge Sort, small | 0.829× | 0.829× ✓ | 0.815× to 0.852× | 0.0% | -3.5% to +5.3% |
| MD KNN, large | 0.811× | 0.817× ✓ | 0.806× to 0.827× | -0.7% | -1.8% to +0.6% |
| Needleman–Wunsch, stock | 0.608× | 0.612× ✓ | 0.600× to 0.621× | -0.7% | -2.4% to +1.4% |
| Merge Sort, stock | 0.555× | 0.562× ✓ | 0.551× to 0.569× | -1.2% | -2.8% to +0.4% |
| Stencil 3D, stock | 0.514× | 0.512× ✓ | 0.498× to 0.525× | +0.3% | -2.6% to +5.6% |
| Merge Sort, large | 0.505× | 0.506× ✓ | 0.504× to 0.511× | -0.3% | -1.3% to +0.7% |
| Needleman–Wunsch, large | 0.463× | 0.460× ✓ | 0.455× to 0.464× | +0.7% | -0.3% to +1.9% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.211× | 9.238× | 9.114× to 9.360× | -0.3% | -1.0% to +0.2% |
| AES | 8.695× | 8.834× | 7.854× to 9.240× | -1.6% | -4.3% to +2.6% |
| Viterbi | 8.088× | 8.085× | 8.042× to 8.115× | 0.0% | -0.3% to +0.5% |
| FFT Transpose | 6.799× | 6.755× | 6.576× to 6.811× | +0.7% | -1.4% to +2.6% |
| BFS Queue | 2.765× | 2.751× | 2.646× to 2.843× | +0.5% | -3.4% to +5.5% |
| BFS Bulk | 2.395× | 2.387× | 2.328× to 2.512× | +0.4% | -4.8% to +5.7% |
| GEMM Blocked | 2.226× | 2.227× | 2.216× to 2.255× | 0.0% | -1.0% to +0.7% |
| KMP | 1.767× | 1.764× | 1.744× to 1.775× | +0.1% | -0.2% to +0.5% |
| GEMM Cubic | 0.271× | 0.272× ✓ | 0.271× to 0.275× | -0.6% | -1.1% to +1.0% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.500× | 9.467× | 9.263× to 10.274× | +0.3% | -1.8% to +2.8% |
| FFT | 9.123× | 9.127× | 9.014× to 9.311× | 0.0% | -0.6% to +0.4% |
| Viterbi | 8.129× | 8.135× | 8.102× to 8.164× | -0.1% | -0.5% to +0.2% |
| FFT Transpose | 6.610× | 6.554× | 6.438× to 6.672× | +0.9% | -0.4% to +2.7% |
| BFS Queue | 2.986× | 3.051× | 2.702× to 3.193× | -2.1% | -11.1% to +14.3% |
| BFS Bulk | 2.263× | 2.409× | 2.205× to 2.494× | -6.1% | -9.8% to +0.4% |
| GEMM Blocked | 2.124× | 2.131× | 2.103× to 2.148× | -0.4% | -0.9% to +0.4% |
| KMP | 1.754× | 1.750× | 1.712× to 1.767× | +0.2% | 0.0% to +0.5% |
| GEMM Cubic | 0.268× | 0.268× ✓ | 0.266× to 0.269× | +0.3% | -0.5% to +1.0% |
