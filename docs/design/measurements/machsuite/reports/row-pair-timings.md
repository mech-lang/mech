# MachSuite timings for Mech `303a3c9371`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `766e52b290` and `303a3c9371` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.570× → 1.566× | +0.3% | 1/30 | 1.665× → 1.659× | +0.4% | 1/30 |
| Frozen holdout | 3.506× → 3.504× | +0.1% | 1/9 | 3.513× → 3.485× | +0.8% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.463× → 2.462× | 0.0% | 3.118× → 2.948× | +5.8% |
| Radix Sort, small | 2.340× → 2.332× | +0.4% | 2.302× → 2.309× | -0.3% |
| Radix Sort, large | 2.176× → 2.181× | -0.2% | 2.183× → 2.179× | +0.2% |
| MD Grid, small | 2.104× → 2.104× | 0.0% | 2.040× → 2.111× | -3.4% |
| SpMV ELLPACK, stock | 2.044× → 2.053× | -0.4% | 1.962× → 1.895× | +3.5% |
| Merge Sort, small | 2.021× → 1.997× | +1.2% | 1.907× → 1.910× | -0.2% |
| Radix Sort, stock | 1.952× → 1.915× | +1.9% | 2.031× → 2.017× | +0.7% |
| MD KNN, small | 1.843× → 1.843× | 0.0% | 1.703× → 1.695× | +0.5% |
| SpMV ELLPACK, small | 1.728× → 1.728× | 0.0% | 1.714× → 1.678× | +2.1% |
| MD Grid, stock | 1.758× → 1.721× | +2.1% | 1.683× → 1.810× | -7.0% |
| SpMV CRS, stock | 1.689× → 1.706× | -1.0% | 1.388× → 1.439× | -3.6% |
| Needleman–Wunsch, small | 1.672× → 1.663× | +0.6% | 2.177× → 2.117× | +2.8% |
| Backprop, small | 1.649× → 1.647× | +0.1% | 1.611× → 1.626× | -0.9% |
| Backprop, stock | 1.640× → 1.637× | +0.2% | 1.640× → 1.642× | -0.1% |
| Backprop, large | 1.629× → 1.633× | -0.3% | 1.633× → 1.632× | 0.0% |
| Merge Sort, stock | 1.613× → 1.607× | +0.4% | 1.596× → 1.586× | +0.6% |
| MD Grid, large | 1.593× → 1.585× | +0.5% | 1.590× → 1.557× | +2.1% |
| SpMV ELLPACK, large | 1.609× → 1.581× | +1.7% | 1.631× → 1.625× | +0.4% |
| SpMV CRS, small | 1.544× → 1.575× | -2.0% | 1.500× → 1.446× | +3.7% |
| Merge Sort, large | 1.568× → 1.567× | +0.1% | 1.501× → 1.499× | +0.2% |
| Stencil 2D, large | 1.603× → 1.491× | +7.5% | 1.937× → 1.803× | +7.5% |
| SpMV CRS, large | 1.381× → 1.429× | -3.4% | 1.586× → 1.621× | -2.2% |
| Stencil 3D, large | 1.395× → 1.402× | -0.5% | 1.389× → 1.389× | 0.0% |
| MD KNN, large | 1.340× → 1.378× | -2.8% | 1.359× → 1.306× | +4.0% |
| MD KNN, stock | 1.328× → 1.353× | -1.8% | 1.448× → 1.445× | +0.2% |
| Needleman–Wunsch, stock | 1.082× → 1.088× | -0.6% | 1.276× → 1.297× | -1.7% |
| Stencil 2D, small | 1.103× → 1.072× | +2.9% | 2.500× → 2.611× | -4.2% |
| Needleman–Wunsch, large | 1.036× → 1.032× | +0.4% | 1.082× → 1.096× | -1.3% |
| Stencil 3D, small | 0.955× → 0.955× | 0.0% | 1.405× → 1.378× | +2.0% |
| Stencil 3D, stock | 0.788× → 0.771× ✓ | +2.3% | 0.741× → 0.734× ✓ | +0.9% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.184× → 9.226× | -0.5% | 9.290× → 9.206× | +0.9% |
| Viterbi | 8.617× → 8.625× | -0.1% | 8.685× → 8.631× | +0.6% |
| AES | 7.948× → 7.897× | +0.6% | 9.450× → 9.381× | +0.7% |
| FFT Transpose | 6.828× → 6.887× | -0.8% | 6.693× → 6.679× | +0.2% |
| BFS Queue | 3.695× → 3.700× | -0.1% | 3.655× → 3.523× | +3.7% |
| BFS Bulk | 2.934× → 2.978× | -1.5% | 2.728× → 2.706× | +0.8% |
| GEMM Blocked | 2.916× → 2.861× | +1.9% | 2.781× → 2.793× | -0.4% |
| KMP | 2.212× → 2.182× | +1.4% | 2.202× → 2.183× | +0.9% |
| GEMM Cubic | 0.267× → 0.267× ✓ | -0.3% | 0.261× → 0.262× ✓ | -0.2% |

## Compiler evidence

The compiler shares identical input locations between adjacent output rows of a private integer window. It requires the same input loan and relative address, limits the number of live vectors and keeps the single-row path for odd final rows. Ordered terms, saturation checks, resource fees, rollback and the source programs are unchanged.

Across the three Stencil 2D sizes, the complete-call ratio went from 1.633× to 1.579× C (+3.4%) and compiled entry from 2.472× to 2.403× (+2.9%). Large gained 7.5% at both boundaries and stock entry gained 5.8%, each with a paired interval above zero. Stock complete was flat. Small entry measured 4.2% slower (−12.2% to +3.4%) and remains open. The decision was frozen before any holdout builds or measurements. The other 27 optimization cases and all nine holdouts had byte-identical executables within each comparison, including the apparent large MD KNN and Backprop complete-call losses.

For eight interior outputs the steady loop now uses 12 vector reads instead of 18. It keeps two vector multiplies and 16 multiply-adds with no stack references. Small, stock and large use 50, 55 and 56 instructions per eight outputs, down from 58, 68 and 70. Total steady vector reads fell from 3,843 to 2,583, 17,010 to 11,340 and 71,145 to 47,523. Generated helpers grew by 272, 212 and 704 bytes.

Entry addresses and internal helper addresses matched for both boundaries. The recorded helper bytes matched both timed executables and the sampling build. On stock, 32.3–33.7% of helper samples were in the input magnitude check and packing loop. Its four dependent unsigned maxima warrant a separate test across both ranks.

All 30 optimization cases and all nine frozen holdouts matched C from original and decoded programs. Passed 371 focused tests, 976 real-span recovery checks and 768 synthetic row-pair checks. The audit verified 3,744 matched triplets, all six orders and the executable hashes. A prior 3.7% stock MD KNN entry loss and the parity margin for small Stencil 3D remain open.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
