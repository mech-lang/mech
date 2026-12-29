# MachSuite matched confidence intervals

Previous compiler `840011beba` and new compiler `f8362e0753` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.418× → 1.403× | +1.1% | 1/10 | 1.538× → 1.521× | +1.1% | 0/10 |
| Stock | 1.258× → 1.278× | -1.6% | 3/10 | 1.303× → 1.251× | +4.1% | 3/10 |
| Large | 1.170× → 1.137× | +2.8% | 3/10 | 1.170× → 1.203× | -2.7% | 3/10 |
| Optimization | 1.278× → 1.268× | +0.8% | 7/30 | 1.329× → 1.318× | +0.8% | 6/30 |
| Holdout | 3.705× → 3.702× | +0.1% | 1/9 | 3.728× → 3.712× | +0.4% | 1/9 |
| All 39 | 1.634× → 1.624× | +0.6% | 8/39 | 1.686× → 1.674× | +0.7% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.167× | 2.122× | 2.043× to 2.207× | +2.1% | -0.6% to +6.4% |
| SpMV ELLPACK, stock | 1.625× | 2.080× | 1.890× to 2.182× | -21.9% | -26.9% to -13.5% |
| MD Grid, small | 2.105× | 1.898× | 1.815× to 1.961× | +10.9% | -1.4% to +19.7% |
| SpMV CRS, stock | 1.993× | 1.883× | 1.646× to 2.110× | +5.8% | -15.3% to +28.1% |
| SpMV CRS, small | 1.798× | 1.688× | 1.545× to 1.857× | +6.5% | -6.5% to +19.6% |
| SpMV ELLPACK, small | 1.648× | 1.661× | 1.558× to 1.750× | -0.8% | -5.9% to +7.5% |
| MD Grid, stock | 1.651× | 1.630× | 1.451× to 1.668× | +1.3% | -9.0% to +14.4% |
| Needleman–Wunsch, small | 1.554× | 1.593× | 1.479× to 1.709× | -2.5% | -11.4% to +7.7% |
| MD KNN, small | 1.528× | 1.570× | 1.500× to 1.667× | -2.7% | -6.5% to +6.9% |
| MD Grid, large | 1.514× | 1.519× | 1.503× to 1.530× | -0.3% | -5.4% to +0.9% |
| Radix Sort, small | 1.492× | 1.493× | 1.479× to 1.517× | -0.1% | -2.1% to +2.0% |
| Backprop, small | 1.454× | 1.452× | 1.444× to 1.455× | +0.1% | -0.2% to +0.7% |
| Backprop, stock | 1.420× | 1.420× | 1.418× to 1.422× | 0.0% | -0.1% to +0.2% |
| Backprop, large | 1.410× | 1.412× | 1.411× to 1.414× | -0.2% | -0.3% to 0.0% |
| Stencil 2D, large | 1.363× | 1.351× | 1.316× to 1.372× | +0.9% | -2.4% to +3.9% |
| Stencil 3D, large | 1.274× | 1.288× | 1.263× to 1.318× | -1.1% | -3.0% to +0.8% |
| SpMV ELLPACK, large | 1.344× | 1.285× | 1.112× to 1.365× | +4.6% | -4.1% to +21.1% |
| Radix Sort, large | 1.308× | 1.283× | 1.273× to 1.316× | +1.9% | -0.5% to +3.3% |
| Radix Sort, stock | 1.185× | 1.186× | 1.174× to 1.202× | -0.1% | -1.5% to +0.9% |
| Merge Sort, small | 1.175× | 1.172× | 1.148× to 1.202× | +0.2% | -2.5% to +3.5% |
| SpMV CRS, large | 1.481× | 1.166× | 1.107× to 1.301× | +27.0% | -0.3% to +36.1% |
| MD KNN, stock | 1.069× | 1.059× | 1.033× to 1.091× | +0.9% | -3.1% to +3.8% |
| Stencil 2D, small | 0.991× | 1.009× | 0.974× to 1.056× | -1.8% | -7.6% to +4.5% |
| MD KNN, large | 0.924× | 0.940× ✓ | 0.914× to 0.953× | -1.7% | -3.9% to +1.2% |
| Stencil 3D, small | 0.881× | 0.866× ✓ | 0.800× to 0.948× | +1.7% | -8.3% to +13.1% |
| Merge Sort, stock | 0.836× | 0.835× ✓ | 0.828× to 0.845× | +0.1% | -1.0% to +2.0% |
| Needleman–Wunsch, stock | 0.802× | 0.800× ✓ | 0.793× to 0.808× | +0.3% | -0.8% to +1.1% |
| Merge Sort, large | 0.779× | 0.780× ✓ | 0.778× to 0.783× | -0.1% | -0.7% to +0.4% |
| Stencil 3D, stock | 0.711× | 0.721× ✓ | 0.706× to 0.732× | -1.3% | -3.3% to +0.9% |
| Needleman–Wunsch, large | 0.691× | 0.689× ✓ | 0.682× to 0.694× | +0.3% | -0.4% to +0.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.546× | 2.471× | 2.402× to 2.533× | +3.0% | +0.3% to +6.5% |
| Stencil 2D, small | 2.264× | 2.211× | 2.101× to 2.500× | +2.4% | -8.8% to +8.7% |
| SpMV ELLPACK, stock | 2.929× | 1.879× | 1.736× to 2.020× | +55.9% | +41.2% to +71.5% |
| MD Grid, small | 1.841× | 1.865× | 1.816× to 2.207× | -1.3% | -16.1% to +12.0% |
| Needleman–Wunsch, small | 1.793× | 1.796× | 1.750× to 1.837× | -0.2% | -3.7% to +3.3% |
| SpMV ELLPACK, small | 1.684× | 1.632× | 1.484× to 1.768× | +3.2% | -6.2% to +10.3% |
| Stencil 2D, large | 1.553× | 1.543× | 1.513× to 1.585× | +0.7% | -2.3% to +3.1% |
| MD Grid, stock | 1.539× | 1.520× | 1.402× to 1.658× | +1.3% | -13.9% to +17.2% |
| MD Grid, large | 1.507× | 1.507× | 1.490× to 1.523× | 0.0% | -0.9% to +1.2% |
| Radix Sort, small | 1.488× | 1.465× | 1.438× to 1.497× | +1.6% | -1.1% to +4.1% |
| SpMV CRS, small | 1.564× | 1.455× | 1.392× to 1.556× | +7.5% | 0.0% to +13.8% |
| Backprop, small | 1.446× | 1.449× | 1.436× to 1.451× | -0.2% | -0.5% to +0.7% |
| SpMV CRS, stock | 1.352× | 1.429× | 1.278× to 1.613× | -5.3% | -16.5% to +17.7% |
| Backprop, stock | 1.418× | 1.417× | 1.415× to 1.418× | +0.1% | 0.0% to +0.2% |
| SpMV ELLPACK, large | 1.118× | 1.411× | 1.304× to 1.524× | -20.8% | -26.0% to -16.0% |
| Backprop, large | 1.410× | 1.411× | 1.408× to 1.411× | 0.0% | -0.2% to +0.2% |
| SpMV CRS, large | 1.358× | 1.399× | 1.322× to 1.853× | -2.9% | -27.5% to +14.0% |
| MD KNN, small | 1.364× | 1.356× | 1.301× to 1.404× | +0.5% | -3.3% to +6.8% |
| Radix Sort, large | 1.323× | 1.325× | 1.316× to 1.331× | -0.1% | -0.6% to +0.2% |
| Stencil 3D, large | 1.301× | 1.307× | 1.284× to 1.323× | -0.5% | -1.7% to +1.2% |
| Radix Sort, stock | 1.215× | 1.219× | 1.207× to 1.233× | -0.3% | -1.4% to +0.6% |
| Stencil 3D, small | 1.187× | 1.200× | 1.154× to 1.256× | -1.1% | -7.5% to +6.7% |
| Merge Sort, small | 1.083× | 1.092× | 1.065× to 1.124× | -0.8% | -4.4% to +2.5% |
| MD KNN, stock | 1.059× | 1.076× | 1.045× to 1.100× | -1.6% | -3.6% to +0.5% |
| MD KNN, large | 0.907× | 0.916× ✓ | 0.900× to 0.929× | -1.0% | -2.8% to +1.3% |
| Needleman–Wunsch, stock | 0.905× | 0.896× ✓ | 0.883× to 0.909× | +1.0% | -0.2% to +2.1% |
| Merge Sort, stock | 0.816× | 0.814× ✓ | 0.807× to 0.825× | +0.2% | -1.0% to +1.1% |
| Needleman–Wunsch, large | 0.797× | 0.797× ✓ | 0.789× to 0.806× | -0.1% | -0.5% to +0.4% |
| Merge Sort, large | 0.773× | 0.772× ✓ | 0.770× to 0.774× | +0.1% | -0.3% to +0.5% |
| Stencil 3D, stock | 0.674× | 0.689× ✓ | 0.671× to 0.701× | -2.2% | -4.4% to +0.8% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.839× | 11.993× | 11.221× to 12.918× | -1.3% | -2.9% to +3.0% |
| FFT | 9.428× | 9.424× | 9.220× to 9.538× | 0.0% | -0.8% to +1.0% |
| Viterbi | 8.134× | 8.146× | 8.118× to 8.227× | -0.2% | -0.5% to +0.2% |
| FFT Transpose | 6.486× | 6.454× | 6.277× to 6.612× | +0.5% | -2.4% to +2.6% |
| BFS Queue | 3.776× | 3.757× | 3.596× to 3.825× | +0.5% | -2.8% to +3.1% |
| BFS Bulk | 3.127× | 3.075× | 3.000× to 3.172× | +1.7% | -2.0% to +5.2% |
| GEMM Blocked | 3.018× | 3.022× | 2.978× to 3.045× | -0.2% | -1.0% to +1.0% |
| KMP | 2.300× | 2.301× | 2.276× to 2.334× | 0.0% | -0.5% to +0.4% |
| GEMM Cubic | 0.272× | 0.274× ✓ | 0.273× to 0.278× | -0.4% | -2.0% to +0.2% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.777× | 16.056× | 14.288× to 16.443× | -1.7% | -4.7% to +1.0% |
| FFT | 9.310× | 9.293× | 9.129× to 9.415× | +0.2% | -0.6% to +0.9% |
| Viterbi | 8.163× | 8.160× | 8.135× to 8.223× | 0.0% | -0.3% to +0.3% |
| FFT Transpose | 6.456× | 6.345× | 6.292× to 6.545× | +1.7% | -2.2% to +3.6% |
| BFS Queue | 3.546× | 3.482× | 3.390× to 3.581× | +1.9% | -1.1% to +3.8% |
| GEMM Blocked | 2.876× | 2.874× | 2.822× to 2.890× | +0.1% | -0.6% to +1.4% |
| BFS Bulk | 2.803× | 2.768× | 2.706× to 2.826× | +1.3% | -1.9% to +5.0% |
| KMP | 2.324× | 2.324× | 2.277× to 2.342× | 0.0% | -0.3% to +0.3% |
| GEMM Cubic | 0.271× | 0.269× ✓ | 0.268× to 0.273× | +0.5% | -0.7% to +1.1% |
