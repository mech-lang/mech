# MachSuite matched confidence intervals

Previous compiler `e6c5107c5c` and new compiler `884206a66c` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.360× → 1.365× | -0.4% | 1/10 | 1.498× → 1.488× | +0.7% | 0/10 |
| Stock | 1.213× → 1.194× | +1.6% | 3/10 | 1.235× → 1.235× | -0.1% | 3/10 |
| Large | 1.117× → 1.144× | -2.4% | 3/10 | 1.197× → 1.161× | +3.1% | 3/10 |
| Optimization | 1.226× → 1.231× | -0.4% | 7/30 | 1.303× → 1.287× | +1.2% | 6/30 |
| Holdout | 3.124× → 3.143× | -0.6% | 1/9 | 3.076× → 3.062× | +0.4% | 1/9 |
| All 39 | 1.521× → 1.528× | -0.5% | 8/39 | 1.589× → 1.572× | +1.0% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 1.975× | 1.988× | 1.906× to 2.114× | -0.6% | -4.0% to +3.7% |
| SpMV ELLPACK, stock | 2.032× | 1.959× | 1.802× to 2.580× | +3.7% | -23.2% to +35.5% |
| SpMV CRS, stock | 1.999× | 1.883× | 1.523× to 2.128× | +6.2% | -9.9% to +21.8% |
| MD Grid, small | 1.734× | 1.805× | 1.664× to 2.053× | -4.0% | -17.6% to +10.3% |
| SpMV ELLPACK, small | 1.710× | 1.658× | 1.552× to 1.771× | +3.1% | -6.2% to +12.9% |
| SpMV CRS, small | 1.579× | 1.652× | 1.453× to 1.878× | -4.4% | -13.8% to +6.5% |
| MD KNN, small | 1.609× | 1.601× | 1.534× to 1.722× | +0.5% | -6.3% to +5.7% |
| Needleman–Wunsch, small | 1.630× | 1.519× | 1.401× to 1.647× | +7.3% | -3.0% to +16.7% |
| Radix Sort, small | 1.512× | 1.503× | 1.470× to 1.538× | +0.5% | -1.5% to +3.0% |
| MD Grid, large | 1.422× | 1.433× | 1.410× to 1.456× | -0.8% | -2.2% to +1.3% |
| SpMV ELLPACK, large | 1.438× | 1.427× | 1.333× to 1.517× | +0.8% | -4.7% to +7.3% |
| Backprop, large | 1.073× | 1.350× | 1.052× to 1.353× | -20.5% | -22.4% to +27.6% |
| Stencil 3D, large | 1.313× | 1.346× | 1.311× to 1.460× | -2.5% | -10.4% to +0.5% |
| MD Grid, stock | 1.432× | 1.326× | 1.283× to 1.492× | +8.0% | -10.9% to +16.7% |
| Stencil 2D, large | 1.318× | 1.320× | 1.300× to 1.342× | -0.1% | -1.4% to +2.5% |
| Radix Sort, large | 1.327× | 1.312× | 1.285× to 1.337× | +1.1% | -1.3% to +3.6% |
| SpMV CRS, large | 1.191× | 1.200× | 1.056× to 1.463× | -0.8% | -18.9% to +24.4% |
| Merge Sort, small | 1.165× | 1.188× | 1.162× to 1.227× | -2.0% | -5.4% to +2.5% |
| Radix Sort, stock | 1.178× | 1.180× | 1.169× to 1.202× | -0.2% | -2.0% to +1.3% |
| Backprop, small | 1.104× | 1.119× | 1.101× to 1.180× | -1.4% | -6.0% to +1.8% |
| Stencil 2D, small | 1.091× | 1.109× | 0.991× to 1.159× | -1.7% | -6.3% to +5.5% |
| Backprop, stock | 1.052× | 1.050× | 1.047× to 1.052× | +0.2% | -0.1% to +0.6% |
| MD KNN, stock | 1.009× | 1.025× | 0.985× to 1.058× | -1.6% | -5.2% to +3.5% |
| MD KNN, large | 0.935× | 0.930× ✓ | 0.909× to 0.959× | +0.6% | -2.6% to +3.5% |
| Stencil 3D, small | 0.831× | 0.845× ✓ | 0.807× to 0.927× | -1.7% | -9.2% to +5.9% |
| Merge Sort, stock | 0.830× | 0.830× ✓ | 0.819× to 0.843× | +0.1% | -1.7% to +2.2% |
| Needleman–Wunsch, stock | 0.796× | 0.793× ✓ | 0.779× to 0.800× | +0.3% | -1.1% to +2.7% |
| Merge Sort, large | 0.782× | 0.778× ✓ | 0.776× to 0.783× | +0.5% | -0.2% to +0.9% |
| Stencil 3D, stock | 0.730× | 0.728× ✓ | 0.713× to 0.750× | +0.2% | -2.5% to +4.3% |
| Needleman–Wunsch, large | 0.690× | 0.690× ✓ | 0.687× to 0.698× | 0.0% | -0.7% to +0.9% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.926× | 2.815× | 2.618× to 3.082× | +4.0% | -5.8% to +13.6% |
| Stencil 2D, stock | 2.444× | 2.452× | 2.379× to 2.541× | -0.3% | -3.6% to +3.1% |
| Stencil 2D, small | 2.154× | 2.257× | 1.913× to 2.500× | -4.6% | -8.9% to +5.7% |
| SpMV ELLPACK, small | 1.672× | 1.758× | 1.594× to 1.889× | -4.9% | -11.1% to +8.2% |
| MD Grid, small | 1.726× | 1.740× | 1.627× to 1.931× | -0.8% | -13.1% to +18.3% |
| Needleman–Wunsch, small | 1.751× | 1.736× | 1.693× to 1.808× | +0.9% | -3.4% to +3.7% |
| Stencil 2D, large | 1.569× | 1.548× | 1.524× to 1.591× | +1.4% | -1.5% to +4.2% |
| SpMV CRS, small | 1.459× | 1.492× | 1.318× to 1.704× | -2.2% | -12.5% to +11.7% |
| SpMV ELLPACK, large | 1.948× | 1.480× | 1.383× to 1.585× | +31.6% | +18.4% to +47.3% |
| Radix Sort, small | 1.467× | 1.452× | 1.426× to 1.470× | +1.0% | -1.0% to +4.4% |
| MD KNN, small | 1.383× | 1.451× | 1.341× to 1.531× | -4.7% | -10.5% to +3.7% |
| SpMV CRS, large | 1.419× | 1.446× | 1.342× to 1.653× | -1.9% | -12.1% to +10.4% |
| MD Grid, stock | 1.304× | 1.400× | 1.249× to 1.494× | -6.8% | -14.9% to +15.6% |
| MD Grid, large | 1.398× | 1.358× | 1.240× to 1.400× | +2.9% | -10.5% to +11.8% |
| Radix Sort, large | 1.328× | 1.327× | 1.315× to 1.336× | +0.1% | -0.4% to +0.7% |
| Stencil 3D, large | 1.303× | 1.302× | 1.284× to 1.329× | +0.1% | -3.4% to +1.5% |
| SpMV CRS, stock | 1.317× | 1.299× | 1.135× to 1.693× | +1.4% | -24.4% to +29.2% |
| Radix Sort, stock | 1.226× | 1.212× | 1.200× to 1.236× | +1.1% | -0.8% to +2.7% |
| Stencil 3D, small | 1.179× | 1.180× | 1.102× to 1.263× | 0.0% | -7.3% to +4.7% |
| Backprop, small | 1.374× | 1.102× | 1.095× to 1.271× | +24.7% | -0.1% to +26.6% |
| Merge Sort, small | 1.089× | 1.083× | 1.060× to 1.101× | +0.5% | -2.7% to +3.9% |
| Backprop, stock | 1.059× | 1.059× | 1.054× to 1.103× | -0.1% | -4.1% to +1.3% |
| Backprop, large | 1.046× | 1.046× | 1.044× to 1.047× | 0.0% | -0.2% to +0.2% |
| MD KNN, stock | 1.032× | 1.035× | 1.010× to 1.064× | -0.3% | -2.1% to +2.9% |
| MD KNN, large | 0.902× | 0.893× ✓ | 0.880× to 0.916× | +1.0% | -2.1% to +3.0% |
| Needleman–Wunsch, stock | 0.879× | 0.883× ✓ | 0.874× to 0.902× | -0.4% | -2.4% to +1.3% |
| Merge Sort, stock | 0.806× | 0.814× ✓ | 0.803× to 0.824× | -0.9% | -2.2% to +0.6% |
| Needleman–Wunsch, large | 0.793× | 0.797× ✓ | 0.789× to 0.804× | -0.5% | -1.2% to +0.2% |
| Merge Sort, large | 0.771× | 0.773× ✓ | 0.770× to 0.775× | -0.3% | -0.8% to +0.1% |
| Stencil 3D, stock | 0.705× | 0.691× ✓ | 0.669× to 0.711× | +2.1% | -1.0% to +6.5% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.078× | 9.308× | 9.075× to 9.691× | -2.5% | -3.4% to +0.1% |
| Viterbi | 8.533× | 8.486× | 8.202× to 8.556× | +0.6% | +0.1% to +0.8% |
| AES | 7.996× | 7.997× | 7.314× to 8.611× | 0.0% | -3.5% to +2.6% |
| FFT Transpose | 6.316× | 6.338× | 6.162× to 6.516× | -0.3% | -1.9% to +1.7% |
| BFS Queue | 2.797× | 2.868× | 2.754× to 2.971× | -2.5% | -5.7% to +1.7% |
| GEMM Blocked | 2.419× | 2.415× | 2.365× to 2.457× | +0.1% | -1.7% to +1.8% |
| BFS Bulk | 2.332× | 2.332× | 2.286× to 2.426× | 0.0% | -2.9% to +3.1% |
| KMP | 1.710× | 1.704× | 1.609× to 1.754× | +0.3% | -1.7% to +2.2% |
| GEMM Cubic | 0.268× | 0.271× ✓ | 0.266× to 0.274× | -1.1% | -2.2% to +1.4% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.161× | 9.259× | 9.074× to 9.460× | -1.1% | -2.3% to +1.0% |
| AES | 8.871× | 8.682× | 7.584× to 9.233× | +2.2% | 0.0% to +5.0% |
| Viterbi | 8.493× | 8.439× | 8.378× to 8.534× | +0.6% | +0.2% to +1.0% |
| FFT Transpose | 6.339× | 6.317× | 6.161× to 6.439× | +0.4% | -2.1% to +1.1% |
| BFS Queue | 2.450× | 2.464× | 2.387× to 2.562× | -0.5% | -3.9% to +9.7% |
| GEMM Blocked | 2.278× | 2.269× | 2.238× to 2.294× | +0.4% | -0.9% to +1.6% |
| BFS Bulk | 2.172× | 2.167× | 2.110× to 2.239× | +0.2% | -2.0% to +4.2% |
| KMP | 1.746× | 1.714× | 1.700× to 1.764× | +1.8% | -0.5% to +2.6% |
| GEMM Cubic | 0.266× | 0.266× ✓ | 0.264× to 0.269× | 0.0% | -1.7% to +1.3% |
