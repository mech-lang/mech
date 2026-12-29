# MachSuite matched confidence intervals

Previous compiler `406cc3d11a` and new compiler `bf73b5bcb7` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.331× → 1.330× | +0.1% | 1/10 | 1.462× → 1.464× | -0.1% | 0/10 |
| Stock | 1.163× → 1.205× | -3.5% | 4/10 | 1.162× → 1.170× | -0.7% | 4/10 |
| Large | 1.084× → 1.085× | -0.1% | 3/10 | 1.143× → 1.134× | +0.8% | 3/10 |
| Optimization | 1.188× → 1.203× | -1.2% | 8/30 | 1.247× → 1.248× | 0.0% | 7/30 |
| Holdout | 3.173× → 3.173× | 0.0% | 1/9 | 3.140× → 3.152× | -0.4% | 1/9 |
| All 39 | 1.490× → 1.505× | -0.9% | 9/39 | 1.544× → 1.545× | -0.1% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 1.731× | 2.056× | 1.728× to 2.360× | -15.8% | -29.6% to +10.2% |
| Stencil 2D, stock | 1.988× | 1.976× | 1.867× to 2.155× | +0.6% | -5.7% to +4.9% |
| SpMV ELLPACK, stock | 1.779× | 1.931× | 1.829× to 2.000× | -7.9% | -13.2% to -2.8% |
| MD Grid, small | 1.713× | 1.812× | 1.717× to 2.000× | -5.5% | -16.3% to +8.7% |
| SpMV CRS, small | 1.543× | 1.617× | 1.515× to 1.766× | -4.5% | -12.0% to +7.4% |
| SpMV ELLPACK, small | 1.667× | 1.556× | 1.472× to 1.709× | +7.2% | +0.8% to +16.6% |
| Needleman–Wunsch, small | 1.598× | 1.533× | 1.432× to 1.607× | +4.2% | -5.4% to +12.2% |
| MD Grid, stock | 1.328× | 1.482× | 1.278× to 1.543× | -10.4% | -15.1% to +17.0% |
| Radix Sort, small | 1.474× | 1.469× | 1.443× to 1.497× | +0.3% | -1.7% to +2.7% |
| MD KNN, small | 1.418× | 1.459× | 1.377× to 1.545× | -2.8% | -8.2% to +4.9% |
| MD Grid, large | 1.381× | 1.432× | 1.409× to 1.450× | -3.5% | -15.1% to +1.2% |
| Stencil 3D, large | 1.310× | 1.317× | 1.293× to 1.341× | -0.5% | -3.2% to +1.9% |
| Stencil 2D, large | 1.324× | 1.303× | 1.278× to 1.334× | +1.6% | -1.4% to +4.6% |
| SpMV ELLPACK, large | 1.330× | 1.300× | 1.234× to 1.430× | +2.3% | -9.5% to +10.2% |
| Radix Sort, large | 1.295× | 1.291× | 1.279× to 1.326× | +0.3% | -2.4% to +2.0% |
| Radix Sort, stock | 1.180× | 1.186× | 1.170× to 1.205× | -0.6% | -2.0% to +0.7% |
| SpMV CRS, large | 1.135× | 1.177× | 1.086× to 1.406× | -3.5% | -19.8% to +4.1% |
| Merge Sort, small | 1.175× | 1.163× | 1.136× to 1.185× | +1.0% | -1.8% to +3.6% |
| Backprop, small | 1.100× | 1.100× | 1.094× to 1.111× | -0.1% | -1.0% to +1.4% |
| Backprop, stock | 1.053× | 1.053× | 1.051× to 1.055× | 0.0% | -0.4% to +0.4% |
| Backprop, large | 1.043× | 1.045× | 1.043× to 1.046× | -0.2% | -0.3% to 0.0% |
| Stencil 2D, small | 1.045× | 1.045× | 0.974× to 1.111× | 0.0% | -6.6% to +8.0% |
| MD KNN, stock | 0.916× | 0.911× ✓ | 0.872× to 0.935× | +0.5% | -2.6% to +5.2% |
| Stencil 3D, small | 0.880× | 0.865× ✓ | 0.812× to 0.955× | +1.7% | -8.0% to +9.6% |
| MD KNN, large | 0.857× | 0.835× ✓ | 0.825× to 0.857× | +2.6% | -1.3% to +7.4% |
| Merge Sort, stock | 0.824× | 0.828× ✓ | 0.817× to 0.836× | -0.5% | -1.7% to +1.7% |
| Needleman–Wunsch, stock | 0.793× | 0.789× ✓ | 0.775× to 0.800× | +0.6% | -1.0% to +1.4% |
| Merge Sort, large | 0.779× | 0.779× ✓ | 0.776× to 0.781× | 0.0% | -0.5% to +0.5% |
| Stencil 3D, stock | 0.747× | 0.748× ✓ | 0.721× to 0.764× | -0.2% | -2.5% to +4.6% |
| Needleman–Wunsch, large | 0.687× | 0.688× ✓ | 0.683× to 0.694× | -0.2% | -0.5% to +0.6% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.445× | 2.444× | 2.125× to 2.645× | 0.0% | -6.3% to +8.2% |
| Stencil 2D, stock | 2.431× | 2.341× | 2.274× to 2.426× | +3.8% | -1.0% to +7.8% |
| SpMV ELLPACK, stock | 1.868× | 1.953× | 1.768× to 2.160× | -4.3% | -15.6% to +5.2% |
| Needleman–Wunsch, small | 1.688× | 1.740× | 1.698× to 1.779× | -3.0% | -4.8% to -0.7% |
| MD Grid, small | 1.691× | 1.656× | 1.610× to 1.992× | +2.1% | -15.5% to +16.9% |
| SpMV ELLPACK, small | 1.585× | 1.637× | 1.475× to 1.793× | -3.2% | -14.0% to +3.3% |
| SpMV CRS, small | 1.592× | 1.593× | 1.483× to 1.679× | 0.0% | -6.8% to +7.0% |
| Stencil 2D, large | 1.562× | 1.538× | 1.496× to 1.587× | +1.5% | -1.4% to +4.2% |
| SpMV ELLPACK, large | 1.472× | 1.488× | 1.355× to 1.546× | -1.1% | -5.7% to +5.1% |
| Radix Sort, small | 1.459× | 1.469× | 1.450× to 1.495× | -0.7% | -2.7% to +1.3% |
| SpMV CRS, large | 1.409× | 1.409× | 1.297× to 1.717× | 0.0% | -17.2% to +15.2% |
| Radix Sort, large | 1.322× | 1.320× | 1.314× to 1.326× | +0.1% | -0.3% to +0.6% |
| MD Grid, large | 1.419× | 1.318× | 1.214× to 1.413× | +7.7% | -3.1% to +16.9% |
| Stencil 3D, large | 1.327× | 1.315× | 1.296× to 1.340× | +0.9% | -1.4% to +2.5% |
| SpMV CRS, stock | 1.321× | 1.311× | 1.226× to 1.398× | +0.7% | -9.9% to +11.8% |
| MD Grid, stock | 1.241× | 1.306× | 1.226× to 1.501× | -5.0% | -17.6% to +15.3% |
| MD KNN, small | 1.252× | 1.244× | 1.217× to 1.318× | +0.6% | -5.7% to +4.9% |
| Radix Sort, stock | 1.223× | 1.220× | 1.203× to 1.231× | +0.2% | -1.0% to +1.6% |
| Stencil 3D, small | 1.154× | 1.141× | 1.100× to 1.240× | +1.1% | -6.3% to +6.8% |
| Backprop, small | 1.085× | 1.086× | 1.076× to 1.091× | 0.0% | -1.2% to +1.2% |
| Merge Sort, small | 1.109× | 1.086× | 1.071× to 1.098× | +2.2% | -1.1% to +4.6% |
| Backprop, stock | 1.056× | 1.054× | 1.050× to 1.059× | +0.2% | -0.5% to +2.3% |
| Backprop, large | 1.044× | 1.043× | 1.042× to 1.045× | +0.1% | -0.1% to +0.3% |
| MD KNN, stock | 0.972× | 0.955× ✓ | 0.925× to 0.982× | +1.8% | -1.2% to +5.1% |
| Needleman–Wunsch, stock | 0.880× | 0.884× ✓ | 0.871× to 0.895× | -0.5% | -1.6% to +0.9% |
| Merge Sort, stock | 0.809× | 0.812× ✓ | 0.802× to 0.825× | -0.4% | -1.3% to +1.3% |
| Needleman–Wunsch, large | 0.797× | 0.796× ✓ | 0.789× to 0.810× | +0.2% | -0.3% to +0.7% |
| Merge Sort, large | 0.773× | 0.773× ✓ | 0.771× to 0.777× | 0.0% | -0.7% to +0.4% |
| MD KNN, large | 0.733× | 0.743× ✓ | 0.727× to 0.755× | -1.3% | -3.1% to +1.5% |
| Stencil 3D, stock | 0.673× | 0.698× ✓ | 0.679× to 0.717× | -3.6% | -5.6% to +1.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.479× | 9.320× | 9.141× to 9.530× | +1.7% | -0.3% to +3.1% |
| Viterbi | 8.469× | 8.461× | 8.233× to 8.537× | +0.1% | -0.3% to +0.6% |
| AES | 8.164× | 8.271× | 7.656× to 9.239× | -1.3% | -4.3% to +1.9% |
| FFT Transpose | 6.561× | 6.464× | 6.246× to 6.535× | +1.5% | -0.2% to +3.3% |
| BFS Queue | 2.771× | 2.832× | 2.709× to 3.045× | -2.1% | -9.3% to +2.7% |
| GEMM Blocked | 2.429× | 2.425× | 2.396× to 2.463× | +0.2% | -0.7% to +1.1% |
| BFS Bulk | 2.369× | 2.339× | 2.258× to 2.443× | +1.3% | -2.1% to +4.1% |
| KMP | 1.751× | 1.771× | 1.747× to 1.795× | -1.2% | -3.5% to +0.3% |
| GEMM Cubic | 0.272× | 0.272× ✓ | 0.268× to 0.276× | -0.2% | -1.6% to +1.8% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.787× | 9.754× | 8.808× to 10.955× | +0.3% | -2.8% to +3.9% |
| FFT | 9.187× | 9.256× | 9.048× to 9.432× | -0.7% | -2.2% to +1.1% |
| Viterbi | 8.502× | 8.490× | 8.430× to 8.548× | +0.1% | -0.3% to +0.6% |
| FFT Transpose | 6.274× | 6.264× | 6.145× to 6.396× | +0.2% | -0.8% to +1.6% |
| BFS Queue | 2.607× | 2.643× | 2.523× to 2.764× | -1.4% | -5.7% to +4.2% |
| GEMM Blocked | 2.303× | 2.315× | 2.262× to 2.333× | -0.5% | -1.4% to +0.3% |
| BFS Bulk | 2.185× | 2.211× | 2.154× to 2.296× | -1.2% | -5.0% to +2.2% |
| KMP | 1.776× | 1.761× | 1.712× to 1.817× | +0.8% | -1.7% to +2.3% |
| GEMM Cubic | 0.266× | 0.268× ✓ | 0.265× to 0.271× | -0.9% | -2.3% to +1.5% |
