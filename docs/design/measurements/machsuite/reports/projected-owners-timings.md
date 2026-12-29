# MachSuite timings for Mech `b25ac2a18b`

The optimization set has 30 cases from ten kernels at small, stock, and large sizes. The frozen holdout has nine stock cases. All 39 compiled and matched the audited C outputs in original and decoded artifact forms.

Each row compares fresh samples of `26824db469` and `b25ac2a18b` against strict Clang 23.1.4 C on Apple M3. Both timing boundaries use 48 matched blocks per case. Changed Mech executables used the same linked native entry address at each boundary. Speedup is the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 3.327× → 3.073× | +8.3% | 1/30 | 3.776× → 3.440× | +9.8% | 1/30 |
| Frozen holdout | 4.027× → 3.699× | +8.9% | 1/9 | 4.139× → 3.704× | +11.7% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Merge Sort, small | 7.826× → 7.700× | +1.6% | 7.633× → 7.415× | +2.9% |
| Radix Sort, small | 12.459× → 6.832× | +82.4% | 12.230× → 6.857× | +78.4% |
| Radix Sort, large | 12.675× → 6.809× | +86.2% | 12.851× → 7.020× | +83.1% |
| Merge Sort, stock | 6.800× → 6.621× | +2.7% | 6.727× → 6.669× | +0.9% |
| Merge Sort, large | 6.614× → 6.475× | +2.1% | 6.572× → 6.368× | +3.2% |
| Radix Sort, stock | 11.893× → 6.375× | +86.6% | 12.369× → 6.665× | +85.6% |
| Needleman–Wunsch, small | 5.852× → 5.401× | +8.4% | 7.728× → 7.050× | +9.6% |
| Needleman–Wunsch, large | 5.750× → 5.255× | +9.4% | 6.082× → 5.529× | +10.0% |
| Needleman–Wunsch, stock | 5.333× → 4.704× | +13.4% | 6.087× → 5.513× | +10.4% |
| MD Grid, small | 4.708× → 4.521× | +4.1% | 4.501× → 4.416× | +1.9% |
| MD Grid, stock | 3.773× → 3.721× | +1.4% | 3.693× → 3.699× | -0.2% |
| SpMV ELLPACK, stock | 3.150× → 3.343× | -5.8% | 3.742× → 3.392× | +10.3% |
| MD Grid, large | 3.335× → 3.300× | +1.1% | 3.326× → 3.292× | +1.0% |
| SpMV ELLPACK, large | 3.375× → 3.271× | +3.2% | 4.292× → 4.109× | +4.4% |
| MD KNN, small | 3.485× → 3.000× | +16.2% | 3.406× → 2.898× | +17.5% |
| Stencil 2D, stock | 2.921× → 2.914× | +0.2% | 3.424× → 3.484× | -1.7% |
| SpMV ELLPACK, small | 2.834× → 2.730× | +3.8% | 3.215× → 3.036× | +5.9% |
| MD KNN, large | 3.097× → 2.708× | +14.4% | 3.066× → 2.714× | +13.0% |
| MD KNN, stock | 2.737× → 2.356× | +16.1% | 3.119× → 2.678× | +16.4% |
| Backprop, small | 2.052× → 2.277× | -9.9% | 2.053× → 2.113× | -2.9% |
| SpMV CRS, stock | 2.183× → 2.215× | -1.4% | 2.938× → 2.806× | +4.7% |
| Backprop, stock | 2.097× → 2.178× | -3.7% | 2.068× → 2.206× | -6.3% |
| Backprop, large | 2.045× → 2.177× | -6.1% | 2.030× → 2.165× | -6.2% |
| Stencil 2D, large | 2.010× → 2.007× | +0.2% | 2.468× → 2.473× | -0.2% |
| SpMV CRS, small | 1.894× → 1.864× | +1.6% | 2.192× → 2.096× | +4.6% |
| Stencil 3D, large | 1.852× → 1.857× | -0.2% | 1.867× → 1.859× | +0.4% |
| SpMV CRS, large | 1.657× → 1.682× | -1.5% | 2.544× → 2.573× | -1.1% |
| Stencil 2D, small | 1.085× → 1.180× | -8.0% | 3.498× → 3.343× | +4.6% |
| Stencil 3D, small | 1.063× → 1.102× | -3.5% | 1.569× → 1.528× | +2.7% |
| Stencil 3D, stock | 0.971× → 0.966× ✓ | +0.5% | 0.956× → 0.959× ✓ | -0.3% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 13.208× → 12.555× | +5.2% | 17.777× → 15.889× | +11.9% |
| FFT | 9.356× → 9.380× | -0.3% | 9.227× → 9.182× | +0.5% |
| Viterbi | 8.648× → 8.669× | -0.2% | 8.878× → 8.586× | +3.4% |
| FFT Transpose | 7.017× → 6.593× | +6.4% | 6.751× → 6.408× | +5.4% |
| BFS Queue | 5.151× → 3.769× | +36.7% | 4.986× → 3.562× | +40.0% |
| GEMM Blocked | 2.942× → 2.948× | -0.2% | 2.843× → 2.880× | -1.3% |
| BFS Bulk | 4.151× → 2.880× | +44.2% | 4.180× → 2.728× | +53.2% |
| KMP | 2.165× → 2.197× | -1.5% | 2.352× → 2.252× | +4.4% |
| GEMM Cubic | 0.272× → 0.274× ✓ | -0.5% | 0.260× → 0.260× ✓ | +0.2% |

## Compiler evidence

The compiler delays acquisition of eligible projected array owners until the branch uses each owner. It still performs the original checked projection. On stock Radix, 19 acquisitions move off paths that skip their projected owner. The three speculative acquisitions skipped per continuing histogram iteration total 98,304 per stock invocation. Native entry code shrinks from 9,712 to 8,576 bytes. Stack accesses account for 41.0–41.4% of generated-code samples before the change and 28.2–28.4% afterward.

The pass changes 18 optimization cases across six kernels. The 12 unchanged binaries are timing controls. Their geometric mean varies by −1.0% on complete calls and +2.8% at entry.

Backprop regresses on complete calls at all three sizes. The stock and large compiled entries also regress, with 95% matched intervals below zero speedup. Native entry frames grow by 96 bytes at all three sizes. Independent stock profiles at two sampling periods place 57–58% of generated-code samples on stack accesses before the change and 59–60% afterward. The optimization decision retained the supported Radix, Needleman–Wunsch, and MD KNN gains before any holdout timing.

All 358 focused tests and 444 Radix output, checked-failure, and recovery comparisons passed. Stock Stencil 3D has an upper bound of 0.987× on complete calls and 0.983× at entry. The unchanged kernel supplies the optimization parity count at both boundaries.

[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
