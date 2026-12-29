# MachSuite timings for Mech `6802f5311e`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `16e1e70b0b` and `6802f5311e` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.315× → 1.319× | -0.3% | 6/30 | 1.382× → 1.391× | -0.7% | 5/30 |
| Frozen holdout | 3.678× → 3.671× | +0.2% | 1/9 | 3.675× → 3.705× | -0.8% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 2.087× → 2.138× | -2.4% | 2.030× → 2.064× | -1.6% |
| Stencil 2D, stock | 2.329× → 2.110× | +10.4% | 2.754× → 2.541× | +8.4% |
| MD KNN, small | 1.706× → 1.779× | -4.1% | 1.470× → 1.462× | +0.5% |
| MD Grid, stock | 1.666× → 1.771× | -6.0% | 1.630× → 1.650× | -1.2% |
| SpMV CRS, stock | 1.719× → 1.719× | 0.0% | 1.410× → 1.440× | -2.1% |
| SpMV ELLPACK, small | 1.571× → 1.700× | -7.5% | 1.483× → 1.449× | +2.4% |
| MD Grid, large | 1.629× → 1.654× | -1.5% | 1.667× → 1.628× | +2.4% |
| Backprop, small | 1.657× → 1.652× | +0.3% | 1.663× → 1.650× | +0.8% |
| SpMV CRS, small | 1.697× → 1.652× | +2.8% | 1.519× → 1.611× | -5.7% |
| Backprop, stock | 1.642× → 1.643× | -0.1% | 1.646× → 1.647× | 0.0% |
| Backprop, large | 1.635× → 1.633× | +0.1% | 1.635× → 1.635× | 0.0% |
| Radix Sort, small | 1.639× → 1.607× | +2.0% | 1.586× → 1.578× | +0.5% |
| SpMV ELLPACK, stock | 1.517× → 1.517× | 0.0% | 1.870× → 1.820× | +2.7% |
| Needleman–Wunsch, small | 1.401× → 1.405× | -0.3% | 1.733× → 1.803× | -3.9% |
| Stencil 3D, large | 1.312× → 1.399× | -6.2% | 1.291× → 1.391× | -7.2% |
| Radix Sort, large | 1.403× → 1.391× | +0.8% | 1.428× → 1.421× | +0.5% |
| SpMV CRS, large | 1.407× → 1.383× | +1.7% | 1.569× → 1.562× | +0.4% |
| Stencil 2D, large | 1.374× → 1.383× | -0.6% | 1.609× → 1.591× | +1.1% |
| Radix Sort, stock | 1.280× → 1.290× | -0.7% | 1.342× → 1.345× | -0.2% |
| SpMV ELLPACK, large | 1.266× → 1.213× | +4.4% | 1.368× → 1.474× | -7.1% |
| Merge Sort, small | 1.167× → 1.173× | -0.5% | 1.071× → 1.083× | -1.1% |
| MD KNN, stock | 1.139× → 1.130× | +0.8% | 1.220× → 1.214× | +0.5% |
| MD KNN, large | 1.122× → 1.121× | +0.1% | 1.092× → 1.087× | +0.5% |
| Stencil 2D, small | 1.037× → 1.037× | 0.0% | 2.421× → 2.369× | +2.2% |
| Stencil 3D, small | 0.971× → 0.882× ✓ | +10.1% | 1.224× → 1.237× | -1.0% |
| Merge Sort, stock | 0.842× → 0.837× ✓ | +0.6% | 0.807× → 0.800× ✓ | +0.9% |
| Stencil 3D, stock | 0.755× → 0.823× ✓ | -8.3% | 0.686× → 0.783× ✓ | -12.4% |
| Needleman–Wunsch, stock | 0.786× → 0.791× ✓ | -0.7% | 0.887× → 0.884× ✓ | +0.4% |
| Merge Sort, large | 0.776× → 0.778× ✓ | -0.3% | 0.770× → 0.769× ✓ | +0.2% |
| Needleman–Wunsch, large | 0.696× → 0.698× ✓ | -0.3% | 0.729× → 0.727× ✓ | +0.3% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.620× → 11.388× | +2.0% | 14.833× → 15.500× | -4.3% |
| FFT | 9.253× → 9.288× | -0.4% | 9.361× → 9.432× | -0.7% |
| Viterbi | 8.671× → 8.658× | +0.1% | 8.673× → 8.683× | -0.1% |
| FFT Transpose | 6.539× → 6.493× | +0.7% | 6.453× → 6.440× | +0.2% |
| BFS Queue | 3.724× → 3.781× | -1.5% | 3.665× → 3.754× | -2.4% |
| BFS Bulk | 3.125× → 3.053× | +2.3% | 2.691× → 2.691× | 0.0% |
| GEMM Blocked | 2.860× → 2.921× | -2.1% | 2.737× → 2.721× | +0.6% |
| KMP | 2.245× → 2.225× | +0.9% | 2.222× → 2.230× | -0.4% |
| GEMM Cubic | 0.270× → 0.271× ✓ | -0.4% | 0.262× → 0.262× ✓ | -0.1% |

## Compiler evidence

The compiler can place packed signed values at the end of a private, unpublished output when every complete output row, including a possible paired row, ends before the earliest future packed read. Output writes advance eight bytes per cell, packed reads four. Edge loads still read the original input. Unproved geometries keep separate scratch. A failed check discards the unpublished output and recovers through the ordinary compact path.

Stock Stencil 2D now makes one payload request instead of two, removing a 32,768-byte allocation. It improved from 2.329× to 2.110× (+10.4%) on complete calls and 2.754× to 2.541× (+8.4%) on entry. Small Stencil 3D no longer needs an 8,128-byte stack buffer. Its complete calls improved from 0.971× to 0.882× (+10.1%) with an inconclusive entry change. The three gains have positive paired 95% intervals.

Stock and large Stencil 3D each shed one allocation, of 65,408 and 153,408 bytes respectively. Both regressed. Stock moved from 0.755× to 0.823× (−8.3%) on complete calls and 0.686× to 0.783× (−12.4%) on entry. Large moved from 1.312× to 1.399× (−6.2%) and 1.291× to 1.391× (−7.2%). The four changed cases together gained 1.1% complete and lost 3.4% on entry. Retain the supported gains and target the regressions in a separate experiment. The decision preceded holdout qualification.

The main 3D vector loops grew from 29 to 30 instructions because they recompute a packed base address. All measured entry addresses were matched. The internal window functions moved in three changed objects, so branch placement remains a possible contributor. Sampled and timed window instructions matched at both boundaries. The 26 other optimization executables and nine holdout executables were identical between builds.

All 381 focused tests passed. A standalone copy of the compiled placement rule checked 8,275,908 layouts and 32,135,689 admitted row groups, including 16,356 exact boundaries. Another 4,608 generated comparisons checked 1,156,032 words. The 964 linked comparisons matched status, origin, contents, copied bytes and reclamation, with allocation differences limited to the removed scratch. Denial of that old allocation was checked against the new result. All 3,744 scheduled triplets passed verification.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
