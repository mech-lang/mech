# MachSuite timings for Mech `d1703f56a7`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `36ea9d0303` and `d1703f56a7` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.257× → 1.253× | +0.4% | 6/30 | 1.335× → 1.334× | 0.0% | 6/30 |
| Frozen holdout | 3.568× → 3.562× | +0.2% | 1/9 | 3.551× → 3.546× | +0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 2.105× → 2.226× | -5.4% | 1.790× → 1.820× | -1.6% |
| MD Grid, small | 2.115× → 2.120× | -0.3% | 2.110× → 2.044× | +3.2% |
| Stencil 2D, stock | 1.963× → 1.932× | +1.6% | 2.465× → 2.448× | +0.7% |
| SpMV CRS, small | 1.570× → 1.601× | -1.9% | 1.491× → 1.491× | 0.0% |
| Radix Sort, small | 1.599× → 1.580× | +1.2% | 1.568× → 1.587× | -1.2% |
| MD Grid, stock | 1.466× → 1.552× | -5.6% | 1.483× → 1.405× | +5.6% |
| MD Grid, large | 1.364× → 1.535× | -11.1% | 1.497× → 1.519× | -1.4% |
| SpMV ELLPACK, small | 1.543× → 1.514× | +1.9% | 1.466× → 1.483× | -1.2% |
| Backprop, large | 1.480× → 1.481× | 0.0% | 1.423× → 1.421× | +0.1% |
| SpMV ELLPACK, stock | 1.504× → 1.479× | +1.7% | 1.910× → 1.930× | -1.0% |
| MD KNN, small | 1.546× → 1.439× | +7.4% | 1.356× → 1.333× | +1.7% |
| Backprop, small | 1.439× → 1.438× | 0.0% | 1.432× → 1.434× | -0.1% |
| Backprop, stock | 1.427× → 1.426× | +0.1% | 1.426× → 1.428× | -0.1% |
| Radix Sort, large | 1.391× → 1.389× | +0.1% | 1.395× → 1.387× | +0.5% |
| Needleman–Wunsch, small | 1.408× → 1.376× | +2.4% | 1.727× → 1.804× | -4.3% |
| Stencil 3D, large | 1.305× → 1.320× | -1.1% | 1.313× → 1.323× | -0.8% |
| Stencil 2D, large | 1.286× → 1.297× | -0.8% | 1.498× → 1.504× | -0.4% |
| SpMV ELLPACK, large | 1.251× → 1.293× | -3.2% | 1.461× → 1.442× | +1.3% |
| Radix Sort, stock | 1.261× → 1.259× | +0.2% | 1.303× → 1.297× | +0.4% |
| SpMV CRS, large | 1.067× → 1.178× | -9.4% | 1.472× → 1.569× | -6.2% |
| Merge Sort, small | 1.152× → 1.176× | -2.0% | 1.056× → 1.086× | -2.7% |
| MD KNN, stock | 1.225× → 1.026× | +19.3% | 1.172× → 1.103× | +6.2% |
| MD KNN, large | 1.062× → 1.002× | +6.0% | 0.972× → 0.986× ✓ | -1.4% |
| Stencil 2D, small | 1.048× → 0.991× | +5.8% | 2.185× → 2.053× | +6.4% |
| Merge Sort, stock | 0.834× → 0.835× ✓ | -0.2% | 0.806× → 0.797× ✓ | +1.2% |
| Stencil 3D, small | 0.879× → 0.833× ✓ | +5.5% | 1.132× → 1.158× | -2.2% |
| Needleman–Wunsch, stock | 0.801× → 0.797× ✓ | +0.5% | 0.896× → 0.898× ✓ | -0.3% |
| Merge Sort, large | 0.778× → 0.775× ✓ | +0.4% | 0.768× → 0.768× ✓ | 0.0% |
| Stencil 3D, stock | 0.726× → 0.717× ✓ | +1.3% | 0.683× → 0.683× ✓ | 0.0% |
| Needleman–Wunsch, large | 0.700× → 0.695× ✓ | +0.6% | 0.726× → 0.725× ✓ | 0.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.490× → 9.462× | +0.3% | 9.141× → 9.192× | -0.6% |
| AES | 8.853× → 8.711× | +1.6% | 9.953× → 10.024× | -0.7% |
| Viterbi | 8.365× → 8.361× | +0.1% | 8.684× → 8.684× | 0.0% |
| FFT Transpose | 6.789× → 6.729× | +0.9% | 6.741× → 6.721× | +0.3% |
| BFS Queue | 3.704× → 3.629× | +2.0% | 3.608× → 3.566× | +1.2% |
| BFS Bulk | 2.991× → 3.087× | -3.1% | 2.789× → 2.763× | +1.0% |
| GEMM Blocked | 2.926× → 2.907× | +0.6% | 2.769× → 2.768× | 0.0% |
| KMP | 2.244× → 2.264× | -0.9% | 2.253× → 2.252× | 0.0% |
| GEMM Cubic | 0.270× → 0.270× ✓ | 0.0% | 0.268× → 0.269× ✓ | -0.2% |

## Compiler evidence

The compiler shares the dense ordered-dot shuffle with checked indirect folds. Neighboring independent totals using the same operation share SIMD lanes. Matching additions and matching subtractions are supported. Each contribution rounds independently before its original ordered update. A failed gather resumes from the original state. An odd interval takes the original scalar path.

Each four-neighbor MD KNN iteration fell from 84 to 80 instructions with the same two branches and no stack accesses. Eight scalar additions became four vector additions, with four lane extractions replaced by shuffles. The frame stayed at 592 bytes and code sizes fell from 5,824 to 5,804, 5,856 to 5,816 and 5,860 to 5,832 bytes. Matched worker and sampled loop bytes agreed. Across the two profile periods, the loop accounted for 68.7–73.3% of candidate entry samples.

MD KNN complete calls improved on all sizes. Small moved from 1.546× to 1.439× (+7.4%, 95% interval +0.9% to +11.9%), stock from 1.225× to 1.026× (+19.3%, +6.3% to +36.8%) and large from 1.062× to 1.002× (+6.0%, +4.4% to +7.7%). Large complete still crossed 1× in the interval. Stock entry improved 1.172× → 1.103× (+6.2%, +2.5% to +10.4%). Large entry moved from 0.972× to 0.986× (−1.4%, −3.2% to +0.8%). Its upper ratio bound is just under 1× before rounding. Both versions qualified on that entry.

Across the three changed programs complete calls moved from 1.262× to 1.140× (+10.8%), entry from 1.156× to 1.132× (+2.1%). The other 27 optimization cases ran identical binaries. Their changes describe measurement variation. Selection preceded all nine frozen holdout cases, which also ran identical executables.

All 406 focused tests passed. The 48 synthetic forms matched over 50,688 comparisons covering paired addition, subtraction and mixed operations. Twenty-eight objects changed. A further 336 linked cases agreed on invalid keys, recovery, aliasing and allocation failures. All 39 cases matched strict Clang. The audit checked all 3,744 scheduled triplets.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
