# MachSuite matched confidence intervals

Previous compiler `c03fd7b20f` and new compiler `099c1ceb4c` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.274× → 1.302× | -2.2% | 1/10 | 1.400× → 1.412× | -0.9% | 0/10 |
| Stock | 1.142× → 1.146× | -0.4% | 5/10 | 1.150× → 1.164× | -1.1% | 5/10 |
| Large | 1.004× → 0.983× | +2.1% | 4/10 | 1.086× → 1.084× | +0.2% | 4/10 |
| Optimization | 1.135× → 1.136× | -0.2% | 10/30 | 1.205× → 1.212× | -0.6% | 9/30 |
| Holdout | 3.125× → 3.134× | -0.3% | 1/9 | 3.125× → 3.127× | -0.1% | 1/9 |
| All 39 | 1.433× → 1.436× | -0.2% | 11/39 | 1.501× → 1.508× | -0.5% | 10/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.927× | 2.968× | 2.779× to 3.142× | -1.4% | -7.5% to +4.4% |
| Stencil 2D, stock | 2.061× | 2.067× | 1.977× to 2.175× | -0.3% | -3.7% to +2.4% |
| MD Grid, small | 1.635× | 1.787× | 1.652× to 1.843× | -8.5% | -13.3% to +4.1% |
| SpMV CRS, small | 1.616× | 1.587× | 1.470× to 1.704× | +1.8% | -6.5% to +10.8% |
| SpMV CRS, stock | 1.562× | 1.570× | 1.419× to 1.661× | -0.5% | -9.1% to +17.5% |
| MD KNN, small | 1.507× | 1.535× | 1.442× to 1.605× | -1.8% | -6.2% to +3.4% |
| SpMV ELLPACK, small | 1.475× | 1.501× | 1.436× to 1.681× | -1.7% | -9.1% to +10.1% |
| Radix Sort, small | 1.472× | 1.497× | 1.456× to 1.520× | -1.7% | -3.5% to +1.1% |
| Needleman–Wunsch, small | 1.316× | 1.391× | 1.323× to 1.427× | -5.4% | -11.2% to -0.2% |
| Stencil 2D, large | 1.311× | 1.313× | 1.294× to 1.344× | -0.1% | -3.2% to +2.3% |
| MD Grid, stock | 1.274× | 1.294× | 1.124× to 1.329× | -1.5% | -14.9% to +8.9% |
| Radix Sort, large | 1.283× | 1.293× | 1.272× to 1.325× | -0.8% | -3.4% to +1.4% |
| Stencil 3D, large | 1.293× | 1.259× | 1.243× to 1.293× | +2.7% | -1.0% to +5.7% |
| SpMV ELLPACK, large | 1.306× | 1.210× | 1.141× to 1.253× | +8.0% | -1.3% to +17.6% |
| Radix Sort, stock | 1.183× | 1.177× | 1.167× to 1.186× | +0.5% | -1.0% to +1.3% |
| Merge Sort, small | 1.145× | 1.168× | 1.135× to 1.194× | -2.0% | -4.1% to +1.0% |
| MD Grid, large | 1.099× | 1.091× | 1.012× to 1.104× | +0.8% | -0.3% to +8.4% |
| SpMV CRS, large | 1.179× | 1.057× | 0.945× to 1.234× | +11.6% | -8.1% to +29.9% |
| Backprop, small | 1.029× | 1.033× | 1.031× to 1.037× | -0.4% | -1.9% to -0.1% |
| Backprop, stock | 0.994× | 0.995× ✓ | 0.992× to 0.997× | -0.1% | -0.4% to +0.1% |
| Backprop, large | 0.993× | 0.994× ✓ | 0.992× to 0.995× | -0.1% | -0.3% to +0.2% |
| Stencil 2D, small | 0.982× | 0.965× | 0.895× to 1.000× | +1.8% | -5.5% to +12.1% |
| Stencil 3D, small | 0.855× | 0.884× ✓ | 0.848× to 0.964× | -3.2% | -11.9% to +4.2% |
| Merge Sort, stock | 0.835× | 0.837× ✓ | 0.827× to 0.849× | -0.3% | -1.3% to +1.7% |
| MD KNN, large | 0.825× | 0.822× ✓ | 0.801× to 0.839× | +0.3% | -2.2% to +5.0% |
| MD KNN, stock | 0.802× | 0.806× ✓ | 0.773× to 0.848× | -0.6% | -6.5% to +5.0% |
| Merge Sort, large | 0.783× | 0.783× ✓ | 0.780× to 0.789× | 0.0% | -0.9% to +0.5% |
| Stencil 3D, stock | 0.725× | 0.728× ✓ | 0.713× to 0.754× | -0.4% | -4.2% to +3.3% |
| Needleman–Wunsch, stock | 0.550× | 0.545× ✓ | 0.534× to 0.562× | +0.9% | -2.8% to +4.0% |
| Needleman–Wunsch, large | 0.442× | 0.444× ✓ | 0.440× to 0.450× | -0.5% | -1.6% to +0.4% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.880× | 3.001× | 2.804× to 3.257× | -4.0% | -11.6% to +2.1% |
| Stencil 2D, stock | 2.423× | 2.447× | 2.362× to 2.542× | -1.0% | -4.8% to +2.0% |
| Stencil 2D, small | 2.103× | 2.231× | 2.071× to 2.389× | -5.7% | -8.0% to +1.2% |
| SpMV ELLPACK, large | 2.130× | 2.065× | 1.924× to 2.140× | +3.2% | -5.7% to +10.4% |
| SpMV ELLPACK, small | 1.794× | 1.897× | 1.775× to 2.056× | -5.4% | -12.0% to +1.9% |
| SpMV CRS, small | 1.508× | 1.559× | 1.433× to 1.649× | -3.3% | -8.5% to +4.6% |
| Stencil 2D, large | 1.542× | 1.542× | 1.511× to 1.596× | 0.0% | -3.4% to +2.5% |
| SpMV CRS, large | 1.407× | 1.453× | 1.350× to 1.653× | -3.2% | -18.7% to +25.1% |
| Radix Sort, small | 1.452× | 1.445× | 1.423× to 1.470× | +0.5% | -1.2% to +1.9% |
| Needleman–Wunsch, small | 1.429× | 1.426× | 1.377× to 1.515× | +0.2% | -5.5% to +7.6% |
| MD Grid, small | 1.489× | 1.412× | 1.339× to 1.523× | +5.4% | -3.9% to +12.5% |
| Radix Sort, large | 1.317× | 1.315× | 1.306× to 1.328× | +0.1% | -0.9% to +1.0% |
| SpMV CRS, stock | 1.298× | 1.307× | 1.200× to 1.462× | -0.7% | -15.3% to +18.4% |
| MD KNN, small | 1.265× | 1.258× | 1.202× to 1.348× | +0.6% | -6.7% to +6.2% |
| MD Grid, stock | 1.157× | 1.234× | 1.052× to 1.254× | -6.3% | -15.6% to +13.5% |
| Stencil 3D, large | 1.274× | 1.233× | 1.215× to 1.257× | +3.3% | 0.0% to +4.5% |
| Radix Sort, stock | 1.225× | 1.216× | 1.196× to 1.240× | +0.7% | -1.1% to +2.5% |
| Stencil 3D, small | 1.175× | 1.187× | 1.122× to 1.275× | -1.1% | -8.0% to +4.4% |
| MD Grid, large | 1.085× | 1.089× | 1.082× to 1.095× | -0.4% | -6.2% to +0.3% |
| Merge Sort, small | 1.080× | 1.077× | 1.062× to 1.101× | +0.3% | -2.2% to +5.2% |
| Backprop, small | 1.023× | 1.024× | 1.019× to 1.028× | 0.0% | -0.5% to +0.5% |
| Backprop, stock | 0.997× | 0.996× ✓ | 0.993× to 0.998× | +0.1% | -0.2% to +0.5% |
| Backprop, large | 0.990× | 0.992× ✓ | 0.990× to 0.994× | -0.1% | -0.4% to +0.1% |
| MD KNN, stock | 0.949× | 0.955× ✓ | 0.910× to 0.994× | -0.6% | -4.8% to +5.2% |
| Merge Sort, stock | 0.812× | 0.817× ✓ | 0.811× to 0.830× | -0.6% | -1.9% to +0.6% |
| MD KNN, large | 0.772× | 0.776× ✓ | 0.763× to 0.801× | -0.5% | -4.0% to +2.9% |
| Merge Sort, large | 0.773× | 0.774× ✓ | 0.772× to 0.777× | -0.1% | -0.8% to +0.3% |
| Stencil 3D, stock | 0.688× | 0.683× ✓ | 0.671× to 0.699× | +0.7% | -1.9% to +3.4% |
| Needleman–Wunsch, stock | 0.599× | 0.596× ✓ | 0.587× to 0.608× | +0.5% | -2.5% to +2.3% |
| Needleman–Wunsch, large | 0.460× | 0.459× ✓ | 0.451× to 0.464× | +0.2% | -0.4% to +0.8% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.350× | 9.238× | 8.937× to 9.451× | +1.2% | -0.5% to +4.1% |
| Viterbi | 8.239× | 8.239× | 8.165× to 8.552× | 0.0% | -0.3% to +0.4% |
| AES | 7.754× | 7.928× | 6.978× to 8.766× | -2.2% | -4.9% to +1.6% |
| FFT Transpose | 6.882× | 6.908× | 6.754× to 7.047× | -0.4% | -2.6% to +1.1% |
| BFS Queue | 2.748× | 2.779× | 2.652× to 2.950× | -1.1% | -6.4% to +3.5% |
| BFS Bulk | 2.439× | 2.404× | 2.318× to 2.469× | +1.4% | -1.8% to +5.2% |
| GEMM Blocked | 2.211× | 2.224× | 2.197× to 2.253× | -0.6% | -1.6% to +0.9% |
| KMP | 1.736× | 1.744× | 1.573× to 1.786× | -0.5% | -2.1% to +0.4% |
| GEMM Cubic | 0.269× | 0.270× ✓ | 0.268× to 0.271× | -0.3% | -1.9% to +0.7% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.037× | 9.048× | 8.930× to 9.271× | -0.1% | -1.6% to +0.7% |
| AES | 8.940× | 8.940× | 8.056× to 9.500× | 0.0% | -3.4% to +3.2% |
| Viterbi | 8.386× | 8.403× | 8.131× to 8.548× | -0.2% | -0.6% to +0.3% |
| FFT Transpose | 6.682× | 6.705× | 6.588× to 6.842× | -0.3% | -1.6% to +1.1% |
| BFS Queue | 2.781× | 2.818× | 2.680× to 2.927× | -1.3% | -6.8% to +7.2% |
| BFS Bulk | 2.250× | 2.228× | 2.149× to 2.352× | +1.0% | -4.7% to +7.0% |
| GEMM Blocked | 2.138× | 2.145× | 2.095× to 2.167× | -0.3% | -1.4% to +0.7% |
| KMP | 1.762× | 1.761× | 1.737× to 1.776× | 0.0% | -0.4% to +0.5% |
| GEMM Cubic | 0.266× | 0.264× ✓ | 0.263× to 0.267× | +0.7% | -1.2% to +1.5% |
