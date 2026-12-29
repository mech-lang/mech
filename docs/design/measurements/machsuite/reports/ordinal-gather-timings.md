# MachSuite timings for Mech `2c07edc22f`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `44ba6586bd` and `2c07edc22f` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.759× → 1.757× | +0.1% | 1/30 | 1.868× → 1.872× | -0.2% | 1/30 |
| Frozen holdout | 3.476× → 3.477× | 0.0% | 1/9 | 3.504× → 3.524× | -0.6% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 2.807× → 2.839× | -1.1% | 2.766× → 2.749× | +0.6% |
| Stencil 2D, stock | 2.851× → 2.838× | +0.5% | 3.488× → 3.496× | -0.2% |
| Needleman–Wunsch, small | 2.405× → 2.391× | +0.6% | 3.304× → 3.282× | +0.7% |
| Radix Sort, small | 2.351× → 2.301× | +2.2% | 2.321× → 2.307× | +0.6% |
| Radix Sort, large | 2.128× → 2.133× | -0.2% | 2.135× → 2.144× | -0.4% |
| SpMV ELLPACK, stock | 1.982× → 2.114× | -6.2% | 1.940× → 1.990× | -2.5% |
| MD Grid, stock | 2.066× → 2.105× | -1.8% | 2.026× → 2.173× | -6.8% |
| Stencil 2D, large | 2.094× → 2.099× | -0.3% | 2.429× → 2.475× | -1.8% |
| Merge Sort, small | 1.973× → 1.997× | -1.2% | 1.907× → 1.947× | -2.1% |
| MD Grid, large | 1.976× → 1.971× | +0.2% | 1.953× → 1.939× | +0.7% |
| Radix Sort, stock | 1.980× → 1.954× | +1.3% | 2.025× → 2.044× | -1.0% |
| Needleman–Wunsch, stock | 1.917× → 1.924× | -0.4% | 2.160× → 2.158× | +0.1% |
| Needleman–Wunsch, large | 1.908× → 1.923× | -0.7% | 1.984× → 1.986× | -0.1% |
| Stencil 3D, large | 1.874× → 1.872× | +0.1% | 1.919× → 1.863× | +3.0% |
| MD KNN, small | 1.936× → 1.834× | +5.5% | 1.703× → 1.696× | +0.5% |
| SpMV ELLPACK, small | 1.697× → 1.819× | -6.7% | 1.722× → 1.759× | -2.1% |
| SpMV CRS, stock | 1.745× → 1.762× | -1.0% | 1.418× → 1.398× | +1.5% |
| Backprop, small | 1.640× → 1.650× | -0.6% | 1.672× → 1.672× | 0.0% |
| Backprop, large | 1.634× → 1.634× | 0.0% | 1.633× → 1.630× | +0.2% |
| Backprop, stock | 1.652× → 1.633× | +1.1% | 1.645× → 1.666× | -1.3% |
| SpMV CRS, small | 1.616× → 1.631× | -0.9% | 1.633× → 1.614× | +1.2% |
| Merge Sort, stock | 1.627× → 1.622× | +0.3% | 1.585× → 1.582× | +0.2% |
| SpMV ELLPACK, large | 1.582× → 1.582× | 0.0% | 1.609× → 1.584× | +1.5% |
| Merge Sort, large | 1.503× → 1.504× | -0.1% | 1.490× → 1.488× | +0.1% |
| MD KNN, large | 1.449× → 1.416× | +2.4% | 1.408× → 1.358× | +3.7% |
| MD KNN, stock | 1.356× → 1.346× | +0.7% | 1.506× → 1.500× | +0.4% |
| SpMV CRS, large | 1.354× → 1.278× | +5.9% | 1.543× → 1.586× | -2.7% |
| Stencil 2D, small | 1.208× → 1.169× | +3.3% | 2.815× → 2.789× | +1.0% |
| Stencil 3D, small | 1.069× → 1.046× | +2.2% | 1.461× → 1.474× | -0.9% |
| Stencil 3D, stock | 0.965× → 0.963× ✓ | +0.2% | 0.944× → 0.946× ✓ | -0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.175× → 9.228× | -0.6% | 9.357× → 9.350× | +0.1% |
| Viterbi | 8.434× → 8.422× | +0.1% | 8.506× → 8.503× | 0.0% |
| AES | 7.734× → 7.786× | -0.7% | 9.791× → 9.828× | -0.4% |
| FFT Transpose | 6.559× → 6.500× | +0.9% | 6.407× → 6.423× | -0.3% |
| BFS Queue | 3.620× → 3.648× | -0.8% | 3.504× → 3.594× | -2.5% |
| GEMM Blocked | 2.926× → 2.912× | +0.5% | 2.781× → 2.803× | -0.8% |
| BFS Bulk | 2.947× → 2.912× | +1.2% | 2.730× → 2.739× | -0.3% |
| KMP | 2.178× → 2.203× | -1.1% | 2.226× → 2.230× | -0.2% |
| GEMM Cubic | 0.277× → 0.277× ✓ | +0.2% | 0.269× → 0.272× ✓ | -0.9% |

## Compiler evidence

Commit 2c07edc22f uses the shortest fixed source extent across arrays read through the same key. The compact compiler still checks every initialized span before entry, checks every key, and recovers from unchanged source state on an invalid key. Dynamic inputs keep the runtime minimum. It also converts the one-based cursor once and loads invariant floating data directly into floating registers.

The timed entry and complete-call binaries match the audited inner-loop bytes. The continuing neighbor loop falls from 32 to 30 instructions with the same floating operation counts. Strict Clang uses 28. All three sizes eliminate the bound reload from the stack and the per-term index correction. This removes 3,040, 8,192 and 25,632 inner-loop instructions respectively. The stack frame shrinks from 672 to 624 bytes.

Only the three MD KNN optimization cases changed. Small complete calls improved 5.5% (95% paired interval +0.8% to +9.1%). Large compiled entry improved 3.7% (+2.0% to +5.8%). All six estimates favor the change, but stock entry improved only 0.4% (−2.6% to +2.1%). The earlier stock regression remains unresolved. The other 27 optimization cases and all nine holdout cases have unchanged binaries.

All 365 focused tests passed. The synthetic suite compared 6,400 outcomes in five source variants, including unequal lengths, mixed contiguous and indexed reads and an ineligible address computation. All 336 linked MD KNN probes matched for original and decoded artifacts across three sizes. The prior wider managed work-counter discrepancy remains open.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.

Selection was recorded before holdout qualification. The audit checked both artifact forms, raw schedules, binary digests, all point estimates and matched placement for the six changed case and boundary pairs.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
