# Shared sparse row tails

The trial remained local. Both stock complete-call comparisons at fixed entry addresses show a slowdown. All six primary comparisons are inconclusive. The accepted compiler is a1917dacaa. The holdout stayed sealed.

Compared a1917dacaa and a44e5ffedb against strict Clang 23.1.4 C on Apple M3 with 48 matched blocks per case and boundary.
Only the three CRS SpMV workers changed. All 30 optimization cases matched C in source and decoded form.
All 630 focused tests and 684 linked output, failure-origin and retry checks passed.

Both row spans are admitted before the first vector products. Two absolute cursors advance until either row ends. The longer row finishes its original ordered fold, and the compiler stores the two disjoint outputs together. A declined key check abandons the private result and replays the original source.

| Size | Reached instructions | Branches | Branches to recovery | Paired stores |
| --- | ---: | ---: | ---: | ---: |
| large | 39,900 → 39,051 | 6,319 → 5,955 | 1,850 → 1,498 | 0 → 494 |
| small | 8,828 → 8,675 | 1,472 → 1,442 | 343 → 303 | 0 → 105 |
| stock | 19,954 → 19,530 | 3,159 → 2,977 | 925 → 749 | 0 → 247 |

The exact paired-prefix guard address matches in 18 of 18 compared links. The leaf grows from 540 to 624 bytes and has no steady stack accesses. The trace verifies spans, control flow, store counts and reached arithmetic counts. Linked checks verify the result bits.

## Changed cases

| Size | Boundary | Primary Mech/C and speedup interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| stock | Complete call | 1.678× → 1.777×, -5.6% (-18.1% to +5.8%) | 1.325× → 2.042×, -35.1% (-45.5% to -22.2%) | 1.585× → 1.748×, -9.3% (-23.6% to -4.8%) |
| stock | Compiled entry | 1.509× → 1.557×, -3.1% (-22.1% to +22.9%) | 1.881× → 1.851×, +1.6% (-8.2% to +17.0%) | 1.806× → 1.748×, +3.3% (-4.8% to +18.2%) |
| small | Complete call | 1.682× → 1.761×, -4.5% (-9.7% to +4.8%) | 1.827× → 1.921×, -4.9% (-16.4% to +4.9%) | 1.876× → 1.907×, -1.6% (-12.3% to +6.0%) |
| small | Compiled entry | 1.536× → 1.607×, -4.4% (-9.7% to +4.6%) | 1.764× → 1.691×, +4.3% (-6.0% to +13.3%) | 1.759× → 1.740×, +1.1% (-8.2% to +15.5%) |
| large | Complete call | 1.095× → 1.191×, -8.0% (-17.6% to +10.2%) | 1.406× → 1.579×, -11.0% (-27.9% to +18.6%) | 1.069× → 1.084×, -1.4% (-22.7% to +21.4%) |
| large | Compiled entry | 1.451× → 1.597×, -9.1% (-31.8% to +23.2%) | 1.373× → 1.469×, -6.6% (-30.3% to +12.4%) | 2.021× → 2.114×, -4.4% (-23.1% to +38.8%) |

## Where execution samples went

Across all three sizes and two sampling intervals, the most sampled leaf instruction moved from the prefix key branch (13.3%–17.5% of entry samples) to the second row's paired prefix key load (11.9%–17.1%). The prefix still loads the same keys. These are sample shares.

## Stock CRS complete-call stage diagnostic

A separate 48-block run per placement adds a clock read before entry to both Mech workers. Their compiled root addresses and leaf and guard locations match within each pair. The instrumented leaf links have different absolute addresses from the uninstrumented links. The C control is unchanged. These comparisons are diagnostic.

| Entry offset | Marked complete-call Mech/C | Entry time change as a share of old complete call, 95% interval |
| --- | ---: | ---: |
| 0x2e00 | 2.356× → 1.772×, +33.0% (+18.1% to +41.8%) | -25.2% (-30.0% to -17.2%) |
| 0x2e80 | 1.610× → 1.805×, -10.8% (-17.5% to -5.7%) | +10.6% (+5.6% to +18.8%) |

