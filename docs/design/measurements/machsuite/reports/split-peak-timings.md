# MachSuite timings for Mech `c1f0a3b3eb`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `303a3c9371` and `c1f0a3b3eb` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.547× → 1.552× | -0.4% | 2/30 | 1.659× → 1.641× | +1.1% | 1/30 |
| Frozen holdout | 3.525× → 3.525× | 0.0% | 1/9 | 3.522× → 3.497× | +0.7% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.460× → 2.391× | +2.9% | 2.884× → 2.817× | +2.4% |
| Radix Sort, small | 2.284× → 2.286× | -0.1% | 2.324× → 2.318× | +0.2% |
| Radix Sort, large | 2.166× → 2.158× | +0.3% | 2.175× → 2.180× | -0.2% |
| MD Grid, small | 2.126× → 2.128× | -0.1% | 2.102× → 2.040× | +3.1% |
| SpMV ELLPACK, stock | 1.966× → 2.035× | -3.4% | 1.970× → 2.030× | -3.0% |
| Radix Sort, stock | 1.990× → 1.986× | +0.2% | 2.065× → 2.065× | 0.0% |
| Merge Sort, small | 1.964× → 1.973× | -0.5% | 1.922× → 1.916× | +0.3% |
| MD KNN, small | 1.835× → 1.913× | -4.1% | 1.727× → 1.703× | +1.4% |
| SpMV ELLPACK, small | 1.681× → 1.797× | -6.5% | 1.696× → 1.678× | +1.1% |
| SpMV CRS, stock | 1.739× → 1.756× | -1.0% | 1.350× → 1.410× | -4.3% |
| MD Grid, stock | 1.665× → 1.732× | -3.9% | 1.631× → 1.685× | -3.2% |
| Needleman–Wunsch, small | 1.675× → 1.671× | +0.3% | 2.058× → 2.067× | -0.4% |
| Backprop, small | 1.648× → 1.649× | -0.1% | 1.646× → 1.649× | -0.2% |
| Backprop, stock | 1.641× → 1.641× | 0.0% | 1.647× → 1.647× | 0.0% |
| SpMV ELLPACK, large | 1.588× → 1.637× | -3.0% | 1.614× → 1.615× | 0.0% |
| Backprop, large | 1.634× → 1.634× | 0.0% | 1.633× → 1.634× | -0.1% |
| Merge Sort, stock | 1.611× → 1.605× | +0.4% | 1.614× → 1.598× | +1.0% |
| MD Grid, large | 1.593× → 1.577× | +1.0% | 1.608× → 1.583× | +1.5% |
| Merge Sort, large | 1.504× → 1.505× | -0.1% | 1.499× → 1.495× | +0.3% |
| Stencil 2D, large | 1.497× → 1.460× | +2.5% | 1.773× → 1.737× | +2.1% |
| SpMV CRS, small | 1.514× → 1.453× | +4.2% | 1.536× → 1.410× | +8.9% |
| MD KNN, large | 1.360× → 1.374× | -1.1% | 1.323× → 1.317× | +0.5% |
| Stencil 3D, large | 1.390× → 1.369× | +1.6% | 1.390× → 1.335× | +4.1% |
| MD KNN, stock | 1.320× → 1.312× | +0.5% | 1.445× → 1.450× | -0.4% |
| SpMV CRS, large | 1.330× → 1.286× | +3.4% | 1.559× → 1.524× | +2.2% |
| Stencil 2D, small | 1.028× → 1.122× | -8.3% | 2.622× → 2.298× | +14.1% |
| Needleman–Wunsch, stock | 1.089× → 1.088× | +0.1% | 1.298× → 1.293× | +0.4% |
| Needleman–Wunsch, large | 1.056× → 1.037× | +1.8% | 1.106× → 1.106× | 0.0% |
| Stencil 3D, small | 0.864× → 0.871× ✓ | -0.9% | 1.387× → 1.414× | -1.9% |
| Stencil 3D, stock | 0.776× → 0.748× ✓ | +3.6% | 0.755× → 0.721× ✓ | +4.6% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.326× → 9.344× | -0.2% | 9.255× → 9.314× | -0.6% |
| Viterbi | 8.632× → 8.626× | +0.1% | 8.461× → 8.454× | +0.1% |
| AES | 8.306× → 8.167× | +1.7% | 9.846× → 9.668× | +1.8% |
| FFT Transpose | 6.739× → 6.755× | -0.2% | 6.700× → 6.714× | -0.2% |
| BFS Queue | 3.607× → 3.643× | -1.0% | 3.675× → 3.642× | +0.9% |
| BFS Bulk | 2.978× → 2.948× | +1.0% | 2.713× → 2.669× | +1.6% |
| GEMM Blocked | 2.883× → 2.893× | -0.4% | 2.753× → 2.758× | -0.2% |
| KMP | 2.236× → 2.260× | -1.0% | 2.199× → 2.159× | +1.9% |
| GEMM Cubic | 0.269× → 0.269× ✓ | 0.0% | 0.267× → 0.265× ✓ | +1.1% |

## Compiler evidence

The generated magnitude check keeps four independent unsigned SIMD maxima during packing and combines them at the exit. Each 16-word group still executes 26 instructions, including four load pairs and two store pairs. Maximum dependency depth fell from four to one with no stack references in the loop. Three initial register copies and three exit maxima are paid once per span. Signed saturation, wide overflow checks, recovery on failure, and logical fees remain intact.

The change was selected before holdout qualification. Across six changed cases entry went from 1.641× to 1.576× C (+4.1%) and complete from 1.234× to 1.232× (+0.1%). Seven paired 95% intervals favor the new compiler. The other 24 optimization cases and all nine holdouts used identical binaries in both builds. This includes the measured small ELLPACK loss.

Small Stencil 2D improved from 2.622× to 2.298× at entry (+14.1%), but complete calls regressed from 1.028× to 1.122× (−8.3%, paired 95% interval −15.0% to −1.8%). Complete calls lost in 31 of 48 blocks and the result has the same sign in both sample halves and both relative execution orders. Counters and generated helper addresses match. The entry allocations and the single output request are unchanged. Attribution remains open. Small Stencil 3D passed the complete-call threshold on both sides of this comparison, so the improved count cannot be credited to this change.

Linked and sampled numerical helper bytes agree, with matching addresses at both boundaries. Scan samples as a share of the helper fell on all six cases. For small Stencil 2D, the share went from 32.6–36.4% to 21.3–23.9%. Stock Stencil 2D went from 32.3–33.7% to 22.6–24.8%. Helper size changes ranged from zero to +36 bytes. These shares describe warm profiles, separate from the fixed comparison.

All 39 cases matched C from source and decoded programs. 371 focused tests passed, including the extended eight-group extrema test. A further 976 real-span recovery checks and 768 synthetic comparisons matched. The schedule audit verified 3,744 triplets. The earlier 3.7% loss on stock MD KNN entry remains open.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
