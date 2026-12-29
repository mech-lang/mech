# Carrying raw ELLPACK keys across rows

Selected for the replicated large ELLPACK compiled-entry gain before holdout. The main complete-call interval includes zero. Alternate complete calls move in both directions, including a supported loss at 0x2e80. This revision keeps the earlier small and stock compiler objects byte-identical after the broader trial exposed a stock regression.

Compared compiler 0612dbb189 with 5123c09415 against the same strict Clang 23.1.4 C workers on Apple M3. Each case and timing boundary uses 48 paired comparisons. All 30 optimization cases matched the reference from both source and decoded artifacts. All 631 focused native tests and 1,428 linked outputs, exact error-origin, and recovery checks passed.

The fixed-row loop loads the next group's first two raw key words after it consumes the current prefix. It carries the keys to the next iteration. The next group performs the same validation before indirect reads. Both shapes bound the next raw load by the actual final group, and retain the original ordered products and additions and the same private publication. The issued loads replace the older prefetch hints.

## Reached work by input size

| Size | Issued instructions | Prefetch hints | Raw prefix words loaded in the prior group | Median instructions from prefix load to gather |
| --- | ---: | ---: | ---: | ---: |
| large | 59,537 → 57,578 | 1,962 → 0 | 1,974 | 4.5 → 45 |

The instruction trace checks the exact loads, gathers, arithmetic and output stores. It records the instruction distance between each actual prefix key load and the first gather using that key. Both measured revisions access the same rows and terms. Every stack access is in the prologue or epilogue. The earlier preflight loaded the following keys before using the current keys. That live-range overlap issued more instructions at all sizes and the earlier version remained untimed.

## ELLPACK matched ratios

| Size | Boundary | Primary Mech/C and speedup interval | Fixed 0x2e00 | Fixed 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| large | Complete call | 1.396× → 1.391×, +0.4% (-5.8% to +8.1%) | 1.613× → 1.372×, +17.6% (+7.0% to +28.4%) | 1.489× → 1.648×, -9.7% (-23.4% to -0.4%) |
| large | Compiled entry | 1.407× → 1.174×, +19.9% (+10.8% to +34.4%) | 1.485× → 1.353×, +9.7% (+1.7% to +22.9%) | 1.874× → 1.392×, +34.6% (+17.2% to +51.6%) |

Matched worker roots agree at all 6 placements. Leaf starts agree in 6/6. All linked numerical words match each revision's object. 29 optimization workers are byte-identical. The sample audit covers 2,880 primary and 192 alternate triplets. The single-row streamed integer schedule uses the existing Apple Silicon data working-set rule.  Small and stock ELLPACK retain their previous two-row compiler objects.

## All 30 optimization cases

