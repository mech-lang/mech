# MachSuite fixed sparse row experiment

Previous compiler `884206a66c` and trial `82ebb56823` against strict Clang 23.1.4 C on Apple M3.

The primary comparison found stock complete-call and small entry losses and no confirmed gain. Stock and large entry improved at both alternate addresses. The different placement results remain separately reported. The published ELLPACK schedule stays at the parent.

All 30 optimization cases used the established 48 matched blocks at both timing boundaries. Only small, stock, large ELLPACK emitted changed binaries. All 628 focused tests, 121,216 direct fixture checks, and 1,356 linked checks passed, including exceptional floating values, invalid indices, allocation denial and recovery. The holdout stayed frozen.

| Optimization set | Previous Mech/C | Trial Mech/C | Speedup | Strict parity count |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.194× | 1.205× | -0.9% | 7/30 |
| Compiled entry | 1.245× | 1.251× | -0.5% | 6/30 |

## All optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.647× → 1.866× | -11.7% | 1.804× → 1.833× | -1.6% |
| Stencil 2D, stock | 1.874× → 1.862× | +0.6% | 2.426× → 2.360× | +2.8% |
| SpMV CRS, stock | 1.983× → 1.754× | +13.0% | 1.284× → 1.324× | -3.0% |
| SpMV ELLPACK, small | 1.643× → 1.700× | -3.4% | 1.466× → 1.567× | -6.4% |
| MD Grid, small | 1.666× → 1.671× | -0.3% | 1.670× → 1.810× | -7.7% |
| MD KNN, small | 1.556× → 1.570× | -0.9% | 1.303× → 1.303× | 0.0% |
| SpMV CRS, small | 1.559× → 1.558× | 0.0% | 1.556× → 1.482× | +5.0% |
| Needleman–Wunsch, small | 1.408× → 1.494× | -5.8% | 1.734× → 1.709× | +1.5% |
| Radix Sort, small | 1.459× → 1.457× | +0.1% | 1.442× → 1.434× | +0.6% |
| SpMV ELLPACK, large | 1.360× → 1.397× | -2.7% | 1.393× → 1.363× | +2.2% |
| MD Grid, large | 1.384× → 1.357× | +2.0% | 1.233× → 1.241× | -0.7% |
| Backprop, large | 1.075× → 1.350× | -20.4% | 1.045× → 1.045× | 0.0% |
| Stencil 3D, large | 1.303× → 1.324× | -1.6% | 1.300× → 1.299× | +0.1% |
| Radix Sort, large | 1.322× → 1.320× | +0.1% | 1.329× → 1.336× | -0.6% |
| MD Grid, stock | 1.313× → 1.317× | -0.3% | 1.248× → 1.255× | -0.5% |
| Stencil 2D, large | 1.303× → 1.294× | +0.7% | 1.561× → 1.523× | +2.5% |
| Radix Sort, stock | 1.179× → 1.184× | -0.4% | 1.215× → 1.231× | -1.3% |
| Merge Sort, small | 1.152× → 1.158× | -0.5% | 1.060× → 1.054× | +0.6% |
| Backprop, small | 1.150× → 1.148× | +0.2% | 1.101× → 1.102× | -0.1% |
| SpMV CRS, large | 1.162× → 1.118× | +3.9% | 1.417× → 1.424× | -0.5% |
| Backprop, stock | 1.048× → 1.048× | 0.0% | 1.097× → 1.059× | +3.5% |
| MD KNN, stock | 1.029× → 1.022× | +0.7% | 1.069× → 1.054× | +1.4% |
| Stencil 2D, small | 1.036× → 1.000× | +3.6% | 2.333× → 2.444× | -4.5% |
| MD KNN, large | 0.916× → 0.921× ✓ | -0.5% | 0.909× → 0.889× ✓ | +2.2% |
| Stencil 3D, small | 0.846× → 0.860× ✓ | -1.7% | 1.158× → 1.224× | -5.4% |
| Merge Sort, stock | 0.835× → 0.835× ✓ | +0.1% | 0.810× → 0.826× ✓ | -2.0% |
| Needleman–Wunsch, stock | 0.781× → 0.789× ✓ | -1.0% | 0.878× → 0.873× ✓ | +0.6% |
| Merge Sort, large | 0.775× → 0.773× ✓ | +0.3% | 0.768× → 0.770× ✓ | -0.3% |
| Stencil 3D, stock | 0.744× → 0.723× ✓ | +2.9% | 0.682× → 0.687× ✓ | -0.7% |
| Needleman–Wunsch, large | 0.687× → 0.689× ✓ | -0.3% | 0.790× → 0.792× ✓ | -0.4% |

## Sparse row instructions and placement diagnostics

The leading two checked pairs load contiguous weights into scalar F64 registers. Each row drops two packs and two lane extractions and keeps the original four products and additions. The admitted later groups and the zero-padding path keep their current checks and arithmetic. The Cranelift pair-load address test passed 576 bit-exact comparisons over nine displacements.

| Size | Reached row instructions | Branches | Indirect reads |
| --- | ---: | ---: | ---: |
| Small | 12,892 → 12,645 | 1,746 → 1,746 | 1,096 |
| Stock | 27,009 → 26,515 | 3,532 → 3,532 | 2,426 |
| Large | 59,512 → 58,524 | 7,065 → 7,065 | 4,852 |

The counts use the actual emitted row branches and fixture values. Root and numerical function addresses match inside each pair. The two additional fixed offsets provide separate placement diagnostics. Each uses all 48 preselected blocks, with every output verified and all six execution orders equally represented.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: | ---: |
| Small | Complete call | -3.4% (-9.7% to +5.2%) | +0.0% (-6.9% to +11.7%) | +6.5% (-0.8% to +19.7%) |
| Small | Compiled entry | -6.4% (-11.1% to -1.1%) | -6.7% (-17.3% to +4.8%) | -7.8% (-18.1% to +0.0%) |
| Stock | Complete call | -11.7% (-24.2% to -1.5%) | +0.4% (-5.4% to +6.8%) | +46.8% (+36.5% to +56.0%) |
| Stock | Compiled entry | -1.6% (-6.6% to +2.2%) | +85.5% (+61.7% to +99.3%) | +15.7% (+2.1% to +38.2%) |
| Large | Complete call | -2.7% (-11.0% to +3.2%) | +9.9% (+3.5% to +22.2%) | -1.7% (-7.3% to +3.8%) |
| Large | Compiled entry | +2.2% (-4.2% to +7.7%) | +12.0% (+5.5% to +19.0%) | +11.4% (+3.4% to +40.9%) |
