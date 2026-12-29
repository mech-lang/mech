# MachSuite matched confidence intervals

Previous compiler `6fddb01d70` and new compiler `41b8dd4756` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.395× → 1.399× | -0.3% | 1/10 | 1.610× → 1.594× | +1.0% | 0/10 |
| Stock | 1.229× → 1.228× | +0.1% | 3/10 | 1.284× → 1.279× | +0.4% | 3/10 |
| Large | 1.191× → 1.171× | +1.6% | 2/10 | 1.240× → 1.244× | -0.3% | 2/10 |
| Optimization | 1.269× → 1.263× | +0.5% | 6/30 | 1.369× → 1.364× | +0.4% | 5/30 |
| Holdout | 3.653× → 3.668× | -0.4% | 1/9 | 3.724× → 3.713× | +0.3% | 1/9 |
| All 39 | 1.619× → 1.615× | +0.3% | 7/39 | 1.724× → 1.718× | +0.3% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 1.983× | 1.976× | 1.850× to 2.122× | +0.3% | -3.6% to +3.9% |
| MD Grid, small | 1.867× | 1.940× | 1.854× to 2.043× | -3.8% | -9.0% to +1.9% |
| SpMV CRS, stock | 1.764× | 1.781× | 1.661× to 1.878× | -1.0% | -5.6% to +4.0% |
| MD KNN, small | 1.695× | 1.702× | 1.633× to 1.753× | -0.4% | -4.2% to +4.6% |
| Radix Sort, small | 1.576× | 1.584× | 1.567× to 1.627× | -0.5% | -3.3% to +0.9% |
| SpMV CRS, small | 1.637× | 1.561× | 1.428× to 1.679× | +4.8% | -0.9% to +13.4% |
| SpMV ELLPACK, small | 1.583× | 1.527× | 1.433× to 1.633× | +3.6% | -3.5% to +9.5% |
| SpMV ELLPACK, stock | 1.426× | 1.516× | 1.410× to 1.672× | -6.0% | -12.9% to +2.2% |
| MD Grid, stock | 1.494× | 1.503× | 1.463× to 1.601× | -0.6% | -6.9% to +7.2% |
| MD Grid, large | 1.430× | 1.460× | 1.345× to 1.535× | -2.1% | -11.9% to +8.8% |
| Backprop, small | 1.604× | 1.436× | 1.432× to 1.440× | +11.7% | +10.6% to +12.3% |
| Backprop, stock | 1.598× | 1.430× | 1.427× to 1.432× | +11.8% | +11.6% to +12.1% |
| Backprop, large | 1.587× | 1.419× | 1.418× to 1.421× | +11.8% | +11.7% to +12.0% |
| Needleman–Wunsch, small | 1.384× | 1.408× | 1.375× to 1.446× | -1.7% | -4.3% to +0.2% |
| Stencil 2D, large | 1.385× | 1.379× | 1.350× to 1.416× | +0.5% | -2.2% to +2.8% |
| Radix Sort, large | 1.379× | 1.375× | 1.366× to 1.392× | +0.3% | -0.9% to +1.3% |
| Stencil 3D, large | 1.289× | 1.298× | 1.278× to 1.327× | -0.7% | -2.4% to +1.3% |
| SpMV ELLPACK, large | 1.211× | 1.254× | 1.171× to 1.367× | -3.5% | -10.2% to +8.0% |
| SpMV CRS, large | 1.435× | 1.252× | 1.161× to 1.608× | +14.6% | -12.3% to +40.8% |
| Radix Sort, stock | 1.256× | 1.245× | 1.229× to 1.267× | +0.9% | -0.7% to +2.2% |
| Merge Sort, small | 1.158× | 1.182× | 1.155× to 1.210× | -2.0% | -4.5% to +2.0% |
| MD KNN, stock | 1.089× | 1.129× | 1.110× to 1.167× | -3.6% | -5.9% to 0.0% |
| MD KNN, large | 1.101× | 1.117× | 1.097× to 1.127× | -1.5% | -3.2% to +1.5% |
| Stencil 2D, small | 1.029× | 1.117× | 1.028× to 1.160× | -7.8% | -12.0% to 0.0% |
| Stencil 3D, small | 0.818× | 0.864× ✓ | 0.828× to 0.906× | -5.3% | -10.3% to -0.9% |
| Merge Sort, stock | 0.838× | 0.836× ✓ | 0.814× to 0.856× | +0.2% | -1.3% to +1.3% |
| Needleman–Wunsch, stock | 0.799× | 0.799× ✓ | 0.784× to 0.812× | -0.1% | -1.5% to +1.6% |
| Merge Sort, large | 0.777× | 0.778× ✓ | 0.774× to 0.780× | -0.1% | -0.4% to +0.4% |
| Stencil 3D, stock | 0.724× | 0.726× ✓ | 0.715× to 0.756× | -0.2% | -4.3% to +1.8% |
| Needleman–Wunsch, large | 0.688× | 0.699× ✓ | 0.681× to 0.713× | -1.5% | -3.1% to +1.4% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.550× | 2.508× | 2.420× to 2.586× | +1.7% | -1.0% to +4.1% |
| Stencil 2D, small | 2.445× | 2.445× | 2.314× to 2.762× | 0.0% | -10.6% to +8.2% |
| MD Grid, small | 2.076× | 1.975× | 1.879× to 2.167× | +5.1% | -7.4% to +12.9% |
| SpMV ELLPACK, stock | 1.905× | 1.958× | 1.784× to 2.042× | -2.7% | -5.8% to +3.2% |
| Needleman–Wunsch, small | 1.776× | 1.792× | 1.741× to 1.938× | -0.9% | -7.9% to +3.3% |
| SpMV CRS, small | 1.692× | 1.731× | 1.611× to 1.819× | -2.2% | -9.8% to +8.9% |
| Stencil 2D, large | 1.603× | 1.605× | 1.588× to 1.631× | -0.1% | -1.9% to +1.3% |
| Radix Sort, small | 1.615× | 1.600× | 1.565× to 1.639× | +1.0% | -2.4% to +3.6% |
| SpMV CRS, large | 1.573× | 1.593× | 1.517× to 1.746× | -1.3% | -9.9% to +9.7% |
| SpMV ELLPACK, small | 1.518× | 1.590× | 1.466× to 1.703× | -4.5% | -9.6% to +4.6% |
| MD KNN, small | 1.536× | 1.544× | 1.447× to 1.606× | -0.5% | -5.6% to +5.3% |
| SpMV ELLPACK, large | 1.457× | 1.542× | 1.426× to 1.807× | -5.5% | -20.1% to +5.3% |
| MD Grid, large | 1.330× | 1.464× | 1.321× to 1.522× | -9.2% | -12.7% to +7.4% |
| Backprop, stock | 1.595× | 1.453× | 1.450× to 1.456× | +9.8% | +9.6% to +10.0% |
| Backprop, small | 1.607× | 1.434× | 1.431× to 1.442× | +12.0% | +11.2% to +12.9% |
| MD Grid, stock | 1.415× | 1.433× | 1.386× to 1.553× | -1.3% | -9.6% to +11.3% |
| Backprop, large | 1.590× | 1.420× | 1.419× to 1.423× | +11.9% | +11.6% to +12.0% |
| SpMV CRS, stock | 1.366× | 1.406× | 1.327× to 1.650× | -2.8% | -16.9% to +6.3% |
| Radix Sort, large | 1.399× | 1.401× | 1.392× to 1.411× | -0.2% | -0.9% to +0.7% |
| Radix Sort, stock | 1.311× | 1.327× | 1.291× to 1.348× | -1.2% | -3.0% to +0.2% |
| Stencil 3D, large | 1.289× | 1.292× | 1.272× to 1.308× | -0.2% | -2.1% to +1.2% |
| MD KNN, stock | 1.259× | 1.250× | 1.215× to 1.259× | +0.7% | -1.6% to +3.5% |
| Stencil 3D, small | 1.184× | 1.158× | 1.102× to 1.224× | +2.3% | -4.3% to +7.1% |
| Merge Sort, small | 1.072× | 1.087× | 1.060× to 1.113× | -1.4% | -3.8% to +0.8% |
| MD KNN, large | 1.107× | 1.084× | 1.077× to 1.096× | +2.2% | -0.5% to +3.6% |
| Needleman–Wunsch, stock | 0.887× | 0.883× ✓ | 0.874× to 0.902× | +0.4% | -1.7% to +2.0% |
| Merge Sort, stock | 0.804× | 0.815× ✓ | 0.808× to 0.833× | -1.3% | -2.9% to +0.1% |
| Merge Sort, large | 0.767× | 0.770× ✓ | 0.765× to 0.773× | -0.5% | -0.9% to +0.3% |
| Needleman–Wunsch, large | 0.725× | 0.716× ✓ | 0.702× to 0.735× | +1.2% | -0.9% to +3.1% |
| Stencil 3D, stock | 0.691× | 0.683× ✓ | 0.668× to 0.693× | +1.2% | -2.4% to +4.2% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.368× | 11.329× | 10.399× to 12.416× | +0.3% | -2.4% to +2.7% |
| FFT | 9.267× | 9.376× | 9.139× to 9.586× | -1.2% | -3.0% to +0.4% |
| Viterbi | 8.594× | 8.621× | 8.437× to 8.762× | -0.3% | -0.9% to +0.5% |
| FFT Transpose | 6.337× | 6.474× | 6.366× to 6.621× | -2.1% | -3.7% to -0.8% |
| BFS Queue | 3.697× | 3.725× | 3.604× to 3.848× | -0.8% | -3.8% to +2.1% |
| BFS Bulk | 3.089× | 3.112× | 3.022× to 3.221× | -0.7% | -4.5% to +3.2% |
| GEMM Blocked | 2.940× | 2.943× | 2.897× to 2.990× | -0.1% | -1.7% to +1.8% |
| KMP | 2.221× | 2.211× | 2.104× to 2.274× | +0.5% | -1.8% to +3.9% |
| GEMM Cubic | 0.271× | 0.269× ✓ | 0.264× to 0.280× | +0.6% | -1.5% to +2.7% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 14.612× | 15.112× | 13.240× to 16.893× | -3.3% | -6.4% to +1.5% |
| FFT | 9.349× | 9.445× | 9.200× to 9.667× | -1.0% | -2.2% to +1.1% |
| Viterbi | 8.678× | 8.683× | 8.529× to 8.810× | -0.1% | -0.9% to +0.7% |
| FFT Transpose | 6.457× | 6.457× | 6.337× to 6.558× | 0.0% | -2.1% to +2.0% |
| BFS Queue | 3.811× | 3.636× | 3.523× to 3.746× | +4.8% | -2.5% to +7.7% |
| GEMM Blocked | 2.772× | 2.780× | 2.720× to 2.836× | -0.3% | -1.8% to +0.9% |
| BFS Bulk | 2.746× | 2.746× | 2.666× to 2.866× | 0.0% | -4.1% to +2.6% |
| KMP | 2.261× | 2.219× | 2.155× to 2.266× | +1.9% | -0.5% to +4.4% |
| GEMM Cubic | 0.274× | 0.272× ✓ | 0.265× to 0.276× | +0.6% | -1.5% to +1.9% |
