# MachSuite timings for Mech `117add23f5`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `ceaae4b4a4` and `117add23f5` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.443× → 1.444× | -0.1% | 4/30 | 1.552× → 1.554× | -0.1% | 3/30 |
| Frozen holdout | 3.551× → 3.546× | +0.1% | 1/9 | 3.565× → 3.554× | +0.3% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.436× → 2.378× | +2.4% | 2.856× → 2.780× | +2.7% |
| MD Grid, small | 2.127× → 2.083× | +2.1% | 2.006× → 2.132× | -5.9% |
| Radix Sort, small | 2.008× → 2.052× | -2.1% | 2.020× → 2.036× | -0.7% |
| Merge Sort, small | 1.994× → 2.000× | -0.3% | 1.905× → 1.899× | +0.3% |
| Radix Sort, large | 1.830× → 1.831× | -0.1% | 1.856× → 1.857× | -0.1% |
| MD KNN, small | 1.738× → 1.746× | -0.4% | 1.545× → 1.561× | -1.0% |
| SpMV CRS, small | 1.655× → 1.733× | -4.5% | 1.465× → 1.447× | +1.3% |
| MD Grid, stock | 1.848× → 1.700× | +8.7% | 1.671× → 1.633× | +2.3% |
| Radix Sort, stock | 1.692× → 1.692× | 0.0% | 1.781× → 1.767× | +0.8% |
| Backprop, small | 1.655× → 1.663× | -0.5% | 1.655× → 1.671× | -1.0% |
| Backprop, stock | 1.647× → 1.643× | +0.2% | 1.644× → 1.642× | +0.1% |
| Backprop, large | 1.636× → 1.635× | 0.0% | 1.635× → 1.634× | 0.0% |
| SpMV CRS, stock | 1.619× → 1.635× | -1.0% | 1.461× → 1.353× | +8.0% |
| Merge Sort, stock | 1.610× → 1.610× | 0.0% | 1.589× → 1.596× | -0.4% |
| MD Grid, large | 1.607× → 1.558× | +3.2% | 1.666× → 1.658× | +0.5% |
| SpMV ELLPACK, stock | 1.578× → 1.552× | +1.7% | 2.010× → 2.832× | -29.0% |
| SpMV ELLPACK, small | 1.585× → 1.528× | +3.7% | 1.625× → 1.624× | 0.0% |
| Merge Sort, large | 1.502× → 1.503× | -0.1% | 1.499× → 1.497× | +0.1% |
| SpMV ELLPACK, large | 1.343× → 1.458× | -7.9% | 2.049× → 1.521× | +34.7% |
| SpMV CRS, large | 1.286× → 1.437× | -10.5% | 1.690× → 1.683× | +0.4% |
| Stencil 2D, large | 1.386× → 1.407× | -1.5% | 1.596× → 1.598× | -0.1% |
| Needleman–Wunsch, small | 1.395× → 1.381× | +1.0% | 1.748× → 1.748× | 0.0% |
| Stencil 3D, large | 1.326× → 1.319× | +0.5% | 1.299× → 1.293× | +0.5% |
| MD KNN, large | 1.222× → 1.211× | +0.9% | 1.135× → 1.124× | +1.0% |
| MD KNN, stock | 1.179× → 1.174× | +0.4% | 1.347× → 1.378× | -2.2% |
| Stencil 2D, small | 1.037× → 1.038× | 0.0% | 2.315× → 2.316× | 0.0% |
| Stencil 3D, small | 0.924× → 0.909× ✓ | +1.6% | 1.184× → 1.250× | -5.3% |
| Needleman–Wunsch, stock | 0.798× → 0.797× ✓ | +0.2% | 0.882× → 0.885× ✓ | -0.2% |
| Stencil 3D, stock | 0.731× → 0.725× ✓ | +0.9% | 0.681× → 0.674× ✓ | +1.0% |
| Needleman–Wunsch, large | 0.707× → 0.701× ✓ | +0.9% | 0.728× → 0.725× ✓ | +0.4% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.374× → 9.395× | -0.2% | 9.413× → 9.462× | -0.5% |
| Viterbi | 8.664× → 8.661× | 0.0% | 8.546× → 8.551× | -0.1% |
| AES | 8.445× → 8.500× | -0.6% | 10.531× → 10.686× | -1.5% |
| FFT Transpose | 6.468× → 6.405× | +1.0% | 6.440× → 6.460× | -0.3% |
| BFS Queue | 3.627× → 3.668× | -1.1% | 3.762× → 3.553× | +5.9% |
| BFS Bulk | 3.118× → 3.083× | +1.1% | 2.728× → 2.763× | -1.3% |
| GEMM Blocked | 2.896× → 2.883× | +0.5% | 2.777× → 2.767× | +0.4% |
| KMP | 2.264× → 2.264× | 0.0% | 2.237× → 2.243× | -0.3% |
| GEMM Cubic | 0.273× → 0.271× ✓ | +0.5% | 0.268× → 0.266× ✓ | +0.7% |

## Compiler evidence

All ten indirect indices are checked. The compiler represents the checks as small conjunctions, allowing Cranelift to lower them to three ordinary and seven conditional comparisons followed by three bounds branches. The ten-term row uses 70 instructions instead of 74 after accounting for three loads of the bound constant. It retains the five paired loads, twenty floating-point operations and original ordering. The leaf shrank 16 bytes and uses no stack in the continuing loop.

All three timed loops matched the instructions in the profiles. The large profile used a different leaf address. Across two sampling periods 94.7–98.8% of samples were on the continuing row body. Large compiled entry moved from 2.049× to 1.521× (+34.7%). Stock entry moved from 2.010× to 2.832× (−29.0%). Their paired 95% intervals exclude zero in opposite directions. Together the three sizes measured 1.497× → 1.512× (−1.0%) on complete calls and 1.884× → 1.913× (−1.5%) on compiled entry. An apparent small Radix Sort complete loss occurred with identical binaries.

Two diagnostic offsets produced +17.2% and +6.6% for large entry, −21.4% and +47.0% for stock entry and +4.8% and −7.4% for small entry. At those offsets the complete calls gave +3.6% and −4.2% on large, +35.8% and +44.1% on stock and +6.6% and +4.8% on small. Both root and helper addresses matched across compiler versions at each placement. The diagnostics do not replace the original 48-block comparison. The large entry benefit is retained while the stock loss needs further work.

All 375 focused tests passed. Native fixed-width tests include partial groups, rejected indices in each position, spare keys and over-limit scalar execution. Another 1,734 linked sparse cases matched in output, status, origin and allocation behavior. All 39 cases qualified from original and decoded inputs. The choice was frozen on optimization results alone. The other 27 optimization cases and nine holdouts used identical executables, and all 3,744 scheduled triplets passed the audit.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
