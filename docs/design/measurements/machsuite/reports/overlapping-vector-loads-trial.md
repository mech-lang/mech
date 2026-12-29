# MachSuite shifted packed vector experiment

The matched comparison uses `e6c5107c5c` and `08f1e5fbe7` against strict Clang 23.1.4 C on Apple M3.

The primary schedule found no supported speedup, while large compiled entry was slower at all three placements and stock complete calls regressed in the primary comparison. The published compiler stays at the parent.

The 30 optimization cases used all 48 scheduled matched blocks. The three Stencil 2D executables changed. All 629 release tests, 3,456 independent scalar comparisons, and 1,544 linked checks passed. Holdout stayed frozen.

| Optimization set | Previous Mech/C | Trial Mech/C | Speedup | Upper bound below 1× |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.210× | 1.224× | -1.1% | 7/30 |
| Compiled entry | 1.307× | 1.296× | +0.8% | 6/30 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 1.994× → 2.081× | -4.2% | 2.417× → 2.442× | -1.0% |
| SpMV CRS, stock | 1.816× → 1.968× | -7.7% | 1.255× → 1.161× | +8.1% |
| SpMV ELLPACK, stock | 1.917× → 1.883× | +1.8% | 2.752× → 2.733× | +0.7% |
| SpMV ELLPACK, small | 1.629× → 1.685× | -3.4% | 1.787× → 1.733× | +3.1% |
| SpMV CRS, small | 1.576× → 1.651× | -4.6% | 1.672× → 1.633× | +2.4% |
| MD Grid, small | 1.713× → 1.617× | +5.9% | 1.665× → 1.774× | -6.1% |
| Needleman–Wunsch, small | 1.480× → 1.572× | -5.9% | 1.739× → 1.723× | +0.9% |
| MD Grid, stock | 1.341× → 1.522× | -11.9% | 1.295× → 1.259× | +2.9% |
| MD KNN, small | 1.579× → 1.500× | +5.2% | 1.318× → 1.288× | +2.4% |
| Radix Sort, small | 1.469× → 1.488× | -1.3% | 1.444× → 1.451× | -0.5% |
| SpMV ELLPACK, large | 1.473× → 1.450× | +1.5% | 1.886× → 1.964× | -4.0% |
| Radix Sort, large | 1.318× → 1.334× | -1.2% | 1.333× → 1.337× | -0.3% |
| Stencil 2D, large | 1.305× → 1.326× | -1.5% | 1.543× → 1.586× | -2.7% |
| Backprop, large | 1.333× → 1.322× | +0.8% | 1.042× → 1.044× | -0.2% |
| Stencil 3D, large | 1.301× → 1.299× | +0.2% | 1.296× → 1.302× | -0.5% |
| MD Grid, large | 1.362× → 1.271× | +7.2% | 1.329× → 1.326× | +0.2% |
| Merge Sort, small | 1.169× → 1.206× | -3.1% | 1.111× → 1.074× | +3.4% |
| Radix Sort, stock | 1.191× → 1.176× | +1.3% | 1.217× → 1.219× | -0.1% |
| SpMV CRS, large | 1.074× → 1.113× | -3.5% | 1.399× → 1.370× | +2.1% |
| Backprop, small | 1.082× → 1.092× | -1.0% | 1.318× → 1.218× | +8.2% |
| Stencil 2D, small | 1.018× → 1.064× | -4.3% | 2.556× → 2.500× | +2.2% |
| Backprop, stock | 1.044× → 1.043× | +0.1% | 1.045× → 1.051× | -0.5% |
| MD KNN, stock | 1.036× → 1.010× | +2.6% | 1.087× → 1.070× | +1.6% |
| MD KNN, large | 0.897× → 0.917× ✓ | -2.3% | 0.892× → 0.891× ✓ | +0.1% |
| Stencil 3D, small | 0.849× → 0.863× ✓ | -1.7% | 1.230× → 1.190× | +3.4% |
| Merge Sort, stock | 0.842× → 0.836× ✓ | +0.6% | 0.814× → 0.825× ✓ | -1.3% |
| Merge Sort, large | 0.806× → 0.807× ✓ | -0.1% | 0.793× → 0.794× ✓ | -0.1% |
| Needleman–Wunsch, stock | 0.780× → 0.787× ✓ | -0.9% | 0.874× → 0.875× ✓ | -0.2% |
| Stencil 3D, stock | 0.734× → 0.728× ✓ | +0.9% | 0.697× → 0.694× ✓ | +0.5% |
| Needleman–Wunsch, large | 0.690× → 0.695× ✓ | -0.7% | 0.792× → 0.782× ✓ | +1.3% |

## Executed vector loop

The full-group instructions below cover 24 results. Load bytes count operands in that loop. Arithmetic and stores were compared with the previous compiler, and every measured numerical helper matched its object bytes.

| Size | Instructions | Vector and scalar load bytes | Helper bytes |
| --- | ---: | ---: | ---: |
| Small | 119 → 120 | 240 → 160 | 1896 → 2364 |
| Stock | 123 → 120 | 240 → 160 | 1932 → 1920 |
| Large | 127 → 122 | 240 → 160 | 2072 → 2052 |

## Fixed placement diagnostics

Each measurement uses the same 48 matched blocks at its chosen addresses. The two alternate placements identify sensitivity apart from the primary links.

| Size | Boundary | Primary speedup and 95% interval | 0x2e00 | 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | -4.3% (-8.3% to +1.8%) | -10.0% (-16.1% to -3.3%) | -0.0% (-5.6% to +3.4%) |
| Small | Compiled entry | +2.2% (-8.5% to +8.9%) | -2.2% (-9.2% to +4.4%) | -9.9% (-14.9% to +3.4%) |
| Stock | Complete call | -4.2% (-8.5% to -0.3%) | -0.6% (-3.7% to +1.2%) | -1.8% (-5.3% to +1.5%) |
| Stock | Compiled entry | -1.0% (-5.3% to +1.4%) | -2.4% (-6.1% to +1.4%) | -3.0% (-5.4% to -0.0%) |
| Large | Complete call | -1.5% (-3.3% to +0.3%) | -1.8% (-3.7% to -1.0%) | -3.7% (-4.9% to -1.5%) |
| Large | Compiled entry | -2.7% (-4.7% to -0.8%) | -2.1% (-3.8% to -0.3%) | -3.7% (-4.9% to -2.4%) |
