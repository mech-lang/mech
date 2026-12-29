# Preparing the preceding address before selection

Compared `dd83ff7962` and `c8654cfd45` against strict Clang 23.1.4 C on Apple M3.

The compiler computes the previous high address independently of the two loads. One comparison chooses both the next cursor and the current value. This preserves the original tie order, all cells read and written, and the partial-range fallback.
All 120 combinations of optimization case, boundary and input form match the published compiler's output digest and storage trace. The four placements match the primary entry, two fixed entries and the first load in the main selection loop. Each layout receives equal weight.
The 639 focused tests, 21,120 independent span checks, 48 linked recovery checks, and all 30 original and decoded reference-output qualifications passed.
Retain the published four-range schedule. Subtraction now precedes each comparison instead of following all the selections. The four-range loop still executes 30 instructions with the same memory traffic and no spills. Its serial cursor dependency shortened, but the next independent pair’s loads are one instruction later. The measurements do not isolate the cause of the small loss. Neither small nor stock has a supported gain. Large complete calls slowed 0.39% and compiled entry slowed 0.35%. Small complete calls still have an upper ratio of 1.007×. Holdout stayed sealed.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.385× → 2.262× | +5.4% | 2.472× → 2.759× | -10.4% |
| Stencil 2D, stock | 1.948× → 1.948× | 0.0% | 2.381× → 2.444× | -2.6% |
| SpMV CRS, small | 1.706× → 1.706× | 0.0% | 1.621× → 1.724× | -6.0% |
| SpMV CRS, stock | 1.511× → 1.628× | -7.2% | 1.632× → 1.472× | +10.9% |
| SpMV ELLPACK, small | 1.600× → 1.627× | -1.7% | 1.484× → 1.484× | +0.1% |
| MD Grid, small | 1.569× → 1.563× | +0.4% | 1.661× → 1.648× | +0.8% |
| MD KNN, small | 1.527× → 1.548× | -1.3% | 1.341× → 1.349× | -0.6% |
| Radix Sort, small | 1.498× → 1.519× | -1.4% | 1.441× → 1.458× | -1.1% |
| Needleman–Wunsch, small | 1.263× → 1.337× | -5.6% | 1.447× → 1.511× | -4.2% |
| SpMV ELLPACK, large | 1.274× → 1.326× | -4.0% | 1.896× → 1.820× | +4.2% |
| Radix Sort, large | 1.313× → 1.314× | -0.1% | 1.319× → 1.315× | +0.4% |
| Stencil 2D, large | 1.313× → 1.313× | 0.0% | 1.525× → 1.546× | -1.4% |
| MD Grid, stock | 1.250× → 1.262× | -1.0% | 1.196× → 1.202× | -0.6% |
| SpMV CRS, large | 1.195× → 1.257× | -4.9% | 1.424× → 1.356× | +5.0% |
| Radix Sort, stock | 1.181× → 1.179× | +0.2% | 1.205× → 1.212× | -0.6% |
| MD Grid, large | 1.049× → 1.035× | +1.3% | 1.045× → 1.001× | +4.4% |
| Stencil 2D, small | 1.009× → 1.009× | 0.0% | 2.229× → 2.255× | -1.1% |
| Merge Sort, small | 1.015× → 0.991× | +2.4% | 0.926× → 0.917× ✓ | +1.0% |
| Backprop, small | 0.989× → 0.983× ✓ | +0.7% | 0.978× → 0.978× ✓ | 0.0% |
| Stencil 3D, large | 0.990× → 0.971× | +2.0% | 0.936× → 0.933× ✓ | +0.3% |
| Backprop, stock | 0.951× → 0.951× ✓ | 0.0% | 0.949× → 0.948× ✓ | +0.1% |
| Backprop, large | 0.948× → 0.949× ✓ | -0.1% | 0.945× → 0.946× ✓ | -0.1% |
| Stencil 3D, small | 0.897× → 0.867× ✓ | +3.4% | 1.132× → 1.184× | -4.4% |
| MD KNN, large | 0.856× → 0.864× ✓ | -0.9% | 0.810× → 0.806× ✓ | +0.5% |
| MD KNN, stock | 0.792× → 0.808× ✓ | -2.0% | 0.942× → 0.928× ✓ | +1.5% |
| Merge Sort, stock | 0.629× → 0.630× ✓ | -0.1% | 0.594× → 0.594× ✓ | -0.1% |
| Stencil 3D, stock | 0.601× → 0.616× ✓ | -2.3% | 0.526× → 0.533× ✓ | -1.2% |
| Merge Sort, large | 0.550× → 0.553× ✓ | -0.4% | 0.540× → 0.546× ✓ | -1.1% |
| Needleman–Wunsch, stock | 0.545× → 0.551× ✓ | -1.1% | 0.592× → 0.599× ✓ | -1.2% |
| Needleman–Wunsch, large | 0.445× → 0.445× ✓ | 0.0% | 0.462× → 0.463× ✓ | -0.4% |


