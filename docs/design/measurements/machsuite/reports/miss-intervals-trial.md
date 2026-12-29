# Clip ranges only on a schedule miss

Compared `c9e7c9fb9c` and `944fa47328` against strict Clang 23.1.4 C on Apple M3.

A cache hit has an admitted list of ordered records. Keep construction of its clipped bounds on the miss path through code generation. Every hit still tests ownership, key equality, validity and the required fixed input bounds.
Another 596 checks cover sparse and malformed inputs and recovery on the next valid call.
The original and decoded forms matched all 30 strict C references. There were 512 direct and packed memo checks, including a three-origin span ending at the physical limit, plus 162 linked recovery checks.
An additional 570 paired replay checks vary empty, first-active and last-active grids with shortened spans. Status, origin, output bytes, allocation attempts, request counts, copied bytes and subsequent valid calls agree.
Stock complete calls lose 4.52% across four placements (95% −8.40% to −1.55%). None of the other intervals exclude zero. Clipping is now built on demand, but each two-origin iteration also reloads two stream pointers. This cost is directly observed. It does not by itself explain the stock loss. Keep this experiment local and check pointer placement alongside the smaller direct-tail frame before timing a combined revision. Holdout stays sealed.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.467× → 2.598× | -5.0% | 2.565× → 2.778× | -7.7% |
| Stencil 2D, stock | 2.100× → 2.119× | -0.9% | 2.444× → 2.500× | -2.3% |
| MD Grid, small | 1.627× → 1.740× | -6.5% | 1.388× → 1.382× | +0.4% |
| SpMV CRS, stock | 1.610× → 1.703× | -5.5% | 1.386× → 1.518× | -8.7% |
| SpMV ELLPACK, small | 1.635× → 1.689× | -3.2% | 1.550× → 1.550× | 0.0% |
| MD KNN, small | 1.513× → 1.527× | -0.9% | 1.284× → 1.306× | -1.7% |
| SpMV CRS, small | 1.500× → 1.486× | +0.9% | 1.544× → 1.632× | -5.4% |
| Radix Sort, small | 1.502× → 1.477× | +1.7% | 1.455× → 1.441× | +0.9% |
| Needleman–Wunsch, small | 1.286× → 1.357× | -5.2% | 1.436× → 1.418× | +1.3% |
| Stencil 2D, large | 1.317× → 1.338× | -1.5% | 1.506× → 1.504× | +0.1% |
| Radix Sort, large | 1.317× → 1.322× | -0.4% | 1.316× → 1.317× | -0.1% |
| SpMV ELLPACK, large | 1.245× → 1.303× | -4.5% | 1.859× → 1.943× | -4.3% |
| SpMV CRS, large | 1.205× → 1.214× | -0.8% | 1.405× → 1.398× | +0.5% |
| Radix Sort, stock | 1.181× → 1.178× | +0.2% | 1.225× → 1.226× | -0.1% |
| MD Grid, stock | 1.119× → 1.143× | -2.1% | 1.110× → 1.114× | -0.3% |
| Stencil 2D, small | 1.125× → 1.077× | +4.4% | 2.447× → 2.237× | +9.4% |
| Backprop, small | 0.986× → 0.986× ✓ | 0.0% | 0.977× → 0.978× ✓ | -0.1% |
| Backprop, stock | 0.951× → 0.950× ✓ | 0.0% | 0.948× → 0.948× ✓ | 0.0% |
| Backprop, large | 0.951× → 0.950× ✓ | +0.1% | 0.948× → 0.948× ✓ | +0.1% |
| Stencil 3D, small | 0.904× → 0.949× | -4.7% | 1.282× → 1.346× | -4.8% |
| Stencil 3D, large | 0.963× → 0.944× ✓ | +2.1% | 0.900× → 0.908× ✓ | -1.0% |
| Merge Sort, small | 0.932× → 0.929× ✓ | +0.3% | 0.846× → 0.808× ✓ | +4.8% |
| MD Grid, large | 0.930× → 0.923× ✓ | +0.8% | 0.924× → 0.913× ✓ | +1.3% |
| MD KNN, large | 0.856× → 0.868× ✓ | -1.3% | 0.822× → 0.817× ✓ | +0.6% |
| MD KNN, stock | 0.821× → 0.807× ✓ | +1.7% | 0.924× → 0.986× | -6.3% |
| Stencil 3D, stock | 0.596× → 0.614× ✓ | -2.8% | 0.518× → 0.513× ✓ | +1.0% |
| Merge Sort, stock | 0.578× → 0.573× ✓ | +0.8% | 0.555× → 0.562× ✓ | -1.3% |
| Needleman–Wunsch, stock | 0.546× → 0.548× ✓ | -0.3% | 0.601× → 0.601× ✓ | 0.0% |
| Merge Sort, large | 0.513× → 0.514× ✓ | -0.2% | 0.503× → 0.504× ✓ | -0.2% |
| Needleman–Wunsch, large | 0.448× → 0.447× ✓ | +0.3% | 0.459× → 0.458× ✓ | +0.3% |


