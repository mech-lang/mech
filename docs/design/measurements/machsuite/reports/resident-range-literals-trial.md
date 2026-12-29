# Ordered range traversal with local vector immediates

Compared `9d0ae23194` and `b37f3156a7` against strict Clang 23.1.4 C on Apple M3.

On the preceding range traversal experiment six vector reloads fetched three exact constants twice. The new wide loop encodes each constant once in the update block. The continuation table accounts for separate range-boundary work.
A single loop keeps the current range, cursor and sums across consecutive nonempty records. Only an admitted successor loads a new pair of limits. The loop uses the one-based ordinal and a biased base, so both full and mixed groups use the original byte addresses.
The original and decoded forms matched all 30 strict C references. There were 512 direct and packed memo checks, including a three-origin span ending at the physical limit, plus 162 linked recovery checks.
Preserve the published continuous-ranges compiler. The new wide loop cuts eight stack vector reads to two and 65 instructions to 62. All six four-placement comparisons move slower. Stock complete calls lose 5.02% (1.136× to 1.196×) and large lose 1.61% (0.983× to 0.999×), both supported by the paired intervals. Large complete loses strict parity at an upper bound of 1.00255×. No improvement is supported. No holdout timing.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.743× → 2.520× | +8.8% | 2.670× → 2.765× | -3.4% |
| Stencil 2D, stock | 1.958× → 1.982× | -1.2% | 2.339× → 2.323× | +0.7% |
| SpMV CRS, stock | 1.766× → 1.693× | +4.3% | 1.577× → 1.664× | -5.2% |
| MD Grid, small | 1.593× → 1.643× | -3.0% | 1.478× → 1.560× | -5.3% |
| SpMV ELLPACK, small | 1.681× → 1.598× | +5.2% | 1.534× → 1.516× | +1.1% |
| Radix Sort, small | 1.494× → 1.507× | -0.9% | 1.449× → 1.444× | +0.4% |
| MD KNN, small | 1.528× → 1.500× | +1.9% | 1.239× → 1.239× | 0.0% |
| SpMV CRS, small | 1.500× → 1.406× | +6.7% | 1.535× → 1.571× | -2.3% |
| Needleman–Wunsch, small | 1.365× → 1.344× | +1.6% | 1.365× → 1.380× | -1.1% |
| Radix Sort, large | 1.292× → 1.317× | -1.8% | 1.310× → 1.318× | -0.6% |
| Stencil 2D, large | 1.332× → 1.304× | +2.1% | 1.522× → 1.518× | +0.3% |
| SpMV ELLPACK, large | 1.229× → 1.240× | -0.8% | 1.983× → 1.948× | +1.8% |
| MD Grid, stock | 1.207× → 1.192× | +1.2% | 1.103× → 1.174× | -6.0% |
| Radix Sort, stock | 1.200× → 1.187× | +1.0% | 1.223× → 1.219× | +0.3% |
| SpMV CRS, large | 1.187× → 1.119× | +6.1% | 1.473× → 1.452× | +1.4% |
| Stencil 3D, large | 0.987× → 1.008× | -2.1% | 0.938× → 0.923× ✓ | +1.6% |
| Stencil 2D, small | 0.981× → 1.000× | -1.8% | 2.289× → 2.263× | +1.1% |
| MD Grid, large | 0.978× → 0.989× ✓ | -1.1% | 0.971× → 0.987× ✓ | -1.6% |
| Backprop, small | 0.989× → 0.987× ✓ | +0.2% | 0.978× → 0.977× ✓ | +0.2% |
| Backprop, stock | 0.952× → 0.949× ✓ | +0.2% | 0.947× → 0.947× ✓ | -0.1% |
| Backprop, large | 0.950× → 0.947× ✓ | +0.2% | 0.948× → 0.948× ✓ | -0.1% |
| Stencil 3D, small | 0.853× → 0.883× ✓ | -3.3% | 1.103× → 1.038× | +6.2% |
| Merge Sort, small | 0.894× → 0.880× ✓ | +1.7% | 0.805× → 0.811× ✓ | -0.7% |
| MD KNN, large | 0.855× → 0.858× ✓ | -0.3% | 0.811× → 0.803× ✓ | +1.0% |
| MD KNN, stock | 0.824× → 0.812× ✓ | +1.5% | 0.980× → 0.935× ✓ | +4.9% |
| Stencil 3D, stock | 0.604× → 0.602× ✓ | +0.3% | 0.525× → 0.537× ✓ | -2.2% |
| Merge Sort, stock | 0.581× → 0.582× ✓ | -0.2% | 0.552× → 0.549× ✓ | +0.5% |
| Needleman–Wunsch, stock | 0.542× → 0.537× ✓ | +1.0% | 0.588× → 0.597× ✓ | -1.5% |
| Merge Sort, large | 0.512× → 0.512× ✓ | 0.0% | 0.504× → 0.504× ✓ | 0.0% |
| Needleman–Wunsch, large | 0.445× → 0.444× ✓ | +0.1% | 0.458× → 0.459× ✓ | -0.3% |


