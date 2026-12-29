# ELLPACK full-width ordered row pairs

Compared compiler commits ce6b15b845 and 2540c1a897
against strict Clang 23.1.4 C on Apple M3.

The full-width schedule improved stock and large entry at matched loop addresses. Large complete calls still slowed inside native execution. This complete patch was kept local while testing the same arithmetic with bounded prefetch restored.

All 30 original and decoded cases matched C, and only the three ELLPACK objects changed. All 628 focused tests, 190,512 direct cases, and 3,090 linked checks passed. The fast path retains the original key checks, ordered arithmetic, and final private stores. It runs every term without the zero-padding scan for paired rows. An unordered result uses the original scalar route.

| Optimization set | Previous ratio | New ratio | Speedup | Below C at upper 95% bound |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.138× | 1.155× | -1.5% | 8/30 → 8/30 |
| Compiled entry | 1.165× | 1.166× | 0.0% | 7/30 → 7/30 |

7/30 → 7/30 pass both boundaries.

## ELLPACK at matched addresses

| Size | Boundary | Placement | Previous ratio | New ratio | Speedup and 95% interval |
| --- | --- | --- | ---: | ---: | ---: |
| Small | Complete call | Primary | 1.652× | 1.536× | +7.6% (+1.8% to +18.1%) |
| Small | Complete call | 2e00 | 1.667× | 1.720× | -3.1% (-9.1% to +5.8%) |
| Small | Complete call | 2e80 | 1.783× | 1.649× | +8.2% (-3.7% to +11.9%) |
| Small | Compiled entry | Primary | 1.576× | 1.559× | +1.1% (-3.3% to +10.4%) |
| Small | Compiled entry | 2e00 | 1.934× | 1.783× | +8.4% (+1.8% to +16.8%) |
| Small | Compiled entry | 2e80 | 1.775× | 1.809× | -1.9% (-9.1% to +8.3%) |
| Stock | Complete call | Primary | 1.965× | 2.560× | -23.2% (-34.2% to -6.9%) |
| Stock | Complete call | 2e00 | 2.050× | 1.492× | +37.4% (+21.5% to +55.5%) |
| Stock | Complete call | 2e80 | 1.639× | 1.712× | -4.3% (-9.6% to +2.0%) |
| Stock | Compiled entry | Primary | 1.873× | 1.824× | +2.7% (-4.0% to +8.7%) |
| Stock | Compiled entry | 2e00 | 2.204× | 1.408× | +56.5% (+33.1% to +84.8%) |
| Stock | Compiled entry | 2e80 | 1.434× | 1.689× | -15.1% (-18.7% to -9.9%) |
| Large | Complete call | Primary | 1.342× | 1.473× | -8.9% (-14.7% to -0.8%) |
| Large | Complete call | 2e00 | 1.612× | 1.388× | +16.2% (+7.3% to +32.5%) |
| Large | Complete call | 2e80 | 1.544× | 1.711× | -9.7% (-23.1% to +2.9%) |
| Large | Compiled entry | Primary | 1.412× | 1.418× | -0.4% (-6.2% to +6.0%) |
| Large | Compiled entry | 2e00 | 1.537× | 1.315× | +16.9% (+9.2% to +28.3%) |
| Large | Compiled entry | 2e80 | 1.755× | 1.359× | +29.1% (+15.7% to +47.3%) |

## Exact loop address

| Size | Boundary | Previous ratio | New ratio | Speedup and 95% interval |
| --- | --- | ---: | ---: | ---: |
| Large | Compiled entry | 1.470× | 1.163× | +26.4% (+18.5% to +35.4%) |
| Large | Complete call | 1.315× | 1.445× | -9.0% (-28.2% to -2.8%) |
| Small | Compiled entry | 1.697× | 1.679× | +1.1% (-7.3% to +12.5%) |
| Small | Complete call | 1.818× | 1.818× | 0.0% (-8.2% to +7.9%) |
| Stock | Compiled entry | 2.051× | 1.755× | +16.9% (+8.8% to +29.6%) |
| Stock | Complete call | 2.092× | 2.001× | +4.5% (-2.1% to +6.5%) |

Separately marked complete-call phases use the same numerical words. The phase clocks change the wrapper and serve as diagnostics.
- Stock aligned loop native contribution to the previous complete call -1.1% (-7.7% to +8.9%).
- Stock aligned root native contribution to the previous complete call +19.5% (+14.9% to +25.1%).
- Large aligned loop native contribution to the previous complete call +30.4% (+9.8% to +45.6%).
- Large aligned root native contribution to the previous complete call +7.6% (-7.0% to +36.7%).

