# MD Grid packed neighbor spans experiment

Previous compiler 16702c159e and trial 68ce035933 against strict Clang 23.1.4 C on Apple M3.

Small compiled entry regressed by 19.1% in the primary run. Preserve the stock and large gains in a narrower candidate that keeps the previous small object.

All 30 optimization cases ran in 48 balanced matched blocks at both boundaries. All 628 focused tests, 192,000 direct input comparisons, 222 linked recovery comparisons, and original and decoded outputs for all 30 cases qualified. Three MD Grid objects changed. The frozen holdout was left closed.

| Timing boundary | Previous Mech/C | Trial Mech/C | Speedup | Strict wins |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.210× | 1.187× | +1.9% | 8/30 |
| Compiled entry | 1.284× | 1.286× | -0.1% | 6/30 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 1.994× → 2.048× | -2.6% | 2.460× → 2.445× | +0.6% |
| MD Grid, small | 2.046× → 1.981× | +3.3% | 1.549× → 1.913× | -19.1% |
| SpMV ELLPACK, stock | 1.900× → 1.893× | +0.4% | 2.584× → 2.601× | -0.7% |
| SpMV CRS, stock | 1.636× → 1.656× | -1.2% | 1.409× → 1.336× | +5.4% |
| SpMV CRS, small | 1.588× → 1.561× | +1.7% | 1.750× → 1.634× | +7.1% |
| Needleman–Wunsch, small | 1.590× → 1.545× | +2.9% | 1.821× → 1.839× | -1.0% |
| MD KNN, small | 1.524× → 1.510× | +0.9% | 1.306× → 1.358× | -3.8% |
| SpMV ELLPACK, small | 1.588× → 1.500× | +5.9% | 1.745× → 1.780× | -1.9% |
| Radix Sort, small | 1.477× → 1.454× | +1.6% | 1.454× → 1.451× | +0.2% |
| Stencil 2D, large | 1.334× → 1.362× | -2.1% | 1.610× → 1.619× | -0.5% |
| SpMV ELLPACK, large | 1.271× → 1.354× | -6.2% | 1.514× → 1.520× | -0.4% |
| Radix Sort, large | 1.330× → 1.320× | +0.8% | 1.326× → 1.327× | 0.0% |
| MD Grid, stock | 1.383× → 1.306× | +5.9% | 1.432× → 1.353× | +5.8% |
| Stencil 3D, large | 1.328× → 1.273× | +4.3% | 1.282× → 1.314× | -2.5% |
| MD Grid, large | 1.275× → 1.253× | +1.8% | 1.263× → 1.113× | +13.4% |
| Merge Sort, small | 1.212× → 1.212× | 0.0% | 1.132× → 1.120× | +1.0% |
| Radix Sort, stock | 1.193× → 1.182× | +0.9% | 1.236× → 1.235× | +0.1% |
| SpMV CRS, large | 1.439× → 1.130× | +27.3% | 1.542× → 1.739× | -11.3% |
| Backprop, small | 1.105× → 1.129× | -2.2% | 1.088× → 1.089× | -0.1% |
| Backprop, stock | 1.057× → 1.059× | -0.1% | 1.090× → 1.053× | +3.5% |
| Backprop, large | 1.043× → 1.045× | -0.1% | 1.056× → 1.048× | +0.8% |
| Stencil 2D, small | 1.076× → 1.009× | +6.6% | 2.136× → 2.091× | +2.2% |
| MD KNN, stock | 0.918× → 0.902× ✓ | +1.8% | 0.997× → 0.983× | +1.4% |
| MD KNN, large | 0.863× → 0.855× ✓ | +1.0% | 0.763× → 0.770× ✓ | -0.9% |
| Merge Sort, stock | 0.835× → 0.836× ✓ | -0.1% | 0.819× → 0.812× ✓ | +0.8% |
| Stencil 3D, small | 0.877× → 0.816× ✓ | +7.5% | 1.238× → 1.200× | +3.2% |
| Merge Sort, large | 0.787× → 0.784× ✓ | +0.5% | 0.777× → 0.780× ✓ | -0.4% |
| Needleman–Wunsch, stock | 0.781× → 0.775× ✓ | +0.8% | 0.872× → 0.880× ✓ | -0.8% |
| Stencil 3D, stock | 0.735× → 0.742× ✓ | -1.0% | 0.690× → 0.700× ✓ | -1.4% |
| Needleman–Wunsch, large | 0.700× → 0.688× ✓ | +1.7% | 0.798× → 0.799× ✓ | -0.2% |

## Packed MD Grid neighbor spans

A repeat visit to the same read-only schedule packs its initialized cursor streams into one contiguous range. The original schedule remains available on the first visit, in owned calls and when scratch capacity would be exceeded. Inputs copied through scratch retain bit patterns, and the active terms enter each sum in order.

| Size | Range visits before → packed | Scalar members before → packed | Interactions | Stack frame bytes |
| --- | ---: | ---: | ---: | ---: |
| Small | 1,194 → 411 | 863 → 373 | 4,139 | 1088 → 7648 |
| Stock | 3,964 → 1,192 | 2,388 → 962 | 15,722 | 1088 → 7632 |
| Large | 15,311 → 4,681 | 8,781 → 3,413 | 57,691 | 1088 → 7632 |

The visit counts are derived from the fixture and the reached paths. The raw timings and sampling reports remain separate.

All six primary placements and the two alternate entry positions per size and boundary were audited against the corresponding emitted loop bytes. Alternate results use separate observations.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | +3.3% (-7.1% to +19.5%) | +8.1% (-13.5% to +22.3%) | -3.3% (-15.1% to +11.0%) |
| Small | Compiled entry | -19.1% (-25.1% to -3.0%) | -13.9% (-23.6% to +0.7%) | -1.6% (-13.5% to +15.4%) |
| Stock | Complete call | +5.9% (-6.4% to +25.2%) | +3.1% (-7.5% to +18.0%) | -1.2% (-13.5% to +10.7%) |
| Stock | Compiled entry | +5.8% (+1.9% to +20.9%) | +12.6% (+1.9% to +21.0%) | -9.9% (-14.0% to +6.2%) |
| Large | Complete call | +1.8% (+0.7% to +3.2%) | +1.9% (-7.0% to +9.2%) | +0.2% (-4.8% to +7.1%) |
| Large | Compiled entry | +13.4% (+2.4% to +17.9%) | +3.6% (-1.2% to +9.0%) | +3.4% (-2.7% to +10.6%) |
