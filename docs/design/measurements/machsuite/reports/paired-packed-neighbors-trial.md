# Packed neighbor storage for paired origins

Compared `9de0620501` and `3f185818bf` against strict Clang 23.1.4 C on Apple M3.

For a reused counted neighborhood, two adjacent origins can consume one existing packed record. Preparation uses the later single-origin fold to amortize the copy. The origin cells retain their raw input bases. Within a qualifying fold the record loop visits one span.
The static fixture schedule estimates 295 fewer paired record visits on stock and 881 on large. All 30 original and decoded C-output qualifications, 634 focused tests, 162 recovery outcomes and 64 independent memo checks passed.
All four pooled speedup intervals include zero. The large compiled entry improved at three individual locations and had an inconclusive positive estimate at the fourth. The stock estimates varied across placements. The published compiler remains the comparator and the candidate is archived. Holdout stayed sealed.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.042× → 2.984× | +2.0% | 2.961× → 2.942× | +0.7% |
| Stencil 2D, stock | 2.069× → 2.114× | -2.1% | 2.423× → 2.414× | +0.3% |
| SpMV CRS, stock | 1.810× → 1.711× | +5.8% | 1.593× → 1.592× | 0.0% |
| SpMV ELLPACK, small | 1.582× → 1.609× | -1.6% | 1.728× → 1.830× | -5.6% |
| MD Grid, small | 1.514× → 1.586× | -4.5% | 1.442× → 1.478× | -2.4% |
| MD KNN, small | 1.514× → 1.556× | -2.7% | 1.258× → 1.197× | +5.1% |
| Radix Sort, small | 1.485× → 1.492× | -0.4% | 1.453× → 1.454× | -0.1% |
| SpMV CRS, small | 1.493× → 1.465× | +1.9% | 1.536× → 1.517× | +1.2% |
| SpMV CRS, large | 1.163× → 1.363× | -14.7% | 1.431× → 1.513× | -5.4% |
| Stencil 2D, large | 1.312× → 1.328× | -1.2% | 1.516× → 1.550× | -2.2% |
| Radix Sort, large | 1.304× → 1.310× | -0.5% | 1.320× → 1.330× | -0.8% |
| Needleman–Wunsch, small | 1.237× → 1.290× | -4.1% | 1.420× → 1.387× | +2.4% |
| SpMV ELLPACK, large | 1.255× → 1.193× | +5.2% | 1.920× → 1.824× | +5.3% |
| Radix Sort, stock | 1.177× → 1.179× | -0.1% | 1.212× → 1.216× | -0.3% |
| MD Grid, stock | 1.222× → 1.173× | +4.2% | 1.232× → 1.195× | +3.1% |
| Stencil 3D, large | 1.140× → 1.143× | -0.2% | 1.127× → 1.128× | -0.1% |
| MD Grid, large | 1.096× → 1.081× | +1.3% | 1.090× → 1.073× | +1.6% |
| Merge Sort, small | 1.098× → 1.060× | +3.6% | 0.976× → 0.994× | -1.8% |
| Stencil 2D, small | 1.029× → 0.990× | +3.9% | 2.215× → 2.324× | -4.7% |
| Backprop, small | 0.985× → 0.987× ✓ | -0.2% | 0.979× → 0.977× ✓ | +0.3% |
| Backprop, large | 0.949× → 0.950× ✓ | -0.1% | 0.948× → 0.947× ✓ | 0.0% |
| Backprop, stock | 0.949× → 0.948× ✓ | 0.0% | 0.948× → 0.946× ✓ | +0.2% |
| Stencil 3D, small | 0.876× → 0.861× ✓ | +1.7% | 1.257× → 1.180× | +6.5% |
| MD KNN, large | 0.847× → 0.858× ✓ | -1.2% | 0.803× → 0.814× ✓ | -1.3% |
| MD KNN, stock | 0.798× → 0.821× ✓ | -2.9% | 0.884× → 0.926× ✓ | -4.6% |
| Merge Sort, stock | 0.769× → 0.776× ✓ | -0.9% | 0.753× → 0.751× ✓ | +0.2% |
| Merge Sort, large | 0.712× → 0.712× ✓ | +0.1% | 0.708× → 0.704× ✓ | +0.6% |
| Stencil 3D, stock | 0.694× → 0.673× ✓ | +3.1% | 0.629× → 0.634× ✓ | -0.8% |
| Needleman–Wunsch, stock | 0.556× → 0.552× ✓ | +0.7% | 0.580× → 0.591× ✓ | -1.9% |
| Needleman–Wunsch, large | 0.436× → 0.442× ✓ | -1.5% | 0.459× → 0.461× ✓ | -0.5% |


## MD Grid placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/stock | Complete call | 1.222× → 1.173× | +4.2% (-8.6% to +11.9%) | -4.2% (-14.6% to +10.7%) | -7.9% (-11.7% to +5.3%) | +1.6% (-5.5% to +15.3%) | -1.7% (-6.4% to +4.5%) |
| md-grid/stock | Compiled entry | 1.232× → 1.195× | +3.1% (-12.4% to +13.1%) | +15.4% (-2.2% to +23.3%) | -1.1% (-15.7% to +12.5%) | +2.9% (-11.3% to +12.2%) | +4.9% (-4.3% to +9.5%) |
| md-grid/large | Complete call | 1.096× → 1.081× | +1.3% (-8.0% to +2.1%) | +2.3% (+0.9% to +16.1%) | +1.5% (-8.0% to +2.5%) | +0.8% (+0.2% to +1.4%) | +1.5% (-1.1% to +4.8%) |
| md-grid/large | Compiled entry | 1.090× → 1.073× | +1.6% (+1.1% to +2.1%) | +3.4% (+1.4% to +16.2%) | +2.3% (-9.0% to +9.1%) | +1.1% (+0.7% to +1.7%) | +2.1% (-0.7% to +5.4%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| md-grid/stock | Complete call | 1.198× | 1.219× | -1.7% (-6.4% to +4.5%) |
| md-grid/stock | Compiled entry | 1.201× | 1.145× | +4.9% (-4.3% to +9.5%) |
| md-grid/large | Complete call | 1.105× | 1.089× | +1.5% (-1.1% to +4.8%) |
| md-grid/large | Compiled entry | 1.095× | 1.072× | +2.1% (-0.7% to +5.4%) |

## Verified paired arithmetic loop

| Case | Instructions per neighbor | Record visits removed in the fixture model |
| --- | ---: | ---: |
| md-grid/stock | 34 → 34 | 295 |
| md-grid/large | 34 → 34 | 881 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.117× → 1.120× |
| Compiled entry | 1.187× → 1.190× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 10/30.
