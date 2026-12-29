# MachSuite matched confidence intervals

Previous compiler `16702c159e` and new compiler `ba8e89e32c` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.348× → 1.339× | +0.7% | 0/10 | 1.468× → 1.464× | +0.2% | 0/10 |
| Stock | 1.169× → 1.181× | -1.0% | 4/10 | 1.225× → 1.239× | -1.1% | 3/10 |
| Large | 1.100× → 1.095× | +0.5% | 3/10 | 1.182× → 1.156× | +2.2% | 3/10 |
| Optimization | 1.201× → 1.201× | 0.0% | 7/30 | 1.286× → 1.280× | +0.4% | 6/30 |
| Holdout | 3.170× → 3.185× | -0.5% | 1/9 | 3.141× → 3.134× | +0.2% | 1/9 |
| All 39 | 1.503× → 1.504× | -0.1% | 8/39 | 1.580× → 1.574× | +0.4% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 1.855× | 2.038× | 1.667× to 2.471× | -9.0% | -24.7% to +11.5% |
| MD Grid, small | 2.087× | 2.019× | 1.837× to 2.110× | +3.4% | -2.1% to +12.9% |
| Stencil 2D, stock | 1.732× | 1.809× | 1.513× to 2.056× | -4.3% | -10.2% to +1.2% |
| SpMV ELLPACK, stock | 1.791× | 1.791× | 1.689× to 2.015× | 0.0% | -9.5% to +6.6% |
| SpMV CRS, small | 1.624× | 1.575× | 1.373× to 1.800× | +3.2% | -13.4% to +18.2% |
| MD KNN, small | 1.553× | 1.553× | 1.390× to 1.962× | 0.0% | -24.0% to +12.7% |
| Radix Sort, small | 1.496× | 1.473× | 1.414× to 1.538× | +1.5% | -2.4% to +8.0% |
| Needleman–Wunsch, small | 1.535× | 1.469× | 1.323× to 1.564× | +4.5% | -4.9% to +11.1% |
| SpMV ELLPACK, small | 1.394× | 1.404× | 1.204× to 1.570× | -0.8% | -10.3% to +14.1% |
| Stencil 2D, large | 1.307× | 1.393× | 1.318× to 1.453× | -6.2% | -10.4% to 0.0% |
| MD Grid, stock | 1.388× | 1.390× | 1.289× to 1.413× | -0.2% | -5.3% to +9.3% |
| SpMV CRS, large | 1.424× | 1.344× | 1.097× to 1.524× | +6.0% | -13.7% to +31.0% |
| Stencil 3D, large | 1.326× | 1.319× | 1.269× to 1.356× | +0.5% | -2.0% to +5.3% |
| Radix Sort, large | 1.304× | 1.312× | 1.289× to 1.333× | -0.6% | -2.6% to +1.8% |
| SpMV ELLPACK, large | 1.292× | 1.287× | 1.116× to 1.443× | +0.4% | -7.4% to +10.9% |
| MD Grid, large | 1.273× | 1.225× | 1.132× to 1.257× | +4.0% | -2.8% to +12.3% |
| Merge Sort, small | 1.219× | 1.210× | 1.147× to 1.241× | +0.7% | -3.3% to +7.6% |
| Radix Sort, stock | 1.183× | 1.191× | 1.167× to 1.208× | -0.6% | -2.2% to +1.9% |
| Backprop, small | 1.101× | 1.100× | 1.092× to 1.114× | +0.1% | -1.3% to +0.8% |
| Backprop, stock | 1.052× | 1.056× | 1.054× to 1.075× | -0.3% | -1.9% to -0.1% |
| Backprop, large | 1.045× | 1.044× | 1.042× to 1.046× | 0.0% | -0.2% to +0.3% |
| Stencil 2D, small | 0.992× | 1.025× | 0.853× to 1.092× | -3.2% | -10.8% to +10.8% |
| Stencil 3D, small | 0.883× | 0.903× | 0.834× to 1.021× | -2.3% | -13.6% to +6.5% |
| MD KNN, stock | 0.903× | 0.885× ✓ | 0.856× to 0.922× | +2.0% | -2.5% to +7.5% |
| MD KNN, large | 0.857× | 0.857× ✓ | 0.832× to 0.934× | 0.0% | -7.7% to +5.7% |
| Merge Sort, stock | 0.850× | 0.841× ✓ | 0.826× to 0.854× | +1.1% | -0.9% to +3.6% |
| Stencil 3D, stock | 0.786× | 0.787× ✓ | 0.761× to 0.850× | -0.2% | -8.1% to +8.6% |
| Merge Sort, large | 0.789× | 0.782× ✓ | 0.775× to 0.789× | +0.9% | +0.1% to +2.4% |
| Needleman–Wunsch, stock | 0.797× | 0.780× ✓ | 0.763× to 0.807× | +2.2% | -1.8% to +4.1% |
| Needleman–Wunsch, large | 0.694× | 0.694× ✓ | 0.689× to 0.710× | 0.0% | -1.3% to +1.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.204× | 2.694× | 2.352× to 3.115× | -18.2% | -33.5% to +9.9% |
| Stencil 2D, stock | 2.452× | 2.452× | 2.359× to 2.564× | 0.0% | -2.9% to +4.9% |
| Stencil 2D, small | 1.979× | 1.979× | 1.808× to 2.385× | 0.0% | -15.2% to +5.7% |
| Needleman–Wunsch, small | 1.852× | 1.861× | 1.738× to 1.934× | -0.5% | -7.1% to +10.2% |
| MD Grid, small | 1.874× | 1.783× | 1.554× to 1.945× | +5.1% | -6.7% to +19.8% |
| SpMV ELLPACK, small | 1.690× | 1.724× | 1.563× to 2.000× | -2.0% | -15.5% to +8.6% |
| Stencil 2D, large | 1.608× | 1.623× | 1.563× to 1.732× | -0.9% | -6.9% to +4.2% |
| SpMV CRS, large | 1.801× | 1.584× | 1.314× to 2.006× | +13.7% | -22.7% to +32.1% |
| SpMV ELLPACK, large | 1.663× | 1.528× | 1.449× to 1.671× | +8.8% | -4.3% to +16.5% |
| SpMV CRS, stock | 1.483× | 1.509× | 1.221× to 1.759× | -1.7% | -23.5% to +26.6% |
| Radix Sort, small | 1.470× | 1.505× | 1.450× to 1.547× | -2.3% | -5.6% to +1.7% |
| SpMV CRS, small | 1.464× | 1.391× | 1.233× to 1.615× | +5.2% | -4.0% to +24.5% |
| Stencil 3D, large | 1.332× | 1.335× | 1.297× to 1.371× | -0.2% | -2.8% to +2.1% |
| Radix Sort, large | 1.323× | 1.322× | 1.309× to 1.334× | 0.0% | -0.9% to +0.9% |
| MD Grid, stock | 1.370× | 1.309× | 1.223× to 1.374× | +4.7% | -3.5% to +13.7% |
| MD KNN, small | 1.296× | 1.303× | 1.218× to 1.393× | -0.5% | -4.2% to +10.5% |
| MD Grid, large | 1.249× | 1.227× | 1.141× to 1.240× | +1.9% | -5.2% to +9.3% |
| Radix Sort, stock | 1.234× | 1.225× | 1.207× to 1.245× | +0.8% | -1.1% to +2.6% |
| Stencil 3D, small | 1.200× | 1.200× | 1.085× to 1.263× | 0.0% | -5.8% to +12.5% |
| Merge Sort, small | 1.095× | 1.118× | 1.060× to 1.181× | -2.1% | -6.8% to +3.8% |
| Backprop, small | 1.090× | 1.092× | 1.077× to 1.097× | -0.1% | -1.2% to +1.1% |
| Backprop, stock | 1.055× | 1.054× | 1.050× to 1.069× | +0.1% | -1.0% to +1.4% |
| Backprop, large | 1.046× | 1.046× | 1.042× to 1.064× | +0.1% | -1.5% to +0.6% |
| MD KNN, stock | 1.014× | 0.981× | 0.940× to 1.040× | +3.3% | -2.6% to +10.4% |
| Needleman–Wunsch, stock | 0.881× | 0.866× ✓ | 0.849× to 0.930× | +1.8% | -4.7% to +3.8% |
| Merge Sort, stock | 0.825× | 0.824× ✓ | 0.806× to 0.848× | +0.2% | -2.3% to +2.7% |
| Needleman–Wunsch, large | 0.798× | 0.805× ✓ | 0.790× to 0.820× | -0.9% | -2.7% to +0.9% |
| Merge Sort, large | 0.779× | 0.778× ✓ | 0.773× to 0.783× | +0.1% | -0.6% to +1.1% |
| MD KNN, large | 0.774× | 0.768× ✓ | 0.757× to 0.794× | +0.8% | -3.6% to +4.8% |
| Stencil 3D, stock | 0.721× | 0.723× ✓ | 0.698× to 0.734× | -0.2% | -3.4% to +4.2% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.351× | 9.376× | 9.253× to 9.577× | -0.3% | -1.9% to +1.5% |
| AES | 8.573× | 8.516× | 7.740× to 9.371× | +0.7% | -2.0% to +4.7% |
| Viterbi | 8.165× | 8.170× | 8.057× to 8.264× | -0.1% | -0.9% to +0.8% |
| FFT Transpose | 6.536× | 6.510× | 6.334× to 6.619× | +0.4% | -1.6% to +3.2% |
| BFS Queue | 2.825× | 2.911× | 2.727× to 3.143× | -2.9% | -11.1% to +6.7% |
| GEMM Blocked | 2.402× | 2.396× | 2.357× to 2.422× | +0.2% | -1.2% to +1.6% |
| BFS Bulk | 2.289× | 2.341× | 2.247× to 2.438× | -2.2% | -5.4% to +1.9% |
| KMP | 1.765× | 1.761× | 1.717× to 1.777× | +0.3% | -0.8% to +1.7% |
| GEMM Cubic | 0.275× | 0.276× ✓ | 0.271× to 0.279× | -0.3% | -1.7% to +2.1% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.784× | 9.712× | 8.446× to 10.571× | +0.7% | -2.9% to +4.1% |
| FFT | 9.304× | 9.381× | 9.063× to 9.509× | -0.8% | -1.5% to 0.0% |
| Viterbi | 8.226× | 8.255× | 8.107× to 8.323× | -0.3% | -1.0% to +1.1% |
| FFT Transpose | 6.421× | 6.385× | 6.233× to 6.488× | +0.6% | -1.2% to +2.7% |
| BFS Queue | 2.594× | 2.603× | 2.502× to 2.694× | -0.4% | -3.9% to +3.7% |
| GEMM Blocked | 2.313× | 2.308× | 2.263× to 2.323× | +0.2% | -0.5% to +1.2% |
| BFS Bulk | 2.156× | 2.143× | 2.086× to 2.202× | +0.6% | -1.8% to +3.1% |
| KMP | 1.767× | 1.765× | 1.731× to 1.781× | +0.1% | -1.6% to +1.0% |
| GEMM Cubic | 0.271× | 0.268× ✓ | 0.265× to 0.274× | +1.2% | -0.2% to +2.7% |
