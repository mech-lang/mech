# Checked halfword window results

Compared `e7c57b3e4d` and `6528ab642a` against strict Clang 23.1.4 C on Apple M3.

A compiler-derived sum of absolute coefficient weights bounds each product and final sum for immutable linear windows. The packed input scan checks the tighter magnitude. On success a single eight-cell group computes the whole expression and selects edges before widening for the original output.
The fallback to the original word-width computation runs before publication on an out-of-range input. All 30 optimization cases passed the strict Clang check from original and decoded programs. The native shape tests cover 2,016 cases, with 1,832 linked status and recovery comparisons.
All changed cases have 48 paired blocks at each boundary in each of four matched placements. Counts below follow instruction replay on the frozen inputs.
Keep equal-copy-spans. The tighter product bound halves the reached multiply and accumulate count without reducing window input, packing, or output traffic. The small compiled entry regresses 8.03% across all four placements (95% interval −12.53% to −3.91%). Neither boundary improves reliably at any size, including the large complete call, whose matched primary result improves but whose four-placement result is −0.56% (−2.23% to +1.71%). No holdout was touched. Target a reduction in traffic next.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.655× → 2.487× | +6.8% | 2.717× → 2.718× | 0.0% |
| Stencil 2D, stock | 2.024× → 2.060× | -1.8% | 2.368× → 2.424× | -2.3% |
| MD Grid, small | 1.617× → 1.678× | -3.6% | 1.621× → 1.500× | +8.1% |
| SpMV CRS, stock | 1.716× → 1.639× | +4.7% | 1.463× → 1.500× | -2.5% |
| SpMV ELLPACK, small | 1.542× → 1.636× | -5.8% | 1.649× → 1.579× | +4.5% |
| SpMV CRS, small | 1.641× → 1.567× | +4.7% | 1.534× → 1.416× | +8.3% |
| MD KNN, small | 1.511× → 1.545× | -2.2% | 1.239× → 1.224× | +1.2% |
| Radix Sort, small | 1.485× → 1.505× | -1.3% | 1.455× → 1.443× | +0.8% |
| SpMV CRS, large | 1.271× → 1.481× | -14.2% | 1.320× → 1.272× | +3.7% |
| Stencil 2D, large | 1.326× → 1.328× | -0.1% | 1.532× → 1.549× | -1.1% |
| Radix Sort, large | 1.294× → 1.315× | -1.6% | 1.312× → 1.316× | -0.3% |
| Needleman–Wunsch, small | 1.329× → 1.239× | +7.3% | 1.424× → 1.448× | -1.7% |
| MD Grid, stock | 1.203× → 1.216× | -1.0% | 1.167× → 1.201× | -2.8% |
| Radix Sort, stock | 1.179× → 1.188× | -0.8% | 1.216× → 1.219× | -0.3% |
| SpMV ELLPACK, large | 1.219× → 1.167× | +4.5% | 1.965× → 1.942× | +1.2% |
| Stencil 2D, small | 1.037× → 1.019× | +1.8% | 2.333× → 2.388× | -2.3% |
| Backprop, small | 0.986× → 0.990× ✓ | -0.4% | 0.978× → 0.976× ✓ | +0.2% |
| MD Grid, large | 0.994× → 0.987× ✓ | +0.7% | 0.972× → 0.980× ✓ | -0.8% |
| Stencil 3D, large | 1.020× → 0.979× | +4.2% | 0.953× → 0.945× ✓ | +0.8% |
| Backprop, stock | 0.950× → 0.951× ✓ | -0.1% | 0.946× → 0.948× ✓ | -0.2% |
| Backprop, large | 0.950× → 0.949× ✓ | +0.1% | 0.947× → 0.948× ✓ | -0.1% |
| Merge Sort, small | 0.914× → 0.909× ✓ | +0.6% | 0.809× → 0.806× ✓ | +0.4% |
| Stencil 3D, small | 0.835× → 0.888× ✓ | -5.9% | 1.014× → 1.132× | -10.5% |
| MD KNN, large | 0.851× → 0.842× ✓ | +1.0% | 0.806× → 0.810× ✓ | -0.5% |
| MD KNN, stock | 0.802× → 0.826× ✓ | -2.9% | 0.918× → 0.927× ✓ | -0.9% |
| Stencil 3D, stock | 0.605× → 0.613× ✓ | -1.3% | 0.536× → 0.538× ✓ | -0.3% |
| Merge Sort, stock | 0.571× → 0.571× ✓ | 0.0% | 0.547× → 0.551× ✓ | -0.7% |
| Needleman–Wunsch, stock | 0.538× → 0.549× ✓ | -1.9% | 0.594× → 0.597× ✓ | -0.4% |
| Merge Sort, large | 0.510× → 0.513× ✓ | -0.7% | 0.506× → 0.502× ✓ | +0.8% |
| Needleman–Wunsch, large | 0.444× → 0.444× ✓ | +0.1% | 0.456× → 0.456× ✓ | -0.1% |


