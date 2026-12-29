# MachSuite timings for Mech `16d8b4a02e`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `8e1d980dc5` and `16d8b4a02e` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.096× → 1.091× | +0.4% | 13/30 | 1.133× → 1.151× | -1.5% | 13/30 |
| Frozen holdout | 3.156× → 3.159× | -0.1% | 1/9 | 3.160× → 3.186× | -0.8% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.421× → 2.651× | -8.7% | 2.704× → 2.713× | -0.4% |
| Stencil 2D, stock | 2.110× → 2.110× | 0.0% | 2.418× → 2.441× | -1.0% |
| SpMV CRS, stock | 1.825× → 1.737× | +5.0% | 1.546× → 1.704× | -9.2% |
| SpMV ELLPACK, small | 1.706× → 1.679× | +1.6% | 1.444× → 1.587× | -9.0% |
| SpMV CRS, small | 1.609× → 1.653× | -2.7% | 1.642× → 1.660× | -1.1% |
| MD Grid, small | 1.629× → 1.651× | -1.3% | 1.459× → 1.500× | -2.7% |
| Radix Sort, small | 1.540× → 1.513× | +1.8% | 1.445× → 1.490× | -3.0% |
| MD KNN, small | 1.493× → 1.500× | -0.5% | 1.291× → 1.261× | +2.4% |
| SpMV CRS, large | 1.532× → 1.417× | +8.1% | 1.570× → 1.609× | -2.4% |
| Stencil 2D, large | 1.345× → 1.388× | -3.1% | 1.550× → 1.573× | -1.5% |
| Radix Sort, large | 1.320× → 1.313× | +0.5% | 1.329× → 1.325× | +0.3% |
| SpMV ELLPACK, large | 1.338× → 1.292× | +3.6% | 1.891× → 1.994× | -5.2% |
| Needleman–Wunsch, small | 1.408× → 1.257× | +12.0% | 1.429× → 1.518× | -5.9% |
| MD Grid, stock | 1.150× → 1.198× | -3.9% | 1.162× → 1.179× | -1.4% |
| Radix Sort, stock | 1.185× → 1.180× | +0.5% | 1.220× → 1.219× | +0.1% |
| Stencil 2D, small | 1.048× → 1.077× | -2.7% | 2.315× → 2.342× | -1.1% |
| Backprop, small | 0.987× → 0.987× ✓ | 0.0% | 0.979× → 0.979× ✓ | +0.1% |
| MD Grid, large | 0.974× → 0.977× ✓ | -0.3% | 0.968× → 0.968× ✓ | 0.0% |
| Stencil 3D, large | 0.971× → 0.966× | +0.6% | 0.890× → 0.913× ✓ | -2.5% |
| Backprop, stock | 0.952× → 0.951× ✓ | 0.0% | 0.951× → 0.950× ✓ | +0.1% |
| Backprop, large | 0.949× → 0.949× ✓ | 0.0% | 0.948× → 0.947× ✓ | +0.1% |
| Stencil 3D, small | 0.921× → 0.928× ✓ | -0.8% | 1.184× → 1.236× | -4.2% |
| Merge Sort, small | 0.938× → 0.918× ✓ | +2.2% | 0.829× → 0.829× ✓ | 0.0% |
| MD KNN, large | 0.879× → 0.860× ✓ | +2.1% | 0.811× → 0.817× ✓ | -0.7% |
| MD KNN, stock | 0.815× → 0.829× ✓ | -1.7% | 0.923× → 0.879× ✓ | +5.0% |
| Merge Sort, stock | 0.586× → 0.581× ✓ | +0.9% | 0.555× → 0.562× ✓ | -1.2% |
| Stencil 3D, stock | 0.570× → 0.570× ✓ | 0.0% | 0.514× → 0.512× ✓ | +0.3% |
| Needleman–Wunsch, stock | 0.559× → 0.557× ✓ | +0.3% | 0.608× → 0.612× ✓ | -0.7% |
| Merge Sort, large | 0.511× → 0.512× ✓ | -0.2% | 0.505× → 0.506× ✓ | -0.3% |
| Needleman–Wunsch, large | 0.444× → 0.442× ✓ | +0.3% | 0.463× → 0.460× ✓ | +0.7% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.211× → 9.238× | -0.3% | 9.123× → 9.127× | 0.0% |
| AES | 8.695× → 8.834× | -1.6% | 9.500× → 9.467× | +0.3% |
| Viterbi | 8.088× → 8.085× | 0.0% | 8.129× → 8.135× | -0.1% |
| FFT Transpose | 6.799× → 6.755× | +0.7% | 6.610× → 6.554× | +0.9% |
| BFS Queue | 2.765× → 2.751× | +0.5% | 2.986× → 3.051× | -2.1% |
| BFS Bulk | 2.395× → 2.387× | +0.4% | 2.263× → 2.409× | -6.1% |
| GEMM Blocked | 2.226× → 2.227× | 0.0% | 2.124× → 2.131× | -0.4% |
| KMP | 1.767× → 1.764× | +0.1% | 1.754× → 1.750× | +0.2% |
| GEMM Cubic | 0.271× → 0.272× ✓ | -0.6% | 0.268× → 0.268× ✓ | +0.3% |

