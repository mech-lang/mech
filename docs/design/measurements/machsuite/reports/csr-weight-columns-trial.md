# CRS weight columns at 20c697522c

Keep the evidence on the stock entry gain. The broad variant stays local while large entry is recovered. Across all four preplanned placements stock entry gains 14.3% and large entry loses 20.3%. Both primary entry intervals cover zero. With the paired-key guard placed at the same absolute address every comparison is inconclusive. The large complete-call gain in the primary is also inconclusive across placements. The holdout stayed sealed.

Compared with fresh samples of 95ee2f8f8c and strict Clang 23.1.4 C on Apple M3. Each boundary and case uses 48 balanced matched triplets.

After proving both linear spans, the compiler loads both key pairs and both weight pairs. It puts the weights in row-independent lanes before the key guard. Every indirect load still follows successful key validation. Each lane keeps its source multiplication and accumulation order.

Only the three CRS workers change. All 30 original and decoded artifacts qualify. Passed 631 focused tests and 684 linked output and recovery checks.

| CRS size | Reached instructions | Vector weight loads plus shuffles after guard | Longest gather-to-final-sum instruction chain |
| --- | ---: | ---: | ---: |
| large | 39,900 → 39,900 | 4 → 0 | 6 → 5 |
| small | 8,828 → 8,828 | 4 → 0 | 6 → 5 |
| stock | 19,954 → 19,954 | 4 → 0 | 6 → 5 |

The trace counts dependencies in the emitted instructions. Timing observations independently measure the runtime effect.

| Size | Boundary | Primary Mech/C and speedup | Fixed entry 0x2e00 | Fixed entry 0x2e80 | Matched key guard |
| --- | --- | --- | --- | --- | --- |
| stock | Compiled entry | 1.625× → 1.702×, -4.5% (-9.6% to +0.6%) | 1.758× → 1.330×, +32.1% (+19.0% to +44.8%) | 2.057× → 1.623×, +26.7% (+6.3% to +52.9%) | 1.703× → 1.594×, +6.8% (-4.5% to +22.7%) |
| small | Compiled entry | 1.572× → 1.537×, +2.3% (-4.4% to +12.1%) | 1.516× → 1.548×, -2.1% (-8.0% to +6.8%) | 1.722× → 1.778×, -3.1% (-13.7% to +5.7%) | 1.703× → 1.685×, +1.1% (-8.2% to +7.8%) |
| large | Compiled entry | 1.282× → 1.423×, -9.9% (-29.9% to +1.9%) | 1.174× → 1.535×, -23.5% (-33.1% to -2.3%) | 1.105× → 1.916×, -42.3% (-48.7% to -23.3%) | 1.528× → 1.507×, +1.4% (-17.7% to +16.1%) |
| stock | Complete call | 1.627× → 1.698×, -4.2% (-11.6% to +4.9%) | 1.619× → 1.682×, -3.8% (-8.5% to +1.4%) | 1.618× → 1.351×, +19.8% (+10.5% to +35.8%) | 1.508× → 1.631×, -7.5% (-20.6% to +2.6%) |
| small | Complete call | 1.653× → 1.681×, -1.7% (-9.5% to +5.5%) | 1.941× → 1.776×, +9.3% (0.0% to +15.8%) | 1.662× → 1.690×, -1.6% (-8.9% to +5.3%) | 1.751× → 1.891×, -7.4% (-13.5% to +1.7%) |
| large | Complete call | 1.183× → 0.971×, +21.8% (+7.9% to +38.0%) | 1.473× → 1.291×, +14.1% (-6.1% to +28.4%) | 1.054× → 1.221×, -13.6% (-38.2% to +5.5%) | 1.171× → 1.167×, +0.4% (-12.7% to +24.1%) |

All four preplanned placements contribute equally to this diagnostic. Resampling stays paired within each layout.

| Size | Boundary | Speedup and 95% interval |
| --- | --- | --- |
| small | Complete call | -0.5% (-4.2% to +3.3%) |
| small | Compiled entry | -0.5% (-4.6% to +3.7%) |
| stock | Complete call | +0.5% (-4.1% to +6.2%) |
| stock | Compiled entry | +14.3% (+7.6% to +21.6%) |
| large | Complete call | +4.8% (-6.4% to +12.8%) |
| large | Compiled entry | -20.3% (-26.9% to -12.2%) |

