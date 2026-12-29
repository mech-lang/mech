# MachSuite timings for Mech `d783ccff09`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `bf73b5bcb7` and `d783ccff09` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.198× → 1.190× | +0.7% | 8/30 | 1.263× → 1.258× | +0.4% | 7/30 |
| Frozen holdout | 3.207× → 3.188× | +0.6% | 1/9 | 3.130× → 3.149× | -0.6% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.000× → 2.043× | -2.1% | 2.393× → 2.402× | -0.4% |
| SpMV ELLPACK, stock | 1.808× → 1.872× | -3.4% | 2.158× → 2.074× | +4.0% |
| MD Grid, small | 1.741× → 1.829× | -4.8% | 1.673× → 1.695× | -1.3% |
| SpMV CRS, stock | 1.722× → 1.801× | -4.4% | 1.269× → 1.240× | +2.3% |
| SpMV CRS, small | 1.657× → 1.671× | -0.9% | 1.673× → 1.564× | +6.9% |
| SpMV ELLPACK, small | 1.649× → 1.500× | +9.9% | 1.559× → 1.526× | +2.2% |
| Needleman–Wunsch, small | 1.631× → 1.493× | +9.2% | 1.738× → 1.723× | +0.9% |
| Radix Sort, small | 1.488× → 1.477× | +0.8% | 1.478× → 1.471× | +0.5% |
| MD KNN, small | 1.507× → 1.451× | +3.9% | 1.248× → 1.271× | -1.8% |
| MD Grid, large | 1.444× → 1.405× | +2.8% | 1.405× → 1.398× | +0.5% |
| Stencil 3D, large | 1.322× → 1.334× | -0.9% | 1.316× → 1.304× | +0.9% |
| MD Grid, stock | 1.325× → 1.325× | -0.1% | 1.482× → 1.431× | +3.6% |
| Stencil 2D, large | 1.307× → 1.303× | +0.3% | 1.538× → 1.528× | +0.7% |
| Radix Sort, large | 1.306× → 1.290× | +1.2% | 1.325× → 1.323× | +0.2% |
| SpMV ELLPACK, large | 1.302× → 1.281× | +1.6% | 1.474× → 1.434× | +2.8% |
| Radix Sort, stock | 1.178× → 1.183× | -0.4% | 1.218× → 1.215× | +0.2% |
| Merge Sort, small | 1.192× → 1.157× | +3.1% | 1.077× → 1.100× | -2.1% |
| SpMV CRS, large | 1.124× → 1.115× | +0.8% | 1.413× → 1.647× | -14.2% |
| Backprop, small | 1.100× → 1.096× | +0.4% | 1.084× → 1.081× | +0.3% |
| Backprop, stock | 1.053× → 1.053× | 0.0% | 1.055× → 1.055× | 0.0% |
| Stencil 2D, small | 1.064× → 1.046× | +1.8% | 2.389× → 2.445× | -2.3% |
| Backprop, large | 1.042× → 1.045× | -0.2% | 1.046× → 1.044× | +0.1% |
| MD KNN, stock | 0.909× → 0.912× ✓ | -0.3% | 0.960× → 0.949× ✓ | +1.2% |
| Stencil 3D, small | 0.868× → 0.853× ✓ | +1.8% | 1.231× → 1.129× | +9.1% |
| MD KNN, large | 0.855× → 0.851× ✓ | +0.5% | 0.747× → 0.746× ✓ | +0.1% |
| Merge Sort, stock | 0.843× → 0.843× ✓ | -0.1% | 0.813× → 0.803× ✓ | +1.3% |
| Needleman–Wunsch, stock | 0.790× → 0.793× ✓ | -0.4% | 0.888× → 0.888× ✓ | -0.1% |
| Merge Sort, large | 0.779× → 0.780× ✓ | -0.1% | 0.773× → 0.775× ✓ | -0.3% |
| Stencil 3D, stock | 0.763× → 0.745× ✓ | +2.4% | 0.705× → 0.707× ✓ | -0.2% |
| Needleman–Wunsch, large | 0.690× → 0.693× ✓ | -0.5% | 0.796× → 0.795× ✓ | +0.1% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.357× → 9.371× | -0.1% | 9.397× → 9.457× | -0.6% |
| AES | 8.980× → 8.780× | +2.3% | 9.854× → 10.105× | -2.5% |
| Viterbi | 8.180× → 8.174× | +0.1% | 8.156× → 8.172× | -0.2% |
| FFT Transpose | 6.455× → 6.442× | +0.2% | 6.354× → 6.281× | +1.2% |
| BFS Queue | 2.902× → 2.823× | +2.8% | 2.553× → 2.562× | -0.4% |
| GEMM Blocked | 2.468× → 2.439× | +1.2% | 2.290× → 2.294× | -0.2% |
| BFS Bulk | 2.336× → 2.363× | -1.1% | 2.198× → 2.206× | -0.4% |
| KMP | 1.761× → 1.764× | -0.2% | 1.754× → 1.787× | -1.8% |
| GEMM Cubic | 0.275× → 0.274× ✓ | +0.3% | 0.267× → 0.268× ✓ | -0.4% |

