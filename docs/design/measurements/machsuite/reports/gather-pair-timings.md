# MachSuite timings for Mech `4b2568542d`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `d010195f68` and `4b2568542d` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.490× → 1.462× | +1.9% | 4/30 | 1.546× → 1.573× | -1.7% | 3/30 |
| Frozen holdout | 3.549× → 3.554× | -0.1% | 1/9 | 3.531× → 3.519× | +0.3% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.454× → 2.440× | +0.5% | 2.700× → 2.733× | -1.2% |
| MD Grid, small | 2.130× → 2.164× | -1.6% | 2.025× → 2.034× | -0.4% |
| Radix Sort, small | 2.036× → 2.042× | -0.3% | 2.029× → 2.027× | +0.1% |
| Merge Sort, small | 1.976× → 2.003× | -1.4% | 1.939× → 1.927× | +0.6% |
| MD KNN, small | 1.854× → 1.854× | 0.0% | 1.723× → 1.646× | +4.7% |
| Radix Sort, large | 1.844× → 1.851× | -0.4% | 1.867× → 1.867× | 0.0% |
| SpMV CRS, stock | 1.698× → 1.815× | -6.5% | 1.363× → 1.412× | -3.5% |
| MD Grid, stock | 1.722× → 1.747× | -1.5% | 1.670× → 1.684× | -0.8% |
| Radix Sort, stock | 1.726× → 1.728× | -0.1% | 1.811× → 1.785× | +1.5% |
| SpMV CRS, small | 1.676× → 1.725× | -2.8% | 1.539× → 1.616× | -4.8% |
| Backprop, small | 1.647× → 1.650× | -0.2% | 1.643× → 1.647× | -0.2% |
| Backprop, stock | 1.638× → 1.639× | 0.0% | 1.642× → 1.640× | +0.1% |
| Backprop, large | 1.631× → 1.633× | -0.1% | 1.631× → 1.632× | -0.1% |
| Merge Sort, stock | 1.632× → 1.626× | +0.4% | 1.579× → 1.584× | -0.3% |
| SpMV ELLPACK, small | 1.757× → 1.600× | +9.8% | 1.633× → 1.550× | +5.4% |
| MD Grid, large | 1.581× → 1.585× | -0.3% | 1.597× → 1.594× | +0.1% |
| Merge Sort, large | 1.507× → 1.507× | 0.0% | 1.498× → 1.498× | 0.0% |
| SpMV ELLPACK, stock | 1.578× → 1.491× | +5.8% | 1.510× → 1.980× | -23.7% |
| Stencil 2D, large | 1.405× → 1.415× | -0.7% | 1.615× → 1.612× | +0.1% |
| Needleman–Wunsch, small | 1.379× → 1.386× | -0.5% | 1.694× → 1.707× | -0.7% |
| MD KNN, large | 1.364× → 1.349× | +1.1% | 1.318× → 1.321× | -0.2% |
| MD KNN, stock | 1.307× → 1.333× | -2.0% | 1.468× → 1.485× | -1.2% |
| SpMV ELLPACK, large | 2.170× → 1.308× | +66.0% | 1.819× → 2.084× | -12.7% |
| Stencil 3D, large | 1.324× → 1.300× | +1.9% | 1.311× → 1.311× | 0.0% |
| SpMV CRS, large | 1.427× → 1.281× | +11.4% | 1.493× → 1.620× | -7.8% |
| Stencil 2D, small | 1.079× → 1.138× | -5.2% | 2.616× → 2.527× | +3.5% |
| Stencil 3D, small | 0.881× → 0.881× ✓ | 0.0% | 1.216× → 1.270× | -4.2% |
| Needleman–Wunsch, stock | 0.800× → 0.804× ✓ | -0.5% | 0.900× → 0.898× ✓ | +0.2% |
| Stencil 3D, stock | 0.719× → 0.720× ✓ | -0.2% | 0.672× → 0.677× ✓ | -0.7% |
| Needleman–Wunsch, large | 0.697× → 0.700× ✓ | -0.5% | 0.724× → 0.731× ✓ | -1.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.288× → 9.170× | +1.3% | 9.239× → 9.368× | -1.4% |
| Viterbi | 8.658× → 8.666× | -0.1% | 8.635× → 8.641× | -0.1% |
| AES | 8.389× → 8.333× | +0.7% | 9.712× → 9.783× | -0.7% |
| FFT Transpose | 6.716× → 6.887× | -2.5% | 6.640× → 6.620× | +0.3% |
| BFS Queue | 3.709× → 3.705× | +0.1% | 3.762× → 3.690× | +1.9% |
| BFS Bulk | 2.991× → 3.005× | -0.4% | 2.734× → 2.681× | +2.0% |
| GEMM Blocked | 2.935× → 2.931× | +0.1% | 2.738× → 2.738× | 0.0% |
| KMP | 2.256× → 2.256× | 0.0% | 2.258× → 2.232× | +1.2% |
| GEMM Cubic | 0.268× → 0.269× ✓ | -0.4% | 0.261× → 0.261× ✓ | -0.1% |

## Compiler evidence

Fixed-width segments read two successive 64-bit keys in one paired load on little-endian AArch64. Each scalar gather retains its bounds check, multiplication, and ordered addition. The private result is discarded on a failed check. No input scan or wider alignment is needed. A prior experiment with a separate SIMD scan and its negative results are saved in gather-span-trial.md and gather-span-evidence.tar.gz.

Every ten-term row went from 79 to 74 instructions. Five paired loads replace ten single loads. All ten checks and twenty floating arithmetic instructions remain. The leaf shrank by 20 bytes. Across two sample periods, 95.1–99.0% of Mech execution samples hit the row body. The profiled code matched the exact timed instructions in both executables. The profiler linked the large leaf at a different address. Both timed versions shared the same root and leaf addresses within each comparison.

The three changed cases had a matched complete-call geometric mean of 1.819× → 1.461× (+24.5%) and entry of 1.649× → 1.856× (−11.1%). Small and large complete calls and small entry had positive lower speedup bounds. Stock entry lost 23.7%. Large entry lost 12.7% with an interval crossing zero. The other 27 optimization and nine holdout cases had identical binaries across revisions.

The same objects were relinked at two diagnostic offsets, 0x2e00 and 0x2e80. The large complete-call gain of 66.0% measured −0.7% and +3.9% there. Stock entry changed from a loss to +27.0% and +0.5%, while stock complete changed to −20.5% and −35.0%. The two offsets also gave −1.5% and −6.7% on small complete and 0.0% and +3.8% on small entry. Large entry measured −3.7% and +10.8%. Placement sensitivity prevents interpreting the primary effect as a dependable speedup. The primary schedule is preserved and all additional observations are separate in the evidence package. Stock and large entry remain recovery targets.

All 39 cases matched expected outputs in original and decoded form. All 374 compiler tests passed along with 1,734 linked boundary, failure and recovery comparisons. The audit checked every order and median from 3,744 scheduled triplets. Selection used only the 30 optimization cases and was frozen before holdout qualification.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
