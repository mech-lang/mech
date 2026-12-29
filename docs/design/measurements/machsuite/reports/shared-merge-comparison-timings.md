# MachSuite timings for Mech `251991a1ce`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `dceba88604` and `251991a1ce` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.120× → 1.116× | +0.4% | 11/30 | 1.190× → 1.188× | +0.2% | 10/30 |
| Frozen holdout | 3.238× → 3.238× | 0.0% | 1/9 | 3.329× → 3.345× | -0.5% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.949× → 2.958× | -0.3% | 2.980× → 2.860× | +4.2% |
| Stencil 2D, stock | 1.987× → 1.976× | +0.6% | 2.386× → 2.468× | -3.3% |
| SpMV ELLPACK, small | 1.652× → 1.665× | -0.8% | 1.821× → 1.856× | -1.9% |
| SpMV CRS, stock | 1.643× → 1.651× | -0.5% | 1.368× → 1.557× | -12.1% |
| MD Grid, small | 1.597× → 1.597× | 0.0% | 1.442× → 1.492× | -3.3% |
| SpMV CRS, small | 1.623× → 1.547× | +4.9% | 1.537× → 1.465× | +4.9% |
| Radix Sort, small | 1.487× → 1.492× | -0.3% | 1.416× → 1.424× | -0.6% |
| MD KNN, small | 1.485× → 1.478× | +0.5% | 1.238× → 1.215× | +1.9% |
| Needleman–Wunsch, small | 1.295× → 1.326× | -2.3% | 1.433× → 1.388× | +3.3% |
| Radix Sort, large | 1.284× → 1.314× | -2.2% | 1.312× → 1.317× | -0.3% |
| Stencil 2D, large | 1.307× → 1.294× | +1.1% | 1.514× → 1.516× | -0.1% |
| MD Grid, stock | 1.257× → 1.267× | -0.8% | 1.206× → 1.209× | -0.2% |
| SpMV ELLPACK, large | 1.272× → 1.239× | +2.6% | 2.006× → 1.923× | +4.3% |
| Radix Sort, stock | 1.194× → 1.176× | +1.6% | 1.221× → 1.222× | -0.1% |
| SpMV CRS, large | 1.091× → 1.168× | -6.6% | 1.297× → 1.406× | -7.7% |
| Stencil 3D, large | 1.142× → 1.146× | -0.4% | 1.109× → 1.108× | +0.1% |
| Merge Sort, small | 1.164× → 1.146× | +1.6% | 1.083× → 1.030× | +5.2% |
| MD Grid, large | 1.094× → 1.097× | -0.3% | 1.086× → 1.087× | -0.1% |
| Stencil 2D, small | 0.990× → 1.000× | -0.9% | 2.277× → 2.278× | 0.0% |
| Backprop, small | 0.988× → 0.984× ✓ | +0.3% | 0.976× → 0.976× ✓ | 0.0% |
| Backprop, stock | 0.948× → 0.951× ✓ | -0.3% | 0.947× → 0.944× ✓ | +0.4% |
| Backprop, large | 0.949× → 0.949× ✓ | -0.1% | 0.947× → 0.948× ✓ | -0.1% |
| MD KNN, large | 0.847× → 0.849× ✓ | -0.2% | 0.801× → 0.795× ✓ | +0.7% |
| MD KNN, stock | 0.794× → 0.794× ✓ | 0.0% | 0.934× → 0.923× ✓ | +1.2% |
| Merge Sort, stock | 0.838× → 0.791× ✓ | +6.0% | 0.819× → 0.762× ✓ | +7.5% |
| Stencil 3D, small | 0.803× → 0.789× ✓ | +1.8% | 1.237× → 1.224× | +1.1% |
| Merge Sort, large | 0.783× → 0.728× ✓ | +7.5% | 0.777× → 0.725× ✓ | +7.2% |
| Stencil 3D, stock | 0.682× → 0.687× ✓ | -0.7% | 0.607× → 0.617× ✓ | -1.6% |
| Needleman–Wunsch, stock | 0.543× → 0.541× ✓ | +0.3% | 0.584× → 0.588× ✓ | -0.6% |
| Needleman–Wunsch, large | 0.438× → 0.439× ✓ | -0.4% | 0.455× → 0.458× ✓ | -0.7% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.364× → 11.364× | 0.0% | 16.277× → 16.056× | +1.4% |
| FFT | 9.277× → 9.274× | 0.0% | 9.053× → 9.067× | -0.1% |
| Viterbi | 8.081× → 8.090× | -0.1% | 8.110× → 8.114× | -0.1% |
| FFT Transpose | 6.615× → 6.525× | +1.4% | 6.328× → 6.395× | -1.1% |
| BFS Queue | 2.721× → 2.765× | -1.6% | 2.954× → 3.014× | -2.0% |
| BFS Bulk | 2.354× → 2.333× | +0.9% | 2.220× → 2.258× | -1.7% |
| GEMM Blocked | 2.246× → 2.247× | 0.0% | 2.137× → 2.153× | -0.7% |
| KMP | 1.754× → 1.755× | -0.1% | 1.764× → 1.761× | +0.2% |
| GEMM Cubic | 0.275× → 0.276× ✓ | -0.3% | 0.268× → 0.269× ✓ | -0.2% |

