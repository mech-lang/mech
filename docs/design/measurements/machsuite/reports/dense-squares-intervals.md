# MachSuite matched confidence intervals

Previous compiler `42c472b642` and new compiler `f0f31cff3e` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.345× → 1.312× | +2.5% | 1/10 | 1.475× → 1.467× | +0.6% | 0/10 |
| Stock | 1.224× → 1.225× | -0.1% | 3/10 | 1.214× → 1.203× | +0.9% | 3/10 |
| Large | 1.097× → 1.092× | +0.5% | 3/10 | 1.164× → 1.160× | +0.4% | 3/10 |
| Optimization | 1.218× → 1.206× | +1.0% | 7/30 | 1.278× → 1.270× | +0.6% | 6/30 |
| Holdout | 3.101× → 3.089× | +0.4% | 1/9 | 3.116× → 3.113× | +0.1% | 1/9 |
| All 39 | 1.511× → 1.498× | +0.8% | 8/39 | 1.570× → 1.562× | +0.5% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.545× | 2.718× | 2.423× to 2.928× | -6.4% | -29.6% to +0.3% |
| Stencil 2D, stock | 1.840× | 1.870× | 1.681× to 2.025× | -1.6% | -4.3% to +3.8% |
| SpMV CRS, stock | 1.714× | 1.763× | 1.591× to 2.251× | -2.8% | -23.5% to +18.0% |
| MD Grid, small | 1.770× | 1.678× | 1.634× to 1.811× | +5.5% | -5.2% to +18.9% |
| SpMV ELLPACK, small | 1.611× | 1.570× | 1.501× to 1.707× | +2.6% | -4.1% to +8.7% |
| MD KNN, small | 1.500× | 1.535× | 1.452× to 1.615× | -2.3% | -7.5% to +4.2% |
| SpMV CRS, small | 1.515× | 1.531× | 1.455× to 1.656× | -1.0% | -8.4% to +4.2% |
| Needleman–Wunsch, small | 1.519× | 1.500× | 1.373× to 1.565× | +1.3% | -6.7% to +13.9% |
| Radix Sort, small | 1.483× | 1.476× | 1.442× to 1.508× | +0.5% | -1.6% to +2.3% |
| MD Grid, stock | 1.314× | 1.383× | 1.297× to 1.515× | -5.0% | -14.3% to +3.6% |
| MD Grid, large | 1.360× | 1.367× | 1.264× to 1.419× | -0.5% | -10.2% to +8.8% |
| SpMV ELLPACK, large | 1.306× | 1.317× | 1.185× to 1.402× | -0.8% | -10.1% to +11.2% |
| Stencil 2D, large | 1.292× | 1.316× | 1.291× to 1.344× | -1.8% | -3.6% to +0.5% |
| Stencil 3D, large | 1.306× | 1.299× | 1.281× to 1.318× | +0.5% | -1.5% to +2.2% |
| Radix Sort, large | 1.308× | 1.297× | 1.276× to 1.325× | +0.8% | -1.2% to +3.1% |
| Radix Sort, stock | 1.170× | 1.166× | 1.141× to 1.195× | +0.4% | -1.0% to +2.1% |
| SpMV CRS, large | 1.113× | 1.143× | 1.080× to 1.225× | -2.6% | -9.0% to +8.9% |
| Merge Sort, small | 1.182× | 1.125× | 1.098× to 1.161× | +5.0% | +1.3% to +8.8% |
| Backprop, small | 1.223× | 1.095× | 1.088× to 1.105× | +11.7% | +10.5% to +12.4% |
| Backprop, stock | 1.202× | 1.069× | 1.067× to 1.076× | +12.4% | +11.8% to +13.0% |
| Backprop, large | 1.191× | 1.063× | 1.062× to 1.065× | +12.0% | +11.9% to +12.2% |
| Stencil 2D, small | 1.056× | 1.037× | 0.972× to 1.096× | +1.8% | -2.7% to +9.7% |
| MD KNN, stock | 1.038× | 1.029× | 0.995× to 1.084× | +0.9% | -3.6% to +5.2% |
| MD KNN, large | 0.910× | 0.930× ✓ | 0.912× to 0.948× | -2.2% | -5.2% to +1.3% |
| Stencil 3D, small | 0.869× | 0.862× ✓ | 0.806× to 0.931× | +0.9% | -9.0% to +9.1% |
| Merge Sort, stock | 0.834× | 0.814× ✓ | 0.799× to 0.828× | +2.4% | +0.1% to +3.2% |
| Needleman–Wunsch, stock | 0.782× | 0.793× ✓ | 0.775× to 0.806× | -1.3% | -2.2% to +0.8% |
| Merge Sort, large | 0.776× | 0.777× ✓ | 0.773× to 0.781× | 0.0% | -0.6% to +0.4% |
| Stencil 3D, stock | 0.750× | 0.742× ✓ | 0.725× to 0.767× | +1.1% | -2.7% to +3.5% |
| Needleman–Wunsch, large | 0.690× | 0.686× ✓ | 0.670× to 0.702× | +0.5% | -1.3% to +2.2% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.380× | 2.433× | 2.212× to 2.706× | -2.2% | -11.8% to +7.1% |
| Stencil 2D, stock | 2.462× | 2.403× | 2.350× to 2.517× | +2.4% | -2.7% to +6.3% |
| SpMV ELLPACK, stock | 2.380× | 2.398× | 1.618× to 2.731× | -0.8% | -30.9% to +48.6% |
| MD Grid, small | 1.898× | 1.775× | 1.661× to 2.011× | +7.0% | -11.1% to +19.1% |
| Needleman–Wunsch, small | 1.701× | 1.691× | 1.656× to 1.722× | +0.5% | -1.8% to +2.9% |
| SpMV CRS, small | 1.518× | 1.574× | 1.481× to 1.687× | -3.6% | -9.1% to +7.4% |
| SpMV ELLPACK, small | 1.476× | 1.558× | 1.438× to 1.673× | -5.3% | -11.3% to +3.4% |
| SpMV ELLPACK, large | 1.452× | 1.530× | 1.444× to 1.591× | -5.1% | -9.2% to +4.9% |
| Stencil 2D, large | 1.510× | 1.524× | 1.502× to 1.554× | -1.0% | -2.8% to +1.1% |
| Radix Sort, small | 1.442× | 1.443× | 1.420× to 1.469× | -0.1% | -2.3% to +2.1% |
| SpMV CRS, large | 1.342× | 1.431× | 1.304× to 1.662× | -6.2% | -18.8% to +3.1% |
| Radix Sort, large | 1.328× | 1.334× | 1.326× to 1.347× | -0.4% | -1.6% to +0.1% |
| MD Grid, large | 1.362× | 1.328× | 1.219× to 1.398× | +2.6% | -8.2% to +13.0% |
| MD Grid, stock | 1.277× | 1.322× | 1.252× to 1.478× | -3.5% | -13.9% to +11.3% |
| MD KNN, small | 1.258× | 1.318× | 1.280× to 1.381× | -4.6% | -6.9% to 0.0% |
| Stencil 3D, large | 1.326× | 1.294× | 1.277× to 1.307× | +2.4% | +0.5% to +4.0% |
| SpMV CRS, stock | 1.211× | 1.231× | 1.169× to 1.265× | -1.6% | -4.7% to +6.6% |
| Radix Sort, stock | 1.211× | 1.212× | 1.195× to 1.231× | -0.1% | -1.1% to +2.7% |
| Stencil 3D, small | 1.169× | 1.117× | 1.064× to 1.184× | +4.6% | -2.2% to +8.5% |
| Merge Sort, small | 1.099× | 1.108× | 1.077× to 1.127× | -0.8% | -5.7% to +3.6% |
| Backprop, small | 1.220× | 1.096× | 1.091× to 1.100× | +11.3% | +10.7% to +12.2% |
| MD KNN, stock | 1.064× | 1.076× | 1.052× to 1.094× | -1.1% | -2.7% to +2.7% |
| Backprop, stock | 1.200× | 1.068× | 1.065× to 1.070× | +12.3% | +12.1% to +12.7% |
| Backprop, large | 1.192× | 1.064× | 1.063× to 1.066× | +12.0% | +11.8% to +12.2% |
| MD KNN, large | 0.886× | 0.882× ✓ | 0.875× to 0.895× | +0.4% | -1.1% to +1.8% |
| Needleman–Wunsch, stock | 0.877× | 0.873× ✓ | 0.862× to 0.890× | +0.5% | -1.2% to +1.5% |
| Merge Sort, stock | 0.817× | 0.811× ✓ | 0.801× to 0.830× | +0.7% | -1.4% to +2.0% |
| Needleman–Wunsch, large | 0.799× | 0.800× ✓ | 0.786× to 0.807× | 0.0% | -1.3% to +0.9% |
| Merge Sort, large | 0.769× | 0.770× ✓ | 0.767× to 0.776× | -0.1% | -0.7% to +0.7% |
| Stencil 3D, stock | 0.692× | 0.683× ✓ | 0.671× to 0.702× | +1.2% | -1.5% to +5.1% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.273× | 9.185× | 8.921× to 9.420× | +1.0% | -0.7% to +3.0% |
| Viterbi | 8.356× | 8.336× | 8.149× to 8.487× | +0.2% | -0.3% to +0.7% |
| AES | 6.937× | 6.981× | 6.056× to 7.786× | -0.6% | -5.1% to +3.3% |
| FFT Transpose | 6.437× | 6.373× | 6.165× to 6.486× | +1.0% | -0.6% to +3.4% |
| BFS Queue | 2.991× | 2.968× | 2.707× to 3.099× | +0.8% | -9.9% to +13.2% |
| GEMM Blocked | 2.411× | 2.428× | 2.400× to 2.462× | -0.7% | -2.1% to +0.4% |
| BFS Bulk | 2.385× | 2.355× | 2.298× to 2.558× | +1.3% | -5.3% to +8.8% |
| KMP | 1.659× | 1.654× | 1.390× to 1.765× | +0.2% | -1.5% to +1.7% |
| GEMM Cubic | 0.269× | 0.268× ✓ | 0.266× to 0.273× | +0.4% | -1.5% to +1.5% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.308× | 9.281× | 9.094× to 9.461× | +0.3% | -1.0% to +1.7% |
| AES | 8.933× | 9.088× | 8.000× to 9.918× | -1.7% | -8.1% to +2.4% |
| Viterbi | 8.309× | 8.317× | 8.141× to 8.521× | -0.1% | -0.9% to +0.6% |
| FFT Transpose | 6.311× | 6.223× | 6.134× to 6.405× | +1.4% | -1.0% to +3.5% |
| BFS Queue | 2.638× | 2.716× | 2.535× to 2.828× | -2.9% | -6.5% to +6.2% |
| GEMM Blocked | 2.305× | 2.302× | 2.260× to 2.343× | +0.2% | -1.4% to +1.1% |
| BFS Bulk | 2.229× | 2.165× | 2.115× to 2.259× | +2.9% | -1.7% to +9.7% |
| KMP | 1.765× | 1.750× | 1.695× to 1.777× | +0.8% | +0.2% to +3.4% |
| GEMM Cubic | 0.266× | 0.265× ✓ | 0.262× to 0.268× | +0.1% | -1.2% to +2.5% |
