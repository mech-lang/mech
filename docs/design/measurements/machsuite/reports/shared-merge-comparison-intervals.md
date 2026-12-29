# MachSuite matched confidence intervals

Previous compiler `dceba88604` and new compiler `251991a1ce` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.273× → 1.267× | +0.5% | 2/10 | 1.406× → 1.392× | +1.0% | 1/10 |
| Stock | 1.129× → 1.123× | +0.6% | 5/10 | 1.139× → 1.146× | -0.6% | 5/10 |
| Large | 0.978× → 0.978× | 0.0% | 4/10 | 1.053× → 1.050× | +0.3% | 4/10 |
| Optimization | 1.120× → 1.116× | +0.4% | 11/30 | 1.190× → 1.188× | +0.2% | 10/30 |
| Holdout | 3.238× → 3.238× | 0.0% | 1/9 | 3.329× → 3.345× | -0.5% | 1/9 |
| All 39 | 1.431× → 1.427× | +0.3% | 12/39 | 1.509× → 1.508× | +0.1% | 11/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.949× | 2.958× | 2.806× to 3.084× | -0.3% | -4.9% to +4.1% |
| Stencil 2D, stock | 1.987× | 1.976× | 1.901× to 2.125× | +0.6% | -2.8% to +4.0% |
| SpMV ELLPACK, small | 1.652× | 1.665× | 1.520× to 1.764× | -0.8% | -7.0% to +5.2% |
| SpMV CRS, stock | 1.643× | 1.651× | 1.534× to 1.737× | -0.5% | -6.1% to +9.3% |
| MD Grid, small | 1.597× | 1.597× | 1.517× to 1.796× | 0.0% | -12.2% to +12.7% |
| SpMV CRS, small | 1.623× | 1.547× | 1.515× to 1.714× | +4.9% | -4.5% to +14.8% |
| Radix Sort, small | 1.487× | 1.492× | 1.465× to 1.515× | -0.3% | -2.2% to +1.6% |
| MD KNN, small | 1.485× | 1.478× | 1.401× to 1.553× | +0.5% | -4.1% to +5.2% |
| Needleman–Wunsch, small | 1.295× | 1.326× | 1.248× to 1.390× | -2.3% | -10.4% to +4.5% |
| Radix Sort, large | 1.284× | 1.314× | 1.280× to 1.333× | -2.2% | -4.2% to +2.1% |
| Stencil 2D, large | 1.307× | 1.294× | 1.267× to 1.318× | +1.1% | -1.4% to +2.7% |
| MD Grid, stock | 1.257× | 1.267× | 1.124× to 1.296× | -0.8% | -7.3% to +11.1% |
| SpMV ELLPACK, large | 1.272× | 1.239× | 1.152× to 1.303× | +2.6% | -8.1% to +14.4% |
| Radix Sort, stock | 1.194× | 1.176× | 1.160× to 1.190× | +1.6% | +0.6% to +3.6% |
| SpMV CRS, large | 1.091× | 1.168× | 1.081× to 1.368× | -6.6% | -20.7% to +3.2% |
| Stencil 3D, large | 1.142× | 1.146× | 1.123× to 1.166× | -0.4% | -3.1% to +4.0% |
| Merge Sort, small | 1.164× | 1.146× | 1.113× to 1.156× | +1.6% | 0.0% to +4.7% |
| MD Grid, large | 1.094× | 1.097× | 1.046× to 1.106× | -0.3% | -1.1% to +4.6% |
| Stencil 2D, small | 0.990× | 1.000× | 0.922× to 1.049× | -0.9% | -7.6% to +3.8% |
| Backprop, small | 0.988× | 0.984× ✓ | 0.973× to 0.990× | +0.3% | -0.3% to +1.5% |
| Backprop, stock | 0.948× | 0.951× ✓ | 0.949× to 0.952× | -0.3% | -0.5% to +0.1% |
| Backprop, large | 0.949× | 0.949× ✓ | 0.948× to 0.951× | -0.1% | -0.2% to +0.1% |
| MD KNN, large | 0.847× | 0.849× ✓ | 0.821× to 0.866× | -0.2% | -3.5% to +4.5% |
| MD KNN, stock | 0.794× | 0.794× ✓ | 0.767× to 0.828× | 0.0% | -4.4% to +3.6% |
| Merge Sort, stock | 0.838× | 0.791× ✓ | 0.774× to 0.800× | +6.0% | +4.8% to +7.9% |
| Stencil 3D, small | 0.803× | 0.789× ✓ | 0.743× to 0.857× | +1.8% | -4.5% to +7.7% |
| Merge Sort, large | 0.783× | 0.728× ✓ | 0.726× to 0.733× | +7.5% | +6.7% to +7.9% |
| Stencil 3D, stock | 0.682× | 0.687× ✓ | 0.668× to 0.702× | -0.7% | -3.6% to +1.9% |
| Needleman–Wunsch, stock | 0.543× | 0.541× ✓ | 0.531× to 0.552× | +0.3% | -2.0% to +2.7% |
| Needleman–Wunsch, large | 0.438× | 0.439× ✓ | 0.434× to 0.445× | -0.4% | -1.2% to +0.9% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.980× | 2.860× | 2.699× to 3.050× | +4.2% | -5.3% to +8.5% |
| Stencil 2D, stock | 2.386× | 2.468× | 2.357× to 2.595× | -3.3% | -9.5% to +1.0% |
| Stencil 2D, small | 2.277× | 2.278× | 2.078× to 2.468× | 0.0% | -4.9% to +5.2% |
| SpMV ELLPACK, large | 2.006× | 1.923× | 1.821× to 2.073× | +4.3% | -7.2% to +9.5% |
| SpMV ELLPACK, small | 1.821× | 1.856× | 1.737× to 2.000× | -1.9% | -8.6% to +6.0% |
| SpMV CRS, stock | 1.368× | 1.557× | 1.298× to 1.673× | -12.1% | -25.0% to +9.9% |
| Stencil 2D, large | 1.514× | 1.516× | 1.490× to 1.549× | -0.1% | -2.3% to +2.4% |
| MD Grid, small | 1.442× | 1.492× | 1.407× to 1.610× | -3.3% | -11.2% to +10.0% |
| SpMV CRS, small | 1.537× | 1.465× | 1.394× to 1.546× | +4.9% | +0.1% to +14.6% |
| Radix Sort, small | 1.416× | 1.424× | 1.403× to 1.446× | -0.6% | -1.8% to +1.2% |
| SpMV CRS, large | 1.297× | 1.406× | 1.256× to 1.605× | -7.7% | -22.5% to +12.3% |
| Needleman–Wunsch, small | 1.433× | 1.388× | 1.340× to 1.420× | +3.3% | +0.2% to +10.0% |
| Radix Sort, large | 1.312× | 1.317× | 1.309× to 1.323× | -0.3% | -0.9% to +0.2% |
| Stencil 3D, small | 1.237× | 1.224× | 1.157× to 1.310× | +1.1% | -5.3% to +9.1% |
| Radix Sort, stock | 1.221× | 1.222× | 1.208× to 1.235× | -0.1% | -1.3% to +1.6% |
| MD KNN, small | 1.238× | 1.215× | 1.167× to 1.261× | +1.9% | -2.5% to +6.5% |
| MD Grid, stock | 1.206× | 1.209× | 1.045× to 1.233× | -0.2% | -14.0% to +9.4% |
| Stencil 3D, large | 1.109× | 1.108× | 1.092× to 1.134× | +0.1% | -1.8% to +1.9% |
| MD Grid, large | 1.086× | 1.087× | 1.080× to 1.095× | -0.1% | -1.0% to +0.6% |
| Merge Sort, small | 1.083× | 1.030× | 1.009× to 1.048× | +5.2% | +2.0% to +8.3% |
| Backprop, small | 0.976× | 0.976× ✓ | 0.961× to 0.979× | 0.0% | -1.4% to +1.4% |
| Backprop, large | 0.947× | 0.948× ✓ | 0.946× to 0.949× | -0.1% | -0.3% to +0.1% |
| Backprop, stock | 0.947× | 0.944× ✓ | 0.942× to 0.947× | +0.4% | 0.0% to +0.5% |
| MD KNN, stock | 0.934× | 0.923× ✓ | 0.848× to 0.948× | +1.2% | -6.1% to +11.3% |
| MD KNN, large | 0.801× | 0.795× ✓ | 0.785× to 0.808× | +0.7% | -1.4% to +2.4% |
| Merge Sort, stock | 0.819× | 0.762× ✓ | 0.749× to 0.778× | +7.5% | +5.7% to +10.4% |
| Merge Sort, large | 0.777× | 0.725× ✓ | 0.723× to 0.727× | +7.2% | +6.9% to +7.6% |
| Stencil 3D, stock | 0.607× | 0.617× ✓ | 0.602× to 0.643× | -1.6% | -6.0% to +1.4% |
| Needleman–Wunsch, stock | 0.584× | 0.588× ✓ | 0.581× to 0.599× | -0.6% | -2.5% to +1.2% |
| Needleman–Wunsch, large | 0.455× | 0.458× ✓ | 0.453× to 0.465× | -0.7% | -2.1% to +0.4% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.364× | 11.364× | 11.185× to 12.300× | 0.0% | -1.9% to +3.2% |
| FFT | 9.277× | 9.274× | 9.117× to 9.371× | 0.0% | -0.4% to +0.6% |
| Viterbi | 8.081× | 8.090× | 8.044× to 8.110× | -0.1% | -0.5% to +0.3% |
| FFT Transpose | 6.615× | 6.525× | 6.410× to 6.745× | +1.4% | -1.6% to +3.4% |
| BFS Queue | 2.721× | 2.765× | 2.669× to 2.911× | -1.6% | -6.8% to +3.4% |
| BFS Bulk | 2.354× | 2.333× | 2.238× to 2.470× | +0.9% | -3.4% to +4.7% |
| GEMM Blocked | 2.246× | 2.247× | 2.200× to 2.276× | 0.0% | -0.6% to +0.6% |
| KMP | 1.754× | 1.755× | 1.738× to 1.765× | -0.1% | -0.4% to +0.2% |
| GEMM Cubic | 0.275× | 0.276× ✓ | 0.273× to 0.279× | -0.3% | -1.3% to +1.0% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 16.277× | 16.056× | 14.388× to 16.515× | +1.4% | -2.1% to +5.0% |
| FFT | 9.053× | 9.067× | 8.950× to 9.194× | -0.1% | -0.9% to +0.6% |
| Viterbi | 8.110× | 8.114× | 8.086× to 8.142× | -0.1% | -0.4% to +0.3% |
| FFT Transpose | 6.328× | 6.395× | 6.256× to 6.511× | -1.1% | -2.8% to +1.6% |
| BFS Queue | 2.954× | 3.014× | 2.764× to 3.134× | -2.0% | -8.3% to +8.0% |
| BFS Bulk | 2.220× | 2.258× | 2.083× to 2.356× | -1.7% | -6.3% to +5.4% |
| GEMM Blocked | 2.137× | 2.153× | 2.129× to 2.170× | -0.7% | -1.4% to +0.1% |
| KMP | 1.764× | 1.761× | 1.648× to 1.781× | +0.2% | -0.1% to +0.5% |
| GEMM Cubic | 0.268× | 0.269× ✓ | 0.267× to 0.272× | -0.2% | -1.5% to +0.4% |
