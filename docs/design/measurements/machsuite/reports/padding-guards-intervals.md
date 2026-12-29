# MachSuite matched confidence intervals

Previous compiler `f8362e0753` and new compiler `4b8e69b7b4` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.433× → 1.406× | +1.9% | 1/10 | 1.542× → 1.502× | +2.7% | 0/10 |
| Stock | 1.264× → 1.270× | -0.4% | 3/10 | 1.245× → 1.229× | +1.3% | 3/10 |
| Large | 1.141× → 1.145× | -0.3% | 3/10 | 1.200× → 1.219× | -1.6% | 3/10 |
| Optimization | 1.274× → 1.269× | +0.4% | 7/30 | 1.321× → 1.310× | +0.8% | 6/30 |
| Holdout | 3.652× → 3.624× | +0.8% | 1/9 | 3.660× → 3.685× | -0.7% | 1/9 |
| All 39 | 1.624× → 1.617× | +0.5% | 8/39 | 1.671× → 1.663× | +0.5% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.149× | 2.162× | 2.063× to 2.249× | -0.6% | -4.7% to +3.0% |
| SpMV ELLPACK, stock | 1.877× | 1.991× | 1.891× to 2.280× | -5.7% | -15.7% to 0.0% |
| MD Grid, small | 2.090× | 1.965× | 1.869× to 2.128× | +6.4% | -6.5% to +14.5% |
| SpMV CRS, stock | 1.866× | 1.921× | 1.488× to 2.135× | -2.9% | -15.2% to +17.0% |
| SpMV CRS, small | 1.765× | 1.656× | 1.543× to 1.781× | +6.6% | -3.5% to +15.7% |
| MD Grid, stock | 1.656× | 1.621× | 1.434× to 1.681× | +2.2% | -10.6% to +15.4% |
| Needleman–Wunsch, small | 1.650× | 1.617× | 1.518× to 1.671× | +2.0% | -2.5% to +10.2% |
| MD KNN, small | 1.650× | 1.557× | 1.492× to 1.622× | +6.0% | +0.9% to +11.9% |
| MD Grid, large | 1.510× | 1.510× | 1.325× to 1.525× | 0.0% | -1.7% to +13.9% |
| Radix Sort, small | 1.472× | 1.493× | 1.465× to 1.518× | -1.4% | -3.5% to +1.5% |
| SpMV ELLPACK, small | 1.600× | 1.472× | 1.416× to 1.572× | +8.7% | +1.8% to +14.6% |
| SpMV ELLPACK, large | 1.379× | 1.456× | 1.370× to 1.535× | -5.3% | -11.7% to +1.2% |
| Backprop, small | 1.446× | 1.454× | 1.439× to 1.458× | -0.5% | -1.5% to +0.3% |
| Backprop, stock | 1.418× | 1.418× | 1.414× to 1.419× | 0.0% | -0.2% to +0.4% |
| Backprop, large | 1.411× | 1.409× | 1.407× to 1.412× | +0.2% | -0.1% to +0.4% |
| Stencil 2D, large | 1.344× | 1.325× | 1.297× to 1.345× | +1.5% | -0.8% to +3.0% |
| Radix Sort, large | 1.300× | 1.293× | 1.281× to 1.311× | +0.5% | -1.4% to +2.5% |
| Stencil 3D, large | 1.301× | 1.283× | 1.261× to 1.302× | +1.5% | -0.7% to +2.7% |
| Radix Sort, stock | 1.184× | 1.183× | 1.176× to 1.193× | +0.1% | -1.0% to +0.6% |
| Merge Sort, small | 1.160× | 1.174× | 1.130× to 1.207× | -1.3% | -5.2% to +3.2% |
| SpMV CRS, large | 1.137× | 1.147× | 1.082× to 1.358× | -0.9% | -16.7% to +7.3% |
| Stencil 2D, small | 1.065× | 1.121× | 1.008× to 1.196× | -5.0% | -9.7% to +3.6% |
| MD KNN, stock | 1.048× | 1.041× | 1.014× to 1.072× | +0.7% | -2.2% to +3.0% |
| MD KNN, large | 0.925× | 0.926× ✓ | 0.909× to 0.958× | -0.1% | -3.7% to +2.9% |
| Stencil 3D, small | 0.861× | 0.877× ✓ | 0.831× to 0.923× | -1.8% | -11.9% to +3.6% |
| Merge Sort, stock | 0.832× | 0.833× ✓ | 0.827× to 0.846× | -0.1% | -1.2% to +0.5% |
| Needleman–Wunsch, stock | 0.797× | 0.790× ✓ | 0.782× to 0.800× | +0.8% | -1.1% to +2.4% |
| Merge Sort, large | 0.776× | 0.777× ✓ | 0.774× to 0.780× | -0.2% | -0.8% to +0.2% |
| Stencil 3D, stock | 0.719× | 0.709× ✓ | 0.699× to 0.720× | +1.4% | -0.9% to +3.6% |
| Needleman–Wunsch, large | 0.688× | 0.688× ✓ | 0.684× to 0.694× | 0.0% | -0.6% to +0.4% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.524× | 2.565× | 2.446× to 2.655× | -1.6% | -5.0% to +2.4% |
| Stencil 2D, small | 2.388× | 2.222× | 2.000× to 2.412× | +7.5% | +1.2% to +13.9% |
| MD Grid, small | 1.879× | 1.834× | 1.808× to 2.133× | +2.4% | -8.7% to +21.4% |
| SpMV ELLPACK, stock | 1.872× | 1.824× | 1.748× to 1.936× | +2.7% | -5.2% to +10.8% |
| Needleman–Wunsch, small | 1.805× | 1.787× | 1.768× to 1.844× | +1.0% | -3.0% to +2.4% |
| SpMV ELLPACK, large | 1.355× | 1.777× | 1.649× to 2.049× | -23.7% | -33.5% to -16.9% |
| SpMV CRS, small | 1.500× | 1.554× | 1.449× to 1.690× | -3.4% | -11.5% to +5.9% |
| MD Grid, stock | 1.642× | 1.535× | 1.406× to 1.663× | +7.0% | -8.2% to +17.6% |
| Stencil 2D, large | 1.562× | 1.525× | 1.517× to 1.561× | +2.4% | +0.5% to +3.7% |
| SpMV ELLPACK, small | 1.732× | 1.500× | 1.392× to 1.572× | +15.5% | +6.0% to +27.0% |
| MD Grid, large | 1.515× | 1.498× | 1.325× to 1.522× | +1.1% | -10.1% to +14.6% |
| Radix Sort, small | 1.451× | 1.470× | 1.446× to 1.498× | -1.3% | -3.0% to +0.8% |
| Backprop, small | 1.450× | 1.445× | 1.433× to 1.450× | +0.3% | 0.0% to +1.1% |
| Backprop, stock | 1.415× | 1.418× | 1.416× to 1.419× | -0.2% | -0.3% to +0.1% |
| Backprop, large | 1.409× | 1.409× | 1.407× to 1.411× | 0.0% | -0.2% to +0.2% |
| MD KNN, small | 1.331× | 1.354× | 1.303× to 1.406× | -1.7% | -5.1% to +2.3% |
| SpMV CRS, large | 1.431× | 1.329× | 1.287× to 1.377× | +7.7% | +0.5% to +14.4% |
| Radix Sort, large | 1.324× | 1.320× | 1.308× to 1.327× | +0.3% | -0.2% to +1.1% |
| Stencil 3D, large | 1.296× | 1.291× | 1.277× to 1.327× | +0.3% | -2.2% to +1.4% |
| SpMV CRS, stock | 1.308× | 1.231× | 1.170× to 1.301× | +6.2% | -2.3% to +17.4% |
| Radix Sort, stock | 1.220× | 1.229× | 1.216× to 1.242× | -0.7% | -1.8% to +0.6% |
| Stencil 3D, small | 1.184× | 1.118× | 1.077× to 1.175× | +5.9% | +1.1% to +12.2% |
| Merge Sort, small | 1.089× | 1.068× | 1.050× to 1.095× | +1.9% | -1.3% to +4.8% |
| MD KNN, stock | 1.067× | 1.050× | 1.022× to 1.074× | +1.6% | -1.1% to +3.3% |
| MD KNN, large | 0.909× | 0.910× ✓ | 0.897× to 0.925× | -0.1% | -1.9% to +1.7% |
| Needleman–Wunsch, stock | 0.893× | 0.899× ✓ | 0.888× to 0.908× | -0.6% | -1.8% to +1.1% |
| Merge Sort, stock | 0.805× | 0.808× ✓ | 0.800× to 0.818× | -0.4% | -1.8% to +1.5% |
| Needleman–Wunsch, large | 0.795× | 0.795× ✓ | 0.784× to 0.800× | 0.0% | -0.4% to +0.7% |
| Merge Sort, large | 0.770× | 0.771× ✓ | 0.770× to 0.773× | -0.2% | -0.6% to +0.1% |
| Stencil 3D, stock | 0.668× | 0.669× ✓ | 0.657× to 0.685× | -0.3% | -2.5% to +2.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 10.866× | 10.666× | 9.852× to 12.414× | +1.9% | -10.7% to +5.8% |
| FFT | 9.435× | 9.428× | 9.166× to 9.593× | +0.1% | -1.4% to +1.2% |
| Viterbi | 8.160× | 8.162× | 8.054× to 8.464× | 0.0% | -0.6% to +0.6% |
| FFT Transpose | 6.368× | 6.340× | 6.228× to 6.472× | +0.4% | -2.3% to +2.6% |
| BFS Queue | 3.818× | 3.795× | 3.557× to 3.884× | +0.6% | -2.4% to +6.2% |
| BFS Bulk | 3.098× | 2.987× | 2.876× to 3.136× | +3.7% | -1.2% to +6.3% |
| GEMM Blocked | 2.952× | 2.966× | 2.927× to 3.001× | -0.5% | -1.6% to +0.7% |
| KMP | 2.267× | 2.257× | 2.100× to 2.335× | +0.4% | -0.1% to +2.4% |
| GEMM Cubic | 0.274× | 0.273× ✓ | 0.271× to 0.277× | +0.5% | -1.3% to +1.2% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 14.388× | 14.838× | 13.419× to 16.588× | -3.0% | -11.6% to +2.5% |
| FFT | 9.387× | 9.329× | 9.179× to 9.531× | +0.6% | -0.9% to +2.2% |
| Viterbi | 8.209× | 8.201× | 8.121× to 8.451× | +0.1% | -0.4% to +0.5% |
| FFT Transpose | 6.329× | 6.408× | 6.216× to 6.605× | -1.2% | -3.3% to +2.0% |
| BFS Queue | 3.545× | 3.577× | 3.510× to 3.651× | -0.9% | -3.4% to +2.6% |
| GEMM Blocked | 2.852× | 2.863× | 2.812× to 2.907× | -0.4% | -2.3% to +1.7% |
| BFS Bulk | 2.730× | 2.738× | 2.595× to 2.852× | -0.3% | -5.4% to +4.8% |
| KMP | 2.276× | 2.280× | 2.225× to 2.343× | -0.2% | -1.6% to +1.5% |
| GEMM Cubic | 0.267× | 0.269× ✓ | 0.267× to 0.273× | -0.8% | -2.2% to +0.7% |
