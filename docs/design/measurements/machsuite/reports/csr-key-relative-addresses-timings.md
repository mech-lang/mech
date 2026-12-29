# CRS shared stream addresses at 1af4d5922d

Selected for the stock CRS complete-call gain of 9.6% across the four matched placements. The primary estimate points the opposite way and remains inconclusive. Compiled-entry effects are inconclusive across placements at all three sizes. The primary large point gain does not reproduce in the layout controls. Stock and large Backprop remain below both bounds in this fresh run on unchanged worker bytes. The holdout opened after selection.

Compared with fresh samples of 95ee2f8f8c and strict Clang 23.1.4 C on Apple M3. Each boundary and case uses 48 balanced matched triplets.

After proving both linear spans, the compiler loads both key pairs and both weight pairs. The weight load reuses the corresponding key address through a loop-invariant byte displacement. It transposes the weights before the key guard. Every indirect load still follows successful key validation. Each lane keeps its source multiplication and accumulation order.

Only the three CRS workers change. All 30 original and decoded artifacts qualify. Passed 631 focused tests and 702 linked output and recovery checks, including both signed and zero relative displacements for the paired streams.

| CRS size | Reached instructions | Vector weight loads plus shuffles after guard | Longest gather-to-final-sum instruction chain |
| --- | ---: | ---: | ---: |
| large | 39,900 → 39,407 | 4 → 0 | 6 → 5 |
| small | 8,828 → 8,724 | 4 → 0 | 6 → 5 |
| stock | 19,954 → 19,708 | 4 → 0 | 6 → 5 |

The trace counts dependencies in the emitted instructions. Timing observations independently measure the runtime effect.

| Size | Boundary | Primary Mech/C and speedup | Fixed entry 0x2e00 | Fixed entry 0x2e80 | Matched key guard |
| --- | --- | --- | --- | --- | --- |
| stock | Compiled entry | 1.784× → 1.863×, -4.2% (-10.3% to +2.3%) | 1.809× → 1.820×, -0.6% (-14.9% to +6.8%) | 2.255× → 1.784×, +26.4% (-5.9% to +61.6%) | 1.731× → 1.472×, +17.6% (-0.6% to +38.0%) |
| small | Compiled entry | 1.536× → 1.554×, -1.2% (-7.5% to +8.4%) | 1.815× → 1.648×, +10.1% (-3.1% to +20.9%) | 1.697× → 1.643×, +3.3% (-5.3% to +13.9%) | 1.704× → 1.629×, +4.6% (-2.3% to +12.4%) |
| large | Compiled entry | 1.318× → 1.014×, +30.0% (+18.2% to +51.0%) | 1.320× → 1.528×, -13.6% (-35.0% to +15.0%) | 1.562× → 1.632×, -4.2% (-28.5% to +8.2%) | 1.622× → 2.000×, -18.9% (-29.7% to +7.6%) |
| stock | Complete call | 1.716× → 1.903×, -9.8% (-16.1% to 0.0%) | 1.650× → 1.267×, +30.3% (+12.6% to +39.5%) | 1.822× → 1.381×, +31.9% (+19.0% to +46.7%) | 1.478× → 1.590×, -7.0% (-18.8% to +16.6%) |
| small | Complete call | 1.577× → 1.507×, +4.7% (-7.1% to +15.4%) | 1.808× → 1.838×, -1.6% (-10.9% to +9.4%) | 1.733× → 1.649×, +5.1% (-7.0% to +13.4%) | 1.844× → 1.766×, +4.4% (-5.0% to +9.1%) |
| large | Complete call | 1.144× → 1.037×, +10.3% (-7.9% to +26.8%) | 1.517× → 1.024×, +48.1% (+24.1% to +73.0%) | 0.948× → 1.214×, -22.0% (-35.6% to -6.7%) | 1.208× → 1.203×, +0.4% (-17.6% to +27.2%) |

All four preplanned placements contribute equally to this diagnostic. Resampling stays paired within each layout.

| Size | Boundary | Speedup and 95% interval |
| --- | --- | --- |
| small | Complete call | +3.1% (-2.6% to +7.4%) |
| small | Compiled entry | +4.1% (-0.3% to +9.1%) |
| stock | Complete call | +9.6% (+3.4% to +17.2%) |
| stock | Compiled entry | +9.1% (-1.0% to +18.3%) |
| large | Complete call | +6.4% (-2.7% to +16.8%) |
| large | Compiled entry | -3.4% (-13.8% to +8.5%) |

## Optimization set

