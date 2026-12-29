# Reuse of retired numeric owner records at c03fd7b20f

Selected on the stock and large Backprop parity crossings and preservation of every previous primary threshold. Stock ELLPACK complete calls lose in the uninstrumented comparison with its leaf matched. The separate instrumented timing split is inconclusive. Holdout qualification followed frozen selection.

Paired with fresh e60213bc77 and strict Clang 23.1.4 C on Apple M3. There are 48 matched blocks per boundary for every case, and each original and decoded artifact matches the frozen C output. All 631 focused checks and all linked Backprop publication and recovery comparisons pass.
The parallel suite had one retained-map resource-limit assertion fail. It passed twice in isolation on the same test binary, and the full serial rerun passed before timing.

The invocation cache retains a boxed descriptor with its exact-size retired payload. Any later owner still initializes and registers a complete fresh logical record. Descriptors borrowed from the caller remain in their original storage. A cache miss uses the original allocation path. The eight-entry payload and size limits stay in force.

| Backprop | Logical requests | Fresh individual payload allocations | Fresh boxed descriptors | Reused boxed descriptors |
| --- | ---: | ---: | ---: | ---: |
| small | 820 | 9 | 171 → 15 | 156 |
| stock | 3,260 | 9 | 690 → 46 | 644 |
| large | 6,520 | 9 | 1,383 → 86 | 1,297 |

| Backprop | Boundary | Primary Mech/C and speedup | Same entry 0x2e00 | Same entry 0x2e80 | Same numerical leaf |
| --- | --- | --- | --- | --- | --- |
| small | Complete call | 1.038× → 1.033×, +0.5% (0.0% to +0.9%) | 1.038× → 1.023×, +1.4% (-0.5% to +2.7%) | 1.024× → 1.029×, -0.4% (-1.3% to +1.0%) | 1.033× → 1.028×, +0.5% (-0.1% to +0.9%) |
| stock | Complete call | 1.003× → 0.995×, +0.8% (+0.6% to +1.0%) | 1.003× → 0.996×, +0.7% (+0.4% to +1.0%) | 1.003× → 0.997×, +0.6% (+0.3% to +1.0%) | 1.003× → 0.995×, +0.8% (+0.5% to +1.0%) |
| large | Complete call | 1.001× → 0.994×, +0.7% (+0.5% to +0.8%) | 1.000× → 0.992×, +0.8% (+0.7% to +1.1%) | 1.000× → 0.994×, +0.6% (+0.4% to +0.8%) | 1.001× → 0.992×, +0.9% (+0.7% to +1.1%) |
| small | Compiled entry | 1.031× → 1.024×, +0.7% (+0.4% to +2.1%) | 1.022× → 1.022×, 0.0% (-1.1% to +1.3%) | 1.025× → 1.020×, +0.4% (-0.8% to +1.7%) | 1.030× → 1.022×, +0.8% (+0.5% to +1.1%) |
| stock | Compiled entry | 1.001× → 0.994×, +0.8% (+0.4% to +1.1%) | 1.001× → 0.993×, +0.8% (+0.5% to +1.1%) | 1.001× → 0.995×, +0.6% (+0.4% to +1.0%) | 1.002× → 0.994×, +0.8% (+0.6% to +1.0%) |
| large | Compiled entry | 0.999× → 0.991×, +0.8% (+0.7% to +1.0%) | 0.999× → 0.992×, +0.7% (+0.6% to +0.9%) | 0.999× → 0.994×, +0.5% (+0.3% to +0.7%) | 0.998× → 0.990×, +0.8% (+0.6% to +1.0%) |

## Equal weight across matched placements

| Case and boundary | Speedup and 95% interval |
| --- | --- |
| small complete | +0.5% (-0.2% to +1.1%) |
| small entry | +0.4% (-0.2% to +1.1%) |
| stock complete | +0.7% (+0.6% to +0.9%) |
| stock entry | +0.7% (+0.6% to +0.9%) |
| large complete | +0.7% (+0.6% to +0.8%) |
| large entry | +0.7% (+0.6% to +0.8%) |

## Other measured changes

