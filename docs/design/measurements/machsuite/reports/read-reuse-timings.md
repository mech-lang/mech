# MachSuite timings for Mech `2934756670`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `a5384ef0ef` and `2934756670` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 2.980× → 2.981× | 0.0% | 1/30 | 3.341× → 3.341× | 0.0% | 1/30 |
| Frozen holdout | 3.484× → 3.506× | -0.7% | 1/9 | 3.433× → 3.441× | -0.2% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Merge Sort, small | 7.491× → 7.307× | +2.5% | 7.432× → 7.364× | +0.9% |
| Radix Sort, large | 6.836× → 6.874× | -0.5% | 7.117× → 7.116× | 0.0% |
| Radix Sort, small | 6.727× → 6.680× | +0.7% | 6.967× → 6.904× | +0.9% |
| Merge Sort, stock | 6.691× → 6.623× | +1.0% | 6.695× → 6.544× | +2.3% |
| Radix Sort, stock | 6.428× → 6.427× | 0.0% | 6.877× → 6.838× | +0.6% |
| Merge Sort, large | 6.397× → 6.266× | +2.1% | 6.349× → 6.290× | +0.9% |
| Needleman–Wunsch, small | 5.382× → 5.385× | 0.0% | 6.984× → 6.912× | +1.0% |
| Needleman–Wunsch, large | 5.213× → 5.238× | -0.5% | 5.539× → 5.490× | +0.9% |
| Needleman–Wunsch, stock | 4.846× → 4.867× | -0.4% | 5.404× → 5.465× | -1.1% |
| MD Grid, small | 4.693× → 4.813× | -2.5% | 4.454× → 4.437× | +0.4% |
| MD Grid, stock | 3.759× → 3.795× | -0.9% | 3.752× → 3.767× | -0.4% |
| SpMV ELLPACK, large | 3.429× → 3.435× | -0.2% | 4.130× → 4.315× | -4.3% |
| MD Grid, large | 3.283× → 3.263× | +0.6% | 3.314× → 3.297× | +0.5% |
| SpMV ELLPACK, stock | 3.294× → 3.095× | +6.4% | 3.652× → 3.560× | +2.6% |
| MD KNN, small | 2.927× → 2.993× | -2.2% | 2.823× → 2.846× | -0.8% |
| Stencil 2D, stock | 2.827× → 2.878× | -1.8% | 3.570× → 3.500× | +2.0% |
| MD KNN, large | 2.707× → 2.729× | -0.8% | 2.703× → 2.692× | +0.4% |
| SpMV ELLPACK, small | 2.713× → 2.670× | +1.6% | 3.167× → 3.185× | -0.6% |
| SpMV CRS, stock | 2.387× → 2.336× | +2.2% | 2.669× → 2.779× | -4.0% |
| MD KNN, stock | 2.357× → 2.325× | +1.4% | 2.678× → 2.643× | +1.3% |
| Stencil 2D, large | 2.039× → 2.053× | -0.7% | 2.453× → 2.473× | -0.8% |
| SpMV CRS, small | 1.891× → 1.923× | -1.7% | 2.099× → 2.159× | -2.8% |
| Stencil 3D, large | 1.861× → 1.856× | +0.2% | 1.863× → 1.866× | -0.2% |
| Backprop, small | 1.658× → 1.659× | -0.1% | 1.653× → 1.656× | -0.2% |
| Backprop, stock | 1.651× → 1.650× | +0.1% | 1.664× → 1.662× | +0.1% |
| Backprop, large | 1.642× → 1.648× | -0.3% | 1.638× → 1.639× | -0.1% |
| SpMV CRS, large | 1.577× → 1.617× | -2.5% | 2.366× → 2.366× | 0.0% |
| Stencil 2D, small | 1.113× → 1.132× | -1.6% | 3.115× → 3.085× | +1.0% |
| Stencil 3D, small | 1.070× → 1.086× | -1.5% | 1.473× → 1.487× | -0.9% |
| Stencil 3D, stock | 0.960× → 0.972× ✓ | -1.2% | 0.952× → 0.950× ✓ | +0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.410× → 9.385× | +0.3% | 9.384× → 9.341× | +0.5% |
| Viterbi | 8.264× → 8.255× | +0.1% | 8.380× → 8.432× | -0.6% |
| AES | 7.643× → 7.642× | 0.0% | 8.022× → 7.995× | +0.3% |
| FFT Transpose | 6.454× → 6.513× | -0.9% | 6.378× → 6.254× | +2.0% |
| BFS Queue | 3.627× → 3.645× | -0.5% | 3.516× → 3.557× | -1.2% |
| BFS Bulk | 2.983× → 3.092× | -3.5% | 2.702× → 2.738× | -1.3% |
| GEMM Blocked | 3.004× → 3.002× | +0.1% | 2.848× → 2.857× | -0.3% |
| KMP | 2.218× → 2.241× | -1.0% | 2.252× → 2.274× | -1.0% |
| GEMM Cubic | 0.273× → 0.274× ✓ | -0.3% | 0.270× → 0.271× ✓ | -0.3% |

## Compiler evidence

The compiler reuses a successful checked read when the source and indices are unchanged along the reached path. Stock Merge Sort removes 22,528 duplicate scratch reads and bounds checks per invocation. Its native root shrinks from 4,292 to 4,180 code bytes. The stack frame remains 304 bytes.

All three Merge Sort sizes improve on both point estimates. Matched 95% confidence intervals support the large complete-call gain and the stock entry gain. Only Merge Sort changes in the optimization set. AES is the only changed holdout, with a 0.0% complete-call point gain and 0.3% entry point gain.

All 39 cases passed original and decoded qualification. The 358 focused tests, 78 checked-read probes, and 48 Merge Sort allocation and recovery probes passed. Every changed pair was measured at equal linked entry addresses. The optimization selection was frozen before holdout timing.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
