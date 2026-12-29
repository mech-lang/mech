# Wider ordered square maps

Previous compiler 62d189e6a5 and trial 53e6385d1c against strict Clang 23.1.4 C on Apple M3.

Keep the published four-cell schedule. The only supported primary gain was +0.17% on large entry (95% interval +0.02% to +0.49%). Both separate placements for that case span zero and no alternate comparison supports a gain.

All 30 optimization cases ran in 48 balanced matched blocks at both boundaries. All 628 focused tests, 6,768 direct input comparisons, 114 linked replay and 114 publication checks, and original and decoded outputs for all 30 cases qualified. Only the three Backprop executables changed. The frozen holdout was left closed.

| Timing boundary | Previous Mech/C | Trial Mech/C | Speedup | Strict wins |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.185× | 1.194× | -0.8% | 8/30 |
| Compiled entry | 1.251× | 1.257× | -0.5% | 7/30 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.007× → 2.064× | -2.8% | 2.442× → 2.475× | -1.3% |
| SpMV CRS, stock | 1.943× → 1.960× | -0.8% | 1.287× → 1.336× | -3.7% |
| MD Grid, small | 1.721× → 1.938× | -11.2% | 1.565× → 1.571× | -0.4% |
| SpMV ELLPACK, stock | 1.911× → 1.854× | +3.1% | 2.592× → 2.612× | -0.8% |
| SpMV ELLPACK, small | 1.636× → 1.636× | 0.0% | 1.500× → 1.603× | -6.5% |
| SpMV CRS, small | 1.602× → 1.631× | -1.8% | 1.789× → 1.750× | +2.2% |
| Needleman–Wunsch, small | 1.559× → 1.552× | +0.5% | 1.724× → 1.739× | -0.9% |
| MD KNN, small | 1.458× → 1.507× | -3.3% | 1.227× → 1.257× | -2.4% |
| Radix Sort, small | 1.488× → 1.502× | -0.9% | 1.446× → 1.430× | +1.1% |
| MD Grid, stock | 1.393× → 1.378× | +1.1% | 1.327× → 1.366× | -2.9% |
| SpMV ELLPACK, large | 1.261× → 1.326× | -4.9% | 1.494× → 1.440× | +3.8% |
| Stencil 3D, large | 1.324× → 1.305× | +1.4% | 1.311× → 1.302× | +0.7% |
| Stencil 2D, large | 1.286× → 1.296× | -0.8% | 1.515× → 1.525× | -0.7% |
| Radix Sort, large | 1.297× → 1.294× | +0.3% | 1.328× → 1.326× | +0.2% |
| MD Grid, large | 1.235× → 1.251× | -1.3% | 1.200× → 1.205× | -0.4% |
| Radix Sort, stock | 1.164× → 1.170× | -0.5% | 1.214× → 1.223× | -0.7% |
| Merge Sort, small | 1.161× → 1.158× | +0.3% | 1.075× → 1.104× | -2.7% |
| SpMV CRS, large | 1.135× → 1.111× | +2.2% | 1.490× → 1.415× | +5.3% |
| Backprop, small | 1.066× → 1.072× | -0.5% | 1.076× → 1.069× | +0.7% |
| Backprop, stock | 1.038× → 1.039× | -0.1% | 1.045× → 1.045× | 0.0% |
| Backprop, large | 1.037× → 1.037× | 0.0% | 1.035× → 1.033× | +0.2% |
| Stencil 2D, small | 1.065× → 1.028× | +3.6% | 2.263× → 2.367× | -4.4% |
| MD KNN, stock | 0.900× → 0.907× ✓ | -0.8% | 0.962× → 0.974× ✓ | -1.2% |
| MD KNN, large | 0.819× → 0.841× ✓ | -2.5% | 0.731× → 0.732× ✓ | -0.1% |
| Stencil 3D, small | 0.836× → 0.836× ✓ | 0.0% | 1.154× → 1.154× | 0.0% |
| Merge Sort, stock | 0.838× → 0.834× ✓ | +0.6% | 0.817× → 0.813× ✓ | +0.4% |
| Needleman–Wunsch, stock | 0.794× → 0.808× ✓ | -1.8% | 0.875× → 0.876× ✓ | -0.1% |
| Merge Sort, large | 0.776× → 0.776× ✓ | 0.0% | 0.775× → 0.773× ✓ | +0.3% |
| Stencil 3D, stock | 0.719× → 0.727× ✓ | -1.1% | 0.690× → 0.692× ✓ | -0.2% |
| Needleman–Wunsch, large | 0.701× → 0.700× ✓ | +0.1% | 0.794× → 0.789× ✓ | +0.6% |

## Wider ordered square map

The separate ordered square map shares three addresses and one backedge across two four-cell tiles. The same ordered arithmetic and original finite checks run for each complete eight-cell group. Validity and sum publish only after successful leaf execution. Zero through seven remaining cells use the checked pair and scalar paths.

| Size | Group-loop instructions per example | Group iterations per example | Root code bytes |
| --- | ---: | ---: | ---: |
| Small | 26,624 → 23,552 | 1,024 → 512 | 70,132 → 70,132 |
| Stock | 26,624 → 23,552 | 1,024 → 512 | 70,132 → 70,132 |
| Large | 26,624 → 23,552 | 1,024 → 512 | 70,132 → 70,132 |

All six changed primary placements and the two alternate entry positions per changed size and boundary were audited against the corresponding emitted loop bytes. Alternate results use separate observations.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | -0.5% (-1.6% to +0.2%) | -0.2% (-1.5% to +3.2%) | +0.2% (-1.4% to +1.9%) |
| Small | Compiled entry | +0.7% (-1.0% to +2.0%) | -1.0% (-2.8% to +1.7%) | +0.4% (-0.7% to +1.5%) |
| Stock | Complete call | -0.1% (-0.6% to +0.3%) | +0.4% (-1.5% to +2.3%) | 0.0% (-1.1% to +1.1%) |
| Stock | Compiled entry | 0.0% (-0.3% to +0.3%) | -0.5% (-1.7% to +0.7%) | +0.4% (-1.1% to +1.7%) |
| Large | Complete call | 0.0% (-0.3% to +0.2%) | -0.1% (-0.4% to +0.5%) | +0.4% (-0.1% to +0.7%) |
| Large | Compiled entry | +0.2% (0.0% to +0.5%) | +0.1% (-0.4% to +0.6%) | 0.0% (-0.9% to +0.7%) |

Warm stock profiles matched the timed update loop words at both periods. Sample shares are provided for each process.

| Period | Previous update | New update | Previous sum stack operands | New sum stack operands |
| ---: | ---: | ---: | ---: | ---: |
| 173 | 35.9% | 35.7% | 0.0% | 0.0% |
| 277 | 36.2% | 35.8% | 0.0% | 0.0% |

The root frame remains 4,832 bytes. Both hot group loops use zero stack operands.
