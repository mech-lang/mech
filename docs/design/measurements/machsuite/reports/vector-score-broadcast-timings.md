# MachSuite timings for Mech `77fcecb4f3`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `61ee3e910e` and `77fcecb4f3` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.183× → 1.170× | +1.2% | 8/30 | 1.242× → 1.227× | +1.3% | 7/30 |
| Frozen holdout | 3.151× → 3.153× | -0.1% | 1/9 | 3.118× → 3.109× | +0.3% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 1.969× → 1.982× | -0.6% | 2.363× → 2.404× | -1.7% |
| SpMV ELLPACK, stock | 1.942× → 1.967× | -1.3% | 2.088× → 2.510× | -16.8% |
| SpMV CRS, stock | 1.778× → 1.865× | -4.7% | 1.305× → 1.276× | +2.2% |
| MD Grid, small | 1.926× → 1.750× | +10.0% | 1.596× → 1.563× | +2.1% |
| SpMV CRS, small | 1.707× → 1.648× | +3.6% | 1.815× → 1.611× | +12.6% |
| SpMV ELLPACK, small | 1.571× → 1.571× | 0.0% | 1.525× → 1.656× | -7.9% |
| Radix Sort, small | 1.466× → 1.472× | -0.5% | 1.471× → 1.448× | +1.6% |
| MD KNN, small | 1.465× → 1.451× | +0.9% | 1.231× → 1.292× | -4.8% |
| Needleman–Wunsch, small | 1.348× → 1.434× | -6.0% | 1.825× → 1.825× | 0.0% |
| MD Grid, stock | 1.455× → 1.427× | +2.0% | 1.329× → 1.415× | -6.1% |
| SpMV ELLPACK, large | 1.276× → 1.378× | -7.3% | 1.500× → 1.488× | +0.8% |
| Stencil 2D, large | 1.311× → 1.322× | -0.8% | 1.547× → 1.543× | +0.3% |
| Radix Sort, large | 1.305× → 1.307× | -0.2% | 1.321× → 1.323× | -0.2% |
| Stencil 3D, large | 1.304× → 1.298× | +0.5% | 1.314× → 1.302× | +0.9% |
| MD Grid, large | 1.241× → 1.237× | +0.3% | 1.221× → 1.220× | +0.1% |
| Radix Sort, stock | 1.178× → 1.192× | -1.1% | 1.216× → 1.210× | +0.5% |
| Merge Sort, small | 1.138× → 1.171× | -2.8% | 1.083× → 1.092× | -0.8% |
| SpMV CRS, large | 1.127× → 1.169× | -3.6% | 1.425× → 1.383× | +3.0% |
| Stencil 2D, small | 1.127× → 1.118× | +0.9% | 2.444× → 2.473× | -1.2% |
| Backprop, small | 1.066× → 1.073× | -0.6% | 1.069× → 1.067× | +0.1% |
| Backprop, stock | 1.033× → 1.033× | 0.0% | 1.029× → 1.029× | +0.1% |
| Backprop, large | 1.029× → 1.028× | +0.1% | 1.026× → 1.027× | -0.1% |
| MD KNN, stock | 0.923× → 0.902× ✓ | +2.4% | 0.969× → 0.961× ✓ | +0.9% |
| Stencil 3D, small | 0.854× → 0.876× ✓ | -2.5% | 1.128× → 1.154× | -2.2% |
| MD KNN, large | 0.828× → 0.860× ✓ | -3.7% | 0.744× → 0.741× ✓ | +0.4% |
| Merge Sort, stock | 0.830× → 0.838× ✓ | -1.0% | 0.810× → 0.809× ✓ | +0.2% |
| Merge Sort, large | 0.777× → 0.779× ✓ | -0.3% | 0.774× → 0.774× ✓ | +0.1% |
| Stencil 3D, stock | 0.720× → 0.741× ✓ | -2.8% | 0.695× → 0.692× ✓ | +0.5% |
| Needleman–Wunsch, stock | 0.731× → 0.591× ✓ | +23.8% | 0.811× → 0.653× ✓ | +24.1% |
| Needleman–Wunsch, large | 0.696× → 0.497× ✓ | +39.8% | 0.732× → 0.518× ✓ | +41.4% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.254× → 9.386× | -1.4% | 9.049× → 9.097× | -0.5% |
| Viterbi | 8.502× → 8.525× | -0.3% | 8.577× → 8.599× | -0.3% |
| AES | 8.500× → 8.416× | +1.0% | 9.935× → 9.577× | +3.7% |
| FFT Transpose | 6.494× → 6.417× | +1.2% | 6.386× → 6.343× | +0.7% |
| BFS Queue | 2.769× → 2.759× | +0.3% | 2.576× → 2.581× | -0.2% |
| GEMM Blocked | 2.367× → 2.343× | +1.0% | 2.257× → 2.285× | -1.2% |
| BFS Bulk | 2.321× → 2.322× | 0.0% | 2.233× → 2.229× | +0.2% |
| KMP | 1.744× → 1.741× | +0.2% | 1.667× → 1.652× | +0.9% |
| GEMM Cubic | 0.266× → 0.273× ✓ | -2.6% | 0.261× → 0.263× ✓ | -0.6% |

