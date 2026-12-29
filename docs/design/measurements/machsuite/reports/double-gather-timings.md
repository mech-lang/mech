# MachSuite timings for Mech `e319c0b5ab`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `373fe61225` and `e319c0b5ab` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.270× → 1.262× | +0.6% | 6/30 | 1.355× → 1.357× | -0.2% | 5/30 |
| Frozen holdout | 3.582× → 3.579× | +0.1% | 1/9 | 3.529× → 3.537× | -0.2% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.150× → 2.100× | +2.4% | 2.537× → 2.529× | +0.3% |
| SpMV CRS, stock | 2.203× → 2.081× | +5.9% | 2.030× → 1.820× | +11.5% |
| MD Grid, small | 1.942× → 1.930× | +0.6% | 1.904× → 2.155× | -11.6% |
| SpMV CRS, small | 1.569× → 1.616× | -2.9% | 1.482× → 1.482× | 0.0% |
| SpMV ELLPACK, small | 1.571× → 1.599× | -1.8% | 1.590× → 1.589× | 0.0% |
| Radix Sort, small | 1.581× → 1.582× | -0.1% | 1.590× → 1.583× | +0.4% |
| SpMV ELLPACK, stock | 1.542× → 1.576× | -2.2% | 1.843× → 1.823× | +1.1% |
| MD KNN, small | 1.575× → 1.561× | +0.9% | 1.411× → 1.364× | +3.4% |
| Backprop, large | 1.479× → 1.483× | -0.2% | 1.419× → 1.419× | 0.0% |
| MD Grid, stock | 1.520× → 1.475× | +3.1% | 1.389× → 1.431× | -2.9% |
| Backprop, small | 1.437× → 1.438× | 0.0% | 1.429× → 1.428× | +0.1% |
| Backprop, stock | 1.426× → 1.425× | 0.0% | 1.427× → 1.426× | +0.1% |
| Needleman–Wunsch, small | 1.405× → 1.417× | -0.8% | 1.775× → 1.793× | -1.0% |
| MD Grid, large | 1.420× → 1.405× | +1.1% | 1.458× → 1.471× | -0.9% |
| Stencil 2D, large | 1.380× → 1.392× | -0.9% | 1.616× → 1.612× | +0.3% |
| Radix Sort, large | 1.390× → 1.387× | +0.2% | 1.402× → 1.403× | -0.1% |
| Stencil 3D, large | 1.308× → 1.321× | -1.0% | 1.310× → 1.299× | +0.8% |
| Radix Sort, stock | 1.270× → 1.275× | -0.4% | 1.303× → 1.293× | +0.7% |
| SpMV ELLPACK, large | 1.246× → 1.262× | -1.3% | 1.434× → 1.446× | -0.8% |
| Merge Sort, small | 1.180× → 1.186× | -0.5% | 1.089× → 1.092× | -0.3% |
| Stencil 2D, small | 1.158× → 1.158× | 0.0% | 2.389× → 2.555× | -6.5% |
| MD KNN, large | 1.062× → 1.072× | -0.9% | 1.035× → 1.024× | +1.1% |
| MD KNN, stock | 1.133× → 1.065× | +6.4% | 1.244× → 1.163× | +6.9% |
| SpMV CRS, large | 1.111× → 1.049× | +6.0% | 1.556× → 1.590× | -2.2% |
| Merge Sort, stock | 0.834× → 0.832× ✓ | +0.2% | 0.812× → 0.824× ✓ | -1.4% |
| Stencil 3D, small | 0.853× → 0.824× ✓ | +3.5% | 1.147× → 1.174× | -2.3% |
| Needleman–Wunsch, stock | 0.794× → 0.794× ✓ | -0.1% | 0.894× → 0.890× ✓ | +0.5% |
| Merge Sort, large | 0.775× → 0.776× ✓ | -0.2% | 0.771× → 0.768× ✓ | +0.4% |
| Stencil 3D, stock | 0.738× → 0.711× ✓ | +3.8% | 0.685× → 0.680× ✓ | +0.7% |
| Needleman–Wunsch, large | 0.698× → 0.703× ✓ | -0.8% | 0.720× → 0.725× ✓ | -0.7% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.372× → 9.352× | +0.2% | 9.390× → 9.393× | 0.0% |
| AES | 9.004× → 8.739× | +3.0% | 9.333× → 9.234× | +1.1% |
| Viterbi | 8.585× → 8.580× | +0.1% | 8.600× → 8.606× | -0.1% |
| FFT Transpose | 6.526× → 6.510× | +0.2% | 6.446× → 6.487× | -0.6% |
| BFS Queue | 3.639× → 3.680× | -1.1% | 3.681× → 3.857× | -4.6% |
| BFS Bulk | 3.160× → 3.164× | -0.1% | 2.782× → 2.729× | +1.9% |
| GEMM Blocked | 2.948× → 2.961× | -0.4% | 2.802× → 2.800× | +0.1% |
| KMP | 2.257× → 2.264× | -0.3% | 2.283× → 2.277× | +0.3% |
| GEMM Cubic | 0.268× → 0.271× ✓ | -0.9% | 0.267× → 0.267× ✓ | +0.1% |

## Compiler evidence

For a fixed, admitted range of whole SIMD groups the compiler issues two key pairs and checks all four lanes before any indirect read. Two ordered multiply-and-add sequences then share one loop branch. Partial even suffixes keep the two-key route and odd suffixes retain the checked scalar fold. A bad key resumes with the untouched carrier.

The paired loop used 90 instructions and four branches for four neighbors. The grouped path uses 84 instructions and two branches. It skips a stack spill on the error path. Neither successful body has stack accesses. The main loop trips fall from 760 to 380, 2,048 to 1,024 and 6,408 to 3,204. Both period profiles reached the new loop in all three sizes. The sampled and timed instruction words match. Keeping the partial paths increases entry size by 348–360 bytes and the frame from 576 to 592 bytes.

Stock MD KNN improved from 1.133× to 1.065× (+6.4%, 95% interval +2.9% to +9.5%) on complete calls and 1.244× to 1.163× (+6.9%, +3.4% to +9.1%) on entry. This change recovers the earlier reported stock entry loss in magnitude. Small and large were inconclusive. Large complete moved 1.062× to 1.072× (−0.9%, −3.5% to +3.8%). That remains a margin risk.

Across the three modified cases, complete calls improved from 1.237× to 1.212× (+2.1%) and entry from 1.220× to 1.176× (+3.8%). The other 27 optimization cases had identical binaries at both boundaries and moved −0.6% at entry. This explains why the local gain coexists with a −0.2% optimization entry result. Selection was frozen before holdout qualification. All nine holdout binaries were unchanged.

All 384 focused tests passed alongside 16,896 direct comparisons and 336 linked recovery checks. These cover invalid keys at every position, multiple simultaneous errors, contiguous and indirect reads, aliased inputs, short spans, nonfinite values and allocation failure. Both source and decoded forms matched strict Clang on all 39 measured cases. The audit verified all 3,744 triplets.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
