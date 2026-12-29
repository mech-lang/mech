# Staging sparse row keys with the existing prefetches

Kept local. The primary comparison confirms no speedup for small or stock ELLPACK. At 0x2e00 stock compiled entry improves 8.5%, while at 0x2e80 it slows 20.4% at matched root and leaf addresses. The new code retains the original distant prefetch addresses and order, so their removal alone cannot explain the slowdown. Stock complete calls also slow 11.5% at 0x2e80. The equal-weight placement diagnostic finds a small entry regression and an inconclusive stock entry change. The published compiler stays at 5123c09415. The holdout stayed frozen.

Compared compiler 5123c09415 with e8d4f0f80d against the same strict Clang 23.1.4 C workers on Apple M3. Each case and timing boundary uses 48 paired comparisons. All 30 optimization cases matched the reference from both source and decoded artifacts. All 631 focused native tests and 1,428 linked outputs, exact error-origin, and recovery checks passed.

The fixed-row loop loads the next group's first two raw key words after it consumes the current prefix. It carries the keys to the next iteration. The next group performs the same validation before indirect reads. Both shapes bound the next raw load by the actual final group, and retain the original ordered products and additions and the same private publication. The trace compares the complete sequence of distant prefetch addresses and requires them all to match.

## Reached work by input size

| Size | Issued instructions | Branches | Prefetch hints | Raw prefix words loaded in the prior group | Instructions from prefix load to gather, median | Repeated stack operands |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 11,066 → 11,323 | 1,177 → 1,301 | 480 → 480 | 488 | 8 → 85 | 0 → 0 |
| stock | 24,544 → 25,047 | 2,504 → 2,752 | 972 → 972 | 984 | 8.5 → 85 | 0 → 0 |

The instruction trace checks the exact loads, gathers, arithmetic and output stores. It records the instruction distance between each actual prefix key load and the first gather using that key. Both measured revisions access the same rows and terms. Instruction distance counts operations along the verified path.

## ELLPACK matched ratios

| Size | Boundary | Primary Mech/C and speedup interval | Fixed 0x2e00 | Fixed 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| stock | Complete call | 1.931× → 1.888×, +2.3% (-3.1% to +12.0%) | 2.043× → 1.956×, +4.4% (0.0% to +27.7%) | 1.681× → 1.899×, -11.5% (-18.5% to -4.3%) |
| stock | Compiled entry | 1.870× → 1.960×, -4.6% (-10.5% to +2.2%) | 2.082× → 1.919×, +8.5% (+1.0% to +39.8%) | 1.633× → 2.051×, -20.4% (-23.9% to -13.4%) |
| small | Complete call | 1.726× → 1.726×, 0.0% (-5.2% to +6.4%) | 1.785× → 1.871×, -4.6% (-13.2% to +6.4%) | 1.823× → 1.868×, -2.4% (-13.5% to +3.3%) |
| small | Compiled entry | 1.714× → 1.892×, -9.4% (-17.8% to +0.9%) | 1.800× → 1.816×, -0.9% (-10.0% to +8.5%) | 1.750× → 1.910×, -8.4% (-12.5% to +1.0%) |

Matched worker roots agree at all 12 placements. Leaf starts agree in 12/12. All linked numerical words match each revision's object. 28 optimization workers are byte-identical. The sample audit covers 2,880 primary and 384 alternate triplets. Large ELLPACK retains the previous single-row compiler object.

## All 30 optimization cases