## Merge Sort placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Four-range loop matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| merge/small | Complete call | 1.015× → 0.991× | +2.4% (-3.3% to +5.3%) | 0.0% (-6.2% to +4.0%) | +2.5% (-1.8% to +7.5%) | -2.4% (-6.4% to +1.9%) | +0.6% (-2.1% to +2.5%) |
| merge/small | Compiled entry | 0.926× → 0.917× | +1.0% (-4.2% to +5.3%) | +1.3% (-3.3% to +5.3%) | -5.4% (-8.2% to +0.7%) | -1.0% (-4.7% to +2.1%) | -1.1% (-3.2% to +1.1%) |
| merge/stock | Complete call | 0.629× → 0.630× | -0.1% (-1.7% to +2.3%) | -0.5% (-3.0% to +2.5%) | -0.1% (-2.3% to +2.0%) | +1.3% (-1.2% to +2.6%) | +0.2% (-0.9% to +1.3%) |
| merge/stock | Compiled entry | 0.594× → 0.594× | -0.1% (-2.1% to +1.4%) | +0.3% (-3.9% to +2.3%) | +0.3% (-1.8% to +3.7%) | +0.7% (-1.5% to +2.7%) | +0.3% (-1.2% to +1.4%) |
| merge/large | Complete call | 0.550× → 0.553× | -0.4% (-1.0% to +0.3%) | -0.4% (-1.0% to +0.3%) | -0.4% (-0.8% to +0.2%) | -0.4% (-1.0% to +0.4%) | -0.4% (-0.7% to -0.1%) |
| merge/large | Compiled entry | 0.540× → 0.546× | -1.1% (-1.6% to -0.2%) | -0.4% (-1.1% to 0.0%) | 0.0% (-0.8% to +0.4%) | +0.1% (-0.4% to +0.7%) | -0.4% (-0.7% to -0.1%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| merge/small | Complete call | 0.991× | 0.985× | +0.6% (-2.1% to +2.5%) |
| merge/small | Compiled entry | 0.899× | 0.908× | -1.1% (-3.2% to +1.1%) |
| merge/stock | Complete call | 0.622× | 0.621× | +0.2% (-0.9% to +1.3%) |
| merge/stock | Compiled entry | 0.595× | 0.593× | +0.3% (-1.2% to +1.4%) |
| merge/large | Complete call | 0.550× | 0.552× | -0.4% (-0.7% to -0.1%) |
| merge/large | Compiled entry | 0.542× | 0.544× | -0.4% (-0.7% to -0.1%) |

## Load dependency

The high cursor previously depended on a comparison, a select and then a subtraction. The subtraction can now issue before selection. Both versions perform the same number of subtractions and read both endpoints on each step.

| Case | Selected cells | Subtractions after selection |
| --- | ---: | ---: |
| merge/small | 3,584 | 3,584 → 0 |
| merge/stock | 18,432 | 18,432 → 0 |
| merge/large | 90,112 | 90,112 → 0 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.079× → 1.086× |
| Compiled entry | 1.146× → 1.149× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 10/30.