## MD Grid placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First division matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.593× → 1.643× | -3.0% (-7.9% to +7.3%) | +1.4% (-9.0% to +7.9%) | -11.7% (-21.2% to -1.0%) | +1.0% (-7.7% to +9.3%) | -3.2% (-7.0% to +1.5%) |
| md-grid/small | Compiled entry | 1.478× → 1.560× | -5.3% (-10.2% to +7.8%) | -2.1% (-16.8% to +6.9%) | -3.7% (-7.5% to +9.7%) | +5.5% (-5.3% to +13.5%) | -1.5% (-6.2% to +4.4%) |
| md-grid/stock | Complete call | 1.207× → 1.192× | +1.2% (-6.9% to +11.9%) | -8.9% (-11.6% to +0.7%) | -2.2% (-7.6% to +0.6%) | -9.8% (-11.4% to +4.7%) | -5.0% (-6.9% to 0.0%) |
| md-grid/stock | Compiled entry | 1.103× → 1.174× | -6.0% (-15.5% to +1.5%) | -4.1% (-10.7% to -0.4%) | +0.2% (-7.7% to +8.1%) | -1.2% (-5.7% to +7.1%) | -2.8% (-6.5% to +0.3%) |
| md-grid/large | Complete call | 0.978× → 0.989× | -1.1% (-2.1% to +0.2%) | -1.4% (-5.4% to 0.0%) | -1.4% (-6.4% to -0.6%) | -2.5% (-3.6% to -1.7%) | -1.6% (-3.1% to -0.2%) |
| md-grid/large | Compiled entry | 0.971× → 0.987× | -1.6% (-2.0% to -1.2%) | -1.4% (-6.9% to -0.9%) | -1.7% (-4.2% to 0.0%) | -2.6% (-6.0% to +6.3%) | -1.8% (-3.4% to +0.4%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.625× | 1.679× | -3.2% (-7.0% to +1.5%) | 1.7234× |
| md-grid/small | Compiled entry | 1.487× | 1.509× | -1.5% (-6.2% to +4.4%) | 1.5724× |
| md-grid/stock | Complete call | 1.136× | 1.196× | -5.0% (-6.9% to 0.0%) | 1.2060× |
| md-grid/stock | Compiled entry | 1.125× | 1.158× | -2.8% (-6.5% to +0.3%) | 1.1759× |
| md-grid/large | Complete call | 0.983× | 0.999× | -1.6% (-3.1% to -0.2%) | 1.0025× |
| md-grid/large | Compiled entry | 0.968× | 0.986× | -1.8% (-3.4% to +0.4%) | 0.9898× |

## Traversal work

Counts follow the admitted nonempty records on the frozen inputs. Member visits count a shared iteration once and omit any packing. Member order, mixed-guard work and all logical visits agree. Mixed groups still evaluate the original branch on each lane. Wide stack bytes count vector reloads on the common path of each wide iteration whose first comparisons permit vector arithmetic.

| Case | Groups of three | Single-origin traversals | Member visits | Mixed guard lanes | Wide loop instructions | Wide stack reads per iteration | Wide stack bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | 8 | 9 → 9 | 1,544 → 1,544 | 324 → 324 | 65 → 62 | 8 → 2 | 105,856 → 26,464 |
| md-grid/stock | 20 | 14 → 14 | 5,253 → 5,253 | 916 → 916 | 65 → 62 | 8 → 2 | 437,248 → 109,312 |
| md-grid/large | 67 | 42 → 42 | 19,631 → 19,631 | 2,816 → 2,816 | 65 → 62 | 8 → 2 | 1,588,096 → 397,024 |

## Common range transitions

The census includes only a wide group ending in a uniform update with another nonempty record following it. Counts exclude final exits and mixed guard continuations. Disassembly and timed words agree on the transition paths as well as the arithmetic loops.

| Case | Transitions | Instructions per transition | Total vector stack traffic in transitions (B) |
| --- | ---: | ---: | ---: |
| md-grid/small | 226 | 19 → 19 | 36,160 → 36,160 |
| md-grid/stock | 819 | 19 → 21 | 131,040 → 157,248 |
| md-grid/large | 3,150 | 19 → 19 | 504,000 → 504,000 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.074× → 1.065× |
| Compiled entry | 1.124× → 1.128× |

Cases below the unrounded upper 95% bound at both boundaries went from 11/30 to 12/30.
