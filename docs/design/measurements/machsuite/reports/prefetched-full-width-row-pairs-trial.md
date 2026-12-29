# ELLPACK full-width ordered row pairs

Compared compiler commits ce6b15b845 and 364fe9ca02
against strict Clang 23.1.4 C on Apple M3.

The entry gain on stock is real at the primary and published loop addresses. Stock loses complete calls at the primary and both alternate entry placements. Moving the published loop to the trial address does not reproduce the gain on complete calls. Large loses a complete call with its loop address controlled. Both variants are archived for continued work on the sparse schedule.

All 30 original and decoded cases matched C, and only the three ELLPACK objects changed. All 628 focused tests, 190,512 direct cases, and 3,090 linked checks passed. The fast path retains the original key checks, ordered arithmetic, and final private stores. It runs every term without the zero-padding scan for paired rows. An unordered result uses the original scalar route.

| Optimization set | Previous ratio | New ratio | Speedup | Below C at upper 95% bound |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.147× | 1.156× | -0.8% | 8/30 → 8/30 |
| Compiled entry | 1.188× | 1.172× | +1.4% | 7/30 → 7/30 |

7/30 → 7/30 pass both boundaries.

## ELLPACK at matched addresses

| Size | Boundary | Placement | Previous ratio | New ratio | Speedup and 95% interval |
| --- | --- | --- | ---: | ---: | ---: |
| Small | Complete call | Primary | 1.714× | 1.714× | 0.0% (-5.8% to +11.9%) |
| Small | Complete call | 2e00 | 1.861× | 1.750× | +6.4% (-1.5% to +15.5%) |
| Small | Complete call | 2e80 | 1.761× | 1.803× | -2.4% (-7.8% to +7.0%) |
| Small | Compiled entry | Primary | 1.654× | 1.758× | -5.9% (-10.4% to 0.0%) |
| Small | Compiled entry | 2e00 | 1.794× | 1.759× | +2.0% (-4.8% to +11.3%) |
| Small | Compiled entry | 2e80 | 1.656× | 1.738× | -4.7% (-12.3% to +2.0%) |
| Stock | Complete call | Primary | 1.951× | 2.521× | -22.6% (-31.2% to -2.1%) |
| Stock | Complete call | 2e00 | 2.008× | 3.150× | -36.2% (-39.8% to -26.0%) |
| Stock | Complete call | 2e80 | 1.580× | 1.798× | -12.1% (-16.9% to -4.6%) |
| Stock | Compiled entry | Primary | 1.910× | 1.550× | +23.2% (+14.6% to +38.1%) |
| Stock | Compiled entry | 2e00 | 2.020× | 1.843× | +9.6% (-2.1% to +35.1%) |
| Stock | Compiled entry | 2e80 | 1.551× | 1.938× | -20.0% (-29.1% to -14.9%) |
| Large | Complete call | Primary | 1.365× | 1.401× | -2.6% (-8.3% to +3.1%) |
| Large | Complete call | 2e00 | 1.585× | 1.585× | 0.0% (-4.4% to +27.0%) |
| Large | Complete call | 2e80 | 1.550× | 1.489× | +4.1% (-2.5% to +9.8%) |
| Large | Compiled entry | Primary | 1.533× | 1.659× | -7.6% (-26.9% to 0.0%) |
| Large | Compiled entry | 2e00 | 1.506× | 1.438× | +4.7% (-11.7% to +16.6%) |
| Large | Compiled entry | 2e80 | 1.933× | 1.319× | +46.5% (+28.3% to +62.2%) |

## Exact loop address

| Size | Boundary | Previous ratio | New ratio | Speedup and 95% interval |
| --- | --- | ---: | ---: | ---: |
| Large | Compiled entry | 1.368× | 1.414× | -3.3% (-9.9% to +2.0%) |
| Large | Complete call | 1.331× | 2.081× | -36.0% (-38.1% to -29.1%) |
| Small | Compiled entry | 1.714× | 1.856× | -7.7% (-14.3% to 0.0%) |
| Small | Complete call | 1.672× | 1.815× | -7.9% (-15.2% to +1.5%) |
| Stock | Compiled entry | 1.893× | 1.621× | +16.8% (+1.0% to +30.0%) |
| Stock | Complete call | 1.910× | 1.732× | +10.3% (+5.0% to +18.0%) |

## Matched at the trial's main loop address

| Size | Boundary | Previous ratio | New ratio | Speedup and 95% interval |
| --- | --- | ---: | ---: | ---: |
| Stock | Compiled entry | 1.615× | 1.514× | +6.7% (-0.6% to +18.7%) |
| Stock | Complete call | 2.069× | 2.599× | -20.4% (-29.7% to +5.6%) |

