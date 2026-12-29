# Write admitted ranges directly to a private cursor

Compared `c9e7c9fb9c` and `8a0647e113` against strict Clang 23.1.4 C on Apple M3.

The checked ranges are written at the current private pointer. Only nonempty ranges advance it. The maximum clipped volume bounds every store, including the last empty range. Only the initialized nonempty prefix is published after all checked visits succeed.
The original and decoded forms matched all 30 strict C references. There were 512 direct and packed memo checks, including a three-origin span ending at the physical limit, plus 162 linked recovery checks.
Another 596 linked outcomes cover periodic gaps, inverse masks and a bad count after a partial build. All bytes, error origins, allocation counters and retries match the parent.
An additional 570 paired replay checks vary empty, first-active and last-active grids with shortened spans. Status, origin, output bytes, allocation attempts, request counts, copied bytes and subsequent valid calls agree.
All six speedup intervals cross zero across the four prespecified placements. The small entry point estimate improves by 7.59% with a lower 95% limit of −0.51%. Preserve the experiment locally. The published compiler keeps its existing path, which avoids writes to empty records. Large also gained an additional stack load in its two-origin loop. No holdout was used.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.678× → 2.737× | -2.2% | 2.590× → 2.762× | -6.2% |
| Stencil 2D, stock | 1.994× → 2.030× | -1.8% | 2.381× → 2.381× | 0.0% |
| SpMV CRS, stock | 1.756× → 1.772× | -0.9% | 1.552× → 1.552× | 0.0% |
| MD Grid, small | 1.678× → 1.722× | -2.5% | 1.475× → 1.429× | +3.3% |
| SpMV CRS, small | 1.600× → 1.656× | -3.4% | 1.620× → 1.483× | +9.3% |
| SpMV ELLPACK, small | 1.566× → 1.606× | -2.5% | 1.567× → 1.500× | +4.5% |
| MD KNN, small | 1.535× → 1.584× | -3.1% | 1.333× → 1.288× | +3.5% |
| Radix Sort, small | 1.489× → 1.492× | -0.2% | 1.471× → 1.447× | +1.6% |
| Radix Sort, large | 1.310× → 1.306× | +0.3% | 1.324× → 1.321× | +0.3% |
| Stencil 2D, large | 1.285× → 1.302× | -1.3% | 1.511× → 1.534× | -1.5% |
| Needleman–Wunsch, small | 1.258× → 1.286× | -2.2% | 1.390× → 1.471× | -5.5% |
| SpMV ELLPACK, large | 1.276× → 1.214× | +5.2% | 1.880× → 1.971× | -4.6% |
| Radix Sort, stock | 1.184× → 1.188× | -0.3% | 1.232× → 1.241× | -0.8% |
| SpMV CRS, large | 1.146× → 1.141× | +0.4% | 1.333× → 1.429× | -6.7% |
| MD Grid, stock | 1.119× → 1.084× | +3.3% | 1.091× → 1.061× | +2.8% |
| Stencil 2D, small | 1.019× → 1.000× | +1.9% | 2.199× → 2.100× | +4.7% |
| Backprop, small | 0.984× → 0.989× ✓ | -0.5% | 0.976× → 0.979× ✓ | -0.3% |
| Stencil 3D, small | 0.913× → 0.964× | -5.3% | 1.260× → 1.233× | +2.1% |
| Backprop, stock | 0.951× → 0.953× ✓ | -0.2% | 0.948× → 0.948× ✓ | 0.0% |
| Backprop, large | 0.948× → 0.949× ✓ | -0.2% | 0.948× → 0.948× ✓ | 0.0% |
| Merge Sort, small | 0.898× → 0.942× ✓ | -4.7% | 0.811× → 0.846× ✓ | -4.2% |
| Stencil 3D, large | 0.939× → 0.938× ✓ | +0.1% | 0.982× → 0.897× ✓ | +9.6% |
| MD Grid, large | 0.875× → 0.927× ✓ | -5.7% | 0.916× → 0.920× ✓ | -0.4% |
| MD KNN, large | 0.870× → 0.859× ✓ | +1.2% | 0.822× → 0.812× ✓ | +1.2% |
| MD KNN, stock | 0.820× → 0.815× ✓ | +0.6% | 0.903× → 0.942× ✓ | -4.1% |
| Merge Sort, stock | 0.592× → 0.588× ✓ | +0.7% | 0.553× → 0.553× ✓ | 0.0% |
| Stencil 3D, stock | 0.568× → 0.567× ✓ | +0.3% | 0.491× → 0.498× ✓ | -1.3% |
| Needleman–Wunsch, stock | 0.550× → 0.549× ✓ | +0.1% | 0.598× → 0.596× ✓ | +0.2% |
| Merge Sort, large | 0.515× → 0.513× ✓ | +0.4% | 0.506× → 0.505× ✓ | +0.3% |
| Needleman–Wunsch, large | 0.443× → 0.445× ✓ | -0.4% | 0.461× → 0.463× ✓ | -0.3% |


