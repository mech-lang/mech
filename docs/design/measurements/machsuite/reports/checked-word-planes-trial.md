# Packed integer windows with raw-word admission

Keep published c41c965ef0. Every primary and fixed-entry confidence interval spans zero. Stock complete calls improve 4.1% with the arithmetic-loop address matched. The comparison at a matched packing-loop address is inconclusive. Holdout remained frozen.

Compared c41c965ef0 and 23781bc9d5 against strict Clang 23.1.4 C on Apple M3.
Each case and boundary uses 48 balanced matched blocks. Layout diagnostics remain separate.
All 30 cases match C from original and decoded Mech artifacts. The 632 focused tests, 1,544 linked replay checks, and 576 direct comparisons passed.

The fast pack loads eight consecutive I64 words at a time. Three shuffles keep their low halfwords, and the independent bitwise union of the raw words proves the nonnegative bound. It checks the first group on its own and the remaining span together. A failed check repacks the unadmitted span with the existing checked signed pack before any bank is consumed.

The reached trace stops before the filter scan. It verifies the same byte addresses and identical packed contents in both builds. The hot arithmetic loops keep their load, multiply-accumulate and store counts. The new leaf saves and restores one additional SIMD register.

| Size | Grid bytes read | Packed bytes written | Instructions through packing | Arithmetic loop | Leaf size |
| --- | ---: | ---: | ---: | ---: | ---: |
| small | 15,624 | 3,906 | 2,847 → 2,633 | 101 → 101 | 1,712 → 2,000 B |
| stock | 65,536 | 16,384 | 11,802 → 10,810 | 105 → 105 | 1,740 → 2,036 B |
| large | 265,224 | 66,306 | 47,700 → 43,585 | 109 → 109 | 1,880 → 2,160 B |

## Stock samples from the verified native leaf

| Reached instructions | Published at both sampling periods | Trial at both sampling periods |
| --- | ---: | ---: |
| Packing | 29.5% / 31.5% | 31.0% / 35.1% |
| Paired stores in packing | 0.5% / 1.1% | 8.5% / 9.6% |
| Raw-word unions | 0.0% / 0.0% | 15.7% / 15.8% |
| Signed narrowing | 11.8% / 12.7% | 0.0% / 0.0% |
| Main arithmetic body | 60.0% / 57.7% | 57.3% / 53.7% |

The paired stores have the same count and byte ranges. The new loop keeps both pairs of raw vectors live through their stores and consumes them in the OR summary afterward. Sampling measures where execution spends time across the linked leaf. The per-instruction shares can also reflect waits on earlier operations.

## Stencil 2D timing and code placement

| Size | Boundary | Primary Mech/C and speedup | Entry 0x2e00 | Entry 0x2e80 | Same arithmetic loop address | Same packing loop address |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| small | Complete call | 1.049× → 1.117×, -6.1% (-12.1% to +3.6%) | 1.074× → 1.074×, 0.0% (-7.8% to +8.1%) | 1.184× → 1.145×, +3.4% (-7.8% to +9.9%) | 1.120× → 1.037×, +8.1% (0.0% to +16.4%) | 1.028× → 1.066×, -3.6% (-8.6% to +4.5%) |
| small | Compiled entry | 2.417× → 2.444×, -1.1% (-6.7% to +4.7%) | 2.500× → 2.389×, +4.6% (-4.2% to +11.1%) | 2.646× → 2.706×, -2.2% (-8.2% to +2.2%) | 2.473× → 2.555×, -3.2% (-8.7% to +4.5%) | 2.567× → 2.486×, +3.2% (-3.1% to +11.7%) |
| stock | Complete call | 2.066× → 2.086×, -0.9% (-4.6% to +0.6%) | 2.111× → 2.177×, -3.0% (-7.2% to +0.6%) | 2.180× → 2.220×, -1.8% (-5.0% to +1.2%) | 2.037× → 1.957×, +4.1% (+0.9% to +7.7%) | 2.045× → 2.058×, -0.6% (-3.4% to +3.5%) |
| stock | Compiled entry | 2.393× → 2.376×, +0.7% (-2.5% to +2.9%) | 2.487× → 2.505×, -0.7% (-4.1% to +2.1%) | 2.482× → 2.457×, +1.1% (-2.8% to +4.3%) | 2.509× → 2.500×, +0.3% (-3.7% to +4.9%) | 2.474× → 2.517×, -1.7% (-6.0% to +3.6%) |
| large | Complete call | 1.331× → 1.352×, -1.6% (-4.1% to +0.1%) | 1.315× → 1.325×, -0.8% (-5.0% to +1.2%) | 1.371× → 1.352×, +1.4% (-1.2% to +3.3%) | 1.337× → 1.321×, +1.2% (-0.1% to +2.7%) | 1.339× → 1.358×, -1.4% (-3.5% to +1.7%) |
| large | Compiled entry | 1.528× → 1.558×, -1.9% (-4.1% to +0.3%) | 1.554× → 1.563×, -0.6% (-3.0% to +1.1%) | 1.544× → 1.555×, -0.7% (-3.1% to +0.3%) | 1.532× → 1.530×, +0.1% (-1.6% to +1.8%) | 1.583× → 1.585×, -0.1% (-2.1% to +2.0%) |

