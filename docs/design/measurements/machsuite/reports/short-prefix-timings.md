# MachSuite timings for Mech `8da56f539a`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `fd726ea401` and `8da56f539a` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.331× → 1.310× | +1.6% | 6/30 | 1.423× → 1.400× | +1.7% | 5/30 |
| Frozen holdout | 3.668× → 3.653× | +0.4% | 1/9 | 3.699× → 3.718× | -0.5% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.223× → 2.247× | -1.1% | 2.681× → 2.697× | -0.6% |
| MD Grid, small | 2.133× → 2.122× | +0.5% | 2.089× → 2.039× | +2.5% |
| SpMV CRS, stock | 1.758× → 1.750× | +0.5% | 1.308× → 1.346× | -2.8% |
| Radix Sort, small | 2.000× → 1.721× | +16.2% | 2.024× → 1.723× | +17.5% |
| MD Grid, stock | 1.704× → 1.689× | +0.9% | 1.645× → 1.799× | -8.5% |
| MD KNN, small | 1.678× → 1.678× | 0.0% | 1.488× → 1.481× | +0.5% |
| Backprop, small | 1.653× → 1.659× | -0.4% | 1.654× → 1.649× | +0.3% |
| Backprop, stock | 1.644× → 1.640× | +0.3% | 1.647× → 1.646× | 0.0% |
| MD Grid, large | 1.635× → 1.634× | 0.0% | 1.657× → 1.568× | +5.7% |
| Backprop, large | 1.632× → 1.634× | -0.1% | 1.635× → 1.637× | -0.1% |
| Radix Sort, large | 1.843× → 1.564× | +17.8% | 1.871× → 1.596× | +17.2% |
| SpMV CRS, small | 1.500× → 1.559× | -3.8% | 1.519× → 1.593× | -4.6% |
| SpMV ELLPACK, small | 1.487× → 1.527× | -2.6% | 1.483× → 1.499× | -1.1% |
| SpMV ELLPACK, stock | 1.553× → 1.509× | +2.9% | 1.811× → 1.774× | +2.1% |
| Radix Sort, stock | 1.674× → 1.408× | +18.9% | 1.773× → 1.470× | +20.6% |
| Stencil 2D, large | 1.386× → 1.374× | +0.9% | 1.604× → 1.600× | +0.3% |
| Needleman–Wunsch, small | 1.387× → 1.361× | +1.9% | 1.755× → 1.809× | -2.9% |
| SpMV CRS, large | 1.282× → 1.349× | -5.0% | 1.634× → 1.613× | +1.3% |
| Stencil 3D, large | 1.316× → 1.326× | -0.8% | 1.293× → 1.287× | +0.5% |
| SpMV ELLPACK, large | 1.216× → 1.216× | 0.0% | 1.424× → 1.471× | -3.1% |
| Merge Sort, small | 1.181× → 1.172× | +0.8% | 1.101× → 1.068× | +3.1% |
| MD KNN, stock | 1.136× → 1.115× | +1.9% | 1.236× → 1.241× | -0.5% |
| MD KNN, large | 1.126× → 1.112× | +1.2% | 1.092× → 1.088× | +0.4% |
| Stencil 2D, small | 1.066× → 1.066× | 0.0% | 2.473× → 2.420× | +2.2% |
| Stencil 3D, small | 0.897× → 0.897× ✓ | 0.0% | 1.277× → 1.211× | +5.4% |
| Merge Sort, stock | 0.823× → 0.815× ✓ | +0.9% | 0.811× → 0.809× ✓ | +0.2% |
| Needleman–Wunsch, stock | 0.795× → 0.792× ✓ | +0.4% | 0.886× → 0.890× ✓ | -0.5% |
| Merge Sort, large | 0.776× → 0.776× ✓ | 0.0% | 0.767× → 0.769× ✓ | -0.3% |
| Stencil 3D, stock | 0.710× → 0.719× ✓ | -1.3% | 0.687× → 0.685× ✓ | +0.2% |
| Needleman–Wunsch, large | 0.700× → 0.697× ✓ | +0.4% | 0.727× → 0.725× ✓ | +0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.581× → 11.427× | +1.3% | 15.055× → 15.165× | -0.7% |
| FFT | 9.292× → 9.333× | -0.4% | 9.278× → 9.379× | -1.1% |
| Viterbi | 8.594× → 8.582× | +0.1% | 8.650× → 8.659× | -0.1% |
| FFT Transpose | 6.792× → 6.850× | -0.8% | 6.755× → 6.779× | -0.4% |
| BFS Queue | 3.659× → 3.603× | +1.6% | 3.686× → 3.629× | +1.6% |
| BFS Bulk | 3.004× → 2.940× | +2.2% | 2.646× → 2.694× | -1.8% |
| GEMM Blocked | 2.896× → 2.879× | +0.6% | 2.755× → 2.763× | -0.3% |
| KMP | 2.249× → 2.243× | +0.3% | 2.239× → 2.287× | -2.1% |
| GEMM Cubic | 0.267× → 0.270× ✓ | -0.9% | 0.264× → 0.263× ✓ | +0.3% |

## Compiler evidence

For a complete short segment of a private unsigned prefix scan, a bitwise union bounds every addend. If the width times this bound fits, all partial sums fit. Only then can the compiler emit the ordered sums with paired stores. A partial or unproved segment enters the prior checked loop without changing the cursor or any result cell.

On the generated Radix Sort paths the new proof covers 512, 2,048 and 8,192 segments at small, stock and large sizes. For each continuing 16-word segment there is one overflow check instead of 15. A successful group takes 62–63 instructions and four branches instead of 149 and 33. Both paths read 16 words and write 15, with zero stack accesses. The code grows by 328–332 bytes and the frame by 16–32 bytes. The sampled scan share dropped from 20.7–23.8% to 4.6–6.7%. Both timing boundaries matched the sampled loop instructions.

All six changed comparisons have positive 95% speedup intervals. Across the three sizes Radix Sort complete improved from 1.834× to 1.559× (+17.6%) and entry from 1.886× to 1.593× (+18.4%). The remaining 27 optimization cases and nine holdouts used identical executables. Selection preceded holdout qualification.

All 379 focused tests, 12,960 checked prefix comparisons and 444 linked recovery comparisons passed, including partial starts, near-limit values, overflow, shared storage and allocation failure. The matched schedules account for 3,744 verified triplets across both boundaries.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
