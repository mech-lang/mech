# MachSuite timings for Mech `c0ab28bd25`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `dd83ff7962` and `c0ab28bd25` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.084× → 1.088× | -0.4% | 12/30 | 1.136× → 1.126× | +0.9% | 13/30 |
| Frozen holdout | 3.138× → 3.148× | -0.3% | 1/9 | 3.123× → 3.151× | -0.9% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.718× → 2.846× | -4.5% | 2.878× → 2.586× | +11.3% |
| Stencil 2D, stock | 2.031× → 2.037× | -0.3% | 2.467× → 2.483× | -0.7% |
| MD Grid, small | 1.539× → 1.834× | -16.1% | 1.507× → 1.446× | +4.2% |
| SpMV CRS, stock | 1.715× → 1.765× | -2.9% | 1.425× → 1.283× | +11.0% |
| SpMV ELLPACK, small | 1.588× → 1.644× | -3.4% | 1.517× → 1.483× | +2.3% |
| SpMV CRS, small | 1.492× → 1.579× | -5.5% | 1.619× → 1.673× | -3.2% |
| MD KNN, small | 1.560× → 1.504× | +3.8% | 1.218× → 1.233× | -1.2% |
| Radix Sort, small | 1.482× → 1.487× | -0.3% | 1.468× → 1.437× | +2.1% |
| Stencil 2D, large | 1.321× → 1.309× | +0.9% | 1.556× → 1.588× | -2.0% |
| Radix Sort, large | 1.287× → 1.309× | -1.7% | 1.311× → 1.299× | +0.9% |
| Needleman–Wunsch, small | 1.279× → 1.300× | -1.6% | 1.431× → 1.392× | +2.8% |
| SpMV ELLPACK, large | 1.208× → 1.255× | -3.7% | 1.951× → 1.874× | +4.1% |
| Radix Sort, stock | 1.179× → 1.187× | -0.7% | 1.222× → 1.218× | +0.4% |
| MD Grid, stock | 1.280× → 1.114× | +14.8% | 1.208× → 1.145× | +5.5% |
| SpMV CRS, large | 1.339× → 1.108× | +20.8% | 1.340× → 1.429× | -6.2% |
| Stencil 2D, small | 1.000× → 1.056× | -5.3% | 2.210× → 2.393× | -7.7% |
| Stencil 3D, large | 0.991× → 1.004× | -1.3% | 0.932× → 0.913× ✓ | +2.1% |
| MD Grid, large | 1.055× → 0.996× | +6.0% | 1.044× → 0.983× ✓ | +6.3% |
| Backprop, small | 0.977× → 0.983× ✓ | -0.6% | 0.974× → 0.978× ✓ | -0.4% |
| Backprop, stock | 0.950× → 0.950× ✓ | 0.0% | 0.948× → 0.945× ✓ | +0.3% |
| Backprop, large | 0.948× → 0.949× ✓ | -0.1% | 0.947× → 0.947× ✓ | 0.0% |
| Merge Sort, small | 0.964× → 0.944× ✓ | +2.2% | 0.869× → 0.875× ✓ | -0.7% |
| Stencil 3D, small | 0.867× → 0.903× ✓ | -4.1% | 1.026× → 1.077× | -4.7% |
| MD KNN, large | 0.841× → 0.848× ✓ | -0.8% | 0.798× → 0.813× ✓ | -1.8% |
| MD KNN, stock | 0.812× → 0.808× ✓ | +0.6% | 0.916× → 0.897× ✓ | +2.2% |
| Stencil 3D, stock | 0.607× → 0.630× ✓ | -3.6% | 0.557× → 0.556× ✓ | +0.3% |
| Merge Sort, stock | 0.627× → 0.613× ✓ | +2.3% | 0.591× → 0.595× ✓ | -0.7% |
| Merge Sort, large | 0.549× → 0.548× ✓ | +0.1% | 0.543× → 0.540× ✓ | +0.5% |
| Needleman–Wunsch, stock | 0.537× → 0.545× ✓ | -1.4% | 0.599× → 0.595× ✓ | +0.6% |
| Needleman–Wunsch, large | 0.444× → 0.443× ✓ | +0.2% | 0.461× → 0.459× ✓ | +0.5% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.294× → 9.355× | -0.7% | 9.044× → 9.054× | -0.1% |
| AES | 8.528× → 8.500× | +0.3% | 9.266× → 9.600× | -3.5% |
| Viterbi | 8.125× → 8.114× | +0.1% | 8.161× → 8.160× | 0.0% |
| FFT Transpose | 6.491× → 6.525× | -0.5% | 6.424× → 6.421× | 0.0% |
| BFS Queue | 2.815× → 2.843× | -1.0% | 2.879× → 2.944× | -2.2% |
| BFS Bulk | 2.390× → 2.416× | -1.1% | 2.231× → 2.265× | -1.5% |
| GEMM Blocked | 2.229× → 2.226× | +0.2% | 2.154× → 2.148× | +0.3% |
| KMP | 1.734× → 1.740× | -0.3% | 1.743× → 1.740× | +0.1% |
| GEMM Cubic | 0.271× → 0.271× ✓ | +0.1% | 0.267× → 0.269× ✓ | -1.0% |

