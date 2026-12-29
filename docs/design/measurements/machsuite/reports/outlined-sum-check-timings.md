# MachSuite timings for Mech `2ea9ea2783`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `62d189e6a5` and `2ea9ea2783` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.182× → 1.171× | +0.9% | 8/30 | 1.236× → 1.228× | +0.7% | 7/30 |
| Frozen holdout | 3.311× → 3.315× | -0.1% | 1/9 | 3.314× → 3.315× | 0.0% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 1.975× → 1.988× | -0.6% | 2.427× → 2.435× | -0.3% |
| SpMV ELLPACK, stock | 1.863× → 1.923× | -3.1% | 2.711× → 2.160× | +25.5% |
| SpMV CRS, stock | 2.033× → 1.785× | +13.9% | 1.288× → 1.231× | +4.7% |
| MD Grid, small | 1.850× → 1.677× | +10.3% | 1.522× → 1.545× | -1.4% |
| SpMV ELLPACK, small | 1.480× → 1.535× | -3.6% | 1.491× → 1.526× | -2.2% |
| Needleman–Wunsch, small | 1.580× → 1.512× | +4.5% | 1.738× → 1.708× | +1.8% |
| MD KNN, small | 1.485× → 1.478× | +0.5% | 1.250× → 1.220× | +2.5% |
| SpMV CRS, small | 1.544× → 1.457× | +5.9% | 1.593× → 1.556× | +2.4% |
| Radix Sort, small | 1.458× → 1.453× | +0.3% | 1.434× → 1.434× | 0.0% |
| Stencil 2D, large | 1.296× → 1.320× | -1.8% | 1.530× → 1.532× | -0.1% |
| SpMV ELLPACK, large | 1.326× → 1.294× | +2.5% | 1.402× → 1.402× | 0.0% |
| Stencil 3D, large | 1.294× → 1.293× | 0.0% | 1.304× → 1.309× | -0.4% |
| Radix Sort, large | 1.287× → 1.280× | +0.6% | 1.323× → 1.322× | +0.1% |
| MD Grid, stock | 1.207× → 1.248× | -3.3% | 1.329× → 1.227× | +8.3% |
| MD Grid, large | 1.231× → 1.227× | +0.3% | 1.104× → 1.121× | -1.5% |
| Radix Sort, stock | 1.170× → 1.168× | +0.1% | 1.214× → 1.210× | +0.3% |
| Merge Sort, small | 1.146× → 1.164× | -1.5% | 1.083× → 1.056× | +2.5% |
| SpMV CRS, large | 1.198× → 1.129× | +6.1% | 1.406× → 1.553× | -9.5% |
| Stencil 2D, small | 1.101× → 1.101× | 0.0% | 2.158× → 2.367× | -8.9% |
| Backprop, small | 1.067× → 1.065× | +0.2% | 1.068× → 1.060× | +0.8% |
| Backprop, large | 1.036× → 1.031× | +0.5% | 1.035× → 1.029× | +0.6% |
| Backprop, stock | 1.038× → 1.029× | +0.9% | 1.046× → 1.038× | +0.8% |
| Stencil 3D, small | 0.844× → 0.896× ✓ | -5.8% | 1.158× → 1.158× | 0.0% |
| MD KNN, stock | 0.925× → 0.881× ✓ | +5.0% | 0.938× → 0.946× ✓ | -0.9% |
| MD KNN, large | 0.832× → 0.840× ✓ | -1.0% | 0.726× → 0.733× ✓ | -0.9% |
| Merge Sort, stock | 0.818× → 0.812× ✓ | +0.8% | 0.805× → 0.812× ✓ | -0.8% |
| Needleman–Wunsch, stock | 0.784× → 0.784× ✓ | 0.0% | 0.899× → 0.897× ✓ | +0.2% |
| Merge Sort, large | 0.776× → 0.776× ✓ | 0.0% | 0.772× → 0.771× ✓ | +0.1% |
| Stencil 3D, stock | 0.726× → 0.739× ✓ | -1.7% | 0.693× → 0.689× ✓ | +0.5% |
| Needleman–Wunsch, large | 0.694× → 0.691× ✓ | +0.4% | 0.798× → 0.793× ✓ | +0.6% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 12.107× → 11.954× | +1.3% | 15.723× → 15.444× | +1.8% |
| FFT | 9.460× → 9.360× | +1.1% | 9.253× → 9.212× | +0.5% |
| Viterbi | 8.474× → 8.479× | -0.1% | 8.409× → 8.406× | 0.0% |
| FFT Transpose | 6.482× → 6.505× | -0.3% | 6.385× → 6.308× | +1.2% |
| BFS Queue | 2.846× → 2.949× | -3.5% | 2.639× → 2.676× | -1.4% |
| BFS Bulk | 2.367× → 2.438× | -2.9% | 2.227× → 2.249× | -1.0% |
| GEMM Blocked | 2.430× → 2.406× | +1.0% | 2.307× → 2.306× | 0.0% |
| KMP | 1.729× → 1.692× | +2.2% | 1.709× → 1.744× | -2.0% |
| GEMM Cubic | 0.269× → 0.268× ✓ | +0.3% | 0.266× → 0.265× ✓ | +0.5% |

