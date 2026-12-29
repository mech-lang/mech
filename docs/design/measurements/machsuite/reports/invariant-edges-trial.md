# Selecting copied cells through loop-invariant coefficient vectors

Compared `dd83ff7962` and `38eac61724` against strict Clang 23.1.4 C on Apple M3.

Constant coefficient vectors can select the exact copied edge without a conditional blend after every row operation. A proof over the whole expression checks that the replacement coefficients are in the verified range and that their product and sum reduce to the copied cell on excluded lanes. The original coefficients occupy every interior lane.
The fallback to the original word-width computation runs before publication on an out-of-range input. All 30 optimization cases passed the strict Clang check from original and decoded programs. The native shape tests cover 1,344 cases, with 1,832 linked status and recovery comparisons.
All changed cases have 48 paired blocks at each boundary in each of four matched placements. Counts below follow instruction replay on the frozen inputs.
Keep the existing checked masked-row compiler. Across four equal placements, small complete calls slowed 4.38% and small compiled entries 8.25%. No gain cleared zero at either boundary on any input size. The new small loop has 30 instead of 36 instructions without spills. The same seven vector reads and two paired stores remain. The packing loop starts four bytes later, and the short arithmetic loop moves 16 bytes. Timing varied with placement. The evidence does not isolate how much of the loss comes from layout or scheduling. Holdout stayed sealed.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.099× → 2.043× | +2.7% | 2.393× → 2.418× | -1.0% |
| SpMV ELLPACK, stock | 2.520× → 2.016× | +25.0% | 2.687× → 2.569× | +4.6% |
| SpMV CRS, small | 1.672× → 1.640× | +1.9% | 1.629× → 1.630× | 0.0% |
| SpMV CRS, stock | 1.726× → 1.637× | +5.4% | 1.590× → 1.352× | +17.6% |
| MD Grid, small | 1.558× → 1.618× | -3.7% | 1.725× → 1.662× | +3.8% |
| SpMV ELLPACK, small | 1.608× → 1.595× | +0.8% | 1.552× → 1.638× | -5.3% |
| Radix Sort, small | 1.501× → 1.521× | -1.3% | 1.458× → 1.451× | +0.5% |
| MD KNN, small | 1.557× → 1.500× | +3.8% | 1.273× → 1.242× | +2.4% |
| Radix Sort, large | 1.292× → 1.323× | -2.4% | 1.324× → 1.319× | +0.4% |
| Stencil 2D, large | 1.298× → 1.317× | -1.4% | 1.538× → 1.538× | 0.0% |
| Needleman–Wunsch, small | 1.183× → 1.294× | -8.6% | 1.424× → 1.394× | +2.2% |
| MD Grid, stock | 1.252× → 1.229× | +1.9% | 1.208× → 1.149× | +5.2% |
| SpMV ELLPACK, large | 1.262× → 1.224× | +3.0% | 2.072× → 1.917× | +8.1% |
| SpMV CRS, large | 1.233× → 1.191× | +3.6% | 1.456× → 1.537× | -5.2% |
| Radix Sort, stock | 1.182× → 1.175× | +0.6% | 1.220× → 1.227× | -0.6% |
| MD Grid, large | 1.049× → 1.039× | +1.0% | 1.044× → 1.040× | +0.3% |
| Stencil 2D, small | 1.057× → 1.010× | +4.7% | 2.102× → 2.154× | -2.4% |
| Stencil 3D, large | 0.993× → 1.003× | -1.0% | 0.940× → 0.931× ✓ | +0.9% |
| Backprop, small | 0.984× → 0.987× ✓ | -0.3% | 0.978× → 0.980× ✓ | -0.2% |
| Backprop, large | 0.949× → 0.951× ✓ | -0.1% | 0.946× → 0.948× ✓ | -0.2% |
| Merge Sort, small | 1.006× → 0.950× | +5.9% | 0.858× → 0.879× ✓ | -2.4% |
| Backprop, stock | 0.950× → 0.949× ✓ | +0.1% | 0.945× → 0.948× ✓ | -0.3% |
| Stencil 3D, small | 0.868× → 0.867× ✓ | 0.0% | 1.000× → 1.184× | -15.5% |
| MD KNN, large | 0.857× → 0.862× ✓ | -0.6% | 0.797× → 0.802× ✓ | -0.6% |
| MD KNN, stock | 0.818× → 0.813× ✓ | +0.6% | 0.916× → 0.874× ✓ | +4.8% |
| Merge Sort, stock | 0.626× → 0.624× ✓ | +0.4% | 0.595× → 0.595× ✓ | 0.0% |
| Stencil 3D, stock | 0.585× → 0.604× ✓ | -3.2% | 0.538× → 0.534× ✓ | +0.6% |
| Merge Sort, large | 0.550× → 0.548× ✓ | +0.3% | 0.540× → 0.544× ✓ | -0.7% |
| Needleman–Wunsch, stock | 0.545× → 0.540× ✓ | +0.9% | 0.591× → 0.590× ✓ | +0.1% |
| Needleman–Wunsch, large | 0.441× → 0.439× ✓ | +0.5% | 0.462× → 0.460× ✓ | +0.4% |


