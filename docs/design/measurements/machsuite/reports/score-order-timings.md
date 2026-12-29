# MachSuite timings for Mech `b15abc64d0`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `2fa8486465` and `b15abc64d0` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.526× → 1.509× | +1.1% | 4/30 | 1.613× → 1.582× | +2.0% | 3/30 |
| Frozen holdout | 3.692× → 3.691× | 0.0% | 1/9 | 3.710× → 3.729× | -0.5% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.423× → 2.410× | +0.5% | 2.711× → 2.777× | -2.4% |
| Radix Sort, small | 2.310× → 2.305× | +0.2% | 2.312× → 2.346× | -1.5% |
| Radix Sort, large | 2.145× → 2.145× | 0.0% | 2.173× → 2.175× | -0.1% |
| MD Grid, small | 2.058× → 2.094× | -1.7% | 2.039× → 1.984× | +2.8% |
| SpMV ELLPACK, stock | 2.060× → 2.035× | +1.2% | 2.039× → 1.940× | +5.1% |
| Radix Sort, stock | 1.979× → 1.986× | -0.4% | 2.055× → 2.057× | -0.1% |
| Merge Sort, small | 1.973× → 1.967× | +0.3% | 1.911× → 1.885× | +1.4% |
| MD KNN, small | 1.886× → 1.858× | +1.5% | 1.677× → 1.693× | -0.9% |
| MD Grid, stock | 1.754× → 1.803× | -2.7% | 1.644× → 1.740× | -5.5% |
| SpMV ELLPACK, small | 1.643× → 1.728× | -4.9% | 1.679× → 1.660× | +1.1% |
| SpMV CRS, stock | 1.609× → 1.703× | -5.5% | 1.336× → 1.365× | -2.1% |
| Backprop, small | 1.657× → 1.657× | 0.0% | 1.649× → 1.649× | 0.0% |
| Backprop, stock | 1.641× → 1.641× | 0.0% | 1.643× → 1.645× | -0.1% |
| Backprop, large | 1.636× → 1.634× | +0.1% | 1.633× → 1.635× | -0.1% |
| Merge Sort, stock | 1.614× → 1.613× | 0.0% | 1.577× → 1.571× | +0.4% |
| SpMV ELLPACK, large | 1.572× → 1.599× | -1.7% | 1.600× → 1.618× | -1.1% |
| MD Grid, large | 1.664× → 1.587× | +4.8% | 1.556× → 1.562× | -0.4% |
| SpMV CRS, small | 1.538× → 1.584× | -2.9% | 1.630× → 1.537× | +6.0% |
| Needleman–Wunsch, small | 1.553× → 1.581× | -1.8% | 1.988× → 1.920× | +3.5% |
| Merge Sort, large | 1.502× → 1.503× | 0.0% | 1.498× → 1.497× | 0.0% |
| Stencil 2D, large | 1.392× → 1.389× | +0.2% | 1.596× → 1.611× | -0.9% |
| MD KNN, large | 1.362× → 1.363× | -0.1% | 1.346× → 1.351× | -0.4% |
| MD KNN, stock | 1.339× → 1.337× | +0.2% | 1.441× → 1.433× | +0.6% |
| Stencil 3D, large | 1.321× → 1.324× | -0.2% | 1.296× → 1.299× | -0.2% |
| SpMV CRS, large | 1.244× → 1.311× | -5.1% | 1.611× → 1.625× | -0.9% |
| Stencil 2D, small | 1.074× → 1.037× | +3.5% | 2.500× → 2.389× | +4.6% |
| Stencil 3D, small | 0.897× → 0.919× ✓ | -2.4% | 1.243× → 1.270× | -2.1% |
| Needleman–Wunsch, stock | 0.997× → 0.805× ✓ | +23.8% | 1.099× → 0.873× ✓ | +25.8% |
| Stencil 3D, stock | 0.735× → 0.727× ✓ | +1.1% | 0.676× → 0.678× ✓ | -0.2% |
| Needleman–Wunsch, large | 0.936× → 0.702× ✓ | +33.4% | 0.980× → 0.730× ✓ | +34.3% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.569× → 11.800× | -2.0% | 15.445× → 15.333× | +0.7% |
| FFT | 9.263× → 9.291× | -0.3% | 9.296× → 9.282× | +0.1% |
| Viterbi | 8.573× → 8.569× | 0.0% | 8.639× → 8.654× | -0.2% |
| FFT Transpose | 6.906× → 6.885× | +0.3% | 6.640× → 6.663× | -0.4% |
| BFS Queue | 3.719× → 3.672× | +1.3% | 3.600× → 3.727× | -3.4% |
| BFS Bulk | 3.004× → 3.000× | +0.1% | 2.729× → 2.751× | -0.8% |
| GEMM Blocked | 2.939× → 2.963× | -0.8% | 2.726× → 2.743× | -0.6% |
| KMP | 2.242× → 2.217× | +1.1% | 2.280× → 2.273× | +0.3% |
| GEMM Cubic | 0.273× → 0.272× ✓ | +0.5% | 0.265× → 0.266× ✓ | -0.5% |

## Compiler evidence

The compiler selects the score and its direction using the same proved tie order. When the carried score has first priority, the two independent neighbors compete before the last comparison. The recurrence from one cell to the next passes through one maximum instead of two. This is visible in the register dependencies in all three linked programs. Both builds execute 33 instructions per cell with two stack reloads, identical entry sizes and 512-byte frames. Some comparisons are repeated in the machine code.

The three affected Needleman–Wunsch cases moved from 1.132× to 0.963× C on complete calls (+17.5%) and 1.289× to 1.070× at entry (+20.5%). Stock and large passed strict parity at both boundaries. The freshly measured parent also passed large at both boundaries. The stock crossings and the wider large margins are the new wins. Small entry improved 3.5%. Small complete measured 1.8% slower, with a paired 95% speedup interval from −5.0% to +2.7%, and remains open. All five measured gains have positive lower speedup bounds.

The 27 other optimization cases and all nine holdouts used byte-identical executables in each comparison, including the apparent stock Stencil 2D entry slowdown. The selection was frozen before holdout qualification. Earlier losses on small Stencil 2D complete and stock MD KNN entry remain open. No benchmark source or input changed.

The sampled score loop matched both timed executables for each shape. Profiling put 67.9–69.7% of small, 73.1–75.7% of stock and 77.3–78.2% of large execution samples in the score loop. The matched timing audit verified all 3,744 triplets, worker hashes and entry addresses. 372 focused tests, 102 recovery checks and 82,080 synthetic outcomes passed. The synthetic cases include all six priority orders, tied and untied scores, restart states, denial and signed limits. All 39 cases matched C from source and decoded programs.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
