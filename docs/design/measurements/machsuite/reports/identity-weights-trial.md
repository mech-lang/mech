# Preselect broadcast weights at complete-row borders

Compared `8e1d980dc5` and `bfccc4e003` against strict Clang 23.1.4 C on Apple M3.

A weighted sum of two products can preserve its edge input by substituting one and zero in independent broadcast slots on the border only. Literal constants are unchanged. The row body retains ordered arithmetic and uses preselected weights instead of widening and selecting each output edge.
The fallback to the original word-width computation runs before publication on an out-of-range input. All 30 optimization cases passed the strict Clang check from original and decoded programs. The native shape tests cover 1,008 cases, with 1,832 linked status and recovery comparisons.
All changed cases have 48 paired blocks at each boundary in each of four matched placements. Counts below follow instruction replay on the frozen inputs.
Broad precursor. Preserve both supported gains under a one-border proof in the next candidate and keep the original two-border loop. Stock entry improves 0.529× → 0.509× (+3.80%, +1.50% to +6.41%) and large 0.920× → 0.901× (+2.11%, +0.54% to +3.77%). Small entry loses 6.50% (−10.33% to −3.72%). No complete-call change has a decisive interval. The 1,152 additional single-leaf pairs on identical buffers are diagnostics only. Small is about 8.7% faster on warm repeated invocations and inconclusive on evicted buffers. That is insufficient to justify the loss on the scored path. No holdout opened.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.368× → 2.648× | -10.6% | 2.774× → 2.406× | +15.3% |
| Stencil 2D, stock | 2.155× → 2.130× | +1.2% | 2.404× → 2.436× | -1.3% |
| SpMV CRS, stock | 1.612× → 1.724× | -6.5% | 1.638× → 1.609× | +1.8% |
| SpMV ELLPACK, small | 1.555× → 1.663× | -6.5% | 1.483× → 1.616× | -8.2% |
| SpMV CRS, small | 1.661× → 1.646× | +0.9% | 1.491× → 1.544× | -3.4% |
| MD Grid, small | 1.516× → 1.568× | -3.3% | 1.500× → 1.461× | +2.6% |
| Radix Sort, small | 1.501× → 1.539× | -2.5% | 1.459× → 1.483× | -1.6% |
| MD KNN, small | 1.550× → 1.528× | +1.4% | 1.235× → 1.273× | -3.0% |
| Needleman–Wunsch, small | 1.319× → 1.363× | -3.2% | 1.393× → 1.387× | +0.4% |
| Stencil 2D, large | 1.338× → 1.328× | +0.8% | 1.577× → 1.539× | +2.5% |
| Radix Sort, large | 1.297× → 1.292× | +0.4% | 1.323× → 1.317× | +0.5% |
| SpMV ELLPACK, large | 1.259× → 1.265× | -0.4% | 2.030× → 2.095× | -3.1% |
| SpMV CRS, large | 1.463× → 1.202× | +21.8% | 1.494× → 1.617× | -7.6% |
| Radix Sort, stock | 1.191× → 1.175× | +1.3% | 1.223× → 1.227× | -0.4% |
| MD Grid, stock | 1.188× → 1.171× | +1.5% | 1.165× → 1.161× | +0.4% |
| Stencil 2D, small | 1.009× → 1.037× | -2.6% | 2.361× → 2.306× | +2.4% |
| Backprop, small | 0.988× → 0.986× ✓ | +0.2% | 0.979× → 0.979× ✓ | 0.0% |
| MD Grid, large | 0.977× → 0.974× ✓ | +0.3% | 0.964× → 0.964× ✓ | 0.0% |
| Backprop, stock | 0.952× → 0.953× ✓ | -0.1% | 0.947× → 0.949× ✓ | -0.1% |
| Backprop, large | 0.949× → 0.947× ✓ | +0.2% | 0.947× → 0.948× ✓ | -0.1% |
| Stencil 3D, large | 0.942× → 0.944× ✓ | -0.2% | 0.920× → 0.885× ✓ | +3.9% |
| Merge Sort, small | 0.906× → 0.938× ✓ | -3.4% | 0.825× → 0.837× ✓ | -1.4% |
| MD KNN, large | 0.840× → 0.860× ✓ | -2.4% | 0.807× → 0.804× ✓ | +0.4% |
| Stencil 3D, small | 0.881× → 0.830× ✓ | +6.2% | 1.105× → 1.211× | -8.7% |
| MD KNN, stock | 0.821× → 0.800× ✓ | +2.7% | 0.908× → 0.913× ✓ | -0.6% |
| Merge Sort, stock | 0.581× → 0.587× ✓ | -1.1% | 0.554× → 0.552× ✓ | +0.4% |
| Stencil 3D, stock | 0.574× → 0.568× ✓ | +1.1% | 0.526× → 0.498× ✓ | +5.6% |
| Needleman–Wunsch, stock | 0.556× → 0.554× ✓ | +0.2% | 0.611× → 0.607× ✓ | +0.6% |
| Merge Sort, large | 0.514× → 0.510× ✓ | +0.8% | 0.505× → 0.506× ✓ | 0.0% |
| Needleman–Wunsch, large | 0.443× → 0.444× ✓ | -0.2% | 0.457× → 0.456× ✓ | +0.4% |