| Case | Boundary | Fixed root 0x2e00 | Fixed root 0x2e80 |
| --- | --- | --- | --- |
| ellpack/stock | Complete call | 2.758× → 2.791×, -1.2% (-18.2% to +23.4%) | 1.926× → 2.147×, -10.3% (-20.3% to -1.7%) |
| ellpack/stock | Compiled entry | 1.528× → 1.750×, -12.7% (-18.3% to -6.7%) | 2.672× → 1.832×, +45.9% (+14.5% to +55.2%) |
| md-grid/stock | Complete call | 1.139× → 1.257×, -9.4% (-15.5% to +4.7%) | 1.270× → 1.260×, +0.8% (-6.5% to +14.6%) |
| md-grid/stock | Compiled entry | 1.261× → 1.199×, +5.2% (-11.0% to +21.8%) | 1.196× → 1.040×, +15.0% (-10.5% to +19.4%) |
| md/stock | Complete call | 0.817× → 0.795×, +2.7% (-1.2% to +7.7%) | 0.866× → 0.804×, +7.7% (+1.8% to +12.3%) |
| md/stock | Compiled entry | 0.841× → 0.839×, +0.3% (-2.0% to +3.0%) | 0.845× → 0.825×, +2.4% (-0.7% to +4.9%) |
| nw/small | Complete call | 1.150× → 1.400×, -17.9% (-21.9% to -13.5%) | 1.397× → 1.402×, -0.3% (-5.6% to +4.4%) |
| nw/small | Compiled entry | 1.383× → 1.378×, +0.4% (-3.6% to +5.2%) | 1.365× → 1.398×, -2.4% (-4.5% to +1.8%) |
| spmv/stock | Complete call | 1.793× → 1.827×, -1.8% (-13.5% to +11.3%) | 2.085× → 1.765×, +18.1% (+2.1% to +44.0%) |
| spmv/stock | Compiled entry | 1.645× → 1.766×, -6.9% (-21.4% to -1.1%) | 1.682× → 2.182×, -22.9% (-36.7% to -13.0%) |

Matched internal function placement on two byte-identical numerical Objects.

| Case and boundary | Mech/C and speedup |
| --- | --- |
| entry/ellpack/stock | 1.954× → 1.482×, +31.9% (+19.1% to +58.6%) |
| entry/spmv/stock | 1.674× → 1.472×, +13.7% (+5.5% to +33.4%) |
| whole/ellpack/stock | 1.589× → 1.925×, -17.5% (-24.2% to -7.5%) |
| whole/spmv/stock | 1.693× → 1.260×, +34.4% (+20.6% to +46.6%) |

## Stock ELLPACK instrumented complete-call stages

A separate diagnostic aligns the numerical leaf and records the three stages using the same complete-call wrapper boundaries.

| Stage | Speedup and paired 95% interval |
| --- | --- |
| binding | +22.4% (-16.6% to +74.9%) |
| native | -0.4% (-7.3% to +10.7%) |
| cleanup | 0.0% (-25.0% to +16.8%) |
| total | +1.5% (-4.4% to +12.2%) |

## Optimization set