In both marked comparisons, the effect was in compiled entry. The binding and reclamation intervals include zero. The sign differs between the two placements. This leaves the cause of the uninstrumented stock losses unresolved.

## All 30 optimization cases

Complete call geometric mean 1.144× → 1.155× (-1.0%). Upper 95% bound below 1× in 8/30 → 8/30.
Compiled entry geometric mean 1.172× → 1.185× (-1.1%). Upper 95% bound below 1× in 7/30 → 6/30.
Both boundaries 7/30 → 6/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.549× → 2.549× | 0.0% | 1.660× → 1.530× | +8.5% |
| Stencil 2D, stock | 2.025× → 2.051× | -1.2% | 2.367× → 2.417× | -2.1% |
| SpMV CRS, stock | 1.678× → 1.777× | -5.6% | 1.509× → 1.557× | -3.1% |
| SpMV CRS, small | 1.682× → 1.761× | -4.5% | 1.536× → 1.607× | -4.4% |
| SpMV ELLPACK, small | 1.689× → 1.649× | +2.4% | 1.701× → 1.859× | -8.5% |
| MD Grid, small | 1.691× → 1.581× | +7.0% | 1.386× → 1.454× | -4.7% |
| MD KNN, small | 1.437× → 1.500× | -4.2% | 1.252× → 1.299× | -3.6% |
| Radix Sort, small | 1.457× → 1.482× | -1.7% | 1.481× → 1.479× | +0.1% |
| SpMV ELLPACK, large | 1.315× → 1.370× | -4.0% | 1.488× → 1.500× | -0.8% |
| Stencil 3D, large | 1.318× → 1.360× | -3.1% | 1.304× → 1.325× | -1.6% |
| Needleman–Wunsch, small | 1.289× → 1.342× | -4.0% | 1.392× → 1.411× | -1.4% |
| Stencil 2D, large | 1.297× → 1.323× | -1.9% | 1.498× → 1.532× | -2.2% |
| Radix Sort, large | 1.298× → 1.293× | +0.4% | 1.322× → 1.330× | -0.6% |
| Merge Sort, small | 1.181× → 1.199× | -1.5% | 1.068× → 1.086× | -1.7% |
| SpMV CRS, large | 1.095× → 1.191× | -8.0% | 1.451× → 1.597× | -9.1% |
| Radix Sort, stock | 1.203× → 1.190× | +1.1% | 1.223× → 1.241× | -1.4% |
| MD Grid, stock | 1.239× → 1.140× | +8.6% | 1.166× → 1.124× | +3.8% |
| MD Grid, large | 1.097× → 1.097× | 0.0% | 1.099× → 1.031× | +6.6% |
| Stencil 2D, small | 1.010× → 1.047× | -3.5% | 2.223× → 2.306× | -3.6% |
| Backprop, small | 1.036× → 1.041× | -0.5% | 1.035× → 1.031× | +0.4% |
| Backprop, stock | 1.014× → 1.016× | -0.1% | 1.008× → 1.010× | -0.2% |
| Backprop, large | 1.010× → 1.012× | -0.2% | 1.010× → 1.011× | -0.1% |
| MD KNN, stock | 0.897× → 0.907× ✓ | -1.1% | 0.959× → 0.976× | -1.8% |
| Stencil 3D, small | 0.845× → 0.860× ✓ | -1.8% | 1.167× → 1.180× | -1.2% |
| Merge Sort, stock | 0.848× → 0.839× ✓ | +1.1% | 0.821× → 0.813× ✓ | +1.0% |
| MD KNN, large | 0.829× → 0.837× ✓ | -0.9% | 0.727× → 0.727× ✓ | 0.0% |
| Merge Sort, large | 0.777× → 0.776× ✓ | +0.1% | 0.772× → 0.774× ✓ | -0.2% |
| Stencil 3D, stock | 0.736× → 0.747× ✓ | -1.5% | 0.677× → 0.673× ✓ | +0.5% |
| Needleman–Wunsch, stock | 0.553× → 0.548× ✓ | +0.8% | 0.602× → 0.595× ✓ | +1.1% |
| Needleman–Wunsch, large | 0.448× → 0.446× ✓ | +0.5% | 0.460× → 0.462× ✓ | -0.5% |