## MD Grid placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First division matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.627× → 1.740× | -6.5% (-12.0% to +1.1%) | -0.9% (-9.9% to +10.9%) | -0.2% (-12.2% to +5.7%) | +1.7% (-9.6% to +13.2%) | -1.5% (-6.4% to +3.2%) |
| md-grid/small | Compiled entry | 1.388× → 1.382× | +0.4% (-13.5% to +16.4%) | +10.4% (-4.6% to +26.0%) | -3.9% (-13.1% to +6.8%) | +6.7% (-5.5% to +18.8%) | +3.3% (-3.4% to +10.1%) |
| md-grid/stock | Complete call | 1.119× → 1.143× | -2.1% (-10.5% to +8.6%) | -7.0% (-13.6% to -1.4%) | -5.0% (-12.5% to -3.1%) | -3.9% (-11.5% to +0.3%) | -4.5% (-8.4% to -1.5%) |
| md-grid/stock | Compiled entry | 1.110× → 1.114× | -0.3% (-5.3% to +10.8%) | +6.2% (+3.0% to +13.1%) | +0.2% (-2.7% to +3.0%) | +1.3% (-7.5% to +5.2%) | +1.8% (-0.8% to +5.4%) |
| md-grid/large | Complete call | 0.930× → 0.923× | +0.8% (-0.8% to +1.5%) | +9.8% (+0.1% to +12.6%) | +0.6% (-7.7% to +12.3%) | +0.8% (0.0% to +1.4%) | +3.0% (-1.0% to +4.9%) |
| md-grid/large | Compiled entry | 0.924× → 0.913× | +1.3% (+0.4% to +10.7%) | +1.3% (-8.1% to +7.0%) | +1.2% (-3.7% to +1.7%) | +0.9% (-7.6% to +1.9%) | +1.2% (-1.8% to +3.4%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.592× | 1.616× | -1.5% (-6.4% to +3.2%) | 1.6749× |
| md-grid/small | Compiled entry | 1.454× | 1.408× | +3.3% (-3.4% to +10.1%) | 1.4760× |
| md-grid/stock | Complete call | 1.098× | 1.150× | -4.5% (-8.4% to -1.5%) | 1.1609× |
| md-grid/stock | Compiled entry | 1.107× | 1.087× | +1.8% (-0.8% to +5.4%) | 1.0982× |
| md-grid/large | Complete call | 0.934× | 0.907× | +3.0% (-1.0% to +4.9%) | 0.9283× |
| md-grid/large | Compiled entry | 0.926× | 0.915× | +1.2% (-1.8% to +3.4%) | 0.9191× |

## Traversal work

Counts follow the admitted nonempty records on the frozen inputs. Member visits count a shared iteration once and omit any packing. Member order and all logical visits agree. Mixed guard lanes count all lanes of a group requiring further tests. Wide stack bytes count vector reloads on the common path of each wide iteration whose first comparisons permit vector arithmetic.

| Case | Groups of three | Single-origin traversals | Member visits | Mixed guard lanes | Wide loop instructions | Wide stack reads per iteration | Wide stack bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | 8 | 9 → 9 | 1,544 → 1,544 | 324 → 324 | 57 → 57 | 0 → 0 | 0 → 0 |
| md-grid/stock | 20 | 14 → 14 | 5,253 → 5,253 | 916 → 916 | 57 → 57 | 0 → 0 | 0 → 0 |
| md-grid/large | 67 | 42 → 42 | 19,631 → 19,631 | 2,816 → 2,816 | 57 → 57 | 0 → 0 | 0 → 0 |

## Schedule construction

Counts use the checked origin and occupancy order in each frozen fixture and the location of the unsigned lower and upper selects relative to the schedule hit branch. The first disassembly inspection also found two pointer reloads inside the two-origin loop. The table counts both on every visit, including mixed outcomes. The four-origin loop has no pointer reloads.

| Case | Clipped boxes | Endpoint selects saved | Two-origin pointer reloads | Stack frame (B) | Code (B) |
| --- | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | 95 → 27 | 408 | 0 → 536 | 1,376 → 1,344 | 10,196 → 10,308 |
| md-grid/stock | 256 → 64 | 1,152 | 0 → 1,608 | 7,936 → 7,888 | 10,696 → 10,836 |
| md-grid/large | 801 → 216 | 3,510 | 0 → 7,526 | 7,920 → 7,872 | 10,756 → 10,908 |

## Verified lookup path

Counts cover an active origin through a schedule hit. They exclude misses and later numerical work. The last column shows separate stream pointer traffic in the shorter SIMD loop. All counted instructions match the measured primary binaries at both boundaries.

| Case | Hits | Instructions per hit | Stack bytes per hit | Pointer reload bytes in the shorter loop |
| --- | ---: | ---: | ---: | ---: |
| md-grid/small | 68 | 165 → 129 | 376 → 352 | 0 → 4,288 |
| md-grid/stock | 192 | 168 → 125 | 472 → 384 | 0 → 12,864 |
| md-grid/large | 585 | 177 → 134 | 432 → 360 | 0 → 60,208 |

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
| Complete call | 1.070× → 1.082× |
| Compiled entry | 1.123× → 1.132× |

Cases below the unrounded upper 95% bound at both boundaries went from 11/30 to 12/30.
