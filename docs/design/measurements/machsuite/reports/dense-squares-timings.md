# MachSuite timings for Mech `f0f31cff3e`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `42c472b642` and `f0f31cff3e` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.218× → 1.206× | +1.0% | 7/30 | 1.278× → 1.270× | +0.6% | 6/30 |
| Frozen holdout | 3.101× → 3.089× | +0.4% | 1/9 | 3.116× → 3.113× | +0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.545× → 2.718× | -6.4% | 2.380× → 2.398× | -0.8% |
| Stencil 2D, stock | 1.840× → 1.870× | -1.6% | 2.462× → 2.403× | +2.4% |
| SpMV CRS, stock | 1.714× → 1.763× | -2.8% | 1.211× → 1.231× | -1.6% |
| MD Grid, small | 1.770× → 1.678× | +5.5% | 1.898× → 1.775× | +7.0% |
| SpMV ELLPACK, small | 1.611× → 1.570× | +2.6% | 1.476× → 1.558× | -5.3% |
| MD KNN, small | 1.500× → 1.535× | -2.3% | 1.258× → 1.318× | -4.6% |
| SpMV CRS, small | 1.515× → 1.531× | -1.0% | 1.518× → 1.574× | -3.6% |
| Needleman–Wunsch, small | 1.519× → 1.500× | +1.3% | 1.701× → 1.691× | +0.5% |
| Radix Sort, small | 1.483× → 1.476× | +0.5% | 1.442× → 1.443× | -0.1% |
| MD Grid, stock | 1.314× → 1.383× | -5.0% | 1.277× → 1.322× | -3.5% |
| MD Grid, large | 1.360× → 1.367× | -0.5% | 1.362× → 1.328× | +2.6% |
| SpMV ELLPACK, large | 1.306× → 1.317× | -0.8% | 1.452× → 1.530× | -5.1% |
| Stencil 2D, large | 1.292× → 1.316× | -1.8% | 1.510× → 1.524× | -1.0% |
| Stencil 3D, large | 1.306× → 1.299× | +0.5% | 1.326× → 1.294× | +2.4% |
| Radix Sort, large | 1.308× → 1.297× | +0.8% | 1.328× → 1.334× | -0.4% |
| Radix Sort, stock | 1.170× → 1.166× | +0.4% | 1.211× → 1.212× | -0.1% |
| SpMV CRS, large | 1.113× → 1.143× | -2.6% | 1.342× → 1.431× | -6.2% |
| Merge Sort, small | 1.182× → 1.125× | +5.0% | 1.099× → 1.108× | -0.8% |
| Backprop, small | 1.223× → 1.095× | +11.7% | 1.220× → 1.096× | +11.3% |
| Backprop, stock | 1.202× → 1.069× | +12.4% | 1.200× → 1.068× | +12.3% |
| Backprop, large | 1.191× → 1.063× | +12.0% | 1.192× → 1.064× | +12.0% |
| Stencil 2D, small | 1.056× → 1.037× | +1.8% | 2.380× → 2.433× | -2.2% |
| MD KNN, stock | 1.038× → 1.029× | +0.9% | 1.064× → 1.076× | -1.1% |
| MD KNN, large | 0.910× → 0.930× ✓ | -2.2% | 0.886× → 0.882× ✓ | +0.4% |
| Stencil 3D, small | 0.869× → 0.862× ✓ | +0.9% | 1.169× → 1.117× | +4.6% |
| Merge Sort, stock | 0.834× → 0.814× ✓ | +2.4% | 0.817× → 0.811× ✓ | +0.7% |
| Needleman–Wunsch, stock | 0.782× → 0.793× ✓ | -1.3% | 0.877× → 0.873× ✓ | +0.5% |
| Merge Sort, large | 0.776× → 0.777× ✓ | 0.0% | 0.769× → 0.770× ✓ | -0.1% |
| Stencil 3D, stock | 0.750× → 0.742× ✓ | +1.1% | 0.692× → 0.683× ✓ | +1.2% |
| Needleman–Wunsch, large | 0.690× → 0.686× ✓ | +0.5% | 0.799× → 0.800× ✓ | 0.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.273× → 9.185× | +1.0% | 9.308× → 9.281× | +0.3% |
| Viterbi | 8.356× → 8.336× | +0.2% | 8.309× → 8.317× | -0.1% |
| AES | 6.937× → 6.981× | -0.6% | 8.933× → 9.088× | -1.7% |
| FFT Transpose | 6.437× → 6.373× | +1.0% | 6.311× → 6.223× | +1.4% |
| BFS Queue | 2.991× → 2.968× | +0.8% | 2.638× → 2.716× | -2.9% |
| GEMM Blocked | 2.411× → 2.428× | -0.7% | 2.305× → 2.302× | +0.2% |
| BFS Bulk | 2.385× → 2.355× | +1.3% | 2.229× → 2.165× | +2.9% |
| KMP | 1.659× → 1.654× | +0.2% | 1.765× → 1.750× | +0.8% |
| GEMM Cubic | 0.269× → 0.268× ✓ | +0.4% | 0.266× → 0.265× ✓ | +0.1% |

## Compiler evidence

The compiler now carries the ordered sum of squares while it writes a complete dense F64 matrix. The later fold can consume the sum only for the same immutable value, full extent, first cursor and positive zero seed. It checks the descriptor and span as before. All other states use the original checked reduction. The compiler still writes every cell for normalization, including odd tails. The programs, input fixtures, allocation policy, timing boundaries, arithmetic order and C build stayed fixed.

An untimed native call trace found six separate scans per training example on the parent and five on the candidate. The vanished scan read 4,096 F64 cells. That avoided 167,936 small, 667,648 stock and 1,335,296 large reads per call. No change to heap capacity is claimed. The sampled share in the separate ordered reduction fell from 36.1–40.6% to 5.9–6.9% across two sampling periods and three sizes. Some arithmetic moved into the producer. Its cost remains in the measured program.

Backprop complete calls improved by 11.7%, 12.4% and 12.0% from small through large. Entry gains were 11.3%, 12.3% and 12.0%. All six paired intervals exclude zero. No size reached C parity. We retained the change on those six results and froze selection before measuring the holdouts. The other 27 optimization cases and all nine holdouts produced identical executables, so their observed changes measure variation.

All 627 focused release tests passed. Linked original and decoded checks compared 8,460 direct outcomes covering changed shapes, partial folds, seed and cursor variations, exceptional floats, invalid descriptors and recovery. All six program forms and sizes matched the parent with automatic and bounded storage, including failure origin and retry. We verified 2,880 optimization and 864 holdout timing blocks against the scheduled execution orders, hashes and medians. The affected Mech pairs used matching entry addresses. Confidence intervals are per comparison.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
