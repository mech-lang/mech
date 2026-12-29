# Carrying raw ELLPACK keys across rows

The broad candidate remained local. Large compiled entry improves at all three placements. Stock entry is faster in the primary comparison and loses at the second alternate address. The separate placement diagnostic reproduced a stock loss at both exact padding-transfer locations. The reciprocal controls do not isolate a specific instruction causing the loss. The nine holdouts remained sealed.

Compared compiler 0612dbb189 with 6566b8741f against the same strict Clang 23.1.4 C workers on Apple M3. Each case and timing boundary uses 48 paired comparisons. All 30 optimization cases matched the reference from both source and decoded artifacts. All 630 focused native tests and 1,428 linked outputs, exact error-origin, and recovery checks passed.

The fixed-row loop loads the next group's first two raw key words after it consumes the current prefix. It carries the keys to the next iteration. The next group performs the same validation before indirect reads. Both shapes bound the next raw load by the actual final group, and retain the original ordered products and additions and the same private publication. The issued loads replace the older prefetch hints.

## Reached work by input size

| Size | Issued instructions | Prefetch hints | Raw prefix words loaded in the prior group | Median instructions from prefix load to gather |
| --- | ---: | ---: | ---: | ---: |
| small | 11,066 → 10,714 | 480 → 0 | 488 | 8 → 79 |
| stock | 24,544 → 23,578 | 972 → 0 | 984 | 8.5 → 79 |
| large | 59,537 → 57,578 | 1,962 → 0 | 1,974 | 4.5 → 45 |

The instruction trace checks the exact loads, gathers, arithmetic and output stores. It records the instruction distance between each actual prefix key load and the first gather using that key. Both measured revisions access the same rows and terms. Every stack access is in the prologue or epilogue. The earlier preflight loaded the following keys before using the current keys. That live-range overlap issued more instructions at all sizes and the earlier version remained untimed.

## ELLPACK matched ratios

| Size | Boundary | Primary Mech/C and speedup interval | Fixed 0x2e00 | Fixed 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| stock | Complete call | 1.933× → 1.824×, +6.0% (0.0% to +10.7%) | 2.048× → 1.838×, +11.4% (-2.7% to +23.3%) | 1.675× → 1.808×, -7.4% (-14.8% to +0.9%) |
| stock | Compiled entry | 1.904× → 1.466×, +29.9% (+17.1% to +42.8%) | 2.220× → 2.020×, +9.9% (-9.0% to +40.4%) | 1.610× → 3.010×, -46.5% (-51.3% to -41.0%) |
| small | Complete call | 1.743× → 1.629×, +7.0% (-6.8% to +14.5%) | 1.676× → 1.817×, -7.7% (-16.4% to +7.6%) | 1.869× → 1.753×, +6.6% (-7.3% to +14.6%) |
| small | Compiled entry | 1.604× → 1.587×, +1.1% (-6.1% to +7.5%) | 2.000× → 1.696×, +17.9% (+8.9% to +25.3%) | 1.749× → 1.678×, +4.2% (-5.0% to +17.2%) |
| large | Complete call | 1.351× → 1.398×, -3.4% (-12.0% to +2.7%) | 1.589× → 1.461×, +8.7% (+2.1% to +32.8%) | 1.534× → 1.635×, -6.2% (-13.6% to +1.1%) |
| large | Compiled entry | 1.467× → 1.219×, +20.4% (+8.0% to +26.9%) | 1.544× → 1.281×, +20.5% (+10.3% to +30.3%) | 1.725× → 1.362×, +26.6% (+13.9% to +51.9%) |

Matched worker roots agree at all 18 placements. Leaf starts agree in 18/18. All linked numerical words match each revision's object. All 27 unrelated optimization workers are byte-identical. The sample audit covers 2,880 primary and 576 alternate triplets.

## All 30 optimization cases

