# MachSuite timings for Mech `979026382d`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `956c90c779` and `979026382d` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 2.869× → 2.739× | +4.8% | 0/30 | 3.187× → 3.035× | +5.0% | 1/30 |
| Frozen holdout | 3.539× → 3.536× | +0.1% | 1/9 | 3.531× → 3.500× | +0.9% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Needleman–Wunsch, small | 5.334× → 5.365× | -0.6% | 7.088× → 7.053× | +0.5% |
| Needleman–Wunsch, large | 5.173× → 5.156× | +0.3% | 5.433× → 5.454× | -0.4% |
| Merge Sort, small | 5.167× → 5.133× | +0.7% | 5.105× → 5.052× | +1.0% |
| Needleman–Wunsch, stock | 4.849× → 4.819× | +0.6% | 5.355× → 5.435× | -1.5% |
| MD Grid, small | 4.787× → 4.796× | -0.2% | 4.523× → 4.477× | +1.0% |
| Merge Sort, stock | 4.512× → 4.490× | +0.5% | 4.514× → 4.461× | +1.2% |
| Merge Sort, large | 4.243× → 4.273× | -0.7% | 4.289× → 4.251× | +0.9% |
| Radix Sort, small | 6.112× → 4.216× | +45.0% | 6.264× → 4.290× | +46.0% |
| Radix Sort, large | 6.138× → 4.064× | +51.1% | 6.209× → 4.072× | +52.5% |
| Radix Sort, stock | 5.762× → 3.817× | +51.0% | 6.018× → 3.944× | +52.6% |
| MD Grid, stock | 3.764× → 3.724× | +1.1% | 3.748× → 3.730× | +0.5% |
| SpMV ELLPACK, large | 3.313× → 3.324× | -0.3% | 4.226× → 3.827× | +10.4% |
| MD Grid, large | 3.323× → 3.312× | +0.3% | 3.293× → 3.296× | -0.1% |
| SpMV ELLPACK, stock | 3.212× → 3.162× | +1.6% | 3.207× → 3.217× | -0.3% |
| MD KNN, small | 3.066× → 3.073× | -0.2% | 2.840× → 2.870× | -1.1% |
| Stencil 2D, stock | 2.794× → 2.775× | +0.7% | 3.517× → 3.552× | -1.0% |
| MD KNN, large | 2.735× → 2.722× | +0.5% | 2.709× → 2.721× | -0.5% |
| SpMV ELLPACK, small | 2.648× → 2.648× | 0.0% | 3.016× → 2.880× | +4.7% |
| SpMV CRS, stock | 2.501× → 2.475× | +1.0% | 3.020× → 2.922× | +3.4% |
| MD KNN, stock | 2.355× → 2.362× | -0.3% | 2.659× → 2.670× | -0.4% |
| Stencil 2D, large | 2.117× → 2.109× | +0.3% | 2.516× → 2.523× | -0.3% |
| SpMV CRS, small | 1.969× → 1.985× | -0.8% | 2.135× → 2.135× | 0.0% |
| Stencil 3D, large | 1.846× → 1.846× | 0.0% | 1.871× → 1.871× | 0.0% |
| Backprop, small | 1.668× → 1.659× | +0.5% | 1.681× → 1.687× | -0.3% |
| Backprop, stock | 1.653× → 1.650× | +0.2% | 1.647× → 1.654× | -0.4% |
| Backprop, large | 1.640× → 1.641× | 0.0% | 1.645× → 1.650× | -0.3% |
| SpMV CRS, large | 1.876× → 1.589× | +18.1% | 2.515× → 2.478× | +1.5% |
| Stencil 2D, small | 1.173× → 1.192× | -1.6% | 3.111× → 3.055× | +1.8% |
| Stencil 3D, small | 1.076× → 1.069× | +0.7% | 1.539× → 1.447× | +6.3% |
| Stencil 3D, stock | 0.983× → 0.995× | -1.2% | 0.972× → 0.983× ✓ | -1.1% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.271× → 9.226× | +0.5% | 9.208× → 9.246× | -0.4% |
| Viterbi | 8.634× → 8.604× | +0.3% | 8.524× → 8.534× | -0.1% |
| AES | 8.444× → 8.445× | 0.0% | 9.827× → 9.577× | +2.6% |
| FFT Transpose | 6.359× → 6.434× | -1.2% | 6.463× → 6.351× | +1.8% |
| BFS Queue | 3.654× → 3.701× | -1.3% | 3.697× → 3.612× | +2.3% |
| BFS Bulk | 3.000× → 2.949× | +1.7% | 2.742× → 2.725× | +0.6% |
| GEMM Blocked | 3.010× → 2.943× | +2.3% | 2.835× → 2.802× | +1.2% |
| KMP | 2.227× → 2.267× | -1.8% | 2.188× → 2.192× | -0.2% |
| GEMM Cubic | 0.275× → 0.275× ✓ | +0.2% | 0.272× → 0.272× ✓ | +0.1% |

## Compiler evidence

The compiler derives the grouped bucket index from the reached typed arithmetic and checks the three spans and both writable owners once. It reuses the same loaded item and checked counter for the two original writes. Only the three Radix Sort optimization objects change, with equal linked entry addresses at both timing boundaries.

The stock admitted scatter loop has 23 AArch64 instructions in its steady-state body. A failed conversion or position check resumes the source at the first unwritten row. The generated entry grows from 9,284 to 9,868 code bytes and has a 400-byte stack frame at both revisions.

All 39 cases match the audited C outputs in original and decoded forms. The 358 focused tests, 4,320 direct scatter comparisons, 444 real Radix output and recovery comparisons, 1,344 grouped-add comparisons, and 1,008 reflected-copy comparisons passed. The nine holdouts used identical binaries.

Stock Stencil 3D complete call measures 0.995× with an upper 95% bound of 1.010×. Both revisions use the same linked worker. Its compiled entry is 0.983× with an upper bound of 0.995×.

The new scatter loop was sampled at each size in the exact qualified object. Needleman–Wunsch small now has the highest complete-call and entry ratios. Its entry spends 36.6–36.8% of samples on stack operations, and the score initialization helper accounts for 20.9–21.1% of its execution samples.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
