# MachSuite timings for Mech `16702c159e`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `d783ccff09` and `16702c159e` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.207× → 1.206× | +0.1% | 8/30 | 1.267× → 1.254× | +1.0% | 7/30 |
| Frozen holdout | 3.197× → 3.188× | +0.3% | 1/9 | 3.147× → 3.165× | -0.6% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 1.895× → 2.057× | -7.8% | 1.302× → 1.208× | +7.8% |
| SpMV ELLPACK, stock | 1.933× → 2.025× | -4.6% | 2.189× → 2.199× | -0.4% |
| Stencil 2D, stock | 1.994× → 1.976× | +0.9% | 2.483× → 2.475× | +0.3% |
| MD Grid, small | 1.955× → 1.850× | +5.7% | 2.109× → 1.591× | +32.6% |
| Needleman–Wunsch, small | 1.627× → 1.637× | -0.6% | 1.775× → 1.794× | -1.1% |
| SpMV CRS, small | 1.580× → 1.594× | -0.9% | 1.483× → 1.500× | -1.2% |
| SpMV ELLPACK, small | 1.553× → 1.527× | +1.7% | 1.610× → 1.643× | -2.1% |
| MD KNN, small | 1.528× → 1.507× | +1.4% | 1.242× → 1.242× | 0.0% |
| Radix Sort, small | 1.496× → 1.499× | -0.2% | 1.464× → 1.459× | +0.4% |
| SpMV CRS, large | 1.196× → 1.435× | -16.6% | 1.410× → 1.625× | -13.3% |
| Stencil 2D, large | 1.338× → 1.325× | +1.0% | 1.538× → 1.551× | -0.8% |
| MD Grid, stock | 1.479× → 1.317× | +12.3% | 1.455× → 1.331× | +9.3% |
| Stencil 3D, large | 1.294× → 1.310× | -1.3% | 1.293× → 1.300× | -0.6% |
| Radix Sort, large | 1.292× → 1.295× | -0.3% | 1.330× → 1.325× | +0.4% |
| SpMV ELLPACK, large | 1.300× → 1.274× | +2.1% | 1.497× → 1.509× | -0.8% |
| MD Grid, large | 1.408× → 1.228× | +14.6% | 1.390× → 1.192× | +16.6% |
| Radix Sort, stock | 1.180× → 1.180× | +0.1% | 1.211× → 1.213× | -0.1% |
| Merge Sort, small | 1.164× → 1.173× | -0.8% | 1.123× → 1.090× | +3.0% |
| Backprop, small | 1.087× → 1.080× | +0.6% | 1.085× → 1.080× | +0.4% |
| Backprop, stock | 1.051× → 1.051× | 0.0% | 1.048× → 1.048× | 0.0% |
| Backprop, large | 1.042× → 1.042× | 0.0% | 1.043× → 1.041× | +0.2% |
| Stencil 2D, small | 1.055× → 1.027× | +2.7% | 2.333× → 2.500× | -6.7% |
| MD KNN, stock | 0.932× → 0.940× ✓ | -0.8% | 0.974× → 0.966× ✓ | +0.9% |
| Merge Sort, stock | 0.836× → 0.847× ✓ | -1.3% | 0.818× → 0.824× ✓ | -0.7% |
| Stencil 3D, small | 0.847× → 0.846× ✓ | 0.0% | 1.132× → 1.198× | -5.5% |
| MD KNN, large | 0.837× → 0.842× ✓ | -0.6% | 0.724× → 0.730× ✓ | -0.8% |
| Needleman–Wunsch, stock | 0.786× → 0.783× ✓ | +0.4% | 0.863× → 0.858× ✓ | +0.6% |
| Merge Sort, large | 0.776× → 0.780× ✓ | -0.5% | 0.773× → 0.772× ✓ | 0.0% |
| Stencil 3D, stock | 0.738× → 0.752× ✓ | -1.9% | 0.695× → 0.699× ✓ | -0.5% |
| Needleman–Wunsch, large | 0.699× → 0.689× ✓ | +1.4% | 0.814× → 0.807× ✓ | +0.9% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.204× → 9.135× | +0.8% | 8.980× → 9.048× | -0.8% |
| Viterbi | 8.401× → 8.415× | -0.2% | 8.471× → 8.431× | +0.5% |
| AES | 7.971× → 7.924× | +0.6% | 10.167× → 10.339× | -1.7% |
| FFT Transpose | 6.446× → 6.323× | +2.0% | 6.269× → 6.164× | +1.7% |
| BFS Queue | 3.154× → 3.123× | +1.0% | 2.646× → 2.750× | -3.8% |
| BFS Bulk | 2.470× → 2.513× | -1.7% | 2.215× → 2.219× | -0.2% |
| GEMM Blocked | 2.378× → 2.369× | +0.4% | 2.259× → 2.274× | -0.7% |
| KMP | 1.735× → 1.714× | +1.2% | 1.728× → 1.729× | 0.0% |
| GEMM Cubic | 0.273× → 0.277× ✓ | -1.4% | 0.273× → 0.273× ✓ | -0.1% |

