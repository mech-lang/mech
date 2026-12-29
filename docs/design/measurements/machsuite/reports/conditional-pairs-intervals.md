# MachSuite matched confidence intervals

Previous compiler `6545c916b2` and new compiler `527da6d673` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.394× → 1.402× | -0.5% | 1/10 | 1.570× → 1.569× | +0.1% | 0/10 |
| Stock | 1.261× → 1.254× | +0.5% | 3/10 | 1.301× → 1.281× | +1.6% | 3/10 |
| Large | 1.230× → 1.202× | +2.3% | 2/10 | 1.274× → 1.259× | +1.2% | 2/10 |
| Optimization | 1.293× → 1.283× | +0.8% | 6/30 | 1.375× → 1.363× | +0.9% | 5/30 |
| Holdout | 3.678× → 3.671× | +0.2% | 1/9 | 3.718× → 3.724× | -0.1% | 1/9 |
| All 39 | 1.646× → 1.636× | +0.6% | 7/39 | 1.730× → 1.718× | +0.7% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.024× | 2.067× | 1.855× to 2.150× | -2.0% | -3.8% to +1.8% |
| MD Grid, small | 2.008× | 2.044× | 1.972× to 2.228× | -1.8% | -10.0% to +3.6% |
| SpMV CRS, stock | 1.717× | 1.692× | 1.604× to 1.763× | +1.5% | -4.4% to +6.4% |
| Backprop, small | 1.658× | 1.655× | 1.652× to 1.662× | +0.2% | -0.4% to +1.2% |
| MD KNN, small | 1.657× | 1.643× | 1.586× to 1.706× | +0.9% | -3.9% to +5.0% |
| Backprop, stock | 1.641× | 1.643× | 1.640× to 1.646× | -0.1% | -0.4% to +0.1% |
| Backprop, large | 1.636× | 1.634× | 1.631× to 1.637× | +0.1% | -0.1% to +0.2% |
| Radix Sort, small | 1.605× | 1.596× | 1.565× to 1.625× | +0.5% | -1.4% to +2.4% |
| SpMV ELLPACK, stock | 1.517× | 1.577× | 1.450× to 1.663× | -3.8% | -11.2% to +4.5% |
| SpMV ELLPACK, small | 1.556× | 1.571× | 1.443× to 1.658× | -0.9% | -7.1% to +6.8% |
| SpMV CRS, small | 1.545× | 1.515× | 1.400× to 1.675× | +2.0% | -7.8% to +6.2% |
| MD Grid, stock | 1.692× | 1.491× | 1.438× to 1.610× | +13.5% | +2.6% to +21.7% |
| Radix Sort, large | 1.404× | 1.400× | 1.395× to 1.411× | +0.3% | -0.4% to +1.5% |
| Stencil 2D, large | 1.379× | 1.376× | 1.355× to 1.412× | +0.3% | -1.8% to +2.8% |
| SpMV CRS, large | 1.464× | 1.370× | 1.197× to 1.655× | +6.9% | -24.7% to +33.7% |
| MD Grid, large | 1.680× | 1.351× | 1.340× to 1.483× | +24.4% | +11.9% to +25.5% |
| Needleman–Wunsch, small | 1.399× | 1.350× | 1.330× to 1.373× | +3.6% | +1.4% to +6.3% |
| SpMV ELLPACK, large | 1.296× | 1.341× | 1.257× to 1.404× | -3.3% | -11.9% to +5.4% |
| Stencil 3D, large | 1.327× | 1.336× | 1.310× to 1.353× | -0.6% | -2.9% to +3.0% |
| Radix Sort, stock | 1.280× | 1.298× | 1.286× to 1.310× | -1.4% | -2.3% to +0.2% |
| Merge Sort, small | 1.161× | 1.181× | 1.151× to 1.226× | -1.7% | -6.3% to +0.8% |
| MD KNN, stock | 1.139× | 1.125× | 1.091× to 1.158× | +1.3% | -2.3% to +4.4% |
| MD KNN, large | 1.087× | 1.114× | 1.097× to 1.148× | -2.4% | -5.5% to +1.4% |
| Stencil 2D, small | 0.973× | 1.018× | 0.947× to 1.100× | -4.4% | -10.2% to +3.6% |
| Stencil 3D, small | 0.826× | 0.856× ✓ | 0.790× to 0.909× | -3.5% | -9.4% to +7.4% |
| Merge Sort, stock | 0.828× | 0.831× ✓ | 0.812× to 0.842× | -0.4% | -2.2% to +2.1% |
| Needleman–Wunsch, stock | 0.794× | 0.802× ✓ | 0.790× to 0.819× | -1.1% | -3.1% to +0.3% |
| Merge Sort, large | 0.777× | 0.776× ✓ | 0.772× to 0.778× | +0.2% | -0.3% to +0.9% |
| Stencil 3D, stock | 0.724× | 0.733× ✓ | 0.713× to 0.746× | -1.3% | -3.4% to +1.8% |
| Needleman–Wunsch, large | 0.698× | 0.696× ✓ | 0.690× to 0.706× | +0.3% | -0.6% to +1.0% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.473× | 2.500× | 2.316× to 2.694× | -1.1% | -7.7% to +4.5% |
| Stencil 2D, stock | 2.521× | 2.456× | 2.404× to 2.584× | +2.6% | -1.6% to +5.4% |
| SpMV ELLPACK, stock | 1.930× | 1.900× | 1.738× to 2.043× | +1.6% | -7.3% to +7.1% |
| MD Grid, small | 2.039× | 1.869× | 1.834× to 1.945× | +9.1% | +4.7% to +12.0% |
| Needleman–Wunsch, small | 1.706× | 1.770× | 1.717× to 1.963× | -3.6% | -12.4% to +2.5% |
| Backprop, small | 1.649× | 1.649× | 1.645× to 1.663× | 0.0% | -0.8% to +1.1% |
| Backprop, stock | 1.643× | 1.645× | 1.642× to 1.648× | -0.1% | -0.3% to +0.2% |
| Backprop, large | 1.636× | 1.634× | 1.632× to 1.637× | +0.1% | 0.0% to +0.3% |
| SpMV CRS, large | 1.590× | 1.611× | 1.524× to 1.775× | -1.3% | -10.2% to +4.4% |
| SpMV ELLPACK, small | 1.571× | 1.607× | 1.456× to 1.731× | -2.2% | -7.8% to +7.3% |
| Radix Sort, small | 1.578× | 1.600× | 1.569× to 1.627× | -1.4% | -2.9% to +1.3% |
| Stencil 2D, large | 1.594× | 1.594× | 1.576× to 1.614× | 0.0% | -1.6% to +1.2% |
| MD Grid, large | 1.662× | 1.514× | 1.403× to 1.532× | +9.8% | +5.1% to +17.5% |
| MD KNN, small | 1.455× | 1.485× | 1.434× to 1.546× | -2.0% | -6.5% to +2.6% |
| SpMV CRS, small | 1.483× | 1.464× | 1.380× to 1.630× | +1.3% | -8.2% to +8.4% |
| MD Grid, stock | 1.618× | 1.443× | 1.376× to 1.620× | +12.1% | -0.3% to +25.3% |
| Radix Sort, large | 1.430× | 1.435× | 1.419× to 1.449× | -0.4% | -1.4% to +1.3% |
| SpMV ELLPACK, large | 1.427× | 1.385× | 1.333× to 1.435× | +3.0% | -2.6% to +10.9% |
| SpMV CRS, stock | 1.356× | 1.356× | 1.289× to 1.462× | 0.0% | -7.2% to +9.0% |
| Radix Sort, stock | 1.340× | 1.338× | 1.328× to 1.347× | +0.2% | -0.9% to +1.3% |
| Stencil 3D, large | 1.298× | 1.290× | 1.271× to 1.309× | +0.7% | -0.8% to +2.8% |
| MD KNN, stock | 1.223× | 1.226× | 1.193× to 1.248× | -0.2% | -3.2% to +2.8% |
| Stencil 3D, small | 1.100× | 1.100× | 1.051× to 1.154× | 0.0% | -4.5% to +8.0% |
| MD KNN, large | 1.091× | 1.082× | 1.068× to 1.103× | +0.8% | -1.8% to +2.9% |
| Merge Sort, small | 1.089× | 1.077× | 1.056× to 1.107× | +1.1% | -3.3% to +3.4% |
| Needleman–Wunsch, stock | 0.891× | 0.882× ✓ | 0.872× to 0.898× | +1.0% | -0.9% to +2.3% |
| Merge Sort, stock | 0.806× | 0.808× ✓ | 0.797× to 0.819× | -0.2% | -1.4% to +1.7% |
| Merge Sort, large | 0.771× | 0.772× ✓ | 0.768× to 0.774× | -0.1% | -0.9% to +0.4% |
| Needleman–Wunsch, large | 0.731× | 0.733× ✓ | 0.723× to 0.743× | -0.3% | -2.2% to +0.5% |
| Stencil 3D, stock | 0.673× | 0.678× ✓ | 0.670× to 0.689× | -0.7% | -2.9% to +1.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.476× | 11.398× | 10.542× to 12.458× | +0.7% | -2.7% to +4.1% |
| FFT | 9.299× | 9.228× | 9.068× to 9.423× | +0.8% | -0.6% to +2.6% |
| Viterbi | 8.403× | 8.406× | 8.289× to 8.657× | 0.0% | -0.2% to +0.2% |
| FFT Transpose | 6.779× | 6.819× | 6.700× to 6.994× | -0.6% | -2.7% to +1.1% |
| BFS Queue | 3.656× | 3.702× | 3.618× to 3.800× | -1.3% | -4.3% to +1.6% |
| BFS Bulk | 3.004× | 2.966× | 2.856× to 3.074× | +1.3% | -2.7% to +5.7% |
| GEMM Blocked | 2.931× | 2.932× | 2.889× to 2.979× | 0.0% | -1.8% to +0.6% |
| KMP | 2.295× | 2.298× | 2.238× to 2.336× | -0.2% | -1.1% to +1.4% |
| GEMM Cubic | 0.274× | 0.272× ✓ | 0.269× to 0.275× | +0.9% | -0.4% to +1.7% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.333× | 15.279× | 13.724× to 15.888× | +0.4% | -2.5% to +2.9% |
| FFT | 9.352× | 9.377× | 9.199× to 9.487× | -0.3% | -1.0% to +1.1% |
| Viterbi | 8.574× | 8.579× | 8.374× to 8.723× | -0.1% | -0.3% to +0.1% |
| FFT Transpose | 6.684× | 6.815× | 6.628× to 6.888× | -1.9% | -3.4% to +0.8% |
| BFS Queue | 3.667× | 3.629× | 3.528× to 3.727× | +1.0% | -2.3% to +2.9% |
| GEMM Blocked | 2.771× | 2.795× | 2.749× to 2.832× | -0.9% | -2.0% to +0.6% |
| BFS Bulk | 2.701× | 2.667× | 2.618× to 2.766× | +1.3% | -1.0% to +3.2% |
| KMP | 2.273× | 2.271× | 1.840× to 2.318× | +0.1% | -1.8% to +1.8% |
| GEMM Cubic | 0.265× | 0.268× ✓ | 0.265× to 0.270× | -0.9% | -2.2% to +1.0% |
