# Conditional floating comparisons in paired ordered folds

Compared ce6b15b845 and 4074e68fb4 with strict Clang 23.1.4 C on Apple M3.

Keep the published paired-origin compiler. All six primary speedup intervals cross zero. The conditional guard changes small compiled entry by +28.3% at 0x2e00 with a simultaneous −14.6% complete-call result at that same address. Neither effect is confirmed at 0x2e80. The large primary estimates are positive and the two fixed-address estimates are negative with intervals crossing zero. No size crosses the parity bound. The holdout remains unopened.

The optimization set has 30 cases with small, stock and large inputs. Each case and boundary has 48 balanced matched blocks. All 628 focused tests, 64 direct cache checks, 222 linked replay checks and 30 original and decoded results passed. Public entry addresses match within each pair. The two alternative offsets provide separate diagnostics. The reached loop words match the compiler objects.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.351× → 2.650× | -11.3% | 1.567× → 1.616× | -3.0% |
| Stencil 2D, stock | 2.024× → 1.968× | +2.8% | 2.355× → 2.282× | +3.2% |
| SpMV CRS, stock | 1.924× → 1.808× | +6.4% | 1.336× → 1.269× | +5.3% |
| SpMV CRS, small | 1.860× → 1.735× | +7.2% | 1.582× → 1.637× | -3.3% |
| SpMV ELLPACK, small | 1.686× → 1.713× | -1.6% | 1.755× → 1.755× | 0.0% |
| MD Grid, small | 1.519× → 1.585× | -4.2% | 1.370× → 1.544× | -11.3% |
| MD KNN, small | 1.507× → 1.536× | -1.9% | 1.243× → 1.288× | -3.5% |
| Radix Sort, small | 1.469× → 1.481× | -0.8% | 1.465× → 1.450× | +1.1% |
| SpMV ELLPACK, large | 1.359× → 1.353× | +0.4% | 1.485× → 1.497× | -0.8% |
| Radix Sort, large | 1.290× → 1.318× | -2.1% | 1.331× → 1.328× | +0.2% |
| Stencil 3D, large | 1.317× → 1.314× | +0.2% | 1.312× → 1.322× | -0.8% |
| Stencil 2D, large | 1.318× → 1.310× | +0.7% | 1.538× → 1.532× | +0.4% |
| Needleman–Wunsch, small | 1.318× → 1.278× | +3.1% | 1.367× → 1.379× | -0.9% |
| Radix Sort, stock | 1.180× → 1.179× | +0.1% | 1.210× → 1.209× | 0.0% |
| SpMV CRS, large | 1.121× → 1.170× | -4.2% | 1.428× → 1.421× | +0.5% |
| Merge Sort, small | 1.157× → 1.163× | -0.5% | 1.089× → 1.062× | +2.5% |
| MD Grid, stock | 1.061× → 1.152× | -8.0% | 1.180× → 1.166× | +1.1% |
| MD Grid, large | 1.091× → 1.076× | +1.4% | 1.095× → 1.075× | +1.9% |
| Backprop, small | 1.076× → 1.073× | +0.3% | 1.068× → 1.066× | +0.2% |
| Backprop, stock | 1.034× → 1.033× | +0.1% | 1.031× → 1.029× | +0.1% |
| Backprop, large | 1.029× → 1.030× | -0.1% | 1.026× → 1.028× | -0.2% |
| Stencil 2D, small | 1.047× → 1.028× | +1.8% | 2.221× → 2.223× | -0.1% |
| MD KNN, stock | 0.913× → 0.925× ✓ | -1.3% | 0.930× → 0.958× ✓ | -2.9% |
| Stencil 3D, small | 0.851× → 0.918× ✓ | -7.3% | 1.159× → 1.158× | +0.1% |
| MD KNN, large | 0.834× → 0.841× ✓ | -0.8% | 0.734× → 0.728× ✓ | +0.8% |
| Merge Sort, stock | 0.834× → 0.832× ✓ | +0.2% | 0.806× → 0.813× ✓ | -0.8% |
| Merge Sort, large | 0.782× → 0.781× ✓ | +0.1% | 0.773× → 0.773× ✓ | 0.0% |
| Stencil 3D, stock | 0.727× → 0.742× ✓ | -1.9% | 0.689× → 0.687× ✓ | +0.2% |
| Needleman–Wunsch, stock | 0.542× → 0.539× ✓ | +0.6% | 0.589× → 0.595× ✓ | -0.9% |
| Needleman–Wunsch, large | 0.445× → 0.442× ✓ | +0.6% | 0.453× → 0.454× ✓ | -0.1% |

## Native instructions

| Case | Previous guard | New guard | Continuing instructions | Bytes per two interactions |
| --- | --- | --- | ---: | ---: |
| md-grid/large | fcmeq.2d / umaxp.4s / mov.d / cbnz | fcmp / fccmp / b.eq | 34 → 33 | 24 |
| md-grid/small | fcmeq.2d / umaxp.4s / mov.d / cbnz | fcmp / fccmp / b.eq | 34 → 33 | 24 |
| md-grid/stock | fcmeq.2d / umaxp.4s / mov.d / cbnz | fcmp / fccmp / b.eq | 34 → 33 | 24 |

## Separate fixed-address diagnostics

| Size | Boundary | Primary speedup | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| md-grid/small | Complete call | -4.2% (-14.7% to +6.2%) | -14.6% (-21.3% to -1.5%) | -2.9% (-9.8% to +13.6%) |
| md-grid/small | Compiled entry | -11.3% (-21.4% to +4.8%) | +28.3% (+6.1% to +34.0%) | -4.5% (-12.9% to +1.2%) |
| md-grid/stock | Complete call | -8.0% (-17.2% to +8.1%) | +4.2% (-4.6% to +17.9%) | +1.8% (-12.0% to +16.2%) |
| md-grid/stock | Compiled entry | +1.1% (-14.4% to +17.4%) | +4.0% (-14.2% to +15.0%) | +14.2% (-9.6% to +23.1%) |
| md-grid/large | Complete call | +1.4% (-6.9% to +6.8%) | -2.1% (-11.3% to +5.5%) | -4.1% (-10.6% to +7.4%) |
| md-grid/large | Compiled entry | +1.9% (-5.1% to +5.3%) | -0.7% (-6.8% to +7.7%) | -4.2% (-8.4% to +7.0%) |

## Sampled instruction locations

All reached sampled machine words matched the timed code. Sampling used separate warmed links. The guard's share fell from 11.8–14.1% to 0.6–0.8% of generated-entry samples. Much of the count moved to the last coordinate load and a later multiply. The share in the complete paired loop stayed close to the comparator. These counts describe sample attribution and do not establish an instruction-level latency or a timing improvement.
