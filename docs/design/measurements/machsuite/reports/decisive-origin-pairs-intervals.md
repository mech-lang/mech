# MachSuite matched confidence intervals

Previous compiler `f07c0d6338` and new compiler `8e1d980dc5` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.271× → 1.277× | -0.5% | 3/10 | 1.341× → 1.354× | -1.0% | 2/10 |
| Stock | 1.068× → 1.031× | +3.5% | 5/10 | 1.040× → 1.053× | -1.2% | 5/10 |
| Large | 0.915× → 0.919× | -0.3% | 6/10 | 0.983× → 0.989× | -0.6% | 6/10 |
| Optimization | 1.075× → 1.065× | +0.9% | 14/30 | 1.111× → 1.121× | -0.9% | 13/30 |
| Holdout | 3.271× → 3.254× | +0.5% | 1/9 | 3.300× → 3.300× | 0.0% | 1/9 |
| All 39 | 1.390× → 1.379× | +0.8% | 15/39 | 1.428× → 1.439× | -0.7% | 14/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.637× | 2.125× | 1.910× to 2.683× | +24.1% | -2.7% to +39.0% |
| Stencil 2D, stock | 2.006× | 1.982× | 1.898× to 2.094× | +1.2% | -3.6% to +5.0% |
| SpMV CRS, small | 1.672× | 1.812× | 1.636× to 1.922× | -7.7% | -15.7% to +1.8% |
| SpMV ELLPACK, small | 1.607× | 1.688× | 1.488× to 1.824× | -4.8% | -11.5% to +3.5% |
| SpMV CRS, stock | 1.765× | 1.637× | 1.485× to 1.710× | +7.9% | +0.9% to +12.7% |
| MD KNN, small | 1.521× | 1.557× | 1.514× to 1.648× | -2.3% | -9.1% to +6.0% |
| MD Grid, small | 1.587× | 1.511× | 1.437× to 1.678× | +5.1% | -6.7% to +15.9% |
| Radix Sort, small | 1.502× | 1.498× | 1.472× to 1.515× | +0.3% | -1.5% to +3.1% |
| Radix Sort, large | 1.293× | 1.324× | 1.291× to 1.333× | -2.3% | -3.9% to +1.3% |
| Stencil 2D, large | 1.301× | 1.305× | 1.286× to 1.342× | -0.3% | -3.4% to +2.5% |
| Needleman–Wunsch, small | 1.287× | 1.267× | 1.151× to 1.342× | +1.6% | -9.8% to +14.4% |
| SpMV CRS, large | 1.193× | 1.231× | 1.103× to 1.521× | -3.1% | -23.7% to +27.8% |
| SpMV ELLPACK, large | 1.217× | 1.206× | 1.116× to 1.283× | +0.9% | -4.6% to +9.0% |
| Radix Sort, stock | 1.183× | 1.172× | 1.165× to 1.186× | +0.9% | -0.4% to +1.6% |
| MD Grid, stock | 1.206× | 1.164× | 1.046× to 1.189× | +3.6% | -0.1% to +13.7% |
| Stencil 2D, small | 1.039× | 1.019× | 0.945× to 1.066× | +1.9% | -3.6% to +7.5% |
| Backprop, small | 0.989× | 0.987× ✓ | 0.975× to 0.989× | +0.2% | -0.2% to +1.4% |
| MD Grid, large | 0.982× | 0.980× ✓ | 0.972× to 0.986× | +0.1% | -0.4% to +0.5% |
| Backprop, stock | 0.950× | 0.950× ✓ | 0.948× to 0.952× | +0.1% | -0.3% to +0.3% |
| Backprop, large | 0.948× | 0.949× ✓ | 0.947× to 0.951× | -0.1% | -0.4% to +0.1% |
| Stencil 3D, large | 0.951× | 0.943× ✓ | 0.916× to 0.973× | +0.9% | -2.5% to +7.0% |
| Stencil 3D, small | 0.933× | 0.926× ✓ | 0.879× to 0.992× | +0.8% | -6.2% to +7.5% |
| Merge Sort, small | 0.917× | 0.908× ✓ | 0.870× to 0.926× | +1.0% | -1.9% to +6.5% |
| MD KNN, large | 0.858× | 0.848× ✓ | 0.838× to 0.865× | +1.3% | -1.4% to +3.0% |
| MD KNN, stock | 0.808× | 0.806× ✓ | 0.782× to 0.838× | +0.3% | -2.8% to +4.2% |
| Stencil 3D, stock | 0.583× | 0.594× ✓ | 0.570× to 0.604× | -1.9% | -4.5% to +2.2% |
| Merge Sort, stock | 0.581× | 0.577× ✓ | 0.565× to 0.591× | +0.7% | -2.0% to +3.0% |
| Needleman–Wunsch, stock | 0.555× | 0.551× ✓ | 0.534× to 0.565× | +0.8% | -2.1% to +3.3% |
| Merge Sort, large | 0.510× | 0.512× ✓ | 0.508× to 0.516× | -0.4% | -1.3% to +0.5% |
| Needleman–Wunsch, large | 0.437× | 0.438× ✓ | 0.433× to 0.443× | -0.2% | -1.3% to +1.0% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.953× | 2.632× | 2.455× to 2.981× | -25.8% | -40.5% to -1.9% |
| Stencil 2D, small | 2.333× | 2.389× | 2.151× to 2.557× | -2.3% | -5.7% to +3.7% |
| Stencil 2D, stock | 2.436× | 2.347× | 2.294× to 2.435× | +3.8% | -0.3% to +7.8% |
| SpMV ELLPACK, large | 1.948× | 1.810× | 1.625× to 2.029× | +7.6% | -3.4% to +22.2% |
| SpMV CRS, small | 1.601× | 1.582× | 1.500× to 1.691× | +1.2% | -4.5% to +8.5% |
| SpMV CRS, large | 1.379× | 1.554× | 1.271× to 1.693× | -11.3% | -21.8% to +8.4% |
| Stencil 2D, large | 1.517× | 1.527× | 1.483× to 1.567× | -0.7% | -3.1% to +2.3% |
| SpMV ELLPACK, small | 1.526× | 1.491× | 1.367× to 1.607× | +2.3% | -5.3% to +9.5% |
| SpMV CRS, stock | 1.557× | 1.481× | 1.250× to 1.673× | +5.1% | -9.5% to +27.8% |
| Radix Sort, small | 1.437× | 1.448× | 1.430× to 1.477× | -0.7% | -2.6% to +1.6% |
| MD Grid, small | 1.434× | 1.423× | 1.397× to 1.537× | +0.8% | -7.2% to +11.0% |
| Needleman–Wunsch, small | 1.382× | 1.394× | 1.355× to 1.479× | -0.9% | -7.6% to +2.7% |
| Radix Sort, large | 1.324× | 1.325× | 1.317× to 1.332× | 0.0% | -0.5% to +0.4% |
| MD KNN, small | 1.242× | 1.280× | 1.206× to 1.339× | -3.0% | -7.6% to +1.2% |
| Stencil 3D, small | 1.197× | 1.263× | 1.102× to 1.316× | -5.2% | -10.7% to +9.8% |
| Radix Sort, stock | 1.219× | 1.212× | 1.201× to 1.227× | +0.6% | -0.6% to +1.8% |
| MD Grid, stock | 1.133× | 1.021× | 1.002× to 1.121× | +11.0% | -2.6% to +13.7% |
| Backprop, small | 0.979× | 0.980× ✓ | 0.976× to 0.983× | 0.0% | -0.6% to +0.4% |
| MD Grid, large | 0.966× | 0.966× ✓ | 0.963× to 0.973× | -0.1% | -0.6% to +0.4% |
| Backprop, stock | 0.948× | 0.947× ✓ | 0.946× to 0.949× | +0.1% | -0.2% to +0.3% |
| Backprop, large | 0.948× | 0.947× ✓ | 0.945× to 0.948× | +0.2% | 0.0% to +0.5% |
| MD KNN, stock | 0.924× | 0.938× ✓ | 0.864× to 0.977× | -1.5% | -8.9% to +10.3% |
| Stencil 3D, large | 0.916× | 0.918× ✓ | 0.899× to 0.932× | -0.2% | -1.9% to +3.2% |
| MD KNN, large | 0.809× | 0.812× ✓ | 0.801× to 0.819× | -0.4% | -1.4% to +1.4% |
| Merge Sort, small | 0.793× | 0.808× ✓ | 0.769× to 0.823× | -1.8% | -4.4% to +3.9% |
| Needleman–Wunsch, stock | 0.595× | 0.593× ✓ | 0.585× to 0.601× | +0.4% | -1.2% to +1.7% |
| Merge Sort, stock | 0.549× | 0.555× ✓ | 0.544× to 0.566× | -1.0% | -3.0% to +1.4% |
| Stencil 3D, stock | 0.507× | 0.506× ✓ | 0.490× to 0.522× | +0.3% | -3.8% to +5.0% |
| Merge Sort, large | 0.504× | 0.505× ✓ | 0.503× to 0.507× | -0.3% | -1.0% to +0.4% |
| Needleman–Wunsch, large | 0.457× | 0.456× ✓ | 0.451× to 0.460× | +0.1% | -0.9% to +1.8% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.256× | 11.220× | 10.466× to 12.108× | +0.3% | -1.9% to +2.2% |
| FFT | 9.228× | 9.245× | 9.124× to 9.465× | -0.2% | -1.4% to +0.6% |
| Viterbi | 8.101× | 8.106× | 8.070× to 8.158× | -0.1% | -0.6% to +0.3% |
| FFT Transpose | 6.904× | 6.841× | 6.742× to 6.986× | +0.9% | -1.3% to +2.5% |
| BFS Queue | 2.875× | 2.751× | 2.645× to 2.851× | +4.5% | -1.2% to +12.1% |
| BFS Bulk | 2.387× | 2.391× | 2.325× to 2.444× | -0.2% | -5.0% to +2.6% |
| GEMM Blocked | 2.247× | 2.246× | 2.212× to 2.265× | +0.1% | -1.0% to +1.4% |
| KMP | 1.745× | 1.747× | 1.421× to 1.777× | -0.1% | -0.6% to +0.4% |
| GEMM Cubic | 0.274× | 0.275× ✓ | 0.272× to 0.280× | -0.5% | -1.9% to +1.2% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.388× | 15.667× | 14.089× to 16.111× | -1.8% | -4.2% to +1.8% |
| FFT | 9.099× | 9.058× | 8.933× to 9.241× | +0.4% | -0.4% to +1.1% |
| Viterbi | 8.137× | 8.154× | 8.081× to 8.180× | -0.2% | -0.4% to +0.2% |
| FFT Transpose | 6.767× | 6.783× | 6.704× to 6.916× | -0.2% | -1.8% to +2.0% |
| BFS Queue | 2.808× | 2.850× | 2.769× to 3.122× | -1.5% | -10.8% to +4.2% |
| BFS Bulk | 2.197× | 2.137× | 2.084× to 2.208× | +2.8% | -1.0% to +7.3% |
| GEMM Blocked | 2.077× | 2.076× | 2.035× to 2.129× | +0.1% | -0.8% to +1.0% |
| KMP | 1.756× | 1.750× | 1.686× to 1.774× | +0.3% | -0.2% to +0.6% |
| GEMM Cubic | 0.267× | 0.267× ✓ | 0.265× to 0.270× | +0.1% | -0.8% to +1.2% |
