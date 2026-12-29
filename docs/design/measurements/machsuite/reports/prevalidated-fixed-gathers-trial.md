# Fixed sparse gather admission experiment

Previous compiler ba8e89e32c and trial fff90dd65e against strict Clang 23.1.4 C on Apple M3.

Full-span key validation removed the per-row bounds branches but produced no supported primary gain. Both fixed placements confirm the small losses and stock entry losses.

All 30 optimization cases ran in 48 balanced matched blocks at both boundaries. All 628 focused tests, 186,648 direct input comparisons, both linked recovery suites, and original and decoded outputs for all 30 cases qualified. Only the three ELLPACK executables changed. The frozen holdout was left closed.

| Timing boundary | Previous Mech/C | Trial Mech/C | Speedup | Strict wins |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.196× | 1.202× | -0.5% | 8/30 |
| Compiled entry | 1.252× | 1.268× | -1.3% | 6/30 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.853× → 2.211× | -16.2% | 2.376× → 2.241× | +6.0% |
| Stencil 2D, stock | 1.935× → 2.024× | -4.4% | 2.395× → 2.492× | -3.9% |
| SpMV CRS, stock | 2.030× → 1.830× | +10.9% | 1.240× → 1.241× | 0.0% |
| SpMV ELLPACK, small | 1.622× → 1.771× | -8.4% | 1.500× → 1.907× | -21.3% |
| MD Grid, small | 1.859× → 1.760× | +5.7% | 1.690× → 1.557× | +8.5% |
| SpMV CRS, small | 1.528× → 1.625× | -6.0% | 1.536× → 1.679× | -8.5% |
| Needleman–Wunsch, small | 1.648× → 1.602× | +2.9% | 1.775× → 1.775× | 0.0% |
| SpMV ELLPACK, large | 1.373× → 1.471× | -6.7% | 1.474× → 1.840× | -19.9% |
| Radix Sort, small | 1.450× → 1.469× | -1.3% | 1.453× → 1.478× | -1.7% |
| MD KNN, small | 1.479× → 1.464× | +1.0% | 1.278× → 1.293× | -1.2% |
| Stencil 2D, large | 1.345× → 1.337× | +0.6% | 1.539× → 1.547× | -0.5% |
| MD Grid, stock | 1.370× → 1.334× | +2.7% | 1.269× → 1.301× | -2.4% |
| Radix Sort, large | 1.312× → 1.309× | +0.2% | 1.324× → 1.320× | +0.3% |
| Stencil 3D, large | 1.314× → 1.300× | +1.1% | 1.300× → 1.294× | +0.4% |
| MD Grid, large | 1.221× → 1.242× | -1.7% | 1.227× → 1.228× | -0.1% |
| Radix Sort, stock | 1.178× → 1.182× | -0.3% | 1.230× → 1.230× | +0.1% |
| Merge Sort, small | 1.162× → 1.182× | -1.7% | 1.121× → 1.062× | +5.6% |
| Backprop, small | 1.099× → 1.102× | -0.3% | 1.082× → 1.091× | -0.8% |
| SpMV CRS, large | 1.279× → 1.096× | +16.7% | 1.517× → 1.468× | +3.3% |
| Backprop, stock | 1.052× → 1.054× | -0.1% | 1.054× → 1.053× | +0.2% |
| Backprop, large | 1.042× → 1.044× | -0.2% | 1.043× → 1.043× | 0.0% |
| Stencil 2D, small | 0.966× → 1.009× | -4.2% | 2.341× → 2.262× | +3.5% |
| MD KNN, stock | 0.884× → 0.881× ✓ | +0.3% | 0.966× → 0.978× | -1.2% |
| Stencil 3D, small | 0.864× → 0.864× ✓ | 0.0% | 1.231× → 1.192× | +3.2% |
| MD KNN, large | 0.848× → 0.843× ✓ | +0.6% | 0.746× → 0.749× ✓ | -0.4% |
| Merge Sort, stock | 0.831× → 0.826× ✓ | +0.6% | 0.800× → 0.806× ✓ | -0.7% |
| Needleman–Wunsch, stock | 0.792× → 0.796× ✓ | -0.5% | 0.867× → 0.875× ✓ | -1.0% |
| Merge Sort, large | 0.779× → 0.778× ✓ | +0.1% | 0.774× → 0.774× ✓ | 0.0% |
| Stencil 3D, stock | 0.726× → 0.742× ✓ | -2.1% | 0.687× → 0.692× ✓ | -0.7% |
| Needleman–Wunsch, large | 0.694× → 0.691× ✓ | +0.4% | 0.800× → 0.798× ✓ | +0.3% |

## Fixed sparse gather admission

One SIMD pass validates the initialized key span before the numerical leaf starts. A rejected span resumes normal source recovery. The admitted computation uses the same keys, weights, output bank and ordered arithmetic.

| Size | Key bounds branches in row code | Keys admitted | Scan groups | Leaf bytes |
| --- | ---: | ---: | ---: | ---: |
| Small | 14 → 0 | 2,470 | 154 | 1568 → 1508 |
| Stock | 10 → 0 | 4,940 | 308 | 1196 → 1236 |
| Large | 4 → 0 | 9,880 | 617 | 512 → 668 |

All six changed primary placements and the two alternate entry positions per changed size and boundary were audited against the corresponding emitted loop bytes. Alternate results use separate observations.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | -8.4% (-16.9% to -3.2%) | -8.5% (-15.9% to -2.8%) | -12.3% (-18.9% to -5.4%) |
| Small | Compiled entry | -21.3% (-25.7% to -13.9%) | -26.1% (-28.3% to -19.3%) | -14.6% (-21.8% to -7.4%) |
| Stock | Complete call | -16.2% (-20.0% to -9.5%) | -5.0% (-13.4% to +4.6%) | -22.7% (-26.9% to -16.9%) |
| Stock | Compiled entry | +6.0% (-12.5% to +26.5%) | -14.8% (-20.1% to -6.2%) | -27.5% (-33.9% to -21.1%) |
| Large | Complete call | -6.7% (-12.6% to +0.7%) | -9.7% (-16.0% to +12.7%) | -16.6% (-20.8% to -12.2%) |
| Large | Compiled entry | -19.9% (-24.3% to -12.7%) | -4.3% (-8.0% to +2.0%) | +3.6% (-17.4% to +15.0%) |
