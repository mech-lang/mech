# Cursor bits from shared comparison flags

Compared `251991a1ce` and `b72049bdde` against strict Clang 23.1.4 C on Apple M3.

The AArch64 paired selection uses CSET for its cursor bit and CSEL for its value, both from the same comparison. Shifted subtraction applies the byte stride. Every loop visit keeps four input loads and two output stores and removes the two materialized zero words.
All 30 original and decoded optimization cases match strict Clang C. The native suite, 392 independent flag checks, 16,320 span checks and 48 linked recovery comparisons pass.
The wider native run reproduced seven previously paired failures with the same assertions. The focused tests and both flag polarities pass.
All six comparisons slowed across the four code placements. The shifted subtractions remain on the two loop-carried cursor paths. The instruction count fell while the measured runtime rose. The published revision remains the comparator. Holdout stayed sealed.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.902× → 2.935× | -1.1% | 2.959× → 2.889× | +2.4% |
| Stencil 2D, stock | 1.958× → 2.018× | -3.0% | 2.468× → 2.371× | +4.1% |
| SpMV CRS, small | 1.581× → 1.642× | -3.7% | 1.556× → 1.611× | -3.4% |
| SpMV CRS, stock | 1.714× → 1.603× | +6.9% | 1.467× → 1.362× | +7.7% |
| SpMV ELLPACK, small | 1.610× → 1.568× | +2.7% | 1.793× → 1.793× | 0.0% |
| MD Grid, small | 1.571× → 1.543× | +1.8% | 1.569× → 1.603× | -2.1% |
| MD KNN, small | 1.514× → 1.493× | +1.4% | 1.254× → 1.292× | -3.0% |
| Radix Sort, small | 1.464× → 1.474× | -0.7% | 1.448× → 1.444× | +0.2% |
| Needleman–Wunsch, small | 1.335× → 1.323× | +0.9% | 1.485× → 1.433× | +3.6% |
| Radix Sort, large | 1.314× → 1.301× | +1.0% | 1.324× → 1.317× | +0.5% |
| Stencil 2D, large | 1.291× → 1.293× | -0.1% | 1.524× → 1.544× | -1.2% |
| MD Grid, stock | 1.199× → 1.285× | -6.7% | 1.193× → 1.179× | +1.2% |
| Radix Sort, stock | 1.188× → 1.190× | -0.2% | 1.214× → 1.213× | +0.1% |
| Stencil 3D, large | 1.144× → 1.175× | -2.7% | 1.123× → 1.107× | +1.4% |
| SpMV ELLPACK, large | 1.274× → 1.174× | +8.5% | 2.043× → 2.054× | -0.6% |
| Merge Sort, small | 1.128× → 1.172× | -3.8% | 1.009× → 1.086× | -7.1% |
| MD Grid, large | 1.097× → 1.096× | +0.1% | 1.083× → 1.086× | -0.3% |
| SpMV CRS, large | 1.171× → 1.079× | +8.6% | 1.277× → 1.284× | -0.5% |
| Stencil 2D, small | 0.963× → 1.000× | -3.7% | 2.361× → 2.388× | -1.1% |
| Backprop, small | 0.984× → 0.983× ✓ | 0.0% | 0.979× → 0.977× ✓ | +0.2% |
| Backprop, stock | 0.951× → 0.950× ✓ | +0.1% | 0.949× → 0.947× ✓ | +0.2% |
| Backprop, large | 0.948× → 0.948× ✓ | 0.0% | 0.948× → 0.947× ✓ | +0.1% |
| Stencil 3D, small | 0.911× → 0.874× ✓ | +4.2% | 1.260× → 1.260× | 0.0% |
| MD KNN, large | 0.838× → 0.854× ✓ | -1.8% | 0.799× → 0.800× ✓ | -0.1% |
| Merge Sort, stock | 0.781× → 0.834× ✓ | -6.4% | 0.761× → 0.814× ✓ | -6.5% |
| MD KNN, stock | 0.797× → 0.806× ✓ | -1.2% | 0.929× → 0.940× ✓ | -1.2% |
| Merge Sort, large | 0.728× → 0.783× ✓ | -7.0% | 0.721× → 0.777× ✓ | -7.2% |
| Stencil 3D, stock | 0.702× → 0.710× ✓ | -1.1% | 0.616× → 0.626× ✓ | -1.6% |
| Needleman–Wunsch, stock | 0.556× → 0.550× ✓ | +1.1% | 0.591× → 0.594× ✓ | -0.5% |
| Needleman–Wunsch, large | 0.434× → 0.434× ✓ | 0.0% | 0.453× → 0.455× ✓ | -0.5% |


## Merge Sort placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| merge/small | Complete call | 1.128× → 1.172× | -3.8% (-6.1% to -0.8%) | -5.1% (-7.7% to -2.3%) | -2.7% (-7.8% to +0.8%) | -4.7% (-6.2% to -1.0%) | -4.1% (-5.6% to -2.4%) |
| merge/small | Compiled entry | 1.009× → 1.086× | -7.1% (-9.1% to -3.9%) | -2.2% (-6.6% to 0.0%) | -1.1% (-5.3% to +0.8%) | -3.1% (-6.0% to +0.6%) | -3.4% (-5.3% to -2.1%) |
| merge/stock | Complete call | 0.781× → 0.834× | -6.4% (-7.5% to -5.0%) | -6.5% (-7.9% to -5.0%) | -6.5% (-7.7% to -5.5%) | -5.4% (-6.9% to -4.2%) | -6.2% (-6.9% to -5.6%) |
| merge/stock | Compiled entry | 0.761× → 0.814× | -6.5% (-8.1% to -4.7%) | -6.8% (-7.9% to -5.3%) | -6.5% (-8.1% to -4.9%) | -5.3% (-7.9% to -3.2%) | -6.3% (-7.2% to -5.4%) |
| merge/large | Complete call | 0.728× → 0.783× | -7.0% (-7.5% to -6.6%) | -7.1% (-7.5% to -6.8%) | -7.4% (-7.9% to -6.9%) | -7.0% (-7.2% to -6.3%) | -7.1% (-7.3% to -6.9%) |
| merge/large | Compiled entry | 0.721× → 0.777× | -7.2% (-7.7% to -6.7%) | -7.3% (-7.6% to -7.0%) | -7.2% (-7.4% to -6.8%) | -7.0% (-7.3% to -6.8%) | -7.2% (-7.3% to -7.0%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| merge/small | Complete call | 1.130× | 1.178× | -4.1% (-5.6% to -2.4%) |
| merge/small | Compiled entry | 1.046× | 1.083× | -3.4% (-5.3% to -2.1%) |
| merge/stock | Complete call | 0.782× | 0.834× | -6.2% (-6.9% to -5.6%) |
| merge/stock | Compiled entry | 0.763× | 0.814× | -6.3% (-7.2% to -5.4%) |
| merge/large | Complete call | 0.726× | 0.782× | -7.1% (-7.3% to -6.9%) |
| merge/large | Compiled entry | 0.721× | 0.777× | -7.2% (-7.3% to -7.0%) |

## Verified continuing loop

| Case | Instructions for two outputs | Comparisons of input values |
| --- | ---: | ---: |
| merge/small | 24 → 22 | 2 → 2 |
| merge/stock | 24 → 22 | 2 → 2 |
| merge/large | 24 → 22 | 2 → 2 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.119× → 1.122× |
| Compiled entry | 1.195× → 1.201× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 10/30.
