# Checked SpMV CRS row continuations

Compared `6199f33732` and `e6a2a85fe2` against strict Clang 23.1.4 C on Apple M3.

Loop entry proves that the next two offsets are readable. Each continuation carries the same availability proof into the next pair. The steady path reads both offsets at an eight-byte displacement from the current row and uses one continuation check. The single-row fallback reuses the first offset already loaded.
The compiler retains checked column pair gathers and the ordered F64 arithmetic. The three SpMV CRS bodies remove 562, 982, and 1,970 reached instructions from small to large. Small reuses 37 offset reads. All other non-stack accesses match. Each numerical entry uses one additional callee-saved register.
All 30 original and decoded cases matched strict Clang C. The 633 native tests and 774 linked comparisons passed, including empty, one-term, three-term and invalid last rows and each malformed position in the paired prefix.
The same-buffer diagnostic links all three verified native leaves in one process and matches within-page positions of the first key check. The same-function placebo intervals all include zero. The original split is 0.9% to 5.0% slower across all sizes and placements. The repair is 5.6% to 7.0% slower on small, and stock and large change direction with placement. These are warm numerical-leaf comparisons.
Defer promotion. The stock complete-call loss recurs across the fixed placements despite the primary gain. The small entry gain and large entry loss resolve in opposite directions across the four placements. The same-buffer diagnostic gives an independent reason to isolate the row-loop savings from the key-check split. The holdout stayed sealed.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.076× → 3.042× | +1.1% | 2.799× → 2.953× | -5.2% |
| Stencil 2D, stock | 1.953× → 1.935× | +0.9% | 2.426× → 2.418× | +0.3% |
| MD Grid, small | 1.798× → 1.782× | +0.9% | 1.374× → 1.415× | -2.9% |
| SpMV ELLPACK, small | 1.543× → 1.654× | -6.7% | 1.775× → 1.723× | +3.0% |
| SpMV CRS, stock | 1.968× → 1.635× | +20.4% | 1.733× → 1.695× | +2.2% |
| SpMV CRS, small | 1.588× → 1.587× | 0.0% | 1.644× → 1.536× | +7.0% |
| MD KNN, small | 1.528× → 1.507× | +1.4% | 1.259× → 1.267× | -0.6% |
| Radix Sort, small | 1.496× → 1.498× | -0.1% | 1.447× → 1.432× | +1.1% |
| Stencil 2D, large | 1.381× → 1.362× | +1.4% | 1.565× → 1.533× | +2.1% |
| Needleman–Wunsch, small | 1.299× → 1.320× | -1.6% | 1.415× → 1.418× | -0.2% |
| Radix Sort, large | 1.293× → 1.312× | -1.5% | 1.322× → 1.323× | -0.1% |
| SpMV ELLPACK, large | 1.306× → 1.285× | +1.7% | 1.982× → 1.893× | +4.7% |
| MD Grid, stock | 1.165× → 1.205× | -3.3% | 1.179× → 1.219× | -3.3% |
| Radix Sort, stock | 1.183× → 1.181× | +0.2% | 1.212× → 1.227× | -1.2% |
| Merge Sort, small | 1.175× → 1.160× | +1.3% | 1.077× → 1.071× | +0.5% |
| Stencil 3D, large | 1.162× → 1.156× | +0.5% | 1.143× → 1.122× | +1.8% |
| SpMV CRS, large | 1.048× → 1.147× | -8.7% | 1.129× → 1.238× | -8.8% |
| MD Grid, large | 1.087× → 1.096× | -0.8% | 1.084× → 1.083× | +0.1% |
| Backprop, small | 0.985× → 0.986× ✓ | -0.1% | 0.978× → 0.978× ✓ | 0.0% |
| Stencil 2D, small | 0.991× → 0.981× | +1.0% | 2.210× → 2.157× | +2.4% |
| Backprop, stock | 0.950× → 0.950× ✓ | 0.0% | 0.944× → 0.945× ✓ | -0.1% |
| Backprop, large | 0.949× → 0.948× ✓ | +0.1% | 0.949× → 0.947× ✓ | +0.2% |
| Stencil 3D, small | 0.892× → 0.892× ✓ | 0.0% | 1.192× → 1.231× | -3.1% |
| Merge Sort, stock | 0.828× → 0.834× ✓ | -0.7% | 0.809× → 0.821× ✓ | -1.5% |
| MD KNN, stock | 0.814× → 0.822× ✓ | -0.9% | 0.939× → 0.950× ✓ | -1.2% |
| MD KNN, large | 0.818× → 0.819× ✓ | -0.1% | 0.776× → 0.782× ✓ | -0.8% |
| Merge Sort, large | 0.781× → 0.784× ✓ | -0.4% | 0.775× → 0.774× ✓ | +0.2% |
| Stencil 3D, stock | 0.702× → 0.688× ✓ | +2.1% | 0.616× → 0.619× ✓ | -0.5% |
| Needleman–Wunsch, stock | 0.550× → 0.536× ✓ | +2.5% | 0.593× → 0.589× ✓ | +0.6% |
| Needleman–Wunsch, large | 0.450× → 0.445× ✓ | +1.1% | 0.461× → 0.464× ✓ | -0.6% |


## SpMV CRS placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Size | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| small | Complete call | 1.588× → 1.587× | 0.0% (-7.8% to +12.6%) | +5.8% (-2.5% to +16.1%) | +3.2% (-6.2% to +14.3%) | +4.3% (-5.5% to +13.8%) | +3.3% (-1.2% to +8.8%) |
| small | Compiled entry | 1.644× → 1.536× | +7.0% (-3.2% to +23.2%) | +4.3% (-5.8% to +14.5%) | +1.1% (-6.9% to +11.6%) | +9.2% (-3.2% to +17.7%) | +5.3% (+0.2% to +10.9%) |
| stock | Complete call | 1.968× → 1.635× | +20.4% (+9.4% to +29.1%) | -24.9% (-30.6% to -16.5%) | -18.6% (-27.3% to -12.2%) | -9.8% (-19.4% to -5.7%) | -9.7% (-14.6% to -6.5%) |
| stock | Compiled entry | 1.733× → 1.695× | +2.2% (-5.3% to +9.7%) | +6.0% (-5.3% to +26.7%) | +2.8% (-5.8% to +9.6%) | +6.2% (-2.2% to +12.8%) | +4.3% (-0.2% to +9.6%) |
| large | Complete call | 1.048× → 1.147× | -8.7% (-23.8% to +10.9%) | -11.9% (-26.8% to +10.9%) | +0.8% (-12.9% to +15.7%) | +10.7% (-2.6% to +21.5%) | -2.7% (-11.0% to +4.4%) |
| large | Compiled entry | 1.129× → 1.238× | -8.8% (-22.9% to +4.5%) | -18.9% (-27.3% to +4.6%) | +7.4% (-7.7% to +20.3%) | -12.2% (-30.4% to +5.4%) | -8.6% (-16.6% to -0.6%) |

## Reached numerical instructions

| Size | Previous → new | Removed |
| --- | ---: | ---: |
| large | 39,407 → 37,437 | 1,970 |
| small | 8,724 → 8,162 | 562 |
| stock | 19,708 → 18,726 | 982 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.136× → 1.132× |
| Compiled entry | 1.191× → 1.193× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 10/30.
