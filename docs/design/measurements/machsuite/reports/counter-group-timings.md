# MachSuite timings for Mech `432610d49e`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `b15abc64d0` and `432610d49e` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.501× → 1.494× | +0.5% | 4/30 | 1.586× → 1.568× | +1.1% | 3/30 |
| Frozen holdout | 3.664× → 3.681× | -0.4% | 1/9 | 3.695× → 3.704× | -0.2% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.308× → 2.327× | -0.8% | 2.781× → 2.773× | +0.3% |
| Radix Sort, small | 2.271× → 2.149× | +5.7% | 2.331× → 2.123× | +9.8% |
| MD Grid, small | 2.115× → 2.095× | +0.9% | 2.022× → 1.967× | +2.8% |
| Merge Sort, small | 1.973× → 1.976× | -0.2% | 1.955× → 1.940× | +0.8% |
| Radix Sort, large | 2.153× → 1.938× | +11.1% | 2.185× → 1.943× | +12.4% |
| MD KNN, small | 1.856× → 1.906× | -2.6% | 1.727× → 1.743× | -0.9% |
| SpMV ELLPACK, stock | 2.016× → 1.901× | +6.0% | 1.859× → 1.849× | +0.5% |
| Radix Sort, stock | 1.983× → 1.813× | +9.4% | 2.063× → 1.878× | +9.8% |
| SpMV ELLPACK, small | 1.715× → 1.771× | -3.2% | 1.758× → 1.740× | +1.0% |
| MD Grid, stock | 1.748× → 1.754× | -0.3% | 1.690× → 1.623× | +4.1% |
| SpMV CRS, stock | 1.712× → 1.728× | -0.9% | 1.426× → 1.386× | +2.8% |
| MD Grid, large | 1.594× → 1.670× | -4.5% | 1.638× → 1.616× | +1.3% |
| Backprop, small | 1.654× → 1.653× | +0.1% | 1.647× → 1.651× | -0.2% |
| Backprop, stock | 1.642× → 1.642× | 0.0% | 1.644× → 1.642× | +0.1% |
| SpMV ELLPACK, large | 1.631× → 1.637× | -0.3% | 1.601× → 1.589× | +0.7% |
| Backprop, large | 1.634× → 1.633× | +0.1% | 1.632× → 1.633× | -0.1% |
| Merge Sort, stock | 1.627× → 1.627× | 0.0% | 1.612× → 1.602× | +0.6% |
| SpMV CRS, small | 1.530× → 1.530× | 0.0% | 1.592× → 1.593× | 0.0% |
| Merge Sort, large | 1.502× → 1.500× | +0.1% | 1.498× → 1.497× | +0.1% |
| Needleman–Wunsch, small | 1.430× → 1.408× | +1.5% | 1.752× → 1.795× | -2.4% |
| Stencil 2D, large | 1.380× → 1.390× | -0.7% | 1.626× → 1.605× | +1.3% |
| MD KNN, large | 1.355× → 1.359× | -0.3% | 1.305× → 1.345× | -2.9% |
| MD KNN, stock | 1.359× → 1.356× | +0.2% | 1.488× → 1.468× | +1.4% |
| SpMV CRS, large | 1.292× → 1.341× | -3.7% | 1.534× → 1.610× | -4.7% |
| Stencil 3D, large | 1.315× → 1.332× | -1.3% | 1.286× → 1.294× | -0.6% |
| Stencil 2D, small | 1.069× → 1.079× | -0.9% | 2.472× → 2.500× | -1.1% |
| Stencil 3D, small | 0.917× → 0.931× ✓ | -1.6% | 1.256× → 1.243× | +1.1% |
| Needleman–Wunsch, stock | 0.795× → 0.795× ✓ | +0.1% | 0.877× → 0.882× ✓ | -0.6% |
| Stencil 3D, stock | 0.746× → 0.740× ✓ | +0.9% | 0.667× → 0.676× ✓ | -1.2% |
| Needleman–Wunsch, large | 0.700× → 0.696× ✓ | +0.7% | 0.739× → 0.742× ✓ | -0.3% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.466× → 11.543× | -0.7% | 15.000× → 14.833× | +1.1% |
| FFT | 9.189× → 9.185× | 0.0% | 9.411× → 9.411× | 0.0% |
| Viterbi | 8.656× → 8.630× | +0.3% | 8.633× → 8.639× | -0.1% |
| FFT Transpose | 6.460× → 6.447× | +0.2% | 6.351× → 6.370× | -0.3% |
| BFS Queue | 3.704× → 3.722× | -0.5% | 3.651× → 3.754× | -2.8% |
| BFS Bulk | 3.080× → 3.107× | -0.9% | 2.726× → 2.722× | +0.2% |
| GEMM Blocked | 2.934× → 2.938× | -0.1% | 2.755× → 2.774× | -0.7% |
| KMP | 2.253× → 2.298× | -2.0% | 2.280× → 2.270× | +0.4% |
| GEMM Cubic | 0.268× → 0.269× ✓ | -0.4% | 0.266× → 0.265× ✓ | +0.1% |

## Compiler evidence

For histograms and stable placement, the compiler now shares the counter row across complete groups of two to four keys. It requires aligned entry and a whole number of groups. Colliding keys still read and write counters in source order. An invalid signed conversion, overflowing counter or out-of-range position resumes at the first unfinished item.

All six affected Radix Sort measurements improved with positive 95% lower speedup bounds. Across the three sizes complete calls moved from 2.133× to 1.962× C (+8.7%) and compiled entry from 2.190× to 1.979× (+10.7%). They still trail C. The other 27 optimization cases and nine frozen holdouts used identical executables on the two sides. No benchmark source or inputs changed. Earlier losses on small Stencil 2D complete and stock MD KNN entry remain open, as does the uncertain small Needleman–Wunsch complete result.

The continuing counting path dropped from 96 to 81 instructions per four keys. The placement path dropped from 96 to 81 at small and stock sizes and to 80 at large. Together the two loops cut stack accesses per four keys from 24 to 12, or to 11 at large. All reads and writes to the input, counters and output were preserved. The 464-byte frame stayed fixed, and code grew 512–516 bytes. On stock inputs these paths went from 58.6–60.6% to 54.3–54.5% of sampled execution.

All 373 focused tests, 55,440 synthetic comparisons and 444 recovery comparisons passed, including collisions, failed lanes, borrowed and overlapping buffers, short spans, allocation denial and retry. The two sampled loops matched the machine code in both timed executables at every size. The matched timing audit verified all 3,744 triplets, worker hashes and entry addresses. All 39 cases matched C from source and decoded programs. Selection was frozen before holdout qualification.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
