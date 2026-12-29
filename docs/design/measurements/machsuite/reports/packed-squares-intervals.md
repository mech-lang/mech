# MachSuite matched confidence intervals

Previous compiler `0bf4cc36bf` and new compiler `9e412bf69c` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.327× → 1.318× | +0.7% | 1/10 | 1.461× → 1.455× | +0.4% | 0/10 |
| Stock | 1.232× → 1.224× | +0.6% | 3/10 | 1.172× → 1.194× | -1.8% | 3/10 |
| Large | 1.069× → 1.093× | -2.1% | 3/10 | 1.154× → 1.161× | -0.6% | 3/10 |
| Optimization | 1.204× → 1.208× | -0.3% | 7/30 | 1.255× → 1.263× | -0.7% | 6/30 |
| Holdout | 3.340× → 3.299× | +1.2% | 1/9 | 3.346× → 3.344× | 0.0% | 1/9 |
| All 39 | 1.524× → 1.523× | +0.1% | 8/39 | 1.573× → 1.581× | -0.5% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.774× | 2.631× | 2.360× to 2.842× | +5.4% | -9.3% to +16.2% |
| Stencil 2D, stock | 1.969× | 1.951× | 1.835× to 2.032× | +1.0% | -2.5% to +2.9% |
| SpMV CRS, stock | 1.684× | 1.801× | 1.626× to 2.042× | -6.5% | -16.5% to +3.0% |
| SpMV ELLPACK, small | 1.610× | 1.666× | 1.501× to 1.788× | -3.3% | -9.8% to +7.8% |
| MD Grid, small | 1.656× | 1.589× | 1.542× to 1.747× | +4.2% | -2.6% to +10.4% |
| SpMV CRS, small | 1.575× | 1.560× | 1.423× to 1.766× | +1.0% | -11.5% to +10.9% |
| MD KNN, small | 1.557× | 1.529× | 1.469× to 1.659× | +1.9% | -7.0% to +4.3% |
| Radix Sort, small | 1.473× | 1.480× | 1.462× to 1.498× | -0.5% | -2.3% to +1.3% |
| Needleman–Wunsch, small | 1.469× | 1.444× | 1.373× to 1.537× | +1.8% | -6.4% to +9.7% |
| MD Grid, large | 1.250× | 1.373× | 1.230× to 1.427× | -8.9% | -12.9% to +10.9% |
| Stencil 3D, large | 1.322× | 1.335× | 1.306× to 1.385× | -1.0% | -4.4% to +0.8% |
| SpMV ELLPACK, large | 1.290× | 1.321× | 1.232× to 1.415× | -2.4% | -8.3% to +5.0% |
| MD Grid, stock | 1.444× | 1.306× | 1.273× to 1.443× | +10.5% | -4.8% to +18.3% |
| Radix Sort, large | 1.298× | 1.306× | 1.284× to 1.329× | -0.6% | -3.0% to +2.1% |
| Stencil 2D, large | 1.302× | 1.304× | 1.281× to 1.333× | -0.1% | -2.6% to +2.0% |
| Radix Sort, stock | 1.185× | 1.180× | 1.166× to 1.202× | +0.4% | -1.8% to +2.1% |
| Merge Sort, small | 1.130× | 1.138× | 1.109× to 1.167× | -0.8% | -3.1% to +2.1% |
| SpMV CRS, large | 1.077× | 1.135× | 1.077× to 1.394× | -5.1% | -22.4% to +1.7% |
| Backprop, small | 1.097× | 1.100× | 1.080× to 1.109× | -0.3% | -1.7% to +1.5% |
| Stencil 2D, small | 1.088× | 1.059× | 0.981× to 1.118× | +2.8% | -1.8% to +8.5% |
| Backprop, stock | 1.068× | 1.059× | 1.054× to 1.083× | +0.8% | -1.6% to +1.7% |
| Backprop, large | 1.060× | 1.048× | 1.046× to 1.051× | +1.1% | +0.7% to +1.6% |
| MD KNN, stock | 1.012× | 1.038× | 1.003× to 1.079× | -2.5% | -6.5% to +1.0% |
| MD KNN, large | 0.896× | 0.930× ✓ | 0.913× to 0.946× | -3.6% | -5.2% to -1.3% |
| Stencil 3D, small | 0.885× | 0.886× ✓ | 0.834× to 0.923× | 0.0% | -7.0% to +5.3% |
| Merge Sort, stock | 0.816× | 0.826× ✓ | 0.816× to 0.846× | -1.1% | -2.8% to +0.3% |
| Needleman–Wunsch, stock | 0.791× | 0.793× ✓ | 0.777× to 0.810× | -0.2% | -1.9% to +1.4% |
| Merge Sort, large | 0.778× | 0.776× ✓ | 0.771× to 0.778× | +0.3% | -0.6% to +0.9% |
| Stencil 3D, stock | 0.731× | 0.736× ✓ | 0.723× to 0.769× | -0.7% | -5.4% to +3.1% |
| Needleman–Wunsch, large | 0.683× | 0.685× ✓ | 0.680× to 0.695× | -0.3% | -2.1% to +0.5% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.922× | 2.402× | 1.790× to 2.721× | -20.0% | -32.1% to +23.7% |
| Stencil 2D, stock | 2.311× | 2.401× | 2.323× to 2.500× | -3.8% | -6.9% to +0.3% |
| Stencil 2D, small | 2.333× | 2.361× | 2.180× to 2.456× | -1.2% | -10.4% to +7.1% |
| MD Grid, small | 1.746× | 1.677× | 1.617× to 1.889× | +4.2% | -8.1% to +20.4% |
| Needleman–Wunsch, small | 1.682× | 1.676× | 1.652× to 1.719× | +0.4% | -1.8% to +3.7% |
| SpMV CRS, small | 1.730× | 1.614× | 1.482× to 1.692× | +7.1% | -0.1% to +13.4% |
| SpMV ELLPACK, small | 1.569× | 1.587× | 1.434× to 1.691× | -1.1% | -8.7% to +6.9% |
| Stencil 2D, large | 1.528× | 1.536× | 1.521× to 1.576× | -0.6% | -2.7% to +2.0% |
| SpMV CRS, large | 1.417× | 1.479× | 1.347× to 1.549× | -4.2% | -9.8% to +7.6% |
| Radix Sort, small | 1.413× | 1.438× | 1.419× to 1.456× | -1.8% | -2.8% to +0.2% |
| SpMV ELLPACK, large | 1.391× | 1.426× | 1.366× to 1.548× | -2.5% | -10.4% to +2.6% |
| MD Grid, large | 1.396× | 1.399× | 1.233× to 1.421× | -0.2% | -10.4% to +10.1% |
| Radix Sort, large | 1.328× | 1.331× | 1.320× to 1.338× | -0.3% | -1.5% to +0.3% |
| Stencil 3D, large | 1.303× | 1.294× | 1.281× to 1.317× | +0.7% | -1.2% to +3.1% |
| MD KNN, small | 1.285× | 1.292× | 1.252× to 1.318× | -0.6% | -2.4% to +2.4% |
| MD Grid, stock | 1.355× | 1.245× | 1.227× to 1.417× | +8.9% | -8.2% to +16.0% |
| Radix Sort, stock | 1.221× | 1.215× | 1.195× to 1.233× | +0.5% | -0.7% to +2.1% |
| SpMV CRS, stock | 1.221× | 1.211× | 1.129× to 1.282× | +0.8% | -6.9% to +10.8% |
| Stencil 3D, small | 1.105× | 1.171× | 1.090× to 1.270× | -5.6% | -14.6% to +1.1% |
| MD KNN, stock | 1.063× | 1.091× | 1.060× to 1.108× | -2.6% | -4.2% to +0.3% |
| Merge Sort, small | 1.071× | 1.071× | 1.045× to 1.112× | 0.0% | -4.8% to +3.7% |
| Backprop, small | 1.105× | 1.070× | 1.063× to 1.080× | +3.3% | +2.0% to +6.6% |
| Backprop, stock | 1.060× | 1.052× | 1.050× to 1.055× | +0.7% | +0.4% to +1.3% |
| Backprop, large | 1.055× | 1.048× | 1.046× to 1.049× | +0.6% | +0.4% to +0.9% |
| MD KNN, large | 0.894× | 0.887× ✓ | 0.874× to 0.906× | +0.8% | -2.0% to +2.0% |
| Needleman–Wunsch, stock | 0.872× | 0.881× ✓ | 0.869× to 0.896× | -1.0% | -2.6% to +0.2% |
| Merge Sort, stock | 0.809× | 0.817× ✓ | 0.796× to 0.827× | -1.0% | -1.8% to +0.8% |
| Needleman–Wunsch, large | 0.792× | 0.794× ✓ | 0.788× to 0.805× | -0.2% | -0.7% to +0.2% |
| Merge Sort, large | 0.771× | 0.771× ✓ | 0.768× to 0.774× | 0.0% | -0.5% to +0.5% |
| Stencil 3D, stock | 0.687× | 0.673× ✓ | 0.661× to 0.684× | +2.0% | -0.7% to +4.9% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 12.108× | 11.877× | 10.935× to 12.751× | +1.9% | -1.3% to +3.7% |
| FFT | 9.385× | 9.395× | 9.202× to 9.521× | -0.1% | -1.7% to +1.1% |
| Viterbi | 8.427× | 8.429× | 8.133× to 8.578× | 0.0% | -0.4% to +0.6% |
| FFT Transpose | 6.619× | 6.494× | 6.376× to 6.580× | +1.9% | -0.3% to +3.8% |
| BFS Queue | 2.873× | 2.840× | 2.698× to 2.963× | +1.2% | -3.6% to +8.5% |
| GEMM Blocked | 2.441× | 2.427× | 2.365× to 2.465× | +0.6% | -0.5% to +2.8% |
| BFS Bulk | 2.418× | 2.336× | 2.310× to 2.406× | +3.5% | -2.7% to +6.1% |
| KMP | 1.756× | 1.744× | 1.684× to 1.780× | +0.7% | -0.3% to +3.4% |
| GEMM Cubic | 0.274× | 0.270× ✓ | 0.266× to 0.275× | +1.6% | -0.4% to +2.8% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.445× | 15.444× | 15.224× to 15.833× | 0.0% | -2.1% to +2.9% |
| FFT | 9.302× | 9.316× | 9.112× to 9.443× | -0.1% | -1.4% to +1.0% |
| Viterbi | 8.480× | 8.488× | 8.171× to 8.548× | -0.1% | -0.6% to +0.3% |
| FFT Transpose | 6.368× | 6.380× | 6.257× to 6.493× | -0.2% | -1.9% to +1.2% |
| BFS Queue | 2.665× | 2.670× | 2.518× to 2.829× | -0.2% | -6.7% to +5.7% |
| GEMM Blocked | 2.321× | 2.324× | 2.305× to 2.338× | -0.1% | -0.8% to +0.7% |
| BFS Bulk | 2.314× | 2.300× | 2.233× to 2.351× | +0.6% | -1.9% to +5.6% |
| KMP | 1.763× | 1.763× | 1.678× to 1.801× | 0.0% | -1.3% to +0.3% |
| GEMM Cubic | 0.268× | 0.267× ✓ | 0.264× to 0.269× | +0.5% | -0.8% to +1.6% |
