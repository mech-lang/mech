# MachSuite matched confidence intervals

Previous compiler `4aec4a6f63` and new compiler `9c67a7f174` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.369× → 1.378× | -0.6% | 1/10 | 1.484× → 1.498× | -1.0% | 0/10 |
| Stock | 1.260× → 1.267× | -0.6% | 3/10 | 1.221× → 1.243× | -1.8% | 3/10 |
| Large | 1.110× → 1.107× | +0.3% | 3/10 | 1.190× → 1.175× | +1.2% | 3/10 |
| Optimization | 1.242× → 1.246× | -0.3% | 7/30 | 1.292× → 1.299× | -0.5% | 6/30 |
| Holdout | 3.561× → 3.305× | +7.7% | 1/9 | 3.621× → 3.310× | +9.4% | 1/9 |
| All 39 | 1.583× → 1.560× | +1.5% | 8/39 | 1.639× → 1.612× | +1.7% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.799× | 2.698× | 2.407× to 2.898× | +3.7% | -3.5% to +16.9% |
| Stencil 2D, stock | 1.974× | 2.025× | 1.892× to 2.082× | -2.5% | -5.0% to +1.0% |
| MD Grid, small | 1.852× | 1.947× | 1.869× to 2.174× | -4.9% | -15.0% to +2.8% |
| SpMV CRS, stock | 1.796× | 1.845× | 1.614× to 2.214× | -2.7% | -19.3% to +16.1% |
| SpMV ELLPACK, small | 1.723× | 1.681× | 1.567× to 1.771× | +2.5% | -4.5% to +9.7% |
| SpMV CRS, small | 1.637× | 1.637× | 1.479× to 1.809× | 0.0% | -9.3% to +7.9% |
| MD KNN, small | 1.614× | 1.600× | 1.542× to 1.673× | +0.9% | -4.4% to +3.6% |
| Needleman–Wunsch, small | 1.514× | 1.558× | 1.516× to 1.609× | -2.8% | -11.1% to +2.6% |
| MD Grid, stock | 1.443× | 1.534× | 1.368× to 1.571× | -5.9% | -9.3% to +8.3% |
| Radix Sort, small | 1.450× | 1.475× | 1.434× to 1.507× | -1.7% | -3.6% to +1.2% |
| MD Grid, large | 1.461× | 1.429× | 1.388× to 1.465× | +2.2% | -6.6% to +8.1% |
| SpMV ELLPACK, large | 1.359× | 1.321× | 1.224× to 1.381× | +2.9% | -2.0% to +11.6% |
| Stencil 3D, large | 1.312× | 1.305× | 1.278× to 1.333× | +0.5% | -1.6% to +3.1% |
| Stencil 2D, large | 1.300× | 1.299× | 1.278× to 1.324× | 0.0% | -1.8% to +2.4% |
| Radix Sort, large | 1.303× | 1.293× | 1.277× to 1.326× | +0.7% | -2.4% to +2.5% |
| Backprop, small | 1.226× | 1.224× | 1.214× to 1.239× | +0.1% | -0.9% to +1.3% |
| Backprop, stock | 1.202× | 1.200× | 1.198× to 1.202× | +0.2% | -0.1% to +0.3% |
| Backprop, large | 1.192× | 1.193× | 1.191× to 1.195× | 0.0% | -0.3% to +0.2% |
| Radix Sort, stock | 1.184× | 1.177× | 1.159× to 1.199× | +0.6% | -1.3% to +1.9% |
| SpMV CRS, large | 1.094× | 1.143× | 1.108× to 1.243× | -4.3% | -10.8% to +18.2% |
| Merge Sort, small | 1.146× | 1.131× | 1.109× to 1.163× | +1.3% | -2.1% to +4.5% |
| Stencil 2D, small | 1.056× | 1.046× | 1.018× to 1.094× | +0.9% | -7.1% to +7.4% |
| MD KNN, stock | 1.036× | 1.017× | 0.995× to 1.055× | +1.9% | -2.3% to +5.2% |
| MD KNN, large | 0.916× | 0.913× ✓ | 0.888× to 0.930× | +0.3% | -3.0% to +3.5% |
| Stencil 3D, small | 0.843× | 0.865× ✓ | 0.822× to 0.933× | -2.6% | -9.2% to +8.0% |
| Merge Sort, stock | 0.826× | 0.827× ✓ | 0.821× to 0.848× | -0.1% | -1.8% to +0.9% |
| Needleman–Wunsch, stock | 0.795× | 0.797× ✓ | 0.777× to 0.813× | -0.2% | -2.6% to +1.6% |
| Merge Sort, large | 0.773× | 0.776× ✓ | 0.773× to 0.780× | -0.4% | -1.1% to +0.5% |
| Stencil 3D, stock | 0.725× | 0.730× ✓ | 0.719× to 0.752× | -0.7% | -4.1% to +1.5% |
| Needleman–Wunsch, large | 0.696× | 0.691× ✓ | 0.667× to 0.700× | +0.7% | -0.7% to +3.3% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.230× | 2.710× | 1.833× to 2.910× | -17.7% | -32.1% to +38.9% |
| Stencil 2D, stock | 2.323× | 2.307× | 2.241× to 2.408× | +0.7% | -2.1% to +4.3% |
| Stencil 2D, small | 2.389× | 2.306× | 2.151× to 2.555× | +3.6% | -7.8% to +11.4% |
| MD Grid, small | 1.840× | 2.065× | 1.837× to 2.146× | -10.9% | -16.2% to +1.5% |
| Needleman–Wunsch, small | 1.672× | 1.659× | 1.624× to 1.720× | +0.7% | -2.0% to +2.6% |
| SpMV CRS, small | 1.492× | 1.582× | 1.446× to 1.900× | -5.7% | -19.4% to +8.5% |
| SpMV ELLPACK, small | 1.584× | 1.533× | 1.437× to 1.621× | +3.3% | -4.3% to +10.9% |
| Stencil 2D, large | 1.529× | 1.516× | 1.490× to 1.536× | +0.8% | -1.1% to +2.7% |
| MD Grid, stock | 1.421× | 1.514× | 1.379× to 1.546× | -6.1% | -9.9% to +5.3% |
| SpMV ELLPACK, large | 1.468× | 1.486× | 1.402× to 1.588× | -1.2% | -6.7% to +5.6% |
| SpMV CRS, large | 1.497× | 1.476× | 1.329× to 1.606× | +1.4% | -13.5% to +20.5% |
| Radix Sort, small | 1.476× | 1.457× | 1.421× to 1.468× | +1.3% | -1.2% to +4.5% |
| MD Grid, large | 1.505× | 1.366× | 1.263× to 1.439× | +10.2% | +0.8% to +19.5% |
| MD KNN, small | 1.334× | 1.341× | 1.284× to 1.391× | -0.6% | -3.9% to +4.1% |
| Radix Sort, large | 1.330× | 1.326× | 1.315× to 1.333× | +0.4% | -0.1% to +1.0% |
| Stencil 3D, large | 1.305× | 1.303× | 1.287× to 1.324× | +0.2% | -1.5% to +2.5% |
| SpMV CRS, stock | 1.353× | 1.235× | 1.186× to 1.323× | +9.5% | -3.1% to +22.0% |
| Backprop, small | 1.225× | 1.227× | 1.221× to 1.233× | -0.2% | -0.8% to +0.3% |
| Radix Sort, stock | 1.224× | 1.220× | 1.201× to 1.238× | +0.3% | -1.0% to +2.1% |
| Backprop, stock | 1.202× | 1.202× | 1.198× to 1.205× | 0.0% | -0.3% to +0.3% |
| Backprop, large | 1.192× | 1.191× | 1.190× to 1.193× | 0.0% | -0.2% to +0.2% |
| Stencil 3D, small | 1.158× | 1.184× | 1.105× to 1.216× | -2.2% | -6.7% to +6.9% |
| MD KNN, stock | 1.054× | 1.048× | 1.022× to 1.075× | +0.5% | -2.2% to +3.0% |
| Merge Sort, small | 1.068× | 1.048× | 1.042× to 1.078× | +2.0% | -0.8% to +5.1% |
| Needleman–Wunsch, stock | 0.877× | 0.889× ✓ | 0.872× to 0.909× | -1.4% | -3.4% to +0.8% |
| MD KNN, large | 0.883× | 0.881× ✓ | 0.871× to 0.905× | +0.2% | -2.6% to +1.9% |
| Merge Sort, stock | 0.806× | 0.807× ✓ | 0.797× to 0.823× | -0.2% | -1.9% to +1.0% |
| Needleman–Wunsch, large | 0.800× | 0.798× ✓ | 0.786× to 0.810× | +0.3% | -1.2% to +1.8% |
| Merge Sort, large | 0.769× | 0.767× ✓ | 0.765× to 0.771× | +0.2% | -0.3% to +0.7% |
| Stencil 3D, stock | 0.676× | 0.686× ✓ | 0.671× to 0.694× | -1.5% | -4.6% to +2.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.762× | 11.532× | 10.543× to 12.668× | +2.0% | -0.7% to +5.1% |
| FFT | 9.410× | 9.410× | 9.167× to 9.516× | 0.0% | -1.5% to +2.1% |
| Viterbi | 8.470× | 8.504× | 8.200× to 8.565× | -0.4% | -0.8% to +0.1% |
| FFT Transpose | 6.705× | 6.721× | 6.630× to 6.863× | -0.2% | -1.9% to +1.2% |
| BFS Queue | 3.519× | 2.687× | 2.604× to 2.778× | +31.0% | +27.2% to +34.1% |
| BFS Bulk | 2.823× | 2.513× | 2.388× to 2.609× | +12.3% | +9.5% to +17.9% |
| GEMM Blocked | 2.440× | 2.425× | 2.372× to 2.458× | +0.6% | -2.3% to +2.5% |
| KMP | 2.247× | 1.726× | 1.603× to 1.760× | +30.2% | +27.0% to +36.0% |
| GEMM Cubic | 0.269× | 0.269× ✓ | 0.265× to 0.271× | +0.1% | -1.7% to +1.7% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.556× | 15.277× | 13.972× to 15.667× | +1.8% | -0.7% to +5.2% |
| FFT | 9.065× | 9.130× | 8.952× to 9.407× | -0.7% | -2.5% to +1.6% |
| Viterbi | 8.513× | 8.483× | 8.295× to 8.534× | +0.4% | -0.4% to +0.8% |
| FFT Transpose | 6.564× | 6.658× | 6.466× to 6.726× | -1.4% | -3.1% to +0.6% |
| BFS Queue | 3.423× | 2.591× | 2.452× to 2.777× | +32.1% | +23.2% to +39.2% |
| GEMM Blocked | 2.222× | 2.282× | 2.239× to 2.328× | -2.6% | -3.8% to -0.9% |
| BFS Bulk | 2.991× | 2.223× | 2.157× to 2.279× | +34.5% | +29.8% to +38.1% |
| KMP | 2.275× | 1.757× | 1.694× to 1.787× | +29.5% | +26.0% to +32.0% |
| GEMM Cubic | 0.263× | 0.262× ✓ | 0.259× to 0.265× | +0.3% | -1.4% to +1.5% |
