# Checked CSR numerical loop at e96afc7935

Retain e60213bc77. The bank validation regressed stock CRS compiled entry in the primary and both fixed-entry comparisons. Large entry also lost in the primary. The arithmetic loop is shorter and the checked recovery matches, but total issued work increased across all three sizes. The holdout stayed sealed.

Fresh comparison to e60213bc77 on Apple M3 with strict Clang 23.1.4 C.
All 30 fixtures qualified in original and decoded forms. All 631 focused checks and 1,356 linked replays pass, including allocation counts, failure origin, untouched output on refusal, and exact visible words. Selection precedes all holdout work.

The compiler checks initialized immutable offset and key banks before a numerical loop that maintains one ordered scalar accumulator per row. The checked fallback keeps the same private result allocation when a bank-wide proof fails. Each memory access in the fast loop is covered by the original read loans and the successful explicit bank checks.

| CRS size | Reached leaf instructions | Reached branches | Numerical gathers | Tight scalar dot instructions |
| --- | ---: | ---: | ---: | ---: |
| small | 8,828 → 9,465 | 1,472 → 1,497 | 647 | 10 → 7 |
| stock | 19,954 → 22,113 | 3,159 → 3,415 | 1,666 | 10 → 7 |
| large | 39,900 → 46,177 | 6,319 → 6,833 | 3,332 | 10 → 7 |

The leaf counts include the scans and row controls.

| CRS size | Boundary | Primary Mech/C and speedup | Same entry 0x2e00 | Same entry 0x2e80 | Same hottest scalar loop start |
| --- | --- | --- | --- | --- | --- |
| stock | Compiled entry | 1.759× → 2.038×, -13.7% (-20.1% to -6.2%) | 1.588× → 2.118×, -25.0% (-32.0% to -15.7%) | 1.657× → 2.176×, -23.9% (-29.3% to -18.1%) | 1.736× → 2.189×, -20.7% (-29.5% to -9.7%) |
| large | Compiled entry | 1.075× → 1.940×, -44.6% (-53.1% to -27.7%) | 2.007× → 2.102×, -4.6% (-17.5% to +22.6%) | 1.876× → 1.904×, -1.4% (-26.8% to +17.0%) | 1.262× → 1.952×, -35.3% (-43.4% to -28.1%) |
| small | Compiled entry | 1.704× → 1.833×, -7.1% (-13.0% to +3.1%) | 1.754× → 1.860×, -5.7% (-16.4% to +2.0%) | 1.833× → 1.796×, +2.1% (-10.0% to +9.4%) | 1.608× → 1.608×, 0.0% (-11.3% to +5.8%) |
| small | Complete call | 1.606× → 1.719×, -6.6% (-13.0% to +1.7%) | 1.629× → 1.800×, -9.5% (-16.9% to 0.0%) | 1.706× → 2.030×, -16.0% (-21.3% to -5.5%) | 1.697× → 1.788×, -5.1% (-11.7% to +3.4%) |
| stock | Complete call | 1.619× → 1.683×, -3.8% (-14.1% to +5.7%) | 1.958× → 1.818×, +7.7% (-3.5% to +19.2%) | 1.801× → 1.936×, -7.0% (-17.1% to +10.7%) | 1.644× → 2.025×, -18.8% (-23.5% to -13.3%) |
| large | Complete call | 1.227× → 1.541×, -20.4% (-29.8% to -5.6%) | 1.391× → 1.517×, -8.3% (-26.9% to +5.6%) | 1.198× → 1.931×, -38.0% (-46.1% to -26.4%) | 1.138× → 1.325×, -14.1% (-32.2% to -2.7%) |

The primary and alternate layouts each contribute equally to the following diagnostic.
Sampling stays paired within each layout.

| CRS size | Boundary | Speedup and 95% interval |
| --- | --- | --- |
| small | Complete call | -10.8% (-14.5% to -5.1%) |
| small | Compiled entry | -3.6% (-9.6% to +0.3%) |
| stock | Complete call | -1.2% (-7.5% to +6.2%) |
| stock | Compiled entry | -21.0% (-24.7% to -16.6%) |
| large | Complete call | -23.2% (-30.4% to -15.6%) |
| large | Compiled entry | -19.5% (-28.8% to -8.5%) |

