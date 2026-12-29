# MachSuite fixed sparse row experiment

Previous compiler `884206a66c` and trial `c336cd0e4d` against strict Clang 23.1.4 C on Apple M3.

The primary comparison found no confirmed speedup. Stock complete calls regressed at both alternate addresses, and large compiled entry improved at one alternate address. The published compiler remains at the parent. All primary and alternate observations are retained.

All 30 optimization cases used the established 48 matched blocks at both timing boundaries. Only small, stock, large SpMV CRS emitted changed binaries. All 628 focused tests, 195,264 direct fixture checks, and 1,356 linked checks passed, including exceptional floating values, invalid indices, allocation denial and recovery. The holdout stayed frozen.

| Optimization set | Previous Mech/C | Trial Mech/C | Speedup | Strict parity count |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.202× | 1.200× | +0.2% | 7/30 |
| Compiled entry | 1.263× | 1.278× | -1.2% | 6/30 |

## All optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.265× → 2.000× | +13.3% | 2.616× → 2.779× | -5.9% |
| Stencil 2D, stock | 1.956× → 1.975× | -0.9% | 2.410× → 2.418× | -0.3% |
| SpMV CRS, small | 1.625× → 1.733× | -6.2% | 1.691× → 1.807× | -6.4% |
| MD Grid, small | 1.625× → 1.720× | -5.5% | 1.647× → 1.633× | +0.8% |
| SpMV ELLPACK, small | 1.667× → 1.627× | +2.4% | 1.620× → 1.568× | +3.3% |
| Needleman–Wunsch, small | 1.495× → 1.575× | -5.1% | 1.728× → 1.713× | +0.9% |
| SpMV CRS, stock | 1.675× → 1.575× | +6.3% | 1.412× → 1.343× | +5.1% |
| MD KNN, small | 1.605× → 1.535× | +4.6% | 1.308× → 1.315× | -0.6% |
| Radix Sort, small | 1.502× → 1.481× | +1.4% | 1.437× → 1.439× | -0.1% |
| MD Grid, large | 1.338× → 1.372× | -2.5% | 1.211× → 1.403× | -13.7% |
| SpMV ELLPACK, large | 1.265× → 1.340× | -5.6% | 1.328× → 1.328× | 0.0% |
| Stencil 3D, large | 1.305× → 1.316× | -0.9% | 1.322× → 1.316× | +0.5% |
| Radix Sort, large | 1.320× → 1.300× | +1.6% | 1.324× → 1.322× | +0.1% |
| Stencil 2D, large | 1.279× → 1.297× | -1.3% | 1.517× → 1.515× | +0.1% |
| MD Grid, stock | 1.297× → 1.295× | +0.2% | 1.235× → 1.253× | -1.4% |
| Radix Sort, stock | 1.177× → 1.186× | -0.8% | 1.210× → 1.210× | 0.0% |
| Merge Sort, small | 1.160× → 1.136× | +2.1% | 1.048× → 1.072× | -2.2% |
| Backprop, small | 1.095× → 1.103× | -0.7% | 1.103× → 1.329× | -17.0% |
| SpMV CRS, large | 1.029× → 1.082× | -4.9% | 1.377× → 1.397× | -1.5% |
| Stencil 2D, small | 1.076× → 1.057× | +1.8% | 2.210× → 2.157× | +2.4% |
| Backprop, large | 1.201× → 1.053× | +14.1% | 1.044× → 1.045× | -0.1% |
| Backprop, stock | 1.050× → 1.046× | +0.4% | 1.053× → 1.051× | +0.2% |
| MD KNN, stock | 1.016× → 1.019× | -0.2% | 1.069× → 1.063× | +0.5% |
| MD KNN, large | 0.904× → 0.917× ✓ | -1.4% | 0.904× → 0.898× ✓ | +0.7% |
| Stencil 3D, small | 0.869× → 0.908× ✓ | -4.2% | 1.184× → 1.145× | +3.4% |
| Merge Sort, stock | 0.842× → 0.836× ✓ | +0.8% | 0.798× → 0.797× ✓ | +0.1% |
| Needleman–Wunsch, stock | 0.794× → 0.794× ✓ | 0.0% | 0.883× → 0.888× ✓ | -0.6% |
| Merge Sort, large | 0.776× → 0.776× ✓ | 0.0% | 0.772× → 0.772× ✓ | -0.1% |
| Stencil 3D, stock | 0.740× → 0.736× ✓ | +0.6% | 0.683× → 0.695× ✓ | -1.7% |
| Needleman–Wunsch, large | 0.693× → 0.697× ✓ | -0.5% | 0.799× → 0.796× ✓ | +0.3% |

## Sparse row instructions and placement diagnostics

After proving an active segment a pair loop consumes two terms at a time. One paired key load and one paired scalar weight load serve each pair. The existing checked scalar path handles a singleton. The two initial terms of each simultaneously admitted row retain their existing SIMD schedule. Across the three sizes, 52, 229 and 458 formerly scalar tail pairs execute one shared key check and retain every indirect read and ordered addition. The address test passed 576 bit-exact checks over nine displacements.

| Size | Reached row instructions | Branches | Indirect reads |
| --- | ---: | ---: | ---: |
| Small | 8,818 → 8,785 | 1,472 → 1,502 | 647 |
| Stock | 19,944 → 19,865 | 3,159 → 3,177 | 1,666 |
| Large | 39,890 → 39,732 | 6,319 → 6,355 | 3,332 |

The counts use the actual emitted row branches and fixture values. Root and numerical function addresses match inside each pair. The two additional fixed offsets provide separate placement diagnostics. Each uses all 48 preselected blocks, with every output verified and all six execution orders equally represented.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: | ---: |
| Small | Complete call | -6.2% (-11.3% to +8.1%) | +3.9% (-10.3% to +15.3%) | -5.0% (-16.7% to +7.4%) |
| Small | Compiled entry | -6.4% (-12.2% to +4.6%) | +3.0% (-10.4% to +15.4%) | -7.1% (-17.8% to -1.5%) |
| Stock | Complete call | +6.3% (-2.0% to +13.8%) | -22.3% (-28.7% to -12.9%) | -25.1% (-33.7% to -16.0%) |
| Stock | Compiled entry | +5.1% (-15.4% to +27.8%) | +6.3% (-1.6% to +13.3%) | +4.9% (-5.0% to +13.3%) |
| Large | Complete call | -4.9% (-16.2% to +0.0%) | +5.0% (-4.3% to +31.6%) | -19.4% (-28.3% to +1.5%) |
| Large | Compiled entry | -1.5% (-9.1% to +7.1%) | +5.1% (-16.1% to +33.2%) | +37.8% (+14.8% to +58.9%) |
