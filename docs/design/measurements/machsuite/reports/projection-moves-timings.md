# MachSuite timings for Mech `596268c2ad`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `d1703f56a7` and `596268c2ad` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.249× → 1.235× | +1.2% | 6/30 | 1.325× → 1.332× | -0.5% | 5/30 |
| Frozen holdout | 3.606× → 3.565× | +1.1% | 1/9 | 3.567× → 3.574× | -0.2% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 1.926× → 1.939× | -0.6% | 2.400× → 2.384× | +0.7% |
| MD Grid, small | 2.067× → 1.935× | +6.8% | 1.891× → 1.858× | +1.8% |
| SpMV CRS, stock | 1.908× → 1.871× | +2.0% | 1.810× → 1.760× | +2.8% |
| Radix Sort, small | 1.614× → 1.593× | +1.4% | 1.554× → 1.514× | +2.7% |
| SpMV ELLPACK, small | 1.529× → 1.588× | -3.7% | 1.483× → 1.518× | -2.3% |
| SpMV CRS, small | 1.589× → 1.529× | +3.9% | 1.536× → 1.500× | +2.4% |
| MD KNN, small | 1.443× → 1.493× | -3.4% | 1.323× → 1.323× | 0.0% |
| Backprop, stock | 1.424× → 1.460× | -2.5% | 1.426× → 1.427× | -0.1% |
| MD Grid, stock | 1.524× → 1.456× | +4.7% | 1.425× → 1.597× | -10.8% |
| SpMV ELLPACK, stock | 1.457× → 1.439× | +1.2% | 1.760× → 1.808× | -2.7% |
| Backprop, small | 1.434× → 1.434× | 0.0% | 1.432× → 1.435× | -0.2% |
| MD Grid, large | 1.346× → 1.434× | -6.1% | 1.510× → 1.413× | +6.8% |
| Backprop, large | 1.479× → 1.420× | +4.2% | 1.419× → 1.422× | -0.2% |
| Radix Sort, large | 1.384× → 1.383× | +0.1% | 1.390× → 1.404× | -1.0% |
| Needleman–Wunsch, small | 1.605× → 1.374× | +16.8% | 1.817× → 1.888× | -3.8% |
| Stencil 3D, large | 1.296× → 1.310× | -1.1% | 1.315× → 1.294× | +1.6% |
| Stencil 2D, large | 1.273× → 1.281× | -0.7% | 1.517× → 1.513× | +0.3% |
| Radix Sort, stock | 1.265× → 1.267× | -0.2% | 1.297× → 1.285× | +0.9% |
| SpMV ELLPACK, large | 1.270× → 1.185× | +7.1% | 1.391× → 1.409× | -1.3% |
| Merge Sort, small | 1.177× → 1.138× | +3.4% | 1.080× → 1.101× | -1.9% |
| MD KNN, stock | 1.029× → 1.092× | -5.8% | 1.076× → 1.141× | -5.7% |
| SpMV CRS, large | 1.150× → 1.087× | +5.8% | 1.497× → 1.638× | -8.7% |
| Stencil 2D, small | 1.125× → 1.057× | +6.4% | 2.184× → 2.078× | +5.1% |
| MD KNN, large | 0.998× → 1.048× | -4.7% | 0.984× → 1.030× | -4.4% |
| Stencil 3D, small | 0.863× → 0.863× ✓ | 0.0% | 1.158× → 1.105× | +4.7% |
| Merge Sort, stock | 0.822× → 0.812× ✓ | +1.3% | 0.821× → 0.828× ✓ | -0.9% |
| Needleman–Wunsch, stock | 0.792× → 0.780× ✓ | +1.7% | 0.888× → 0.883× ✓ | +0.6% |
| Merge Sort, large | 0.776× → 0.778× ✓ | -0.1% | 0.767× → 0.768× ✓ | -0.2% |
| Stencil 3D, stock | 0.731× → 0.736× ✓ | -0.7% | 0.677× → 0.682× ✓ | -0.7% |
| Needleman–Wunsch, large | 0.700× → 0.692× ✓ | +1.2% | 0.740× → 0.734× ✓ | +0.8% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.615× → 9.629× | -0.1% | 9.238× → 9.258× | -0.2% |
| AES | 9.468× → 9.263× | +2.2% | 10.364× → 10.292× | +0.7% |
| Viterbi | 8.267× → 8.150× | +1.4% | 8.494× → 8.298× | +2.4% |
| FFT Transpose | 6.939× → 6.849× | +1.3% | 6.673× → 6.531× | +2.2% |
| BFS Queue | 3.713× → 3.537× | +5.0% | 3.613× → 3.594× | +0.5% |
| GEMM Blocked | 2.970× → 2.974× | -0.1% | 2.860× → 2.802× | +2.1% |
| BFS Bulk | 2.895× → 2.825× | +2.5% | 2.727× → 2.916× | -6.5% |
| KMP | 2.273× → 2.308× | -1.5% | 2.281× → 2.322× | -1.8% |
| GEMM Cubic | 0.272× → 0.273× ✓ | -0.3% | 0.268× → 0.270× ✓ | -0.7% |

## Compiler evidence

Selected on the optimization cases before timing the nine frozen holdouts. A projected array can take a retiring source's last reference on a proven control-flow edge. Other consumers still acquire independent references. The emitter suppresses the matching release and clears the source. No input or numerical rule changed.

The emitted code changed for 18 optimization cases. On MD KNN the selected edge drops 285, 768 and 2,403 retain/release pairs across the three sizes. MD Grid drops only three per invocation. A linked-code audit verified the two timed roots against each object, accounting for Arm relocations. All 1,206 additional linked checks on changed workloads passed with original and decoded programs.

Supported complete-call gains include small Needleman–Wunsch (+16.8%), small MD Grid (+6.8%), small merge sort (+3.4%) and large Backprop (+4.2%). Small radix sort gained 2.7% at entry. Stock and large MD KNN regressed at both boundaries, stock Backprop regressed on the complete call and stock MD Grid regressed at entry. Differences on byte-identical executables receive no credit.

The MD KNN hot loop still executes 80 instructions per four neighbors. In the stock profile, its sample share moved from 71.7% to 64.6%. More samples fell elsewhere in the root. The shift motivates inspecting the row boundary, without isolating a causal instruction.

A broad test run found a stale ABI 42 expectation on a scanner test. The separate test-only commit 8c4d37aa04 checks the current ABI and rejects versions 42 and 47. All 545 selected tests then passed. The compiler timings remain those of 596268c2ad.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