## Optimization set

Complete call geometric mean 1.119× → 1.133× (-1.2%). Upper 95% bound below 1× in 8/30 → 8/30.
Compiled entry geometric mean 1.175× → 1.215× (-3.3%). Upper 95% bound below 1× in 7/30 → 7/30.
Both boundaries 7/30 → 6/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.062× → 2.055× | +0.3% | 2.393× → 2.450× | -2.3% |
| SpMV ELLPACK, stock | 1.783× → 1.900× | -6.1% | 1.821× → 1.821× | 0.0% |
| SpMV CRS, small | 1.606× → 1.719× | -6.6% | 1.704× → 1.833× | -7.1% |
| SpMV CRS, stock | 1.619× → 1.683× | -3.8% | 1.759× → 2.038× | -13.7% |
| SpMV ELLPACK, small | 1.648× → 1.577× | +4.5% | 1.579× → 1.736× | -9.1% |
| SpMV CRS, large | 1.227× → 1.541× | -20.4% | 1.075× → 1.940× | -44.6% |
| MD KNN, small | 1.436× → 1.507× | -4.7% | 1.252× → 1.275× | -1.8% |
| Radix Sort, small | 1.510× → 1.495× | +1.0% | 1.419× → 1.455× | -2.4% |
| MD Grid, small | 1.552× → 1.403× | +10.6% | 1.378× → 1.373× | +0.4% |
| SpMV ELLPACK, large | 1.309× → 1.335× | -2.0% | 1.392× → 1.357× | +2.6% |
| Stencil 2D, large | 1.313× → 1.323× | -0.8% | 1.508× → 1.515× | -0.4% |
| Stencil 3D, large | 1.278× → 1.301× | -1.7% | 1.286× → 1.263× | +1.9% |
| Radix Sort, large | 1.312× → 1.297× | +1.2% | 1.337× → 1.324× | +1.0% |
| MD Grid, stock | 1.300× → 1.246× | +4.3% | 1.189× → 1.204× | -1.2% |
| Radix Sort, stock | 1.176× → 1.175× | +0.1% | 1.235× → 1.226× | +0.7% |
| Merge Sort, small | 1.159× → 1.153× | +0.5% | 1.086× → 1.083× | +0.3% |
| Needleman–Wunsch, small | 1.141× → 1.127× | +1.2% | 1.346× → 1.376× | -2.2% |
| MD Grid, large | 1.099× → 1.101× | -0.2% | 1.091× → 1.089× | +0.2% |
| Backprop, small | 1.035× → 1.035× | 0.0% | 1.031× → 1.028× | +0.2% |
| Backprop, stock | 1.003× → 1.002× | +0.1% | 1.000× → 1.000× | 0.0% |
| Backprop, large | 1.000× → 1.001× | 0.0% | 1.000× → 0.998× ✓ | +0.2% |
| Stencil 2D, small | 1.017× → 1.000× | +1.8% | 2.528× → 2.417× | +4.6% |
| Stencil 3D, small | 0.853× → 0.897× ✓ | -4.9% | 1.224× → 1.290× | -5.1% |
| MD KNN, large | 0.865× → 0.872× ✓ | -0.9% | 0.799× → 0.796× ✓ | +0.4% |
| Merge Sort, stock | 0.847× → 0.852× ✓ | -0.6% | 0.822× → 0.821× ✓ | +0.2% |
| MD KNN, stock | 0.790× → 0.821× ✓ | -3.8% | 0.912× → 0.972× | -6.1% |
| Merge Sort, large | 0.781× → 0.781× ✓ | 0.0% | 0.774× → 0.771× ✓ | +0.3% |
| Stencil 3D, stock | 0.737× → 0.740× ✓ | -0.4% | 0.682× → 0.682× ✓ | 0.0% |
| Needleman–Wunsch, stock | 0.539× → 0.540× ✓ | -0.1% | 0.603× → 0.600× ✓ | +0.4% |
| Needleman–Wunsch, large | 0.437× → 0.439× ✓ | -0.3% | 0.452× → 0.455× ✓ | -0.5% |
