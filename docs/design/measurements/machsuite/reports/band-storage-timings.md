# MachSuite timings for Mech `6545c916b2`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `6802f5311e` and `6545c916b2` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.303× → 1.300× | +0.3% | 6/30 | 1.380× → 1.376× | +0.3% | 5/30 |
| Frozen holdout | 3.515× → 3.514× | 0.0% | 1/9 | 3.521× → 3.501× | +0.6% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.199× → 2.285× | -3.8% | 2.517× → 2.550× | -1.3% |
| MD Grid, small | 2.135× → 2.180× | -2.1% | 2.003× → 2.017× | -0.7% |
| MD Grid, stock | 1.738× → 1.776× | -2.1% | 1.629× → 1.679× | -3.0% |
| MD KNN, small | 1.657× → 1.665× | -0.4% | 1.454× → 1.439× | +1.1% |
| SpMV CRS, small | 1.612× → 1.661× | -2.9% | 1.438× → 1.474× | -2.4% |
| SpMV CRS, stock | 1.705× → 1.655× | +3.0% | 1.336× → 1.364× | -2.0% |
| Backprop, small | 1.652× → 1.651× | +0.1% | 1.649× → 1.649× | 0.0% |
| Backprop, stock | 1.643× → 1.643× | 0.0% | 1.642× → 1.644× | -0.2% |
| Backprop, large | 1.634× → 1.633× | +0.1% | 1.632× → 1.636× | -0.2% |
| MD Grid, large | 1.678× → 1.605× | +4.5% | 1.620× → 1.571× | +3.1% |
| Radix Sort, small | 1.595× → 1.605× | -0.6% | 1.592× → 1.587× | +0.3% |
| SpMV ELLPACK, small | 1.501× → 1.458× | +2.9% | 1.556× → 1.556× | 0.0% |
| Needleman–Wunsch, small | 1.415× → 1.413× | +0.2% | 1.737× → 1.787× | -2.8% |
| SpMV CRS, large | 1.350× → 1.410× | -4.3% | 1.569× → 1.590× | -1.3% |
| Radix Sort, large | 1.401× → 1.402× | -0.1% | 1.424× → 1.419× | +0.3% |
| SpMV ELLPACK, stock | 1.410× → 1.377× | +2.4% | 1.800× → 1.740× | +3.4% |
| Stencil 2D, large | 1.376× → 1.371× | +0.4% | 1.602× → 1.619× | -1.1% |
| Radix Sort, stock | 1.294× → 1.313× | -1.5% | 1.321× → 1.338× | -1.3% |
| Stencil 3D, large | 1.383× → 1.300× | +6.4% | 1.384× → 1.292× | +7.1% |
| SpMV ELLPACK, large | 1.193× → 1.219× | -2.1% | 1.432× → 1.414× | +1.3% |
| Merge Sort, small | 1.192× → 1.138× | +4.7% | 1.078× → 1.060× | +1.7% |
| MD KNN, stock | 1.107× → 1.127× | -1.7% | 1.219× → 1.230× | -0.9% |
| MD KNN, large | 1.102× → 1.109× | -0.7% | 1.062× → 1.076× | -1.3% |
| Stencil 2D, small | 1.086× → 1.067× | +1.8% | 2.556× → 2.585× | -1.1% |
| Stencil 3D, small | 0.840× → 0.878× ✓ | -4.3% | 1.162× → 1.162× | 0.0% |
| Merge Sort, stock | 0.822× → 0.829× ✓ | -0.8% | 0.806× → 0.811× ✓ | -0.6% |
| Needleman–Wunsch, stock | 0.791× → 0.790× ✓ | +0.2% | 0.888× → 0.895× ✓ | -0.8% |
| Merge Sort, large | 0.774× → 0.773× ✓ | +0.2% | 0.767× → 0.769× ✓ | -0.2% |
| Stencil 3D, stock | 0.829× → 0.741× ✓ | +12.0% | 0.797× → 0.697× ✓ | +14.3% |
| Needleman–Wunsch, large | 0.694× → 0.703× ✓ | -1.2% | 0.724× → 0.731× ✓ | -0.9% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.428× → 9.463× | -0.4% | 9.211× → 9.363× | -1.6% |
| Viterbi | 8.508× → 8.511× | 0.0% | 8.604× → 8.604× | 0.0% |
| AES | 8.085× → 8.057× | +0.3% | 9.334× → 9.333× | 0.0% |
| FFT Transpose | 6.443× → 6.443× | 0.0% | 6.578× → 6.490× | +1.4% |
| BFS Queue | 3.704× → 3.759× | -1.5% | 3.700× → 3.482× | +6.3% |
| GEMM Blocked | 2.957× → 2.942× | +0.5% | 2.803× → 2.803× | 0.0% |
| BFS Bulk | 2.923× → 2.927× | -0.1% | 2.760× → 2.786× | -0.9% |
| KMP | 2.236× → 2.219× | +0.7% | 2.252× → 2.240× | +0.6% |
| GEMM Cubic | 0.274× → 0.272× ✓ | +0.5% | 0.265× → 0.266× ✓ | -0.3% |

## Compiler evidence

The compiler evaluates row continuity and packed storage size for checked integer windows. A large packed source with interior rows separated by edge-only rows keeps an independent bank. Contiguous rows and small banks still reuse the private result where the nonoverlap proof holds. This is a measured storage choice. No kernel name, fixture size or source edit enters the rule.

For stock and large Stencil 3D the generated objects exactly match the versions before output packing. The stock Stencil 2D and small Stencil 3D objects exactly preserve the preceding gains. All 28 unaffected optimization cases and the nine frozen holdouts have identical executables within their respective matched comparisons. The trial retaining a constant address in one register had no individually supported speedup and is preserved in ../keep-packed-base-evidence.tar.gz.

Restoring separate storage adds one allocation of 65,408 or 153,408 bytes. The repeated vector body goes from 30 to 29 instructions, still with seven vector loads and no stack access. The two changed cases combined improved from 1.071× to 0.981× on complete calls (+9.1%) and from 1.050× to 0.949× at entry (+10.7%). All four paired speedup intervals exclude zero. Large Stencil 3D remains above parity at both boundaries. Selection preceded holdout qualification.

All 382 focused tests passed. A separate check of the compiler source counted 34,658 synthetic domains and 12,622,029 layouts. It enumerated 45,380,963 row groups in admitted layouts, including 17,550 exact boundaries. The 4,608 generated numerical cases checked 1,156,032 words. All 964 linked comparisons agreed on status, origin, payload and copied bytes. The old and new allocation plans were checked separately, including denial and recovery of the extra allocation. All 3,744 timing triplets passed verification.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.

On both changed cases the compiler entry address matched the parent address at each boundary. The internal window procedure moved by 128 bytes. Diagnostic sampling matched the bytes of each measured procedure. The experiment establishes the benefit of the selected build here and cannot isolate allocation behavior from internal code placement. Stock Stencil 2D complete samples moved by −3.8% with the exact same executable in both roles. That variation is included in the table and cannot be attributed to changed code.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
