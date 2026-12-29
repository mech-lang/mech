# Interleaved SpMV CRS range guards

Compared `6199f33732` and `5d7c55b871` against strict Clang 23.1.4 C on Apple M3.

The adjacent-row sparse emitter checks and gathers each consumed column pair separately, shortening the serial compare chain before the first two gathers from four to two. The invariant index bound is loaded outside the row loop. There is one extra guard branch per paired row, offset by removing the repeated bound materialization. Reached instruction counts increase by three per call at each size, including one additional callee-saved register save and restore.
The paired outputs remain private until both rows finish. Each F64 accumulator keeps its source term order. The trace observes the same non-stack reads and stores. Only the three SpMV CRS numerical objects change.
The existing compiler suite and both prior proof tests passed. All 30 original and decoded optimization cases match strict Clang C. The 750 linked comparisons cover malformed input, denials, retries and exact results, including bad values in each of the four guarded positions.
The instrumented stock complete call at fixed offset 0x2e00 attributes 9.52% of baseline call time to added native execution (95% 3.12% to 19.78%). Binding and reclamation contributions include zero. At 0x2e80 all four stage intervals include zero. Instrumentation relinks the leaves and matches their instruction words and within-page placements. It identifies the stage of the loss at one placement.
Keep the split-guard revision as a local diagnostic. Across four code placements the stock entry gains 9.22% (95% +2.28% to +15.38%) and the stock complete call loses 9.84% (−14.63% to −5.30%). The separately aligned guard placement reverses both stock effects. Continue with the row availability repair and keep the holdout sealed.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.951× → 3.042× | -3.0% | 2.797× → 2.923× | -4.3% |
| Stencil 2D, stock | 2.006× → 2.079× | -3.5% | 2.459× → 2.434× | +1.0% |
| SpMV CRS, stock | 2.056× → 2.056× | 0.0% | 1.804× → 1.686× | +7.0% |
| MD Grid, small | 1.676× → 1.676× | 0.0% | 1.403× → 1.392× | +0.8% |
| SpMV CRS, small | 1.677× → 1.663× | +0.9% | 1.625× → 1.643× | -1.1% |
| SpMV ELLPACK, small | 1.607× → 1.580× | +1.7% | 1.856× → 1.803× | +3.0% |
| MD KNN, small | 1.475× → 1.489× | -1.0% | 1.285× → 1.292× | -0.6% |
| Radix Sort, small | 1.469× → 1.473× | -0.2% | 1.431× → 1.448× | -1.2% |
| Stencil 2D, large | 1.330× → 1.332× | -0.1% | 1.523× → 1.530× | -0.4% |
| Needleman–Wunsch, small | 1.241× → 1.320× | -6.0% | 1.444× → 1.469× | -1.7% |
| Radix Sort, large | 1.316× → 1.318× | -0.1% | 1.319× → 1.306× | +0.9% |
| MD Grid, stock | 1.297× → 1.285× | +1.0% | 1.070× → 1.173× | -8.8% |
| SpMV ELLPACK, large | 1.234× → 1.228× | +0.4% | 1.925× → 1.913× | +0.6% |
| Radix Sort, stock | 1.170× → 1.180× | -0.9% | 1.235× → 1.217× | +1.4% |
| SpMV CRS, large | 1.192× → 1.178× | +1.2% | 1.055× → 1.372× | -23.1% |
| Merge Sort, small | 1.161× → 1.158× | +0.3% | 1.069× → 1.077× | -0.8% |
| Stencil 3D, large | 1.163× → 1.143× | +1.7% | 1.112× → 1.114× | -0.1% |
| MD Grid, large | 1.095× → 1.094× | +0.1% | 1.093× → 1.083× | +1.0% |
| Backprop, small | 0.973× → 0.986× ✓ | -1.3% | 0.965× → 0.969× ✓ | -0.4% |
| Stencil 2D, small | 0.981× → 0.962× | +2.0% | 2.389× → 2.279× | +4.9% |
| Backprop, stock | 0.950× → 0.950× ✓ | 0.0% | 0.947× → 0.947× ✓ | +0.1% |
| Backprop, large | 0.949× → 0.948× ✓ | 0.0% | 0.945× → 0.947× ✓ | -0.1% |
| Stencil 3D, small | 0.925× → 0.865× ✓ | +6.9% | 1.284× → 1.297× | -1.0% |
| Merge Sort, stock | 0.841× → 0.843× ✓ | -0.3% | 0.812× → 0.819× ✓ | -0.8% |
| MD KNN, large | 0.813× → 0.811× ✓ | +0.2% | 0.788× → 0.775× ✓ | +1.7% |
| MD KNN, stock | 0.816× → 0.806× ✓ | +1.2% | 0.957× → 0.980× | -2.3% |
| Merge Sort, large | 0.779× → 0.780× ✓ | 0.0% | 0.775× → 0.774× ✓ | +0.1% |
| Stencil 3D, stock | 0.691× → 0.680× ✓ | +1.6% | 0.611× → 0.611× ✓ | 0.0% |
| Needleman–Wunsch, stock | 0.541× → 0.535× ✓ | +1.1% | 0.591× → 0.596× ✓ | -0.9% |
| Needleman–Wunsch, large | 0.438× → 0.437× ✓ | +0.2% | 0.458× → 0.463× ✓ | -1.2% |


## SpMV CRS placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Size | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| small | Complete call | 1.677× → 1.663× | +0.9% (-9.5% to +7.3%) | +10.1% (0.0% to +16.0%) | +0.8% (-8.5% to +8.2%) | -2.5% (-9.8% to +5.1%) | +2.2% (-2.5% to +5.3%) |
| small | Compiled entry | 1.625× → 1.643× | -1.1% (-12.0% to +7.0%) | +8.3% (-3.1% to +19.8%) | +2.1% (-6.0% to +10.1%) | -2.3% (-8.8% to +3.4%) | +1.7% (-3.5% to +5.6%) |
| stock | Complete call | 2.056× → 2.056× | 0.0% (-12.6% to +11.0%) | -33.0% (-39.2% to -25.9%) | -24.9% (-33.0% to -15.7%) | +31.3% (+22.9% to +42.5%) | -9.8% (-14.6% to -5.3%) |
| stock | Compiled entry | 1.804× → 1.686× | +7.0% (+2.2% to +11.8%) | +47.1% (+16.7% to +78.1%) | -2.2% (-11.3% to +6.7%) | -7.5% (-12.2% to -3.4%) | +9.2% (+2.3% to +15.4%) |
| large | Complete call | 1.192× → 1.178× | +1.2% (-33.0% to +20.0%) | -18.1% (-38.6% to +4.7%) | +24.9% (+7.1% to +49.3%) | +16.3% (-8.3% to +31.6%) | +4.8% (-10.6% to +14.4%) |
| large | Compiled entry | 1.055× → 1.372× | -23.1% (-31.5% to +9.8%) | 0.0% (-9.4% to +7.3%) | +8.1% (-7.3% to +32.9%) | -19.4% (-32.9% to +0.9%) | -9.5% (-16.2% to +1.7%) |

## Reached numerical instructions

| Size | Previous → new | Added |
| --- | ---: | ---: |
| large | 39,407 → 39,410 | 3 |
| small | 8,724 → 8,727 | 3 |
| stock | 19,708 → 19,711 | 3 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.138× → 1.137× |
| Compiled entry | 1.194× → 1.206× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 9/30.