## Verified instructions

Every linked numerical instruction matches the emitted object. Public entries and leaf starts were placed at the same addresses within each comparison. The loop offsets within those leaves differ.

| Size | Row instructions | Gathers | Output stores | Leaf bytes |
| --- | ---: | ---: | ---: | ---: |
| Small | 11,032 → 15,159 | 932 → 2,464 | 124 → 124 | 1,700 → 1,424 |
| Stock | 24,513 → 30,363 | 2,322 → 4,940 | 247 → 247 | 1,328 → 1,024 |
| Large | 59,512 → 60,744 | 4,852 → 9,880 | 988 → 494 | 512 → 1,028 |

## All optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.951× → 2.521× | -22.6% | 1.910× → 1.550× | +23.2% |
| SpMV CRS, stock | 1.784× → 1.999× | -10.8% | 1.529× → 1.298× | +17.8% |
| Stencil 2D, stock | 1.957× → 1.975× | -0.9% | 2.368× → 2.352× | +0.7% |
| SpMV ELLPACK, small | 1.714× → 1.714× | 0.0% | 1.654× → 1.758× | -5.9% |
| SpMV CRS, small | 1.588× → 1.603× | -0.9% | 1.611× → 1.648× | -2.3% |
| MD Grid, small | 1.643× → 1.560× | +5.3% | 1.521× → 1.452× | +4.7% |
| Radix Sort, small | 1.483× → 1.493× | -0.7% | 1.457× → 1.472× | -1.0% |
| MD KNN, small | 1.464× → 1.472× | -0.5% | 1.239× → 1.231× | +0.6% |
| SpMV ELLPACK, large | 1.365× → 1.401× | -2.6% | 1.533× → 1.659× | -7.6% |
| Stencil 2D, large | 1.319× → 1.336× | -1.3% | 1.519× → 1.540× | -1.4% |
| Stencil 3D, large | 1.334× → 1.335× | -0.1% | 1.310× → 1.299× | +0.8% |
| Radix Sort, large | 1.306× → 1.298× | +0.6% | 1.325× → 1.324× | +0.1% |
| MD Grid, stock | 1.306× → 1.256× | +4.0% | 1.222× → 1.226× | -0.3% |
| Needleman–Wunsch, small | 1.284× → 1.249× | +2.8% | 1.365× → 1.368× | -0.2% |
| Radix Sort, stock | 1.190× → 1.185× | +0.4% | 1.208× → 1.219× | -0.9% |
| SpMV CRS, large | 1.144× → 1.177× | -2.8% | 1.589× → 1.417× | +12.1% |
| Merge Sort, small | 1.178× → 1.151× | +2.3% | 1.086× → 1.065× | +1.9% |
| MD Grid, large | 1.103× → 1.098× | +0.5% | 1.087× → 1.086× | 0.0% |
| Backprop, small | 1.069× → 1.069× | 0.0% | 1.063× → 1.063× | 0.0% |
| Backprop, stock | 1.033× → 1.031× | +0.2% | 1.032× → 1.032× | 0.0% |
| Backprop, large | 1.027× → 1.028× | 0.0% | 1.026× → 1.027× | -0.1% |
| Stencil 2D, small | 1.074× → 1.000× | +7.4% | 2.194× → 2.139× | +2.6% |
| MD KNN, stock | 0.909× → 0.935× ✓ | -2.8% | 0.977× → 0.946× ✓ | +3.3% |
| Stencil 3D, small | 0.884× → 0.869× ✓ | +1.7% | 1.117× → 1.142× | -2.3% |
| MD KNN, large | 0.847× → 0.851× ✓ | -0.6% | 0.736× → 0.732× ✓ | +0.5% |
| Merge Sort, stock | 0.825× → 0.830× ✓ | -0.6% | 0.808× → 0.804× ✓ | +0.5% |
| Merge Sort, large | 0.781× → 0.781× ✓ | +0.1% | 0.772× → 0.771× ✓ | 0.0% |
| Stencil 3D, stock | 0.747× → 0.742× ✓ | +0.6% | 0.686× → 0.681× ✓ | +0.7% |
| Needleman–Wunsch, stock | 0.548× → 0.544× ✓ | +0.8% | 0.597× → 0.592× ✓ | +0.8% |
| Needleman–Wunsch, large | 0.451× → 0.450× ✓ | +0.3% | 0.453× → 0.456× ✓ | -0.6% |