## Stencil 3D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| stencil3d/small | Complete call | 0.881× → 0.830× | +6.2% (-1.8% to +16.8%) | -2.8% (-7.5% to +7.6%) | -9.1% (-18.0% to -1.7%) | +12.0% (+2.4% to +17.1%) | +1.3% (-2.9% to +5.4%) |
| stencil3d/small | Compiled entry | 1.105× → 1.211× | -8.7% (-14.9% to -3.4%) | 0.0% (-9.1% to +6.7%) | -1.1% (-9.6% to +4.5%) | -15.4% (-20.7% to -8.6%) | -6.5% (-10.3% to -3.7%) |
| stencil3d/stock | Complete call | 0.574× → 0.568× | +1.1% (-2.8% to +4.9%) | +1.3% (-2.1% to +3.8%) | -0.3% (-3.9% to +3.8%) | +1.3% (-2.9% to +6.6%) | +0.9% (-1.0% to +2.9%) |
| stencil3d/stock | Compiled entry | 0.526× → 0.498× | +5.6% (-0.3% to +11.9%) | +0.6% (-3.7% to +5.3%) | +8.9% (+4.2% to +11.8%) | +0.3% (-3.2% to +6.7%) | +3.8% (+1.5% to +6.4%) |
| stencil3d/large | Complete call | 0.942× → 0.944× | -0.2% (-2.7% to +2.7%) | +3.1% (+0.1% to +5.8%) | +0.1% (-4.6% to +4.0%) | +3.7% (-0.4% to +7.1%) | +1.7% (-0.3% to +3.3%) |
| stencil3d/large | Compiled entry | 0.920× → 0.885× | +3.9% (0.0% to +6.9%) | +1.8% (-0.2% to +4.9%) | 0.0% (-4.2% to +4.2%) | +2.8% (0.0% to +5.6%) | +2.1% (+0.5% to +3.8%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| stencil3d/small | Complete call | 0.856× | 0.845× | +1.3% (-2.9% to +5.4%) | 0.867× |
| stencil3d/small | Compiled entry | 1.145× | 1.224× | -6.5% (-10.3% to -3.7%) | 1.268× |
| stencil3d/stock | Complete call | 0.594× | 0.589× | +0.9% (-1.0% to +2.9%) | 0.598× |
| stencil3d/stock | Compiled entry | 0.529× | 0.509× | +3.8% (+1.5% to +6.4%) | 0.518× |
| stencil3d/large | Complete call | 0.963× | 0.947× | +1.7% (-0.3% to +3.3%) | 0.961× |
| stencil3d/large | Compiled entry | 0.920× | 0.901× | +2.1% (+0.5% to +3.8%) | 0.915× |

## Complete rows

| Case | Reached instructions | Edge-only widenings | Result cells written | Packed bytes read |
| --- | ---: | ---: | ---: | ---: |
| stencil3d/small | 11,646 → 10,512 | 392 → 0 | 2,048 → 2,048 | 9,856 → 9,856 |
| stencil3d/stock | 84,614 → 79,424 | 1,800 → 0 | 16,384 → 16,384 | 88,320 → 88,320 |
| stencil3d/large | 194,381 → 185,983 | 2,888 → 0 | 38,400 → 38,400 | 211,584 → 211,584 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.074× → 1.077× |
| Compiled entry | 1.132× → 1.134× |

Cases below the unrounded upper 95% bound at both boundaries went from 13/30 to 13/30.