## Compiler evidence

The range compiler carries two independent sums in SIMD registers across both paired and single visits. A single member can resolve an undecided pair, after which pairing can resume. The original term order, updates, initialized spans, and failure publication are preserved.

The continuing loop drops from 38 to 35 instructions at each size. Four scalar additions and two extracts are replaced by two vector additions and two shuffles. The byte cursor removes one address shift. Scalars visited decrease 971 to 863, 2,760 to 2,388, and 9,811 to 8,781 on small, stock, and large.

Large MD Grid complete calls improve 1.444× to 1.405× (+2.8%, paired 95% speedup interval +1.5% to +4.4%). Both fixed-placement intervals span zero. All other primary MD Grid speedup intervals also span zero. The other 27 optimization executables and all nine holdout executables match the parent byte for byte within these comparisons.

Byte-matched warm samples place 44% of small, 53% of stock, and 54–55% of large candidate samples in the continuing paired loop. Production ratios use the ordinary workers. All 628 focused tests, 192,000 direct cases, 162 linked replays, and source and decoded output checks for all 39 cases passed.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Reached MD Grid loops

A pair of independent accumulators with the same update is stored in two F64 lanes across the checked range walk. The same two carries receive each term in source order. An undecided pair processes its first member with the complete comparison and retries at the next member. An odd tail uses the same representation. Only the final publication extracts the packed lanes. The byte cursor stays within the original initialized span.

| Size | Continuing pair instructions | Scalar additions per pair | Scalar visits | Stack frame bytes |
| --- | ---: | ---: | ---: | ---: |
| Small | 38 → 35 | 6 → 2 | 971 → 863 | 736 → 736 |
| Stock | 38 → 35 | 6 → 2 | 2,760 → 2,388 | 736 → 736 |
| Large | 38 → 35 | 6 → 2 | 9,811 → 8,781 | 736 → 736 |

All six primary placements and the two alternate entry positions per size and boundary were audited against the corresponding emitted loop bytes. Alternate results use separate observations.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | -4.8% (-18.8% to +2.6%) | -4.5% (-9.7% to +3.8%) | -4.9% (-21.2% to +1.9%) |
| Small | Compiled entry | -1.3% (-10.1% to +9.4%) | -8.4% (-11.0% to +8.4%) | +7.4% (-1.8% to +18.6%) |
| Stock | Complete call | -0.1% (-14.9% to +17.7%) | -5.2% (-14.7% to +10.2%) | +6.1% (-14.0% to +14.4%) |
| Stock | Compiled entry | +3.6% (-11.1% to +21.2%) | +11.6% (-6.1% to +14.5%) | -10.0% (-18.3% to +9.9%) |
| Large | Complete call | +2.8% (+1.5% to +4.4%) | +0.3% (-11.3% to +10.6%) | -1.3% (-13.0% to +15.3%) |
| Large | Compiled entry | +0.5% (-12.2% to +2.2%) | +0.2% (-13.0% to +16.2%) | -1.0% (-13.7% to +1.1%) |
