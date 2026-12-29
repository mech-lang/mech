# MachSuite timings for Mech `419c3d3e14`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `ecfbedb055` and `419c3d3e14` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.252× → 1.254× | -0.2% | 7/30 | 1.292× → 1.284× | +0.7% | 6/30 |
| Frozen holdout | 3.579× → 3.585× | -0.2% | 1/9 | 3.529× → 3.527× | 0.0% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.628× → 2.679× | -1.9% | 1.773× → 2.151× | -17.5% |
| Stencil 2D, stock | 1.901× → 1.963× | -3.2% | 2.442× → 2.358× | +3.5% |
| SpMV CRS, stock | 1.738× → 1.910× | -9.0% | 1.269× → 1.269× | 0.0% |
| MD Grid, small | 1.931× → 1.862× | +3.7% | 1.851× → 1.876× | -1.3% |
| SpMV ELLPACK, small | 1.667× → 1.708× | -2.4% | 1.552× → 1.586× | -2.2% |
| Needleman–Wunsch, small | 1.607× → 1.619× | -0.7% | 1.725× → 1.691× | +2.0% |
| SpMV CRS, small | 1.626× → 1.610× | +1.0% | 1.556× → 1.592× | -2.3% |
| MD Grid, stock | 1.529× → 1.574× | -2.8% | 1.447× → 1.433× | +0.9% |
| MD Grid, large | 1.483× → 1.520× | -2.4% | 1.494× → 1.334× | +12.0% |
| MD KNN, small | 1.487× → 1.500× | -0.9% | 1.341× → 1.288× | +4.1% |
| Radix Sort, small | 1.462× → 1.457× | +0.3% | 1.446× → 1.449× | -0.2% |
| SpMV ELLPACK, large | 1.315× → 1.348× | -2.4% | 1.442× → 1.477× | -2.4% |
| Stencil 3D, large | 1.342× → 1.332× | +0.8% | 1.296× → 1.300× | -0.3% |
| Radix Sort, large | 1.290× → 1.309× | -1.4% | 1.326× → 1.321× | +0.4% |
| Stencil 2D, large | 1.294× → 1.298× | -0.3% | 1.521× → 1.526× | -0.3% |
| Backprop, small | 1.351× → 1.248× | +8.3% | 1.345× → 1.248× | +7.8% |
| Backprop, stock | 1.325× → 1.224× | +8.3% | 1.326× → 1.223× | +8.5% |
| Backprop, large | 1.320× → 1.218× | +8.3% | 1.317× → 1.242× | +6.0% |
| Radix Sort, stock | 1.178× → 1.179× | -0.1% | 1.215× → 1.214× | +0.1% |
| SpMV CRS, large | 1.130× → 1.145× | -1.3% | 1.403× → 1.361× | +3.1% |
| Merge Sort, small | 1.142× → 1.136× | +0.5% | 1.062× → 1.077× | -1.4% |
| Stencil 2D, small | 1.098× → 1.117× | -1.7% | 2.314× → 2.131× | +8.6% |
| MD KNN, stock | 1.048× → 1.033× | +1.4% | 1.074× → 1.065× | +0.8% |
| MD KNN, large | 0.921× → 0.921× ✓ | 0.0% | 0.895× → 0.887× ✓ | +0.9% |
| Stencil 3D, small | 0.831× → 0.868× ✓ | -4.2% | 1.158× → 1.237× | -6.4% |
| Merge Sort, stock | 0.819× → 0.823× ✓ | -0.5% | 0.810× → 0.805× ✓ | +0.7% |
| Needleman–Wunsch, stock | 0.799× → 0.796× ✓ | +0.4% | 0.882× → 0.875× ✓ | +0.8% |
| Merge Sort, large | 0.776× → 0.776× ✓ | +0.1% | 0.772× → 0.769× ✓ | +0.4% |
| Stencil 3D, stock | 0.723× → 0.733× ✓ | -1.3% | 0.673× → 0.690× ✓ | -2.4% |
| Needleman–Wunsch, large | 0.689× → 0.690× ✓ | -0.1% | 0.801× → 0.801× ✓ | 0.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.480× → 9.498× | -0.2% | 9.208× → 9.194× | +0.1% |
| AES | 8.969× → 8.968× | 0.0% | 10.077× → 10.112× | -0.3% |
| Viterbi | 8.385× → 8.396× | -0.1% | 8.472× → 8.453× | +0.2% |
| FFT Transpose | 6.554× → 6.644× | -1.3% | 6.724× → 6.697× | +0.4% |
| BFS Queue | 3.654× → 3.673× | -0.5% | 3.417× → 3.389× | +0.8% |
| BFS Bulk | 3.031× → 3.039× | -0.3% | 2.687× → 2.678× | +0.3% |
| GEMM Blocked | 2.966× → 2.968× | -0.1% | 2.810× → 2.836× | -0.9% |
| KMP | 2.314× → 2.287× | +1.2% | 2.336× → 2.347× | -0.5% |
| GEMM Cubic | 0.271× → 0.271× ✓ | 0.0% | 0.266× → 0.266× ✓ | +0.3% |

## Compiler evidence

Profiles placed two of the four-row dot loops among the warm Backprop hotspots. For one-column products with nontransposed input and no fused epilogue or cancellation, the established ordered stream emitter can share one contiguous right-hand vector. Four adjacent left rows are proved complete before the new path is admitted. Each SIMD lane retains its own ordered sum from positive zero. The product keeps the separate multiply and add, handles the odd inner term, and leaves partial row bands to their existing paths.

In each training example the four-row bands of the five products cover 9,216 scalar products. The three-row output cannot enter a four-row band. The compiler changes 2,304 single-term loop passes into 1,136 two-term passes and 32 one-term tails. All five generated loops have five vector loads, four vector multiplies, four ordered vector adds, four lane rearrangements and one conditional backedge. A full pass now takes 21 instructions for two terms, compared with 22–25 for one in the parent. There are no stack reloads in those new inner loops. The generated caller shrank from 73,792 to 72,716 bytes and the frame from 5,424 to 5,376 bytes.

All six affected 95% speedup intervals exclude zero. Across the three sizes Backprop improved from 1.332× to 1.230× C (+8.3%) on complete calls and 1.329× to 1.237× C (+7.4%) on compiled entry. The other 27 optimization executables are byte-identical. They moved from 1.244× to 1.257× C on complete calls (−1.1%). That variation outweighs the Backprop gain in the complete-call aggregate. The selection retained the supported local change before opening the holdout.

Each changed pair used identical compiled entry addresses at each timing boundary. The separate sampling actors reproduced the entry addresses, original object hashes and inner-loop instruction words. Stock steady-loop sample shares moved from 16.91% and 24.61% to 13.48% and 13.70% at the two sampling periods. The small parent varied between 11.64% and 16.91%, so the sample shares serve as attribution and the timing blocks establish the gain. The only changed holdout, GEMM Cubic, showed no statistically resolved difference at either boundary.

The 618 selected native tests passed. The IR test now recognizes the ordered four-row schedule and exercises zero-sized inputs, short rows, row and column tails, sentinel cells and bitwise ordered references. Across 17 more matrix geometries, original and decoded artifacts agreed on 10,880 direct checks including offset pointers, short inputs, wrong geometry, nonfinite values and post-error recovery. The automatic and bounded Backprop probes compared 114 outcomes each, with all 5,251 output words checked on each successful call. All 39 cases qualified and the schedule audit checked every one of the 3,744 triplets.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