## Optimization set

Complete call geometric mean 1.115× → 1.126× (-1.0%). Upper 95% bound below 1× in 9/30 → 9/30.
Compiled entry geometric mean 1.185× → 1.183× (+0.2%). Upper 95% bound below 1× in 9/30 → 9/30.
Both boundaries 8/30 → 8/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.066× → 2.086× | -0.9% | 2.393× → 2.376× | +0.7% |
| SpMV ELLPACK, stock | 1.711× → 1.772× | -3.5% | 1.898× → 1.847× | +2.8% |
| SpMV CRS, small | 1.509× → 1.663× | -9.3% | 1.537× → 1.630× | -5.7% |
| SpMV CRS, stock | 1.525× → 1.627× | -6.2% | 1.716× → 1.706× | +0.6% |
| MD Grid, small | 1.439× → 1.619× | -11.1% | 1.422× → 1.402× | +1.4% |
| SpMV ELLPACK, small | 1.586× → 1.600× | -0.9% | 1.696× → 1.571× | +8.0% |
| Radix Sort, small | 1.510× → 1.505× | +0.3% | 1.438× → 1.457× | -1.3% |
| MD KNN, small | 1.497× → 1.467× | +2.0% | 1.280× → 1.232× | +3.9% |
| SpMV ELLPACK, large | 1.371× → 1.399× | -2.0% | 1.295× → 1.398× | -7.3% |
| Stencil 2D, large | 1.331× → 1.352× | -1.6% | 1.528× → 1.558× | -1.9% |
| Stencil 3D, large | 1.343× → 1.328× | +1.2% | 1.290× → 1.289× | +0.1% |
| Radix Sort, large | 1.315× → 1.318× | -0.2% | 1.347× → 1.351× | -0.3% |
| MD Grid, stock | 1.284× → 1.209× | +6.3% | 1.135× → 1.204× | -5.8% |
| Radix Sort, stock | 1.189× → 1.191× | -0.1% | 1.235× → 1.229× | +0.4% |
| Merge Sort, small | 1.139× → 1.176× | -3.2% | 1.087× → 1.081× | +0.6% |
| Needleman–Wunsch, small | 1.117× → 1.126× | -0.8% | 1.422× → 1.368× | +3.9% |
| Stencil 2D, small | 1.049× → 1.117× | -6.1% | 2.417× → 2.444× | -1.1% |
| MD Grid, large | 1.050× → 1.043× | +0.7% | 1.065× → 1.065× | 0.0% |
| Backprop, small | 1.025× → 1.023× | +0.2% | 0.981× → 0.981× | +0.1% |
| SpMV CRS, large | 1.119× → 1.015× | +10.3% | 1.297× → 1.254× | +3.5% |
| Backprop, large | 0.994× → 0.993× ✓ | 0.0% | 0.991× → 0.994× ✓ | -0.3% |
| Backprop, stock | 0.988× → 0.986× | +0.3% | 0.981× → 0.971× ✓ | +1.0% |
| Stencil 3D, small | 0.930× → 0.915× ✓ | +1.7% | 1.333× → 1.361× | -2.0% |
| MD KNN, large | 0.854× → 0.895× ✓ | -4.5% | 0.795× → 0.783× ✓ | +1.6% |
| Merge Sort, stock | 0.854× → 0.856× ✓ | -0.3% | 0.826× → 0.825× ✓ | +0.1% |
| MD KNN, stock | 0.824× → 0.809× ✓ | +1.9% | 0.952× → 0.937× ✓ | +1.6% |
| Merge Sort, large | 0.787× → 0.783× ✓ | +0.5% | 0.812× → 0.786× ✓ | +3.4% |
| Stencil 3D, stock | 0.740× → 0.758× ✓ | -2.4% | 0.687× → 0.692× ✓ | -0.7% |
| Needleman–Wunsch, stock | 0.549× → 0.549× ✓ | 0.0% | 0.613× → 0.601× ✓ | +2.1% |
| Needleman–Wunsch, large | 0.445× → 0.446× ✓ | -0.3% | 0.458× → 0.462× ✓ | -0.9% |
