# MachSuite wider independent gather experiment

The matched comparison uses `7a97401cda` and `d0dfcb7476` against strict Clang 23.1.4 C on Apple M3.

Large compiled entry improved at all three placements and cleared its paired interval at the primary placement. Stock entry lost primary parity and large complete calls slowed in the primary comparison. The measured trial is archived while a split validation schedule tests recovery.

The 30 optimization cases used all 48 scheduled matched blocks. The three MD KNN executables changed. All 628 release tests, 6,900 independent ordered-fold checks, and 336 linked checks passed. Holdout stayed frozen.

| Optimization set | Previous Mech/C | Trial Mech/C | Speedup | Upper bound below 1× |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.191× | 1.207× | -1.3% | 8/30 |
| Compiled entry | 1.270× | 1.273× | -0.2% | 6/30 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.246× → 2.334× | -3.7% | 2.931× → 3.030× | -3.3% |
| Stencil 2D, stock | 1.916× → 1.916× | 0.0% | 2.402× → 2.451× | -2.0% |
| SpMV CRS, stock | 1.721× → 1.793× | -4.0% | 1.250× → 1.222× | +2.3% |
| MD Grid, small | 1.714× → 1.648× | +4.0% | 1.785× → 1.811× | -1.4% |
| SpMV ELLPACK, small | 1.607× → 1.607× | 0.0% | 1.555× → 1.651× | -5.8% |
| SpMV CRS, small | 1.543× → 1.586× | -2.7% | 1.450× → 1.500× | -3.3% |
| Needleman–Wunsch, small | 1.544× → 1.528× | +1.1% | 1.728× → 1.752× | -1.4% |
| Radix Sort, small | 1.483× → 1.465× | +1.2% | 1.460× → 1.469× | -0.6% |
| MD KNN, small | 1.359× → 1.462× | -7.1% | 1.273× → 1.258× | +1.2% |
| MD Grid, stock | 1.308× → 1.454× | -10.1% | 1.398× → 1.269× | +10.2% |
| MD Grid, large | 1.405× → 1.363× | +3.1% | 1.336× → 1.408× | -5.1% |
| Backprop, large | 1.213× → 1.353× | -10.4% | 1.045× → 1.046× | -0.1% |
| Stencil 2D, large | 1.314× → 1.326× | -0.9% | 1.549× → 1.543× | +0.4% |
| Stencil 3D, large | 1.330× → 1.321× | +0.6% | 1.308× → 1.315× | -0.6% |
| SpMV ELLPACK, large | 1.316× → 1.316× | 0.0% | 1.359× → 1.382× | -1.6% |
| Radix Sort, large | 1.296× → 1.313× | -1.3% | 1.328× → 1.331× | -0.2% |
| Radix Sort, stock | 1.192× → 1.188× | +0.3% | 1.224× → 1.213× | +0.9% |
| Merge Sort, small | 1.131× → 1.137× | -0.5% | 1.071× → 1.100× | -2.7% |
| Backprop, small | 1.140× → 1.118× | +1.9% | 1.306× → 1.245× | +4.8% |
| SpMV CRS, large | 1.077× → 1.104× | -2.5% | 1.411× → 1.452× | -2.8% |
| Backprop, stock | 1.050× → 1.050× | 0.0% | 1.066× → 1.061× | +0.4% |
| Stencil 2D, small | 1.064× → 1.036× | +2.6% | 2.274× → 2.200× | +3.4% |
| Stencil 3D, small | 0.817× → 0.887× ✓ | -8.0% | 1.205× → 1.154× | +4.4% |
| MD KNN, stock | 0.894× → 0.887× ✓ | +0.8% | 0.974× → 1.023× | -4.8% |
| MD KNN, large | 0.807× → 0.841× ✓ | -4.0% | 0.788× → 0.745× ✓ | +5.8% |
| Merge Sort, stock | 0.830× → 0.832× ✓ | -0.2% | 0.807× → 0.817× ✓ | -1.3% |
| Needleman–Wunsch, stock | 0.799× → 0.794× ✓ | +0.6% | 0.880× → 0.899× ✓ | -2.1% |
| Merge Sort, large | 0.778× → 0.778× ✓ | -0.1% | 0.771× → 0.772× ✓ | -0.2% |
| Stencil 3D, stock | 0.753× → 0.742× ✓ | +1.5% | 0.688× → 0.688× ✓ | 0.0% |
| Needleman–Wunsch, large | 0.693× → 0.695× ✓ | -0.2% | 0.793× → 0.786× ✓ | +1.0% |

## Reached gather loop

Each SIMD lane retains its ordered sum for an independent row. The wider loop checks all eight keys in one group and feeds four terms per row in order. The previous loop processed two terms per row. Numeric and publication behavior stays exact, including replay from the first row of a pair on any missed key check.

| Size | Instructions per eight interactions | Stack accesses | Key-check branches |
| --- | ---: | ---: | ---: |
| Small | 152 → 146 | 6 → 5 | 2 → 1 |
| Stock | 152 → 146 | 6 → 5 | 2 → 1 |
| Large | 152 → 146 | 6 → 5 | 2 → 1 |

The emitted group retains the same ordered arithmetic, index validation, key reads, and output stores. The counts exclude row setup and the cold retry. Loop bytes were checked in both measured executables.

## Fixed placement diagnostics

Each measurement uses the same 48 matched blocks at its chosen addresses. The two alternate placements identify sensitivity apart from the primary links.

| Size | Boundary | Primary speedup and 95% interval | 0x2e00 | 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | -7.1% (-10.6% to +0.5%) | -23.0% (-30.9% to +2.7%) | +1.4% (-25.5% to +28.3%) |
| Small | Compiled entry | +1.2% (-5.7% to +6.4%) | +1.5% (-23.8% to +28.8%) | +2.8% (-21.1% to +25.8%) |
| Stock | Complete call | +0.8% (-2.8% to +5.2%) | -5.9% (-9.8% to -0.3%) | +1.3% (-2.7% to +5.5%) |
| Stock | Compiled entry | -4.8% (-8.5% to -0.6%) | -0.9% (-5.1% to +1.2%) | +1.2% (-2.6% to +4.0%) |
| Large | Complete call | -4.0% (-7.8% to -0.9%) | +2.9% (-0.7% to +9.6%) | +0.7% (-1.7% to +8.9%) |
| Large | Compiled entry | +5.8% (+3.1% to +9.3%) | +1.5% (-1.9% to +4.6%) | +2.3% (-0.1% to +8.6%) |
