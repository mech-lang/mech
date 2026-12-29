# MachSuite timings for Mech `84e788fe10`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `7f58cc610b` and `84e788fe10` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.363× → 1.383× | -1.5% | 5/30 | 1.458× → 1.446× | +0.8% | 5/30 |
| Frozen holdout | 3.640× → 3.618× | +0.6% | 1/9 | 3.689× → 3.674× | +0.4% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.582× → 2.817× | -43.8% | 2.786× → 1.854× | +50.3% |
| Stencil 2D, stock | 2.210× → 2.276× | -2.9% | 2.714× → 2.738× | -0.9% |
| MD Grid, small | 2.322× → 2.147× | +8.2% | 2.058× → 2.031× | +1.4% |
| Radix Sort, small | 2.016× → 2.012× | +0.2% | 2.005× → 2.017× | -0.6% |
| Radix Sort, large | 1.826× → 1.828× | -0.1% | 1.855× → 1.867× | -0.6% |
| SpMV CRS, stock | 1.750× → 1.792× | -2.3% | 1.390× → 1.530× | -9.2% |
| MD Grid, stock | 1.735× → 1.752× | -1.0% | 1.666× → 1.748× | -4.7% |
| MD KNN, small | 1.761× → 1.704× | +3.3% | 1.576× → 1.584× | -0.5% |
| Radix Sort, stock | 1.700× → 1.691× | +0.5% | 1.782× → 1.765× | +1.0% |
| MD Grid, large | 1.618× → 1.672× | -3.2% | 1.646× → 1.598× | +3.0% |
| Backprop, small | 1.651× → 1.658× | -0.4% | 1.647× → 1.651× | -0.2% |
| Backprop, stock | 1.643× → 1.641× | +0.1% | 1.643× → 1.644× | 0.0% |
| Backprop, large | 1.634× → 1.635× | 0.0% | 1.635× → 1.636× | -0.1% |
| SpMV CRS, small | 1.546× → 1.591× | -2.8% | 1.501× → 1.518× | -1.2% |
| SpMV ELLPACK, small | 1.514× → 1.473× | +2.8% | 1.642× → 1.589× | +3.3% |
| SpMV ELLPACK, large | 1.351× → 1.467× | -7.9% | 1.474× → 1.415× | +4.1% |
| Stencil 2D, large | 1.384× → 1.390× | -0.4% | 1.600× → 1.600× | 0.0% |
| Needleman–Wunsch, small | 1.401× → 1.373× | +2.0% | 1.778× → 1.769× | +0.5% |
| Stencil 3D, large | 1.316× → 1.321× | -0.4% | 1.287× → 1.296× | -0.7% |
| SpMV CRS, large | 1.594× → 1.288× | +23.8% | 1.583× → 1.639× | -3.4% |
| MD KNN, large | 1.236× → 1.208× | +2.3% | 1.126× → 1.126× | 0.0% |
| MD KNN, stock | 1.185× → 1.183× | +0.2% | 1.384× → 1.381× | +0.2% |
| Merge Sort, small | 1.185× → 1.164× | +1.8% | 1.092× → 1.080× | +1.1% |
| Stencil 2D, small | 1.028× → 1.056× | -2.7% | 2.470× → 2.675× | -7.7% |
| Stencil 3D, small | 0.948× → 0.948× | 0.0% | 1.211× → 1.237× | -2.1% |
| Merge Sort, stock | 0.829× → 0.840× ✓ | -1.4% | 0.821× → 0.816× ✓ | +0.7% |
| Needleman–Wunsch, stock | 0.788× → 0.785× ✓ | +0.4% | 0.890× → 0.893× ✓ | -0.3% |
| Merge Sort, large | 0.775× → 0.780× ✓ | -0.7% | 0.771× → 0.767× ✓ | +0.5% |
| Stencil 3D, stock | 0.718× → 0.742× ✓ | -3.2% | 0.678× → 0.678× ✓ | 0.0% |
| Needleman–Wunsch, large | 0.706× → 0.702× ✓ | +0.6% | 0.727× → 0.722× ✓ | +0.6% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 10.791× → 10.722× | +0.6% | 15.223× → 15.000× | +1.5% |
| FFT | 9.343× → 9.368× | -0.3% | 9.055× → 9.072× | -0.2% |
| Viterbi | 8.593× → 8.576× | +0.2% | 8.557× → 8.537× | +0.2% |
| FFT Transpose | 6.536× → 6.483× | +0.8% | 6.483× → 6.447× | +0.6% |
| BFS Queue | 3.692× → 3.692× | 0.0% | 3.587× → 3.653× | -1.8% |
| BFS Bulk | 2.995× → 2.987× | +0.3% | 2.759× → 2.689× | +2.6% |
| GEMM Blocked | 2.891× → 2.885× | +0.2% | 2.801× → 2.800× | 0.0% |
| KMP | 2.229× → 2.180× | +2.3% | 2.210× → 2.214× | -0.2% |
| GEMM Cubic | 0.278× → 0.274× ✓ | +1.4% | 0.270× → 0.268× ✓ | +0.8% |

## Compiler evidence

The AArch64 fixed-width indirect reduction pairs adjacent F64 products and feeds their lanes to the original ordered scalar accumulation. All ten bounds checks remain. Paired weight loads reduce row load instructions from 25 to 18. The five packed multiplies also require packing and extraction, raising total loop instructions from 70 to 73. No stack access or FMA appears in that loop. In the sampling runs the row body accounts for 95.3–99.2% of samples.

ELLPACK across the three sizes moved from 1.889× to 1.610× C on compiled entry (+17.4%) and from 1.479× to 1.826× on complete calls (−19.0%). Stock entry recovered from 2.786× to 1.854× (+50.3%). Stock complete regressed from 1.582× to 2.817× (−43.8%). Large entry gained 4.1% and complete lost 7.9%. Both small results were inconclusive. The change is retained for the supported entry gain. The complete regressions remain open.

The two diagnostic placements yielded stock entry effects of +36.6% and +4.0%, with the latter inconclusive. Stock complete effects were +7.8% and −32.5%, large entry −13.2% and −31.0%, and large complete −0.4% and +18.1%. The main comparison and diagnostic offsets were kept separate. Parent and candidate numerical helper positions matched within each pair. This limits any conclusion that the gain or loss is independent of layout.

All 378 focused tests and 1,734 linked sparse comparisons passed, including checked failure and allocation denial. All 3,744 matched triplets were verified. Only the three ELLPACK optimization programs changed. Small Stencil 3D kept a complete-call point ratio of 0.948× with identical executables. Its new upper bound of 1.015× leaves it outside the strict count. Selection preceded all holdout qualification and timing.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
