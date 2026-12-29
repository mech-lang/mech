# MachSuite matched confidence intervals

Previous compiler `e9f3c44efe` and new compiler `ecfbedb055` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.422× → 1.396× | +1.8% | 1/10 | 1.526× → 1.552× | -1.7% | 0/10 |
| Stock | 1.281× → 1.250× | +2.5% | 3/10 | 1.263× → 1.241× | +1.8% | 3/10 |
| Large | 1.162× → 1.149× | +1.1% | 3/10 | 1.228× → 1.202× | +2.2% | 3/10 |
| Optimization | 1.284× → 1.261× | +1.8% | 7/30 | 1.333× → 1.323× | +0.7% | 6/30 |
| Holdout | 3.579× → 3.571× | +0.2% | 1/9 | 3.498× → 3.497× | 0.0% | 1/9 |
| All 39 | 1.627× → 1.604× | +1.4% | 8/39 | 1.665× → 1.656× | +0.6% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.634× | 2.576× | 2.230× to 2.870× | +2.2% | -9.8% to +16.5% |
| MD Grid, small | 1.975× | 2.036× | 1.912× to 2.229× | -3.0% | -15.4% to +6.8% |
| Stencil 2D, stock | 1.822× | 1.765× | 1.444× to 1.950× | +3.3% | -1.3% to +6.3% |
| SpMV CRS, stock | 1.867× | 1.734× | 1.297× to 2.016× | +7.7% | -12.9% to +27.5% |
| SpMV ELLPACK, small | 1.733× | 1.719× | 1.563× to 1.885× | +0.8% | -6.3% to +6.5% |
| SpMV CRS, small | 1.632× | 1.573× | 1.473× to 1.676× | +3.8% | -5.7% to +15.7% |
| Needleman–Wunsch, small | 1.600× | 1.570× | 1.475× to 1.639× | +1.9% | -5.0% to +8.7% |
| MD KNN, small | 1.597× | 1.570× | 1.466× to 1.617× | +1.8% | -1.8% to +8.8% |
| MD Grid, stock | 1.519× | 1.476× | 1.419× to 1.600× | +2.9% | -6.6% to +8.9% |
| Radix Sort, small | 1.485× | 1.467× | 1.447× to 1.494× | +1.2% | -1.2% to +3.1% |
| MD Grid, large | 1.519× | 1.464× | 1.321× to 1.510× | +3.8% | +0.1% to +14.9% |
| SpMV CRS, large | 1.458× | 1.416× | 1.172× to 1.545× | +3.0% | -19.2% to +25.4% |
| Backprop, small | 1.458× | 1.363× | 1.350× to 1.374× | +7.0% | +6.0% to +8.1% |
| Stencil 2D, large | 1.310× | 1.341× | 1.295× to 1.373× | -2.3% | -5.1% to +1.2% |
| Backprop, stock | 1.419× | 1.328× | 1.326× to 1.331× | +6.9% | +6.5% to +7.1% |
| Backprop, large | 1.409× | 1.319× | 1.317× to 1.321× | +6.8% | +6.5% to +7.0% |
| Stencil 3D, large | 1.320× | 1.313× | 1.294× to 1.347× | +0.5% | -1.5% to +9.0% |
| Radix Sort, large | 1.288× | 1.301× | 1.276× to 1.332× | -1.0% | -3.2% to +3.4% |
| SpMV ELLPACK, large | 1.289× | 1.273× | 1.210× to 1.420× | +1.2% | -10.4% to +8.5% |
| Radix Sort, stock | 1.198× | 1.196× | 1.174× to 1.221× | +0.2% | -2.1% to +1.8% |
| Merge Sort, small | 1.176× | 1.182× | 1.144× to 1.207× | -0.5% | -4.3% to +3.1% |
| MD KNN, stock | 1.068× | 1.031× | 1.014× to 1.094× | +3.7% | -4.1% to +13.3% |
| Stencil 2D, small | 1.074× | 1.028× | 0.955× to 1.120× | +4.5% | -4.9% to +15.1% |
| MD KNN, large | 0.926× | 0.943× ✓ | 0.912× to 0.971× | -1.7% | -4.8% to +3.6% |
| Stencil 3D, small | 0.863× | 0.855× ✓ | 0.797× to 0.927× | +0.9% | -6.4% to +10.9% |
| Merge Sort, stock | 0.839× | 0.832× ✓ | 0.824× to 0.843× | +0.8% | -1.1% to +2.1% |
| Needleman–Wunsch, stock | 0.787× | 0.802× ✓ | 0.777× to 0.817× | -1.8% | -3.4% to +1.0% |
| Merge Sort, large | 0.783× | 0.781× ✓ | 0.778× to 0.784× | +0.3% | -0.5% to +0.7% |
| Stencil 3D, stock | 0.730× | 0.734× ✓ | 0.713× to 0.762× | -0.4% | -4.7% to +4.3% |
| Needleman–Wunsch, large | 0.691× | 0.686× ✓ | 0.681× to 0.698× | +0.7% | -0.3% to +1.6% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.358× | 2.408× | 2.333× to 2.475× | -2.1% | -5.4% to +2.8% |
| Stencil 2D, small | 2.264× | 2.264× | 2.101× to 2.500× | 0.0% | -6.8% to +10.6% |
| SpMV ELLPACK, stock | 2.444× | 2.227× | 1.945× to 2.812× | +9.8% | -19.5% to +34.1% |
| MD Grid, small | 1.940× | 2.066× | 1.838× to 2.185× | -6.1% | -13.8% to +12.4% |
| SpMV CRS, small | 1.527× | 1.738× | 1.515× to 1.925× | -12.1% | -19.6% to 0.0% |
| Needleman–Wunsch, small | 1.718× | 1.718× | 1.665× to 1.748× | 0.0% | -2.3% to +1.8% |
| SpMV ELLPACK, small | 1.541× | 1.590× | 1.358× to 1.741× | -3.1% | -10.1% to +6.5% |
| Stencil 2D, large | 1.530× | 1.540× | 1.513× to 1.574× | -0.7% | -3.5% to +1.4% |
| MD Grid, large | 1.495× | 1.516× | 1.501× to 1.532× | -1.4% | -12.6% to +0.8% |
| MD Grid, stock | 1.486× | 1.484× | 1.409× to 1.589× | +0.1% | -9.1% to +11.7% |
| Radix Sort, small | 1.473× | 1.473× | 1.452× to 1.510× | 0.0% | -3.3% to +3.0% |
| SpMV CRS, large | 1.556× | 1.451× | 1.340× to 1.877× | +7.3% | -17.6% to +35.5% |
| SpMV ELLPACK, large | 1.622× | 1.448× | 1.385× to 1.541× | +12.0% | +0.4% to +18.0% |
| MD KNN, small | 1.386× | 1.402× | 1.313× to 1.478× | -1.1% | -9.3% to +6.8% |
| Backprop, small | 1.453× | 1.361× | 1.345× to 1.371× | +6.7% | +5.9% to +8.2% |
| Backprop, stock | 1.414× | 1.326× | 1.323× to 1.329× | +6.6% | +6.3% to +7.0% |
| SpMV CRS, stock | 1.377× | 1.320× | 1.240× to 1.463× | +4.3% | -6.5% to +19.4% |
| Backprop, large | 1.407× | 1.318× | 1.316× to 1.319× | +6.8% | +6.5% to +7.0% |
| Radix Sort, large | 1.319× | 1.317× | 1.310× to 1.330× | +0.1% | -0.7% to +0.6% |
| Stencil 3D, large | 1.296× | 1.303× | 1.274× to 1.331× | -0.6% | -2.8% to +1.4% |
| Radix Sort, stock | 1.211× | 1.217× | 1.199× to 1.236× | -0.5% | -1.8% to +1.2% |
| Stencil 3D, small | 1.205× | 1.205× | 1.109× to 1.282× | 0.0% | -9.4% to +6.5% |
| Merge Sort, small | 1.079× | 1.079× | 1.053× to 1.105× | 0.0% | -2.7% to +3.9% |
| MD KNN, stock | 1.047× | 1.042× | 1.008× to 1.077× | +0.5% | -2.3% to +3.4% |
| MD KNN, large | 0.904× | 0.915× ✓ | 0.908× to 0.943× | -1.2% | -3.7% to +0.6% |
| Needleman–Wunsch, stock | 0.879× | 0.887× ✓ | 0.871× to 0.901× | -0.9% | -2.6% to +0.8% |
| Merge Sort, stock | 0.802× | 0.818× ✓ | 0.807× to 0.834× | -2.0% | -3.5% to -0.2% |
| Needleman–Wunsch, large | 0.801× | 0.802× ✓ | 0.792× to 0.809× | -0.1% | -0.9% to +0.8% |
| Merge Sort, large | 0.776× | 0.772× ✓ | 0.768× to 0.776× | +0.6% | -0.1% to +1.1% |
| Stencil 3D, stock | 0.694× | 0.678× ✓ | 0.657× to 0.696× | +2.5% | -0.5% to +5.6% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.354× | 9.419× | 9.271× to 9.605× | -0.7% | -1.7% to +1.2% |
| AES | 8.500× | 8.667× | 8.059× to 9.286× | -1.9% | -4.7% to +2.3% |
| Viterbi | 8.451× | 8.385× | 8.124× to 8.440× | +0.8% | +0.3% to +1.1% |
| FFT Transpose | 6.762× | 6.708× | 6.610× to 6.794× | +0.8% | -0.4% to +2.9% |
| BFS Queue | 3.688× | 3.688× | 3.581× to 3.781× | 0.0% | -2.1% to +2.9% |
| BFS Bulk | 3.082× | 3.013× | 2.900× to 3.078× | +2.3% | -0.8% to +5.3% |
| GEMM Blocked | 2.969× | 2.973× | 2.939× to 3.000× | -0.1% | -1.4% to +0.9% |
| KMP | 2.317× | 2.301× | 2.238× to 2.352× | +0.7% | -2.3% to +1.7% |
| GEMM Cubic | 0.271× | 0.270× ✓ | 0.267× to 0.274× | +0.4% | -0.7% to +1.8% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.200× | 9.333× | 8.714× to 10.762× | -1.4% | -5.2% to +1.8% |
| FFT | 9.261× | 9.220× | 8.823× to 9.443× | +0.4% | -1.3% to +3.9% |
| Viterbi | 8.453× | 8.427× | 8.196× to 8.510× | +0.3% | 0.0% to +0.8% |
| FFT Transpose | 6.620× | 6.547× | 6.515× to 6.648× | +1.1% | -0.3% to +2.0% |
| BFS Queue | 3.458× | 3.366× | 3.273× to 3.512× | +2.8% | -1.1% to +5.0% |
| GEMM Blocked | 2.790× | 2.809× | 2.755× to 2.842× | -0.7% | -1.8% to +0.9% |
| BFS Bulk | 2.711× | 2.807× | 2.679× to 2.895× | -3.4% | -6.6% to +1.3% |
| KMP | 2.327× | 2.329× | 2.246× to 2.347× | -0.1% | -1.3% to +3.4% |
| GEMM Cubic | 0.270× | 0.267× ✓ | 0.263× to 0.272× | +1.4% | -0.9% to +3.6% |
