# MachSuite matched confidence intervals

Previous compiler `9c67a7f174` and new compiler `eb9d8fd0c4` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.377× → 1.353× | +1.8% | 1/10 | 1.478× → 1.482× | -0.3% | 0/10 |
| Stock | 1.267× → 1.257× | +0.8% | 3/10 | 1.190× → 1.234× | -3.6% | 3/10 |
| Large | 1.109× → 1.096× | +1.2% | 3/10 | 1.171× → 1.175× | -0.3% | 3/10 |
| Optimization | 1.246× → 1.230× | +1.3% | 7/30 | 1.272× → 1.290× | -1.4% | 6/30 |
| Holdout | 3.173× → 3.183× | -0.3% | 1/9 | 3.120× → 3.100× | +0.6% | 1/9 |
| All 39 | 1.546× → 1.532× | +0.9% | 8/39 | 1.565× → 1.580× | -0.9% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.539× | 2.570× | 2.394× to 2.838× | -1.2% | -13.4% to +6.2% |
| Stencil 2D, stock | 2.025× | 1.987× | 1.883× to 2.050× | +1.9% | -3.1% to +6.9% |
| SpMV CRS, stock | 1.782× | 1.774× | 1.677× to 1.992× | +0.4% | -9.7% to +11.2% |
| MD Grid, small | 2.146× | 1.750× | 1.667× to 1.928× | +22.6% | +8.9% to +29.9% |
| SpMV ELLPACK, small | 1.640× | 1.627× | 1.462× to 1.750× | +0.8% | -9.2% to +10.7% |
| Needleman–Wunsch, small | 1.526× | 1.586× | 1.500× to 1.659× | -3.8% | -11.6% to +2.9% |
| MD KNN, small | 1.543× | 1.557× | 1.486× to 1.638× | -0.9% | -6.2% to +3.8% |
| SpMV CRS, small | 1.544× | 1.530× | 1.400× to 1.723× | +0.9% | -9.3% to +8.0% |
| MD Grid, stock | 1.577× | 1.508× | 1.315× to 1.538× | +4.6% | -3.9% to +21.2% |
| Radix Sort, small | 1.477× | 1.453× | 1.438× to 1.497× | +1.6% | -1.6% to +3.3% |
| Stencil 3D, large | 1.328× | 1.335× | 1.313× to 1.383× | -0.5% | -4.8% to +2.8% |
| SpMV ELLPACK, large | 1.340× | 1.319× | 1.204× to 1.436× | +1.6% | -8.6% to +10.2% |
| Radix Sort, large | 1.306× | 1.311× | 1.295× to 1.338× | -0.4% | -2.1% to +2.1% |
| MD Grid, large | 1.449× | 1.302× | 1.221× to 1.405× | +11.3% | +2.4% to +18.8% |
| Stencil 2D, large | 1.299× | 1.299× | 1.259× to 1.325× | 0.0% | -2.1% to +2.5% |
| Backprop, small | 1.232× | 1.222× | 1.216× to 1.234× | +0.8% | -0.5% to +1.8% |
| Backprop, stock | 1.200× | 1.201× | 1.199× to 1.206× | -0.1% | -0.5% to +0.1% |
| Backprop, large | 1.194× | 1.193× | 1.192× to 1.195× | +0.1% | -0.1% to +0.3% |
| Radix Sort, stock | 1.194× | 1.188× | 1.171× to 1.217× | +0.6% | -1.5% to +2.0% |
| Merge Sort, small | 1.137× | 1.161× | 1.132× to 1.201× | -2.1% | -5.7% to +0.5% |
| Stencil 2D, small | 1.094× | 1.113× | 1.000× to 1.196× | -1.7% | -9.6% to +3.5% |
| SpMV CRS, large | 1.099× | 1.085× | 1.028× to 1.165× | +1.3% | -5.7% to +16.8% |
| MD KNN, stock | 1.067× | 1.041× | 1.007× to 1.116× | +2.5% | -4.3% to +7.3% |
| MD KNN, large | 0.915× | 0.910× ✓ | 0.893× to 0.926× | +0.5% | -2.2% to +5.1% |
| Stencil 3D, small | 0.845× | 0.830× ✓ | 0.780× to 0.901× | +1.8% | -10.2% to +7.8% |
| Merge Sort, stock | 0.825× | 0.827× ✓ | 0.813× to 0.842× | -0.2% | -1.8% to +1.8% |
| Needleman–Wunsch, stock | 0.792× | 0.791× ✓ | 0.774× to 0.800× | +0.2% | -0.9% to +1.8% |
| Merge Sort, large | 0.777× | 0.778× ✓ | 0.773× to 0.784× | -0.2% | -1.0% to +0.6% |
| Stencil 3D, stock | 0.738× | 0.741× ✓ | 0.722× to 0.754× | -0.4% | -4.2% to +2.8% |
| Needleman–Wunsch, large | 0.691× | 0.697× ✓ | 0.686× to 0.712× | -0.9% | -2.3% to +0.8% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.868× | 2.510× | 1.722× to 2.843× | -25.6% | -39.0% to +14.6% |
| Stencil 2D, small | 2.389× | 2.473× | 2.251× to 2.648× | -3.4% | -12.2% to +6.1% |
| Stencil 2D, stock | 2.422× | 2.430× | 2.360× to 2.516× | -0.3% | -3.0% to +3.5% |
| Needleman–Wunsch, small | 1.695× | 1.695× | 1.632× to 1.742× | 0.0% | -2.8% to +3.3% |
| SpMV ELLPACK, small | 1.684× | 1.631× | 1.475× to 1.804× | +3.3% | -2.1% to +15.1% |
| MD Grid, small | 1.630× | 1.596× | 1.533× to 1.900× | +2.1% | -13.9% to +14.6% |
| SpMV CRS, small | 1.544× | 1.579× | 1.449× to 1.821× | -2.2% | -13.1% to +6.8% |
| Stencil 2D, large | 1.552× | 1.552× | 1.511× to 1.590× | 0.0% | -2.0% to +3.4% |
| Radix Sort, small | 1.452× | 1.472× | 1.437× to 1.483× | -1.4% | -3.2% to +1.1% |
| SpMV ELLPACK, large | 1.450× | 1.467× | 1.385× to 1.548× | -1.2% | -8.3% to +4.2% |
| MD Grid, stock | 1.371× | 1.442× | 1.243× to 1.499× | -4.9% | -10.4% to +17.6% |
| SpMV CRS, large | 1.385× | 1.433× | 1.365× to 1.514× | -3.3% | -9.5% to +9.3% |
| MD Grid, large | 1.379× | 1.366× | 1.280× to 1.410× | +0.9% | -3.1% to +8.6% |
| MD KNN, small | 1.348× | 1.326× | 1.254× to 1.403× | +1.7% | -5.0% to +5.9% |
| Radix Sort, large | 1.320× | 1.321× | 1.315× to 1.332× | -0.1% | -0.6% to +0.3% |
| Stencil 3D, large | 1.311× | 1.303× | 1.277× to 1.326× | +0.6% | -1.1% to +2.7% |
| SpMV CRS, stock | 1.226× | 1.255× | 1.163× to 1.333× | -2.3% | -10.6% to +5.7% |
| Backprop, small | 1.226× | 1.229× | 1.225× to 1.234× | -0.2% | -0.8% to +0.4% |
| Radix Sort, stock | 1.212× | 1.203× | 1.187× to 1.234× | +0.8% | -1.1% to +2.7% |
| Backprop, stock | 1.202× | 1.200× | 1.198× to 1.205× | +0.2% | -0.2% to +0.3% |
| Backprop, large | 1.191× | 1.191× | 1.190× to 1.193× | 0.0% | -0.1% to +0.1% |
| Stencil 3D, small | 1.105× | 1.171× | 1.090× to 1.276× | -5.6% | -15.5% to +3.5% |
| MD KNN, stock | 1.068× | 1.057× | 1.020× to 1.083× | +1.1% | -1.9% to +5.1% |
| Merge Sort, small | 1.092× | 1.057× | 1.047× to 1.096× | +3.4% | -1.1% to +8.2% |
| MD KNN, large | 0.893× | 0.894× ✓ | 0.888× to 0.912× | -0.1% | -2.2% to +1.2% |
| Needleman–Wunsch, stock | 0.878× | 0.874× ✓ | 0.857× to 0.893× | +0.5% | -1.3% to +1.8% |
| Merge Sort, stock | 0.811× | 0.807× ✓ | 0.793× to 0.823× | +0.5% | -0.4% to +2.4% |
| Needleman–Wunsch, large | 0.798× | 0.798× ✓ | 0.783× to 0.808× | 0.0% | -0.8% to +1.8% |
| Merge Sort, large | 0.770× | 0.770× ✓ | 0.768× to 0.774× | 0.0% | -0.7% to +0.5% |
| Stencil 3D, stock | 0.676× | 0.689× ✓ | 0.676× to 0.706× | -1.9% | -4.0% to 0.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.135× | 9.252× | 9.048× to 9.582× | -1.3% | -3.1% to +0.9% |
| Viterbi | 8.466× | 8.470× | 8.327× to 8.526× | 0.0% | -0.8% to +0.7% |
| AES | 8.214× | 8.214× | 7.270× to 8.932× | 0.0% | -4.8% to +3.0% |
| FFT Transpose | 6.813× | 6.779× | 6.634× to 6.883× | +0.5% | -2.9% to +3.3% |
| BFS Queue | 2.860× | 2.977× | 2.776× to 3.141× | -3.9% | -10.0% to +3.1% |
| GEMM Blocked | 2.436× | 2.421× | 2.389× to 2.453× | +0.6% | -1.5% to +1.7% |
| BFS Bulk | 2.329× | 2.333× | 2.239× to 2.430× | -0.2% | -3.1% to +3.5% |
| KMP | 1.734× | 1.706× | 1.687× to 1.750× | +1.7% | -0.7% to +2.9% |
| GEMM Cubic | 0.267× | 0.268× ✓ | 0.262× to 0.271× | -0.2% | -1.9% to +1.7% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.109× | 9.208× | 8.963× to 9.476× | -1.1% | -3.2% to +1.1% |
| AES | 8.727× | 8.759× | 7.888× to 9.533× | -0.4% | -2.8% to +3.3% |
| Viterbi | 8.457× | 8.518× | 8.423× to 8.578× | -0.7% | -1.0% to -0.1% |
| FFT Transpose | 6.763× | 6.638× | 6.510× to 6.785× | +1.9% | -0.1% to +3.8% |
| BFS Queue | 2.722× | 2.641× | 2.533× to 2.745× | +3.0% | -2.0% to +9.2% |
| GEMM Blocked | 2.253× | 2.239× | 2.208× to 2.285× | +0.6% | -1.4% to +2.7% |
| BFS Bulk | 2.183× | 2.226× | 2.184× to 2.331× | -2.0% | -6.4% to +1.6% |
| KMP | 1.748× | 1.684× | 1.428× to 1.758× | +3.8% | +0.2% to +4.4% |
| GEMM Cubic | 0.264× | 0.262× ✓ | 0.259× to 0.269× | +0.7% | -1.4% to +2.2% |
