# Rolling packed stencil columns

Compared `c74edc3245` and `10e235fa53` against strict Clang 23.1.4 C on Apple M3.

Each continuing three-row group carries the next packed vectors to the following group. The compiler issues five vector loads per 24 outputs and extracts shifted taps from the carried pairs. The last full group and partial tail use the published address proof.
All 30 original and decoded optimization programs match strict Clang C. The 634 focused tests, 1,008 independent signed-window checks and 1,544 linked replay checks pass.
The four planned layouts show confirmed complete-call losses at all three sizes and compiled-entry losses at stock and large. The candidate adds ten extracts per continuing group and increases numerical leaf size by 440 to 496 bytes. The profiles confirm the reached loops and do not isolate one instruction as the cause. Retain the published compiler. Holdout stayed sealed.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.899× → 2.782× | +4.2% | 2.838× → 2.895× | -2.0% |
| Stencil 2D, stock | 1.988× → 2.024× | -1.8% | 2.395× → 2.533× | -5.4% |
| SpMV CRS, stock | 1.770× → 1.722× | +2.8% | 1.358× → 1.358× | 0.0% |
| SpMV ELLPACK, small | 1.582× → 1.649× | -4.1% | 1.697× → 1.652× | +2.7% |
| SpMV CRS, small | 1.571× → 1.585× | -0.9% | 1.571× → 1.535× | +2.4% |
| MD Grid, small | 1.626× → 1.577× | +3.1% | 1.415× → 1.426× | -0.8% |
| MD KNN, small | 1.473× → 1.528× | -3.6% | 1.291× → 1.246× | +3.6% |
| Radix Sort, small | 1.477× → 1.488× | -0.8% | 1.448× → 1.468× | -1.4% |
| Stencil 2D, large | 1.318× → 1.349× | -2.3% | 1.525× → 1.593× | -4.3% |
| Needleman–Wunsch, small | 1.408× → 1.332× | +5.8% | 1.452× → 1.443× | +0.6% |
| Radix Sort, large | 1.311× → 1.320× | -0.7% | 1.319× → 1.326× | -0.5% |
| Radix Sort, stock | 1.175× → 1.185× | -0.8% | 1.219× → 1.223× | -0.3% |
| SpMV ELLPACK, large | 1.168× → 1.184× | -1.3% | 2.077× → 1.994× | +4.2% |
| MD Grid, stock | 1.136× → 1.183× | -3.9% | 1.153× → 1.173× | -1.6% |
| SpMV CRS, large | 1.140× → 1.173× | -2.8% | 1.305× → 1.364× | -4.4% |
| Stencil 2D, small | 1.103× → 1.159× | -4.8% | 2.289× → 2.289× | 0.0% |
| Stencil 3D, large | 1.164× → 1.124× | +3.6% | 1.106× → 1.140× | -2.9% |
| MD Grid, large | 1.098× → 1.098× | -0.1% | 1.084× → 1.083× | +0.1% |
| Merge Sort, small | 1.062× → 1.074× | -1.1% | 1.003× → 0.994× | +0.9% |
| Backprop, small | 0.983× → 0.987× ✓ | -0.4% | 0.976× → 0.977× ✓ | 0.0% |
| Backprop, large | 0.951× → 0.952× ✓ | -0.1% | 0.947× → 0.949× ✓ | -0.3% |
| Backprop, stock | 0.948× → 0.951× ✓ | -0.4% | 0.948× → 0.947× ✓ | +0.2% |
| MD KNN, large | 0.861× → 0.847× ✓ | +1.6% | 0.804× → 0.805× ✓ | -0.1% |
| Stencil 3D, small | 0.899× → 0.805× ✓ | +11.7% | 1.206× → 1.269× | -5.0% |
| MD KNN, stock | 0.796× → 0.779× ✓ | +2.1% | 0.927× → 0.885× ✓ | +4.7% |
| Merge Sort, stock | 0.749× → 0.751× ✓ | -0.2% | 0.735× → 0.740× ✓ | -0.7% |
| Merge Sort, large | 0.702× → 0.702× ✓ | 0.0% | 0.694× → 0.695× ✓ | -0.2% |
| Stencil 3D, stock | 0.677× → 0.699× ✓ | -3.2% | 0.621× → 0.626× ✓ | -0.8% |
| Needleman–Wunsch, stock | 0.553× → 0.550× ✓ | +0.6% | 0.595× → 0.594× ✓ | +0.2% |
| Needleman–Wunsch, large | 0.440× → 0.441× ✓ | -0.3% | 0.458× → 0.459× ✓ | -0.3% |


