# MachSuite timings for Mech `9d0ae23194`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `e7c57b3e4d` and `9d0ae23194` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.080× → 1.083× | -0.3% | 13/30 | 1.135× → 1.123× | +1.1% | 13/30 |
| Frozen holdout | 3.165× → 3.153× | +0.4% | 1/9 | 3.170× → 3.142× | +0.9% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.249× → 2.538× | -11.4% | 2.759× → 2.634× | +4.7% |
| Stencil 2D, stock | 2.031× → 2.055× | -1.2% | 2.374× → 2.382× | -0.3% |
| SpMV CRS, small | 1.514× → 1.643× | -7.8% | 1.607× → 1.536× | +4.6% |
| SpMV ELLPACK, small | 1.683× → 1.643× | +2.5% | 1.525× → 1.525× | 0.0% |
| MD KNN, small | 1.582× → 1.610× | -1.8% | 1.228× → 1.272× | -3.5% |
| MD Grid, small | 1.863× → 1.607× | +16.0% | 1.481× → 1.335× | +10.9% |
| SpMV CRS, stock | 1.715× → 1.525× | +12.4% | 1.635× → 1.673× | -2.3% |
| Radix Sort, small | 1.508× → 1.487× | +1.4% | 1.508× → 1.459× | +3.4% |
| SpMV CRS, large | 1.217× → 1.363× | -10.7% | 1.562× → 1.486× | +5.1% |
| Stencil 2D, large | 1.309× → 1.311× | -0.1% | 1.539× → 1.518× | +1.4% |
| Needleman–Wunsch, small | 1.310× → 1.296× | +1.1% | 1.436× → 1.394× | +3.0% |
| Radix Sort, large | 1.316× → 1.290× | +2.0% | 1.319× → 1.317× | +0.2% |
| SpMV ELLPACK, large | 1.179× → 1.224× | -3.7% | 1.955× → 1.966× | -0.6% |
| MD Grid, stock | 1.191× → 1.217× | -2.1% | 1.165× → 1.146× | +1.7% |
| Radix Sort, stock | 1.204× → 1.188× | +1.3% | 1.219× → 1.220× | -0.1% |
| Stencil 2D, small | 1.087× → 1.107× | -1.8% | 2.125× → 2.325× | -8.6% |
| Backprop, small | 0.987× → 0.985× ✓ | +0.2% | 0.980× → 0.978× ✓ | +0.1% |
| MD Grid, large | 0.995× → 0.983× ✓ | +1.3% | 0.983× → 0.970× ✓ | +1.4% |
| Stencil 3D, large | 0.997× → 0.972× | +2.6% | 0.941× → 0.933× ✓ | +0.8% |
| Backprop, large | 0.949× → 0.950× ✓ | -0.1% | 0.946× → 0.947× ✓ | -0.1% |
| Backprop, stock | 0.952× → 0.950× ✓ | +0.3% | 0.947× → 0.948× ✓ | -0.1% |
| Merge Sort, small | 0.938× → 0.932× ✓ | +0.6% | 0.818× → 0.815× ✓ | +0.4% |
| Stencil 3D, small | 0.881× → 0.925× ✓ | -4.8% | 1.102× → 1.090× | +1.2% |
| MD KNN, large | 0.854× → 0.859× ✓ | -0.7% | 0.816× → 0.810× ✓ | +0.7% |
| MD KNN, stock | 0.847× → 0.818× ✓ | +3.5% | 0.933× → 0.890× ✓ | +4.7% |
| Stencil 3D, stock | 0.594× → 0.596× ✓ | -0.3% | 0.537× → 0.525× ✓ | +2.2% |
| Merge Sort, stock | 0.572× → 0.587× ✓ | -2.5% | 0.550× → 0.556× ✓ | -1.0% |
| Needleman–Wunsch, stock | 0.547× → 0.551× ✓ | -0.7% | 0.612× → 0.591× ✓ | +3.7% |
| Merge Sort, large | 0.514× → 0.511× ✓ | +0.5% | 0.503× → 0.504× ✓ | -0.1% |
| Needleman–Wunsch, large | 0.445× → 0.444× ✓ | +0.3% | 0.457× → 0.459× ✓ | -0.3% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.368× → 9.334× | +0.4% | 9.067× → 9.125× | -0.6% |
| AES | 8.391× → 8.312× | +1.0% | 9.434× → 9.534× | -1.0% |
| Viterbi | 8.086× → 8.074× | +0.2% | 8.135× → 8.113× | +0.3% |
| FFT Transpose | 6.889× → 6.872× | +0.2% | 6.845× → 6.727× | +1.8% |
| BFS Queue | 2.766× → 2.752× | +0.5% | 2.940× → 2.793× | +5.3% |
| BFS Bulk | 2.442× → 2.395× | +2.0% | 2.289× → 2.241× | +2.1% |
| GEMM Blocked | 2.244× → 2.252× | -0.4% | 2.142× → 2.136× | +0.3% |
| KMP | 1.769× → 1.771× | -0.1% | 1.762× → 1.761× | 0.0% |
| GEMM Cubic | 0.271× → 0.272× ✓ | -0.4% | 0.267× → 0.267× ✓ | +0.2% |

## Compiler evidence

The previous entry sampled at two periods places 2.1% to 2.7% of generated-code samples on the range continuation code, 47.0% to 57.1% in the four-origin arithmetic loop and 4.8% to 7.8% in its separate mixed-guard path. A sample share does not predict a speedup.

