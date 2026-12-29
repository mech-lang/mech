# MachSuite timings for Mech `61ee3e910e`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `3c59716bdd` and `61ee3e910e` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.176× → 1.166× | +0.8% | 8/30 | 1.228× → 1.222× | +0.5% | 7/30 |
| Frozen holdout | 3.138× → 3.168× | -0.9% | 1/9 | 3.123× → 3.116× | +0.2% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 1.803× → 1.974× | -8.7% | 1.569× → 1.618× | -3.0% |
| Stencil 2D, stock | 1.950× → 1.926× | +1.3% | 2.492× → 2.484× | +0.3% |
| SpMV ELLPACK, stock | 1.846× → 1.812× | +1.9% | 2.000× → 2.011× | -0.5% |
| SpMV CRS, stock | 1.715× → 1.715× | 0.0% | 1.194× → 1.223× | -2.4% |
| SpMV CRS, small | 1.576× → 1.576× | 0.0% | 1.528× → 1.492× | +2.4% |
| SpMV ELLPACK, small | 1.558× → 1.558× | 0.0% | 1.660× → 1.607× | +3.3% |
| Radix Sort, small | 1.473× → 1.496× | -1.5% | 1.460× → 1.474× | -1.0% |
| MD KNN, small | 1.435× → 1.406× | +2.1% | 1.219× → 1.234× | -1.3% |
| Needleman–Wunsch, small | 1.561× → 1.394× | +12.0% | 2.038× → 1.633× | +24.8% |
| MD Grid, stock | 1.352× → 1.375× | -1.7% | 1.160× → 1.178× | -1.6% |
| Stencil 2D, large | 1.299× → 1.304× | -0.4% | 1.555× → 1.544× | +0.7% |
| Stencil 3D, large | 1.315× → 1.288× | +2.1% | 1.284× → 1.290× | -0.5% |
| Radix Sort, large | 1.320× → 1.285× | +2.7% | 1.329× → 1.331× | -0.1% |
| MD Grid, large | 1.194× → 1.183× | +0.9% | 1.155× → 1.165× | -0.8% |
| Radix Sort, stock | 1.187× → 1.182× | +0.4% | 1.220× → 1.216× | +0.3% |
| SpMV ELLPACK, large | 1.258× → 1.179× | +6.7% | 1.381× → 1.417× | -2.5% |
| Merge Sort, small | 1.131× → 1.143× | -1.1% | 1.093× → 1.109× | -1.4% |
| SpMV CRS, large | 1.157× → 1.142× | +1.3% | 1.414× → 1.443× | -2.0% |
| Stencil 2D, small | 1.086× → 1.096× | -0.8% | 2.333× → 2.417× | -3.4% |
| Backprop, small | 1.052× → 1.046× | +0.6% | 1.053× → 1.050× | +0.3% |
| Backprop, stock | 1.027× → 1.027× | +0.1% | 1.024× → 1.029× | -0.5% |
| Backprop, large | 1.027× → 1.026× | +0.1% | 1.024× → 1.024× | -0.1% |
| MD KNN, stock | 0.889× → 0.911× ✓ | -2.4% | 0.939× → 0.945× ✓ | -0.6% |
| Merge Sort, stock | 0.846× → 0.838× ✓ | +0.9% | 0.819× → 0.817× ✓ | +0.1% |
| Stencil 3D, small | 0.908× → 0.831× ✓ | +9.3% | 1.233× → 1.205× | +2.3% |
| MD KNN, large | 0.797× → 0.820× ✓ | -2.7% | 0.716× → 0.721× ✓ | -0.7% |
| Merge Sort, large | 0.776× → 0.774× ✓ | +0.3% | 0.770× → 0.772× ✓ | -0.2% |
| Stencil 3D, stock | 0.728× → 0.744× ✓ | -2.1% | 0.702× → 0.704× ✓ | -0.2% |
| Needleman–Wunsch, stock | 0.793× → 0.731× ✓ | +8.5% | 0.875× → 0.813× ✓ | +7.7% |
| Needleman–Wunsch, large | 0.688× → 0.703× ✓ | -2.1% | 0.716× → 0.725× ✓ | -1.3% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.210× → 9.270× | -0.6% | 9.330× → 9.294× | +0.4% |
| Viterbi | 8.446× → 8.495× | -0.6% | 8.443× → 8.488× | -0.5% |
| AES | 8.002× → 8.159× | -1.9% | 8.840× → 8.903× | -0.7% |
| FFT Transpose | 6.533× → 6.490× | +0.7% | 6.239× → 6.249× | -0.2% |
| BFS Queue | 2.845× → 2.822× | +0.8% | 2.653× → 2.626× | +1.0% |
| BFS Bulk | 2.344× → 2.479× | -5.4% | 2.298× → 2.250× | +2.1% |
| GEMM Blocked | 2.389× → 2.391× | -0.1% | 2.289× → 2.287× | +0.1% |
| KMP | 1.713× → 1.725× | -0.7% | 1.735× → 1.731× | +0.3% |
| GEMM Cubic | 0.266× → 0.267× ✓ | -0.4% | 0.268× → 0.270× ✓ | -0.7% |