Complete call geometric mean 1.141× → 1.134× (+0.6%). Upper 95% bound below 1× in 8/30 → 8/30.
Compiled entry geometric mean 1.171× → 1.154× (+1.5%). Upper 95% bound below 1× in 7/30 → 7/30.
Both boundaries 7/30 → 7/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.007× → 2.075× | -3.3% | 2.338× → 2.331× | +0.3% |
| SpMV CRS, stock | 1.813× → 1.902× | -4.7% | 1.336× → 1.308× | +2.2% |
| SpMV ELLPACK, stock | 1.933× → 1.824× | +6.0% | 1.904× → 1.466× | +29.9% |
| SpMV ELLPACK, small | 1.743× → 1.629× | +7.0% | 1.604× → 1.587× | +1.1% |
| SpMV CRS, small | 1.565× → 1.579× | -0.9% | 1.536× → 1.589× | -3.3% |
| MD KNN, small | 1.536× → 1.543× | -0.5% | 1.216× → 1.209× | +0.6% |
| MD Grid, small | 1.620× → 1.525× | +6.3% | 1.454× → 1.424× | +2.1% |
| Radix Sort, small | 1.467× → 1.487× | -1.3% | 1.446× → 1.454× | -0.6% |
| SpMV ELLPACK, large | 1.351× → 1.398× | -3.4% | 1.467× → 1.219× | +20.4% |
| Stencil 3D, large | 1.340× → 1.340× | 0.0% | 1.316× → 1.310× | +0.4% |
| Stencil 2D, large | 1.319× → 1.312× | +0.5% | 1.554× → 1.537× | +1.1% |
| Radix Sort, large | 1.296× → 1.294× | +0.1% | 1.319× → 1.308× | +0.8% |
| MD Grid, stock | 1.143× → 1.266× | -9.7% | 1.252× → 1.251× | +0.1% |
| Needleman–Wunsch, small | 1.315× → 1.252× | +5.0% | 1.341× → 1.359× | -1.3% |
| Radix Sort, stock | 1.187× → 1.181× | +0.5% | 1.217× → 1.225× | -0.7% |
| Merge Sort, small | 1.130× → 1.142× | -1.0% | 1.060× → 1.095× | -3.3% |
| SpMV CRS, large | 1.274× → 1.120× | +13.8% | 1.400× → 1.340× | +4.5% |
| MD Grid, large | 1.099× → 1.101× | -0.2% | 1.088× → 1.082× | +0.6% |
| Backprop, small | 1.046× → 1.055× | -0.9% | 1.052× → 1.049× | +0.3% |
| Backprop, stock | 1.016× → 1.017× | -0.1% | 1.018× → 1.017× | 0.0% |
| Backprop, large | 1.012× → 1.012× | 0.0% | 1.014× → 1.013× | +0.1% |
| Stencil 2D, small | 1.000× → 1.009× | -0.9% | 2.271× → 2.217× | +2.5% |
| MD KNN, stock | 0.915× → 0.918× ✓ | -0.3% | 0.941× → 0.961× ✓ | -2.1% |
| MD KNN, large | 0.875× → 0.843× ✓ | +3.8% | 0.732× → 0.733× ✓ | -0.1% |
| Stencil 3D, small | 0.858× → 0.836× ✓ | +2.7% | 1.174× → 1.226× | -4.3% |
| Merge Sort, stock | 0.835× → 0.831× ✓ | +0.6% | 0.817× → 0.815× ✓ | +0.2% |
| Merge Sort, large | 0.778× → 0.782× ✓ | -0.5% | 0.773× → 0.772× ✓ | +0.1% |
| Stencil 3D, stock | 0.737× → 0.720× ✓ | +2.4% | 0.681× → 0.681× ✓ | 0.0% |
| Needleman–Wunsch, stock | 0.543× → 0.549× ✓ | -1.1% | 0.603× → 0.603× ✓ | 0.0% |
| Needleman–Wunsch, large | 0.440× → 0.440× ✓ | 0.0% | 0.455× → 0.456× ✓ | -0.1% |

## Stock entry with the padding transfer aligned

The separate diagnostic keeps each of the original 0x2e80 workers in turn and relinks the counterpart so the sampled padding transfer has the exact same address. Every numerical word and output matches its original. The relink moves the counterpart's entry and leaf. Both aligned comparisons still slow down, so matching that instruction alone leaves the regression.

| Anchored revision | Compiled entry Mech/C and speedup interval |
| --- | ---: |
| A | 1.449× → 1.925×, -24.8% (-36.4% to -12.9%) |
| B | 2.029× → 2.981×, -31.9% (-36.5% to -25.0%) |
