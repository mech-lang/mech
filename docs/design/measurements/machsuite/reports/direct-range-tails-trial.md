# Avoid one-use neighbor copies after shared traversal

Compared `c9e7c9fb9c` and `348c54fee5` against strict Clang 23.1.4 C on Apple M3.

Paired origins already read the admitted records. Continue to use those records for single-origin tails, removing the optional packed span. The tail still processes every term in order and pays for more range transitions.
Another 596 checks cover sparse and malformed inputs and recovery on the next valid call.
The original and decoded forms matched all 30 strict C references. There were 512 direct and packed memo checks, including a three-origin span ending at the physical limit, plus 162 linked recovery checks.
An additional 570 paired replay checks vary empty, first-active and last-active grids with shortened spans. Status, origin, output bytes, allocation attempts, request counts, copied bytes and subsequent valid calls agree.
All four equal-placement point estimates improve. Stock entry gains 6.35% with a 95% interval of −0.39% to +10.41%. Each of the four speedup intervals includes zero. Preserve this version for a combined experiment given the smaller frames and live-code reductions. First isolate schedule clipping against the same published parent. No holdout opened.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.734× → 3.009× | -9.1% | 2.539× → 2.736× | -7.2% |
| Stencil 2D, stock | 2.098× → 2.104× | -0.3% | 2.412× → 2.444× | -1.3% |
| SpMV CRS, stock | 1.721× → 1.729× | -0.5% | 1.586× → 1.385× | +14.6% |
| SpMV ELLPACK, small | 1.639× → 1.667× | -1.7% | 1.550× → 1.500× | +3.3% |
| SpMV CRS, small | 1.557× → 1.629× | -4.4% | 1.582× → 1.600× | -1.1% |
| MD KNN, small | 1.490× → 1.545× | -3.6% | 1.275× → 1.282× | -0.6% |
| MD Grid, small | 1.591× → 1.508× | +5.5% | 1.400× → 1.403× | -0.2% |
| Radix Sort, small | 1.504× → 1.504× | 0.0% | 1.436× → 1.441× | -0.3% |
| Stencil 2D, large | 1.317× → 1.334× | -1.3% | 1.547× → 1.566× | -1.2% |
| Radix Sort, large | 1.301× → 1.317× | -1.3% | 1.324× → 1.323× | +0.1% |
| SpMV ELLPACK, large | 1.224× → 1.240× | -1.3% | 2.115× → 1.983× | +6.7% |
| SpMV CRS, large | 1.157× → 1.214× | -4.7% | 1.297× → 1.352× | -4.0% |
| Needleman–Wunsch, small | 1.230× → 1.210× | +1.7% | 1.386× → 1.398× | -0.9% |
| Radix Sort, stock | 1.177× → 1.186× | -0.7% | 1.222× → 1.222× | 0.0% |
| MD Grid, stock | 1.130× → 1.097× | +3.0% | 1.113× → 1.017× | +9.4% |
| Backprop, small | 0.986× → 0.986× ✓ | 0.0% | 0.978× → 0.979× ✓ | -0.1% |
| Stencil 2D, small | 1.037× → 0.955× | +8.6% | 2.388× → 2.445× | -2.3% |
| Backprop, stock | 0.950× → 0.951× ✓ | -0.1% | 0.948× → 0.947× ✓ | +0.1% |
| Backprop, large | 0.948× → 0.950× ✓ | -0.2% | 0.946× → 0.947× ✓ | -0.1% |
| Stencil 3D, large | 0.933× → 0.926× ✓ | +0.8% | 0.891× → 0.899× ✓ | -0.8% |
| MD Grid, large | 0.928× → 0.909× ✓ | +2.1% | 0.915× → 0.902× ✓ | +1.5% |
| Merge Sort, small | 0.905× → 0.905× ✓ | 0.0% | 0.796× → 0.802× ✓ | -0.7% |
| Stencil 3D, small | 0.925× → 0.903× ✓ | +2.5% | 1.289× → 1.381× | -6.7% |
| MD KNN, large | 0.845× → 0.836× ✓ | +1.0% | 0.800× → 0.810× ✓ | -1.2% |
| MD KNN, stock | 0.836× → 0.824× ✓ | +1.5% | 0.891× → 0.889× ✓ | +0.3% |
| Stencil 3D, stock | 0.582× → 0.583× ✓ | -0.3% | 0.507× → 0.510× ✓ | -0.6% |
| Merge Sort, stock | 0.574× → 0.576× ✓ | -0.5% | 0.553× → 0.551× ✓ | +0.3% |
| Needleman–Wunsch, stock | 0.540× → 0.548× ✓ | -1.3% | 0.589× → 0.591× ✓ | -0.4% |
| Merge Sort, large | 0.510× → 0.511× ✓ | -0.2% | 0.503× → 0.504× ✓ | 0.0% |
| Needleman–Wunsch, large | 0.441× → 0.444× ✓ | -0.7% | 0.458× → 0.462× ✓ | -0.8% |


