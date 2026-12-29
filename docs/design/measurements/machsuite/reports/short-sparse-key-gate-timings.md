# MachSuite timings for Mech `5c8b5ad9bf`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `d9f0ce5388` and `5c8b5ad9bf` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.166× → 1.182× | -1.3% | 8/30 | 1.233× → 1.229× | +0.3% | 6/30 |
| Frozen holdout | 3.165× → 3.151× | +0.4% | 1/9 | 3.109× → 3.158× | -1.6% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 2.098× → 2.065× | +1.6% | 1.909× → 1.891× | +1.0% |
| SpMV CRS, stock | 1.757× → 2.043× | -14.0% | 1.270× → 1.432× | -11.3% |
| SpMV ELLPACK, stock | 1.951× → 2.040× | -4.3% | 3.046× → 2.127× | +43.2% |
| Stencil 2D, stock | 1.787× → 1.856× | -3.7% | 2.476× → 2.524× | -1.9% |
| SpMV ELLPACK, small | 1.652× → 1.686× | -2.1% | 1.774× → 1.822× | -2.6% |
| MD KNN, small | 1.489× → 1.607× | -7.3% | 1.286× → 1.279× | +0.6% |
| SpMV CRS, small | 1.551× → 1.589× | -2.4% | 1.431× → 1.492× | -4.1% |
| Radix Sort, small | 1.510× → 1.487× | +1.6% | 1.470× → 1.487× | -1.1% |
| MD Grid, stock | 1.435× → 1.424× | +0.8% | 1.407× → 1.385× | +1.6% |
| Stencil 3D, large | 1.366× → 1.417× | -3.6% | 1.311× → 1.330× | -1.4% |
| Stencil 2D, large | 1.338× → 1.387× | -3.5% | 1.558× → 1.591× | -2.1% |
| SpMV ELLPACK, large | 1.300× → 1.365× | -4.8% | 1.511× → 1.556× | -2.9% |
| Radix Sort, large | 1.318× → 1.314× | +0.3% | 1.316× → 1.317× | -0.1% |
| SpMV CRS, large | 1.218× → 1.298× | -6.2% | 1.627× → 1.844× | -11.8% |
| Needleman–Wunsch, small | 1.307× → 1.291× | +1.2% | 1.388× → 1.408× | -1.4% |
| MD Grid, large | 1.230× → 1.245× | -1.2% | 1.220× → 1.208× | +1.0% |
| Merge Sort, small | 1.201× → 1.189× | +1.0% | 1.156× → 1.116× | +3.6% |
| Radix Sort, stock | 1.201× → 1.186× | +1.3% | 1.246× → 1.235× | +0.9% |
| Stencil 2D, small | 1.123× → 1.088× | +3.2% | 2.022× → 2.045× | -1.1% |
| Backprop, small | 1.073× → 1.074× | -0.2% | 1.065× → 1.070× | -0.4% |
| Backprop, stock | 1.041× → 1.036× | +0.5% | 1.038× → 1.031× | +0.7% |
| Backprop, large | 1.027× → 1.030× | -0.3% | 1.035× → 1.030× | +0.5% |
| MD KNN, stock | 0.899× → 0.899× ✓ | 0.0% | 0.965× → 0.965× | 0.0% |
| MD KNN, large | 0.870× → 0.860× ✓ | +1.1% | 0.752× → 0.752× ✓ | 0.0% |
| Stencil 3D, small | 0.838× → 0.851× ✓ | -1.6% | 1.226× → 1.176× | +4.2% |
| Merge Sort, stock | 0.856× → 0.847× ✓ | +1.1% | 0.832× → 0.831× ✓ | +0.1% |
| Merge Sort, large | 0.780× → 0.777× ✓ | +0.4% | 0.767× → 0.769× ✓ | -0.3% |
| Stencil 3D, stock | 0.763× → 0.751× ✓ | +1.7% | 0.720× → 0.684× ✓ | +5.2% |
| Needleman–Wunsch, stock | 0.560× → 0.552× ✓ | +1.5% | 0.612× → 0.617× ✓ | -0.8% |
| Needleman–Wunsch, large | 0.444× → 0.446× ✓ | -0.6% | 0.468× → 0.468× ✓ | 0.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.452× → 9.347× | +1.1% | 9.244× → 9.217× | +0.3% |
| AES | 8.523× → 8.365× | +1.9% | 9.600× → 9.666× | -0.7% |
| Viterbi | 8.181× → 8.155× | +0.3% | 8.154× → 8.144× | +0.1% |
| FFT Transpose | 6.347× → 6.312× | +0.5% | 6.325× → 6.268× | +0.9% |
| BFS Queue | 2.761× → 2.766× | -0.2% | 2.546× → 2.889× | -11.9% |
| GEMM Blocked | 2.438× → 2.429× | +0.4% | 2.308× → 2.309× | -0.1% |
| BFS Bulk | 2.360× → 2.365× | -0.2% | 2.136× → 2.182× | -2.1% |
| KMP | 1.751× → 1.753× | -0.1% | 1.763× → 1.762× | 0.0% |
| GEMM Cubic | 0.273× → 0.274× ✓ | -0.1% | 0.268× → 0.268× ✓ | 0.0% |

## Compiler evidence

The shorter paired-prefix path skips four indirect reads when both suffixes are canonical padding. It executes for 41 small and 26 stock row pairs, removing 164 and 104 reads. The compiler checks raw keys first and reads both weight packs together. The longer suffix, exceptional floating-point paths, checked replay and publication stay in source order. Only the small and stock ELLPACK executables change.

Stock compiled entry improves 3.046× → 2.127× C (+43.2%, paired 95% speedup interval +24.4% to +59.3%). Both alternate stock entry comparisons are inconclusive. Small compiled entry improves 1.727× → 1.219× C at 0x2e80 (+41.7%, +0.9% to +85.0%). Small primary entry and all changed complete-call comparisons are inconclusive. These gains are sensitive to placement. The linked entry and helper addresses match inside each comparison.

All 628 focused tests, 152,712 direct checks, 1,356 and 1,734 linked replay checks, and all 39 original and decoded C-output checks passed. The selection used the optimization evidence and was frozen before holdout qualification. All nine holdout executables and the other 28 optimization executables are byte-identical across the comparison.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Native instructions

| Case | Skipped row pairs | Previous → new instructions | Previous → new indirect reads | Reached stack operands |
| --- | ---: | ---: | ---: | ---: |
| ellpack/small | 41 | 11114 → 11032 | 1096 → 932 | 0 |
| ellpack/stock | 26 | 23889 → 24513 | 2426 → 2322 | 0 |

## Separate fixed-address diagnostics

| Size | Boundary | Primary speedup | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| ellpack/small | Complete call | -2.1% (-16.3% to +13.6%) | -5.8% (-36.4% to +58.7%) | -6.5% (-27.4% to +26.8%) |
| ellpack/small | Compiled entry | -2.6% (-8.6% to +6.5%) | +4.3% (-32.0% to +59.3%) | +41.7% (+0.9% to +85.0%) |
| ellpack/stock | Complete call | -4.3% (-13.4% to +0.8%) | -13.0% (-26.5% to +8.1%) | +5.5% (-6.6% to +17.0%) |
| ellpack/stock | Compiled entry | +43.2% (+24.4% to +59.3%) | -4.0% (-22.2% to +8.3%) | -2.1% (-11.6% to +13.2%) |
