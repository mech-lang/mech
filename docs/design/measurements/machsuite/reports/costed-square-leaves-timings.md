# MachSuite timings for Mech `3c59716bdd`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `2ea9ea2783` and `3c59716bdd` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.170× → 1.180× | -0.9% | 8/30 | 1.234× → 1.236× | -0.2% | 7/30 |
| Frozen holdout | 3.293× → 3.277× | +0.5% | 1/9 | 3.282× → 3.280× | +0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.050× → 1.994× | +2.8% | 2.500× → 2.417× | +3.4% |
| SpMV ELLPACK, stock | 1.863× → 1.957× | -4.8% | 2.470× → 2.807× | -12.0% |
| MD Grid, small | 1.717× → 1.924× | -10.7% | 1.573× → 1.571× | +0.2% |
| SpMV CRS, stock | 1.725× → 1.842× | -6.4% | 1.211× → 1.211× | 0.0% |
| SpMV ELLPACK, small | 1.572× → 1.543× | +1.9% | 1.572× → 1.607× | -2.2% |
| Needleman–Wunsch, small | 1.564× → 1.526× | +2.5% | 1.735× → 1.695× | +2.4% |
| SpMV CRS, small | 1.501× → 1.501× | 0.0% | 1.527× → 1.563× | -2.3% |
| MD KNN, small | 1.383× → 1.447× | -4.4% | 1.231× → 1.246× | -1.2% |
| Radix Sort, small | 1.449× → 1.444× | +0.3% | 1.449× → 1.449× | 0.0% |
| MD Grid, stock | 1.233× → 1.357× | -9.1% | 1.162× → 1.155× | +0.6% |
| Stencil 2D, large | 1.326× → 1.352× | -1.9% | 1.522× → 1.552× | -1.9% |
| SpMV ELLPACK, large | 1.314× → 1.330× | -1.2% | 1.437× → 1.385× | +3.7% |
| Stencil 3D, large | 1.314× → 1.306× | +0.6% | 1.303× → 1.305× | -0.1% |
| Radix Sort, large | 1.287× → 1.285× | +0.1% | 1.332× → 1.328× | +0.3% |
| Radix Sort, stock | 1.170× → 1.196× | -2.2% | 1.213× → 1.214× | -0.1% |
| MD Grid, large | 1.240× → 1.185× | +4.6% | 1.197× → 1.220× | -1.9% |
| Merge Sort, small | 1.156× → 1.147× | +0.8% | 1.072× → 1.069× | +0.3% |
| SpMV CRS, large | 1.177× → 1.131× | +4.1% | 1.458× → 1.444× | +1.0% |
| Backprop, small | 1.063× → 1.055× | +0.8% | 1.057× → 1.049× | +0.8% |
| Stencil 2D, small | 1.038× → 1.028× | +0.9% | 2.389× → 2.361× | +1.2% |
| Backprop, stock | 1.032× → 1.026× | +0.6% | 1.036× → 1.027× | +0.9% |
| Backprop, large | 1.029× → 1.026× | +0.2% | 1.029× → 1.023× | +0.6% |
| MD KNN, stock | 0.892× → 0.883× ✓ | +1.1% | 0.932× → 0.938× ✓ | -0.6% |
| Stencil 3D, small | 0.857× → 0.857× ✓ | 0.0% | 1.128× → 1.103× | +2.3% |
| MD KNN, large | 0.827× → 0.843× ✓ | -2.0% | 0.740× → 0.728× ✓ | +1.6% |
| Merge Sort, stock | 0.819× → 0.827× ✓ | -1.0% | 0.804× → 0.807× ✓ | -0.3% |
| Merge Sort, large | 0.777× → 0.778× ✓ | -0.1% | 0.771× → 0.767× ✓ | +0.5% |
| Needleman–Wunsch, stock | 0.775× → 0.778× ✓ | -0.3% | 0.883× → 0.876× ✓ | +0.8% |
| Stencil 3D, stock | 0.726× → 0.740× ✓ | -1.9% | 0.673× → 0.693× ✓ | -2.9% |
| Needleman–Wunsch, large | 0.693× → 0.692× ✓ | +0.2% | 0.806× → 0.806× ✓ | 0.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.916× → 11.685× | +2.0% | 14.272× → 14.023× | +1.8% |
| FFT | 9.351× → 9.291× | +0.6% | 9.217× → 9.207× | +0.1% |
| Viterbi | 8.501× → 8.495× | +0.1% | 8.500× → 8.478× | +0.3% |
| FFT Transpose | 6.677× → 6.762× | -1.3% | 6.593× → 6.492× | +1.6% |
| BFS Queue | 2.799× → 2.757× | +1.5% | 2.581× → 2.656× | -2.8% |
| GEMM Blocked | 2.385× → 2.370× | +0.6% | 2.306× → 2.302× | +0.2% |
| BFS Bulk | 2.348× → 2.322× | +1.1% | 2.200× → 2.182× | +0.8% |
| KMP | 1.743× → 1.711× | +1.8% | 1.747× → 1.768× | -1.2% |
| GEMM Cubic | 0.263× → 0.269× ✓ | -2.0% | 0.262× → 0.262× ✓ | -0.1% |

