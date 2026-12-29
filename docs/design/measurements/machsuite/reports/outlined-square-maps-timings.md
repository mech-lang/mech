# MachSuite timings for Mech `62d189e6a5`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `ba8e89e32c` and `62d189e6a5` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.180× → 1.187× | -0.6% | 8/30 | 1.234× → 1.230× | +0.3% | 7/30 |
| Frozen holdout | 3.163× → 3.162× | 0.0% | 1/9 | 3.150× → 3.150× | 0.0% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 1.982× → 1.976× | +0.3% | 2.378× → 2.345× | +1.4% |
| SpMV ELLPACK, stock | 1.828× → 1.957× | -6.6% | 2.434× → 2.142× | +13.7% |
| MD Grid, small | 1.673× → 1.828× | -8.5% | 1.571× → 1.557× | +0.9% |
| SpMV CRS, stock | 1.805× → 1.788× | +0.9% | 1.202× → 1.212× | -0.8% |
| SpMV CRS, small | 1.640× → 1.687× | -2.8% | 1.483× → 1.536× | -3.5% |
| SpMV ELLPACK, small | 1.608× → 1.607× | 0.0% | 1.466× → 1.552× | -5.5% |
| Needleman–Wunsch, small | 1.470× → 1.508× | -2.5% | 1.700× → 1.715× | -0.9% |
| MD KNN, small | 1.434× → 1.463× | -2.0% | 1.281× → 1.258× | +1.8% |
| Radix Sort, small | 1.476× → 1.456× | +1.4% | 1.457× → 1.447× | +0.7% |
| MD Grid, stock | 1.397× → 1.424× | -1.9% | 1.301× → 1.145× | +13.7% |
| SpMV ELLPACK, large | 1.322× → 1.355× | -2.4% | 1.390× → 1.366× | +1.7% |
| Stencil 2D, large | 1.315× → 1.310× | +0.4% | 1.524× → 1.537× | -0.8% |
| Stencil 3D, large | 1.294× → 1.299× | -0.3% | 1.307× → 1.302× | +0.3% |
| Radix Sort, large | 1.288× → 1.287× | 0.0% | 1.314× → 1.321× | -0.5% |
| Radix Sort, stock | 1.187× → 1.189× | -0.1% | 1.224× → 1.219× | +0.4% |
| Merge Sort, small | 1.184× → 1.184× | 0.0% | 1.082× → 1.100× | -1.6% |
| MD Grid, large | 1.159× → 1.166× | -0.6% | 1.111× → 1.230× | -9.7% |
| SpMV CRS, large | 1.150× → 1.126× | +2.2% | 1.500× → 1.458× | +2.9% |
| Stencil 2D, small | 1.078× → 1.098× | -1.8% | 2.306× → 2.417× | -4.6% |
| Backprop, small | 1.095× → 1.068× | +2.6% | 1.067× → 1.067× | 0.0% |
| Backprop, stock | 1.046× → 1.038× | +0.7% | 1.045× → 1.034× | +1.1% |
| Backprop, large | 1.043× → 1.033× | +1.0% | 1.043× → 1.036× | +0.7% |
| MD KNN, stock | 0.912× → 0.909× ✓ | +0.3% | 0.977× → 0.945× ✓ | +3.4% |
| Merge Sort, stock | 0.848× → 0.849× ✓ | -0.1% | 0.826× → 0.824× ✓ | +0.2% |
| MD KNN, large | 0.829× → 0.822× ✓ | +0.8% | 0.726× → 0.721× ✓ | +0.7% |
| Stencil 3D, small | 0.844× → 0.821× ✓ | +2.7% | 1.176× → 1.217× | -3.3% |
| Needleman–Wunsch, stock | 0.801× → 0.802× ✓ | -0.2% | 0.882× → 0.879× ✓ | +0.3% |
| Merge Sort, large | 0.776× → 0.780× ✓ | -0.5% | 0.771× → 0.771× ✓ | 0.0% |
| Stencil 3D, stock | 0.723× → 0.721× ✓ | +0.2% | 0.692× → 0.695× ✓ | -0.5% |
| Needleman–Wunsch, large | 0.677× → 0.678× ✓ | -0.1% | 0.796× → 0.799× ✓ | -0.4% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.301× → 9.351× | -0.5% | 9.202× → 9.319× | -1.3% |
| AES | 8.555× → 8.639× | -1.0% | 9.989× → 9.916× | +0.7% |
| Viterbi | 8.438× → 8.356× | +1.0% | 8.446× → 8.446× | 0.0% |
| FFT Transpose | 6.502× → 6.419× | +1.3% | 6.329× → 6.395× | -1.0% |
| BFS Queue | 2.763× → 2.693× | +2.6% | 2.671× → 2.600× | +2.7% |
| GEMM Blocked | 2.385× → 2.405× | -0.8% | 2.267× → 2.264× | +0.1% |
| BFS Bulk | 2.319× → 2.354× | -1.5% | 2.221× → 2.235× | -0.6% |
| KMP | 1.728× → 1.728× | 0.0% | 1.716× → 1.713× | +0.2% |
| GEMM Cubic | 0.275× → 0.277× ✓ | -0.7% | 0.270× → 0.271× ✓ | -0.6% |