## Compiler evidence

Use an exact four-cell integer prefix maximum for proved three-neighbor score rows with a constant left adjustment. The compiler derives bounds and tie order from the source. If the next four previous-row scores do not fit the narrower lane range, the checked scalar row resumes at the same cell.

All 628 focused checks, 41,760 independent direct comparisons and 102 linked recovery checks passed. Exact outputs were verified in both original and decoded forms. The compilation change reached only the three Needleman–Wunsch workers. The holdout was opened after selection.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Checked integer row recurrence

Each four-cell tile subtracts the lane's accumulated left adjustment from its two independent candidates, takes an exact prefix maximum including the prior score, then restores the adjustment. Tie priorities use the same coordinates. Static geometry bounds the transformed integers. Each group checks the newly reached source scores before writing either array. Wide seeds and incomplete groups use the previous checked row path.

The reached score loops account for the following instructions. The counts exclude row setup, tail entry, traceback and publication.

| Size | Packed groups | Scalar tail cells | Previous → new reached instructions | Previous → new stack operands |
| --- | ---: | ---: | ---: | ---: |
| Small | 1,040 | 65 | 139,295 → 59,085 | 8,450 → 1,170 |
| Stock | 4,096 | 0 | 540,416 → 225,024 | 32,768 → 4,096 |
| Large | 16,448 | 257 | 2,179,103 → 895,645 | 132,098 → 514 |

The two matched alternate entry placements are separate checks. All changed workers matched the corresponding emitted score loop machine words at identical addresses within each pair.

| Size | Timing boundary | Primary speedup with 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | +12.0% (+3.2% to +18.7%) | +6.0% (+2.9% to +8.9%) | -14.4% (-17.2% to -9.6%) |
| Small | Compiled entry | +24.8% (+20.4% to +27.7%) | +3.6% (+1.1% to +6.9%) | +3.2% (-5.1% to +17.6%) |
| Stock | Complete call | +8.5% (+5.7% to +10.3%) | +7.3% (+5.6% to +9.2%) | +7.8% (+6.0% to +9.8%) |
| Stock | Compiled entry | +7.7% (+6.3% to +9.7%) | +6.5% (+4.2% to +8.4%) | +7.5% (+4.4% to +9.3%) |
| Large | Complete call | -2.1% (-3.8% to -1.3%) | -1.2% (-2.7% to -0.1%) | -1.1% (-2.7% to +0.2%) |
| Large | Compiled entry | -1.3% (-3.0% to +0.8%) | -1.4% (-2.9% to 0.0%) | -1.0% (-1.8% to +0.2%) |

All 628 focused release tests, 41,760 independent direct checks, 102 linked recovery checks, and exact original and decoded output checks for all 39 cases passed. Only the three Needleman–Wunsch executables changed. The public compiler change contains the lowering and its integration.

Retain the general checked integer prefix schedule. Stock Needleman–Wunsch improves at both boundaries in the primary and both controlled placements. Small entry improves in the primary and one alternate placement. Small complete calls vary by placement. Large complete loses 2.1% primarily and 1.2% at one alternate, with a primary upper Mech/C bound of 0.716×. Preserve the supported gains and test the remaining loop transfers as a separate change. Other optimization executables match byte for byte.
