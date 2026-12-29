# MachSuite matched confidence intervals

Previous compiler `6093e48721` and new compiler `d9f0ce5388` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.329× → 1.298× | +2.4% | 2/10 | 1.437× → 1.432× | +0.3% | 0/10 |
| Stock | 1.145× → 1.140× | +0.4% | 4/10 | 1.156× → 1.159× | -0.3% | 3/10 |
| Large | 1.036× → 1.020× | +1.6% | 3/10 | 1.073× → 1.068× | +0.5% | 3/10 |
| Optimization | 1.164× → 1.147× | +1.5% | 9/30 | 1.213× → 1.210× | +0.2% | 6/30 |
| Holdout | 3.163× → 3.149× | +0.4% | 1/9 | 3.138× → 3.122× | +0.5% | 1/9 |
| All 39 | 1.466× → 1.448× | +1.2% | 10/39 | 1.510× → 1.506× | +0.3% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.018× | 2.024× | 1.924× to 2.096× | -0.3% | -3.0% to +3.3% |
| SpMV ELLPACK, stock | 1.950× | 1.967× | 1.868× to 2.104× | -0.9% | -8.2% to +3.6% |
| SpMV CRS, stock | 2.007× | 1.899× | 1.694× to 2.066× | +5.7% | -8.8% to +17.4% |
| MD Grid, small | 1.882× | 1.852× | 1.680× to 2.006× | +1.6% | -13.5% to +13.7% |
| SpMV CRS, small | 1.618× | 1.619× | 1.545× to 1.774× | -0.1% | -8.5% to +8.1% |
| SpMV ELLPACK, small | 1.680× | 1.596× | 1.500× to 1.772× | +5.2% | -4.8% to +8.0% |
| MD KNN, small | 1.500× | 1.528× | 1.437× to 1.581× | -1.8% | -6.3% to +8.7% |
| Radix Sort, small | 1.499× | 1.494× | 1.472× to 1.522× | +0.3% | -2.2% to +1.5% |
| MD Grid, stock | 1.367× | 1.387× | 1.168× to 1.458× | -1.5% | -16.8% to +19.9% |
| Stencil 2D, large | 1.325× | 1.315× | 1.292× to 1.358× | +0.8% | -1.9% to +2.9% |
| Radix Sort, large | 1.282× | 1.289× | 1.275× to 1.315× | -0.6% | -2.5% to +1.4% |
| Needleman–Wunsch, small | 1.360× | 1.285× | 1.203× to 1.360× | +5.8% | -1.0% to +14.0% |
| Stencil 3D, large | 1.335× | 1.283× | 1.264× to 1.301× | +4.0% | +1.0% to +6.7% |
| SpMV ELLPACK, large | 1.294× | 1.273× | 1.212× to 1.382× | +1.6% | -6.0% to +13.1% |
| MD Grid, large | 1.235× | 1.242× | 1.228× to 1.253× | -0.6% | -11.3% to +0.9% |
| SpMV CRS, large | 1.330× | 1.203× | 1.119× to 1.474× | +10.6% | -11.8% to +27.3% |
| Radix Sort, stock | 1.177× | 1.172× | 1.162× to 1.188× | +0.4% | -0.9% to +1.3% |
| Merge Sort, small | 1.183× | 1.166× | 1.135× to 1.207× | +1.5% | -2.5% to +4.4% |
| Backprop, small | 1.071× | 1.068× | 1.056× to 1.074× | +0.2% | -0.6% to +1.4% |
| Backprop, stock | 1.035× | 1.033× | 1.031× to 1.036× | +0.1% | -0.3% to +0.3% |
| Backprop, large | 1.028× | 1.027× | 1.026× to 1.029× | 0.0% | -0.2% to +0.1% |
| Stencil 2D, small | 1.017× | 0.931× ✓ | 0.879× to 0.990× | +9.3% | +1.7% to +16.5% |
| MD KNN, stock | 0.914× | 0.909× ✓ | 0.885× to 0.925× | +0.5% | -1.5% to +2.7% |
| MD KNN, large | 0.838× | 0.838× ✓ | 0.828× to 0.860× | 0.0% | -2.5% to +1.7% |
| Stencil 3D, small | 0.856× | 0.835× ✓ | 0.774× to 0.933× | +2.6% | -7.2% to +10.2% |
| Merge Sort, stock | 0.829× | 0.828× ✓ | 0.818× to 0.837× | +0.2% | -1.4% to +2.4% |
| Merge Sort, large | 0.776× | 0.779× ✓ | 0.777× to 0.782× | -0.3% | -0.7% to +0.2% |
| Stencil 3D, stock | 0.725× | 0.720× ✓ | 0.706× to 0.729× | +0.7% | -1.9% to +4.3% |
| Needleman–Wunsch, stock | 0.536× | 0.539× ✓ | 0.528× to 0.545× | -0.6% | -2.4% to +3.0% |
| Needleman–Wunsch, large | 0.443× | 0.439× ✓ | 0.436× to 0.446× | +0.9% | -0.7% to +2.1% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.735× | 2.902× | 2.611× to 3.128× | -5.7% | -32.0% to +4.9% |
| Stencil 2D, stock | 2.366× | 2.398× | 2.323× to 2.467× | -1.3% | -3.4% to +2.1% |
| Stencil 2D, small | 2.525× | 2.314× | 2.183× to 2.502× | +9.1% | 0.0% to +21.0% |
| SpMV CRS, small | 1.611× | 1.629× | 1.536× to 1.731× | -1.1% | -6.8% to +6.8% |
| SpMV ELLPACK, small | 1.673× | 1.621× | 1.548× to 1.796× | +3.2% | -4.0% to +6.7% |
| MD Grid, small | 1.609× | 1.598× | 1.544× to 1.853× | +0.7% | -13.9% to +21.3% |
| Stencil 2D, large | 1.565× | 1.553× | 1.526× to 1.579× | +0.8% | -1.6% to +3.2% |
| SpMV ELLPACK, large | 1.485× | 1.480× | 1.400× to 1.536× | +0.4% | -4.6% to +5.7% |
| Radix Sort, small | 1.455× | 1.459× | 1.439× to 1.488× | -0.2% | -2.7% to +2.1% |
| SpMV CRS, large | 1.507× | 1.445× | 1.358× to 1.730× | +4.3% | -14.2% to +25.0% |
| Needleman–Wunsch, small | 1.372× | 1.412× | 1.358× to 1.472× | -2.8% | -6.1% to +1.4% |
| SpMV CRS, stock | 1.254× | 1.349× | 1.204× to 1.537× | -7.0% | -18.5% to +12.6% |
| Stencil 3D, large | 1.315× | 1.327× | 1.313× to 1.357× | -0.9% | -3.0% to +0.8% |
| Radix Sort, large | 1.320× | 1.324× | 1.315× to 1.330× | -0.3% | -0.8% to +0.5% |
| MD KNN, small | 1.321× | 1.313× | 1.258× to 1.359× | +0.6% | -7.5% to +4.1% |
| MD Grid, large | 1.234× | 1.234× | 1.210× to 1.240× | 0.0% | -6.8% to +1.6% |
| Radix Sort, stock | 1.216× | 1.218× | 1.204× to 1.225× | -0.2% | -1.0% to +1.0% |
| Stencil 3D, small | 1.116× | 1.195× | 1.125× to 1.267× | -6.6% | -12.5% to +6.7% |
| MD Grid, stock | 1.338× | 1.163× | 1.127× to 1.366× | +15.1% | -5.1% to +20.7% |
| Merge Sort, small | 1.089× | 1.080× | 1.065× to 1.119× | +0.8% | -3.4% to +2.5% |
| Backprop, small | 1.071× | 1.067× | 1.057× to 1.073× | +0.4% | -0.5% to +1.4% |
| Backprop, stock | 1.032× | 1.033× | 1.031× to 1.036× | -0.1% | -0.3% to +0.1% |
| Backprop, large | 1.026× | 1.025× | 1.023× to 1.027× | +0.1% | -0.1% to +0.3% |
| MD KNN, stock | 0.955× | 0.975× | 0.927× to 1.000× | -2.0% | -5.4% to +4.8% |
| Merge Sort, stock | 0.817× | 0.808× ✓ | 0.797× to 0.818× | +1.1% | -1.3% to +3.2% |
| Merge Sort, large | 0.775× | 0.775× ✓ | 0.772× to 0.776× | +0.1% | -0.2% to +0.4% |
| MD KNN, large | 0.748× | 0.742× ✓ | 0.735× to 0.758× | +0.8% | -1.6% to +2.1% |
| Stencil 3D, stock | 0.677× | 0.693× ✓ | 0.683× to 0.703× | -2.4% | -4.0% to 0.0% |
| Needleman–Wunsch, stock | 0.591× | 0.585× ✓ | 0.576× to 0.593× | +1.1% | -0.8% to +3.3% |
| Needleman–Wunsch, large | 0.455× | 0.454× ✓ | 0.449× to 0.459× | +0.2% | -0.8% to +1.1% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.262× | 9.089× | 8.892× to 9.263× | +1.9% | -0.4% to +4.4% |
| Viterbi | 8.486× | 8.538× | 8.443× to 8.600× | -0.6% | -0.9% to -0.2% |
| AES | 7.703× | 7.578× | 7.190× to 8.356× | +1.6% | -3.9% to +5.4% |
| FFT Transpose | 6.559× | 6.533× | 6.401× to 6.709× | +0.4% | -1.3% to +2.1% |
| BFS Queue | 3.018× | 2.926× | 2.792× to 3.140× | +3.1% | -8.1% to +8.4% |
| GEMM Blocked | 2.410× | 2.396× | 2.357× to 2.456× | +0.6% | -0.9% to +1.6% |
| BFS Bulk | 2.368× | 2.368× | 2.308× to 2.504× | 0.0% | -5.2% to +4.2% |
| KMP | 1.707× | 1.766× | 1.702× to 1.796× | -3.3% | -4.2% to +0.1% |
| GEMM Cubic | 0.271× | 0.271× ✓ | 0.268× to 0.273× | +0.2% | -1.0% to +1.0% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.467× | 9.333× | 8.634× to 9.666× | +1.4% | -1.8% to +4.3% |
| FFT | 9.169× | 9.073× | 8.973× to 9.280× | +1.1% | -0.7% to +3.2% |
| Viterbi | 8.495× | 8.492× | 8.358× to 8.565× | 0.0% | -0.5% to +0.6% |
| FFT Transpose | 6.406× | 6.413× | 6.304× to 6.523× | -0.1% | -1.8% to +1.1% |
| BFS Queue | 2.664× | 2.608× | 2.450× to 2.785× | +2.1% | -6.0% to +10.6% |
| GEMM Blocked | 2.322× | 2.302× | 2.266× to 2.328× | +0.9% | +0.1% to +2.2% |
| BFS Bulk | 2.237× | 2.263× | 2.197× to 2.332× | -1.2% | -4.8% to +3.3% |
| KMP | 1.727× | 1.710× | 1.279× to 1.756× | +1.0% | -1.5% to +3.7% |
| GEMM Cubic | 0.261× | 0.263× ✓ | 0.255× to 0.266× | -0.4% | -2.2% to +2.6% |
