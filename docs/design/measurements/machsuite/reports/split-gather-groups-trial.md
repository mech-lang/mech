# MachSuite split-check independent gather experiment

The matched comparison uses `7a97401cda` and `650b59e782` against strict Clang 23.1.4 C on Apple M3.

Removing the accumulator spill and all continuing stack accesses did not produce a confirmed primary gain. Both alternate placements supported large entry gains, while stock entry remained above parity in the primary comparison. The next candidate retains the measured wide schedule only for larger declared working sets.

The 30 optimization cases used all 48 scheduled matched blocks. The three MD KNN executables changed. All 628 release tests, 6,900 independent ordered-fold checks, and 336 linked checks passed. Holdout stayed frozen.

| Optimization set | Previous Mech/C | Trial Mech/C | Speedup | Upper bound below 1× |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.202× | 1.195× | +0.6% | 8/30 |
| Compiled entry | 1.272× | 1.274× | -0.2% | 6/30 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.059× → 2.210× | -6.8% | 2.889× → 2.848× | +1.4% |
| Stencil 2D, stock | 1.892× → 1.940× | -2.5% | 2.425× → 2.392× | +1.4% |
| MD Grid, small | 1.644× → 1.863× | -11.8% | 1.867× → 1.757× | +6.3% |
| SpMV CRS, stock | 2.067× → 1.756× | +17.7% | 1.238× → 1.229× | +0.8% |
| SpMV ELLPACK, small | 1.611× → 1.653× | -2.5% | 1.689× → 1.758× | -3.9% |
| SpMV CRS, small | 1.666× → 1.605× | +3.8% | 1.428× → 1.553× | -8.0% |
| Needleman–Wunsch, small | 1.536× → 1.569× | -2.1% | 1.731× → 1.747× | -0.9% |
| Radix Sort, small | 1.483× → 1.488× | -0.3% | 1.460× → 1.446× | +0.9% |
| MD KNN, small | 1.351× → 1.400× | -3.4% | 1.226× → 1.218× | +0.6% |
| MD Grid, large | 1.340× → 1.398× | -4.1% | 1.397× → 1.394× | +0.2% |
| MD Grid, stock | 1.455× → 1.355× | +7.4% | 1.455× → 1.253× | +16.1% |
| Stencil 3D, large | 1.324× → 1.319× | +0.4% | 1.298× → 1.313× | -1.1% |
| Stencil 2D, large | 1.309× → 1.312× | -0.3% | 1.541× → 1.541× | 0.0% |
| Radix Sort, large | 1.311× → 1.295× | +1.2% | 1.319× → 1.316× | +0.2% |
| SpMV ELLPACK, large | 1.317× → 1.285× | +2.5% | 1.419× → 1.455× | -2.5% |
| Radix Sort, stock | 1.176× → 1.181× | -0.4% | 1.224× → 1.217× | +0.6% |
| Merge Sort, small | 1.154× → 1.154× | 0.0% | 1.065× → 1.092× | -2.4% |
| Backprop, small | 1.137× → 1.123× | +1.2% | 1.220× → 1.313× | -7.1% |
| Stencil 2D, small | 1.122× → 1.075× | +4.4% | 2.265× → 2.370× | -4.4% |
| Backprop, large | 1.202× → 1.052× | +14.2% | 1.046× → 1.045× | +0.1% |
| Backprop, stock | 1.051× → 1.050× | +0.1% | 1.053× → 1.057× | -0.4% |
| SpMV CRS, large | 1.084× → 1.042× | +4.0% | 1.389× → 1.354× | +2.6% |
| MD KNN, stock | 0.893× → 0.919× ✓ | -2.9% | 0.974× → 1.006× | -3.1% |
| Stencil 3D, small | 0.888× → 0.888× ✓ | 0.0% | 1.141× → 1.116× | +2.3% |
| Merge Sort, stock | 0.834× → 0.831× ✓ | +0.4% | 0.808× → 0.817× ✓ | -1.1% |
| MD KNN, large | 0.803× → 0.794× ✓ | +1.1% | 0.798× → 0.801× ✓ | -0.4% |
| Needleman–Wunsch, stock | 0.785× → 0.793× ✓ | -1.0% | 0.881× → 0.882× ✓ | -0.2% |
| Merge Sort, large | 0.780× → 0.773× ✓ | +0.9% | 0.771× → 0.770× ✓ | 0.0% |
| Stencil 3D, stock | 0.734× → 0.724× ✓ | +1.3% | 0.696× → 0.698× ✓ | -0.2% |
| Needleman–Wunsch, large | 0.693× → 0.696× ✓ | -0.4% | 0.801× → 0.801× ✓ | 0.0% |

## Reached gather loop

Each SIMD lane retains its ordered sum for an independent row. The wider loop checks two batches of four keys and feeds four terms per row in order. The previous loop processed two terms per row. Numeric and publication behavior stays exact, including replay from the first row of a pair on any missed key check.

| Size | Instructions per eight interactions | Stack accesses | Loop backedges |
| --- | ---: | ---: | ---: |
| Small | 152 → 142 | 6 → 0 | 2 → 1 |
| Stock | 152 → 142 | 6 → 0 | 2 → 1 |
| Large | 152 → 142 | 6 → 0 | 2 → 1 |

The emitted group retains the same ordered arithmetic, index validation, key reads, and output stores. The counts exclude row setup and the cold retry. Loop bytes were checked in both measured executables.

## Fixed placement diagnostics

Each measurement uses the same 48 matched blocks at its chosen addresses. The two alternate placements identify sensitivity apart from the primary links.

| Size | Boundary | Primary speedup and 95% interval | 0x2e00 | 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | -3.4% (-7.4% to +4.1%) | +1.0% (-3.5% to +8.5%) | +0.5% (-5.8% to +6.2%) |
| Small | Compiled entry | +0.6% (-7.8% to +8.3%) | +2.5% (-2.5% to +8.2%) | -4.1% (-7.1% to +2.4%) |
| Stock | Complete call | -2.9% (-7.1% to +0.5%) | -1.3% (-4.4% to +2.4%) | -2.4% (-6.6% to +1.6%) |
| Stock | Compiled entry | -3.1% (-5.8% to +1.8%) | +1.5% (-2.3% to +4.2%) | +1.8% (-3.2% to +5.2%) |
| Large | Complete call | +1.1% (-1.2% to +4.2%) | +7.0% (+2.7% to +13.8%) | -1.1% (-5.1% to +0.9%) |
| Large | Compiled entry | -0.4% (-3.3% to +4.0%) | +8.0% (+6.4% to +11.3%) | +6.4% (+4.6% to +12.8%) |
