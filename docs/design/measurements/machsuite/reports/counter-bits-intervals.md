# MachSuite matched confidence intervals

Previous compiler `432610d49e` and new compiler `d010195f68` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.575× → 1.593× | -1.2% | 0/10 | 1.779× → 1.782× | -0.2% | 0/10 |
| Stock | 1.480× → 1.465× | +1.0% | 2/10 | 1.490× → 1.465× | +1.7% | 2/10 |
| Large | 1.395× → 1.384× | +0.8% | 1/10 | 1.451× → 1.452× | -0.1% | 1/10 |
| Optimization | 1.482× → 1.478× | +0.2% | 3/30 | 1.567× → 1.559× | +0.5% | 3/30 |
| Holdout | 3.572× → 3.561× | +0.3% | 1/9 | 3.707× → 3.710× | -0.1% | 1/9 |
| All 39 | 1.815× → 1.811× | +0.2% | 4/39 | 1.911× → 1.905× | +0.3% | 4/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.270× | 2.270× | 2.185× to 2.433× | 0.0% | -4.4% to +3.0% |
| SpMV ELLPACK, stock | 2.035× | 2.095× | 1.958× to 2.500× | -2.9% | -18.8% to +3.3% |
| MD Grid, small | 2.058× | 2.081× | 1.992× to 2.156× | -1.1% | -5.5% to +4.6% |
| Radix Sort, small | 2.151× | 2.077× | 2.038× to 2.115× | +3.6% | +2.1% to +5.5% |
| Merge Sort, small | 1.985× | 2.009× | 1.958× to 2.030× | -1.2% | -3.0% to +1.3% |
| MD KNN, small | 1.902× | 1.909× | 1.796× to 1.978× | -0.4% | -3.6% to +5.1% |
| Radix Sort, large | 1.936× | 1.861× | 1.850× to 1.874× | +4.1% | +3.1% to +4.9% |
| SpMV ELLPACK, small | 1.671× | 1.742× | 1.644× to 1.856× | -4.1% | -11.1% to +2.5% |
| Radix Sort, stock | 1.815× | 1.695× | 1.675× to 1.711× | +7.1% | +5.9% to +8.3% |
| MD Grid, stock | 1.805× | 1.693× | 1.659× to 1.753× | +6.6% | -0.4% to +11.7% |
| Backprop, small | 1.651× | 1.655× | 1.650× to 1.667× | -0.2% | -0.9% to +0.1% |
| MD Grid, large | 1.668× | 1.649× | 1.543× to 1.684× | +1.2% | -6.5% to +8.4% |
| Backprop, stock | 1.644× | 1.642× | 1.638× to 1.644× | +0.1% | -0.1% to +0.3% |
| SpMV CRS, small | 1.605× | 1.635× | 1.472× to 1.738× | -1.8% | -6.1% to +3.9% |
| Backprop, large | 1.634× | 1.634× | 1.632× to 1.636× | 0.0% | -0.2% to +0.1% |
| SpMV CRS, stock | 1.629× | 1.613× | 1.479× to 1.714× | +1.0% | -4.0% to +12.7% |
| Merge Sort, stock | 1.618× | 1.607× | 1.574× to 1.635× | +0.7% | -1.1% to +2.3% |
| SpMV ELLPACK, large | 1.591× | 1.565× | 1.500× to 1.619× | +1.6% | -2.7% to +6.2% |
| Merge Sort, large | 1.503× | 1.504× | 1.502× to 1.506× | 0.0% | -0.2% to +0.1% |
| Needleman–Wunsch, small | 1.393× | 1.402× | 1.376× to 1.437× | -0.7% | -2.8% to +1.5% |
| Stencil 2D, large | 1.362× | 1.384× | 1.336× to 1.443× | -1.6% | -4.6% to +2.0% |
| MD KNN, large | 1.353× | 1.384× | 1.366× to 1.400× | -2.2% | -3.5% to -0.3% |
| MD KNN, stock | 1.325× | 1.342× | 1.289× to 1.374× | -1.2% | -3.4% to +2.6% |
| Stencil 3D, large | 1.350× | 1.312× | 1.291× to 1.339× | +2.8% | -0.5% to +5.1% |
| SpMV CRS, large | 1.268× | 1.230× | 1.113× to 1.314× | +3.1% | -3.1% to +35.8% |
| Stencil 2D, small | 0.964× | 1.027× | 0.956× to 1.094× | -6.2% | -11.7% to +2.7% |
| Stencil 3D, small | 0.946× | 0.938× | 0.879× to 1.023× | +0.9% | -8.6% to +6.9% |
| Needleman–Wunsch, stock | 0.797× | 0.792× ✓ | 0.775× to 0.804× | +0.6% | -1.0% to +2.7% |
| Stencil 3D, stock | 0.726× | 0.736× ✓ | 0.723× to 0.774× | -1.3% | -6.7% to +2.0% |
| Needleman–Wunsch, large | 0.704× | 0.709× ✓ | 0.700× to 0.717× | -0.7% | -1.7% to +0.3% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.717× | 2.708× | 2.639× to 2.750× | +0.3% | -3.0% to +2.8% |
| Stencil 2D, small | 2.646× | 2.558× | 2.333× to 2.717× | +3.5% | -3.4% to +9.7% |
| MD Grid, small | 1.989× | 2.045× | 1.994× to 2.150× | -2.7% | -7.3% to +1.5% |
| Radix Sort, small | 2.153× | 2.022× | 1.990× to 2.054× | +6.5% | +4.4% to +8.5% |
| Merge Sort, small | 1.899× | 1.923× | 1.872× to 1.938× | -1.2% | -2.2% to +1.1% |
| SpMV ELLPACK, stock | 1.980× | 1.912× | 1.825× to 2.020× | +3.6% | -1.0% to +8.4% |
| Radix Sort, large | 1.943× | 1.873× | 1.865× to 1.886× | +3.7% | +3.0% to +4.3% |
| Needleman–Wunsch, small | 1.748× | 1.772× | 1.729× to 1.857× | -1.4% | -6.3% to +2.8% |
| Radix Sort, stock | 1.856× | 1.746× | 1.714× to 1.763× | +6.3% | +4.9% to +7.9% |
| MD KNN, small | 1.682× | 1.682× | 1.649× to 1.739× | 0.0% | -4.9% to +2.7% |
| SpMV ELLPACK, large | 1.610× | 1.677× | 1.595× to 1.725× | -4.0% | -5.8% to -0.4% |
| SpMV ELLPACK, small | 1.656× | 1.656× | 1.533× to 1.793× | 0.0% | -6.8% to +8.5% |
| Backprop, small | 1.663× | 1.650× | 1.647× to 1.657× | +0.8% | 0.0% to +1.4% |
| Backprop, stock | 1.643× | 1.644× | 1.640× to 1.648× | -0.1% | -0.4% to +0.2% |
| Backprop, large | 1.633× | 1.635× | 1.632× to 1.637× | -0.1% | -0.2% to +0.1% |
| MD Grid, stock | 1.637× | 1.629× | 1.614× to 1.680× | +0.5% | -1.3% to +7.6% |
| MD Grid, large | 1.604× | 1.627× | 1.528× to 1.670× | -1.4% | -7.3% to +8.4% |
| Stencil 2D, large | 1.614× | 1.625× | 1.597× to 1.655× | -0.7% | -2.7% to +3.3% |
| SpMV CRS, large | 1.655× | 1.620× | 1.583× to 1.750× | +2.2% | -5.3% to +37.8% |
| SpMV CRS, small | 1.556× | 1.611× | 1.444× to 1.759× | -3.4% | -7.1% to +8.3% |
| Merge Sort, stock | 1.598× | 1.585× | 1.559× to 1.596× | +0.8% | +0.1% to +2.5% |
| Merge Sort, large | 1.498× | 1.498× | 1.495× to 1.500× | 0.0% | -0.2% to +0.1% |
| MD KNN, stock | 1.460× | 1.455× | 1.428× to 1.482× | +0.4% | -1.6% to +2.6% |
| SpMV CRS, stock | 1.404× | 1.376× | 1.307× to 1.529× | +2.1% | -8.2% to +17.6% |
| MD KNN, large | 1.342× | 1.333× | 1.317× to 1.357× | +0.7% | -2.2% to +2.2% |
| Stencil 3D, large | 1.296× | 1.308× | 1.288× to 1.334× | -0.9% | -2.1% to +0.8% |
| Stencil 3D, small | 1.171× | 1.211× | 1.158× to 1.271× | -3.3% | -8.6% to +6.7% |
| Needleman–Wunsch, stock | 0.892× | 0.887× ✓ | 0.873× to 0.909× | +0.6% | -1.4% to +2.2% |
| Needleman–Wunsch, large | 0.726× | 0.725× ✓ | 0.718× to 0.739× | +0.1% | -1.4% to +1.1% |
| Stencil 3D, stock | 0.686× | 0.671× ✓ | 0.660× to 0.682× | +2.2% | -0.5% to +4.5% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 12.291× | 12.416× | 10.863× to 12.666× | -1.0% | -3.9% to +1.7% |
| FFT | 9.295× | 9.244× | 8.986× to 9.478× | +0.6% | -0.4% to +2.5% |
| Viterbi | 8.505× | 8.505× | 8.332× to 8.645× | 0.0% | -0.3% to +0.2% |
| FFT Transpose | 6.713× | 6.700× | 6.599× to 6.891× | +0.2% | -1.3% to +2.3% |
| BFS Queue | 3.627× | 3.691× | 3.584× to 3.840× | -1.7% | -5.6% to +1.7% |
| BFS Bulk | 3.039× | 2.978× | 2.879× to 3.125× | +2.1% | -2.3% to +5.7% |
| GEMM Blocked | 2.941× | 2.905× | 2.863× to 2.942× | +1.3% | -0.1% to +2.9% |
| KMP | 1.655× | 1.630× | 1.511× to 2.243× | +1.5% | -1.1% to +2.5% |
| GEMM Cubic | 0.271× | 0.270× ✓ | 0.267× to 0.274× | +0.2% | -1.2% to +1.8% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.223× | 15.444× | 13.724× to 16.167× | -1.4% | -5.6% to +1.5% |
| FFT | 9.385× | 9.240× | 9.097× to 9.521× | +1.6% | -0.8% to +3.1% |
| Viterbi | 8.716× | 8.725× | 8.468× to 8.835× | -0.1% | -0.3% to +0.1% |
| FFT Transpose | 6.697× | 6.644× | 6.520× to 6.735× | +0.8% | -0.7% to +2.8% |
| BFS Queue | 3.614× | 3.558× | 3.455× to 3.704× | +1.6% | -2.1% to +5.6% |
| GEMM Blocked | 2.751× | 2.755× | 2.694× to 2.795× | -0.1% | -1.1% to +1.7% |
| BFS Bulk | 2.669× | 2.730× | 2.637× to 2.802× | -2.2% | -4.3% to +0.9% |
| KMP | 2.256× | 2.262× | 2.165× to 2.313× | -0.3% | -2.0% to +2.0% |
| GEMM Cubic | 0.265× | 0.266× ✓ | 0.261× to 0.273× | -0.3% | -2.8% to +1.7% |