## Stencil 3D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| stencil3d/small | Complete call | 0.835× → 0.888× | -5.9% (-12.3% to +0.9%) | +13.5% (+3.7% to +21.5%) | -0.8% (-6.1% to +5.9%) | -9.4% (-17.0% to -1.6%) | -1.0% (-4.7% to +2.5%) |
| stencil3d/small | Compiled entry | 1.014× → 1.132× | -10.5% (-19.2% to -2.3%) | +2.5% (-5.0% to +11.1%) | -13.6% (-20.4% to -3.7%) | -9.7% (-18.9% to -2.1%) | -8.0% (-12.5% to -3.9%) |
| stencil3d/stock | Complete call | 0.605× → 0.613× | -1.3% (-10.0% to +3.2%) | -4.3% (-7.0% to -0.3%) | +1.6% (-0.5% to +6.1%) | +1.5% (-1.0% to +3.7%) | -0.6% (-3.0% to +1.4%) |
| stencil3d/stock | Compiled entry | 0.536× → 0.538× | -0.3% (-4.1% to +4.7%) | -2.4% (-7.3% to 0.0%) | +3.8% (+0.3% to +6.9%) | -0.9% (-4.8% to +3.4%) | 0.0% (-2.0% to +1.9%) |
| stencil3d/large | Complete call | 1.020× → 0.979× | +4.2% (-1.5% to +8.3%) | -1.7% (-3.7% to +1.3%) | -0.3% (-3.6% to +2.8%) | -4.3% (-7.7% to +2.2%) | -0.6% (-2.2% to +1.7%) |
| stencil3d/large | Compiled entry | 0.953× → 0.945× | +0.8% (-1.7% to +5.0%) | +1.1% (-5.1% to +3.3%) | -0.5% (-2.8% to +0.8%) | -2.7% (-6.1% to +1.3%) | -0.3% (-2.3% to +1.1%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| stencil3d/small | Complete call | 0.872× | 0.881× | -1.0% (-4.7% to +2.5%) | 0.907× |
| stencil3d/small | Compiled entry | 1.079× | 1.174× | -8.0% (-12.5% to -3.9%) | 1.221× |
| stencil3d/stock | Complete call | 0.616× | 0.620× | -0.6% (-3.0% to +1.4%) | 0.636× |
| stencil3d/stock | Compiled entry | 0.535× | 0.535× | 0.0% (-2.0% to +1.9%) | 0.545× |
| stencil3d/large | Complete call | 1.001× | 1.007× | -0.6% (-2.2% to +1.7%) | 1.021× |
| stencil3d/large | Compiled entry | 0.953× | 0.956× | -0.3% (-2.3% to +1.1%) | 0.974× |

## Complete rows

| Case | Reached instructions | Copied edge lanes | Result cells written | Packed bytes read |
| --- | ---: | ---: | ---: | ---: |
| stencil3d/small | 10,624 → 9,850 | 392 | 2,048 → 2,048 | 21,952 → 21,952 |
| stencil3d/stock | 86,354 → 84,575 | 1,800 | 16,384 → 16,384 | 201,600 → 201,600 |
| stencil3d/large | 198,637 → 195,773 | 2,888 | 38,400 → 38,400 | 485,184 → 485,184 |

## Signed lane work

A single division before packing establishes the dynamic limit on each call. The ordinary signed scan still validates fixed coefficients. The replay distinguishes these early scalar loads from the beginning of result publication and checks the first and last valid values for both signs. Every observed output cell was compared with the original expression. The row counts include low and high products and accumulations, with each SIMD instruction counted once.

| Case | Multiply and multiply-add instructions | Edge blends | Extra scalar divisions |
| --- | ---: | ---: | ---: |
| stencil3d/small | 784 → 392 | 392 → 196 | 1 |
| stencil3d/stock | 7,200 → 3,600 | 1,800 → 1,800 | 1 |
| stencil3d/large | 17,328 → 8,664 | 2,888 → 2,888 | 1 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.075× → 1.079× |
| Compiled entry | 1.124× → 1.124× |

Cases below the unrounded upper 95% bound at both boundaries went from 11/30 to 12/30.