Complete call geometric mean 1.124× → 1.136× (-1.1%). Upper 95% bound below 1× in 8/30 → 10/30.
Compiled entry geometric mean 1.178× → 1.177× (+0.1%). Upper 95% bound below 1× in 8/30 → 9/30.
Both boundaries 7/30 → 9/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.013× → 2.044× | -1.5% | 2.442× → 2.418× | +1.0% |
| SpMV ELLPACK, stock | 1.602× → 1.832× | -12.6% | 1.904× → 1.471× | +29.4% |
| SpMV CRS, stock | 1.574× → 1.791× | -12.1% | 1.865× → 1.731× | +7.8% |
| SpMV CRS, small | 1.681× → 1.788× | -6.0% | 1.648× → 1.611× | +2.3% |
| SpMV ELLPACK, small | 1.676× → 1.744× | -3.9% | 1.828× → 1.759× | +3.9% |
| Radix Sort, small | 1.499× → 1.522× | -1.5% | 1.471× → 1.438× | +2.3% |
| MD Grid, small | 1.547× → 1.472× | +5.1% | 1.641× → 1.395× | +17.6% |
| MD KNN, small | 1.472× → 1.465× | +0.5% | 1.207× → 1.254× | -3.7% |
| SpMV ELLPACK, large | 1.456× → 1.338× | +8.8% | 1.207× → 1.207× | 0.0% |
| Stencil 2D, large | 1.318× → 1.318× | 0.0% | 1.524× → 1.522× | +0.1% |
| SpMV CRS, large | 1.353× → 1.280× | +5.7% | 1.136× → 1.361× | -16.5% |
| Radix Sort, large | 1.290× → 1.279× | +0.8% | 1.314× → 1.317× | -0.2% |
| Stencil 3D, large | 1.267× → 1.276× | -0.7% | 1.245× → 1.251× | -0.5% |
| MD Grid, stock | 1.162× → 1.215× | -4.4% | 1.049× → 1.281× | -18.1% |
| Radix Sort, stock | 1.183× → 1.192× | -0.7% | 1.209× → 1.213× | -0.3% |
| Merge Sort, small | 1.172× → 1.166× | +0.5% | 1.086× → 1.056× | +2.8% |
| Needleman–Wunsch, small | 1.118× → 1.129× | -1.0% | 1.305× → 1.713× | -23.8% |
| Stencil 2D, small | 1.055× → 1.111× | -5.0% | 2.678× → 2.530× | +5.8% |
| MD Grid, large | 1.100× → 1.098× | +0.2% | 1.076× → 1.081× | -0.5% |
| Backprop, small | 1.038× → 1.033× | +0.5% | 1.031× → 1.024× | +0.7% |
| Backprop, stock | 1.003× → 0.995× ✓ | +0.8% | 1.001× → 0.994× ✓ | +0.8% |
| Backprop, large | 1.001× → 0.994× ✓ | +0.7% | 0.999× → 0.991× ✓ | +0.8% |
| MD KNN, stock | 0.845× → 0.932× ✓ | -9.4% | 0.873× → 0.839× ✓ | +4.1% |
| MD KNN, large | 0.850× → 0.864× ✓ | -1.7% | 0.824× → 0.792× ✓ | +4.0% |
| Merge Sort, stock | 0.842× → 0.833× ✓ | +1.0% | 0.820× → 0.814× ✓ | +0.8% |
| Stencil 3D, small | 0.858× → 0.821× ✓ | +4.5% | 1.158× → 1.197× | -3.2% |
| Merge Sort, large | 0.781× → 0.784× ✓ | -0.3% | 0.774× → 0.776× ✓ | -0.2% |
| Stencil 3D, stock | 0.748× → 0.718× ✓ | +4.2% | 0.681× → 0.685× ✓ | -0.5% |
| Needleman–Wunsch, stock | 0.549× → 0.554× ✓ | -1.0% | 0.595× → 0.598× ✓ | -0.6% |
| Needleman–Wunsch, large | 0.443× → 0.443× ✓ | -0.1% | 0.458× → 0.458× ✓ | 0.0% |

## Frozen holdout

Complete call geometric mean 3.170× → 3.173× (-0.1%). Upper 95% bound below 1× in 1/9 → 1/9.
Compiled entry geometric mean 3.129× → 3.067× (+2.0%). Upper 95% bound below 1× in 1/9 → 1/9.
Both boundaries 1/9 → 1/9.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.360× → 9.165× | +2.1% | 9.278× → 9.137× | +1.5% |
| AES | 7.929× → 8.406× | -5.7% | 9.256× → 9.168× | +1.0% |
| Viterbi | 8.159× → 8.170× | -0.1% | 8.127× → 8.134× | -0.1% |
| FFT Transpose | 6.375× → 6.417× | -0.7% | 6.211× → 6.328× | -1.9% |
| BFS Queue | 2.813× → 2.898× | -2.9% | 2.860× → 2.664× | +7.4% |
| BFS Bulk | 2.704× → 2.616× | +3.4% | 2.304× → 2.219× | +3.8% |
| GEMM Blocked | 2.351× → 2.274× | +3.4% | 2.195× → 2.082× | +5.4% |
| KMP | 1.724× → 1.714× | +0.5% | 1.692× → 1.693× | -0.1% |
| GEMM Cubic | 0.271× → 0.273× ✓ | -0.6% | 0.271× → 0.267× ✓ | +1.3% |
