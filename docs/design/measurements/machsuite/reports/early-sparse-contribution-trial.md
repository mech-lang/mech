# Early checked SpMV CRS contributions

Compared `8ea848cc3d` and `31e92d49f4` against strict Clang 23.1.4 C on Apple M3.

The adjacent-row emitter checks the first two keys, gathers their inputs and computes the first ordered product and sum before checking the next two keys. The published four-key guard and the earlier split candidate reach their first additions eight and eleven instructions after the first branch. This candidate reaches them after five.
Both rows remain private until their ordered tails finish. Each gather is guarded, and the trace observes the same non-stack reads and stores. Each full call reaches three more instructions. The 27 other numerical objects are byte-identical.
All 30 original and decoded optimization cases match strict Clang C. The 634 native tests and 750 linked comparisons pass. The linked checks include bad values at each guarded key, allocation denial, retries and exact result bytes.
At fixed offset 0x2e00, instrumented stock native execution adds 13.8% of the baseline complete-call time (95% +9.1% to +22.4%). At 0x2e80 the native interval includes zero. Binding and reclamation intervals include zero at both offsets. The clocks change the link; the leaf instructions and compared within-page placements are verified.
With the exact leaves sharing the same data and output addresses in one process, both hot-loop placements confirm a stock warm gain of 3.1–3.4%. The original split already gains 2.7–3.0% there. The separate stage measurement locates the repeatable loss inside the linked native entry.
Stock entry improves by 11.2% across four preplanned placements while its complete call loses 12.6%. Keep the revised schedule locally for a targeted repair to the measured native execution loss. The published compiler stays at 8ea848cc3d and the holdout stays sealed.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.118× → 3.203× | -2.6% | 3.081× → 3.041× | +1.3% |
| Stencil 2D, stock | 1.970× → 2.024× | -2.6% | 2.388× → 2.404× | -0.7% |
| MD Grid, small | 1.802× → 1.766× | +2.0% | 1.425× → 1.431× | -0.4% |
| SpMV CRS, stock | 2.016× → 1.760× | +14.5% | 1.757× → 1.645× | +6.8% |
| SpMV CRS, small | 1.680× → 1.694× | -0.9% | 1.587× → 1.569× | +1.1% |
| SpMV ELLPACK, small | 1.547× → 1.613× | -4.1% | 1.703× → 1.718× | -0.9% |
| MD KNN, small | 1.472× → 1.535× | -4.1% | 1.309× → 1.250× | +4.7% |
| Radix Sort, small | 1.487× → 1.507× | -1.3% | 1.471× → 1.473× | -0.1% |
| SpMV CRS, large | 1.119× → 1.429× | -21.7% | 1.192× → 1.119× | +6.5% |
| Needleman–Wunsch, small | 1.336× → 1.346× | -0.7% | 1.472× → 1.439× | +2.3% |
| Stencil 2D, large | 1.326× → 1.345× | -1.4% | 1.548× → 1.542× | +0.4% |
| SpMV ELLPACK, large | 1.287× → 1.319× | -2.4% | 2.017× → 1.897× | +6.4% |
| Radix Sort, large | 1.281× → 1.314× | -2.5% | 1.309× → 1.308× | +0.1% |
| MD Grid, stock | 1.306× → 1.230× | +6.2% | 1.187× → 1.162× | +2.2% |
| Merge Sort, small | 1.195× → 1.204× | -0.7% | 1.115× → 1.109× | +0.5% |
| Stencil 3D, large | 1.179× → 1.185× | -0.5% | 1.126× → 1.100× | +2.4% |
| Radix Sort, stock | 1.187× → 1.179× | +0.7% | 1.218× → 1.217× | +0.1% |
| MD Grid, large | 1.085× → 1.092× | -0.7% | 1.094× → 1.091× | +0.3% |
| Stencil 2D, small | 1.000× → 1.036× | -3.5% | 2.051× → 2.050× | 0.0% |
| Backprop, small | 0.987× → 0.984× ✓ | +0.3% | 0.976× → 0.978× ✓ | -0.2% |
| Backprop, stock | 0.952× → 0.951× ✓ | +0.1% | 0.948× → 0.948× ✓ | -0.1% |
| Backprop, large | 0.949× → 0.948× ✓ | +0.1% | 0.946× → 0.948× ✓ | -0.1% |
| Stencil 3D, small | 0.862× → 0.891× ✓ | -3.3% | 1.212× → 1.225× | -1.0% |
| Merge Sort, stock | 0.844× → 0.838× ✓ | +0.7% | 0.828× → 0.829× ✓ | -0.1% |
| MD KNN, large | 0.823× → 0.828× ✓ | -0.6% | 0.797× → 0.785× ✓ | +1.5% |
| MD KNN, stock | 0.793× → 0.815× ✓ | -2.6% | 0.972× → 0.947× ✓ | +2.6% |
| Merge Sort, large | 0.782× → 0.784× ✓ | -0.3% | 0.779× → 0.775× ✓ | +0.5% |
| Stencil 3D, stock | 0.683× → 0.708× ✓ | -3.5% | 0.614× → 0.620× ✓ | -1.1% |
| Needleman–Wunsch, stock | 0.536× → 0.540× ✓ | -0.8% | 0.604× → 0.594× ✓ | +1.8% |
| Needleman–Wunsch, large | 0.446× → 0.445× ✓ | +0.2% | 0.462× → 0.461× ✓ | +0.2% |


