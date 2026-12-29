# Scalar comparisons in paired ordered folds

Compared ce6b15b845 and 3b44dcce0e with strict Clang 23.1.4 C on Apple M3.

Keep the paired-origin node as the published comparator. Scalar branches reproducibly help large but make stock complete calls slower in the primary run, and alternative addresses materially change small results. Carry the verified scalar predicate into a general conditional floating compare chain experiment to keep the large improvement with one branch.

The optimization set has 30 cases with small, stock and large inputs. Each case and boundary has 48 balanced matched blocks. All 628 focused tests, 64 direct cache checks, 222 linked replay checks and 30 original and decoded results passed. Public entry addresses match within each pair. The two alternative offsets provide separate diagnostics. The reached loop words match the compiler objects.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.819× → 2.475× | +13.9% | 1.673× → 1.644× | +1.8% |
| SpMV CRS, stock | 1.853× → 1.979× | -6.4% | 1.273× → 1.345× | -5.4% |
| Stencil 2D, stock | 1.953× → 1.947× | +0.3% | 2.421× → 2.444× | -1.0% |
| SpMV ELLPACK, small | 1.706× → 1.733× | -1.6% | 1.693× → 1.790× | -5.4% |
| MD Grid, small | 1.646× → 1.632× | +0.8% | 1.409× → 1.646× | -14.4% |
| SpMV CRS, small | 1.568× → 1.611× | -2.6% | 1.583× → 1.600× | -1.0% |
| Radix Sort, small | 1.503× → 1.498× | +0.3% | 1.461× → 1.480× | -1.2% |
| MD KNN, small | 1.486× → 1.479× | +0.5% | 1.273× → 1.303× | -2.3% |
| SpMV CRS, large | 1.432× → 1.432× | 0.0% | 1.656× → 1.768× | -6.4% |
| Stencil 2D, large | 1.345× → 1.350× | -0.4% | 1.566× → 1.575× | -0.5% |
| Needleman–Wunsch, small | 1.332× → 1.348× | -1.2% | 1.407× → 1.428× | -1.5% |
| Stencil 3D, large | 1.341× → 1.330× | +0.8% | 1.297× → 1.289× | +0.7% |
| MD Grid, stock | 1.271× → 1.306× | -2.7% | 1.233× → 1.249× | -1.3% |
| Radix Sort, large | 1.294× → 1.295× | -0.1% | 1.314× → 1.321× | -0.5% |
| SpMV ELLPACK, large | 1.228× → 1.223× | +0.4% | 1.454× → 1.505× | -3.4% |
| Merge Sort, small | 1.174× → 1.200× | -2.2% | 1.115× → 1.103× | +1.1% |
| Radix Sort, stock | 1.180× → 1.191× | -0.9% | 1.229× → 1.232× | -0.2% |
| MD Grid, large | 1.090× → 1.078× | +1.2% | 1.083× → 1.061× | +2.0% |
| Backprop, small | 1.074× → 1.073× | 0.0% | 1.068× → 1.074× | -0.5% |
| Stencil 2D, small | 1.053× → 1.054× | 0.0% | 2.179× → 2.282× | -4.5% |
| Backprop, stock | 1.037× → 1.035× | +0.1% | 1.032× → 1.034× | -0.2% |
| Backprop, large | 1.029× → 1.028× | 0.0% | 1.028× → 1.027× | 0.0% |
| MD KNN, stock | 0.917× → 0.910× ✓ | +0.8% | 0.992× → 0.983× | +0.8% |
| Stencil 3D, small | 0.870× → 0.898× ✓ | -3.2% | 1.154× → 1.192× | -3.2% |
| MD KNN, large | 0.857× → 0.856× ✓ | +0.1% | 0.749× → 0.745× ✓ | +0.5% |
| Merge Sort, stock | 0.839× → 0.841× ✓ | -0.2% | 0.824× → 0.825× ✓ | -0.1% |
| Merge Sort, large | 0.784× → 0.782× ✓ | +0.3% | 0.777× → 0.775× ✓ | +0.2% |
| Stencil 3D, stock | 0.741× → 0.738× ✓ | +0.4% | 0.684× → 0.707× ✓ | -3.3% |
| Needleman–Wunsch, stock | 0.542× → 0.554× ✓ | -2.1% | 0.603× → 0.610× ✓ | -1.1% |
| Needleman–Wunsch, large | 0.447× → 0.452× ✓ | -1.1% | 0.458× → 0.460× ✓ | -0.5% |

## Native instructions

| Case | Previous guard | New guard | Continuing instructions | Bytes per two interactions |
| --- | --- | --- | ---: | ---: |
| md-grid/large | fcmeq.2d / umaxp.4s / mov.d / cbnz | fcmp / b.eq / fcmp / b.eq | 34 | 24 |
| md-grid/small | fcmeq.2d / umaxp.4s / mov.d / cbnz | fcmp / b.eq / fcmp / b.eq | 34 | 24 |
| md-grid/stock | fcmeq.2d / umaxp.4s / mov.d / cbnz | fcmp / b.eq / fcmp / b.eq | 34 | 24 |

## Separate fixed-address diagnostics

| Size | Boundary | Primary speedup | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| md-grid/small | Complete call | +0.8% (-8.1% to +11.6%) | -6.1% (-14.8% to +1.6%) | +19.7% (+10.4% to +28.8%) |
| md-grid/small | Compiled entry | -14.4% (-23.9% to +5.3%) | +27.8% (+2.3% to +34.4%) | -3.2% (-10.8% to +9.8%) |
| md-grid/stock | Complete call | -2.7% (-17.0% to -1.0%) | +5.7% (+0.4% to +7.5%) | -1.7% (-14.4% to +2.8%) |
| md-grid/stock | Compiled entry | -1.3% (-7.8% to +0.5%) | +0.8% (-5.2% to +3.1%) | +2.4% (-9.8% to +11.5%) |
| md-grid/large | Complete call | +1.2% (+0.4% to +1.8%) | +1.6% (+1.1% to +2.5%) | +1.5% (-9.4% to +2.7%) |
| md-grid/large | Compiled entry | +2.0% (+1.2% to +2.5%) | +1.8% (-3.4% to +2.3%) | +1.0% (-9.5% to +2.3%) |