## MD Grid placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First division matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/stock | Complete call | 1.130× → 1.097× | +3.0% (-1.7% to +13.3%) | -2.2% (-9.8% to +0.1%) | -4.2% (-11.1% to -0.5%) | +6.5% (-1.8% to +18.3%) | +0.7% (-2.5% to +4.7%) |
| md-grid/stock | Compiled entry | 1.113× → 1.017× | +9.4% (-7.3% to +16.4%) | +10.7% (-4.8% to +18.7%) | +1.2% (-9.6% to +12.3%) | +4.3% (-0.5% to +14.0%) | +6.4% (-0.4% to +10.4%) |
| md-grid/large | Complete call | 0.928× → 0.909× | +2.1% (+1.4% to +2.6%) | +1.5% (-5.8% to +1.8%) | +3.0% (+2.3% to +13.3%) | +1.8% (-7.3% to +2.4%) | +2.1% (-0.3% to +4.5%) |
| md-grid/large | Compiled entry | 0.915× → 0.902× | +1.5% (-6.1% to +2.3%) | +1.9% (-6.2% to +6.5%) | +3.0% (+2.2% to +14.1%) | +2.1% (-7.4% to +2.8%) | +2.1% (-0.7% to +4.9%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| md-grid/stock | Complete call | 1.115× | 1.107× | +0.7% (-2.5% to +4.7%) | 1.1177× |
| md-grid/stock | Compiled entry | 1.097× | 1.032× | +6.4% (-0.4% to +10.4%) | 1.0643× |
| md-grid/large | Complete call | 0.932× | 0.913× | +2.1% (-0.3% to +4.5%) | 0.9165× |
| md-grid/large | Compiled entry | 0.922× | 0.903× | +2.1% (-0.7% to +4.9%) | 0.9068× |

## Traversal work

Counts follow the admitted nonempty records on the frozen inputs. Member visits count a shared iteration once and omit any packing. Member order and all logical visits agree. Mixed guard lanes count all lanes of a group requiring further tests. Wide stack bytes count vector reloads on the common path of each wide iteration whose first comparisons permit vector arithmetic.

| Case | Groups of three | Single-origin traversals | Member visits | Mixed guard lanes | Wide loop instructions | Wide stack reads per iteration | Wide stack bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/stock | 20 | 14 → 14 | 5,253 → 5,253 | 916 → 916 | 57 → 57 | 0 → 0 | 0 → 0 |
| md-grid/large | 67 | 42 → 42 | 19,631 → 19,631 | 2,816 → 2,816 | 57 → 57 | 0 → 0 | 0 → 0 |

## Single-origin tail copies

The fixture census counts the input reads and scratch writes that only built the private copy. It excludes the useful reads required by both versions. Both binaries evaluate immutable admission predicates once.

| Case | Copies removed | Copy traffic removed (B) | Extra record transitions | Scratch (B) | Stack frame (B) | Code (B) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/stock | 10 | 28,704 | 141 | 6,496 → 0 | 7,936 → 1,376 | 10,696 → 10,196 |
| md-grid/large | 27 | 89,424 | 467 | 6,496 → 0 | 7,920 → 1,376 | 10,756 → 10,164 |

## Common range transitions

The census includes only a wide group ending in a uniform update with another nonempty record following it. Counts exclude final exits and mixed guard continuations. Disassembly and timed words agree on the transition paths as well as the arithmetic loops.

| Case | Transitions | Instructions per transition | Total vector stack traffic in transitions (B) |
| --- | ---: | ---: | ---: |
| md-grid/stock | 819 | 15 → 15 | 78,624 → 78,624 |
| md-grid/large | 3,150 | 15 → 15 | 302,400 → 302,400 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.066× → 1.069× |
| Compiled entry | 1.121× → 1.120× |

Cases below the unrounded upper 95% bound at both boundaries went from 13/30 to 13/30.