## Compiler evidence

One completed ordered square-sum check replaces 1,024 four-cell mask updates in the long dense map. Finite samples match the existing arithmetic. Exceptional and overflowing sums follow the original checked numeric path before publication. Both timing boundaries and all benchmark sources are the same.

Stock and large Backprop gained at both boundaries with positive paired 95% intervals. The small-size estimates are inconclusive. Alternate placements separately confirm the large entry and large complete-call gains. Seven of thirty optimization cases satisfy both parity bounds, on both revisions. All 27 unaffected optimization binaries and all nine holdout binaries are byte-identical in the comparisons.

All 628 focused tests, 6,768 direct checks, 114 linked replay cases and 114 linked publication cases passed. All 39 exact reference outputs qualified in original and decoded form. Selection was frozen before holdout qualification and timing.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Completed square sum validation

The separate square map proves finite cells from the completed ordered sum. One exponent test follows the full traversal. All per-group high-word masks disappear. Nonfinite sums and finite-input square overflow take the original checked native path before publication.

| Size | Group-loop instructions per example | Group masks per example | Root code bytes |
| --- | ---: | ---: | ---: |
| Small | 26,624 → 23,552 | 1,024 → 0 | 70,132 → 70,132 |
| Stock | 26,624 → 23,552 | 1,024 → 0 | 70,132 → 70,132 |
| Large | 26,624 → 23,552 | 1,024 → 0 | 70,132 → 70,132 |

All six changed primary placements and the two alternate entry positions per changed size and boundary were audited against the corresponding emitted loop bytes. Alternate results use separate observations.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | +0.2% (-0.8% to +0.9%) | +0.3% (-0.5% to +1.5%) | +0.6% (-0.4% to +4.1%) |
| Small | Compiled entry | +0.8% (-0.2% to +1.3%) | +0.4% (-0.5% to +2.1%) | -0.1% (-0.6% to +1.2%) |
| Stock | Complete call | +0.9% (+0.5% to +1.2%) | +0.7% (-0.7% to +1.5%) | 0.0% (-1.3% to +1.8%) |
| Stock | Compiled entry | +0.8% (+0.3% to +1.2%) | +1.1% (-0.8% to +2.0%) | +0.7% (-0.4% to +2.2%) |
| Large | Complete call | +0.5% (+0.1% to +0.7%) | +0.5% (0.0% to +1.1%) | +0.8% (+0.4% to +1.3%) |
| Large | Compiled entry | +0.6% (+0.4% to +0.9%) | +0.6% (+0.3% to +1.4%) | +0.7% (-0.1% to +1.3%) |

Warm stock profiles matched the timed update loop words at both periods. Sample shares are provided for each process.

| Period | Previous update | New update | Previous sum stack operands | New sum stack operands |
| ---: | ---: | ---: | ---: | ---: |
| 173 | 35.2% | 36.2% | 0.0% | 0.0% |
| 277 | 37.2% | 36.1% | 0.0% | 0.0% |

The root frame remains 4,832 bytes. Both hot group loops use zero stack operands.