## Verified instructions

Every linked numerical instruction matches the emitted object. Public entries and leaf starts were placed at the same addresses within each comparison. The loop offsets within those leaves differ.

| Size | Row instructions | Gathers | Output stores | Leaf bytes |
| --- | ---: | ---: | ---: | ---: |
| Small | 11,032 → 14,556 | 932 → 2,464 | 124 → 124 | 1,700 → 1,400 |
| Stock | 24,513 → 28,897 | 2,322 → 4,940 | 247 → 247 | 1,328 → 992 |
| Large | 59,512 → 57,796 | 4,852 → 9,880 | 988 → 494 | 512 → 996 |

## All optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.965× → 2.560× | -23.2% | 1.873× → 1.824× | +2.7% |
| Stencil 2D, stock | 1.988× → 2.007× | -0.9% | 2.352× → 2.327× | +1.1% |
| SpMV CRS, stock | 1.843× → 1.967× | -6.3% | 1.277× → 1.229× | +3.9% |
| MD Grid, small | 1.556× → 1.707× | -8.8% | 1.432× → 1.385× | +3.4% |
| SpMV CRS, small | 1.619× → 1.589× | +1.9% | 1.474× → 1.544× | -4.5% |
| SpMV ELLPACK, small | 1.652× → 1.536× | +7.6% | 1.576× → 1.559× | +1.1% |
| MD KNN, small | 1.525× → 1.525× | 0.0% | 1.246× → 1.254× | -0.6% |
| Radix Sort, small | 1.473× → 1.477× | -0.2% | 1.434× → 1.460× | -1.8% |
| SpMV ELLPACK, large | 1.342× → 1.473× | -8.9% | 1.412× → 1.418× | -0.4% |
| Stencil 3D, large | 1.337× → 1.344× | -0.5% | 1.317× → 1.342× | -1.9% |
| Stencil 2D, large | 1.331× → 1.336× | -0.4% | 1.545× → 1.547× | -0.1% |
| Radix Sort, large | 1.283× → 1.313× | -2.2% | 1.325× → 1.328× | -0.2% |
| Needleman–Wunsch, small | 1.285× → 1.297× | -0.9% | 1.364× → 1.373× | -0.7% |
| MD Grid, stock | 1.259× → 1.261× | -0.1% | 1.258× → 1.253× | +0.4% |
| Radix Sort, stock | 1.167× → 1.178× | -0.9% | 1.218× → 1.222× | -0.4% |
| Merge Sort, small | 1.131× → 1.167× | -3.1% | 1.075× → 1.060× | +1.4% |
| SpMV CRS, large | 1.159× → 1.126× | +3.0% | 1.324× → 1.419× | -6.7% |
| MD Grid, large | 1.091× → 1.090× | +0.1% | 1.090× → 1.091× | -0.1% |
| Stencil 2D, small | 1.089× → 1.079× | +0.9% | 2.223× → 2.279× | -2.5% |
| Backprop, small | 1.054× → 1.056× | -0.2% | 1.056× → 1.052× | +0.4% |
| Backprop, stock | 1.028× → 1.032× | -0.4% | 1.029× → 1.029× | 0.0% |
| Backprop, large | 1.027× → 1.026× | +0.1% | 1.025× → 1.026× | -0.1% |
| MD KNN, stock | 0.894× → 0.874× ✓ | +2.2% | 0.951× → 0.951× ✓ | 0.0% |
| Stencil 3D, small | 0.848× → 0.856× ✓ | -0.9% | 1.198× → 1.145× | +4.6% |
| MD KNN, large | 0.834× → 0.841× ✓ | -0.9% | 0.727× → 0.723× ✓ | +0.5% |
| Merge Sort, stock | 0.838× → 0.833× ✓ | +0.6% | 0.815× → 0.823× ✓ | -1.0% |
| Merge Sort, large | 0.776× → 0.780× ✓ | -0.5% | 0.772× → 0.775× ✓ | -0.5% |
| Stencil 3D, stock | 0.731× → 0.717× ✓ | +2.0% | 0.673× → 0.668× ✓ | +0.7% |
| Needleman–Wunsch, stock | 0.541× → 0.535× ✓ | +1.0% | 0.607× → 0.600× ✓ | +1.2% |
| Needleman–Wunsch, large | 0.441× → 0.444× ✓ | -0.6% | 0.452× → 0.454× ✓ | -0.3% |