## Compiler evidence

The packed score and diagonal vectors are live across complete groups. Cranelift emits one vector-lane broadcast and removes six scalar carry and replay-conversion instructions. The small loop also loses one stack load, and the large loop gains one stack load per group. The original score, tie and recovery behavior stays exact.

All 628 focused tests, 41,760 independent direct cases, 102 linked recovery checks and 39 original and decoded output checks passed. Only the three Needleman–Wunsch executables changed. Selection was frozen before the holdout.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Checked integer row recurrence

Carry both scores as vectors between complete groups. The left carry uses the target's existing vector-lane broadcast. Read the scalar values for checked replay and for the tail. The exact integer prefix maximum, bounds, ties and output writes are preserved.

The reached score loops account for the following instructions. The counts exclude row setup, tail entry, traceback and publication.

| Size | Packed groups | Scalar tail cells | Previous → new reached instructions | Previous → new stack operands |
| --- | ---: | ---: | ---: | ---: |
| Small | 1,040 | 65 | 59,085 → 54,795 | 1,170 → 130 |
| Stock | 4,096 | 0 | 225,024 → 212,480 | 4,096 → 4,096 |
| Large | 16,448 | 257 | 895,645 → 862,235 | 514 → 16,962 |

The two matched alternate entry placements are separate checks. All changed workers matched the corresponding emitted score loop machine words at identical addresses within each pair.

| Size | Timing boundary | Primary speedup with 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | -6.0% (-9.1% to +1.0%) | +6.5% (+3.0% to +10.4%) | +27.7% (+19.1% to +31.1%) |
| Small | Compiled entry | 0.0% (-6.7% to +5.4%) | +9.7% (+7.7% to +14.0%) | +22.5% (+12.6% to +26.4%) |
| Stock | Complete call | +23.8% (+21.6% to +24.9%) | +23.3% (+20.5% to +25.5%) | +25.5% (+23.1% to +28.1%) |
| Stock | Compiled entry | +24.1% (+20.7% to +26.2%) | +23.9% (+21.7% to +26.2%) | +22.5% (+19.7% to +26.1%) |
| Large | Complete call | +39.8% (+37.8% to +40.7%) | +41.1% (+39.7% to +42.8%) | +42.0% (+38.5% to +43.8%) |
| Large | Compiled entry | +41.4% (+39.3% to +42.6%) | +41.7% (+40.8% to +43.8%) | +40.4% (+37.1% to +42.8%) |

All 628 focused release tests, 41,760 independent direct checks, 102 linked recovery checks, and exact original and decoded output checks for all 39 cases passed. Only the three Needleman–Wunsch executables changed. The public compiler change contains the lowering and its integration.

Retain vector-resident score carries. Stock and large improve at both boundaries in the primary comparison and both alternate placements. Both alternate placements also improve small at both boundaries. The small primary intervals include zero. The reached body removes six carry conversion or broadcast instructions and uses one vector lane broadcast. The large body adds one stack load per group and still improves at every measured placement.
