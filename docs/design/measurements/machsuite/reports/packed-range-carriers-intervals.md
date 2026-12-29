# MachSuite matched confidence intervals

Previous compiler `bf73b5bcb7` and new compiler `d783ccff09` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.356× → 1.324× | +2.4% | 1/10 | 1.473× → 1.456× | +1.2% | 0/10 |
| Stock | 1.168× → 1.178× | -0.9% | 4/10 | 1.198× → 1.184× | +1.2% | 4/10 |
| Large | 1.086× → 1.080× | +0.6% | 3/10 | 1.142× → 1.154× | -1.0% | 3/10 |
| Optimization | 1.198× → 1.190× | +0.7% | 8/30 | 1.263× → 1.258× | +0.4% | 7/30 |
| Holdout | 3.207× → 3.188× | +0.6% | 1/9 | 3.130× → 3.149× | -0.6% | 1/9 |
| All 39 | 1.504× → 1.494× | +0.7% | 9/39 | 1.557× → 1.554× | +0.2% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.000× | 2.043× | 1.887× to 2.111× | -2.1% | -5.6% to +0.6% |
| SpMV ELLPACK, stock | 1.808× | 1.872× | 1.764× to 2.009× | -3.4% | -9.1% to +2.2% |
| MD Grid, small | 1.741× | 1.829× | 1.760× to 2.139× | -4.8% | -18.8% to +2.6% |
| SpMV CRS, stock | 1.722× | 1.801× | 1.426× to 1.968× | -4.4% | -12.7% to +1.8% |
| SpMV CRS, small | 1.657× | 1.671× | 1.559× to 1.743× | -0.9% | -7.9% to +6.4% |
| SpMV ELLPACK, small | 1.649× | 1.500× | 1.408× to 1.649× | +9.9% | -3.4% to +17.3% |
| Needleman–Wunsch, small | 1.631× | 1.493× | 1.419× to 1.620× | +9.2% | -0.1% to +13.7% |
| Radix Sort, small | 1.488× | 1.477× | 1.458× to 1.503× | +0.8% | -0.9% to +2.2% |
| MD KNN, small | 1.507× | 1.451× | 1.411× to 1.500× | +3.9% | -1.0% to +9.4% |
| MD Grid, large | 1.444× | 1.405× | 1.386× to 1.416× | +2.8% | +1.5% to +4.4% |
| Stencil 3D, large | 1.322× | 1.334× | 1.308× to 1.374× | -0.9% | -4.1% to +2.5% |
| MD Grid, stock | 1.325× | 1.325× | 1.290× to 1.529× | -0.1% | -14.9% to +17.7% |
| Stencil 2D, large | 1.307× | 1.303× | 1.278× to 1.337× | +0.3% | -1.8% to +3.2% |
| Radix Sort, large | 1.306× | 1.290× | 1.280× to 1.304× | +1.2% | -0.2% to +2.7% |
| SpMV ELLPACK, large | 1.302× | 1.281× | 1.159× to 1.398× | +1.6% | -6.1% to +12.8% |
| Radix Sort, stock | 1.178× | 1.183× | 1.164× to 1.196× | -0.4% | -1.5% to +1.1% |
| Merge Sort, small | 1.192× | 1.157× | 1.116× to 1.180× | +3.1% | -0.7% to +6.2% |
| SpMV CRS, large | 1.124× | 1.115× | 1.038× to 1.162× | +0.8% | -3.0% to +7.2% |
| Backprop, small | 1.100× | 1.096× | 1.091× to 1.101× | +0.4% | -0.3% to +0.9% |
| Backprop, stock | 1.053× | 1.053× | 1.049× to 1.055× | 0.0% | -0.3% to +0.5% |
| Stencil 2D, small | 1.064× | 1.046× | 0.965× to 1.105× | +1.8% | -4.1% to +10.4% |
| Backprop, large | 1.042× | 1.045× | 1.042× to 1.046× | -0.2% | -0.4% to +0.1% |
| MD KNN, stock | 0.909× | 0.912× ✓ | 0.882× to 0.957× | -0.3% | -5.0% to +2.7% |
| Stencil 3D, small | 0.868× | 0.853× ✓ | 0.785× to 0.927× | +1.8% | -7.4% to +11.1% |
| MD KNN, large | 0.855× | 0.851× ✓ | 0.840× to 0.875× | +0.5% | -3.3% to +4.6% |
| Merge Sort, stock | 0.843× | 0.843× ✓ | 0.831× to 0.852× | -0.1% | -1.2% to +1.8% |
| Needleman–Wunsch, stock | 0.790× | 0.793× ✓ | 0.780× to 0.804× | -0.4% | -1.8% to +1.6% |
| Merge Sort, large | 0.779× | 0.780× ✓ | 0.776× to 0.783× | -0.1% | -0.6% to +0.4% |
| Stencil 3D, stock | 0.763× | 0.745× ✓ | 0.724× to 0.761× | +2.4% | +0.2% to +7.0% |
| Needleman–Wunsch, large | 0.690× | 0.693× ✓ | 0.686× to 0.700× | -0.5% | -1.3% to 0.0% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.389× | 2.445× | 2.071× to 2.667× | -2.3% | -8.5% to +4.6% |
| Stencil 2D, stock | 2.393× | 2.402× | 2.323× to 2.500× | -0.4% | -4.0% to +4.5% |
| SpMV ELLPACK, stock | 2.158× | 2.074× | 1.818× to 2.660× | +4.0% | -18.6% to +29.4% |
| Needleman–Wunsch, small | 1.738× | 1.723× | 1.691× to 1.771× | +0.9% | -3.1% to +3.4% |
| MD Grid, small | 1.673× | 1.695× | 1.648× to 1.850× | -1.3% | -10.1% to +9.4% |
| SpMV CRS, large | 1.413× | 1.647× | 1.401× to 1.960× | -14.2% | -27.5% to +2.2% |
| SpMV CRS, small | 1.673× | 1.564× | 1.483× to 1.685× | +6.9% | -2.2% to +11.9% |
| Stencil 2D, large | 1.538× | 1.528× | 1.506× to 1.579× | +0.7% | -1.9% to +2.1% |
| SpMV ELLPACK, small | 1.559× | 1.526× | 1.434× to 1.637× | +2.2% | -4.4% to +9.3% |
| Radix Sort, small | 1.478× | 1.471× | 1.451× to 1.491× | +0.5% | -1.2% to +2.6% |
| SpMV ELLPACK, large | 1.474× | 1.434× | 1.362× to 1.521× | +2.8% | -3.9% to +8.9% |
| MD Grid, stock | 1.482× | 1.431× | 1.219× to 1.503× | +3.6% | -11.1% to +21.2% |
| MD Grid, large | 1.405× | 1.398× | 1.378× to 1.413× | +0.5% | -12.2% to +2.2% |
| Radix Sort, large | 1.325× | 1.323× | 1.314× to 1.330× | +0.2% | -0.3% to +0.8% |
| Stencil 3D, large | 1.316× | 1.304× | 1.279× to 1.332× | +0.9% | -1.6% to +2.1% |
| MD KNN, small | 1.248× | 1.271× | 1.209× to 1.318× | -1.8% | -6.3% to +3.1% |
| SpMV CRS, stock | 1.269× | 1.240× | 1.174× to 1.412× | +2.3% | -10.8% to +9.4% |
| Radix Sort, stock | 1.218× | 1.215× | 1.197× to 1.231× | +0.2% | -1.3% to +2.2% |
| Stencil 3D, small | 1.231× | 1.129× | 1.073× to 1.205× | +9.1% | -1.0% to +15.9% |
| Merge Sort, small | 1.077× | 1.100× | 1.071× to 1.121× | -2.1% | -5.3% to +0.8% |
| Backprop, small | 1.084× | 1.081× | 1.069× to 1.091× | +0.3% | -0.9% to +1.5% |
| Backprop, stock | 1.055× | 1.055× | 1.053× to 1.057× | 0.0% | -0.3% to +4.0% |
| Backprop, large | 1.046× | 1.044× | 1.042× to 1.046× | +0.1% | -0.2% to +0.5% |
| MD KNN, stock | 0.960× | 0.949× ✓ | 0.930× to 0.971× | +1.2% | -1.8% to +4.2% |
| Needleman–Wunsch, stock | 0.888× | 0.888× ✓ | 0.878× to 0.901× | -0.1% | -1.6% to +0.6% |
| Merge Sort, stock | 0.813× | 0.803× ✓ | 0.797× to 0.818× | +1.3% | -0.7% to +2.3% |
| Needleman–Wunsch, large | 0.796× | 0.795× ✓ | 0.789× to 0.801× | +0.1% | -0.4% to +0.6% |
| Merge Sort, large | 0.773× | 0.775× ✓ | 0.772× to 0.777× | -0.3% | -0.7% to +0.3% |
| MD KNN, large | 0.747× | 0.746× ✓ | 0.737× to 0.757× | +0.1% | -1.6% to +2.0% |
| Stencil 3D, stock | 0.705× | 0.707× ✓ | 0.687× to 0.724× | -0.2% | -2.6% to +3.3% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.357× | 9.371× | 9.248× to 9.558× | -0.1% | -1.2% to +1.0% |
| AES | 8.980× | 8.780× | 7.794× to 9.572× | +2.3% | -0.3% to +4.8% |
| Viterbi | 8.180× | 8.174× | 8.123× to 8.334× | +0.1% | -0.3% to +0.7% |
| FFT Transpose | 6.455× | 6.442× | 6.343× to 6.570× | +0.2% | -1.6% to +1.4% |
| BFS Queue | 2.902× | 2.823× | 2.711× to 2.995× | +2.8% | -4.0% to +6.8% |
| GEMM Blocked | 2.468× | 2.439× | 2.416× to 2.468× | +1.2% | -0.6% to +1.6% |
| BFS Bulk | 2.336× | 2.363× | 2.306× to 2.471× | -1.1% | -4.0% to +0.9% |
| KMP | 1.761× | 1.764× | 1.730× to 1.795× | -0.2% | -2.1% to +1.1% |
| GEMM Cubic | 0.275× | 0.274× ✓ | 0.270× to 0.277× | +0.3% | -0.9% to +1.2% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.854× | 10.105× | 9.333× to 10.993× | -2.5% | -4.8% to 0.0% |
| FFT | 9.397× | 9.457× | 9.275× to 9.533× | -0.6% | -1.7% to +0.7% |
| Viterbi | 8.156× | 8.172× | 8.113× to 8.396× | -0.2% | -0.6% to +0.3% |
| FFT Transpose | 6.354× | 6.281× | 6.219× to 6.423× | +1.2% | -0.1% to +2.5% |
| BFS Queue | 2.553× | 2.562× | 2.453× to 2.694× | -0.4% | -6.0% to +6.8% |
| GEMM Blocked | 2.290× | 2.294× | 2.183× to 2.330× | -0.2% | -1.4% to +0.8% |
| BFS Bulk | 2.198× | 2.206× | 2.134× to 2.270× | -0.4% | -3.4% to +3.3% |
| KMP | 1.754× | 1.787× | 1.725× to 1.796× | -1.8% | -3.7% to +0.1% |
| GEMM Cubic | 0.267× | 0.268× ✓ | 0.265× to 0.272× | -0.4% | -2.2% to +0.9% |