Complete call geometric mean 1.143× → 1.155× (-1.1%). Upper 95% bound below 1× in 8/30 → 8/30.
Compiled entry geometric mean 1.169× → 1.161× (+0.7%). Upper 95% bound below 1× in 7/30 → 7/30.
Both boundaries 7/30 → 7/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.066× → 2.735× | -24.5% | 1.560× → 1.510× | +3.3% |
| Stencil 2D, stock | 1.963× → 1.938× | +1.3% | 2.442× → 2.417× | +1.0% |
| SpMV CRS, stock | 1.938× → 1.913× | +1.3% | 1.265× → 1.275× | -0.8% |
| SpMV ELLPACK, small | 1.629× → 1.843× | -11.6% | 1.786× → 1.822× | -2.0% |
| SpMV CRS, small | 1.677× → 1.693× | -1.0% | 1.593× → 1.574× | +1.2% |
| MD Grid, small | 1.609× → 1.645× | -2.2% | 1.517× → 1.508× | +0.6% |
| Radix Sort, small | 1.481× → 1.484× | -0.2% | 1.431× → 1.467× | -2.5% |
| MD KNN, small | 1.493× → 1.479× | +1.0% | 1.274× → 1.203× | +5.8% |
| SpMV ELLPACK, large | 1.396× → 1.391× | +0.4% | 1.407× → 1.174× | +19.9% |
| Stencil 2D, large | 1.316× → 1.330× | -1.0% | 1.511× → 1.500× | +0.7% |
| Stencil 3D, large | 1.326× → 1.324× | +0.1% | 1.299× → 1.298× | +0.1% |
| Needleman–Wunsch, small | 1.294× → 1.321× | -2.0% | 1.376× → 1.383× | -0.5% |
| Radix Sort, large | 1.286× → 1.311× | -2.0% | 1.319× → 1.323× | -0.3% |
| Radix Sort, stock | 1.175× → 1.168× | +0.6% | 1.212× → 1.232× | -1.6% |
| MD Grid, stock | 1.286× → 1.164× | +10.5% | 1.225× → 1.244× | -1.6% |
| SpMV CRS, large | 1.121× → 1.155× | -2.9% | 1.451× → 1.472× | -1.4% |
| Merge Sort, small | 1.165× → 1.153× | +1.0% | 1.082× → 1.085× | -0.3% |
| MD Grid, large | 1.092× → 1.097× | -0.5% | 1.083× → 1.051× | +3.0% |
| Backprop, small | 1.041× → 1.044× | -0.3% | 1.042× → 1.034× | +0.8% |
| Backprop, stock | 1.015× → 1.016× | -0.1% | 1.014× → 1.017× | -0.3% |
| Backprop, large | 1.012× → 1.013× | -0.1% | 1.011× → 1.009× | +0.2% |
| Stencil 2D, small | 1.009× → 1.000× | +0.9% | 2.277× → 2.250× | +1.2% |
| MD KNN, stock | 0.928× → 0.906× ✓ | +2.4% | 0.945× → 0.951× ✓ | -0.6% |
| Stencil 3D, small | 0.846× → 0.854× ✓ | -0.9% | 1.163× → 1.189× | -2.2% |
| Merge Sort, stock | 0.831× → 0.831× ✓ | +0.1% | 0.828× → 0.821× ✓ | +0.8% |
| MD KNN, large | 0.837× → 0.826× ✓ | +1.3% | 0.717× → 0.724× ✓ | -1.0% |
| Merge Sort, large | 0.780× → 0.778× ✓ | +0.3% | 0.773× → 0.772× ✓ | +0.2% |
| Stencil 3D, stock | 0.742× → 0.740× ✓ | +0.2% | 0.674× → 0.676× ✓ | -0.2% |
| Needleman–Wunsch, stock | 0.540× → 0.538× ✓ | +0.2% | 0.614× → 0.607× ✓ | +1.2% |
| Needleman–Wunsch, large | 0.443× → 0.443× ✓ | 0.0% | 0.448× → 0.450× ✓ | -0.4% |

## Large ELLPACK profiles

The profiler links the same numerical words as the timed workers. The most-sampled instruction is still part of the raw suffix OR. The proportions describe sampled positions.

| Sampling period | Previous OR instruction share | Current OR instruction share |
| --- | ---: | ---: |
| 173 | 22.8% | 15.8% |
| 277 | 22.6% | 15.4% |

## Frozen holdout

Complete call geometric mean 3.182× → 3.195× (-0.4%). Upper 95% bound below 1× in 1/9 → 1/9.
Compiled entry geometric mean 3.133× → 3.144× (-0.3%). Upper 95% bound below 1× in 1/9 → 1/9.
Both boundaries 1/9 → 1/9.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.346× → 9.261× | +0.9% | 9.098× → 9.171× | -0.8% |
| AES | 8.596× → 8.681× | -1.0% | 9.266× → 9.166× | +1.1% |
| Viterbi | 8.491× → 8.474× | +0.2% | 8.482× → 8.447× | +0.4% |
| FFT Transpose | 6.619× → 6.643× | -0.4% | 6.599× → 6.556× | +0.7% |
| BFS Queue | 2.932× → 3.009× | -2.6% | 2.701× → 2.730× | -1.1% |
| GEMM Blocked | 2.386× → 2.385× | 0.0% | 2.213× → 2.237× | -1.0% |
| BFS Bulk | 2.381× → 2.350× | +1.3% | 2.230× → 2.302× | -3.1% |
| KMP | 1.694× → 1.687× | +0.4% | 1.757× → 1.745× | +0.7% |
| GEMM Cubic | 0.262× → 0.269× ✓ | -2.5% | 0.263× → 0.262× ✓ | +0.3% |