## MD Grid placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First division matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.678× → 1.722× | -2.5% (-10.8% to +5.1%) | +3.3% (-4.1% to +12.2%) | -2.8% (-8.7% to +6.2%) | -1.7% (-8.3% to +6.7%) | -1.0% (-4.5% to +3.1%) |
| md-grid/small | Compiled entry | 1.475× → 1.429× | +3.3% (-10.8% to +14.8%) | +10.8% (+3.8% to +20.3%) | +6.3% (-7.7% to +13.0%) | +10.2% (-11.7% to +19.9%) | +7.6% (-0.5% to +12.7%) |
| md-grid/stock | Complete call | 1.119× → 1.084× | +3.3% (-1.0% to +12.3%) | -9.1% (-11.0% to +0.6%) | -4.1% (-13.7% to -1.6%) | -5.7% (-11.0% to +6.0%) | -4.0% (-7.0% to +0.7%) |
| md-grid/stock | Compiled entry | 1.091× → 1.061× | +2.8% (-1.9% to +13.5%) | +3.9% (-2.9% to +8.7%) | -4.7% (-12.9% to +4.2%) | +8.1% (-1.8% to +12.8%) | +2.4% (-1.8% to +6.1%) |
| md-grid/large | Complete call | 0.875× → 0.927× | -5.7% (-9.2% to 0.0%) | +0.1% (-0.3% to +9.6%) | -0.7% (-1.1% to -0.4%) | -0.6% (-1.2% to -0.2%) | -1.7% (-2.7% to +1.4%) |
| md-grid/large | Compiled entry | 0.916× → 0.920× | -0.4% (-4.6% to +0.3%) | -0.5% (-1.1% to -0.1%) | +4.6% (-0.6% to +9.9%) | -0.9% (-7.6% to +8.6%) | +0.7% (-1.8% to +3.6%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.524× | 1.539× | -1.0% (-4.5% to +3.1%) | 1.5815× |
| md-grid/small | Compiled entry | 1.425× | 1.324× | +7.6% (-0.5% to +12.7%) | 1.4179× |
| md-grid/stock | Complete call | 1.066× | 1.110× | -4.0% (-7.0% to +0.7%) | 1.1279× |
| md-grid/stock | Compiled entry | 1.082× | 1.056× | +2.4% (-1.8% to +6.1%) | 1.0818× |
| md-grid/large | Complete call | 0.919× | 0.935× | -1.7% (-2.7% to +1.4%) | 0.9392× |
| md-grid/large | Compiled entry | 0.924× | 0.918× | +0.7% (-1.8% to +3.6%) | 0.9306× |

## Traversal work

Counts follow the admitted nonempty records on the frozen inputs. Member visits count a shared iteration once and omit any packing. Member order and all logical visits agree. Mixed guard lanes count all lanes of a group requiring further tests. Wide stack bytes count vector reloads on the common path of each wide iteration whose first comparisons permit vector arithmetic.

| Case | Groups of three | Single-origin traversals | Member visits | Mixed guard lanes | Wide loop instructions | Wide stack reads per iteration | Wide stack bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | 8 | 9 → 9 | 1,544 → 1,544 | 324 → 324 | 57 → 57 | 0 → 0 | 0 → 0 |
| md-grid/stock | 20 | 14 → 14 | 5,253 → 5,253 | 916 → 916 | 57 → 57 | 0 → 0 | 0 → 0 |
| md-grid/large | 67 | 42 → 42 | 19,631 → 19,631 | 2,816 → 2,816 | 57 → 57 | 0 → 0 | 0 → 0 |

## Counted range preparation

Each frozen fixture has nonempty ranges throughout. The old loop checks each range for emptiness and shifts its index for two stores. Direct writes advance the pointer conditionally. The count bounds check is unchanged. Empty ranges on other inputs can incur two extra private stores.

| Case | Empty range branches | Scaled store indices |
| --- | ---: | ---: |
| md-grid/small | 343 → 0 | 343 → 0 |
| md-grid/stock | 1,000 → 0 | 1,000 → 0 |
| md-grid/large | 4,096 → 0 | 4,096 → 0 |

## Common range transitions

The census includes only a wide group ending in a uniform update with another nonempty record following it. Counts exclude final exits and mixed guard continuations. Disassembly and timed words agree on the transition paths as well as the arithmetic loops.

| Case | Transitions | Instructions per transition | Total vector stack traffic in transitions (B) |
| --- | ---: | ---: | ---: |
| md-grid/small | 226 | 15 → 15 | 21,696 → 21,696 |
| md-grid/stock | 819 | 15 → 15 | 78,624 → 78,624 |
| md-grid/large | 3,150 | 15 → 15 | 302,400 → 302,400 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.066× → 1.074× |
| Compiled entry | 1.123× → 1.121× |

Cases below the unrounded upper 95% bound at both boundaries went from 12/30 to 13/30.
