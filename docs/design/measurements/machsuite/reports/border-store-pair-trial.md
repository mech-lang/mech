# Store literal borders with the last vector of a batched row

Compared `c9e7c9fb9c` and `af408dc750` against strict Clang 23.1.4 C on Apple M3.

A later valid row proves that the input scans already cover the right border of the current batch. Private stores use the literal value for the last pair. Single rows and unproved batches keep the earlier addressing and checks.
The fallback to the original word-width computation runs before publication on an out-of-range input. All 30 optimization cases passed the strict Clang check from original and decoded programs. The native shape tests cover 1,008 cases, with 1,832 linked status and recovery comparisons.
All changed cases have 48 paired blocks at each boundary in each of four matched placements. Counts below follow instruction replay on the frozen inputs.
Combining the final two border cells saves 246 written cells and 123 upper-pair widenings. Neither matched confidence interval excludes zero. Keep the previous compiler and the full measured experiment on the diagnostic branch. Holdout remains sealed.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.728× → 2.463× | +10.7% | 2.904× → 2.798× | +3.8% |
| Stencil 2D, stock | 1.964× → 2.000× | -1.8% | 2.363× → 2.370× | -0.3% |
| MD Grid, small | 1.747× → 1.769× | -1.2% | 1.628× → 1.606× | +1.4% |
| SpMV CRS, stock | 1.762× → 1.762× | 0.0% | 1.764× → 1.636× | +7.8% |
| SpMV CRS, small | 1.714× → 1.713× | 0.0% | 1.714× → 1.678× | +2.1% |
| SpMV ELLPACK, small | 1.676× → 1.649× | +1.6% | 1.661× → 1.679× | -1.1% |
| MD KNN, small | 1.486× → 1.542× | -3.6% | 1.384× → 1.316× | +5.1% |
| Radix Sort, small | 1.517× → 1.499× | +1.2% | 1.497× → 1.481× | +1.1% |
| SpMV CRS, large | 1.570× → 1.383× | +13.5% | 1.662× → 1.682× | -1.2% |
| Needleman–Wunsch, small | 1.384× → 1.373× | +0.8% | 1.458× → 1.449× | +0.6% |
| Stencil 2D, large | 1.324× → 1.345× | -1.5% | 1.545× → 1.549× | -0.3% |
| Radix Sort, large | 1.317× → 1.307× | +0.7% | 1.307× → 1.311× | -0.3% |
| SpMV ELLPACK, large | 1.245× → 1.260× | -1.2% | 2.041× → 2.070× | -1.4% |
| Radix Sort, stock | 1.199× → 1.203× | -0.3% | 1.234× → 1.220× | +1.1% |
| MD Grid, stock | 1.161× → 1.086× | +6.9% | 1.079× → 1.067× | +1.1% |
| Stencil 2D, small | 1.000× → 0.991× | +0.9% | 2.154× → 2.205× | -2.3% |
| Backprop, small | 0.988× → 0.988× ✓ | 0.0% | 0.976× → 0.978× ✓ | -0.1% |
| Merge Sort, small | 0.974× → 0.959× ✓ | +1.5% | 0.850× → 0.847× ✓ | +0.3% |
| Backprop, large | 0.948× → 0.950× ✓ | -0.2% | 0.946× → 0.944× ✓ | +0.2% |
| Stencil 3D, small | 0.935× → 0.950× ✓ | -1.5% | 1.166× → 1.205× | -3.2% |
| Backprop, stock | 0.950× → 0.950× ✓ | +0.1% | 0.951× → 0.949× ✓ | +0.3% |
| MD Grid, large | 0.927× → 0.925× ✓ | +0.2% | 0.916× → 0.918× ✓ | -0.1% |
| Stencil 3D, large | 0.898× → 0.918× ✓ | -2.1% | 0.907× → 0.899× ✓ | +1.0% |
| MD KNN, large | 0.849× → 0.863× ✓ | -1.7% | 0.816× → 0.812× ✓ | +0.5% |
| MD KNN, stock | 0.855× → 0.818× ✓ | +4.6% | 0.937× → 0.928× ✓ | +0.9% |
| Merge Sort, stock | 0.583× → 0.579× ✓ | +0.6% | 0.547× → 0.548× ✓ | -0.3% |
| Stencil 3D, stock | 0.577× → 0.566× ✓ | +1.9% | 0.508× → 0.498× ✓ | +2.0% |
| Needleman–Wunsch, stock | 0.551× → 0.554× ✓ | -0.5% | 0.603× → 0.602× ✓ | +0.1% |
| Merge Sort, large | 0.511× → 0.513× ✓ | -0.3% | 0.505× → 0.506× ✓ | -0.1% |
| Needleman–Wunsch, large | 0.439× → 0.440× ✓ | -0.3% | 0.461× → 0.458× ✓ | +0.8% |


## Stencil 2D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| stencil2d/stock | Complete call | 1.964× → 2.000× | -1.8% (-4.7% to +1.8%) | +0.3% (-6.9% to +6.3%) | +3.7% (-3.0% to +6.8%) | +1.8% (-1.7% to +5.2%) | +1.0% (-2.1% to +3.0%) |
| stencil2d/stock | Compiled entry | 2.363× → 2.370× | -0.3% (-4.5% to +3.7%) | -1.6% (-6.7% to +2.6%) | +1.9% (-2.8% to +6.9%) | -1.0% (-4.1% to +6.4%) | -0.3% (-2.5% to +2.4%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| stencil2d/stock | Complete call | 2.098× | 2.078× | +1.0% (-2.1% to +3.0%) | 2.143× |
| stencil2d/stock | Compiled entry | 2.423× | 2.429× | -0.3% (-2.5% to +2.4%) | 2.481× |

## Batched rows

| Case | Reached instructions | Result writes in cells | Upper pair widenings | Packed bytes read |
| --- | ---: | ---: | ---: | ---: |
| stencil2d/stock | 48,106 → 47,614 | 8,444 → 8,198 | 2,016 → 1,893 | 82,176 → 82,176 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.093× → 1.083× |
| Compiled entry | 1.153× → 1.146× |

Cases below the unrounded upper 95% bound at both boundaries went from 13/30 to 13/30.