## SpMV CRS placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Size | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| small | Complete call | 1.680× → 1.694× | -0.9% (-10.1% to +5.5%) | 0.0% (-8.1% to +7.0%) | -3.0% (-8.3% to +9.9%) | +1.7% (-5.0% to +11.7%) | -0.6% (-4.1% to +4.3%) |
| small | Compiled entry | 1.587× → 1.569× | +1.1% (-5.4% to +9.6%) | -4.3% (-13.7% to +2.2%) | -6.4% (-12.2% to +4.5%) | +1.2% (-6.3% to +11.9%) | -2.1% (-5.3% to +2.8%) |
| stock | Complete call | 2.016× → 1.760× | +14.5% (0.0% to +33.5%) | -28.7% (-34.9% to -23.0%) | -28.2% (-37.5% to -15.1%) | -0.5% (-4.5% to +6.3%) | -12.6% (-17.2% to -6.6%) |
| stock | Compiled entry | 1.757× → 1.645× | +6.8% (-15.1% to +30.7%) | +1.7% (-5.3% to +11.9%) | +9.9% (+1.1% to +21.0%) | +28.0% (+11.7% to +38.8%) | +11.2% (+3.4% to +18.4%) |
| large | Complete call | 1.119× → 1.429× | -21.7% (-35.3% to -2.2%) | +4.5% (-6.2% to +12.4%) | +9.2% (-19.6% to +33.9%) | +19.8% (-5.8% to +45.0%) | +1.7% (-8.4% to +11.7%) |
| large | Compiled entry | 1.192× → 1.119× | +6.5% (-28.6% to +45.1%) | +0.9% (-18.7% to +19.8%) | +22.0% (-3.4% to +55.3%) | -15.2% (-27.5% to -2.4%) | +2.7% (-10.5% to +13.0%) |

### Ratios across four matched placements

| Size | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| small | Complete call | 1.823× | 1.833× | -0.6% (-4.1% to +4.3%) |
| small | Compiled entry | 1.566× | 1.601× | -2.1% (-5.3% to +2.8%) |
| stock | Complete call | 1.526× | 1.745× | -12.6% (-17.2% to -6.6%) |
| stock | Compiled entry | 1.727× | 1.553× | +11.2% (+3.4% to +18.4%) |
| large | Complete call | 1.229× | 1.209× | +1.7% (-8.4% to +11.7%) |
| large | Compiled entry | 1.458× | 1.420× | +2.7% (-10.5% to +13.0%) |

## Reached numerical instructions

| Size | Previous → new | Added |
| --- | ---: | ---: |
| large | 39,407 → 39,410 | 3 |
| small | 8,724 → 8,727 | 3 |
| stock | 19,708 → 19,711 | 3 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.142× → 1.157× |
| Compiled entry | 1.203× → 1.188× |

Cases below the unrounded upper 95% bound at both boundaries went from 9/30 to 10/30.
