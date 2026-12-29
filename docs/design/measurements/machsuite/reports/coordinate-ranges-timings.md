# MachSuite timings for Mech `7c23727615`

The optimization set has 30 cases across ten kernels and three input sizes. The frozen holdout has nine stock cases. Mech and strict Clang 23.1.4 C ran on Apple M3 with 48 matched blocks per case and boundary. All 39 cases matched the reference from source and decoded bytecode.

Ratios compare `ce7d0405d5` and `7c23727615` in each fresh comparison. Speedup is the paired Mech runtime ratio minus one. A check marks an upper 95% Mech/C confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Complete call parity | Compiled entry Mech/C | Speedup | Entry parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 3.365× → 3.317× | +1.4% | 1/30 | 3.726× → 3.692× | +0.9% | 1/30 |
| Frozen holdout | 4.182× → 3.875× | +7.9% | 1/9 | 4.208× → 3.940× | +6.8% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Radix Sort, large | 12.900× → 12.839× | +0.5% | 12.842× → 12.908× | -0.5% |
| Radix Sort, small | 12.134× → 12.000× | +1.1% | 12.314× → 12.327× | -0.1% |
| Radix Sort, stock | 11.811× → 11.846× | -0.3% | 12.416× → 12.253× | +1.3% |
| Merge Sort, small | 7.596× → 7.379× | +2.9% | 7.502× → 7.582× | -1.1% |
| Merge Sort, stock | 6.837× → 6.758× | +1.2% | 6.807× → 6.672× | +2.0% |
| Merge Sort, large | 6.713× → 6.636× | +1.2% | 6.608× → 6.597× | +0.2% |
| Needleman–Wunsch, small | 6.498× → 6.273× | +3.6% | 8.015× → 7.778× | +3.1% |
| Needleman–Wunsch, large | 6.561× → 5.954× | +10.2% | 6.970× → 6.288× | +10.8% |
| Needleman–Wunsch, stock | 6.053× → 5.674× | +6.7% | 6.758× → 6.387× | +5.8% |
| MD Grid, small | 4.753× → 4.776× | -0.5% | 4.608× → 4.676× | -1.5% |
| MD Grid, stock | 3.793× → 3.806× | -0.3% | 3.736× → 3.708× | +0.8% |
| MD KNN, small | 3.549× → 3.549× | 0.0% | 3.437× → 3.237× | +6.2% |
| SpMV ELLPACK, stock | 3.434× → 3.306× | +3.9% | 3.577× → 3.452× | +3.6% |
| MD Grid, large | 3.334× → 3.284× | +1.5% | 3.327× → 3.307× | +0.6% |
| MD KNN, large | 3.191× → 3.103× | +2.9% | 3.157× → 3.066× | +3.0% |
| SpMV ELLPACK, large | 3.384× → 3.091× | +9.5% | 4.083× → 4.107× | -0.6% |
| Stencil 2D, stock | 2.910× → 2.891× | +0.7% | 3.526× → 3.484× | +1.2% |
| SpMV ELLPACK, small | 2.800× → 2.743× | +2.1% | 3.017× → 2.798× | +7.8% |
| MD KNN, stock | 2.824× → 2.729× | +3.5% | 3.111× → 3.060× | +1.7% |
| Backprop, stock | 2.082× → 2.123× | -1.9% | 2.053× → 2.022× | +1.5% |
| SpMV CRS, stock | 2.000× → 2.098× | -4.7% | 2.573× → 2.854× | -9.9% |
| Backprop, large | 2.086× → 2.047× | +1.9% | 2.043× → 2.030× | +0.7% |
| Backprop, small | 2.062× → 2.043× | +0.9% | 2.131× → 2.138× | -0.3% |
| Stencil 2D, large | 2.021× → 2.028× | -0.3% | 2.485× → 2.491× | -0.3% |
| SpMV CRS, small | 1.829× → 1.886× | -3.0% | 1.778× → 1.778× | 0.0% |
| Stencil 3D, large | 1.829× → 1.821× | +0.4% | 1.856× → 1.857× | -0.1% |
| SpMV CRS, large | 1.561× → 1.580× | -1.2% | 2.613× → 2.613× | 0.0% |
| Stencil 2D, small | 1.080× → 1.106× | -2.4% | 2.568× → 2.637× | -2.6% |
| Stencil 3D, small | 1.059× → 1.037× | +2.1% | 1.527× → 1.592× | -4.1% |
| Stencil 3D, stock | 0.982× → 0.960× ✓ | +2.3% | 0.943× → 0.943× ✓ | 0.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.462× → 9.512× | -0.5% | 9.237× → 9.301× | -0.7% |
| Viterbi | 8.919× → 8.684× | +2.7% | 8.824× → 8.774× | +0.6% |
| AES | 8.812× → 8.576× | +2.8% | 9.277× → 9.526× | -2.6% |
| FFT Transpose | 7.338× → 7.234× | +1.4% | 7.201× → 7.326× | -1.7% |
| BFS Queue | 6.282× → 5.236× | +20.0% | 6.130× → 5.401× | +13.5% |
| BFS Bulk | 5.743× → 4.117× | +39.5% | 6.185× → 4.126× | +49.9% |
| GEMM Blocked | 2.923× → 2.924× | 0.0% | 2.849× → 2.820× | +1.0% |
| KMP | 2.475× → 2.191× | +13.0% | 2.571× → 2.347× | +9.6% |
| GEMM Cubic | 0.275× → 0.278× ✓ | -1.3% | 0.273× → 0.273× ✓ | +0.3% |

### Recovery against the pre-regression compiler

The same optimization measurement interleaved `e53dacfbec`, `ce7d0405d5`, `7c23727615`, and strict C. All three Mech variants used the same linked entry address for each Needleman–Wunsch size and timing boundary.

| Size | Earlier complete call → new | Speedup | Earlier compiled entry → new | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Small | 6.302× → 6.273× | +0.5% | 7.907× → 7.778× | +1.7% |
| Stock | 5.701× → 5.674× | +0.5% | 6.532× → 6.387× | +2.3% |
| Large | 6.140× → 5.954× | +3.1% | 6.515× → 6.288× | +3.6% |

Large Needleman–Wunsch is ahead of the pre-regression compiler at both boundaries with paired 95% intervals above zero gain. At small and stock sizes the point estimates are also ahead and the intervals still allow small residual losses.

Stock Backprop's complete call slipped 1.9% against the immediate comparator while its entry gained 1.5%. Stock SpMV CRS remains behind the pre-regression compiler. The latest proof produces byte-identical stock SpMV objects and does not address that loss.

[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
