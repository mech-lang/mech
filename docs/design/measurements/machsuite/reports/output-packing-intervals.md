# MachSuite matched confidence intervals

Previous compiler `16e1e70b0b` and new compiler `6802f5311e` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.455× → 1.456× | -0.1% | 1/10 | 1.581× → 1.592× | -0.7% | 0/10 |
| Stock | 1.283× → 1.290× | -0.5% | 3/10 | 1.317× → 1.322× | -0.4% | 3/10 |
| Large | 1.219× → 1.222× | -0.2% | 2/10 | 1.267× → 1.279× | -0.9% | 2/10 |
| Optimization | 1.315× → 1.319× | -0.3% | 6/30 | 1.382× → 1.391× | -0.7% | 5/30 |
| Holdout | 3.678× → 3.671× | +0.2% | 1/9 | 3.675× → 3.705× | -0.8% | 1/9 |
| All 39 | 1.668× → 1.670× | -0.2% | 7/39 | 1.732× → 1.744× | -0.7% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| MD Grid, small | 2.087× | 2.138× | 2.031× to 2.190× | -2.4% | -6.7% to +14.9% |
| Stencil 2D, stock | 2.329× | 2.110× | 1.971× to 2.224× | +10.4% | +6.7% to +14.7% |
| MD KNN, small | 1.706× | 1.779× | 1.691× to 1.834× | -4.1% | -8.7% to +0.8% |
| MD Grid, stock | 1.666× | 1.771× | 1.686× to 1.845× | -6.0% | -9.3% to +1.6% |
| SpMV CRS, stock | 1.719× | 1.719× | 1.651× to 1.842× | 0.0% | -6.5% to +6.4% |
| SpMV ELLPACK, small | 1.571× | 1.700× | 1.541× to 1.826× | -7.5% | -11.7% to +0.9% |
| MD Grid, large | 1.629× | 1.654× | 1.589× to 1.678× | -1.5% | -7.2% to +5.0% |
| Backprop, small | 1.657× | 1.652× | 1.649× to 1.665× | +0.3% | -0.5% to +1.1% |
| SpMV CRS, small | 1.697× | 1.652× | 1.516× to 1.765× | +2.8% | -6.2% to +15.5% |
| Backprop, stock | 1.642× | 1.643× | 1.640× to 1.648× | -0.1% | -0.3% to +0.2% |
| Backprop, large | 1.635× | 1.633× | 1.631× to 1.636× | +0.1% | -0.1% to +0.3% |
| Radix Sort, small | 1.639× | 1.607× | 1.586× to 1.641× | +2.0% | -1.8% to +4.1% |
| SpMV ELLPACK, stock | 1.517× | 1.517× | 1.431× to 1.591× | 0.0% | -6.7% to +6.5% |
| Needleman–Wunsch, small | 1.401× | 1.405× | 1.365× to 1.447× | -0.3% | -2.6% to +2.7% |
| Stencil 3D, large | 1.312× | 1.399× | 1.375× to 1.428× | -6.2% | -8.7% to -4.5% |
| Radix Sort, large | 1.403× | 1.391× | 1.380× to 1.405× | +0.8% | -0.1% to +1.6% |
| SpMV CRS, large | 1.407× | 1.383× | 1.247× to 1.715× | +1.7% | -24.2% to +27.7% |
| Stencil 2D, large | 1.374× | 1.383× | 1.359× to 1.409× | -0.6% | -2.8% to +1.1% |
| Radix Sort, stock | 1.280× | 1.290× | 1.270× to 1.300× | -0.7% | -1.7% to +0.5% |
| SpMV ELLPACK, large | 1.266× | 1.213× | 1.145× to 1.306× | +4.4% | -6.2% to +11.4% |
| Merge Sort, small | 1.167× | 1.173× | 1.154× to 1.196× | -0.5% | -3.0% to +1.5% |
| MD KNN, stock | 1.139× | 1.130× | 1.104× to 1.174× | +0.8% | -4.1% to +4.7% |
| MD KNN, large | 1.122× | 1.121× | 1.104× to 1.134× | +0.1% | -2.5% to +1.7% |
| Stencil 2D, small | 1.037× | 1.037× | 0.982× to 1.111× | 0.0% | -8.6% to +5.5% |
| Stencil 3D, small | 0.971× | 0.882× ✓ | 0.843× to 0.912× | +10.1% | +1.7% to +17.8% |
| Merge Sort, stock | 0.842× | 0.837× ✓ | 0.816× to 0.849× | +0.6% | -1.3% to +2.8% |
| Stencil 3D, stock | 0.755× | 0.823× ✓ | 0.804× to 0.831× | -8.3% | -10.0% to -5.3% |
| Needleman–Wunsch, stock | 0.786× | 0.791× ✓ | 0.786× to 0.800× | -0.7% | -2.2% to +1.2% |
| Merge Sort, large | 0.776× | 0.778× ✓ | 0.774× to 0.781× | -0.3% | -0.6% to +0.3% |
| Needleman–Wunsch, large | 0.696× | 0.698× ✓ | 0.688× to 0.705× | -0.3% | -1.3% to +0.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.754× | 2.541× | 2.491× to 2.608× | +8.4% | +5.5% to +11.4% |
| Stencil 2D, small | 2.421× | 2.369× | 2.264× to 2.577× | +2.2% | -6.4% to +6.8% |
| MD Grid, small | 2.030× | 2.064× | 1.980× to 2.224× | -1.6% | -10.3% to +7.1% |
| SpMV ELLPACK, stock | 1.870× | 1.820× | 1.675× to 1.938× | +2.7% | -3.7% to +7.3% |
| Needleman–Wunsch, small | 1.733× | 1.803× | 1.743× to 1.879× | -3.9% | -8.2% to +0.3% |
| MD Grid, stock | 1.630× | 1.650× | 1.621× to 1.781× | -1.2% | -8.8% to +5.9% |
| Backprop, small | 1.663× | 1.650× | 1.647× to 1.665× | +0.8% | -0.5% to +1.5% |
| Backprop, stock | 1.646× | 1.647× | 1.643× to 1.649× | 0.0% | -0.2% to +0.2% |
| Backprop, large | 1.635× | 1.635× | 1.633× to 1.639× | 0.0% | -0.3% to +0.2% |
| MD Grid, large | 1.667× | 1.628× | 1.548× to 1.688× | +2.4% | -6.9% to +6.9% |
| SpMV CRS, small | 1.519× | 1.611× | 1.519× to 1.768× | -5.7% | -11.3% to +1.2% |
| Stencil 2D, large | 1.609× | 1.591× | 1.572× to 1.631× | +1.1% | -0.5% to +1.9% |
| Radix Sort, small | 1.586× | 1.578× | 1.567× to 1.619× | +0.5% | -2.0% to +2.4% |
| SpMV CRS, large | 1.569× | 1.562× | 1.500× to 1.674× | +0.4% | -5.9% to +8.9% |
| SpMV ELLPACK, large | 1.368× | 1.474× | 1.379× to 1.562× | -7.1% | -11.5% to +1.7% |
| MD KNN, small | 1.470× | 1.462× | 1.409× to 1.531× | +0.5% | -2.5% to +4.9% |
| SpMV ELLPACK, small | 1.483× | 1.449× | 1.345× to 1.572× | +2.4% | -3.5% to +11.7% |
| SpMV CRS, stock | 1.410× | 1.440× | 1.366× to 1.620× | -2.1% | -13.7% to +3.5% |
| Radix Sort, large | 1.428× | 1.421× | 1.409× to 1.437× | +0.5% | -0.8% to +1.5% |
| Stencil 3D, large | 1.291× | 1.391× | 1.375× to 1.420× | -7.2% | -9.3% to -6.0% |
| Radix Sort, stock | 1.342× | 1.345× | 1.332× to 1.357× | -0.2% | -1.2% to +1.2% |
| Stencil 3D, small | 1.224× | 1.237× | 1.179× to 1.305× | -1.0% | -7.3% to +5.5% |
| MD KNN, stock | 1.220× | 1.214× | 1.199× to 1.239× | +0.5% | -1.8% to +1.9% |
| MD KNN, large | 1.092× | 1.087× | 1.067× to 1.105× | +0.5% | -1.6% to +2.7% |
| Merge Sort, small | 1.071× | 1.083× | 1.047× to 1.110× | -1.1% | -3.8% to +3.1% |
| Needleman–Wunsch, stock | 0.887× | 0.884× ✓ | 0.872× to 0.897× | +0.4% | -1.3% to +1.8% |
| Merge Sort, stock | 0.807× | 0.800× ✓ | 0.793× to 0.814× | +0.9% | -0.6% to +2.2% |
| Stencil 3D, stock | 0.686× | 0.783× ✓ | 0.767× to 0.796× | -12.4% | -14.8% to -10.0% |
| Merge Sort, large | 0.770× | 0.769× ✓ | 0.767× to 0.774× | +0.2% | -0.7% to +0.7% |
| Needleman–Wunsch, large | 0.729× | 0.727× ✓ | 0.721× to 0.734× | +0.3% | -0.4% to +1.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.620× | 11.388× | 10.471× to 12.707× | +2.0% | -1.7% to +6.2% |
| FFT | 9.253× | 9.288× | 9.099× to 9.491× | -0.4% | -2.7% to +1.5% |
| Viterbi | 8.671× | 8.658× | 8.605× to 8.749× | +0.1% | -0.1% to +0.4% |
| FFT Transpose | 6.539× | 6.493× | 6.389× to 6.645× | +0.7% | -2.1% to +2.9% |
| BFS Queue | 3.724× | 3.781× | 3.665× to 3.875× | -1.5% | -4.2% to +2.4% |
| BFS Bulk | 3.125× | 3.053× | 2.961× to 3.117× | +2.3% | -0.3% to +4.4% |
| GEMM Blocked | 2.860× | 2.921× | 2.874× to 2.962× | -2.1% | -4.0% to +0.1% |
| KMP | 2.245× | 2.225× | 2.132× to 2.293× | +0.9% | -2.3% to +2.6% |
| GEMM Cubic | 0.270× | 0.271× ✓ | 0.269× to 0.274× | -0.4% | -2.3% to +1.2% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 14.833× | 15.500× | 14.888× to 15.749× | -4.3% | -6.1% to 0.0% |
| FFT | 9.361× | 9.432× | 9.210× to 9.719× | -0.7% | -2.9% to +2.4% |
| Viterbi | 8.673× | 8.683× | 8.601× to 8.746× | -0.1% | -0.6% to +0.1% |
| FFT Transpose | 6.453× | 6.440× | 6.350× to 6.523× | +0.2% | -1.1% to +1.9% |
| BFS Queue | 3.665× | 3.754× | 3.561× to 3.942× | -2.4% | -7.7% to +3.2% |
| GEMM Blocked | 2.737× | 2.721× | 2.690× to 2.773× | +0.6% | -1.3% to +2.5% |
| BFS Bulk | 2.691× | 2.691× | 2.608× to 2.772× | 0.0% | -3.2% to +4.2% |
| KMP | 2.222× | 2.230× | 2.166× to 2.330× | -0.4% | -2.4% to +2.0% |
| GEMM Cubic | 0.262× | 0.262× ✓ | 0.259× to 0.265× | -0.1% | -1.5% to +1.5% |