## Compiler evidence

The compiler selects the value and the cursor step as two register words under one comparison. The two original cursors advance complementarily with the same tie direction. The body retains four input loads and two output stores per paired visit.

All 30 original and decoded optimization cases match strict Clang C. The 634 focused tests, 16,320 independent span checks and 48 linked recovery comparisons pass.

The four-placement intervals confirm complete-call and compiled-entry improvements at all three sizes. Stock and large retain parity at both boundaries. Small remains at 1.147× on complete calls and 1.045× at compiled entry.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Merge Sort placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| merge/small | Complete call | 1.164× → 1.146× | +1.6% (0.0% to +4.7%) | +3.9% (-0.5% to +6.7%) | +4.8% (+0.5% to +9.8%) | +3.0% (0.0% to +6.1%) | +3.3% (+1.6% to +5.2%) |
| merge/small | Compiled entry | 1.083× → 1.030× | +5.2% (+2.0% to +8.3%) | +5.8% (+2.9% to +9.4%) | +5.2% (+2.0% to +6.9%) | +6.8% (+4.4% to +10.4%) | +5.7% (+4.3% to +7.3%) |
| merge/stock | Complete call | 0.838× → 0.791× | +6.0% (+4.8% to +7.9%) | +8.0% (+5.7% to +9.7%) | +6.0% (+3.8% to +7.8%) | +6.3% (+5.0% to +7.5%) | +6.6% (+5.7% to +7.4%) |
| merge/stock | Compiled entry | 0.819× → 0.762× | +7.5% (+5.7% to +10.4%) | +7.4% (+6.3% to +9.1%) | +7.9% (+5.4% to +10.1%) | +5.5% (+4.1% to +7.2%) | +7.1% (+6.3% to +8.2%) |
| merge/large | Complete call | 0.783× → 0.728× | +7.5% (+6.7% to +7.9%) | +7.1% (+6.6% to +7.6%) | +7.4% (+7.1% to +7.8%) | +7.6% (+6.9% to +8.0%) | +7.4% (+7.1% to +7.6%) |
| merge/large | Compiled entry | 0.777× → 0.725× | +7.2% (+6.9% to +7.6%) | +7.2% (+6.7% to +7.6%) | +7.8% (+7.3% to +8.3%) | +7.4% (+6.8% to +7.9%) | +7.4% (+7.2% to +7.6%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| merge/small | Complete call | 1.185× | 1.147× | +3.3% (+1.6% to +5.2%) |
| merge/small | Compiled entry | 1.105× | 1.045× | +5.7% (+4.3% to +7.3%) |
| merge/stock | Complete call | 0.838× | 0.786× | +6.6% (+5.7% to +7.4%) |
| merge/stock | Compiled entry | 0.829× | 0.774× | +7.1% (+6.3% to +8.2%) |
| merge/large | Complete call | 0.781× | 0.727× | +7.4% (+7.1% to +7.6%) |
| merge/large | Compiled entry | 0.776× | 0.722× | +7.4% (+7.2% to +7.6%) |

## Verified continuing loop

| Case | Instructions for two outputs | Comparisons of input values |
| --- | ---: | ---: |
| merge/small | 26 → 24 | 6 → 2 |
| merge/stock | 26 → 24 | 6 → 2 |
| merge/large | 26 → 24 | 6 → 2 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.120× → 1.116× |
| Compiled entry | 1.190× → 1.188× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 10/30.
