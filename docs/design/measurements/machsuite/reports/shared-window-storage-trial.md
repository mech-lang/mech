# Shared storage for complete signed windows

Compared `f5713c28e1` and `cf9293f827` against strict Clang 23.1.4 C on Apple M3.

The private result now holds packed inputs up to their last read. Separate nonoverlap checks cover the complete halfword row and the checked word fallback. One scratch request and release disappear, saving 65,408 B on stock and 153,408 B on large. Both former second-allocation denial probes and recovery are checked against the successful reference. All remaining allocation, error, copy and cleanup observations are compared.
The fallback to the original word-width computation runs before publication on an out-of-range input. All 30 optimization cases passed the strict Clang check from original and decoded programs. The native shape tests cover 1,008 cases, with 1,824 linked status and recovery comparisons.
All changed cases have 48 paired blocks at each boundary in each of four matched placements. Counts below follow instruction replay on the frozen inputs.
Keep separate output and scratch backing on the measured target. Stock complete calls went from 0.607× to 0.693× (−12.35%) and entry from 0.532× to 0.630× (−15.46%). Large complete calls went from 0.963× to 1.032× (−6.69%) and entry from 0.910× to 1.002× (−9.21%). All four intervals show losses. The 1,152 paired numerical diagnostics used two matched arithmetic addresses and checked every machine word including literals. They found no comparable loss when changing just the scratch address or running the new leaf with resident buffers. Independent relinked workers recorded one extra page fault on each of 96 changed calls and none on the 96 baseline calls. A second diagnostic located that event inside result allocation, with all payload pages resident before computation and the same output pointer reused from warm-up in every process. The event accounting does not establish how much time the fault itself costs. No additional diagnostic contributed to the four-placement score. No holdout access.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.472× → 2.560× | -3.4% | 2.793× → 2.868× | -2.6% |
| Stencil 2D, stock | 2.048× → 2.000× | +2.4% | 2.500× → 2.483× | +0.7% |
| SpMV ELLPACK, small | 1.746× → 1.719× | +1.6% | 1.517× → 1.403× | +8.1% |
| SpMV CRS, stock | 1.714× → 1.714× | 0.0% | 1.504× → 1.579× | -4.7% |
| MD Grid, small | 1.629× → 1.607× | +1.4% | 1.451× → 1.566× | -7.3% |
| SpMV CRS, small | 1.586× → 1.529× | +3.7% | 1.526× → 1.632× | -6.5% |
| Radix Sort, small | 1.496× → 1.503× | -0.4% | 1.463× → 1.470× | -0.5% |
| MD KNN, small | 1.599× → 1.486× | +7.6% | 1.306× → 1.254× | +4.2% |
| Needleman–Wunsch, small | 1.337× → 1.349× | -0.9% | 1.388× → 1.427× | -2.8% |
| Stencil 2D, large | 1.311× → 1.319× | -0.6% | 1.538× → 1.554× | -1.1% |
| Radix Sort, large | 1.275× → 1.299× | -1.9% | 1.312× → 1.319× | -0.6% |
| SpMV ELLPACK, large | 1.211× → 1.196× | +1.3% | 2.029× → 1.994× | +1.7% |
| Radix Sort, stock | 1.199× → 1.190× | +0.8% | 1.215× → 1.214× | +0.1% |
| SpMV CRS, large | 1.170× → 1.151× | +1.6% | 1.409× → 1.463× | -3.7% |
| MD Grid, stock | 1.155× → 1.092× | +5.7% | 1.110× → 1.152× | -3.7% |
| Stencil 2D, small | 1.000× → 1.056× | -5.3% | 2.157× → 2.342× | -7.9% |
| Stencil 3D, large | 0.965× → 1.030× | -6.3% | 0.910× → 1.007× | -9.6% |
| Backprop, small | 0.988× → 0.985× ✓ | +0.2% | 0.976× → 0.978× ✓ | -0.2% |
| MD Grid, large | 0.977× → 0.973× ✓ | +0.4% | 0.971× → 0.971× ✓ | 0.0% |
| Backprop, stock | 0.951× → 0.951× ✓ | -0.1% | 0.948× → 0.949× ✓ | 0.0% |
| Backprop, large | 0.950× → 0.950× ✓ | -0.1% | 0.947× → 0.947× ✓ | 0.0% |
| Merge Sort, small | 0.932× → 0.915× ✓ | +1.9% | 0.814× → 0.808× ✓ | +0.7% |
| Stencil 3D, small | 0.911× → 0.911× ✓ | 0.0% | 1.237× → 1.211× | +2.1% |
| MD KNN, large | 0.859× → 0.859× ✓ | 0.0% | 0.807× → 0.811× ✓ | -0.5% |
| MD KNN, stock | 0.801× → 0.821× ✓ | -2.3% | 0.936× → 0.885× ✓ | +5.7% |
| Stencil 3D, stock | 0.585× → 0.694× ✓ | -15.8% | 0.523× → 0.617× ✓ | -15.2% |
| Merge Sort, stock | 0.583× → 0.580× ✓ | +0.5% | 0.546× → 0.553× ✓ | -1.4% |
| Needleman–Wunsch, stock | 0.544× → 0.543× ✓ | +0.1% | 0.600× → 0.601× ✓ | -0.1% |
| Merge Sort, large | 0.511× → 0.513× ✓ | -0.3% | 0.503× → 0.502× ✓ | +0.2% |
| Needleman–Wunsch, large | 0.442× → 0.443× ✓ | -0.2% | 0.459× → 0.458× ✓ | +0.2% |