## Stencil 2D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| stencil2d/small | Complete call | 1.103× → 1.159× | -4.8% (-13.4% to +1.7%) | -2.3% (-8.4% to +6.0%) | -5.1% (-10.7% to +0.9%) | -3.3% (-7.8% to +3.3%) | -3.9% (-7.2% to -0.6%) |
| stencil2d/small | Compiled entry | 2.289× → 2.289× | 0.0% (-8.5% to +10.9%) | -4.4% (-8.5% to +2.2%) | +1.1% (-8.6% to +9.5%) | -6.0% (-10.7% to -1.1%) | -2.4% (-5.9% to +1.2%) |
| stencil2d/stock | Complete call | 1.988× → 2.024× | -1.8% (-6.3% to +3.8%) | -3.3% (-6.8% to +1.8%) | -7.2% (-10.7% to -3.2%) | -0.6% (-4.5% to +1.2%) | -3.2% (-5.1% to -1.1%) |
| stencil2d/stock | Compiled entry | 2.395× → 2.533× | -5.4% (-9.7% to -1.6%) | -1.7% (-5.2% to +0.7%) | -4.9% (-7.9% to -2.6%) | -3.0% (-5.5% to +2.0%) | -3.8% (-5.5% to -2.1%) |
| stencil2d/large | Complete call | 1.318× → 1.349× | -2.3% (-6.0% to 0.0%) | -2.2% (-4.8% to -0.1%) | -3.2% (-6.1% to -1.7%) | -0.9% (-4.1% to +1.6%) | -2.1% (-3.8% to -1.1%) |
| stencil2d/large | Compiled entry | 1.525× → 1.593× | -4.3% (-6.6% to -1.6%) | -1.9% (-4.3% to 0.0%) | -3.1% (-5.9% to -1.5%) | -3.8% (-5.3% to -0.6%) | -3.3% (-4.4% to -2.1%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| stencil2d/small | Complete call | 1.129× | 1.174× | -3.9% (-7.2% to -0.6%) |
| stencil2d/small | Compiled entry | 2.392× | 2.450× | -2.4% (-5.9% to +1.2%) |
| stencil2d/stock | Complete call | 1.993× | 2.060× | -3.2% (-5.1% to -1.1%) |
| stencil2d/stock | Compiled entry | 2.400× | 2.494× | -3.8% (-5.5% to -2.1%) |
| stencil2d/large | Complete call | 1.321× | 1.350× | -2.1% (-3.8% to -1.1%) |
| stencil2d/large | Compiled entry | 1.532× | 1.583× | -3.3% (-4.4% to -2.1%) |

## Verified continuing loop

| Case | Vector loads per 24 results | Issued load bytes | Instructions | Loads saved per row band after priming |
| --- | ---: | ---: | ---: | ---: |
| stencil2d/small | 15 → 5 | 240 → 80 | 95 → 97 | 15 |
| stencil2d/stock | 15 → 5 | 240 → 80 | 105 → 105 | 55 |
| stencil2d/large | 15 → 5 | 240 → 80 | 109 → 110 | 135 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.117× → 1.117× |
| Compiled entry | 1.178× → 1.183× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 10/30.
