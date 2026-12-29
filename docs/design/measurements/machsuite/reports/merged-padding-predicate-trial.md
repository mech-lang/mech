# Paired sparse-row padding predicate experiment

Previous compiler 3c59716bdd and trial af1efaf0f5 against strict Clang 23.1.4 C on Apple M3.

Restore the published sparse path. The primary stock complete-call gain did not reproduce at either alternate address. The small call and entry have supported losses at separate addresses, and stock entry loses 46.4% at one preselected offset.

All 30 optimization cases ran in 48 balanced matched blocks at both boundaries. All 628 focused tests, 186,648 direct input comparisons, both linked recovery suites, and original and decoded outputs for all 30 cases qualified. Only small and stock ELLPACK executables changed. The frozen holdout was left closed.

| Timing boundary | Previous Mech/C | Trial Mech/C | Speedup | Strict wins |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.175× | 1.183× | -0.7% | 8/30 |
| Compiled entry | 1.236× | 1.235× | +0.1% | 7/30 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 1.704× → 2.009× | -15.2% | 1.276× → 1.324× | -3.6% |
| Stencil 2D, stock | 1.939× → 1.946× | -0.3% | 2.410× → 2.385× | +1.0% |
| MD Grid, small | 2.100× → 1.740× | +20.7% | 1.538× → 1.587× | -3.1% |
| SpMV ELLPACK, stock | 1.814× → 1.710× | +6.1% | 2.010× → 1.990× | +1.0% |
| SpMV CRS, small | 1.635× → 1.635× | 0.0% | 1.537× → 1.629× | -5.6% |
| SpMV ELLPACK, small | 1.513× → 1.619× | -6.5% | 1.639× → 1.690× | -3.1% |
| Needleman–Wunsch, small | 1.539× → 1.548× | -0.6% | 1.735× → 1.728× | +0.4% |
| Radix Sort, small | 1.472× → 1.493× | -1.5% | 1.462× → 1.446× | +1.1% |
| MD KNN, small | 1.461× → 1.454× | +0.5% | 1.316× → 1.254× | +4.9% |
| SpMV ELLPACK, large | 1.252× → 1.331× | -5.9% | 1.461× → 1.570× | -7.0% |
| Stencil 3D, large | 1.303× → 1.315× | -1.0% | 1.299× → 1.290× | +0.7% |
| Stencil 2D, large | 1.310× → 1.313× | -0.3% | 1.515× → 1.521× | -0.4% |
| Radix Sort, large | 1.298× → 1.291× | +0.5% | 1.327× → 1.325× | +0.1% |
| MD Grid, stock | 1.194× → 1.262× | -5.4% | 1.194× → 1.149× | +3.9% |
| MD Grid, large | 1.229× → 1.235× | -0.4% | 1.212× → 1.201× | +1.0% |
| Merge Sort, small | 1.140× → 1.182× | -3.5% | 1.080× → 1.065× | +1.4% |
| Radix Sort, stock | 1.176× → 1.176× | 0.0% | 1.205× → 1.202× | +0.2% |
| SpMV CRS, large | 1.105× → 1.119× | -1.3% | 1.493× → 1.390× | +7.4% |
| Backprop, small | 1.068× → 1.060× | +0.7% | 1.063× → 1.068× | -0.4% |
| Backprop, stock | 1.031× → 1.032× | -0.1% | 1.030× → 1.029× | +0.1% |
| Backprop, large | 1.029× → 1.027× | +0.1% | 1.026× → 1.027× | -0.1% |
| Stencil 2D, small | 1.027× → 1.027× | 0.0% | 2.369× → 2.316× | +2.3% |
| MD KNN, stock | 0.914× → 0.897× ✓ | +1.9% | 0.947× → 0.927× ✓ | +2.1% |
| Stencil 3D, small | 0.888× → 0.880× ✓ | +0.9% | 1.184× → 1.184× | 0.0% |
| MD KNN, large | 0.833× → 0.846× ✓ | -1.6% | 0.740× → 0.734× ✓ | +0.8% |
| Merge Sort, stock | 0.834× → 0.842× ✓ | -0.9% | 0.807× → 0.800× ✓ | +0.9% |
| Needleman–Wunsch, stock | 0.796× → 0.798× ✓ | -0.3% | 0.890× → 0.888× ✓ | +0.2% |
| Merge Sort, large | 0.777× → 0.780× ✓ | -0.3% | 0.771× → 0.772× ✓ | -0.1% |
| Stencil 3D, stock | 0.738× → 0.740× ✓ | -0.2% | 0.699× → 0.707× ✓ | -1.2% |
| Needleman–Wunsch, large | 0.675× → 0.695× ✓ | -2.8% | 0.796× → 0.795× ✓ | +0.2% |

## Paired sparse-row padding predicate

The prefix ordering and raw suffix tests share one vector-to-scalar decision. A padded pair avoids both scalar extracts and the separate ordered branch. Its arithmetic and output words are identical. Rows with nonzero suffixes retain both prefix sums, and unordered carries use checked replay.

| Size | Reached row instructions | Dynamic branches | Indirect reads | Leaf bytes |
| --- | ---: | ---: | ---: | ---: |
| Small | 11,114 → 11,039 | 1,054 → 947 | 1,096 | 1568 → 1576 |
| Stock | 23,889 → 23,849 | 2,257 → 2,079 | 2,426 | 1196 → 1204 |

All four changed primary placements and the two alternate entry positions per changed size and boundary were audited against the corresponding emitted loop bytes. Alternate results use separate observations.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | -6.5% (-11.6% to +2.5%) | +6.3% (-3.1% to +14.3%) | -8.8% (-14.9% to -1.5%) |
| Small | Compiled entry | -3.1% (-9.8% to +5.9%) | -13.0% (-15.2% to -1.8%) | -0.9% (-11.8% to +9.8%) |
| Stock | Complete call | +6.1% (+1.4% to +13.3%) | +3.8% (-6.0% to +9.1%) | -3.9% (-11.1% to +1.7%) |
| Stock | Compiled entry | +1.0% (-11.8% to +39.8%) | -5.3% (-11.9% to +2.5%) | -46.4% (-52.0% to -39.6%) |

## Stock sparse leaf diagnostics

The complete sampled function words matched the timed workers. At the two periods the padding predicate’s SIMD-to-integer transfer took 13.0% and 13.5% of prior samples and 14.1% and 17.2% of trial samples. Those shares do not isolate a latency.

| Chronological quarter at entry offset 0x2e80 | Previous Mech/C | Trial Mech/C | Speedup |
| ---: | ---: | ---: | ---: |
| 1 | 1.964× | 3.117× | -37.0% |
| 2 | 1.764× | 3.019× | -41.6% |
| 3 | 1.530× | 2.879× | -46.9% |
| 4 | 1.467× | 2.715× | -46.0% |

The entry loss persists in each quarter at that address. The separate compiled-entry placement had a smaller, inconclusive loss. The timing diagnostics show address sensitivity. They do not determine one cause for the large loss.
