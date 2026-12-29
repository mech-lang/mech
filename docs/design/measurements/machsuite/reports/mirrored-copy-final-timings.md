# MachSuite timings for Mech `b3a3f585a1`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `2934756670` and `b3a3f585a1` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 2.974× → 2.869× | +3.7% | 1/30 | 3.307× → 3.185× | +3.8% | 1/30 |
| Frozen holdout | 3.698× → 3.700× | -0.1% | 1/9 | 3.717× → 3.745× | -0.8% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Radix Sort, small | 6.746× → 6.770× | -0.4% | 6.990× → 6.974× | +0.2% |
| Radix Sort, large | 6.708× → 6.708× | 0.0% | 7.227× → 7.228× | 0.0% |
| Radix Sort, stock | 6.441× → 6.513× | -1.1% | 6.912× → 6.887× | +0.4% |
| Needleman–Wunsch, small | 5.388× → 5.409× | -0.4% | 7.009× → 6.925× | +1.2% |
| Needleman–Wunsch, large | 5.230× → 5.224× | +0.1% | 5.531× → 5.569× | -0.7% |
| Merge Sort, small | 7.305× → 5.088× | +43.6% | 7.178× → 5.066× | +41.7% |
| Needleman–Wunsch, stock | 4.799× → 4.833× | -0.7% | 5.465× → 5.417× | +0.9% |
| MD Grid, small | 4.591× → 4.673× | -1.7% | 4.452× → 4.383× | +1.6% |
| Merge Sort, stock | 6.598× → 4.526× | +45.8% | 6.504× → 4.538× | +43.3% |
| Merge Sort, large | 6.184× → 4.338× | +42.6% | 6.239× → 4.276× | +45.9% |
| MD Grid, stock | 3.688× → 3.706× | -0.5% | 3.738× → 3.752× | -0.4% |
| SpMV ELLPACK, large | 3.542× → 3.374× | +5.0% | 4.006× → 4.336× | -7.6% |
| SpMV ELLPACK, stock | 3.180× → 3.301× | -3.7% | 3.552× → 3.344× | +6.2% |
| MD Grid, large | 3.254× → 3.249× | +0.1% | 3.246× → 3.243× | +0.1% |
| MD KNN, small | 2.943× → 2.957× | -0.5% | 2.871× → 2.894× | -0.8% |
| Stencil 2D, stock | 2.837× → 2.874× | -1.3% | 3.544× → 3.543× | 0.0% |
| SpMV ELLPACK, small | 2.689× → 2.749× | -2.2% | 3.148× → 3.260× | -3.4% |
| MD KNN, large | 2.718× → 2.711× | +0.3% | 2.625× → 2.641× | -0.6% |
| SpMV CRS, stock | 2.373× → 2.381× | -0.4% | 2.599× → 2.639× | -1.5% |
| MD KNN, stock | 2.353× → 2.358× | -0.2% | 2.561× → 2.578× | -0.7% |
| Stencil 2D, large | 2.023× → 2.019× | +0.2% | 2.406× → 2.410× | -0.2% |
| SpMV CRS, small | 1.970× → 1.922× | +2.5% | 2.000× → 1.929× | +3.7% |
| Stencil 3D, large | 1.836× → 1.820× | +0.9% | 1.853× → 1.858× | -0.2% |
| Backprop, small | 1.661× → 1.665× | -0.2% | 1.655× → 1.659× | -0.2% |
| Backprop, stock | 1.643× → 1.649× | -0.3% | 1.652× → 1.650× | +0.1% |
| Backprop, large | 1.645× → 1.645× | 0.0% | 1.643× → 1.644× | -0.1% |
| SpMV CRS, large | 1.663× → 1.609× | +3.4% | 2.419× → 2.412× | +0.3% |
| Stencil 2D, small | 1.148× → 1.167× | -1.6% | 2.976× → 2.870× | +3.7% |
| Stencil 3D, small | 1.045× → 1.037× | +0.7% | 1.500× → 1.448× | +3.6% |
| Stencil 3D, stock | 0.971× → 0.965× ✓ | +0.7% | 0.955× → 0.961× ✓ | -0.7% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 12.291× → 12.584× | -2.3% | 15.279× → 15.279× | 0.0% |
| FFT | 9.293× → 9.384× | -1.0% | 9.240× → 9.282× | -0.4% |
| Viterbi | 8.623× → 8.566× | +0.7% | 8.636× → 8.699× | -0.7% |
| FFT Transpose | 6.966× → 6.928× | +0.5% | 6.510× → 6.598× | -1.3% |
| BFS Queue | 3.769× → 3.722× | +1.3% | 3.611× → 3.846× | -6.1% |
| BFS Bulk | 3.009× → 3.000× | +0.3% | 2.730× → 2.659× | +2.7% |
| GEMM Blocked | 2.925× → 2.934× | -0.3% | 2.820× → 2.840× | -0.7% |
| KMP | 2.123× → 2.135× | -0.6% | 2.275× → 2.268× | +0.3% |
| GEMM Cubic | 0.268× → 0.266× ✓ | +0.8% | 0.270× → 0.270× ✓ | -0.2% |

## Compiler evidence

The compiler proves the complete forward and reflected spans, preserves the carried owners, and advances the original state after two copy loops. The three changed optimization workers used equal linked entry addresses. All six matched Merge Sort gains have lower speedup confidence bounds above 1.

For stock Merge Sort, 22,528 individually checked copy steps become 2,047 span admissions. The reflected AArch64 loop uses a register extraction between its paired load and store. Root code grows from 4,180 to 4,804 bytes and its frame from 304 to 336 bytes.

All 39 original and decoded cases match the audited C outputs. The 358 focused tests, 1,008 direct reflected copy comparisons, and 48 Merge Sort allocation and recovery comparisons passed. The frozen holdout uses identical binaries for both revisions.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