## Stencil 3D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| stencil3d/small | Complete call | 0.868× → 0.867× | 0.0% (-6.4% to +8.5%) | -1.7% (-7.8% to +7.0%) | +2.6% (-5.1% to +11.0%) | -17.1% (-22.7% to -8.6%) | -4.4% (-7.7% to -0.3%) |
| stencil3d/small | Compiled entry | 1.000× → 1.184× | -15.5% (-22.6% to -7.0%) | +1.2% (-8.6% to +12.0%) | -10.6% (-18.4% to 0.0%) | -7.2% (-11.9% to +2.2%) | -8.2% (-11.8% to -3.3%) |
| stencil3d/stock | Complete call | 0.585× → 0.604× | -3.2% (-6.6% to +2.2%) | -2.1% (-3.6% to +1.3%) | +1.1% (-3.5% to +3.3%) | -0.3% (-4.0% to +7.4%) | -1.1% (-2.7% to +1.4%) |
| stencil3d/stock | Compiled entry | 0.538× → 0.534× | +0.6% (-3.1% to +6.8%) | 0.0% (-1.6% to +4.2%) | -0.6% (-3.7% to +3.2%) | +1.0% (-2.5% to +2.9%) | +0.2% (-1.2% to +2.4%) |
| stencil3d/large | Complete call | 0.993× → 1.003× | -1.0% (-5.2% to +2.0%) | -0.3% (-1.8% to +3.7%) | -1.1% (-4.0% to +0.9%) | +0.9% (-3.4% to +6.1%) | -0.4% (-2.1% to +1.4%) |
| stencil3d/large | Compiled entry | 0.940× → 0.931× | +0.9% (-2.0% to +3.2%) | -0.3% (-2.8% to +1.0%) | -0.2% (-2.6% to +2.5%) | -0.8% (-4.1% to +2.8%) | -0.1% (-1.5% to +1.2%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| stencil3d/small | Complete call | 0.877× | 0.917× | -4.4% (-7.7% to -0.3%) | 0.938× |
| stencil3d/small | Compiled entry | 1.108× | 1.208× | -8.2% (-11.8% to -3.3%) | 1.235× |
| stencil3d/stock | Complete call | 0.602× | 0.608× | -1.1% (-2.7% to +1.4%) | 0.618× |
| stencil3d/stock | Compiled entry | 0.533× | 0.532× | +0.2% (-1.2% to +2.4%) | 0.538× |
| stencil3d/large | Complete call | 1.001× | 1.005× | -0.4% (-2.1% to +1.4%) | 1.022× |
| stencil3d/large | Compiled entry | 0.950× | 0.951× | -0.1% (-1.5% to +1.2%) | 0.965× |

## Complete rows

| Case | Reached instructions | Edge lanes handled by fixed coefficients | Result cells written | Packed bytes read |
| --- | ---: | ---: | ---: | ---: |
| stencil3d/small | 10,624 → 9,426 | 392 | 2,048 → 2,048 | 21,952 → 21,952 |
| stencil3d/stock | 86,354 → 80,904 | 1,800 | 16,384 → 16,384 | 201,600 → 201,600 |
| stencil3d/large | 198,637 → 189,907 | 2,888 | 38,400 → 38,400 | 485,184 → 485,184 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.086× → 1.073× |
| Compiled entry | 1.144× → 1.139× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 10/30.
