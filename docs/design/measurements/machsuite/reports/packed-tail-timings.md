# MachSuite timings for Mech `387a1cfa2c`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `c1f0a3b3eb` and `387a1cfa2c` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.581× → 1.558× | +1.5% | 2/30 | 1.658× → 1.648× | +0.6% | 1/30 |
| Frozen holdout | 3.532× → 3.534× | 0.0% | 1/9 | 3.545× → 3.536× | +0.3% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.404× → 2.367× | +1.6% | 2.934× → 2.778× | +5.6% |
| Radix Sort, small | 2.316× → 2.318× | -0.1% | 2.313× → 2.328× | -0.7% |
| Radix Sort, large | 2.158× → 2.153× | +0.2% | 2.162× → 2.166× | -0.2% |
| SpMV ELLPACK, stock | 2.034× → 2.093× | -2.8% | 1.989× → 2.000× | -0.5% |
| MD Grid, small | 2.085× → 2.038× | +2.3% | 2.036× → 2.058× | -1.1% |
| Merge Sort, small | 2.003× → 1.997× | +0.3% | 1.908× → 1.905× | +0.2% |
| Radix Sort, stock | 1.986× → 1.980× | +0.3% | 2.048× → 2.031× | +0.8% |
| MD KNN, small | 1.951× → 1.889× | +3.3% | 1.689× → 1.750× | -3.5% |
| MD Grid, stock | 1.728× → 1.838× | -6.0% | 1.668× → 1.772× | -5.8% |
| Needleman–Wunsch, small | 1.691× → 1.705× | -0.8% | 2.091× → 2.079× | +0.6% |
| SpMV CRS, stock | 1.726× → 1.702× | +1.4% | 1.441× → 1.539× | -6.3% |
| SpMV ELLPACK, small | 1.771× → 1.689× | +4.8% | 1.714× → 1.785× | -4.0% |
| Backprop, small | 1.673× → 1.675× | -0.2% | 1.658× → 1.668× | -0.6% |
| MD Grid, large | 1.621× → 1.660× | -2.3% | 1.670× → 1.667× | +0.2% |
| SpMV ELLPACK, large | 1.650× → 1.656× | -0.3% | 1.637× → 1.649× | -0.7% |
| Backprop, stock | 1.640× → 1.644× | -0.2% | 1.644× → 1.642× | +0.1% |
| Backprop, large | 1.635× → 1.635× | 0.0% | 1.635× → 1.635× | 0.0% |
| SpMV CRS, small | 1.621× → 1.606× | +0.9% | 1.508× → 1.526× | -1.2% |
| Merge Sort, stock | 1.601× → 1.597× | +0.2% | 1.573× → 1.578× | -0.3% |
| Merge Sort, large | 1.502× → 1.503× | 0.0% | 1.497× → 1.497× | 0.0% |
| Stencil 2D, large | 1.491× → 1.416× | +5.3% | 1.761× → 1.637× | +7.6% |
| MD KNN, large | 1.390× → 1.378× | +0.9% | 1.337× → 1.332× | +0.4% |
| MD KNN, stock | 1.355× → 1.343× | +0.9% | 1.454× → 1.460× | -0.4% |
| Stencil 3D, large | 1.374× → 1.332× | +3.2% | 1.349× → 1.309× | +3.1% |
| SpMV CRS, large | 1.562× → 1.257× | +24.2% | 1.664× → 1.671× | -0.4% |
| Stencil 2D, small | 1.113× → 1.076× | +3.5% | 2.397× → 2.239× | +7.1% |
| Needleman–Wunsch, stock | 1.068× → 1.071× | -0.3% | 1.288× → 1.293× | -0.4% |
| Needleman–Wunsch, large | 1.038× → 1.040× | -0.2% | 1.089× → 1.093× | -0.3% |
| Stencil 3D, small | 0.969× → 0.924× ✓ | +4.9% | 1.377× → 1.221× | +12.8% |
| Stencil 3D, stock | 0.782× → 0.763× ✓ | +2.5% | 0.737× → 0.690× ✓ | +6.8% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.460× → 9.525× | -0.7% | 9.368× → 9.374× | -0.1% |
| Viterbi | 8.406× → 8.406× | 0.0% | 8.495× → 8.494× | 0.0% |
| AES | 8.080× → 8.054× | +0.3% | 10.060× → 10.167× | -1.1% |
| FFT Transpose | 6.519× → 6.503× | +0.2% | 6.447× → 6.428× | +0.3% |
| BFS Queue | 3.741× → 3.759× | -0.5% | 3.694× → 3.572× | +3.4% |
| BFS Bulk | 2.983× → 2.970× | +0.4% | 2.754× → 2.759× | -0.2% |
| GEMM Blocked | 2.941× → 2.959× | -0.6% | 2.761× → 2.745× | +0.6% |
| KMP | 2.255× → 2.253× | +0.1% | 2.254× → 2.254× | 0.0% |
| GEMM Cubic | 0.276× → 0.275× ✓ | +0.4% | 0.270× → 0.272× ✓ | -0.7% |

## Compiler evidence

The compiler ends each partial integer window row with a full SIMD group aligned to the last admitted cell. All lanes lie inside the proved interior. Overlap can only recompute identical values from immutable inputs and write them to a fresh private result. The proof requires at least four interior columns, and leading, trailing and copied border cells retain their original wide-word path.

The six changed cases together improved from 1.268× to 1.225× C on complete calls (+3.5%) and 1.603× to 1.496× at entry (+7.1%). All 12 point estimates improved, and eight paired 95% intervals exclude no change. Small Stencil 2D complete moved from 1.113× to 1.076× (+3.5%, interval −3.4% to +9.6%). The recovery of the prior 8.3% loss is unconfirmed. The earlier 3.7% loss on stock MD KNN entry remains open. The other 24 optimization cases and all nine holdout cases used identical executables for each build. Selection preceded holdout qualification.

On one invocation per affected case, loop bounds and emitted instructions account for 6,158 scalar evaluations replaced by 2,982 packed groups with 5,770 redundant private cell stores. The signed scalar multiply-add and extension instructions disappeared from all six kernels. Five helpers got smaller, with a 436-byte reduction for large Stencil 2D. The sixth had unchanged size. The timed entry and helper addresses matched in all changed comparisons, and the sampled helpers matched the linked code bytes.

All 39 cases passed their source and decoded C output checks. 371 focused tests passed. Another 976 linked recovery probes and 1,536 independent synthetic grid checks covered short rows, every remainder, signed offsets, shared inputs, denial, retry and signed limits. Exact-width synthetic rows emitted identical objects. The schedule audit confirmed 3,744 interleaved triplets.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