## Compiler evidence

When exactly three origins remain, use the first and last pairs. Both evaluate the middle lane with the same immutable inputs, seed bits and order. Only three results are available. A changed key or seed cannot reuse pending results.

The original and decoded forms matched all 30 strict C references. There were 512 direct and packed memo checks, including a three-origin span ending at the physical limit, plus 162 linked recovery checks.

Large MD Grid clears both parity bounds across all four placements. The matched speedups are 6.12% for complete calls and 6.03% for entry. Stock entry improves by 5.44%. Small complete calls lose 7.40% with a supported interval, and the other two comparisons remain inconclusive. Retain the larger gains and isolate the small-call regression in the next change.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## MD Grid placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First division matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.539× → 1.834× | -16.1% (-22.3% to -6.3%) | -13.3% (-20.6% to -2.2%) | -1.9% (-8.9% to +6.1%) | +3.1% (-3.6% to +10.7%) | -7.4% (-11.1% to -3.0%) |
| md-grid/small | Compiled entry | 1.507× → 1.446× | +4.2% (-1.7% to +17.0%) | +2.3% (-12.1% to +8.0%) | +6.6% (-4.2% to +18.5%) | -6.9% (-14.0% to -0.4%) | +1.4% (-4.0% to +6.1%) |
| md-grid/stock | Complete call | 1.280× → 1.114× | +14.8% (+7.2% to +21.0%) | -0.7% (-8.3% to +6.3%) | +5.0% (-2.1% to +12.9%) | -5.9% (-9.6% to +1.3%) | +3.0% (-0.3% to +6.7%) |
| md-grid/stock | Compiled entry | 1.208× → 1.145× | +5.5% (-5.4% to +14.0%) | +4.0% (-2.8% to +14.8%) | +13.7% (+7.3% to +23.1%) | -0.9% (-8.7% to +7.8%) | +5.4% (+1.2% to +10.6%) |
| md-grid/large | Complete call | 1.055× → 0.996× | +6.0% (+5.4% to +9.3%) | +6.2% (-3.7% to +15.6%) | +6.1% (+4.4% to +7.6%) | +6.2% (+5.6% to +8.1%) | +6.1% (+3.3% to +8.6%) |
| md-grid/large | Compiled entry | 1.044× → 0.983× | +6.3% (+5.3% to +13.5%) | +6.3% (+5.7% to +15.6%) | +6.0% (+5.6% to +6.4%) | +5.6% (-5.2% to +6.2%) | +6.0% (+3.2% to +8.3%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.530× | 1.652× | -7.4% (-11.1% to -3.0%) |
| md-grid/small | Compiled entry | 1.465× | 1.444× | +1.4% (-4.0% to +6.1%) |
| md-grid/stock | Complete call | 1.176× | 1.142× | +3.0% (-0.3% to +6.7%) |
| md-grid/stock | Compiled entry | 1.163× | 1.103× | +5.4% (+1.2% to +10.6%) |
| md-grid/large | Complete call | 1.054× | 0.993× | +6.1% (+3.3% to +8.6%) |
| md-grid/large | Compiled entry | 1.044× | 0.985× | +6.0% (+3.2% to +8.3%) |

## Traversal work

Counts follow the admitted nonempty records on the frozen inputs. Member visits count a shared iteration once and omit any packing. Each saved single-origin visit is replaced by a repeated middle lane inside a wide group. Mixed groups still evaluate the original branch on each lane. Wide stack bytes count vector reloads on the common path of each wide iteration whose first comparisons permit vector arithmetic.

| Case | Groups of three | Single-origin traversals | Member visits | Mixed guard lanes | Wide loop instructions | Wide stack reads per iteration | Wide stack bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | 8 | 17 → 9 | 1,926 → 1,544 | 260 → 324 | 65 → 65 | 6 → 6 | 45,024 → 79,392 |
| md-grid/stock | 20 | 34 → 14 | 6,484 → 5,253 | 756 → 916 | 65 → 65 | 6 → 6 | 215,520 → 327,936 |
| md-grid/large | 67 | 109 → 42 | 24,502 → 19,631 | 2,280 → 2,816 | 65 → 64 | 7 → 6 | 866,544 → 1,191,072 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.084× → 1.088× |
| Compiled entry | 1.136× → 1.126× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 11/30.
