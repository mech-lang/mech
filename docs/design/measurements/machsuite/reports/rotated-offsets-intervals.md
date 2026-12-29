# MachSuite matched confidence intervals

Previous compiler `54ac4bcea9` and new compiler `24f58af79b` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.384× → 1.392× | -0.6% | 1/10 | 1.517× → 1.486× | +2.1% | 0/10 |
| Stock | 1.215× → 1.193× | +1.8% | 3/10 | 1.267× → 1.256× | +0.8% | 3/10 |
| Large | 1.139× → 1.133× | +0.6% | 3/10 | 1.214× → 1.214× | 0.0% | 3/10 |
| Optimization | 1.242× → 1.234× | +0.6% | 7/30 | 1.326× → 1.313× | +1.0% | 6/30 |
| Holdout | 3.578× → 3.571× | +0.2% | 1/9 | 3.510× → 3.502× | +0.2% | 1/9 |
| All 39 | 1.585× → 1.577× | +0.5% | 8/39 | 1.660× → 1.647× | +0.8% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| MD Grid, small | 1.844× | 1.883× | 1.810× to 2.111× | -2.1% | -12.4% to +3.9% |
| Stencil 2D, stock | 1.893× | 1.881× | 1.677× to 2.025× | +0.6% | -1.9% to +4.4% |
| SpMV CRS, stock | 1.992× | 1.787× | 1.672× to 2.048× | +11.5% | -5.0% to +23.3% |
| MD KNN, small | 1.578× | 1.621× | 1.573× to 1.669× | -2.6% | -6.1% to +2.2% |
| MD Grid, stock | 1.501× | 1.590× | 1.445× to 1.679× | -5.6% | -11.6% to +9.1% |
| Needleman–Wunsch, small | 1.573× | 1.571× | 1.422× to 1.628× | +0.1% | -8.8% to +11.4% |
| SpMV CRS, small | 1.575× | 1.560× | 1.470× to 1.688× | +1.0% | -9.1% to +6.1% |
| SpMV ELLPACK, small | 1.527× | 1.555× | 1.474× to 1.671× | -1.8% | -9.1% to +3.3% |
| MD Grid, large | 1.513× | 1.515× | 1.351× to 1.529× | -0.2% | -11.0% to +11.4% |
| Radix Sort, small | 1.579× | 1.507× | 1.485× to 1.537× | +4.8% | +2.7% to +6.4% |
| Backprop, small | 1.444× | 1.440× | 1.437× to 1.454× | +0.2% | -0.8% to +1.4% |
| Backprop, stock | 1.417× | 1.417× | 1.415× to 1.421× | 0.0% | -0.3% to +0.3% |
| Backprop, large | 1.410× | 1.408× | 1.405× to 1.410× | +0.1% | -0.1% to +0.4% |
| SpMV ELLPACK, stock | 1.472× | 1.352× | 1.250× to 1.492× | +8.9% | +1.7% to +16.4% |
| SpMV ELLPACK, large | 1.300× | 1.316× | 1.168× to 1.388× | -1.2% | -7.8% to +9.3% |
| Stencil 3D, large | 1.310× | 1.314× | 1.286× to 1.360× | -0.3% | -3.2% to +1.4% |
| Radix Sort, large | 1.371× | 1.307× | 1.299× to 1.326× | +4.8% | +3.2% to +5.7% |
| Stencil 2D, large | 1.272× | 1.296× | 1.278× to 1.321× | -1.9% | -3.2% to -0.1% |
| Merge Sort, small | 1.127× | 1.186× | 1.130× to 1.222× | -5.0% | -8.3% to +0.5% |
| Radix Sort, stock | 1.239× | 1.185× | 1.165× to 1.207× | +4.6% | +2.7% to +6.0% |
| SpMV CRS, large | 1.169× | 1.125× | 1.076× to 1.198× | +4.0% | -6.2% to +8.1% |
| Stencil 2D, small | 1.038× | 1.029× | 0.981× to 1.157× | +0.9% | -8.5% to +5.7% |
| MD KNN, stock | 1.036× | 1.021× | 0.983× to 1.056× | +1.4% | -2.0% to +7.0% |
| MD KNN, large | 0.922× | 0.917× ✓ | 0.901× to 0.936× | +0.5% | -2.1% to +3.7% |
| Stencil 3D, small | 0.879× | 0.886× ✓ | 0.806× to 0.939× | -0.9% | -8.2% to +7.4% |
| Merge Sort, stock | 0.817× | 0.822× ✓ | 0.813× to 0.836× | -0.7% | -2.1% to +0.5% |
| Needleman–Wunsch, stock | 0.780× | 0.782× ✓ | 0.773× to 0.792× | -0.3% | -1.5% to +1.7% |
| Merge Sort, large | 0.777× | 0.776× ✓ | 0.773× to 0.778× | +0.1% | -0.6% to +0.7% |
| Stencil 3D, stock | 0.726× | 0.732× ✓ | 0.713× to 0.812× | -0.9% | -8.8% to +3.1% |
| Needleman–Wunsch, large | 0.695× | 0.696× ✓ | 0.690× to 0.703× | -0.2% | -1.1% to +0.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.347× | 2.430× | 2.318× to 2.496× | -3.4% | -5.0% to -0.7% |
| Stencil 2D, small | 2.305× | 2.278× | 2.100× to 2.412× | +1.2% | -9.3% to +6.1% |
| SpMV ELLPACK, stock | 1.808× | 1.846× | 1.761× to 1.940× | -2.1% | -7.3% to +5.4% |
| MD Grid, small | 1.854× | 1.808× | 1.784× to 1.975× | +2.6% | -4.7% to +15.3% |
| SpMV CRS, stock | 1.757× | 1.728× | 1.661× to 1.820× | +1.7% | -3.3% to +4.6% |
| Needleman–Wunsch, small | 1.699× | 1.712× | 1.672× to 1.744× | -0.7% | -2.7% to +1.4% |
| SpMV CRS, large | 1.493× | 1.557× | 1.486× to 1.614× | -4.1% | -8.5% to +1.4% |
| SpMV CRS, small | 1.556× | 1.518× | 1.358× to 1.653× | +2.5% | -1.2% to +13.1% |
| Stencil 2D, large | 1.525× | 1.510× | 1.495× to 1.539× | +1.0% | -0.8% to +2.4% |
| SpMV ELLPACK, large | 1.463× | 1.494× | 1.417× to 1.879× | -2.0% | -22.5% to +5.5% |
| MD Grid, large | 1.503× | 1.485× | 1.312× to 1.515× | +1.2% | -3.3% to +14.1% |
| SpMV ELLPACK, small | 1.578× | 1.473× | 1.323× to 1.660× | +7.1% | -4.3% to +12.2% |
| MD Grid, stock | 1.497× | 1.457× | 1.410× to 1.652× | +2.8% | -11.5% to +12.8% |
| Radix Sort, small | 1.558× | 1.439× | 1.428× to 1.473× | +8.2% | +5.3% to +10.3% |
| Backprop, small | 1.434× | 1.432× | 1.426× to 1.437× | +0.2% | -0.3% to +0.6% |
| Backprop, stock | 1.417× | 1.415× | 1.412× to 1.418× | +0.2% | -0.1% to +0.4% |
| Backprop, large | 1.407× | 1.406× | 1.404× to 1.408× | 0.0% | -0.1% to +0.3% |
| MD KNN, small | 1.318× | 1.326× | 1.254× to 1.408× | -0.6% | -7.6% to +7.1% |
| Radix Sort, large | 1.377× | 1.325× | 1.320× to 1.330× | +3.9% | +3.1% to +5.1% |
| Stencil 3D, large | 1.304× | 1.304× | 1.281× to 1.321× | 0.0% | -1.0% to +2.0% |
| Radix Sort, stock | 1.300× | 1.222× | 1.204× to 1.239× | +6.4% | +4.7% to +7.9% |
| Stencil 3D, small | 1.142× | 1.142× | 1.064× to 1.216× | 0.0% | -6.5% to +7.0% |
| Merge Sort, small | 1.077× | 1.065× | 1.047× to 1.075× | +1.1% | -2.2% to +4.5% |
| MD KNN, stock | 1.060× | 1.040× | 1.020× to 1.075× | +1.9% | -1.3% to +3.9% |
| MD KNN, large | 0.896× | 0.891× ✓ | 0.880× to 0.909× | +0.6% | -1.9% to +2.0% |
| Needleman–Wunsch, stock | 0.878× | 0.875× ✓ | 0.869× to 0.889× | +0.2% | -1.0% to +1.5% |
| Merge Sort, stock | 0.809× | 0.801× ✓ | 0.794× to 0.815× | +1.0% | -1.4% to +2.6% |
| Needleman–Wunsch, large | 0.793× | 0.796× ✓ | 0.789× to 0.804× | -0.3% | -0.9% to +0.3% |
| Merge Sort, large | 0.771× | 0.772× ✓ | 0.769× to 0.774× | -0.2% | -0.4% to +0.3% |
| Stencil 3D, stock | 0.688× | 0.688× ✓ | 0.678× to 0.698× | 0.0% | -2.4% to +2.2% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.386× | 9.278× | 9.049× to 9.633× | +1.2% | -1.8% to +2.9% |
| AES | 8.946× | 9.004× | 8.075× to 9.558× | -0.6% | -4.5% to +4.5% |
| Viterbi | 8.427× | 8.429× | 8.341× to 8.500× | 0.0% | -1.0% to +0.6% |
| FFT Transpose | 6.770× | 6.695× | 6.514× to 6.864× | +1.1% | -2.5% to +3.4% |
| BFS Queue | 3.670× | 3.707× | 3.589× to 3.802× | -1.0% | -4.4% to +2.2% |
| BFS Bulk | 3.048× | 3.026× | 2.931× to 3.130× | +0.7% | -1.6% to +5.6% |
| GEMM Blocked | 2.950× | 2.939× | 2.866× to 3.008× | +0.4% | -1.7% to +2.8% |
| KMP | 2.266× | 2.264× | 2.197× to 2.326× | +0.1% | -1.2% to +3.7% |
| GEMM Cubic | 0.268× | 0.268× ✓ | 0.264× to 0.270× | +0.2% | -0.9% to +2.0% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.970× | 9.756× | 9.400× to 10.802× | +2.2% | -2.4% to +4.9% |
| FFT | 9.277× | 9.238× | 9.070× to 9.450× | +0.4% | -1.6% to +2.6% |
| Viterbi | 8.495× | 8.540× | 8.386× to 8.693× | -0.5% | -1.2% to +1.2% |
| FFT Transpose | 6.558× | 6.682× | 6.505× to 6.825× | -1.9% | -4.3% to +2.8% |
| BFS Queue | 3.472× | 3.467× | 3.383× to 3.576× | +0.1% | -3.1% to +2.9% |
| GEMM Blocked | 2.777× | 2.762× | 2.738× to 2.861× | +0.5% | -2.5% to +2.0% |
| BFS Bulk | 2.641× | 2.623× | 2.560× to 2.708× | +0.7% | -2.5% to +3.6% |
| KMP | 2.327× | 2.322× | 2.227× to 2.382× | +0.3% | -2.4% to +2.8% |
| GEMM Cubic | 0.265× | 0.264× ✓ | 0.260× to 0.267× | +0.3% | -1.5% to +1.7% |
