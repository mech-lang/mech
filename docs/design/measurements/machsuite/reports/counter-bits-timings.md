# MachSuite timings for Mech `d010195f68`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `432610d49e` and `d010195f68` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.482× → 1.478× | +0.2% | 3/30 | 1.567× → 1.559× | +0.5% | 3/30 |
| Frozen holdout | 3.572× → 3.561× | +0.3% | 1/9 | 3.707× → 3.710× | -0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.270× → 2.270× | 0.0% | 2.717× → 2.708× | +0.3% |
| SpMV ELLPACK, stock | 2.035× → 2.095× | -2.9% | 1.980× → 1.912× | +3.6% |
| MD Grid, small | 2.058× → 2.081× | -1.1% | 1.989× → 2.045× | -2.7% |
| Radix Sort, small | 2.151× → 2.077× | +3.6% | 2.153× → 2.022× | +6.5% |
| Merge Sort, small | 1.985× → 2.009× | -1.2% | 1.899× → 1.923× | -1.2% |
| MD KNN, small | 1.902× → 1.909× | -0.4% | 1.682× → 1.682× | 0.0% |
| Radix Sort, large | 1.936× → 1.861× | +4.1% | 1.943× → 1.873× | +3.7% |
| SpMV ELLPACK, small | 1.671× → 1.742× | -4.1% | 1.656× → 1.656× | 0.0% |
| Radix Sort, stock | 1.815× → 1.695× | +7.1% | 1.856× → 1.746× | +6.3% |
| MD Grid, stock | 1.805× → 1.693× | +6.6% | 1.637× → 1.629× | +0.5% |
| Backprop, small | 1.651× → 1.655× | -0.2% | 1.663× → 1.650× | +0.8% |
| MD Grid, large | 1.668× → 1.649× | +1.2% | 1.604× → 1.627× | -1.4% |
| Backprop, stock | 1.644× → 1.642× | +0.1% | 1.643× → 1.644× | -0.1% |
| SpMV CRS, small | 1.605× → 1.635× | -1.8% | 1.556× → 1.611× | -3.4% |
| Backprop, large | 1.634× → 1.634× | 0.0% | 1.633× → 1.635× | -0.1% |
| SpMV CRS, stock | 1.629× → 1.613× | +1.0% | 1.404× → 1.376× | +2.1% |
| Merge Sort, stock | 1.618× → 1.607× | +0.7% | 1.598× → 1.585× | +0.8% |
| SpMV ELLPACK, large | 1.591× → 1.565× | +1.6% | 1.610× → 1.677× | -4.0% |
| Merge Sort, large | 1.503× → 1.504× | 0.0% | 1.498× → 1.498× | 0.0% |
| Needleman–Wunsch, small | 1.393× → 1.402× | -0.7% | 1.748× → 1.772× | -1.4% |
| Stencil 2D, large | 1.362× → 1.384× | -1.6% | 1.614× → 1.625× | -0.7% |
| MD KNN, large | 1.353× → 1.384× | -2.2% | 1.342× → 1.333× | +0.7% |
| MD KNN, stock | 1.325× → 1.342× | -1.2% | 1.460× → 1.455× | +0.4% |
| Stencil 3D, large | 1.350× → 1.312× | +2.8% | 1.296× → 1.308× | -0.9% |
| SpMV CRS, large | 1.268× → 1.230× | +3.1% | 1.655× → 1.620× | +2.2% |
| Stencil 2D, small | 0.964× → 1.027× | -6.2% | 2.646× → 2.558× | +3.5% |
| Stencil 3D, small | 0.946× → 0.938× | +0.9% | 1.171× → 1.211× | -3.3% |
| Needleman–Wunsch, stock | 0.797× → 0.792× ✓ | +0.6% | 0.892× → 0.887× ✓ | +0.6% |
| Stencil 3D, stock | 0.726× → 0.736× ✓ | -1.3% | 0.686× → 0.671× ✓ | +2.2% |
| Needleman–Wunsch, large | 0.704× → 0.709× ✓ | -0.7% | 0.726× → 0.725× ✓ | +0.1% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 12.291× → 12.416× | -1.0% | 15.223× → 15.444× | -1.4% |
| FFT | 9.295× → 9.244× | +0.6% | 9.385× → 9.240× | +1.6% |
| Viterbi | 8.505× → 8.505× | 0.0% | 8.716× → 8.725× | -0.1% |
| FFT Transpose | 6.713× → 6.700× | +0.2% | 6.697× → 6.644× | +0.8% |
| BFS Queue | 3.627× → 3.691× | -1.7% | 3.614× → 3.558× | +1.6% |
| BFS Bulk | 3.039× → 2.978× | +2.1% | 2.669× → 2.730× | -2.2% |
| GEMM Blocked | 2.941× → 2.905× | +1.3% | 2.751× → 2.755× | -0.1% |
| KMP | 1.655× → 1.630× | +1.5% | 2.256× → 2.262× | -0.3% |
| GEMM Cubic | 0.271× → 0.270× ✓ | +0.2% | 0.265× → 0.266× ✓ | -0.3% |

## Compiler evidence

When a positive signed adjustment is divisible by a power of two, adding it cannot change the low bits below that power. The compiler checks the requested shift and mask once per indexed run. The direct path retains the original conversion limit, so a key below the negative adjustment still fails before any write. Shifts outside the proof retain full normalization.

All six affected Radix Sort comparisons improved with positive lower speedup bounds. The three complete-call ratios together moved from 1.963× to 1.871× (+4.9%). Compiled entry moved from 1.980× to 1.877× (+5.5%). The 27 other optimization cases and nine holdouts used identical executables between builds. Small Stencil 3D complete moved from 0.946× to 0.938×, yet its upper bound crossed from 0.984× to 1.023×. The new run supports three complete-call wins. Apparent losses for large MD KNN complete and large ELLPACK entry also occurred on identical executables. Small Stencil 2D complete and stock MD KNN entry still need recovery. Small Needleman–Wunsch complete remains uncertain.

The two sampled loops exactly matched their code in the paired executables. On stock inputs they accounted for 54.3–54.5% of parent execution samples and 49.5–49.9% in the candidate. Four continuing keys take 72 counting instructions instead of 81. Placement takes 63 instead of 81 at small and stock sizes and 64 instead of 80 at large. Counting now uses six stack accesses instead of three per four keys. Placement uses three instead of nine at small and stock sizes and four instead of eight at large. Code grew by 616–632 bytes and small and stock frames grew by 16 bytes.

All 374 focused tests, 100,800 synthetic comparisons and 444 recovery comparisons passed. The tests include constant and runtime shifts, wraparound at 64, both sides of the mask limit, negative keys, counter collisions and arithmetic failure. Selection was frozen before holdout qualification. The audit verified all 3,744 scheduled triplets, hashes and entry addresses. All 39 unchanged cases matched C from source and decoded programs.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
