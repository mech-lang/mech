# Share packed addresses within a complete vector row

Compared `c9e7c9fb9c` and `0beddd0ba5` against strict Clang 23.1.4 C on Apple M3.

For a one-vector row, address the arriving vector and uncached taps of the same input relative to their minimum displacement when all offsets fit scaled vector loads. The other 29 objects are unchanged. All input addresses, extracts and ordered arithmetic stay the same, as do the checked boundaries and scratch lifetime.
The fallback to the original word-width computation runs before publication on an out-of-range input. All 30 optimization cases passed the strict Clang check from original and decoded programs. The native shape tests cover 1,152 cases, with 1,832 linked status and recovery comparisons.
All changed cases have 48 paired blocks at each boundary in each of four matched placements. Counts below follow instruction replay on the frozen inputs.
The three loads now use one address calculation. Reached instructions fall by 10.0%. Across four matched placements the small complete call loses 4.16% (95% −7.71% to −0.21%) and entry is inconclusive. The same-buffer warm leaf alone gains 0.76% at both placements. Cold and instrumented entry comparisons have intervals crossing zero. They cannot isolate the cause of the whole-call loss. Keep this trial local. The original low-occupancy 4D fixture correctly declines the entire window optimization. Two added shapes reach the shared base and pass in both forms. The holdout remains sealed.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.542× → 2.183× | +16.4% | 2.643× → 2.046× | +29.2% |
| Stencil 2D, stock | 2.037× → 2.062× | -1.2% | 2.307× → 2.387× | -3.4% |
| SpMV CRS, stock | 1.702× → 1.702× | 0.0% | 1.481× → 1.414× | +4.8% |
| SpMV CRS, small | 1.554× → 1.678× | -7.4% | 1.554× → 1.680× | -7.5% |
| SpMV ELLPACK, small | 1.626× → 1.612× | +0.9% | 1.576× → 1.560× | +1.1% |
| MD Grid, small | 1.687× → 1.552× | +8.7% | 1.470× → 1.456× | +0.9% |
| Radix Sort, small | 1.470× → 1.477× | -0.4% | 1.431× → 1.431× | 0.0% |
| MD KNN, small | 1.511× → 1.448× | +4.4% | 1.224× → 1.216× | +0.6% |
| Stencil 2D, large | 1.340× → 1.343× | -0.2% | 1.511× → 1.532× | -1.4% |
| Radix Sort, large | 1.288× → 1.308× | -1.5% | 1.321× → 1.321× | 0.0% |
| Needleman–Wunsch, small | 1.200× → 1.304× | -7.9% | 1.379× → 1.421× | -3.0% |
| SpMV ELLPACK, large | 1.230× → 1.199× | +2.6% | 1.834× → 1.973× | -7.0% |
| Radix Sort, stock | 1.185× → 1.183× | +0.2% | 1.224× → 1.224× | 0.0% |
| SpMV CRS, large | 1.152× → 1.181× | -2.4% | 1.276× → 1.349× | -5.4% |
| MD Grid, stock | 1.074× → 1.168× | -8.1% | 1.074× → 1.073× | +0.1% |
| Stencil 2D, small | 1.000× → 0.991× | +1.0% | 2.158× → 2.263× | -4.7% |
| Backprop, small | 0.987× → 0.987× ✓ | 0.0% | 0.973× → 0.976× ✓ | -0.2% |
| Stencil 3D, large | 1.004× → 0.969× | +3.7% | 0.914× → 0.920× ✓ | -0.6% |
| Backprop, stock | 0.949× → 0.950× ✓ | -0.1% | 0.947× → 0.949× ✓ | -0.2% |
| Backprop, large | 0.948× → 0.949× ✓ | 0.0% | 0.947× → 0.946× ✓ | +0.1% |
| MD Grid, large | 0.931× → 0.926× ✓ | +0.6% | 0.913× → 0.900× ✓ | +1.5% |
| Merge Sort, small | 0.909× → 0.900× ✓ | +1.0% | 0.806× → 0.821× ✓ | -1.8% |
| MD KNN, large | 0.854× → 0.855× ✓ | -0.1% | 0.801× → 0.796× ✓ | +0.6% |
| Stencil 3D, small | 0.858× → 0.843× ✓ | +1.8% | 1.108× → 1.243× | -10.9% |
| MD KNN, stock | 0.834× → 0.808× ✓ | +3.3% | 0.940× → 0.937× ✓ | +0.3% |
| Merge Sort, stock | 0.574× → 0.578× ✓ | -0.6% | 0.548× → 0.551× ✓ | -0.5% |
| Stencil 3D, stock | 0.584× → 0.564× ✓ | +3.6% | 0.500× → 0.515× ✓ | -2.9% |
| Needleman–Wunsch, stock | 0.544× → 0.547× ✓ | -0.5% | 0.591× → 0.598× ✓ | -1.3% |
| Merge Sort, large | 0.508× → 0.513× ✓ | -1.0% | 0.504× → 0.503× ✓ | +0.1% |
| Needleman–Wunsch, large | 0.444× → 0.445× ✓ | -0.1% | 0.456× → 0.455× ✓ | +0.1% |


## Stencil 3D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| stencil3d/small | Complete call | 0.858× → 0.843× | +1.8% (-7.2% to +8.6%) | -10.3% (-15.7% to -3.6%) | -2.6% (-8.5% to +7.7%) | -5.0% (-13.8% to +2.7%) | -4.2% (-7.7% to -0.2%) |
| stencil3d/small | Compiled entry | 1.108× → 1.243× | -10.9% (-17.9% to -3.4%) | +7.3% (+2.3% to +20.0%) | +2.4% (-7.9% to +11.9%) | -8.6% (-20.4% to -1.1%) | -2.7% (-7.2% to +1.8%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| stencil3d/small | Complete call | 0.826× | 0.861× | -4.2% (-7.7% to -0.2%) | 0.888× |
| stencil3d/small | Compiled entry | 1.159× | 1.191× | -2.7% (-7.2% to +1.8%) | 1.234× |

## Complete rows

| Case | Reached instructions | Arithmetic loop iterations | Result cells written | Packed bytes read |
| --- | ---: | ---: | ---: | ---: |
| stencil3d/small | 11,646 → 10,484 | 196 → 196 | 2,048 → 2,048 | 9,856 → 9,856 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.061× → 1.056× |
| Compiled entry | 1.103× → 1.109× |

Cases below the unrounded upper 95% bound at both boundaries went from 12/30 to 12/30.
