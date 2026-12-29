# MachSuite timings for Mech `4fc47b3ecd`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `15c40902f2` and `4fc47b3ecd` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.429× → 1.422× | +0.5% | 4/30 | 1.501× → 1.497× | +0.2% | 3/30 |
| Frozen holdout | 3.509× → 3.491× | +0.5% | 1/9 | 3.506× → 3.510× | -0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.284× → 2.358× | -3.1% | 2.750× → 2.792× | -1.5% |
| MD Grid, small | 2.070× → 2.134× | -3.0% | 2.053× → 2.087× | -1.6% |
| SpMV ELLPACK, large | 2.064× → 2.070× | -0.3% | 1.503× → 1.455× | +3.3% |
| Radix Sort, small | 2.018× → 2.037× | -0.9% | 2.015× → 2.038× | -1.1% |
| Radix Sort, large | 1.839× → 1.835× | +0.2% | 1.856× → 1.859× | -0.2% |
| MD KNN, small | 1.797× → 1.826× | -1.6% | 1.539× → 1.569× | -2.0% |
| MD Grid, stock | 1.704× → 1.732× | -1.6% | 1.643× → 1.685× | -2.5% |
| SpMV CRS, stock | 1.598× → 1.721× | -7.2% | 1.317× → 1.384× | -4.9% |
| Radix Sort, stock | 1.707× → 1.694× | +0.8% | 1.778× → 1.783× | -0.3% |
| MD Grid, large | 1.687× → 1.671× | +1.0% | 1.597× → 1.613× | -1.0% |
| Backprop, small | 1.651× → 1.651× | 0.0% | 1.646× → 1.649× | -0.2% |
| Backprop, stock | 1.642× → 1.640× | +0.1% | 1.646× → 1.646× | 0.0% |
| Backprop, large | 1.634× → 1.636× | -0.1% | 1.635× → 1.634× | +0.1% |
| SpMV ELLPACK, small | 1.676× → 1.609× | +4.2% | 1.484× → 1.485× | -0.1% |
| SpMV ELLPACK, stock | 1.673× → 1.597× | +4.8% | 3.010× → 2.654× | +13.4% |
| SpMV CRS, small | 1.651× → 1.546× | +6.8% | 1.465× → 1.500× | -2.4% |
| Merge Sort, small | 1.536× → 1.506× | +2.0% | 1.458× → 1.374× | +6.1% |
| Stencil 2D, large | 1.424× → 1.377× | +3.4% | 1.601× → 1.597× | +0.3% |
| Needleman–Wunsch, small | 1.402× → 1.372× | +2.2% | 1.742× → 1.773× | -1.7% |
| Stencil 3D, large | 1.321× → 1.296× | +2.0% | 1.310× → 1.299× | +0.8% |
| SpMV CRS, large | 1.266× → 1.251× | +1.2% | 1.547× → 1.527× | +1.3% |
| MD KNN, large | 1.220× → 1.221× | -0.1% | 1.131× → 1.129× | +0.2% |
| Merge Sort, stock | 1.228× → 1.180× | +4.1% | 1.220× → 1.174× | +3.9% |
| Merge Sort, large | 1.183× → 1.161× | +1.9% | 1.179× → 1.155× | +2.0% |
| MD KNN, stock | 1.162× → 1.157× | +0.4% | 1.370× → 1.334× | +2.7% |
| Stencil 2D, small | 1.098× → 1.079× | +1.8% | 2.314× → 2.419× | -4.3% |
| Stencil 3D, small | 0.894× → 0.939× ✓ | -4.8% | 1.211× → 1.224× | -1.1% |
| Needleman–Wunsch, stock | 0.799× → 0.797× ✓ | +0.3% | 0.887× → 0.893× ✓ | -0.6% |
| Stencil 3D, stock | 0.729× → 0.726× ✓ | +0.4% | 0.671× → 0.673× ✓ | -0.2% |
| Needleman–Wunsch, large | 0.705× → 0.699× ✓ | +0.9% | 0.728× → 0.729× ✓ | -0.1% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.221× → 9.149× | +0.8% | 9.422× → 9.528× | -1.1% |
| Viterbi | 8.613× → 8.612× | 0.0% | 8.686× → 8.689× | 0.0% |
| AES | 8.361× → 8.361× | 0.0% | 9.616× → 9.547× | +0.7% |
| FFT Transpose | 6.478× → 6.529× | -0.8% | 6.466× → 6.450× | +0.3% |
| BFS Queue | 3.644× → 3.639× | +0.1% | 3.540× → 3.572× | -0.9% |
| BFS Bulk | 2.987× → 2.978× | +0.3% | 2.708× → 2.730× | -0.8% |
| GEMM Blocked | 2.936× → 2.899× | +1.3% | 2.771× → 2.755× | +0.6% |
| KMP | 2.174× → 2.140× | +1.6% | 2.251× → 2.234× | +0.8% |
| GEMM Cubic | 0.270× → 0.266× ✓ | +1.5% | 0.263× → 0.264× ✓ | -0.3% |

## Compiler evidence

When both adjacent runs contain one cell, reflection leaves that pair intact. After the first comparison both selection cursors point to the remaining value. The compiler writes the original pair to scratch and the ordered pair to the result with one paired load and two paired stores. It still uses the source comparison, including its tie rule.

The 13-instruction paired loop covers 255, 1,023 and 4,095 eligible pairs after the initial borrowed group. The objects, timed linkages and sampled linkages matched for that loop and the ordinary wider-span loop. The new paired loop accounted for 0.9–2.1% of execution samples. Wider selections still took 79.7–85.5%. Code grew 68 bytes to 5,640 bytes. The frame stayed at 400 bytes.

The three changed cases improved from 1.307× to 1.273× C (+2.7%) on complete calls and from 1.280× to 1.231× (+4.0%) on compiled entry. All six speedup intervals favored the change. The small complete-call lower bound was just above zero before rounding. All 27 other optimization cases and nine holdouts were byte-identical to the parent at both boundaries. Selection preceded holdout qualification.

All 377 focused tests passed, including a native check for partial final pairs with sentinel cells. The 16,320 direct comparisons and 48 linked recovery checks agreed on the original and decoded programs. All 3,744 scheduled triplets and both input sets passed verification.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