## Compiler evidence

Backprop complete calls gained 2.6%, 0.7% and 1.0% at small, stock and large sizes. Stock and large compiled entry gained 1.1% and 0.7%. Their 95% speedup intervals exclude zero. The small compiled-entry interval spans zero. No Backprop case has an upper Mech/C bound below 1×.

The 27 unaffected optimization and nine frozen holdout executables match byte for byte within the comparison. Seven optimization cases meet both bounds. The count changes because the unchanged stock MD KNN executable crossed the entry confidence threshold in this observation.

All 628 focused tests, 6,768 direct linked comparisons, 114 linked replay checks and 114 publication checks passed. All 39 original and decoded outputs match strict C. The selection was frozen from the optimization comparisons and placement controls before opening the holdout.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Separate ordered square map

A long rectangular producer with a proved full ordered square consumer reuses the checked compact map leaf. The parent still owns the bindings and unchanged private allocation. Returned validity and square sum publish only after successful leaf execution. The original checked behavior covers misses and nonfinite cells.

| Size | Four-cell loop instructions per example | Stack accesses per example | Root code bytes |
| --- | ---: | ---: | ---: |
| Small | 30,720 → 26,624 | 2,048 → 0 | 72,848 → 70,132 |
| Stock | 30,720 → 26,624 | 2,048 → 0 | 72,848 → 70,132 |
| Large | 30,720 → 26,624 | 2,048 → 0 | 72,848 → 70,132 |

All six changed primary placements and the two alternate entry positions per changed size and boundary were audited against the corresponding emitted loop bytes. Alternate results use separate observations.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | +2.6% (+0.7% to +5.0%) | +0.4% (-2.5% to +2.3%) | +2.4% (-0.2% to +4.4%) |
| Small | Compiled entry | 0.0% (-1.7% to +1.2%) | -0.3% (-2.5% to +3.0%) | +3.4% (+0.2% to +4.9%) |
| Stock | Complete call | +0.7% (+0.3% to +1.5%) | 0.0% (-1.3% to +1.0%) | +2.9% (+1.3% to +5.6%) |
| Stock | Compiled entry | +1.1% (+0.2% to +1.9%) | +0.3% (-0.9% to +1.7%) | +1.6% (+0.5% to +2.8%) |
| Large | Complete call | +1.0% (+0.6% to +1.3%) | +0.7% (-0.1% to +1.4%) | +1.7% (+0.9% to +2.8%) |
| Large | Compiled entry | +0.7% (+0.5% to +0.9%) | +0.7% (+0.2% to +1.4%) | +1.8% (+1.1% to +4.7%) |

Warm stock profiles matched the timed update loop words at both periods. Sample shares are provided for each process.

| Period | Previous update | New update | Previous sum stack operands | New sum stack operands |
| ---: | ---: | ---: | ---: | ---: |
| 173 | 34.3% | 36.3% | 17.1% | 0.0% |
| 277 | 35.4% | 37.3% | 17.6% | 0.0% |

The root frame decreases from 5,328 to 4,832 bytes. The new numerical function has its own frame.
