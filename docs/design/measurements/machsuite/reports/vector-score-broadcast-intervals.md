# MachSuite matched confidence intervals

Previous compiler `61ee3e910e` and new compiler `77fcecb4f3` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.331× → 1.328× | +0.2% | 1/10 | 1.468× → 1.471× | -0.2% | 0/10 |
| Stock | 1.171× → 1.155× | +1.4% | 4/10 | 1.168× → 1.169× | 0.0% | 4/10 |
| Large | 1.063× → 1.044× | +1.8% | 3/10 | 1.117× → 1.074× | +4.1% | 3/10 |
| Optimization | 1.183× → 1.170× | +1.2% | 8/30 | 1.242× → 1.227× | +1.3% | 7/30 |
| Holdout | 3.151× → 3.153× | -0.1% | 1/9 | 3.118× → 3.109× | +0.3% | 1/9 |
| All 39 | 1.483× → 1.471× | +0.9% | 9/39 | 1.536× → 1.520× | +1.0% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 1.969× | 1.982× | 1.888× to 2.064× | -0.6% | -3.1% to +2.5% |
| SpMV ELLPACK, stock | 1.942× | 1.967× | 1.856× to 2.104× | -1.3% | -6.2% to +4.3% |
| SpMV CRS, stock | 1.778× | 1.865× | 1.614× to 2.372× | -4.7% | -24.3% to +10.6% |
| MD Grid, small | 1.926× | 1.750× | 1.626× to 1.943× | +10.0% | -10.7% to +21.2% |
| SpMV CRS, small | 1.707× | 1.648× | 1.542× to 1.845× | +3.6% | -8.4% to +12.7% |
| SpMV ELLPACK, small | 1.571× | 1.571× | 1.447× to 1.686× | 0.0% | -7.2% to +4.6% |
| Radix Sort, small | 1.466× | 1.472× | 1.456× to 1.497× | -0.5% | -2.2% to +2.0% |
| MD KNN, small | 1.465× | 1.451× | 1.385× to 1.522× | +0.9% | -3.8% to +8.1% |
| Needleman–Wunsch, small | 1.348× | 1.434× | 1.349× to 1.476× | -6.0% | -9.1% to +1.0% |
| MD Grid, stock | 1.455× | 1.427× | 1.360× to 1.468× | +2.0% | -0.9% to +7.3% |
| SpMV ELLPACK, large | 1.276× | 1.378× | 1.285× to 1.447× | -7.3% | -13.9% to +2.9% |
| Stencil 2D, large | 1.311× | 1.322× | 1.297× to 1.363× | -0.8% | -3.5% to +3.0% |
| Radix Sort, large | 1.305× | 1.307× | 1.293× to 1.338× | -0.2% | -3.4% to +1.4% |
| Stencil 3D, large | 1.304× | 1.298× | 1.267× to 1.327× | +0.5% | -2.4% to +2.6% |
| MD Grid, large | 1.241× | 1.237× | 1.116× to 1.246× | +0.3% | -6.6% to +9.5% |
| Radix Sort, stock | 1.178× | 1.192× | 1.177× to 1.209× | -1.1% | -2.1% to +0.3% |
| Merge Sort, small | 1.138× | 1.171× | 1.153× to 1.207× | -2.8% | -6.3% to +0.8% |
| SpMV CRS, large | 1.127× | 1.169× | 1.065× to 1.349× | -3.6% | -15.3% to +21.1% |
| Stencil 2D, small | 1.127× | 1.118× | 1.066× to 1.180× | +0.9% | -5.3% to +5.2% |
| Backprop, small | 1.066× | 1.073× | 1.057× to 1.077× | -0.6% | -1.2% to +1.0% |
| Backprop, stock | 1.033× | 1.033× | 1.031× to 1.035× | 0.0% | -0.3% to +0.3% |
| Backprop, large | 1.029× | 1.028× | 1.027× to 1.030× | +0.1% | -0.1% to +0.2% |
| MD KNN, stock | 0.923× | 0.902× ✓ | 0.881× to 0.928× | +2.4% | -2.4% to +4.3% |
| Stencil 3D, small | 0.854× | 0.876× ✓ | 0.831× to 0.917× | -2.5% | -9.7% to +3.4% |
| MD KNN, large | 0.828× | 0.860× ✓ | 0.836× to 0.892× | -3.7% | -7.7% to +0.1% |
| Merge Sort, stock | 0.830× | 0.838× ✓ | 0.824× to 0.845× | -1.0% | -2.1% to +1.2% |
| Merge Sort, large | 0.777× | 0.779× ✓ | 0.777× to 0.782× | -0.3% | -0.7% to +0.1% |
| Stencil 3D, stock | 0.720× | 0.741× ✓ | 0.729× to 0.763× | -2.8% | -6.0% to +0.2% |
| Needleman–Wunsch, stock | 0.731× | 0.591× ✓ | 0.585× to 0.602× | +23.8% | +21.6% to +24.9% |
| Needleman–Wunsch, large | 0.696× | 0.497× ✓ | 0.495× to 0.505× | +39.8% | +37.8% to +40.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.088× | 2.510× | 1.972× to 3.061× | -16.8% | -32.0% to +6.5% |
| Stencil 2D, small | 2.444× | 2.473× | 2.190× to 2.667× | -1.2% | -9.8% to +8.3% |
| Stencil 2D, stock | 2.363× | 2.404× | 2.288× to 2.476× | -1.7% | -4.0% to +3.8% |
| Needleman–Wunsch, small | 1.825× | 1.825× | 1.790× to 1.859× | 0.0% | -6.7% to +5.4% |
| SpMV ELLPACK, small | 1.525× | 1.656× | 1.517× to 1.797× | -7.9% | -13.2% to -2.0% |
| SpMV CRS, small | 1.815× | 1.611× | 1.455× to 1.736× | +12.6% | 0.0% to +29.2% |
| MD Grid, small | 1.596× | 1.563× | 1.533× to 1.874× | +2.1% | -15.6% to +22.5% |
| Stencil 2D, large | 1.547× | 1.543× | 1.515× to 1.574× | +0.3% | -1.4% to +2.4% |
| SpMV ELLPACK, large | 1.500× | 1.488× | 1.384× to 1.546× | +0.8% | -4.8% to +10.8% |
| Radix Sort, small | 1.471× | 1.448× | 1.425× to 1.468× | +1.6% | -0.3% to +3.6% |
| MD Grid, stock | 1.329× | 1.415× | 1.249× to 1.424× | -6.1% | -19.3% to +5.0% |
| SpMV CRS, large | 1.425× | 1.383× | 1.306× to 1.541× | +3.0% | -10.4% to +14.2% |
| Radix Sort, large | 1.321× | 1.323× | 1.318× to 1.329× | -0.2% | -0.8% to +0.3% |
| Stencil 3D, large | 1.314× | 1.302× | 1.280× to 1.325× | +0.9% | -1.8% to +3.2% |
| MD KNN, small | 1.231× | 1.292× | 1.234× to 1.364× | -4.8% | -9.2% to +1.8% |
| SpMV CRS, stock | 1.305× | 1.276× | 1.186× to 1.366× | +2.2% | -5.9% to +14.6% |
| MD Grid, large | 1.221× | 1.220× | 1.186× to 1.237× | +0.1% | -1.0% to +3.3% |
| Radix Sort, stock | 1.216× | 1.210× | 1.199× to 1.228× | +0.5% | -0.8% to +1.3% |
| Stencil 3D, small | 1.128× | 1.154× | 1.086× to 1.299× | -2.2% | -12.8% to +3.6% |
| Merge Sort, small | 1.083× | 1.092× | 1.071× to 1.121× | -0.8% | -3.2% to +2.5% |
| Backprop, small | 1.069× | 1.067× | 1.058× to 1.075× | +0.1% | -1.1% to +1.5% |
| Backprop, stock | 1.029× | 1.029× | 1.028× to 1.031× | +0.1% | -0.3% to +0.2% |
| Backprop, large | 1.026× | 1.027× | 1.025× to 1.029× | -0.1% | -0.3% to +0.2% |
| MD KNN, stock | 0.969× | 0.961× ✓ | 0.944× to 0.997× | +0.9% | -2.6% to +2.7% |
| Merge Sort, stock | 0.810× | 0.809× ✓ | 0.799× to 0.828× | +0.2% | -1.8% to +2.2% |
| Merge Sort, large | 0.774× | 0.774× ✓ | 0.772× to 0.777× | +0.1% | -0.4% to +0.5% |
| MD KNN, large | 0.744× | 0.741× ✓ | 0.729× to 0.752× | +0.4% | -2.1% to +2.4% |
| Stencil 3D, stock | 0.695× | 0.692× ✓ | 0.672× to 0.704× | +0.5% | -1.7% to +4.1% |
| Needleman–Wunsch, stock | 0.811× | 0.653× ✓ | 0.647× to 0.671× | +24.1% | +20.7% to +26.2% |
| Needleman–Wunsch, large | 0.732× | 0.518× ✓ | 0.510× to 0.527× | +41.4% | +39.3% to +42.6% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.254× | 9.386× | 9.192× to 9.623× | -1.4% | -3.5% to +0.2% |
| Viterbi | 8.502× | 8.525× | 8.360× to 8.633× | -0.3% | -0.6% to +0.3% |
| AES | 8.500× | 8.416× | 7.822× to 8.992× | +1.0% | -1.3% to +4.0% |
| FFT Transpose | 6.494× | 6.417× | 6.250× to 6.508× | +1.2% | -0.4% to +3.4% |
| BFS Queue | 2.769× | 2.759× | 2.652× to 2.861× | +0.3% | -3.4% to +9.4% |
| GEMM Blocked | 2.367× | 2.343× | 2.298× to 2.406× | +1.0% | -1.1% to +3.1% |
| BFS Bulk | 2.321× | 2.322× | 2.267× to 2.410× | 0.0% | -3.1% to +4.5% |
| KMP | 1.744× | 1.741× | 1.701× to 1.779× | +0.2% | -0.3% to +1.8% |
| GEMM Cubic | 0.266× | 0.273× ✓ | 0.264× to 0.276× | -2.6% | -3.7% to +1.1% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.935× | 9.577× | 8.800× to 10.454× | +3.7% | +1.1% to +4.9% |
| FFT | 9.049× | 9.097× | 9.007× to 9.333× | -0.5% | -1.8% to +0.7% |
| Viterbi | 8.577× | 8.599× | 8.477× to 8.691× | -0.3% | -0.8% to +0.5% |
| FFT Transpose | 6.386× | 6.343× | 6.225× to 6.508× | +0.7% | -3.8% to +2.2% |
| BFS Queue | 2.576× | 2.581× | 2.482× to 2.704× | -0.2% | -6.8% to +6.3% |
| GEMM Blocked | 2.257× | 2.285× | 2.240× to 2.329× | -1.2% | -3.5% to +1.3% |
| BFS Bulk | 2.233× | 2.229× | 2.175× to 2.270× | +0.2% | -2.2% to +2.8% |
| KMP | 1.667× | 1.652× | 1.211× to 1.722× | +0.9% | -1.7% to +2.5% |
| GEMM Cubic | 0.261× | 0.263× ✓ | 0.260× to 0.267× | -0.6% | -2.8% to +0.9% |
