# MachSuite timings for Mech `ff41a9cf89`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `527da6d673` and `ff41a9cf89` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.306× → 1.287× | +1.5% | 6/30 | 1.374× → 1.370× | +0.3% | 5/30 |
| Frozen holdout | 3.564× → 3.569× | -0.1% | 1/9 | 3.546× → 3.556× | -0.3% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.024× → 2.024× | 0.0% | 2.575× → 2.558× | +0.6% |
| MD Grid, small | 1.898× → 1.967× | -3.5% | 2.056× → 2.033× | +1.1% |
| SpMV CRS, stock | 1.746× → 1.713× | +1.9% | 1.425× → 1.302× | +9.4% |
| Backprop, small | 1.668× → 1.667× | +0.1% | 1.665× → 1.653× | +0.7% |
| Backprop, stock | 1.644× → 1.646× | -0.1% | 1.645× → 1.647× | -0.1% |
| Backprop, large | 1.635× → 1.638× | -0.2% | 1.637× → 1.637× | 0.0% |
| SpMV CRS, small | 1.681× → 1.636× | +2.8% | 1.596× → 1.674× | -4.6% |
| MD KNN, small | 1.617× → 1.630× | -0.8% | 1.455× → 1.447× | +0.5% |
| Radix Sort, small | 1.667× → 1.622× | +2.8% | 1.613× → 1.621× | -0.5% |
| SpMV ELLPACK, small | 1.600× → 1.543× | +3.7% | 1.517× → 1.535× | -1.2% |
| SpMV ELLPACK, stock | 1.548× → 1.513× | +2.3% | 1.817× → 1.836× | -1.1% |
| MD Grid, stock | 1.599× → 1.490× | +7.3% | 1.451× → 1.399× | +3.7% |
| MD Grid, large | 1.555× → 1.450× | +7.2% | 1.512× → 1.519× | -0.4% |
| Needleman–Wunsch, small | 1.435× → 1.393× | +3.0% | 1.780× → 1.726× | +3.2% |
| Radix Sort, large | 1.400× → 1.387× | +1.0% | 1.428× → 1.418× | +0.7% |
| Stencil 2D, large | 1.389× → 1.377× | +0.9% | 1.620× → 1.618× | +0.1% |
| SpMV ELLPACK, large | 1.223× → 1.331× | -8.2% | 1.417× → 1.423× | -0.4% |
| Stencil 3D, large | 1.305× → 1.328× | -1.7% | 1.306× → 1.300× | +0.5% |
| Radix Sort, stock | 1.296× → 1.320× | -1.9% | 1.346× → 1.341× | +0.4% |
| SpMV CRS, large | 1.593× → 1.242× | +28.2% | 1.588× → 1.595× | -0.4% |
| Merge Sort, small | 1.183× → 1.160× | +2.0% | 1.083× → 1.083× | 0.0% |
| MD KNN, stock | 1.164× → 1.140× | +2.1% | 1.246× → 1.237× | +0.7% |
| MD KNN, large | 1.122× → 1.126× | -0.3% | 1.093× → 1.102× | -0.8% |
| Stencil 2D, small | 1.138× → 1.088× | +4.5% | 2.417× → 2.500× | -3.3% |
| Stencil 3D, small | 0.836× → 0.873× ✓ | -4.3% | 1.103× → 1.102× | 0.0% |
| Merge Sort, stock | 0.840× → 0.838× ✓ | +0.1% | 0.819× → 0.813× ✓ | +0.8% |
| Needleman–Wunsch, stock | 0.791× → 0.793× ✓ | -0.2% | 0.900× → 0.895× ✓ | +0.6% |
| Merge Sort, large | 0.776× → 0.778× ✓ | -0.1% | 0.771× → 0.771× ✓ | 0.0% |
| Stencil 3D, stock | 0.745× → 0.740× ✓ | +0.7% | 0.680× → 0.677× ✓ | +0.5% |
| Needleman–Wunsch, large | 0.692× → 0.690× ✓ | +0.3% | 0.733× → 0.730× ✓ | +0.4% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.468× → 9.441× | +0.3% | 9.425× → 9.463× | -0.4% |
| AES | 8.288× → 8.539× | -2.9% | 9.784× → 9.891× | -1.1% |
| Viterbi | 8.404× → 8.410× | -0.1% | 8.420× → 8.408× | +0.1% |
| FFT Transpose | 6.849× → 6.802× | +0.7% | 6.693× → 6.720× | -0.4% |
| BFS Queue | 3.705× → 3.733× | -0.7% | 3.636× → 3.627× | +0.3% |
| BFS Bulk | 3.031× → 3.013× | +0.6% | 2.734× → 2.747× | -0.5% |
| GEMM Blocked | 2.941× → 2.941× | 0.0% | 2.789× → 2.804× | -0.5% |
| KMP | 2.247× → 2.249× | -0.1% | 2.275× → 2.272× | +0.1% |
| GEMM Cubic | 0.277× → 0.274× ✓ | +1.1% | 0.270× → 0.271× ✓ | -0.2% |

## Compiler evidence

After checking that a private histogram occupies storage separate from the input, the compiler emits the unsigned increment, its store and a zero test in the same block. A zero result proves that the previous value was the maximum unsigned word. The cold edge restores that exact word before checked replay at the failing lane. No intermediate state is published. The scatter path retains the destination-length test before either store.

In each four-item group the histogram eliminates four constant moves and four comparisons while testing the same four increments for overflow. The successful path goes from 72 to 64 instructions on small and stock. On large, the histogram goes from 71 to 64 and scatter from 62 to 63 because both loops acquire one extra stack access. The number of data loads, stores and conditional branches stays fixed. The entry frame grows from 496 to 528 bytes. All programs and inputs are unchanged.

Across the three Radix Sort sizes the matched geometric means moved from 1.446× to 1.438× complete (+0.6%) and from 1.458× to 1.455× entry (+0.2%). The large complete-call gain was +1.0% (95% interval +0.4% to +1.7%). The stock complete-call loss was −1.9% (interval −3.1% to −0.6%). The four other comparisons were inconclusive. This is a deliberate tradeoff, frozen before holdout. Recovering the stock regression is the next objective.

All 383 focused tests passed. The 122,400 synthetic comparisons cover saturation at different lanes, collisions, signed conversions, sharing, shifts, offsets and short inputs. The 444 linked comparisons include original and decoded output values, error origins and resource recovery. The full timing audit covers 3,744 interleaved triplets, with every result checked.

The two hot loops account for 64–69% of sampled instructions on the candidate. Samples came from a separate diagnostic run. The parent profile used the exact same object as the fresh comparator. Loop bytes were verified against both timed binaries at each size. All 27 other optimization cases and nine holdout cases ran byte-identical executables in both Mech roles. The +1.5% whole optimization-set estimate includes a +1.6% shift on the unchanged binaries, so it cannot be attributed entirely to this change.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