## Compiler evidence

The compiler caches a bounded ordered list of checked neighbor ranges for repeated axis bases. It derives the geometry from the original program and admits immutable input descriptors once. Only borrowed inputs reuse payload-derived bounds across visits. Owned inputs rebuild from current storage. A failed admission resumes checked native execution with the original source state.

The emitted cache hit bypasses count-table reads. The fixture census counts 1,194 to 343 reads for small, 3,964 to 1,000 for stock and 15,311 to 4,096 for large. Fixed coordinate loads move out of the range loop. The 35-instruction paired body, ordered member visits and all source and decoded output digests match the prior compiler.

Small compiled entry gains 32.6% with a paired 95% speedup interval of +10.8% to +37.2%. Large complete calls gain 14.6% (+8.0% to +18.3%) and large entry gains 16.6% (+7.1% to +22.1%). Both fixed placements confirm small entry and one confirms both large gains. The three remaining primary estimates are inconclusive. No MD Grid size has reached strict C parity.

All 628 focused tests, 192,000 direct comparisons and 210 linked recovery checks passed. All 27 other optimization executables and all nine frozen holdouts are byte-identical between compilers in the matched comparison. The selection was fixed before holdout qualification.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Reused MD Grid range schedules

Stable input descriptors are checked at function entry, without reading payloads. An ordered list of nonempty ranges uses 464 bytes of stack scratch. On a valid borrowed-input cache hit, the emitted loop walks that list without reading the count table again. The index and product order of all interactions stay unchanged. Scratch is private and a failed range check replays precise source failures.

| Size | Checked cell coordinates | Nonempty ranges written | Original range visits | Stack frame bytes |
| --- | ---: | ---: | ---: | ---: |
| Small | 1,194 → 343 | 1,194 → 343 | 1,194 → 1,194 | 736 → 1088 |
| Stock | 3,964 → 1,000 | 3,964 → 1,000 | 3,964 → 3,964 | 736 → 1088 |
| Large | 15,311 → 4,096 | 15,311 → 4,096 | 15,311 → 15,311 | 736 → 1088 |

All six primary placements and the two alternate entry positions per size and boundary were audited against the corresponding emitted loop bytes. Alternate results use separate observations.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | +5.7% (-7.7% to +19.1%) | -8.6% (-12.6% to +6.6%) | +1.6% (-6.8% to +17.8%) |
| Small | Compiled entry | +32.6% (+10.8% to +37.2%) | +19.2% (+5.7% to +32.2%) | +11.4% (+3.7% to +27.4%) |
| Stock | Complete call | +12.3% (-3.0% to +20.7%) | +1.6% (-2.3% to +7.6%) | +12.8% (+9.6% to +16.8%) |
| Stock | Compiled entry | +9.3% (-8.0% to +26.0%) | +9.1% (-2.8% to +17.4%) | +9.4% (-0.6% to +13.9%) |
| Large | Complete call | +14.6% (+8.0% to +18.3%) | +8.8% (-1.3% to +11.6%) | +9.2% (+6.7% to +11.1%) |
| Large | Compiled entry | +16.6% (+7.1% to +22.1%) | +1.8% (-0.9% to +10.2%) | +10.2% (+6.7% to +15.1%) |
