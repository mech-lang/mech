# MachSuite timings for Mech `41b8dd4756`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `6fddb01d70` and `41b8dd4756` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.269× → 1.263× | +0.5% | 6/30 | 1.369× → 1.364× | +0.4% | 5/30 |
| Frozen holdout | 3.653× → 3.668× | -0.4% | 1/9 | 3.724× → 3.713× | +0.3% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 1.983× → 1.976× | +0.3% | 2.550× → 2.508× | +1.7% |
| MD Grid, small | 1.867× → 1.940× | -3.8% | 2.076× → 1.975× | +5.1% |
| SpMV CRS, stock | 1.764× → 1.781× | -1.0% | 1.366× → 1.406× | -2.8% |
| MD KNN, small | 1.695× → 1.702× | -0.4% | 1.536× → 1.544× | -0.5% |
| Radix Sort, small | 1.576× → 1.584× | -0.5% | 1.615× → 1.600× | +1.0% |
| SpMV CRS, small | 1.637× → 1.561× | +4.8% | 1.692× → 1.731× | -2.2% |
| SpMV ELLPACK, small | 1.583× → 1.527× | +3.6% | 1.518× → 1.590× | -4.5% |
| SpMV ELLPACK, stock | 1.426× → 1.516× | -6.0% | 1.905× → 1.958× | -2.7% |
| MD Grid, stock | 1.494× → 1.503× | -0.6% | 1.415× → 1.433× | -1.3% |
| MD Grid, large | 1.430× → 1.460× | -2.1% | 1.330× → 1.464× | -9.2% |
| Backprop, small | 1.604× → 1.436× | +11.7% | 1.607× → 1.434× | +12.0% |
| Backprop, stock | 1.598× → 1.430× | +11.8% | 1.595× → 1.453× | +9.8% |
| Backprop, large | 1.587× → 1.419× | +11.8% | 1.590× → 1.420× | +11.9% |
| Needleman–Wunsch, small | 1.384× → 1.408× | -1.7% | 1.776× → 1.792× | -0.9% |
| Stencil 2D, large | 1.385× → 1.379× | +0.5% | 1.603× → 1.605× | -0.1% |
| Radix Sort, large | 1.379× → 1.375× | +0.3% | 1.399× → 1.401× | -0.2% |
| Stencil 3D, large | 1.289× → 1.298× | -0.7% | 1.289× → 1.292× | -0.2% |
| SpMV ELLPACK, large | 1.211× → 1.254× | -3.5% | 1.457× → 1.542× | -5.5% |
| SpMV CRS, large | 1.435× → 1.252× | +14.6% | 1.573× → 1.593× | -1.3% |
| Radix Sort, stock | 1.256× → 1.245× | +0.9% | 1.311× → 1.327× | -1.2% |
| Merge Sort, small | 1.158× → 1.182× | -2.0% | 1.072× → 1.087× | -1.4% |
| MD KNN, stock | 1.089× → 1.129× | -3.6% | 1.259× → 1.250× | +0.7% |
| MD KNN, large | 1.101× → 1.117× | -1.5% | 1.107× → 1.084× | +2.2% |
| Stencil 2D, small | 1.029× → 1.117× | -7.8% | 2.445× → 2.445× | 0.0% |
| Stencil 3D, small | 0.818× → 0.864× ✓ | -5.3% | 1.184× → 1.158× | +2.3% |
| Merge Sort, stock | 0.838× → 0.836× ✓ | +0.2% | 0.804× → 0.815× ✓ | -1.3% |
| Needleman–Wunsch, stock | 0.799× → 0.799× ✓ | -0.1% | 0.887× → 0.883× ✓ | +0.4% |
| Merge Sort, large | 0.777× → 0.778× ✓ | -0.1% | 0.767× → 0.770× ✓ | -0.5% |
| Stencil 3D, stock | 0.724× → 0.726× ✓ | -0.2% | 0.691× → 0.683× ✓ | +1.2% |
| Needleman–Wunsch, large | 0.688× → 0.699× ✓ | -1.5% | 0.725× → 0.716× ✓ | +1.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.368× → 11.329× | +0.3% | 14.612× → 15.112× | -3.3% |
| FFT | 9.267× → 9.376× | -1.2% | 9.349× → 9.445× | -1.0% |
| Viterbi | 8.594× → 8.621× | -0.3% | 8.678× → 8.683× | -0.1% |
| FFT Transpose | 6.337× → 6.474× | -2.1% | 6.457× → 6.457× | 0.0% |
| BFS Queue | 3.697× → 3.725× | -0.8% | 3.811× → 3.636× | +4.8% |
| BFS Bulk | 3.089× → 3.112× | -0.7% | 2.746× → 2.746× | 0.0% |
| GEMM Blocked | 2.940× → 2.943× | -0.1% | 2.772× → 2.780× | -0.3% |
| KMP | 2.221× → 2.211× | +0.5% | 2.261× → 2.219× | +1.9% |
| GEMM Cubic | 0.271× → 0.269× ✓ | +0.6% | 0.274× → 0.272× ✓ | +0.6% |

## Compiler evidence

The compiler can recover a complete matrix of cells from a checked, one-based ordinal when vector reads divide that ordinal by a common width and take its remainder. A runtime guard checks the grid, row stride, complete groups, shapes, spans and independence of the private output. The existing packed map then advances both axes directly. Other shapes and invalid data retain the original checked path. No benchmark dimensions, names or supplied scratch are used.

Two Backprop updates previously reconstructed and checked indices for 1,024 cells per training example. The dense traversal accounts for 41,984, 166,912 and 333,824 cells at small, stock and large sizes. Each example replaces those individual scalar results with 480 packed pairs and 64 scalar tails, preserving the operand order. The original dense update remains packed.

All three generated entries change from one to three two-row packed loops. Instruction samples reached every loop in both stock and large executions at both sampling periods. At stock, the first period caught 29, 1,407 and 192 samples in the respective loops. These counts demonstrate execution, not a standalone speedup. Root code grows from 70,632 to 74,024 bytes, and its frame grows from 5,472 to 5,520 bytes.

The Backprop complete-call geometric mean moves from 1.597× to 1.428× (+11.8%). Compiled entry moves from 1.597× to 1.436× (+11.3%). Each of the six paired speedup intervals is above 1×. The 27 other optimization cases are byte-identical between the builds. Selection preceded holdout qualification. All nine holdout binaries were also unchanged.

All 384 focused tests passed. The 12,012 direct comparisons cover 28 original and decoded fixtures including shapes unrelated to the measured cases, partial groups, rejected index patterns, signed zeros, nonfinite values, short spans, exact error origins, ownership and payload counts. Another 114 linked comparisons cover allocation denial and recovery. All 39 cases matched Clang in both source and decoded forms. The timing audit verified 3,744 triplets.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
