# Exact uncovered halfword tail stores

Compared `8ea848cc3d` and `06731c000a` against strict Clang 23.1.4 C on Apple M3.

The halfword SIMD tail still reads the same initialized eight-cell window. Its first two result cells were already stored by a full group. The compiler widens and stores the other six in place. The exact path avoids the separate rebuild of the partial store address.
The trace verifies unchanged signed admission and packed operand reads at both bounds. Both layouts produce the same final output. The six-lane store avoids overwriting the first two result cells.
All 30 original and decoded optimization cases match strict Clang C. The 634 native tests, 432 independent shape checks and 1,832 linked recovery comparisons pass.
All six combined point estimates favor the candidate. Each paired four-placement interval includes zero speedup. The change remains a private, qualified experiment, and the published compiler stays at 8ea848cc3d. The holdout stayed sealed.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.976× → 2.968× | +0.3% | 3.060× → 2.900× | +5.5% |
| Stencil 2D, stock | 2.083× → 2.076× | +0.3% | 2.412× → 2.339× | +3.1% |
| MD Grid, small | 1.765× → 1.840× | -4.1% | 1.426× → 1.289× | +10.7% |
| SpMV CRS, stock | 1.678× → 1.785× | -6.0% | 1.687× → 1.696× | -0.6% |
| SpMV CRS, small | 1.522× → 1.567× | -2.8% | 1.519× → 1.574× | -3.5% |
| SpMV ELLPACK, small | 1.595× → 1.514× | +5.4% | 1.840× → 1.858× | -1.0% |
| Radix Sort, small | 1.492× → 1.489× | +0.2% | 1.445× → 1.422× | +1.7% |
| MD KNN, small | 1.472× → 1.472× | 0.0% | 1.217× → 1.224× | -0.6% |
| Stencil 2D, large | 1.298× → 1.336× | -2.8% | 1.513× → 1.523× | -0.7% |
| Needleman–Wunsch, small | 1.268× → 1.327× | -4.5% | 1.315× → 1.384× | -4.9% |
| Radix Sort, large | 1.308× → 1.306× | +0.2% | 1.322× → 1.323× | 0.0% |
| MD Grid, stock | 1.303× → 1.263× | +3.1% | 1.049× → 1.226× | -14.4% |
| SpMV ELLPACK, large | 1.184× → 1.247× | -5.1% | 1.936× → 1.907× | +1.5% |
| Radix Sort, stock | 1.178× → 1.179× | -0.1% | 1.226× → 1.228× | -0.1% |
| Merge Sort, small | 1.150× → 1.168× | -1.5% | 1.092× → 1.077× | +1.4% |
| Stencil 3D, large | 1.137× → 1.149× | -1.1% | 1.117× → 1.111× | +0.5% |
| SpMV CRS, large | 1.125× → 1.120× | +0.4% | 1.250× → 1.216× | +2.8% |
| MD Grid, large | 1.097× → 1.098× | -0.1% | 1.086× → 1.085× | +0.1% |
| Stencil 2D, small | 1.019× → 1.000× | +1.9% | 2.277× → 2.389× | -4.7% |
| Backprop, small | 0.984× → 0.987× ✓ | -0.3% | 0.969× → 0.976× ✓ | -0.8% |
| Backprop, stock | 0.952× → 0.950× ✓ | +0.2% | 0.947× → 0.948× ✓ | -0.1% |
| Backprop, large | 0.948× → 0.949× ✓ | -0.1% | 0.946× → 0.947× ✓ | -0.1% |
| Stencil 3D, small | 0.816× → 0.839× ✓ | -2.6% | 1.211× → 1.277× | -5.1% |
| MD KNN, large | 0.814× → 0.837× ✓ | -2.7% | 0.780× → 0.785× ✓ | -0.6% |
| Merge Sort, stock | 0.837× → 0.836× ✓ | +0.1% | 0.830× → 0.824× ✓ | +0.7% |
| MD KNN, stock | 0.806× → 0.801× ✓ | +0.6% | 0.955× → 0.972× | -1.7% |
| Merge Sort, large | 0.781× → 0.779× ✓ | +0.3% | 0.774× → 0.775× ✓ | -0.1% |
| Stencil 3D, stock | 0.673× → 0.677× ✓ | -0.7% | 0.618× → 0.603× ✓ | +2.5% |
| Needleman–Wunsch, stock | 0.537× → 0.535× ✓ | +0.5% | 0.594× → 0.597× ✓ | -0.6% |
| Needleman–Wunsch, large | 0.442× → 0.442× ✓ | -0.1% | 0.455× → 0.455× ✓ | +0.1% |


## Stencil 3D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| stencil2d/stock | Complete call | 2.083× → 2.076× | +0.3% (-3.0% to +3.7%) | -0.3% (-3.3% to +3.1%) | -0.6% (-2.8% to +1.8%) | +3.3% (+0.3% to +5.7%) | +0.7% (-0.8% to +2.1%) |
| stencil2d/stock | Compiled entry | 2.412× → 2.339× | +3.1% (-3.3% to +6.5%) | +0.3% (-2.4% to +2.1%) | +3.1% (-0.3% to +6.4%) | -1.6% (-4.1% to +1.0%) | +1.2% (-0.9% to +2.5%) |
| stencil3d/large | Complete call | 1.137× → 1.149× | -1.1% (-4.2% to +1.7%) | +1.7% (-0.4% to +3.5%) | +0.2% (-1.2% to +2.4%) | +1.1% (-1.6% to +4.2%) | +0.5% (-0.8% to +1.7%) |
| stencil3d/large | Compiled entry | 1.117× → 1.111× | +0.5% (-1.3% to +4.0%) | +0.5% (-1.3% to +3.4%) | +1.6% (+0.1% to +3.2%) | -0.5% (-1.9% to +2.4%) | +0.5% (-0.3% to +2.0%) |
| stencil3d/stock | Complete call | 0.673× → 0.677× | -0.7% (-2.4% to +5.9%) | +0.2% (-1.6% to +2.2%) | +1.9% (-1.2% to +4.8%) | +2.1% (-1.4% to +6.8%) | +0.9% (-0.3% to +3.1%) |
| stencil3d/stock | Compiled entry | 0.618× → 0.603× | +2.5% (-0.8% to +5.3%) | +1.1% (-2.5% to +4.5%) | +1.4% (-1.1% to +3.9%) | +1.1% (-1.1% to +3.6%) | +1.5% (0.0% to +2.9%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| stencil2d/stock | Complete call | 2.080× | 2.066× | +0.7% (-0.8% to +2.1%) |
| stencil2d/stock | Compiled entry | 2.403× | 2.374× | +1.2% (-0.9% to +2.5%) |
| stencil3d/large | Complete call | 1.159× | 1.154× | +0.5% (-0.8% to +1.7%) |
| stencil3d/large | Compiled entry | 1.118× | 1.112× | +0.5% (-0.3% to +2.0%) |
| stencil3d/stock | Complete call | 0.685× | 0.679× | +0.9% (-0.3% to +3.1%) |
| stencil3d/stock | Compiled entry | 0.620× | 0.611× | +1.5% (0.0% to +2.9%) |

## Reached numerical instructions

| Case | Previous → new | Instructions removed | Duplicate result bytes removed |
| --- | ---: | ---: | ---: |
| stencil2d/stock | 48,106 → 47,980 | 126 | 2,016 |
| stencil3d/stock | 86,406 → 85,506 | 900 | 14,400 |
| stencil3d/large | 208,709 → 207,265 | 1,444 | 23,104 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.121× → 1.130× |
| Compiled entry | 1.189× → 1.194× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 9/30.
