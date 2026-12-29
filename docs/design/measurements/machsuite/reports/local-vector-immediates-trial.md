# Local vector immediates in wide reductions

Compared `e7c57b3e4d` and `4b3fc9f35a` against strict Clang 23.1.4 C on Apple M3.

The disassembly confirms three vector immediates for 1.0, 1.5 and 2.0. Stack traffic in the common wide arithmetic path drops by 50% on small and large and by two thirds on stock. The number of instructions changes by at most one per common group.
Only an immediate whose bit pattern the AArch64 backend can encode exactly is placed in the hot arithmetic block. Both origin pairs share one literal value without keeping it live around the backedge. The checked scalar guard and per-origin update order remain in place.
The original and decoded forms matched all 30 strict C references. There were 512 direct and packed memo checks, including a three-origin span ending at the physical limit, plus 162 linked recovery checks.
Keep equal-copy-spans. The common wide loop trades vector stack reloads for exact literals. All six matched four-placement speedup intervals include zero and their point estimates range from −2.01% to −1.09%. Large complete calls go from 0.992× to 1.005× and entries from 0.981× to 0.994×. The hot arithmetic instruction count hardly changes. No holdout was opened. The next experiment removes work at the range boundary instead.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.762× → 2.898× | -4.7% | 2.750× → 2.769× | -0.7% |
| Stencil 2D, stock | 2.072× → 1.994× | +3.9% | 2.475× → 2.459× | +0.7% |
| MD Grid, small | 1.841× → 1.874× | -1.8% | 1.538× → 1.546× | -0.5% |
| SpMV CRS, stock | 1.784× → 1.816× | -1.8% | 1.482× → 1.528× | -3.0% |
| SpMV CRS, small | 1.675× → 1.733× | -3.4% | 1.552× → 1.500× | +3.4% |
| SpMV ELLPACK, small | 1.594× → 1.621× | -1.7% | 1.550× → 1.567× | -1.1% |
| MD KNN, small | 1.528× → 1.514× | +0.9% | 1.268× → 1.269× | 0.0% |
| Radix Sort, small | 1.483× → 1.495× | -0.8% | 1.481× → 1.475× | +0.4% |
| SpMV CRS, large | 1.465× → 1.470× | -0.3% | 1.453× → 1.622× | -10.4% |
| Stencil 2D, large | 1.337× → 1.361× | -1.8% | 1.548× → 1.521× | +1.8% |
| Needleman–Wunsch, small | 1.257× → 1.336× | -5.9% | 1.445× → 1.479× | -2.3% |
| Radix Sort, large | 1.313× → 1.290× | +1.8% | 1.322× → 1.328× | -0.4% |
| SpMV ELLPACK, large | 1.216× → 1.242× | -2.1% | 2.080× → 1.994× | +4.3% |
| MD Grid, stock | 1.192× → 1.213× | -1.7% | 1.172× → 1.146× | +2.3% |
| Radix Sort, stock | 1.175× → 1.182× | -0.6% | 1.227× → 1.229× | -0.2% |
| Stencil 2D, small | 1.000× → 1.029× | -2.8% | 2.308× → 2.129× | +8.4% |
| MD Grid, large | 0.993× → 1.007× | -1.4% | 0.978× → 0.989× | -1.2% |
| Stencil 3D, large | 0.996× → 0.993× | +0.3% | 0.922× → 0.928× ✓ | -0.6% |
| Backprop, small | 0.976× → 0.984× ✓ | -0.8% | 0.973× → 0.973× ✓ | -0.1% |
| Merge Sort, small | 0.933× → 0.956× ✓ | -2.4% | 0.797× → 0.799× ✓ | -0.4% |
| Backprop, stock | 0.950× → 0.952× ✓ | -0.2% | 0.948× → 0.950× ✓ | -0.1% |
| Backprop, large | 0.948× → 0.948× ✓ | 0.0% | 0.945× → 0.952× ✓ | -0.8% |
| Stencil 3D, small | 0.879× → 0.901× ✓ | -2.5% | 1.131× → 1.105× | +2.4% |
| MD KNN, large | 0.843× → 0.855× ✓ | -1.5% | 0.816× → 0.804× ✓ | +1.5% |
| MD KNN, stock | 0.822× → 0.819× ✓ | +0.3% | 0.939× → 0.958× ✓ | -2.0% |
| Stencil 3D, stock | 0.604× → 0.625× ✓ | -3.3% | 0.530× → 0.535× ✓ | -0.9% |
| Merge Sort, stock | 0.585× → 0.574× ✓ | +1.8% | 0.560× → 0.562× ✓ | -0.4% |
| Needleman–Wunsch, stock | 0.553× → 0.543× ✓ | +1.8% | 0.601× → 0.606× ✓ | -0.9% |
| Merge Sort, large | 0.510× → 0.505× ✓ | +1.1% | 0.505× → 0.503× ✓ | +0.3% |
| Needleman–Wunsch, large | 0.445× → 0.449× ✓ | -0.8% | 0.454× → 0.458× ✓ | -0.8% |