## Stencil 3D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| stencil3d/stock | Complete call | 0.585× → 0.694× | -15.8% (-17.4% to -11.5%) | -9.2% (-13.8% to -5.3%) | -12.0% (-16.8% to -6.8%) | -12.3% (-16.1% to -8.0%) | -12.3% (-14.2% to -9.9%) |
| stencil3d/stock | Compiled entry | 0.523× → 0.617× | -15.2% (-19.7% to -12.0%) | -15.5% (-18.1% to -12.1%) | -16.5% (-19.7% to -13.8%) | -14.6% (-19.0% to -10.3%) | -15.5% (-17.5% to -13.8%) |
| stencil3d/large | Complete call | 0.965× → 1.030× | -6.3% (-11.3% to +0.7%) | -9.8% (-11.0% to -6.2%) | -6.1% (-9.0% to -3.9%) | -4.4% (-8.1% to -1.7%) | -6.7% (-8.3% to -4.6%) |
| stencil3d/large | Compiled entry | 0.910× → 1.007× | -9.6% (-12.2% to -7.7%) | -10.3% (-11.8% to -8.0%) | -9.4% (-11.7% to -7.4%) | -7.4% (-10.5% to -4.5%) | -9.2% (-10.4% to -8.2%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| stencil3d/stock | Complete call | 0.607× | 0.693× | -12.3% (-14.2% to -9.9%) | 0.703× |
| stencil3d/stock | Compiled entry | 0.532× | 0.630× | -15.5% (-17.5% to -13.8%) | 0.642× |
| stencil3d/large | Complete call | 0.963× | 1.032× | -6.7% (-8.3% to -4.6%) | 1.049× |
| stencil3d/large | Compiled entry | 0.910× | 1.002× | -9.2% (-10.4% to -8.2%) | 1.013× |

## Complete rows

| Case | Reached instructions | Edge lanes selected | Result cells written | Packed bytes read |
| --- | ---: | ---: | ---: | ---: |
| stencil3d/stock | 88,214 → 88,217 | 1,800 | 16,384 → 16,384 | 88,320 → 88,320 |
| stencil3d/large | 201,601 → 201,606 | 2,888 | 38,400 → 38,400 | 211,584 → 211,584 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.074× → 1.078× |
| Compiled entry | 1.127× → 1.146× |

Cases below the unrounded upper 95% bound at both boundaries went from 12/30 to 12/30.