## Compiler evidence

The compiler selects separate functions using complete four-cell groups and the estimated cost of passing immutable bindings. The smaller Backprop map keeps its running ordered sum in a register, removing 624 reached stack accesses and 1,456 instructions per example. Machine words in the larger map’s established loop are identical.

Five primary Backprop boundaries improve with positive paired 95% intervals. The alternate large compiled-entry test confirms +1.5% at offset 0x2e00. The large complete call and the other alternate intervals include zero. No Backprop case reaches strict parity.

All 27 other optimization executables and all nine holdouts are byte-identical within their respective comparisons. All 628 focused tests, 7,614 direct checks, 114 replay and 114 publication checks passed, plus exact C-output verification of all 39 original and decoded artifacts. The selection preceded holdout qualification and timing.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Cost-based separate square maps

Compare complete four-cell groups with estimated setup and two transfers per binding word. The smaller eligible rectangular map gets its own register allocation and the existing completed-sum check. The larger published group loop stays byte-identical. Both paths preserve exact values and checked recovery.

| Size | Group-loop instructions per example | Stack accesses per example | Root code bytes |
| --- | ---: | ---: | ---: |
| Small | 6,240 → 4,784 | 624 → 0 | 70,132 → 67,868 |
| Stock | 6,240 → 4,784 | 624 → 0 | 70,132 → 67,868 |
| Large | 6,240 → 4,784 | 624 → 0 | 70,132 → 67,868 |

All six changed primary placements and the two alternate entry positions per changed size and boundary were audited against the corresponding emitted loop bytes. Alternate results use separate observations.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | +0.8% (+0.1% to +2.1%) | +2.2% (-0.6% to +3.6%) | -1.9% (-3.1% to +0.6%) |
| Small | Compiled entry | +0.8% (+0.2% to +1.4%) | +0.2% (-2.4% to +2.9%) | -0.3% (-2.2% to +3.0%) |
| Stock | Complete call | +0.6% (+0.2% to +0.9%) | +1.1% (-0.2% to +2.6%) | -0.3% (-1.5% to +1.1%) |
| Stock | Compiled entry | +0.9% (+0.5% to +1.2%) | +0.2% (-0.7% to +1.7%) | +0.6% (-0.7% to +2.0%) |
| Large | Complete call | +0.2% (0.0% to +0.4%) | +0.5% (-0.2% to +1.5%) | +0.5% (-0.2% to +0.9%) |
| Large | Compiled entry | +0.6% (+0.4% to +0.7%) | +1.5% (+0.5% to +2.0%) | 0.0% (-0.4% to +0.7%) |

Warm stock profiles matched the timed update loop words at both periods. Sample shares are provided for each process.

| Period | Previous update | New update | Previous sum stack operands | New sum stack operands |
| ---: | ---: | ---: | ---: | ---: |
| 173 | 9.0% | 6.8% | 4.9% | 0.0% |
| 277 | 7.8% | 6.4% | 3.4% | 0.0% |

The root frame drops from 4,832 to 4,224 bytes. The new map has a separate callee frame.