Complete call geometric mean 1.141× → 1.142× (-0.1%). Upper 95% bound below 1× in 8/30 → 8/30.
Compiled entry geometric mean 1.167× → 1.171× (-0.4%). Upper 95% bound below 1× in 7/30 → 7/30.
Both boundaries 7/30 → 7/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.052× → 2.084× | -1.5% | 2.385× → 2.368× | +0.7% |
| SpMV CRS, stock | 1.703× → 2.000× | -14.9% | 1.260× → 1.221× | +3.2% |
| SpMV ELLPACK, stock | 1.931× → 1.888× | +2.3% | 1.870× → 1.960× | -4.6% |
| SpMV ELLPACK, small | 1.726× → 1.726× | 0.0% | 1.714× → 1.892× | -9.4% |
| MD Grid, small | 1.602× → 1.630× | -1.7% | 1.389× → 1.426× | -2.6% |
| MD KNN, small | 1.471× → 1.521× | -3.3% | 1.254× → 1.278× | -1.9% |
| SpMV CRS, small | 1.727× → 1.515× | +14.0% | 1.518× → 1.592× | -4.6% |
| Radix Sort, small | 1.487× → 1.485× | +0.1% | 1.482× → 1.459× | +1.6% |
| SpMV ELLPACK, large | 1.621× → 1.450× | +11.7% | 1.399× → 1.339× | +4.4% |
| Radix Sort, large | 1.285× → 1.312× | -2.0% | 1.327× → 1.323× | +0.3% |
| Stencil 3D, large | 1.329× → 1.311× | +1.3% | 1.301× → 1.318× | -1.4% |
| Needleman–Wunsch, small | 1.299× → 1.309× | -0.7% | 1.337× → 1.340× | -0.2% |
| Stencil 2D, large | 1.312× → 1.280× | +2.5% | 1.506× → 1.506× | 0.0% |
| MD Grid, stock | 1.276× → 1.208× | +5.7% | 1.185× → 1.209× | -2.0% |
| Radix Sort, stock | 1.179× → 1.180× | -0.1% | 1.243× → 1.234× | +0.7% |
| Merge Sort, small | 1.147× → 1.156× | -0.8% | 1.082× → 1.079× | +0.3% |
| SpMV CRS, large | 1.090× → 1.128× | -3.4% | 1.594× → 1.420× | +12.3% |
| MD Grid, large | 1.041× → 1.097× | -5.1% | 1.070× → 1.040× | +2.9% |
| Backprop, small | 1.040× → 1.046× | -0.5% | 1.033× → 1.035× | -0.2% |
| Stencil 2D, small | 1.075× → 1.038× | +3.6% | 2.053× → 2.263× | -9.3% |
| Backprop, stock | 1.016× → 1.013× | +0.3% | 1.011× → 1.015× | -0.4% |
| Backprop, large | 1.012× → 1.011× | +0.1% | 1.012× → 1.013× | -0.1% |
| Stencil 3D, small | 0.844× → 0.891× ✓ | -5.2% | 1.189× → 1.189× | 0.0% |
| MD KNN, stock | 0.883× → 0.874× ✓ | +1.1% | 0.934× → 0.931× ✓ | +0.3% |
| MD KNN, large | 0.820× → 0.830× ✓ | -1.2% | 0.721× → 0.716× ✓ | +0.7% |
| Merge Sort, stock | 0.832× → 0.827× ✓ | +0.6% | 0.822× → 0.821× ✓ | +0.1% |
| Merge Sort, large | 0.777× → 0.779× ✓ | -0.3% | 0.773× → 0.773× ✓ | +0.1% |
| Stencil 3D, stock | 0.731× → 0.740× ✓ | -1.3% | 0.673× → 0.685× ✓ | -1.7% |
| Needleman–Wunsch, stock | 0.549× → 0.549× ✓ | 0.0% | 0.595× → 0.596× ✓ | -0.2% |
| Needleman–Wunsch, large | 0.443× → 0.444× ✓ | -0.2% | 0.462× → 0.457× ✓ | +1.0% |

## Diagnostic across measured placements

Each of the three placements has equal weight. The calculation resamples the 48 matched blocks within each placement. Absolute ratios and parity counts come from the primary schedule.

| Size | Complete-call speedup and 95% interval | Compiled-entry speedup and 95% interval |
| --- | ---: | ---: |
| small | -2.4% (-7.7% to +2.3%) | -6.3% (-10.4% to -0.7%) |
| stock | -1.9% (-5.2% to +5.9%) | -6.3% (-9.2% to +1.8%) |