## Compiler evidence

If a vector touches exactly one border, a weighted sum of two products can preserve its edge input by substituting one and zero in independent broadcast slots on the border only. Literal constants are unchanged. The row body retains ordered arithmetic and uses preselected weights instead of widening and selecting each output edge.

The fallback to the original word-width computation runs before publication on an out-of-range input. All 30 optimization cases passed the strict Clang check from original and decoded programs. The native shape tests cover 1,008 cases, with 1,832 linked status and recovery comparisons.

All changed cases have 48 paired blocks at each boundary in each of four matched placements. Counts below follow instruction replay on the frozen inputs.

The initial experiment supported improvements on stock and large entry of 3.80% and 2.11%. The narrower rule reproduces all 48 corresponding linked workers at the same addresses and returns the other 28 optimization objects to the published compiler. The new four-placement comparison has no supported regression. Stock entry improves by 1.68% (−0.03% to +4.67%) and large by 1.46% (−0.43% to +3.80%). These fresh results are inconclusive and are reported separately. Retain the earlier supported changes on the identical objects.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Stencil 3D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| stencil3d/stock | Complete call | 0.570× → 0.570× | 0.0% (-3.5% to +4.7%) | +0.5% (-1.8% to +4.5%) | -0.3% (-3.9% to +5.2%) | +4.0% (-3.1% to +11.6%) | +1.0% (-1.2% to +3.8%) |
| stencil3d/stock | Compiled entry | 0.514× → 0.512× | +0.3% (-2.6% to +5.6%) | +2.2% (-1.9% to +6.3%) | +0.6% (-3.1% to +6.0%) | +3.6% (-0.6% to +10.8%) | +1.7% (0.0% to +4.7%) |
| stencil3d/large | Complete call | 0.971× → 0.966× | +0.6% (-4.0% to +4.2%) | -1.4% (-4.5% to +3.2%) | +3.1% (-1.3% to +7.5%) | +0.1% (-3.3% to +6.0%) | +0.6% (-1.2% to +3.0%) |
| stencil3d/large | Compiled entry | 0.890× → 0.913× | -2.5% (-5.8% to +2.4%) | +2.0% (-2.1% to +5.7%) | -0.3% (-3.1% to +2.6%) | +6.9% (+2.2% to +13.0%) | +1.5% (-0.4% to +3.8%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| stencil3d/stock | Complete call | 0.602× | 0.596× | +1.0% (-1.2% to +3.8%) | 0.606× |
| stencil3d/stock | Compiled entry | 0.533× | 0.524× | +1.7% (0.0% to +4.7%) | 0.529× |
| stencil3d/large | Complete call | 0.976× | 0.971× | +0.6% (-1.2% to +3.0%) | 0.985× |
| stencil3d/large | Compiled entry | 0.931× | 0.917× | +1.5% (-0.4% to +3.8%) | 0.930× |

## Complete rows

| Case | Reached instructions | Edge-only widenings | Result cells written | Packed bytes read |
| --- | ---: | ---: | ---: | ---: |
| stencil3d/stock | 84,614 → 79,424 | 1,800 → 0 | 16,384 → 16,384 | 88,320 → 88,320 |
| stencil3d/large | 194,381 → 185,983 | 2,888 → 0 | 38,400 → 38,400 | 211,584 → 211,584 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.096× → 1.091× |
| Compiled entry | 1.133× → 1.151× |

Cases below the unrounded upper 95% bound at both boundaries went from 12/30 to 12/30.
