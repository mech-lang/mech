# MachSuite shifted packed vector experiment

The matched comparison uses `e6c5107c5c` and `4e1ee56b6d` against strict Clang 23.1.4 C on Apple M3.

There was no confirmed speedup at the primary or either alternate fixed address. Both alternate addresses showed losses for stock and large compiled entry and large complete calls. The existing published compiler remains at the parent.

The 30 optimization cases used all 48 scheduled matched blocks. The three Stencil 2D executables changed. All 629 release tests, 3,456 independent scalar comparisons, and 1,544 linked checks passed. Holdout stayed frozen.

| Optimization set | Previous Mech/C | Trial Mech/C | Speedup | Upper bound below 1× |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.244× | 1.254× | -0.8% | 7/30 |
| Compiled entry | 1.333× | 1.325× | +0.6% | 6/30 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.000× → 2.180× | -8.3% | 2.889× → 2.917× | -1.0% |
| Stencil 2D, stock | 2.140× → 2.175× | -1.6% | 2.509× → 2.541× | -1.3% |
| SpMV CRS, stock | 2.103× → 2.126× | -1.1% | 1.321× → 1.330× | -0.7% |
| MD Grid, small | 1.719× → 1.673× | +2.7% | 1.862× → 1.827× | +1.9% |
| SpMV ELLPACK, small | 1.641× → 1.668× | -1.6% | 1.774× → 1.774× | 0.0% |
| SpMV ELLPACK, large | 1.528× → 1.595× | -4.2% | 1.960× → 1.994× | -1.7% |
| SpMV CRS, small | 1.654× → 1.584× | +4.4% | 1.492× → 1.558× | -4.2% |
| Needleman–Wunsch, small | 1.582× → 1.582× | 0.0% | 1.811× → 1.766× | +2.6% |
| MD KNN, small | 1.602× → 1.575× | +1.7% | 1.401× → 1.416× | -1.0% |
| Radix Sort, small | 1.519× → 1.501× | +1.2% | 1.475× → 1.487× | -0.8% |
| Stencil 2D, large | 1.326× → 1.416× | -6.4% | 1.638× → 1.638× | 0.0% |
| MD Grid, large | 1.423× → 1.416× | +0.5% | 1.394× → 1.389× | +0.4% |
| Stencil 3D, large | 1.329× → 1.360× | -2.3% | 1.271× → 1.321× | -3.8% |
| Backprop, large | 1.350× → 1.349× | 0.0% | 1.048× → 1.048× | 0.0% |
| MD Grid, stock | 1.335× → 1.346× | -0.8% | 1.295× → 1.293× | +0.2% |
| Radix Sort, large | 1.316× → 1.300× | +1.3% | 1.329× → 1.329× | 0.0% |
| SpMV CRS, large | 1.234× → 1.239× | -0.4% | 1.582× → 1.438× | +10.0% |
| Radix Sort, stock | 1.179× → 1.189× | -0.8% | 1.223× → 1.221× | +0.2% |
| Merge Sort, small | 1.179× → 1.179× | 0.0% | 1.128× → 1.090× | +3.5% |
| Backprop, small | 1.118× → 1.139× | -1.8% | 1.380× → 1.116× | +23.7% |
| MD KNN, stock | 1.060× → 1.067× | -0.6% | 1.107× → 1.131× | -2.2% |
| Stencil 2D, small | 1.043× → 1.060× | -1.6% | 2.500× → 2.450× | +2.1% |
| Backprop, stock | 1.057× → 1.050× | +0.6% | 1.072× → 1.070× | +0.2% |
| MD KNN, large | 0.949× → 0.944× ✓ | +0.6% | 0.937× → 0.939× ✓ | -0.2% |
| Stencil 3D, small | 0.830× → 0.864× ✓ | -3.9% | 1.122× → 1.183× | -5.1% |
| Merge Sort, stock | 0.837× → 0.837× ✓ | 0.0% | 0.825× → 0.818× ✓ | +0.9% |
| Merge Sort, large | 0.781× → 0.784× ✓ | -0.4% | 0.771× → 0.772× ✓ | 0.0% |
| Stencil 3D, stock | 0.766× → 0.775× ✓ | -1.2% | 0.717× → 0.735× ✓ | -2.4% |
| Needleman–Wunsch, stock | 0.776× → 0.771× ✓ | +0.7% | 0.902× → 0.883× ✓ | +2.2% |
| Needleman–Wunsch, large | 0.690× → 0.697× ✓ | -1.0% | 0.794× → 0.810× ✓ | -2.0% |

## Executed vector loop

The full-group instructions below cover 24 results. Load bytes count operands in that loop. Arithmetic and stores were compared with the previous compiler, and every measured numerical helper matched its object bytes.

| Size | Instructions | Vector and scalar load bytes | Helper bytes |
| --- | ---: | ---: | ---: |
| Small | 119 → 129 | 240 → 100 | 1896 → 1972 |
| Stock | 123 → 130 | 240 → 100 | 1932 → 1988 |
| Large | 127 → 134 | 240 → 100 | 2072 → 2128 |

## Fixed placement diagnostics

Each measurement uses the same 48 matched blocks at its chosen addresses. The two alternate placements identify sensitivity apart from the primary links.

| Size | Boundary | Primary speedup and 95% interval | 0x2e00 | 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | -1.6% (-11.0% to +7.8%) | -10.7% (-14.7% to -6.1%) | -4.7% (-11.2% to +1.4%) |
| Small | Compiled entry | +2.1% (-6.8% to +8.1%) | +3.3% (-3.3% to +9.1%) | -3.6% (-8.8% to +3.6%) |
| Stock | Complete call | -1.6% (-8.1% to +5.5%) | -3.0% (-5.9% to +1.2%) | -1.8% (-4.1% to +2.9%) |
| Stock | Compiled entry | -1.3% (-5.2% to +6.3%) | -5.2% (-8.1% to -2.3%) | -6.1% (-8.0% to -4.3%) |
| Large | Complete call | -6.4% (-8.5% to +1.5%) | -3.6% (-5.0% to -1.4%) | -3.8% (-5.7% to -2.3%) |
| Large | Compiled entry | -0.0% (-6.4% to +2.0%) | -4.9% (-6.7% to -3.6%) | -4.7% (-6.5% to -3.2%) |
