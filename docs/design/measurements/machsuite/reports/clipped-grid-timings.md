# MachSuite timings for Mech `766e52b290`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `77d91e8137` and `766e52b290` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.614× → 1.579× | +2.2% | 1/30 | 1.691× → 1.661× | +1.8% | 1/30 |
| Frozen holdout | 3.444× → 3.444× | 0.0% | 1/9 | 3.491× → 3.511× | -0.6% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.487× → 2.506× | -0.8% | 3.035× → 3.112× | -2.5% |
| Radix Sort, small | 2.291× → 2.345× | -2.3% | 2.327× → 2.318× | +0.4% |
| MD Grid, small | 2.747× → 2.236× | +22.9% | 2.624× → 2.106× | +24.6% |
| Radix Sort, large | 2.202× → 2.205× | -0.1% | 2.249× → 2.245× | +0.2% |
| Merge Sort, small | 2.070× → 2.009× | +3.0% | 1.918× → 1.909× | +0.5% |
| Radix Sort, stock | 1.974× → 1.975× | 0.0% | 2.069× → 2.058× | +0.5% |
| SpMV ELLPACK, stock | 2.080× → 1.940× | +7.2% | 2.020× → 1.920× | +5.2% |
| MD KNN, small | 1.921× → 1.878× | +2.3% | 1.722× → 1.754× | -1.8% |
| SpMV ELLPACK, small | 1.731× → 1.820× | -4.9% | 1.690× → 1.725× | -2.0% |
| SpMV CRS, stock | 1.781× → 1.773× | +0.5% | 1.372× → 1.313× | +4.5% |
| MD Grid, stock | 2.116× → 1.757× | +20.4% | 2.078× → 1.710× | +21.5% |
| Needleman–Wunsch, small | 1.687× → 1.709× | -1.3% | 2.058× → 2.085× | -1.3% |
| SpMV CRS, small | 1.693× → 1.708× | -0.9% | 1.556× → 1.630× | -4.6% |
| Backprop, large | 1.632× → 1.633× | 0.0% | 1.631× → 1.633× | -0.1% |
| Backprop, stock | 1.633× → 1.631× | +0.2% | 1.642× → 1.628× | +0.9% |
| Stencil 2D, large | 1.607× → 1.609× | -0.1% | 1.881× → 1.894× | -0.7% |
| Merge Sort, stock | 1.640× → 1.607× | +2.1% | 1.608× → 1.581× | +1.7% |
| Backprop, small | 1.651× → 1.601× | +3.1% | 1.608× → 1.599× | +0.6% |
| MD Grid, large | 1.878× → 1.580× | +18.9% | 1.819× → 1.577× | +15.3% |
| SpMV ELLPACK, large | 1.559× → 1.575× | -1.0% | 1.604× → 1.568× | +2.3% |
| Merge Sort, large | 1.572× → 1.571× | +0.1% | 1.521× → 1.521× | 0.0% |
| Stencil 3D, large | 1.410× → 1.429× | -1.3% | 1.385× → 1.385× | 0.0% |
| MD KNN, large | 1.349× → 1.351× | -0.1% | 1.306× → 1.315× | -0.7% |
| SpMV CRS, large | 1.434× → 1.338× | +7.1% | 1.592× → 1.676× | -5.0% |
| MD KNN, stock | 1.309× → 1.324× | -1.1% | 1.442× → 1.463× | -1.4% |
| Needleman–Wunsch, stock | 1.084× → 1.082× | +0.2% | 1.280× → 1.286× | -0.5% |
| Needleman–Wunsch, large | 1.040× → 1.041× | 0.0% | 1.082× → 1.095× | -1.2% |
| Stencil 2D, small | 1.048× → 1.038× | +0.9% | 2.342× → 2.316× | +1.1% |
| Stencil 3D, small | 0.947× → 0.970× | -2.3% | 1.369× → 1.342× | +2.0% |
| Stencil 3D, stock | 0.774× → 0.779× ✓ | -0.6% | 0.742× → 0.736× ✓ | +0.9% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.302× → 9.295× | +0.1% | 9.061× → 9.177× | -1.3% |
| Viterbi | 8.584× → 8.528× | +0.7% | 8.721× → 8.722× | 0.0% |
| AES | 7.234× → 7.306× | -1.0% | 9.334× → 9.200× | +1.5% |
| FFT Transpose | 6.402× → 6.491× | -1.4% | 6.393× → 6.361× | +0.5% |
| BFS Queue | 3.759× → 3.792× | -0.9% | 3.618× → 3.660× | -1.1% |
| BFS Bulk | 3.066× → 2.969× | +3.3% | 2.759× → 2.811× | -1.9% |
| GEMM Blocked | 2.911× → 2.901× | +0.3% | 2.771× → 2.772× | 0.0% |
| KMP | 2.033× → 2.044× | -0.6% | 2.195× → 2.236× | -1.8% |
| GEMM Cubic | 0.270× → 0.271× ✓ | -0.3% | 0.269× → 0.272× ✓ | -0.9% |

## Compiler evidence

Mech recovers coordinate ranges from a flat ordinal and intersects each range with the source guard. The compiler can skip a rejected interval only after proving it is empty, contains no read or effect and cannot fail. A partial traversal, a wrapped limit or an empty intersection keeps the checked scalar path. The inner fold keeps its floating-point order. The source programs, host, inputs and C flags are unchanged.

Across the three MD Grid sizes, complete calls improved from 2.218× to 1.838× C (+20.7%) and compiled entries from 2.149× to 1.784× (+20.4%). The paired 95% speedup intervals favor the change in all six comparisons. The optimization decision was recorded before holdout qualification and timing. The other 27 optimization cases and all nine holdout cases used identical executables in the two builds at each boundary.

Small Stencil 3D is now 0.970× C on complete calls, but its interval is 0.888× to 1.015×. Its code was byte-identical to the comparator. This remains a margin target. The same binary check applies to the measured small Radix Sort slowdown. An earlier stock MD KNN entry loss of 3.7% on changed code is still open.

On the fixed inputs, small, stock and large execute 1,194, 3,964 and 15,311 valid visits in order, skipping 1,371, 2,948 and 6,316 empty visits. The repeated coordinate calculation lost three high-half multiplies and two multiply-subtracts. The 34-instruction particle loop retains the same ordered arithmetic. Both timed entry addresses match in every changed comparison. Function bodies grew by 88, 120 and 120 bytes, and the entry stack frames grew by 48, 32 and 48 bytes.

The sampled loop bytes matched both timed executables for every size and compiler build. In two sampling runs, instructions for the grid traversal outside the particle loop went from 31.2–31.4% to 14.4% of small-case entry samples and from 29.1–29.2% to 13.7–13.8% on stock. Large went from 26.7–26.9% to 15.5–16.3%. These are diagnostic sample shares. All reported speedups use the independent matched timing run.

All 370 focused tests, 33,280 independent two-dimensional reference comparisons and 210 linked MD Grid output and recovery comparisons passed. Seven ineligible variants declined clipping, each from source and decoded artifacts. All 39 cases matched C. The audit checked the order, worker digests and median estimates of 3,744 matched triplets. Two vendored instruction layout test failures and an earlier managed word-collection accounting discrepancy remain open on their respective parents.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
