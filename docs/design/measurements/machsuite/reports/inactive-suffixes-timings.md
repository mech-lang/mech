# MachSuite timings for Mech `9c67a7f174`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `4aec4a6f63` and `9c67a7f174` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.242× → 1.246× | -0.3% | 7/30 | 1.292× → 1.299× | -0.5% | 6/30 |
| Frozen holdout | 3.561× → 3.305× | +7.7% | 1/9 | 3.621× → 3.310× | +9.4% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.799× → 2.698× | +3.7% | 2.230× → 2.710× | -17.7% |
| Stencil 2D, stock | 1.974× → 2.025× | -2.5% | 2.323× → 2.307× | +0.7% |
| MD Grid, small | 1.852× → 1.947× | -4.9% | 1.840× → 2.065× | -10.9% |
| SpMV CRS, stock | 1.796× → 1.845× | -2.7% | 1.353× → 1.235× | +9.5% |
| SpMV ELLPACK, small | 1.723× → 1.681× | +2.5% | 1.584× → 1.533× | +3.3% |
| SpMV CRS, small | 1.637× → 1.637× | 0.0% | 1.492× → 1.582× | -5.7% |
| MD KNN, small | 1.614× → 1.600× | +0.9% | 1.334× → 1.341× | -0.6% |
| Needleman–Wunsch, small | 1.514× → 1.558× | -2.8% | 1.672× → 1.659× | +0.7% |
| MD Grid, stock | 1.443× → 1.534× | -5.9% | 1.421× → 1.514× | -6.1% |
| Radix Sort, small | 1.450× → 1.475× | -1.7% | 1.476× → 1.457× | +1.3% |
| MD Grid, large | 1.461× → 1.429× | +2.2% | 1.505× → 1.366× | +10.2% |
| SpMV ELLPACK, large | 1.359× → 1.321× | +2.9% | 1.468× → 1.486× | -1.2% |
| Stencil 3D, large | 1.312× → 1.305× | +0.5% | 1.305× → 1.303× | +0.2% |
| Stencil 2D, large | 1.300× → 1.299× | 0.0% | 1.529× → 1.516× | +0.8% |
| Radix Sort, large | 1.303× → 1.293× | +0.7% | 1.330× → 1.326× | +0.4% |
| Backprop, small | 1.226× → 1.224× | +0.1% | 1.225× → 1.227× | -0.2% |
| Backprop, stock | 1.202× → 1.200× | +0.2% | 1.202× → 1.202× | 0.0% |
| Backprop, large | 1.192× → 1.193× | 0.0% | 1.192× → 1.191× | 0.0% |
| Radix Sort, stock | 1.184× → 1.177× | +0.6% | 1.224× → 1.220× | +0.3% |
| SpMV CRS, large | 1.094× → 1.143× | -4.3% | 1.497× → 1.476× | +1.4% |
| Merge Sort, small | 1.146× → 1.131× | +1.3% | 1.068× → 1.048× | +2.0% |
| Stencil 2D, small | 1.056× → 1.046× | +0.9% | 2.389× → 2.306× | +3.6% |
| MD KNN, stock | 1.036× → 1.017× | +1.9% | 1.054× → 1.048× | +0.5% |
| MD KNN, large | 0.916× → 0.913× ✓ | +0.3% | 0.883× → 0.881× ✓ | +0.2% |
| Stencil 3D, small | 0.843× → 0.865× ✓ | -2.6% | 1.158× → 1.184× | -2.2% |
| Merge Sort, stock | 0.826× → 0.827× ✓ | -0.1% | 0.806× → 0.807× ✓ | -0.2% |
| Needleman–Wunsch, stock | 0.795× → 0.797× ✓ | -0.2% | 0.877× → 0.889× ✓ | -1.4% |
| Merge Sort, large | 0.773× → 0.776× ✓ | -0.4% | 0.769× → 0.767× ✓ | +0.2% |
| Stencil 3D, stock | 0.725× → 0.730× ✓ | -0.7% | 0.676× → 0.686× ✓ | -1.5% |
| Needleman–Wunsch, large | 0.696× → 0.691× ✓ | +0.7% | 0.800× → 0.798× ✓ | +0.3% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.762× → 11.532× | +2.0% | 15.556× → 15.277× | +1.8% |
| FFT | 9.410× → 9.410× | 0.0% | 9.065× → 9.130× | -0.7% |
| Viterbi | 8.470× → 8.504× | -0.4% | 8.513× → 8.483× | +0.4% |
| FFT Transpose | 6.705× → 6.721× | -0.2% | 6.564× → 6.658× | -1.4% |
| BFS Queue | 3.519× → 2.687× | +31.0% | 3.423× → 2.591× | +32.1% |
| BFS Bulk | 2.823× → 2.513× | +12.3% | 2.991× → 2.223× | +34.5% |
| GEMM Blocked | 2.440× → 2.425× | +0.6% | 2.222× → 2.282× | -2.6% |
| KMP | 2.247× → 1.726× | +30.2% | 2.275× → 1.757× | +29.5% |
| GEMM Cubic | 0.269× → 0.269× ✓ | +0.1% | 0.263× → 0.262× ✓ | +0.3% |

## Compiler evidence

The compiler recognizes a checked count read shared by a group of consecutive cursor positions. Once a monotone test selects a branch that advances only the cursor, the branch can jump to the next group or the loop limit. The proof checks the common divisor, the incoming path, the unchanged carrier and owner state, and the private use of the increment. Independent claims on projected arrays can wait through a checked scalar read until a branch actually needs them.

Only MD Grid changed in the optimization set. The emitted shortcut and the fixture counts give 270 → 122, 640 → 320 and 2,160 → 1,017 outer visits. All 95, 256 and 801 active visits stay in order. Each original visit also had three retain and release pairs that are now absent. The small stack frame grew by 16 bytes. Stock and large frames were unchanged.

Large MD Grid compiled entry improved 1.505× → 1.366× C (+10.2%, paired 95% interval +0.75% to +19.5%). The small and stock entry estimates slowed by 10.9% and 6.1%. Both intervals cross zero. Across these three cases the complete-call ratio rose from 1.575× to 1.622× (−2.9%), and entry from 1.579× to 1.622× (−2.7%). The large gain was kept and the other sizes remain open. The 27 unchanged optimization programs used identical binaries.

At two separate matched entry offsets the large compiled entry improved by 4.4% and 3.0%, with the second interval including zero. Small entry moved by +5.8% and +10.3% and stock by +8.5% and +6.1%. The primary small and stock entry losses are sensitive to placement or run conditions. All 576 diagnostic observations were verified separately. None were substituted into the primary measurement.

The selection was frozen before the nine holdouts were built or timed. Three holdout programs changed. BFS Queue, BFS Bulk and KMP gained 31.0%, 12.3% and 30.2% on complete calls and 32.1%, 34.5% and 29.5% at entry. All six paired intervals exclude zero. The other six programs used identical binaries.

All 624 focused tests passed. Ten extra untimed admission checks ran from both source and decoded artifacts. Four valid forms were recognized, including a partial group and a different width. Six unsafe forms stayed on the original path. The 282 linked differential outcomes agreed on results, errors, owner counts, release and recovery. Both forms of all 39 measured programs matched the checked C outputs. All 3,744 primary triplets passed schedule, binary and output checks.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
