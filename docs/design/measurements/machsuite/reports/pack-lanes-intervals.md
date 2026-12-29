# MachSuite matched confidence intervals

Previous compiler `84e788fe10` and new compiler `fd726ea401` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.458× → 1.443× | +1.1% | 1/10 | 1.672× → 1.658× | +0.8% | 0/10 |
| Stock | 1.403× → 1.326× | +5.8% | 3/10 | 1.360× → 1.424× | -4.5% | 3/10 |
| Large | 1.276× → 1.239× | +3.0% | 2/10 | 1.327× → 1.275× | +4.1% | 2/10 |
| Optimization | 1.377× → 1.333× | +3.3% | 6/30 | 1.445× → 1.444× | +0.1% | 5/30 |
| Holdout | 3.698× → 3.694× | +0.1% | 1/9 | 3.666× → 3.661× | +0.1% | 1/9 |
| All 39 | 1.730× → 1.687× | +2.5% | 7/39 | 1.792× → 1.790× | +0.1% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.313× | 2.275× | 2.221× to 2.410× | +1.6% | -3.8% to +4.7% |
| MD Grid, small | 2.145× | 2.067× | 2.011× to 2.122× | +3.8% | 0.0% to +13.6% |
| Radix Sort, small | 2.002× | 2.003× | 1.973× to 2.047× | -0.1% | -1.7% to +1.2% |
| Radix Sort, large | 1.845× | 1.845× | 1.831× to 1.859× | 0.0% | -1.1% to +0.5% |
| MD Grid, stock | 1.739× | 1.821× | 1.685× to 1.856× | -4.5% | -8.8% to +4.3% |
| SpMV CRS, stock | 1.687× | 1.746× | 1.666× to 1.842× | -3.4% | -11.3% to +4.0% |
| Radix Sort, stock | 1.694× | 1.702× | 1.682× to 1.739× | -0.5% | -1.6% to +0.9% |
| Backprop, small | 1.655× | 1.651× | 1.648× to 1.669× | +0.3% | -0.8% to +0.9% |
| Backprop, stock | 1.639× | 1.639× | 1.636× to 1.642× | 0.0% | -0.2% to +0.3% |
| Backprop, large | 1.634× | 1.634× | 1.632× to 1.636× | 0.0% | -0.2% to +0.1% |
| MD KNN, small | 1.648× | 1.577× | 1.517× to 1.633× | +4.5% | +0.9% to +8.3% |
| MD Grid, large | 1.601× | 1.573× | 1.542× to 1.670× | +1.7% | -4.4% to +7.8% |
| SpMV CRS, small | 1.577× | 1.561× | 1.486× to 1.682× | +1.0% | -7.4% to +9.0% |
| SpMV ELLPACK, stock | 2.725× | 1.517× | 1.365× to 1.655× | +79.7% | +68.8% to +94.6% |
| SpMV ELLPACK, small | 1.486× | 1.514× | 1.444× to 1.585× | -1.9% | -7.2% to +5.8% |
| Needleman–Wunsch, small | 1.385× | 1.399× | 1.377× to 1.433× | -1.0% | -4.1% to +0.9% |
| Stencil 2D, large | 1.368× | 1.378× | 1.356× to 1.406× | -0.7% | -2.2% to +0.9% |
| Stencil 3D, large | 1.314× | 1.321× | 1.301× to 1.339× | -0.5% | -2.4% to +1.5% |
| SpMV ELLPACK, large | 1.447× | 1.275× | 1.194× to 1.363× | +13.5% | +6.5% to +21.7% |
| SpMV CRS, large | 1.394× | 1.231× | 1.165× to 1.519× | +13.3% | -5.1% to +35.3% |
| Merge Sort, small | 1.164× | 1.167× | 1.136× to 1.184× | -0.3% | -2.5% to +2.8% |
| MD KNN, large | 1.202× | 1.159× | 1.134× to 1.197× | +3.7% | +0.5% to +6.3% |
| MD KNN, stock | 1.204× | 1.147× | 1.105× to 1.181× | +5.0% | +2.1% to +7.8% |
| Stencil 2D, small | 1.047× | 1.065× | 0.991× to 1.173× | -1.8% | -10.3% to +4.6% |
| Stencil 3D, small | 0.941× | 0.881× ✓ | 0.851× to 0.922× | +6.8% | +0.8% to +12.0% |
| Merge Sort, stock | 0.828× | 0.827× ✓ | 0.812× to 0.846× | +0.1% | -2.0% to +1.6% |
| Needleman–Wunsch, stock | 0.793× | 0.799× ✓ | 0.782× to 0.810× | -0.8% | -1.8% to +1.4% |
| Merge Sort, large | 0.775× | 0.774× ✓ | 0.771× to 0.778× | +0.2% | -0.4% to +0.6% |
| Stencil 3D, stock | 0.727× | 0.725× ✓ | 0.713× to 0.737× | +0.2% | -3.1% to +2.6% |
| Needleman–Wunsch, large | 0.701× | 0.701× ✓ | 0.686× to 0.707× | 0.0% | -0.9% to +2.2% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.863× | 2.774× | 2.588× to 2.979× | -32.9% | -37.5% to -28.0% |
| Stencil 2D, stock | 2.716× | 2.725× | 2.675× to 2.863× | -0.3% | -2.4% to +1.9% |
| Stencil 2D, small | 2.500× | 2.500× | 2.314× to 2.762× | 0.0% | -5.3% to +10.3% |
| MD Grid, small | 2.076× | 2.034× | 1.983× to 2.074× | +2.1% | -1.4% to +7.4% |
| Radix Sort, small | 2.009× | 1.993× | 1.973× to 2.026× | +0.8% | -0.9% to +2.3% |
| Radix Sort, large | 1.865× | 1.866× | 1.850× to 1.875× | -0.1% | -0.5% to +0.5% |
| Radix Sort, stock | 1.789× | 1.793× | 1.769× to 1.825× | -0.3% | -1.3% to +0.9% |
| Needleman–Wunsch, small | 1.779× | 1.779× | 1.722× to 1.885× | 0.0% | -5.7% to +5.7% |
| MD Grid, stock | 1.631× | 1.723× | 1.619× to 1.807× | -5.3% | -9.7% to +2.3% |
| Backprop, small | 1.653× | 1.648× | 1.644× to 1.657× | +0.3% | -0.3% to +1.1% |
| Backprop, stock | 1.646× | 1.645× | 1.641× to 1.647× | +0.1% | -0.1% to +0.4% |
| Backprop, large | 1.633× | 1.635× | 1.633× to 1.636× | -0.1% | -0.2% to +0.2% |
| SpMV CRS, small | 1.519× | 1.629× | 1.500× to 1.780× | -6.8% | -10.2% to +9.5% |
| Stencil 2D, large | 1.624× | 1.596× | 1.572× to 1.618× | +1.7% | -0.1% to +3.4% |
| MD Grid, large | 1.671× | 1.578× | 1.534× to 1.677× | +5.9% | -4.9% to +9.1% |
| SpMV CRS, large | 1.627× | 1.571× | 1.528× to 1.657× | +3.6% | -1.3% to +15.0% |
| SpMV ELLPACK, small | 1.587× | 1.569× | 1.518× to 1.731× | +1.1% | -5.2% to +5.5% |
| SpMV CRS, stock | 1.363× | 1.471× | 1.353× to 1.749× | -7.4% | -22.1% to +4.9% |
| MD KNN, small | 1.566× | 1.457× | 1.394× to 1.516× | +7.4% | +2.1% to +11.9% |
| Stencil 3D, small | 1.338× | 1.324× | 1.226× to 1.394× | +1.0% | -3.9% to +8.8% |
| Stencil 3D, large | 1.298× | 1.315× | 1.289× to 1.330× | -1.3% | -2.7% to +0.9% |
| MD KNN, stock | 1.307× | 1.230× | 1.207× to 1.250× | +6.3% | +4.4% to +7.7% |
| SpMV ELLPACK, large | 1.476× | 1.164× | 1.091× to 1.219× | +26.7% | +21.0% to +34.1% |
| MD KNN, large | 1.167× | 1.087× | 1.081× to 1.103× | +7.4% | +5.4% to +8.5% |
| Merge Sort, small | 1.102× | 1.072× | 1.050× to 1.099× | +2.8% | -1.1% to +5.9% |
| Needleman–Wunsch, stock | 0.894× | 0.903× ✓ | 0.882× to 0.911× | -0.9% | -2.0% to +1.1% |
| Merge Sort, stock | 0.823× | 0.807× ✓ | 0.796× to 0.819× | +2.0% | +0.7% to +3.4% |
| Merge Sort, large | 0.769× | 0.768× ✓ | 0.765× to 0.772× | +0.2% | -0.6% to +0.6% |
| Needleman–Wunsch, large | 0.735× | 0.735× ✓ | 0.723× to 0.746× | 0.0% | -0.9% to +0.6% |
| Stencil 3D, stock | 0.681× | 0.676× ✓ | 0.661× to 0.690× | +0.7% | -2.5% to +4.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 12.322× | 12.528× | 11.378× to 13.000× | -1.7% | -4.9% to +1.0% |
| FFT | 9.123× | 9.197× | 8.971× to 9.346× | -0.8% | -1.9% to +2.6% |
| Viterbi | 8.633× | 8.627× | 8.392× to 8.689× | +0.1% | -0.1% to +0.3% |
| FFT Transpose | 6.584× | 6.496× | 6.366× to 6.613× | +1.4% | -1.2% to +3.5% |
| BFS Queue | 3.690× | 3.708× | 3.593× to 3.791× | -0.5% | -3.3% to +2.8% |
| BFS Bulk | 3.047× | 2.991× | 2.887× to 3.067× | +1.9% | -3.6% to +6.2% |
| GEMM Blocked | 2.948× | 2.958× | 2.902× to 3.021× | -0.3% | -2.6% to +0.9% |
| KMP | 2.251× | 2.238× | 2.151× to 2.311× | +0.6% | -2.5% to +2.8% |
| GEMM Cubic | 0.271× | 0.270× ✓ | 0.265× to 0.274× | +0.3% | -1.3% to +1.9% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.389× | 15.111× | 14.667× to 15.867× | +1.8% | -2.5% to +5.5% |
| FFT | 9.075× | 9.126× | 8.940× to 9.408× | -0.6% | -2.1% to +1.8% |
| Viterbi | 8.647× | 8.674× | 8.465× to 8.792× | -0.3% | -0.5% to +0.1% |
| FFT Transpose | 6.387× | 6.397× | 6.275× to 6.565× | -0.2% | -1.8% to +1.3% |
| BFS Queue | 3.477× | 3.473× | 3.374× to 3.661× | +0.1% | -3.7% to +4.4% |
| GEMM Blocked | 2.786× | 2.776× | 2.684× to 2.807× | +0.4% | -1.6% to +3.7% |
| BFS Bulk | 2.706× | 2.732× | 2.671× to 2.811× | -1.0% | -3.6% to +2.3% |
| KMP | 2.239× | 2.206× | 2.135× to 2.275× | +1.5% | -1.1% to +4.2% |
| GEMM Cubic | 0.264× | 0.266× ✓ | 0.262× to 0.268× | -0.5% | -1.6% to +1.8% |
