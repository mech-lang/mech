# MachSuite timings for Mech `f5713c28e1`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `9d0ae23194` and `f5713c28e1` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.079× → 1.078× | +0.1% | 14/30 | 1.130× → 1.131× | -0.1% | 12/30 |
| Frozen holdout | 3.261× → 3.263× | 0.0% | 1/9 | 3.297× → 3.266× | +1.0% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.108× → 2.850× | -26.0% | 2.614× → 2.717× | -3.8% |
| Stencil 2D, stock | 2.037× → 2.018× | +0.9% | 2.524× → 2.434× | +3.7% |
| SpMV CRS, stock | 1.779× → 1.771× | +0.5% | 1.481× → 1.510× | -1.9% |
| MD Grid, small | 1.694× → 1.689× | +0.3% | 1.553× → 1.578× | -1.6% |
| SpMV ELLPACK, small | 1.750× → 1.639× | +6.8% | 1.684× → 1.584× | +6.3% |
| SpMV CRS, small | 1.648× → 1.618× | +1.8% | 1.533× → 1.450× | +5.7% |
| Radix Sort, small | 1.475× → 1.503× | -1.9% | 1.460× → 1.456× | +0.2% |
| MD KNN, small | 1.507× → 1.486× | +1.4% | 1.224× → 1.284× | -4.6% |
| Needleman–Wunsch, small | 1.272× → 1.351× | -5.9% | 1.430× → 1.409× | +1.5% |
| Stencil 2D, large | 1.340× → 1.328× | +0.9% | 1.573× → 1.524× | +3.2% |
| Radix Sort, large | 1.315× → 1.289× | +2.0% | 1.318× → 1.322× | -0.4% |
| MD Grid, stock | 1.207× → 1.221× | -1.1% | 1.076× → 1.168× | -7.9% |
| SpMV ELLPACK, large | 1.266× → 1.207× | +4.9% | 1.879× → 1.908× | -1.5% |
| Radix Sort, stock | 1.191× → 1.182× | +0.7% | 1.228× → 1.229× | -0.1% |
| SpMV CRS, large | 1.379× → 1.122× | +22.9% | 1.479× → 1.637× | -9.6% |
| Stencil 2D, small | 0.972× → 1.019× | -4.5% | 2.205× → 2.154× | +2.4% |
| Backprop, small | 0.986× → 0.985× ✓ | +0.1% | 0.980× → 0.978× ✓ | +0.2% |
| MD Grid, large | 0.982× → 0.979× ✓ | +0.4% | 0.969× → 0.973× ✓ | -0.4% |
| Backprop, stock | 0.950× → 0.951× ✓ | -0.1% | 0.949× → 0.949× ✓ | 0.0% |
| Backprop, large | 0.949× → 0.949× ✓ | 0.0% | 0.947× → 0.949× ✓ | -0.2% |
| Stencil 3D, large | 0.993× → 0.946× ✓ | +5.0% | 0.955× → 0.906× ✓ | +5.4% |
| Merge Sort, small | 0.902× → 0.941× ✓ | -4.1% | 0.818× → 0.818× ✓ | 0.0% |
| MD KNN, large | 0.859× → 0.861× ✓ | -0.2% | 0.811× → 0.803× ✓ | +1.0% |
| Stencil 3D, small | 0.886× → 0.857× ✓ | +3.3% | 1.077× → 1.064× | +1.2% |
| MD KNN, stock | 0.820× → 0.815× ✓ | +0.6% | 0.992× → 0.975× | +1.7% |
| Stencil 3D, stock | 0.611× → 0.601× ✓ | +1.6% | 0.533× → 0.528× ✓ | +0.9% |
| Merge Sort, stock | 0.582× → 0.586× ✓ | -0.7% | 0.546× → 0.555× ✓ | -1.7% |
| Needleman–Wunsch, stock | 0.551× → 0.544× ✓ | +1.2% | 0.597× → 0.600× ✓ | -0.6% |
| Merge Sort, large | 0.514× → 0.516× ✓ | -0.5% | 0.502× → 0.503× ✓ | -0.2% |
| Needleman–Wunsch, large | 0.438× → 0.438× ✓ | 0.0% | 0.460× → 0.460× ✓ | +0.1% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 12.108× → 12.185× | -0.6% | 14.961× → 14.695× | +1.8% |
| FFT | 9.327× → 9.283× | +0.5% | 9.021× → 9.142× | -1.3% |
| Viterbi | 8.096× → 8.109× | -0.2% | 8.147× → 8.139× | +0.1% |
| FFT Transpose | 6.550× → 6.563× | -0.2% | 6.431× → 6.440× | -0.1% |
| BFS Queue | 2.750× → 2.782× | -1.2% | 2.907× → 2.671× | +8.8% |
| BFS Bulk | 2.383× → 2.345× | +1.6% | 2.228× → 2.237× | -0.4% |
| GEMM Blocked | 2.256× → 2.253× | +0.1% | 2.138× → 2.122× | +0.7% |
| KMP | 1.734× → 1.729× | +0.2% | 1.760× → 1.757× | +0.2% |
| GEMM Cubic | 0.272× → 0.274× ✓ | -0.7% | 0.267× → 0.269× ✓ | -0.8% |

