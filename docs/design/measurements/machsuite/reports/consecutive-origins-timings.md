# MachSuite timings for Mech `dd83ff7962`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `2727cca3ee` and `dd83ff7962` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.089× → 1.077× | +1.1% | 12/30 | 1.143× → 1.140× | +0.3% | 12/30 |
| Frozen holdout | 3.268× → 3.264× | +0.1% | 1/9 | 3.298× → 3.324× | -0.8% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.521× → 2.687× | -6.2% | 2.500× → 2.596× | -3.7% |
| Stencil 2D, stock | 2.013× → 2.037× | -1.2% | 2.456× → 2.415× | +1.7% |
| SpMV CRS, stock | 1.568× → 1.621× | -3.3% | 1.408× → 1.417× | -0.6% |
| SpMV ELLPACK, small | 1.587× → 1.587× | 0.0% | 1.500× → 1.534× | -2.2% |
| MD Grid, small | 1.640× → 1.569× | +4.5% | 1.626× → 1.730× | -6.0% |
| SpMV CRS, small | 1.566× → 1.565× | 0.0% | 1.702× → 1.562× | +9.0% |
| MD KNN, small | 1.567× → 1.524× | +2.8% | 1.247× → 1.277× | -2.3% |
| Radix Sort, small | 1.473× → 1.473× | 0.0% | 1.445× → 1.456× | -0.8% |
| Stencil 2D, large | 1.334× → 1.336× | -0.1% | 1.512× → 1.544× | -2.0% |
| Radix Sort, large | 1.301× → 1.313× | -0.8% | 1.323× → 1.328× | -0.4% |
| SpMV ELLPACK, large | 1.251× → 1.284× | -2.5% | 2.135× → 1.936× | +10.3% |
| Needleman–Wunsch, small | 1.364× → 1.231× | +10.8% | 1.456× → 1.444× | +0.8% |
| Radix Sort, stock | 1.188× → 1.188× | 0.0% | 1.233× → 1.223× | +0.9% |
| MD Grid, stock | 1.290× → 1.134× | +13.8% | 1.259× → 1.242× | +1.4% |
| SpMV CRS, large | 1.241× → 1.132× | +9.6% | 1.367× → 1.272× | +7.5% |
| MD Grid, large | 1.104× → 1.052× | +4.9% | 1.091× → 1.043× | +4.6% |
| Stencil 3D, large | 1.010× → 1.011× | -0.1% | 0.918× → 0.936× ✓ | -2.0% |
| Backprop, small | 0.987× → 0.986× ✓ | +0.1% | 0.980× → 0.979× ✓ | +0.1% |
| Stencil 2D, small | 1.009× → 0.973× | +3.7% | 2.100× → 2.175× | -3.4% |
| Merge Sort, small | 0.950× → 0.959× ✓ | -0.9% | 0.880× → 0.886× ✓ | -0.7% |
| Backprop, large | 0.950× → 0.950× ✓ | 0.0% | 0.949× → 0.948× ✓ | +0.1% |
| Backprop, stock | 0.951× → 0.950× ✓ | +0.1% | 0.946× → 0.945× ✓ | +0.1% |
| Stencil 3D, small | 0.884× → 0.906× ✓ | -2.4% | 1.090× → 1.154× | -5.6% |
| MD KNN, large | 0.859× → 0.870× ✓ | -1.2% | 0.804× → 0.796× ✓ | +1.0% |
| MD KNN, stock | 0.811× → 0.809× ✓ | +0.3% | 0.978× → 0.927× ✓ | +5.5% |
| Merge Sort, stock | 0.630× → 0.636× ✓ | -0.9% | 0.615× → 0.600× ✓ | +2.5% |
| Stencil 3D, stock | 0.607× → 0.593× ✓ | +2.4% | 0.520× → 0.539× ✓ | -3.7% |
| Needleman–Wunsch, stock | 0.558× → 0.553× ✓ | +0.9% | 0.589× → 0.592× ✓ | -0.4% |
| Merge Sort, large | 0.550× → 0.551× ✓ | -0.1% | 0.544× → 0.541× ✓ | +0.6% |
| Needleman–Wunsch, large | 0.441× → 0.438× ✓ | +0.7% | 0.459× → 0.459× ✓ | 0.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 12.108× → 12.185× | -0.6% | 15.555× → 16.109× | -3.4% |
| FFT | 9.261× → 9.308× | -0.5% | 8.997× → 9.027× | -0.3% |
| Viterbi | 8.139× → 8.140× | 0.0% | 8.168× → 8.163× | +0.1% |
| FFT Transpose | 6.582× → 6.547× | +0.5% | 6.455× → 6.402× | +0.8% |
| BFS Queue | 2.800× → 2.727× | +2.7% | 2.830× → 3.028× | -6.5% |
| BFS Bulk | 2.377× → 2.377× | 0.0% | 2.289× → 2.228× | +2.8% |
| GEMM Blocked | 2.226× → 2.244× | -0.8% | 2.124× → 2.132× | -0.4% |
| KMP | 1.751× → 1.756× | -0.3% | 1.695× → 1.694× | +0.1% |
| GEMM Cubic | 0.273× → 0.273× ✓ | +0.1% | 0.268× → 0.267× ✓ | +0.3% |

