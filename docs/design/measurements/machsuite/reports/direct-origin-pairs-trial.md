# Use disjoint origin pairs for directly borrowed ranges

Compared `e7c57b3e4d` and `5ed0caba14` against strict Clang 23.1.4 C on Apple M3.

A direct schedule cannot avoid packing costs by computing a duplicate middle lane. Recover two disjoint pairs there and keep overlapping tails where a lone origin could require staging a neighborhood. The direct object exactly matches its earlier version. The two packed objects match the immediately preceding compiler byte for byte.
The original and decoded forms matched all 30 strict C references. There were 512 direct and packed memo checks, including a three-origin span ending at the physical limit, plus 162 linked recovery checks.
The first packed check still required different objects on each side. On this repair packed ranges must stay identical. The corrected check requires that equality and still validates every output and status. The direct worker must differ.
Keep the published compiler. The earlier direct object was recovered exactly. All 29 other objects retain their parent hashes. Small complete calls improve 2.58% across four layouts with a 95% interval from −1.14% to +7.56%. The primary and fixed 0x2e00 locations improve 12.4% and 11.1%, but fixed 0x2e80 loses 10.8% and the aligned division loses 0.5%. Compiled entry remains inconclusive at −1.45% (−6.13% to +5.16%). Preserve these observations, keep the original loss open and examine wide stack traffic separately.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.472× → 2.591× | -4.6% | 2.922× → 2.845× | +2.7% |
| Stencil 2D, stock | 2.063× → 2.088× | -1.2% | 2.379× → 2.323× | +2.4% |
| SpMV CRS, stock | 1.659× → 1.905× | -12.9% | 1.528× → 1.491× | +2.4% |
| SpMV CRS, small | 1.515× → 1.729× | -12.4% | 1.517× → 1.570× | -3.3% |
| MD Grid, small | 1.849× → 1.646× | +12.4% | 1.558× → 1.492× | +4.4% |
| MD KNN, small | 1.578× → 1.620× | -2.6% | 1.269× → 1.308× | -3.0% |
| SpMV ELLPACK, small | 1.579× → 1.619× | -2.5% | 1.492× → 1.492× | 0.0% |
| Radix Sort, small | 1.484× → 1.479× | +0.3% | 1.446× → 1.456× | -0.7% |
| Stencil 2D, large | 1.352× → 1.332× | +1.6% | 1.552× → 1.558× | -0.4% |
| Radix Sort, large | 1.288× → 1.313× | -1.9% | 1.308× → 1.320× | -0.9% |
| SpMV CRS, large | 1.434× → 1.283× | +11.8% | 1.523× → 1.335× | +14.1% |
| SpMV ELLPACK, large | 1.192× → 1.239× | -3.8% | 2.023× → 2.011× | +0.6% |
| MD Grid, stock | 1.169× → 1.209× | -3.3% | 1.150× → 1.173× | -2.0% |
| Radix Sort, stock | 1.193× → 1.190× | +0.2% | 1.213× → 1.217× | -0.3% |
| Needleman–Wunsch, small | 1.295× → 1.159× | +11.7% | 1.455× → 1.380× | +5.5% |
| Stencil 3D, large | 0.970× → 1.006× | -3.5% | 0.940× → 0.948× ✓ | -0.9% |
| Backprop, small | 0.989× → 0.985× ✓ | +0.4% | 0.974× → 0.964× ✓ | +1.1% |
| MD Grid, large | 0.990× → 0.985× ✓ | +0.6% | 0.974× → 0.974× ✓ | 0.0% |
| Stencil 2D, small | 1.018× → 0.982× | +3.6% | 2.407× → 2.407× | 0.0% |
| Backprop, stock | 0.948× → 0.949× ✓ | -0.1% | 0.948× → 0.946× ✓ | +0.2% |
| Backprop, large | 0.948× → 0.948× ✓ | 0.0% | 0.948× → 0.947× ✓ | 0.0% |
| Merge Sort, small | 0.932× → 0.918× ✓ | +1.6% | 0.820× → 0.793× ✓ | +3.4% |
| MD KNN, large | 0.847× → 0.863× ✓ | -1.8% | 0.808× → 0.820× ✓ | -1.6% |
| MD KNN, stock | 0.835× → 0.840× ✓ | -0.6% | 0.916× → 0.922× ✓ | -0.6% |
| Stencil 3D, small | 0.888× → 0.829× ✓ | +7.2% | 1.154× → 1.128× | +2.3% |
| Stencil 3D, stock | 0.599× → 0.620× ✓ | -3.3% | 0.539× → 0.521× ✓ | +3.5% |
| Merge Sort, stock | 0.571× → 0.574× ✓ | -0.4% | 0.552× → 0.552× ✓ | 0.0% |
| Needleman–Wunsch, stock | 0.545× → 0.548× ✓ | -0.7% | 0.594× → 0.597× ✓ | -0.5% |
| Merge Sort, large | 0.512× → 0.509× ✓ | +0.6% | 0.505× → 0.507× ✓ | -0.4% |
| Needleman–Wunsch, large | 0.438× → 0.440× ✓ | -0.4% | 0.459× → 0.457× ✓ | +0.5% |


## MD Grid placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First division matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.849× → 1.646× | +12.4% (+7.2% to +24.0%) | +11.1% (-2.3% to +23.2%) | -10.8% (-14.4% to +1.2%) | -0.5% (-5.4% to +5.5%) | +2.6% (-1.1% to +7.6%) |
| md-grid/small | Compiled entry | 1.558× → 1.492× | +4.4% (-6.8% to +13.1%) | -2.4% (-8.1% to +14.5%) | -4.1% (-13.8% to +9.6%) | -3.5% (-15.2% to +6.5%) | -1.5% (-6.1% to +5.2%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.657× | 1.615× | +2.6% (-1.1% to +7.6%) |
| md-grid/small | Compiled entry | 1.516× | 1.539× | -1.5% (-6.1% to +5.2%) |

## Traversal work

Counts follow the admitted nonempty records on the frozen inputs. Member visits count a shared iteration once and omit any packing. Each eliminated duplicate lane restores a single-origin walk on direct records. Mixed groups still evaluate the original branch on each lane. Wide stack bytes count vector reloads on the common path of each wide iteration whose first comparisons permit vector arithmetic.

| Case | Groups of three | Single-origin traversals | Member visits | Mixed guard lanes | Wide loop instructions | Wide stack reads per iteration | Wide stack bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | 8 → 0 | 9 → 17 | 1,544 → 1,926 | 324 → 260 | 65 → 65 | 6 → 6 | 79,392 → 45,024 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.080× → 1.083× |
| Compiled entry | 1.138× → 1.128× |

Cases below the unrounded upper 95% bound at both boundaries went from 13/30 to 12/30.