## Compiler evidence

The compiler proves that three adjacent packed rows belong to one immutable input. Two are carried and one new row is loaded per step. Exact byte extracts replace shifted reads. The scan, copied edges, private storage, additions and ordered products stay the same. The replay checks all bytes at the signed guard endpoints as well as the original fixtures.

The fallback to the original word-width computation runs before publication on an out-of-range input. All 30 optimization cases passed the strict Clang check from original and decoded programs. The native shape tests cover 1,008 cases, with 1,832 linked status and recovery comparisons.

All changed cases have 48 paired blocks at each boundary in each of four matched placements. Counts below follow instruction replay on the frozen inputs.

Keep the complete-row carry. Across all four placements, large Stencil 3D improves from 0.997× to 0.953× on complete calls (+4.67%, 95% +2.66% to +6.81%, upper Mech/C 0.971×) and 0.955× to 0.903× at entry (+5.71%, +4.05% to +7.30%, upper 0.915×). Small and stock changes are inconclusive. Small entry remains above parity. The primary schedule adds large complete-call parity with identical code outside these three workers. The new loops introduce more register moves and extracts with no stack operands, reducing packed reads by 55–56%.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Stencil 3D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| stencil3d/small | Complete call | 0.886× → 0.857× | +3.3% (-7.2% to +8.8%) | +7.6% (0.0% to +15.6%) | +5.5% (-5.4% to +15.1%) | -13.8% (-16.9% to -7.1%) | +0.3% (-4.0% to +4.0%) |
| stencil3d/small | Compiled entry | 1.077× → 1.064× | +1.2% (-6.7% to +11.0%) | -9.0% (-20.0% to +2.3%) | -4.7% (-12.7% to +1.2%) | +12.2% (+2.3% to +21.0%) | -0.4% (-5.4% to +3.6%) |
| stencil3d/stock | Complete call | 0.611× → 0.601× | +1.6% (-4.2% to +6.8%) | -5.5% (-10.2% to +0.5%) | 0.0% (-3.8% to +5.6%) | +2.7% (-1.0% to +4.9%) | -0.4% (-2.7% to +2.2%) |
| stencil3d/stock | Compiled entry | 0.533× → 0.528× | +0.9% (-4.7% to +6.3%) | -0.3% (-4.7% to +4.1%) | +1.6% (-4.1% to +7.3%) | +2.6% (-2.8% to +7.9%) | +1.2% (-1.5% to +3.7%) |
| stencil3d/large | Complete call | 0.993× → 0.946× | +5.0% (-1.1% to +8.0%) | +6.6% (+2.7% to +12.1%) | +4.6% (+2.0% to +7.9%) | +2.5% (-0.3% to +8.1%) | +4.7% (+2.7% to +6.8%) |
| stencil3d/large | Compiled entry | 0.955× → 0.906× | +5.4% (+3.1% to +9.4%) | +6.4% (+2.4% to +9.9%) | +4.4% (+1.8% to +6.8%) | +6.6% (+2.6% to +9.4%) | +5.7% (+4.0% to +7.3%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| stencil3d/small | Complete call | 0.859× | 0.857× | +0.3% (-4.0% to +4.0%) | 0.886× |
| stencil3d/small | Compiled entry | 1.099× | 1.104× | -0.4% (-5.4% to +3.6%) | 1.137× |
| stencil3d/stock | Complete call | 0.619× | 0.621× | -0.4% (-2.7% to +2.2%) | 0.634× |
| stencil3d/stock | Compiled entry | 0.538× | 0.531× | +1.2% (-1.5% to +3.7%) | 0.546× |
| stencil3d/large | Complete call | 0.997× | 0.953× | +4.7% (+2.7% to +6.8%) | 0.971× |
| stencil3d/large | Compiled entry | 0.955× | 0.903× | +5.7% (+4.0% to +7.3%) | 0.915× |

## Complete rows

| Case | Reached instructions | Edge lanes selected | Result cells written | Packed bytes read |
| --- | ---: | ---: | ---: | ---: |
| stencil3d/small | 10,624 → 11,646 | 392 | 2,048 → 2,048 | 21,952 → 9,856 |
| stencil3d/stock | 86,354 → 88,214 | 1,800 | 16,384 → 16,384 | 201,600 → 88,320 |
| stencil3d/large | 198,637 → 201,601 | 2,888 | 38,400 → 38,400 | 485,184 → 211,584 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.079× → 1.078× |
| Compiled entry | 1.130× → 1.131× |

Cases below the unrounded upper 95% bound at both boundaries went from 11/30 to 12/30.