## Compiler evidence

Four adjacent fixed reads may share a member traversal only under the physical stream, occupancy, borrowed-owner and independent fold proofs. A single horizontal test admits arithmetic for both origin pairs. Mixed cases individually evaluate the original guard chains before arithmetic. The following origins reuse results only with matching clipped keys and identical seed bits.

All 30 cases matched the C results from original and decoded programs. Each of 384 independent direct/packed memo checks and 162 linked recovery checks passed. Each timing boundary uses four equally weighted placements and the original strict arithmetic order.

Keep the shared traversal for two pairs of independent origins. Large complete calls improve 4.52% and compiled entries 2.82% across the four placements. Neither large interval clears C. The small and stock speedup intervals span zero, including the stock entry point estimate of −3.81%. The four-origin loop halves the horizontal comparisons in each complete group and removes three indexed vector loads, at the cost of six or seven stack reloads and more scalar rechecks. Only the three MD Grid workers changed.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## MD Grid placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First division matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.640× → 1.569× | +4.5% (-2.6% to +19.9%) | +4.4% (-5.5% to +12.6%) | -5.7% (-17.8% to +4.9%) | +19.9% (+4.7% to +25.9%) | +5.4% (-0.6% to +10.5%) |
| md-grid/small | Compiled entry | 1.626× → 1.730× | -6.0% (-17.0% to -0.6%) | +14.7% (+0.2% to +24.0%) | -12.8% (-16.6% to -5.3%) | +15.7% (-7.3% to +33.0%) | +2.1% (-4.9% to +7.5%) |
| md-grid/stock | Complete call | 1.290× → 1.134× | +13.8% (+1.4% to +18.7%) | +0.7% (-8.8% to +11.6%) | +3.4% (-6.8% to +17.7%) | +4.0% (-9.4% to +10.3%) | +5.3% (-1.1% to +9.4%) |
| md-grid/stock | Compiled entry | 1.259× → 1.242× | +1.4% (-11.8% to +5.2%) | -0.1% (-5.8% to +8.2%) | -9.2% (-13.2% to +4.9%) | -7.0% (-11.3% to +6.0%) | -3.8% (-6.8% to +1.8%) |
| md-grid/large | Complete call | 1.104× → 1.052× | +4.9% (+4.2% to +5.7%) | +4.2% (-7.8% to +4.9%) | +4.7% (-7.3% to +10.3%) | +4.3% (-6.2% to +5.3%) | +4.5% (+0.2% to +6.0%) |
| md-grid/large | Compiled entry | 1.091× → 1.043× | +4.6% (+3.7% to +7.4%) | +5.2% (-0.6% to +17.2%) | +5.0% (-4.0% to +17.8%) | -3.3% (-7.6% to +8.7%) | +2.8% (+0.3% to +7.8%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.602× | 1.520× | +5.4% (-0.6% to +10.5%) |
| md-grid/small | Compiled entry | 1.553× | 1.520× | +2.1% (-4.9% to +7.5%) |
| md-grid/stock | Complete call | 1.200× | 1.139× | +5.3% (-1.1% to +9.4%) |
| md-grid/stock | Compiled entry | 1.145× | 1.190× | -3.8% (-6.8% to +1.8%) |
| md-grid/large | Complete call | 1.103× | 1.055× | +4.5% (+0.2% to +6.0%) |
| md-grid/large | Compiled entry | 1.074× | 1.045× | +2.8% (+0.3% to +7.8%) |

## Traversal work

Counts follow the checked nonempty ranges in the input fixtures. The masked path still rechecks all mixed comparisons. Each wide arithmetic iteration reads three stream values. The preliminary inspection also found six vector reloads on small and stock or seven on large. The stack column counts the extra bytes for four-origin iterations reaching that vector arithmetic. The number of scalar lanes visiting the full guard is shown separately.

| Case | Instructions per four origins | Horizontal tests | Member scalar loads | Lanes with full guard | Extra stack bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | 68 → 65 | 1,692 → 1,171 | 5,076 → 3,513 | 156 → 260 | 45,024 |
| md-grid/stock | 68 → 65 | 6,837 → 4,436 | 20,511 → 13,308 | 444 → 756 | 215,520 |
| md-grid/large | 68 → 65 | 25,004 → 16,819 | 75,012 → 50,457 | 1,384 → 2,280 | 866,544 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.089× → 1.077× |
| Compiled entry | 1.143× → 1.140× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 11/30.