Wide vector stack reads increase from six to eight per common member. The two-origin path has one extra pointer reload on stock. The continuation table below excludes those costs. Each pair of measurements includes both effects.

A single loop keeps the current range, cursor and sums across consecutive nonempty records. Only an admitted successor loads a new pair of limits. The loop uses the one-based ordinal and a biased base, so both full and mixed groups use the original byte addresses.

The original and decoded forms matched all 30 strict C references. There were 512 direct and packed memo checks, including a three-origin span ending at the physical limit, plus 162 linked recovery checks.

Retain the small-input improvement. Four matched placements put small MD Grid complete calls at 1.762× → 1.594× (+10.53%, 95% +4.40% to +15.08%) and compiled entry at 1.484× → 1.390× (+6.79%, +2.52% to +12.85%). The direction reverses the earlier small complete-call loss in a fresh comparison with the current compiler. Stock moves −1.53% and −0.89%, and large +0.68% and +0.83%. These four changes remain inconclusive. Large stays below parity at both boundaries. Each ordinary wide range continuation drops from 34 to 19 instructions, while duplicate literal loads remain a cost in the wide arithmetic loop. The test cohort passed all 641 focused checks.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## MD Grid placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First division matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.863× → 1.607× | +16.0% (+1.0% to +29.7%) | +10.9% (+5.7% to +19.9%) | +10.2% (-2.7% to +19.7%) | +5.3% (-7.9% to +12.8%) | +10.5% (+4.4% to +15.1%) |
| md-grid/small | Compiled entry | 1.481× → 1.335× | +10.9% (-1.7% to +20.8%) | +7.2% (+1.9% to +20.0%) | +2.6% (-7.0% to +16.1%) | +6.6% (-1.7% to +14.7%) | +6.8% (+2.5% to +12.8%) |
| md-grid/stock | Complete call | 1.191× → 1.217× | -2.1% (-4.3% to +1.7%) | +1.8% (-2.7% to +12.3%) | -4.9% (-9.9% to +9.2%) | -0.8% (-8.9% to +8.7%) | -1.5% (-3.9% to +3.8%) |
| md-grid/stock | Compiled entry | 1.165× → 1.146× | +1.7% (-5.5% to +3.3%) | +2.0% (-9.2% to +9.8%) | -0.7% (-5.5% to +2.3%) | -6.4% (-12.3% to +7.7%) | -0.9% (-4.3% to +3.1%) |
| md-grid/large | Complete call | 0.995× → 0.983× | +1.3% (+0.4% to +2.2%) | +1.3% (-3.2% to +9.2%) | +0.4% (-6.7% to +1.3%) | -0.2% (-1.1% to +0.5%) | +0.7% (-1.3% to +2.7%) |
| md-grid/large | Compiled entry | 0.983× → 0.970× | +1.4% (+1.0% to +1.8%) | +1.0% (+0.6% to +2.1%) | +0.9% (-6.7% to +7.6%) | 0.0% (-0.3% to +0.9%) | +0.8% (-1.1% to +2.7%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.762× | 1.594× | +10.5% (+4.4% to +15.1%) | 1.6479× |
| md-grid/small | Compiled entry | 1.484× | 1.390× | +6.8% (+2.5% to +12.8%) | 1.4406× |
| md-grid/stock | Complete call | 1.157× | 1.175× | -1.5% (-3.9% to +3.8%) | 1.1965× |
| md-grid/stock | Compiled entry | 1.114× | 1.124× | -0.9% (-4.3% to +3.1%) | 1.1434× |
| md-grid/large | Complete call | 0.995× | 0.989× | +0.7% (-1.3% to +2.7%) | 0.9921× |
| md-grid/large | Compiled entry | 0.984× | 0.976× | +0.8% (-1.1% to +2.7%) | 0.9790× |

## Traversal work

Counts follow the admitted nonempty records on the frozen inputs. Member visits count a shared iteration once and omit any packing. Member order, mixed-guard work and all logical visits agree. Mixed groups still evaluate the original branch on each lane. Wide stack bytes count vector reloads on the common path of each wide iteration whose first comparisons permit vector arithmetic.

| Case | Groups of three | Single-origin traversals | Member visits | Mixed guard lanes | Wide loop instructions | Wide stack reads per iteration | Wide stack bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | 8 | 9 → 9 | 1,544 → 1,544 | 324 → 324 | 65 → 65 | 6 → 8 | 79,392 → 105,856 |
| md-grid/stock | 20 | 14 → 14 | 5,253 → 5,253 | 916 → 916 | 65 → 65 | 6 → 8 | 327,936 → 437,248 |
| md-grid/large | 67 | 42 → 42 | 19,631 → 19,631 | 2,816 → 2,816 | 64 → 65 | 6 → 8 | 1,191,072 → 1,588,096 |

## Common range transitions

The census includes only a wide group ending in a uniform update with another nonempty record following it. Counts exclude final exits and mixed guard continuations. Disassembly and timed words agree on the transition paths as well as the arithmetic loops.

| Case | Transitions | Instructions per transition | Total vector stack traffic in transitions (B) |
| --- | ---: | ---: | ---: |
| md-grid/small | 226 | 34 → 19 | 54,240 → 36,160 |
| md-grid/stock | 819 | 34 → 19 | 170,352 → 131,040 |
| md-grid/large | 3,150 | 34 → 19 | 705,600 → 504,000 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.080× → 1.083× |
| Compiled entry | 1.135× → 1.123× |

Cases below the unrounded upper 95% bound at both boundaries went from 11/30 to 12/30.