Complete call geometric mean 1.143× → 1.149× (-0.5%). Upper 95% bound below 1× in 10/30 → 10/30.
Compiled entry geometric mean 1.214× → 1.197× (+1.4%). Upper 95% bound below 1× in 8/30 → 9/30.
Both boundaries 8/30 → 9/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.976× → 3.043× | -2.2% | 3.117× → 2.941× | +6.0% |
| Stencil 2D, stock | 2.094× → 2.101× | -0.3% | 2.377× → 2.401× | -1.0% |
| SpMV CRS, stock | 1.716× → 1.903× | -9.8% | 1.784× → 1.863× | -4.2% |
| SpMV ELLPACK, small | 1.643× → 1.715× | -4.2% | 1.776× → 1.673× | +6.2% |
| MD Grid, small | 1.558× → 1.635× | -4.7% | 1.351× → 1.320× | +2.3% |
| MD KNN, small | 1.437× → 1.549× | -7.2% | 1.211× → 1.233× | -1.8% |
| SpMV CRS, small | 1.577× → 1.507× | +4.7% | 1.536× → 1.554× | -1.2% |
| Radix Sort, small | 1.492× → 1.500× | -0.5% | 1.453× → 1.442× | +0.8% |
| Stencil 2D, large | 1.346× → 1.340× | +0.4% | 1.496× → 1.502× | -0.4% |
| Needleman–Wunsch, small | 1.315× → 1.329× | -1.0% | 1.401× → 1.383× | +1.3% |
| Radix Sort, large | 1.313× → 1.297× | +1.2% | 1.311× → 1.311× | 0.0% |
| MD Grid, stock | 1.288× → 1.288× | +0.1% | 1.205× → 1.194× | +0.9% |
| SpMV ELLPACK, large | 1.258× → 1.263× | -0.4% | 2.012× → 1.946× | +3.4% |
| Stencil 3D, large | 1.252× → 1.255× | -0.2% | 1.212× → 1.239× | -2.1% |
| Radix Sort, stock | 1.184× → 1.191× | -0.6% | 1.217× → 1.211× | +0.5% |
| Merge Sort, small | 1.166× → 1.181× | -1.3% | 1.074× → 1.074× | 0.0% |
| MD Grid, large | 1.097× → 1.097× | 0.0% | 1.076× → 1.082× | -0.5% |
| SpMV CRS, large | 1.144× → 1.037× | +10.3% | 1.318× → 1.014× | +30.0% |
| Backprop, small | 1.031× → 1.031× | 0.0% | 1.021× → 1.024× | -0.2% |
| Stencil 2D, small | 0.990× → 1.009× | -1.9% | 2.250× → 2.167× | +3.8% |
| Backprop, stock | 0.996× → 0.996× ✓ | 0.0% | 0.995× → 0.994× ✓ | +0.1% |
| Backprop, large | 0.994× → 0.993× ✓ | +0.1% | 0.993× → 0.993× ✓ | +0.1% |
| Stencil 3D, small | 0.903× → 0.866× ✓ | +4.3% | 1.298× → 1.257× | +3.2% |
| Merge Sort, stock | 0.842× → 0.842× ✓ | +0.1% | 0.812× → 0.819× ✓ | -0.8% |
| MD KNN, stock | 0.833× → 0.835× ✓ | -0.3% | 0.986× → 0.963× ✓ | +2.4% |
| MD KNN, large | 0.828× → 0.829× ✓ | -0.1% | 0.783× → 0.778× ✓ | +0.6% |
| Merge Sort, large | 0.782× → 0.784× ✓ | -0.2% | 0.774× → 0.774× ✓ | 0.0% |
| Stencil 3D, stock | 0.738× → 0.725× ✓ | +1.8% | 0.667× → 0.694× ✓ | -3.9% |
| Needleman–Wunsch, stock | 0.544× → 0.546× ✓ | -0.3% | 0.600× → 0.588× ✓ | +2.2% |
| Needleman–Wunsch, large | 0.442× → 0.442× ✓ | 0.0% | 0.453× → 0.456× ✓ | -0.6% |

## Frozen holdout

Complete call geometric mean 3.123× → 3.135× (-0.4%). Upper 95% bound below 1× in 1/9 → 1/9.
Compiled entry geometric mean 3.186× → 3.183× (+0.1%). Upper 95% bound below 1× in 1/9 → 1/9.
Both boundaries 1/9 → 1/9.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.266× → 9.207× | +0.6% | 9.053× → 9.166× | -1.2% |
| AES | 8.602× → 8.631× | -0.3% | 10.609× → 10.531× | +0.7% |
| Viterbi | 8.501× → 8.485× | +0.2% | 8.569× → 8.547× | +0.3% |
| FFT Transpose | 6.531× → 6.577× | -0.7% | 6.418× → 6.474× | -0.9% |
| BFS Queue | 2.760× → 2.817× | -2.0% | 2.879× → 2.966× | -2.9% |
| BFS Bulk | 2.380× → 2.371× | +0.4% | 2.327× → 2.259× | +3.0% |
| GEMM Blocked | 2.189× → 2.185× | +0.2% | 2.111× → 2.074× | +1.8% |
| KMP | 1.704× → 1.707× | -0.2% | 1.753× → 1.713× | +2.3% |
| GEMM Cubic | 0.261× → 0.265× ✓ | -1.4% | 0.259× → 0.264× ✓ | -2.1% |
