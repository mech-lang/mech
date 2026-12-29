# Stencil 3D invariant plane address trial

Compared `02a3f24571` and `5aec21bc66` against strict Clang 23.1.4 C on Apple M3.

The shared integer-window emitter carries one invariant base for an admitted distant tap. Two repeated address operations disappear from each four-cell or two-cell group. Packed loads, exterior reads, result stores, and the signed arithmetic match the previous build. Only the three Stencil 3D numerical objects change.
All 30 original and decoded programs matched strict Clang C. The 632 compiler tests, 504 independent numerical checks, and 1,544 linked recovery checks passed.
All six placement-weighted speedup intervals span zero. Keep the published compiler and leave the holdout sealed for this trial.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.008× → 3.000× | +0.3% | 3.079× → 3.029× | +1.6% |
| Stencil 2D, stock | 1.953× → 1.977× | -1.2% | 2.381× → 2.381× | 0.0% |
| MD Grid, small | 1.747× → 1.700× | +2.8% | 1.551× → 1.504× | +3.1% |
| SpMV CRS, small | 1.551× → 1.652× | -6.1% | 1.603× → 1.465× | +9.4% |
| SpMV ELLPACK, small | 1.625× → 1.626× | 0.0% | 1.673× → 1.750× | -4.4% |
| SpMV CRS, stock | 1.647× → 1.571× | +4.8% | 1.581× → 1.590× | -0.6% |
| MD KNN, small | 1.514× → 1.528× | -0.9% | 1.243× → 1.280× | -3.0% |
| Radix Sort, small | 1.500× → 1.507× | -0.4% | 1.436× → 1.465× | -2.0% |
| SpMV CRS, large | 1.129× → 1.438× | -21.5% | 1.440× → 1.420× | +1.4% |
| Needleman–Wunsch, small | 1.369× → 1.355× | +1.0% | 1.429× → 1.586× | -9.9% |
| Radix Sort, large | 1.305× → 1.316× | -0.9% | 1.320× → 1.319× | 0.0% |
| SpMV ELLPACK, large | 1.253× → 1.284× | -2.5% | 2.064× → 2.070× | -0.3% |
| Stencil 2D, large | 1.317× → 1.284× | +2.6% | 1.558× → 1.548× | +0.7% |
| MD Grid, stock | 1.288× → 1.276× | +1.0% | 1.188× → 1.194× | -0.6% |
| Stencil 3D, large | 1.277× → 1.270× | +0.6% | 1.225× → 1.222× | +0.2% |
| Radix Sort, stock | 1.177× → 1.192× | -1.3% | 1.231× → 1.214× | +1.4% |
| Merge Sort, small | 1.152× → 1.164× | -1.0% | 1.091× → 1.068× | +2.2% |
| MD Grid, large | 1.086× → 1.088× | -0.2% | 1.089× → 1.088× | +0.1% |
| Backprop, small | 0.983× → 0.984× ✓ | 0.0% | 0.977× → 0.976× ✓ | +0.2% |
| Stencil 2D, small | 0.964× → 0.982× | -1.8% | 2.101× → 2.251× | -6.7% |
| Backprop, stock | 0.951× → 0.948× ✓ | +0.3% | 0.946× → 0.944× ✓ | +0.2% |
| Backprop, large | 0.949× → 0.948× ✓ | +0.2% | 0.948× → 0.944× ✓ | +0.4% |
| Stencil 3D, small | 0.797× → 0.855× ✓ | -6.8% | 1.187× → 1.147× | +3.5% |
| MD KNN, large | 0.804× → 0.848× ✓ | -5.2% | 0.773× → 0.776× ✓ | -0.4% |
| Merge Sort, stock | 0.835× → 0.842× ✓ | -0.8% | 0.802× → 0.812× ✓ | -1.2% |
| MD KNN, stock | 0.779× → 0.822× ✓ | -5.3% | 0.960× → 0.989× | -2.9% |
| Merge Sort, large | 0.781× → 0.782× ✓ | -0.2% | 0.773× → 0.775× ✓ | -0.3% |
| Stencil 3D, stock | 0.712× → 0.710× ✓ | +0.2% | 0.683× → 0.693× ✓ | -1.4% |
| Needleman–Wunsch, stock | 0.538× → 0.543× ✓ | -0.9% | 0.603× → 0.605× ✓ | -0.4% |
| Needleman–Wunsch, large | 0.439× → 0.442× ✓ | -0.7% | 0.462× → 0.462× ✓ | -0.2% |


## Stencil 3D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Size | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| small | Complete call | 0.797× → 0.855× | -6.8% (-13.4% to +3.4%) | +1.6% (-6.0% to +8.3%) | +6.0% (+1.7% to +14.1%) | +4.1% (-5.5% to +11.7%) | +1.1% (-2.5% to +5.3%) |
| small | Compiled entry | 1.187× → 1.147× | +3.5% (0.0% to +11.7%) | -2.2% (-9.7% to +9.1%) | -2.3% (-9.0% to +4.8%) | -2.9% (-8.4% to +4.3%) | -1.0% (-3.7% to +3.7%) |
| stock | Complete call | 0.712× → 0.710× | +0.2% (-4.7% to +3.8%) | +0.2% (-2.9% to +3.6%) | -1.3% (-3.8% to +0.2%) | +2.2% (-1.7% to +6.5%) | +0.3% (-1.6% to +1.9%) |
| stock | Compiled entry | 0.683× → 0.693× | -1.4% (-5.2% to +4.0%) | +0.5% (-2.6% to +3.0%) | +2.7% (-1.0% to +5.8%) | 0.0% (-3.4% to +3.7%) | +0.4% (-1.4% to +2.3%) |
| large | Complete call | 1.277× → 1.270× | +0.6% (-2.8% to +6.5%) | -0.2% (-4.0% to +1.6%) | +1.8% (-3.7% to +9.2%) | -0.7% (-4.3% to +2.4%) | +0.4% (-1.6% to +2.6%) |
| large | Compiled entry | 1.225× → 1.222× | +0.2% (-3.6% to +1.9%) | -0.7% (-2.6% to +1.5%) | -0.1% (-2.0% to +1.8%) | +0.4% (-3.0% to +2.8%) | -0.1% (-1.6% to +0.9%) |

## Reached numerical instructions

| Size | Previous → new | Removed |
| --- | ---: | ---: |
| small | 15,487 → 14,705 | 782 |
| stock | 137,115 → 129,916 | 7,199 |
| large | 324,170 → 306,843 | 17,327 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.127× → 1.145× |
| Compiled entry | 1.210× → 1.215× |

Cases below the unrounded upper 95% bound at both boundaries went from 9/30 to 9/30.