## Optimization set

Complete call geometric mean 1.139× → 1.139× (0.0%). Upper 95% bound below 1× in 10/30 → 10/30.
Compiled entry geometric mean 1.200× → 1.224× (-2.0%). Upper 95% bound below 1× in 9/30 → 9/30.
Both boundaries 9/30 → 9/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.052× → 3.155× | -3.3% | 2.768× → 2.852× | -2.9% |
| Stencil 2D, stock | 1.981× → 1.975× | +0.3% | 2.369× → 2.393× | -1.0% |
| MD Grid, small | 1.614× → 1.789× | -9.8% | 1.350× → 1.383× | -2.4% |
| SpMV CRS, stock | 1.627× → 1.698× | -4.2% | 1.625× → 1.702× | -4.5% |
| SpMV CRS, small | 1.653× → 1.681× | -1.7% | 1.572× → 1.537× | +2.3% |
| SpMV ELLPACK, small | 1.616× → 1.630× | -0.8% | 1.700× → 1.834× | -7.3% |
| MD KNN, small | 1.452× → 1.514× | -4.1% | 1.254× → 1.285× | -2.4% |
| Radix Sort, small | 1.493× → 1.508× | -1.0% | 1.456× → 1.463× | -0.5% |
| Stencil 2D, large | 1.309× → 1.321× | -0.9% | 1.532× → 1.538× | -0.4% |
| Needleman–Wunsch, small | 1.271× → 1.306× | -2.7% | 1.376× → 1.424× | -3.4% |
| Radix Sort, large | 1.305× → 1.305× | 0.0% | 1.322× → 1.317× | +0.4% |
| Stencil 3D, large | 1.254× → 1.266× | -1.0% | 1.238× → 1.227× | +1.0% |
| MD Grid, stock | 1.267× → 1.259× | +0.6% | 1.213× → 1.212× | +0.1% |
| SpMV ELLPACK, large | 1.258× → 1.247× | +0.9% | 2.065× → 2.095× | -1.4% |
| Radix Sort, stock | 1.176× → 1.180× | -0.3% | 1.214× → 1.211× | +0.2% |
| Merge Sort, small | 1.157× → 1.142× | +1.3% | 1.077× → 1.089× | -1.1% |
| MD Grid, large | 1.096× → 1.100× | -0.3% | 1.079× → 1.080× | -0.1% |
| Backprop, small | 1.034× → 1.032× | +0.2% | 1.025× → 1.022× | +0.3% |
| Backprop, stock | 0.995× → 0.997× ✓ | -0.2% | 0.997× → 0.995× ✓ | +0.2% |
| Backprop, large | 0.994× → 0.993× ✓ | +0.1% | 0.992× → 0.993× ✓ | -0.1% |
| Stencil 2D, small | 1.000× → 0.972× | +2.9% | 2.190× → 2.299× | -4.7% |
| SpMV CRS, large | 1.183× → 0.971× | +21.8% | 1.282× → 1.423× | -9.9% |
| Stencil 3D, small | 0.896× → 0.881× ✓ | +1.7% | 1.216× → 1.392× | -12.6% |
| Merge Sort, stock | 0.839× → 0.835× ✓ | +0.5% | 0.816× → 0.810× ✓ | +0.7% |
| MD KNN, large | 0.830× → 0.822× ✓ | +1.1% | 0.781× → 0.776× ✓ | +0.6% |
| MD KNN, stock | 0.806× → 0.801× ✓ | +0.6% | 0.915× → 0.972× ✓ | -5.8% |
| Merge Sort, large | 0.780× → 0.782× ✓ | -0.2% | 0.774× → 0.773× ✓ | +0.1% |
| Stencil 3D, stock | 0.727× → 0.728× ✓ | -0.2% | 0.665× → 0.680× ✓ | -2.2% |
| Needleman–Wunsch, stock | 0.550× → 0.543× ✓ | +1.4% | 0.580× → 0.587× ✓ | -1.2% |
| Needleman–Wunsch, large | 0.441× → 0.441× ✓ | +0.1% | 0.456× → 0.460× ✓ | -0.9% |
