# MachSuite matched confidence intervals

Previous compiler `6802f5311e` and new compiler `6545c916b2` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.426× → 1.427× | -0.1% | 1/10 | 1.577× → 1.583× | -0.4% | 0/10 |
| Stock | 1.278× → 1.270× | +0.7% | 3/10 | 1.310× → 1.301× | +0.7% | 3/10 |
| Large | 1.214× → 1.211× | +0.3% | 2/10 | 1.272× → 1.264× | +0.7% | 2/10 |
| Optimization | 1.303× → 1.300× | +0.3% | 6/30 | 1.380× → 1.376× | +0.3% | 5/30 |
| Holdout | 3.515× → 3.514× | 0.0% | 1/9 | 3.521× → 3.501× | +0.6% | 1/9 |
| All 39 | 1.638× → 1.635× | +0.2% | 7/39 | 1.713× → 1.707× | +0.4% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.199× | 2.285× | 2.125× to 2.333× | -3.8% | -6.3% to -0.3% |
| MD Grid, small | 2.135× | 2.180× | 2.113× to 2.286× | -2.1% | -8.1% to +5.2% |
| MD Grid, stock | 1.738× | 1.776× | 1.692× to 1.830× | -2.1% | -7.4% to +5.8% |
| MD KNN, small | 1.657× | 1.665× | 1.613× to 1.770× | -0.4% | -5.4% to +5.0% |
| SpMV CRS, small | 1.612× | 1.661× | 1.547× to 1.807× | -2.9% | -14.8% to +0.1% |
| SpMV CRS, stock | 1.705× | 1.655× | 1.578× to 1.767× | +3.0% | -4.2% to +7.1% |
| Backprop, small | 1.652× | 1.651× | 1.648× to 1.653× | +0.1% | -0.1% to +0.3% |
| Backprop, stock | 1.643× | 1.643× | 1.639× to 1.647× | 0.0% | -0.3% to +0.2% |
| Backprop, large | 1.634× | 1.633× | 1.631× to 1.635× | +0.1% | -0.1% to +0.2% |
| MD Grid, large | 1.678× | 1.605× | 1.539× to 1.682× | +4.5% | -3.1% to +9.4% |
| Radix Sort, small | 1.595× | 1.605× | 1.590× to 1.625× | -0.6% | -1.7% to +0.4% |
| SpMV ELLPACK, small | 1.501× | 1.458× | 1.339× to 1.594× | +2.9% | -4.4% to +10.9% |
| Needleman–Wunsch, small | 1.415× | 1.413× | 1.380× to 1.455× | +0.2% | -2.5% to +1.9% |
| SpMV CRS, large | 1.350× | 1.410× | 1.186× to 1.681× | -4.3% | -25.9% to +29.2% |
| Radix Sort, large | 1.401× | 1.402× | 1.397× to 1.414× | -0.1% | -1.1% to +0.8% |
| SpMV ELLPACK, stock | 1.410× | 1.377× | 1.304× to 1.483× | +2.4% | -3.4% to +8.2% |
| Stencil 2D, large | 1.376× | 1.371× | 1.338× to 1.405× | +0.4% | -2.0% to +2.5% |
| Radix Sort, stock | 1.294× | 1.313× | 1.289× to 1.331× | -1.5% | -2.5% to +0.3% |
| Stencil 3D, large | 1.383× | 1.300× | 1.283× to 1.334× | +6.4% | +3.6% to +7.9% |
| SpMV ELLPACK, large | 1.193× | 1.219× | 1.154× to 1.294× | -2.1% | -8.4% to +7.5% |
| Merge Sort, small | 1.192× | 1.138× | 1.111× to 1.175× | +4.7% | +0.6% to +7.0% |
| MD KNN, stock | 1.107× | 1.127× | 1.099× to 1.151× | -1.7% | -3.6% to +0.7% |
| MD KNN, large | 1.102× | 1.109× | 1.090× to 1.125× | -0.7% | -2.8% to +3.1% |
| Stencil 2D, small | 1.086× | 1.067× | 1.027× to 1.127× | +1.8% | -4.4% to +6.5% |
| Stencil 3D, small | 0.840× | 0.878× ✓ | 0.832× to 0.937× | -4.3% | -9.2% to +2.7% |
| Merge Sort, stock | 0.822× | 0.829× ✓ | 0.817× to 0.854× | -0.8% | -2.7% to +0.4% |
| Needleman–Wunsch, stock | 0.791× | 0.790× ✓ | 0.774× to 0.801× | +0.2% | -1.3% to +2.7% |
| Merge Sort, large | 0.774× | 0.773× ✓ | 0.771× to 0.788× | +0.2% | -0.3% to +0.5% |
| Stencil 3D, stock | 0.829× | 0.741× ✓ | 0.730× to 0.751× | +12.0% | +9.9% to +14.9% |
| Needleman–Wunsch, large | 0.694× | 0.703× ✓ | 0.692× to 0.715× | -1.2% | -3.0% to +1.0% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.556× | 2.585× | 2.379× to 2.702× | -1.1% | -6.5% to +6.1% |
| Stencil 2D, stock | 2.517× | 2.550× | 2.484× to 2.617× | -1.3% | -3.5% to +1.6% |
| MD Grid, small | 2.003× | 2.017× | 1.958× to 2.146× | -0.7% | -6.5% to +5.9% |
| Needleman–Wunsch, small | 1.737× | 1.787× | 1.727× to 1.837× | -2.8% | -5.4% to +0.7% |
| SpMV ELLPACK, stock | 1.800× | 1.740× | 1.648× to 1.829× | +3.4% | 0.0% to +7.5% |
| MD Grid, stock | 1.629× | 1.679× | 1.598× to 1.792× | -3.0% | -9.4% to +4.4% |
| Backprop, small | 1.649× | 1.649× | 1.645× to 1.652× | 0.0% | -0.1% to +0.4% |
| Backprop, stock | 1.642× | 1.644× | 1.640× to 1.649× | -0.2% | -0.4% to +0.1% |
| Backprop, large | 1.632× | 1.636× | 1.632× to 1.637× | -0.2% | -0.3% to +0.1% |
| Stencil 2D, large | 1.602× | 1.619× | 1.582× to 1.659× | -1.1% | -2.1% to +0.7% |
| SpMV CRS, large | 1.569× | 1.590× | 1.500× to 2.139× | -1.3% | -27.3% to +7.0% |
| Radix Sort, small | 1.592× | 1.587× | 1.570× to 1.611× | +0.3% | -2.0% to +2.2% |
| MD Grid, large | 1.620× | 1.571× | 1.529× to 1.667× | +3.1% | -6.2% to +8.5% |
| SpMV ELLPACK, small | 1.556× | 1.556× | 1.491× to 1.768× | 0.0% | -10.8% to +4.9% |
| SpMV CRS, small | 1.438× | 1.474× | 1.377× to 1.592× | -2.4% | -10.6% to +2.4% |
| MD KNN, small | 1.454× | 1.439× | 1.412× to 1.500× | +1.1% | -3.1% to +3.8% |
| Radix Sort, large | 1.424× | 1.419× | 1.412× to 1.429× | +0.3% | -0.5% to +1.2% |
| SpMV ELLPACK, large | 1.432× | 1.414× | 1.345× to 1.542× | +1.3% | -5.9% to +6.5% |
| SpMV CRS, stock | 1.336× | 1.364× | 1.315× to 1.491× | -2.0% | -10.5% to +9.0% |
| Radix Sort, stock | 1.321× | 1.338× | 1.319× to 1.371× | -1.3% | -2.7% to +0.6% |
| Stencil 3D, large | 1.384× | 1.292× | 1.271× to 1.304× | +7.1% | +6.1% to +9.1% |
| MD KNN, stock | 1.219× | 1.230× | 1.203× to 1.253× | -0.9% | -2.3% to +2.4% |
| Stencil 3D, small | 1.162× | 1.162× | 1.078× to 1.202× | 0.0% | -3.4% to +7.2% |
| MD KNN, large | 1.062× | 1.076× | 1.049× to 1.090× | -1.3% | -3.2% to +1.8% |
| Merge Sort, small | 1.078× | 1.060× | 1.042× to 1.092× | +1.7% | -1.1% to +3.4% |
| Needleman–Wunsch, stock | 0.888× | 0.895× ✓ | 0.871× to 0.906× | -0.8% | -1.9% to +1.5% |
| Merge Sort, stock | 0.806× | 0.811× ✓ | 0.794× to 0.827× | -0.6% | -2.2% to +1.2% |
| Merge Sort, large | 0.767× | 0.769× ✓ | 0.766× to 0.772× | -0.2% | -0.6% to +0.4% |
| Needleman–Wunsch, large | 0.724× | 0.731× ✓ | 0.716× to 0.745× | -0.9% | -3.2% to +1.8% |
| Stencil 3D, stock | 0.797× | 0.697× ✓ | 0.687× to 0.705× | +14.3% | +11.8% to +16.3% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.428× | 9.463× | 9.278× to 9.574× | -0.4% | -2.5% to +1.3% |
| Viterbi | 8.508× | 8.511× | 8.315× to 8.644× | 0.0% | -0.3% to +0.2% |
| AES | 8.085× | 8.057× | 7.403× to 8.933× | +0.3% | -2.3% to +4.0% |
| FFT Transpose | 6.443× | 6.443× | 6.264× to 6.591× | 0.0% | -2.7% to +3.8% |
| BFS Queue | 3.704× | 3.759× | 3.618× to 3.878× | -1.5% | -4.5% to +3.7% |
| GEMM Blocked | 2.957× | 2.942× | 2.921× to 2.966× | +0.5% | -2.1% to +1.8% |
| BFS Bulk | 2.923× | 2.927× | 2.810× to 3.022× | -0.1% | -4.2% to +4.0% |
| KMP | 2.236× | 2.219× | 2.126× to 2.269× | +0.7% | -2.4% to +2.8% |
| GEMM Cubic | 0.274× | 0.272× ✓ | 0.266× to 0.277× | +0.5% | -1.1% to +2.8% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.211× | 9.363× | 9.087× to 9.494× | -1.6% | -2.7% to +1.4% |
| AES | 9.334× | 9.333× | 8.364× to 10.370× | 0.0% | -3.1% to +3.2% |
| Viterbi | 8.604× | 8.604× | 8.371× to 8.702× | 0.0% | -0.2% to +0.3% |
| FFT Transpose | 6.578× | 6.490× | 6.325× to 6.588× | +1.4% | -0.6% to +3.2% |
| BFS Queue | 3.700× | 3.482× | 3.401× to 3.603× | +6.3% | +0.3% to +11.9% |
| GEMM Blocked | 2.803× | 2.803× | 2.714× to 2.838× | 0.0% | -1.2% to +1.3% |
| BFS Bulk | 2.760× | 2.786× | 2.664× to 2.856× | -0.9% | -3.5% to +4.7% |
| KMP | 2.252× | 2.240× | 2.196× to 2.306× | +0.6% | -2.5% to +2.0% |
| GEMM Cubic | 0.265× | 0.266× ✓ | 0.263× to 0.271× | -0.3% | -2.0% to +2.1% |
