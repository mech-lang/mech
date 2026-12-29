# MachSuite matched confidence intervals

Previous compiler `15c40902f2` and new compiler `4fc47b3ecd` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.535× → 1.525× | +0.6% | 1/10 | 1.663× → 1.678× | -0.9% | 0/10 |
| Stock | 1.376× → 1.378× | -0.2% | 2/10 | 1.485× → 1.472× | +0.9% | 2/10 |
| Large | 1.382× → 1.368× | +1.0% | 1/10 | 1.368× → 1.359× | +0.7% | 1/10 |
| Optimization | 1.429× → 1.422× | +0.5% | 4/30 | 1.501× → 1.497× | +0.2% | 3/30 |
| Holdout | 3.509× → 3.491× | +0.5% | 1/9 | 3.506× → 3.510× | -0.1% | 1/9 |
| All 39 | 1.758× → 1.749× | +0.5% | 5/39 | 1.825× → 1.822× | +0.2% | 4/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.284× | 2.358× | 2.220× to 2.443× | -3.1% | -5.8% to -0.5% |
| MD Grid, small | 2.070× | 2.134× | 2.059× to 2.206× | -3.0% | -6.5% to +2.8% |
| SpMV ELLPACK, large | 2.064× | 2.070× | 1.948× to 2.227× | -0.3% | -9.6% to +5.5% |
| Radix Sort, small | 2.018× | 2.037× | 2.008× to 2.050× | -0.9% | -2.3% to +0.7% |
| Radix Sort, large | 1.839× | 1.835× | 1.822× to 1.848× | +0.2% | -0.3% to +1.0% |
| MD KNN, small | 1.797× | 1.826× | 1.736× to 1.905× | -1.6% | -6.1% to +3.3% |
| MD Grid, stock | 1.704× | 1.732× | 1.682× to 1.789× | -1.6% | -6.7% to +4.3% |
| SpMV CRS, stock | 1.598× | 1.721× | 1.497× to 1.798× | -7.2% | -11.2% to +2.0% |
| Radix Sort, stock | 1.707× | 1.694× | 1.656× to 1.738× | +0.8% | -1.2% to +3.2% |
| MD Grid, large | 1.687× | 1.671× | 1.561× to 1.682× | +1.0% | -1.0% to +7.9% |
| Backprop, small | 1.651× | 1.651× | 1.648× to 1.661× | 0.0% | -0.6% to +0.2% |
| Backprop, stock | 1.642× | 1.640× | 1.638× to 1.643× | +0.1% | -0.1% to +0.3% |
| Backprop, large | 1.634× | 1.636× | 1.633× to 1.638× | -0.1% | -0.3% to +0.1% |
| SpMV ELLPACK, small | 1.676× | 1.609× | 1.494× to 1.800× | +4.2% | -6.2% to +11.9% |
| SpMV ELLPACK, stock | 1.673× | 1.597× | 1.442× to 1.717× | +4.8% | -7.9% to +25.4% |
| SpMV CRS, small | 1.651× | 1.546× | 1.455× to 1.693× | +6.8% | -1.8% to +14.8% |
| Merge Sort, small | 1.536× | 1.506× | 1.464× to 1.526× | +2.0% | 0.0% to +7.0% |
| Stencil 2D, large | 1.424× | 1.377× | 1.353× to 1.402× | +3.4% | +0.7% to +6.1% |
| Needleman–Wunsch, small | 1.402× | 1.372× | 1.339× to 1.407× | +2.2% | -1.9% to +5.9% |
| Stencil 3D, large | 1.321× | 1.296× | 1.278× to 1.330× | +2.0% | -1.8% to +4.0% |
| SpMV CRS, large | 1.266× | 1.251× | 1.176× to 1.602× | +1.2% | -21.3% to +19.4% |
| MD KNN, large | 1.220× | 1.221× | 1.210× to 1.263× | -0.1% | -3.6% to +2.3% |
| Merge Sort, stock | 1.228× | 1.180× | 1.159× to 1.195× | +4.1% | +2.6% to +5.8% |
| Merge Sort, large | 1.183× | 1.161× | 1.158× to 1.163× | +1.9% | +1.5% to +2.2% |
| MD KNN, stock | 1.162× | 1.157× | 1.141× to 1.176× | +0.4% | -2.5% to +3.2% |
| Stencil 2D, small | 1.098× | 1.079× | 1.019× to 1.208× | +1.8% | -7.5% to +7.4% |
| Stencil 3D, small | 0.894× | 0.939× ✓ | 0.912× to 0.985× | -4.8% | -9.7% to 0.0% |
| Needleman–Wunsch, stock | 0.799× | 0.797× ✓ | 0.783× to 0.817× | +0.3% | -1.7% to +1.6% |
| Stencil 3D, stock | 0.729× | 0.726× ✓ | 0.707× to 0.742× | +0.4% | -2.4% to +4.1% |
| Needleman–Wunsch, large | 0.705× | 0.699× ✓ | 0.693× to 0.709× | +0.9% | 0.0% to +1.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.750× | 2.792× | 2.719× to 2.897× | -1.5% | -3.5% to +2.1% |
| SpMV ELLPACK, stock | 3.010× | 2.654× | 2.336× to 2.879× | +13.4% | +7.1% to +27.9% |
| Stencil 2D, small | 2.314× | 2.419× | 2.261× to 2.612× | -4.3% | -10.7% to +5.5% |
| MD Grid, small | 2.053× | 2.087× | 2.039× to 2.185× | -1.6% | -6.1% to +1.8% |
| Radix Sort, small | 2.015× | 2.038× | 2.020× to 2.067× | -1.1% | -2.5% to +0.3% |
| Radix Sort, large | 1.856× | 1.859× | 1.844× to 1.869× | -0.2% | -0.6% to +0.6% |
| Radix Sort, stock | 1.778× | 1.783× | 1.755× to 1.825× | -0.3% | -1.7% to +1.3% |
| Needleman–Wunsch, small | 1.742× | 1.773× | 1.709× to 1.881× | -1.7% | -7.3% to +1.6% |
| MD Grid, stock | 1.643× | 1.685× | 1.629× to 1.797× | -2.5% | -9.0% to +7.0% |
| Backprop, small | 1.646× | 1.649× | 1.646× to 1.653× | -0.2% | -0.4% to +1.0% |
| Backprop, stock | 1.646× | 1.646× | 1.641× to 1.649× | 0.0% | -0.2% to +0.2% |
| Backprop, large | 1.635× | 1.634× | 1.632× to 1.637× | +0.1% | -0.1% to +0.3% |
| MD Grid, large | 1.597× | 1.613× | 1.544× to 1.679× | -1.0% | -7.0% to +7.5% |
| Stencil 2D, large | 1.601× | 1.597× | 1.587× to 1.620× | +0.3% | -1.3% to +1.5% |
| MD KNN, small | 1.539× | 1.569× | 1.523× to 1.651× | -2.0% | -6.1% to +4.0% |
| SpMV CRS, large | 1.547× | 1.527× | 1.467× to 1.675× | +1.3% | -6.8% to +12.5% |
| SpMV CRS, small | 1.465× | 1.500× | 1.410× to 1.593× | -2.4% | -8.2% to +5.0% |
| SpMV ELLPACK, small | 1.484× | 1.485× | 1.452× to 1.654× | -0.1% | -8.1% to +6.7% |
| SpMV ELLPACK, large | 1.503× | 1.455× | 1.403× to 1.521× | +3.3% | -2.9% to +6.6% |
| SpMV CRS, stock | 1.317× | 1.384× | 1.293× to 1.442× | -4.9% | -10.7% to +4.8% |
| Merge Sort, small | 1.458× | 1.374× | 1.341× to 1.418× | +6.1% | +3.4% to +8.9% |
| MD KNN, stock | 1.370× | 1.334× | 1.293× to 1.444× | +2.7% | -6.5% to +15.0% |
| Stencil 3D, large | 1.310× | 1.299× | 1.281× to 1.320× | +0.8% | -1.0% to +2.9% |
| Stencil 3D, small | 1.211× | 1.224× | 1.182× to 1.325× | -1.1% | -10.9% to +5.4% |
| Merge Sort, stock | 1.220× | 1.174× | 1.151× to 1.197× | +3.9% | +2.1% to +5.3% |
| Merge Sort, large | 1.179× | 1.155× | 1.152× to 1.158× | +2.0% | +1.7% to +2.3% |
| MD KNN, large | 1.131× | 1.129× | 1.119× to 1.142× | +0.2% | -1.5% to +1.7% |
| Needleman–Wunsch, stock | 0.887× | 0.893× ✓ | 0.875× to 0.904× | -0.6% | -1.9% to +1.3% |
| Needleman–Wunsch, large | 0.728× | 0.729× ✓ | 0.719× to 0.743× | -0.1% | -2.8% to +0.5% |
| Stencil 3D, stock | 0.671× | 0.673× ✓ | 0.659× to 0.684× | -0.2% | -2.2% to +2.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.221× | 9.149× | 8.922× to 9.410× | +0.8% | -1.9% to +3.2% |
| Viterbi | 8.613× | 8.612× | 8.280× to 8.679× | 0.0% | -0.3% to +0.5% |
| AES | 8.361× | 8.361× | 7.744× to 9.226× | 0.0% | -6.3% to +2.7% |
| FFT Transpose | 6.478× | 6.529× | 6.354× to 6.652× | -0.8% | -3.1% to +0.8% |
| BFS Queue | 3.644× | 3.639× | 3.543× to 3.852× | +0.1% | -3.6% to +2.8% |
| BFS Bulk | 2.987× | 2.978× | 2.876× to 3.097× | +0.3% | -4.9% to +3.5% |
| GEMM Blocked | 2.936× | 2.899× | 2.854× to 2.948× | +1.3% | -0.5% to +2.8% |
| KMP | 2.174× | 2.140× | 1.571× to 2.244× | +1.6% | -0.7% to +2.9% |
| GEMM Cubic | 0.270× | 0.266× ✓ | 0.263× to 0.273× | +1.5% | -1.0% to +2.8% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.616× | 9.547× | 8.707× to 10.060× | +0.7% | -0.7% to +5.2% |
| FFT | 9.422× | 9.528× | 9.129× to 9.683× | -1.1% | -2.2% to +0.9% |
| Viterbi | 8.686× | 8.689× | 8.499× to 8.795× | 0.0% | -0.4% to +0.2% |
| FFT Transpose | 6.466× | 6.450× | 6.336× to 6.590× | +0.3% | -1.8% to +2.3% |
| BFS Queue | 3.540× | 3.572× | 3.459× to 3.717× | -0.9% | -5.1% to +1.9% |
| GEMM Blocked | 2.771× | 2.755× | 2.716× to 2.802× | +0.6% | -1.9% to +1.6% |
| BFS Bulk | 2.708× | 2.730× | 2.655× to 2.814× | -0.8% | -3.7% to +0.8% |
| KMP | 2.251× | 2.234× | 2.167× to 2.294× | +0.8% | -2.4% to +4.2% |
| GEMM Cubic | 0.263× | 0.264× ✓ | 0.260× to 0.268× | -0.3% | -1.9% to +1.4% |
