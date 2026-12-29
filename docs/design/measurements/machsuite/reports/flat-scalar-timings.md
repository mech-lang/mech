# MachSuite timings for Mech `6fddb01d70`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `0c3efcc96d` and `6fddb01d70` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.291× → 1.288× | +0.3% | 6/30 | 1.372× → 1.368× | +0.3% | 5/30 |
| Frozen holdout | 3.636× → 3.640× | -0.1% | 1/9 | 3.716× → 3.721× | -0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.152× → 2.215× | -2.8% | 2.500× → 2.476× | +1.0% |
| MD Grid, small | 2.128× → 1.978× | +7.6% | 2.071× → 1.984× | +4.4% |
| MD KNN, small | 1.631× → 1.674× | -2.5% | 1.530× → 1.507× | +1.5% |
| SpMV CRS, stock | 1.732× → 1.661× | +4.3% | 1.398× → 1.476× | -5.3% |
| SpMV CRS, small | 1.552× → 1.626× | -4.6% | 1.501× → 1.518× | -1.1% |
| Backprop, small | 1.668× → 1.605× | +3.9% | 1.657× → 1.602× | +3.4% |
| Backprop, stock | 1.639× → 1.597× | +2.6% | 1.644× → 1.597× | +3.0% |
| Backprop, large | 1.637× → 1.590× | +2.9% | 1.637× → 1.590× | +2.9% |
| Radix Sort, small | 1.566× → 1.581× | -0.9% | 1.623× → 1.607× | +0.9% |
| MD Grid, stock | 1.615× → 1.557× | +3.8% | 1.379× → 1.393× | -1.0% |
| MD Grid, large | 1.519× → 1.527× | -0.6% | 1.516× → 1.513× | +0.2% |
| SpMV CRS, large | 1.451× → 1.507× | -3.7% | 1.589× → 1.528× | +4.0% |
| SpMV ELLPACK, small | 1.473× → 1.474× | 0.0% | 1.404× → 1.485× | -5.4% |
| SpMV ELLPACK, stock | 1.492× → 1.459× | +2.2% | 2.010× → 1.869× | +7.6% |
| Needleman–Wunsch, small | 1.397× → 1.397× | 0.0% | 1.736× → 1.733× | +0.2% |
| Radix Sort, large | 1.398× → 1.396× | +0.1% | 1.388× → 1.393× | -0.4% |
| Stencil 2D, large | 1.377× → 1.353× | +1.8% | 1.609× → 1.601× | +0.5% |
| Stencil 3D, large | 1.317× → 1.347× | -2.2% | 1.299× → 1.302× | -0.2% |
| Radix Sort, stock | 1.271× → 1.263× | +0.6% | 1.306× → 1.310× | -0.3% |
| SpMV ELLPACK, large | 1.263× → 1.222× | +3.4% | 1.423× → 1.488× | -4.4% |
| Merge Sort, small | 1.166× → 1.175× | -0.8% | 1.098× → 1.077× | +1.9% |
| MD KNN, large | 1.117× → 1.131× | -1.2% | 1.093× → 1.099× | -0.5% |
| MD KNN, stock | 1.152× → 1.123× | +2.6% | 1.236× → 1.233× | +0.2% |
| Stencil 2D, small | 1.057× → 1.094× | -3.4% | 2.588× → 2.764× | -6.4% |
| Stencil 3D, small | 0.841× → 0.856× ✓ | -1.8% | 1.189× → 1.148× | +3.5% |
| Merge Sort, stock | 0.827× → 0.828× ✓ | -0.1% | 0.817× → 0.810× ✓ | +0.9% |
| Needleman–Wunsch, stock | 0.787× → 0.794× ✓ | -0.9% | 0.884× → 0.889× ✓ | -0.5% |
| Merge Sort, large | 0.777× → 0.777× ✓ | 0.0% | 0.771× → 0.770× ✓ | 0.0% |
| Stencil 3D, stock | 0.736× → 0.733× ✓ | +0.4% | 0.672× → 0.683× ✓ | -1.7% |
| Needleman–Wunsch, large | 0.694× → 0.697× ✓ | -0.5% | 0.730× → 0.730× ✓ | 0.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 10.577× → 10.685× | -1.0% | 15.333× → 15.500× | -1.1% |
| FFT | 9.253× → 9.239× | +0.1% | 9.421× → 9.359× | +0.7% |
| Viterbi | 8.428× → 8.414× | +0.2% | 8.365× → 8.363× | 0.0% |
| FFT Transpose | 6.811× → 6.731× | +1.2% | 6.762× → 6.745× | +0.2% |
| BFS Queue | 3.685× → 3.690× | -0.1% | 3.597× → 3.574× | +0.6% |
| BFS Bulk | 2.996× → 3.013× | -0.6% | 2.754× → 2.776× | -0.8% |
| GEMM Blocked | 2.938× → 2.946× | -0.3% | 2.787× → 2.789× | -0.1% |
| KMP | 2.212× → 2.221× | -0.4% | 2.239× → 2.235× | +0.2% |
| GEMM Cubic | 0.275× → 0.276× ✓ | -0.2% | 0.268× → 0.270× ✓ | -1.0% |

## Compiler evidence

Scalar broadcasts retain the admitted shape of the matrix. One flat packed traversal now spans row boundaries, with an odd tail only at the end. Multiple matrix-by-scalar divisions share one native loop so each completed denominator, including square roots, is passed in once. No reciprocal, reassociation, added scratch or relaxation of the original checks is involved. The compiler uses operand types and the count of reachable division sites.

On each Backprop size the generated entry shrinks from 74,184 bytes to 70,632. The new division function adds 92 bytes, for a net saving of 3,460 bytes. Entry stack storage rises from 5,440 to 5,472 bytes. The previous entry had 14 copies of a packed division instruction. The new one calls a single loop with one packed division per continuing pair, no stack operations on that path, and no square root inside it. The six original square roots stay in the entry. The untimed first attempt put a square root inside each of six inlined packed loops. Its code and disassembly are retained.

Per training example, the six normalization results have 5,251 cells. A 64 by 13 matrix changes from 384 packed divisions and 64 scalar tails to 416 packed divisions and no scalar tail. A 64 by 1 vector changes from 64 scalar divisions to 32 packed divisions. Every quotient keeps its input bits and operand order. The ordinary row and column paths remain available for genuine matrix broadcasts.

Every changed comparison improved with a positive paired 95% speedup interval. The Backprop complete-call geometric mean moves from 1.648× to 1.597× (+3.2%). Compiled entry moves from 1.646× to 1.596× (+3.1%). The 27 other optimization cases have identical executables in the two Mech roles. Selection preceded holdout. All nine holdout binaries were also unchanged.

All 383 focused tests passed. Across 72 source and decoded comparisons, 43,560 inputs covered operand order, signed zero, subnormals, NaNs, infinities, division by zero, shapes, short spans and caller data immutability. The 114 linked training comparisons also checked allocation denials, retry and exact failure origins. Both forms of all 39 benchmarks matched their references. The raw timing audit verified 3,744 triplets.

Separate profiles put 11.0% to 12.6% of the new entry samples in the division function. The packed division loops of the parent accounted for 11.5% to 13.0%. These scopes differ slightly. The native loop bytes were verified in both timed binaries and in the profiled stock and large entries.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
