# MachSuite timings for Mech `2f22fee78b`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `fcbc47fc61` and `2f22fee78b` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.722× → 1.703× | +1.1% | 1/30 | 1.818× → 1.812× | +0.4% | 1/30 |
| Frozen holdout | 3.512× → 3.501× | +0.3% | 1/9 | 3.487× → 3.489× | -0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 3.066× → 2.820× | +8.7% | 2.606× → 2.684× | -2.9% |
| Stencil 2D, stock | 2.717× → 2.578× | +5.4% | 3.237× → 3.070× | +5.4% |
| Needleman–Wunsch, small | 2.441× → 2.470× | -1.2% | 3.245× → 3.352× | -3.2% |
| Radix Sort, small | 2.286× → 2.341× | -2.3% | 2.307× → 2.323× | -0.7% |
| Radix Sort, large | 2.150× → 2.153× | -0.1% | 2.160× → 2.164× | -0.2% |
| MD Grid, stock | 2.304× → 2.111× | +9.1% | 2.033× → 2.008× | +1.2% |
| SpMV ELLPACK, stock | 1.896× → 2.095× | -9.5% | 2.010× → 1.971× | +2.0% |
| Merge Sort, small | 2.062× → 2.025× | +1.8% | 1.917× → 1.901× | +0.8% |
| Radix Sort, stock | 1.977× → 1.977× | 0.0% | 2.021× → 2.021× | 0.0% |
| MD Grid, large | 1.974× → 1.959× | +0.7% | 1.970× → 1.960× | +0.5% |
| Needleman–Wunsch, large | 1.910× → 1.915× | -0.3% | 1.998× → 1.979× | +1.0% |
| Needleman–Wunsch, stock | 1.863× → 1.890× | -1.4% | 2.118× → 2.097× | +1.0% |
| MD KNN, small | 1.829× → 1.843× | -0.8% | 1.746× → 1.754× | -0.5% |
| SpMV ELLPACK, small | 1.743× → 1.700× | +2.5% | 1.648× → 1.741× | -5.3% |
| Backprop, small | 1.670× → 1.671× | 0.0% | 1.651× → 1.654× | -0.2% |
| Stencil 2D, large | 1.755× → 1.664× | +5.4% | 2.132× → 2.009× | +6.1% |
| Backprop, stock | 1.644× → 1.636× | +0.5% | 1.651× → 1.661× | -0.6% |
| Backprop, large | 1.631× → 1.628× | +0.2% | 1.633× → 1.637× | -0.2% |
| Merge Sort, stock | 1.634× → 1.623× | +0.7% | 1.580× → 1.588× | -0.5% |
| SpMV CRS, stock | 1.643× → 1.571× | +4.5% | 1.350× → 1.410× | -4.3% |
| Stencil 3D, large | 1.560× → 1.552× | +0.5% | 1.562× → 1.536× | +1.7% |
| SpMV ELLPACK, large | 1.579× → 1.547× | +2.1% | 1.604× → 1.586× | +1.2% |
| SpMV CRS, small | 1.597× → 1.522× | +4.9% | 1.546× → 1.509× | +2.5% |
| Merge Sort, large | 1.491× → 1.508× | -1.1% | 1.483× → 1.480× | +0.2% |
| MD KNN, large | 1.388× → 1.380× | +0.6% | 1.335× → 1.334× | +0.1% |
| MD KNN, stock | 1.331× → 1.333× | -0.2% | 1.479× → 1.473× | +0.4% |
| SpMV CRS, large | 1.284× → 1.265× | +1.5% | 1.550× → 1.528× | +1.4% |
| Stencil 2D, small | 1.245× → 1.143× | +8.9% | 2.881× → 2.646× | +8.9% |
| Stencil 3D, small | 0.953× → 1.031× | -7.6% | 1.417× → 1.500× | -5.6% |
| Stencil 3D, stock | 0.862× → 0.844× ✓ | +2.2% | 0.815× → 0.801× ✓ | +1.7% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.161× → 9.151× | +0.1% | 9.097× → 9.121× | -0.3% |
| Viterbi | 8.423× → 8.454× | -0.4% | 8.524× → 8.582× | -0.7% |
| AES | 8.228× → 8.033× | +2.4% | 9.000× → 9.000× | 0.0% |
| FFT Transpose | 6.776× → 6.694× | +1.2% | 6.653× → 6.633× | +0.3% |
| BFS Queue | 3.562× → 3.585× | -0.7% | 3.610× → 3.633× | -0.7% |
| BFS Bulk | 3.023× → 3.014× | +0.3% | 2.698× → 2.702× | -0.2% |
| GEMM Blocked | 2.964× → 2.937× | +0.9% | 2.776× → 2.771× | +0.2% |
| KMP | 2.168× → 2.184× | -0.7% | 2.245× → 2.240× | +0.2% |
| GEMM Cubic | 0.273× → 0.274× ✓ | -0.3% | 0.270× → 0.269× ✓ | +0.4% |

## Compiler evidence

AArch64 now combines a modular integer multiply and addition when the product has one direct consumer. The rule covers six vector shapes. A sum may be reused. A shared product, scalar, doubleword lane or floating operation keeps its previous lowering. Transitive use checks still protect load motion.

Only the six stencil cases changed. Stencil 2D went from nine vector multiplies and eight vector additions to one multiply and eight multiply-accumulates. This removes eight instructions per four interior results, from 45 to 37. The stock loop fell from 62.0% to 56.7% of diagnostic numerical-function samples. Stencil 3D removes one instruction per group. Both the entry and numerical function addresses matched at both boundaries for every changed case.

All three Stencil 2D sizes improved at both boundaries with positive paired confidence intervals. Small Stencil 3D lost 7.6% on complete calls and needs recovery. Small Radix and stock ELLPACK also showed slower complete calls on identical binaries. The six changed cases together improved 2.3% on complete calls and 2.9% on compiled entry. Selection was frozen before qualifying the nine holdouts.

All 39 matched C. Passed 365 focused Mech tests, 43 AArch64 tests, 49,152 JIT comparisons and 976 linked recovery and output checks. Two vendored layout tests expect 16 bytes and see 24 on both this build and the unmodified parent. An earlier managed word-collection counter discrepancy remains open.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