## MD Grid placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First division matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.841× → 1.874× | -1.8% (-10.2% to +4.4%) | -0.2% (-9.0% to +9.5%) | -3.1% (-12.3% to +4.7%) | -3.0% (-9.1% to +1.1%) | -2.0% (-6.1% to +1.4%) |
| md-grid/small | Compiled entry | 1.538× → 1.546× | -0.5% (-8.3% to +11.2%) | -5.6% (-14.5% to +4.1%) | -2.7% (-8.7% to +2.0%) | +3.6% (-5.8% to +11.9%) | -1.4% (-5.3% to +3.0%) |
| md-grid/stock | Complete call | 1.192× → 1.213× | -1.7% (-3.7% to +0.6%) | -3.1% (-5.6% to +0.9%) | +1.1% (-5.7% to +7.6%) | -0.6% (-4.5% to +7.9%) | -1.1% (-3.0% to +1.5%) |
| md-grid/stock | Compiled entry | 1.172× → 1.146× | +2.3% (-1.9% to +10.8%) | -0.7% (-9.2% to +11.0%) | -0.3% (-11.3% to +5.2%) | -8.1% (-13.8% to +0.6%) | -1.8% (-5.4% to +3.0%) |
| md-grid/large | Complete call | 0.993× → 1.007× | -1.4% (-2.5% to -0.4%) | -1.2% (-3.0% to +5.7%) | -1.1% (-8.3% to -0.4%) | -1.5% (-3.9% to +2.4%) | -1.3% (-3.3% to +0.6%) |
| md-grid/large | Compiled entry | 0.978× → 0.989× | -1.2% (-1.8% to +2.5%) | -1.4% (-2.2% to -0.9%) | -1.5% (-8.1% to -1.0%) | -1.3% (-1.9% to +5.6%) | -1.3% (-2.7% to +0.4%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.763× | 1.799× | -2.0% (-6.1% to +1.4%) |
| md-grid/small | Compiled entry | 1.551× | 1.573× | -1.4% (-5.3% to +3.0%) |
| md-grid/stock | Complete call | 1.196× | 1.210× | -1.1% (-3.0% to +1.5%) |
| md-grid/stock | Compiled entry | 1.126× | 1.147× | -1.8% (-5.4% to +3.0%) |
| md-grid/large | Complete call | 0.992× | 1.005× | -1.3% (-3.3% to +0.6%) |
| md-grid/large | Compiled entry | 0.981× | 0.994× | -1.3% (-2.7% to +0.4%) |

## Traversal work

Counts follow the admitted nonempty records on the frozen inputs. Member visits count a shared iteration once and omit any packing. Member order, mixed-guard work and all logical visits agree. Mixed groups still evaluate the original branch on each lane. Wide stack bytes count vector reloads on the common path of each wide iteration whose first comparisons permit vector arithmetic.

| Case | Groups of three | Single-origin traversals | Member visits | Mixed guard lanes | Wide loop instructions | Wide stack reads per iteration | Wide stack bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | 8 | 9 → 9 | 1,544 → 1,544 | 324 → 324 | 65 → 64 | 6 → 3 | 79,392 → 39,696 |
| md-grid/stock | 20 | 14 → 14 | 5,253 → 5,253 | 916 → 916 | 65 → 64 | 6 → 2 | 327,936 → 109,312 |
| md-grid/large | 67 | 42 → 42 | 19,631 → 19,631 | 2,816 → 2,816 | 64 → 64 | 6 → 3 | 1,191,072 → 595,536 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.091× → 1.103× |
| Compiled entry | 1.136× → 1.137× |

Cases below the unrounded upper 95% bound at both boundaries went from 11/30 to 11/30.
