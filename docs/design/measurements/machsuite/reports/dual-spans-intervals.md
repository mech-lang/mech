# MachSuite matched confidence intervals

Previous compiler `4fc47b3ecd` and new compiler `7f58cc610b` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.519× → 1.471× | +3.3% | 1/10 | 1.690× → 1.652× | +2.3% | 0/10 |
| Stock | 1.378× → 1.320× | +4.4% | 3/10 | 1.490× → 1.441× | +3.4% | 3/10 |
| Large | 1.381× → 1.342× | +2.9% | 2/10 | 1.361× → 1.305× | +4.3% | 2/10 |
| Optimization | 1.425× → 1.376× | +3.5% | 6/30 | 1.508× → 1.459× | +3.3% | 5/30 |
| Holdout | 3.690× → 3.673× | +0.5% | 1/9 | 3.709× → 3.714× | -0.1% | 1/9 |
| All 39 | 1.775× → 1.726× | +2.8% | 7/39 | 1.856× → 1.810× | +2.5% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.379× | 2.380× | 2.165× to 2.480× | 0.0% | -3.7% to +2.7% |
| SpMV ELLPACK, large | 2.189× | 2.105× | 1.984× to 2.237× | +4.0% | -6.2% to +9.9% |
| MD Grid, small | 2.145× | 2.104× | 2.023× to 2.193× | +2.0% | -3.5% to +10.4% |
| Radix Sort, small | 2.018× | 2.020× | 1.988× to 2.055× | -0.1% | -1.9% to +1.3% |
| Radix Sort, large | 1.839× | 1.841× | 1.830× to 1.853× | -0.1% | -0.6% to +0.4% |
| MD KNN, small | 1.725× | 1.754× | 1.728× to 1.835× | -1.7% | -5.7% to +0.8% |
| MD Grid, stock | 1.757× | 1.738× | 1.671× to 1.845× | +1.1% | -6.4% to +6.6% |
| Radix Sort, stock | 1.702× | 1.710× | 1.676× to 1.729× | -0.4% | -1.6% to +1.2% |
| SpMV CRS, small | 1.622× | 1.672× | 1.548× to 1.758× | -3.0% | -8.4% to +9.1% |
| MD Grid, large | 1.680× | 1.671× | 1.571× to 1.685× | +0.5% | -3.9% to +7.1% |
| Backprop, small | 1.653× | 1.651× | 1.649× to 1.655× | +0.1% | -0.2% to +0.4% |
| Backprop, stock | 1.639× | 1.640× | 1.638× to 1.645× | -0.1% | -0.3% to +0.2% |
| Backprop, large | 1.633× | 1.633× | 1.632× to 1.635× | 0.0% | -0.1% to +0.2% |
| SpMV CRS, stock | 1.699× | 1.601× | 1.481× to 1.720× | +6.1% | -0.5% to +15.2% |
| SpMV ELLPACK, small | 1.610× | 1.583× | 1.474× to 1.652× | +1.7% | -3.5% to +7.4% |
| SpMV CRS, large | 1.265× | 1.529× | 1.204× to 1.680× | -17.3% | -27.0% to +15.0% |
| SpMV ELLPACK, stock | 1.521× | 1.496× | 1.371× to 1.772× | +1.7% | -12.9% to +14.6% |
| Needleman–Wunsch, small | 1.387× | 1.403× | 1.367× to 1.434× | -1.2% | -2.8% to +2.9% |
| Stencil 2D, large | 1.377× | 1.372× | 1.346× to 1.401× | +0.4% | -1.7% to +2.3% |
| Stencil 3D, large | 1.319× | 1.316× | 1.289× to 1.398× | +0.2% | -6.0% to +2.3% |
| MD KNN, large | 1.221× | 1.194× | 1.176× to 1.219× | +2.3% | -0.4% to +4.2% |
| MD KNN, stock | 1.185× | 1.188× | 1.157× to 1.240× | -0.2% | -3.6% to +2.7% |
| Merge Sort, small | 1.482× | 1.158× | 1.124× to 1.170× | +28.0% | +23.8% to +31.4% |
| Stencil 2D, small | 1.077× | 1.058× | 1.000× to 1.129× | +1.8% | -5.3% to +4.6% |
| Stencil 3D, small | 0.919× | 0.846× ✓ | 0.809× to 0.922× | +8.7% | -2.5% to +16.8% |
| Merge Sort, stock | 1.186× | 0.840× ✓ | 0.828× to 0.861× | +41.1% | +38.4% to +43.9% |
| Needleman–Wunsch, stock | 0.788× | 0.787× ✓ | 0.777× to 0.801× | +0.2% | -1.2% to +1.6% |
| Merge Sort, large | 1.161× | 0.776× ✓ | 0.773× to 0.778× | +49.6% | +48.9% to +50.4% |
| Stencil 3D, stock | 0.741× | 0.735× ✓ | 0.712× to 0.767× | +0.9% | -4.2% to +4.5% |
| Needleman–Wunsch, large | 0.700× | 0.700× ✓ | 0.693× to 0.710× | 0.0% | -1.1% to +1.3% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.991× | 2.952× | 2.762× to 3.060× | +1.3% | -5.3% to +8.2% |
| Stencil 2D, stock | 2.783× | 2.742× | 2.656× to 2.817× | +1.5% | -2.4% to +4.7% |
| Stencil 2D, small | 2.326× | 2.379× | 2.150× to 2.556× | -2.2% | -11.9% to +3.5% |
| MD Grid, small | 2.064× | 2.028× | 1.956× to 2.098× | +1.8% | -2.7% to +6.4% |
| Radix Sort, small | 2.002× | 2.020× | 1.987× to 2.058× | -0.9% | -2.5% to +0.8% |
| Radix Sort, large | 1.860× | 1.861× | 1.847× to 1.870× | 0.0% | -0.5% to +0.6% |
| Radix Sort, stock | 1.799× | 1.784× | 1.753× to 1.837× | +0.8% | -0.2% to +1.9% |
| Needleman–Wunsch, small | 1.749× | 1.731× | 1.683× to 1.817× | +1.1% | -4.1% to +5.5% |
| MD Grid, stock | 1.639× | 1.724× | 1.625× to 1.823× | -4.9% | -9.6% to +2.6% |
| SpMV ELLPACK, small | 1.667× | 1.685× | 1.552× to 1.804× | -1.1% | -6.5% to +4.5% |
| MD Grid, large | 1.620× | 1.668× | 1.549× to 1.682× | -2.9% | -6.7% to +6.6% |
| Backprop, small | 1.648× | 1.648× | 1.644× to 1.661× | 0.0% | -0.8% to +0.3% |
| Backprop, stock | 1.644× | 1.644× | 1.639× to 1.650× | 0.0% | -0.3% to +0.3% |
| Backprop, large | 1.633× | 1.635× | 1.632× to 1.637× | -0.1% | -0.3% to +0.1% |
| Stencil 2D, large | 1.618× | 1.596× | 1.583× to 1.608× | +1.3% | -0.4% to +3.4% |
| MD KNN, small | 1.562× | 1.594× | 1.526× to 1.640× | -2.0% | -6.3% to +3.0% |
| SpMV CRS, small | 1.554× | 1.572× | 1.464× to 1.740× | -1.1% | -9.5% to +7.4% |
| SpMV CRS, large | 1.596× | 1.553× | 1.500× to 1.672× | +2.7% | -3.4% to +6.6% |
| MD KNN, stock | 1.386× | 1.383× | 1.318× to 1.564× | +0.2% | -11.2% to +8.9% |
| SpMV ELLPACK, large | 1.387× | 1.381× | 1.314× to 1.470× | +0.4% | -8.3% to +9.1% |
| SpMV CRS, stock | 1.400× | 1.380× | 1.314× to 1.500× | +1.5% | -8.0% to +10.3% |
| Stencil 3D, large | 1.300× | 1.302× | 1.276× to 1.319× | -0.1% | -1.4% to +1.6% |
| Stencil 3D, small | 1.237× | 1.184× | 1.131× to 1.280× | +4.4% | -3.3% to +8.0% |
| MD KNN, large | 1.121× | 1.120× | 1.109× to 1.152× | +0.1% | -2.6% to +1.4% |
| Merge Sort, small | 1.372× | 1.092× | 1.059× to 1.120× | +25.6% | +22.5% to +30.1% |
| Needleman–Wunsch, stock | 0.889× | 0.886× ✓ | 0.874× to 0.893× | +0.4% | -0.5% to +1.2% |
| Merge Sort, stock | 1.163× | 0.817× ✓ | 0.800× to 0.830× | +42.4% | +41.4% to +44.6% |
| Merge Sort, large | 1.154× | 0.772× ✓ | 0.769× to 0.775× | +49.4% | +48.8% to +50.2% |
| Needleman–Wunsch, large | 0.737× | 0.735× ✓ | 0.727× to 0.747× | +0.3% | -1.7% to +1.0% |
| Stencil 3D, stock | 0.664× | 0.682× ✓ | 0.661× to 0.701× | -2.7% | -5.4% to +0.8% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 12.335× | 12.500× | 11.296× to 13.372× | -1.3% | -4.5% to +2.0% |
| FFT | 9.353× | 9.208× | 9.041× to 9.538× | +1.6% | -1.2% to +3.6% |
| Viterbi | 8.579× | 8.578× | 8.296× to 8.676× | 0.0% | -0.3% to +0.4% |
| FFT Transpose | 6.584× | 6.510× | 6.415× to 6.655× | +1.1% | -1.0% to +2.4% |
| BFS Queue | 3.672× | 3.649× | 3.540× to 3.776× | +0.6% | -1.7% to +4.8% |
| GEMM Blocked | 2.901× | 2.910× | 2.872× to 2.947× | -0.3% | -1.6% to +1.1% |
| BFS Bulk | 2.987× | 2.896× | 2.797× to 2.983× | +3.1% | -0.6% to +7.3% |
| KMP | 2.257× | 2.252× | 2.160× to 2.290× | +0.2% | -1.8% to +3.2% |
| GEMM Cubic | 0.271× | 0.274× ✓ | 0.267× to 0.277× | -0.8% | -2.5% to +1.3% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.499× | 15.444× | 13.922× to 15.776× | +0.4% | -3.9% to +3.7% |
| FFT | 9.321× | 9.335× | 9.117× to 9.550× | -0.1% | -1.7% to +0.8% |
| Viterbi | 8.735× | 8.712× | 8.603× to 8.766× | +0.3% | 0.0% to +0.4% |
| FFT Transpose | 6.503× | 6.425× | 6.291× to 6.526× | +1.2% | +0.1% to +2.9% |
| BFS Queue | 3.691× | 3.695× | 3.542× to 3.827× | -0.1% | -3.8% to +3.4% |
| GEMM Blocked | 2.787× | 2.798× | 2.752× to 2.817× | -0.4% | -1.2% to +0.9% |
| BFS Bulk | 2.635× | 2.687× | 2.620× to 2.796× | -1.9% | -4.4% to +1.1% |
| KMP | 2.237× | 2.236× | 1.622× to 2.270× | 0.0% | -1.3% to +2.0% |
| GEMM Cubic | 0.267× | 0.268× ✓ | 0.264× to 0.271× | -0.5% | -1.4% to +1.5% |
