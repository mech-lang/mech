# MachSuite timings for Mech `af59fba300`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `a0fc1a7245` and `af59fba300` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 2.087× → 2.081× | +0.3% | 1/30 | 2.304× → 2.313× | -0.4% | 1/30 |
| Frozen holdout | 3.548× → 3.524× | +0.7% | 1/9 | 3.518× → 3.502× | +0.4% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 4.071× → 4.059× | +0.3% | 3.938× → 4.020× | -2.0% |
| SpMV ELLPACK, stock | 3.252× → 3.417× | -4.8% | 3.333× → 3.424× | -2.6% |
| SpMV ELLPACK, large | 3.395× → 3.302× | +2.8% | 4.210× → 4.259× | -1.2% |
| MD Grid, stock | 3.150× → 3.145× | +0.2% | 3.034× → 3.025× | +0.3% |
| MD KNN, small | 3.051× → 3.043× | +0.2% | 2.864× → 2.856× | +0.3% |
| Stencil 2D, stock | 2.880× → 2.855× | +0.9% | 3.629× → 3.595× | +1.0% |
| MD Grid, large | 2.714× → 2.731× | -0.6% | 2.719× → 2.727× | -0.3% |
| SpMV ELLPACK, small | 2.629× → 2.672× | -1.6% | 2.914× → 3.087× | -5.6% |
| MD KNN, large | 2.701× → 2.671× | +1.1% | 2.652× → 2.667× | -0.6% |
| Needleman–Wunsch, small | 2.606× → 2.623× | -0.6% | 3.424× → 3.428× | -0.1% |
| SpMV CRS, stock | 2.417× → 2.350× | +2.8% | 2.626× → 2.539× | +3.4% |
| Radix Sort, small | 2.340× → 2.335× | +0.2% | 2.319× → 2.298× | +0.9% |
| MD KNN, stock | 2.303× → 2.301× | +0.1% | 2.662× → 2.642× | +0.8% |
| Radix Sort, large | 2.166× → 2.171× | -0.2% | 2.179× → 2.173× | +0.3% |
| Stencil 2D, large | 2.000× → 2.002× | -0.1% | 2.416× → 2.412× | +0.2% |
| Radix Sort, stock | 1.986× → 1.986× | 0.0% | 2.065× → 2.086× | -1.0% |
| Merge Sort, small | 1.985× → 1.982× | +0.2% | 1.898× → 1.919× | -1.1% |
| Needleman–Wunsch, large | 1.894× → 1.911× | -0.8% | 2.000× → 2.008× | -0.4% |
| Needleman–Wunsch, stock | 1.885× → 1.887× | -0.1% | 2.149× → 2.165× | -0.8% |
| SpMV CRS, small | 1.879× → 1.848× | +1.7% | 1.964× → 2.000× | -1.8% |
| Stencil 3D, large | 1.839× → 1.842× | -0.2% | 1.850× → 1.855× | -0.2% |
| Backprop, small | 1.656× → 1.664× | -0.5% | 1.656× → 1.661× | -0.3% |
| Backprop, stock | 1.715× → 1.651× | +3.9% | 1.647× → 1.647× | -0.1% |
| Backprop, large | 1.640× → 1.644× | -0.2% | 1.641× → 1.646× | -0.3% |
| SpMV CRS, large | 1.660× → 1.617× | +2.7% | 2.425× → 2.329× | +4.1% |
| Merge Sort, stock | 1.601× → 1.612× | -0.7% | 1.580× → 1.602× | -1.3% |
| Merge Sort, large | 1.507× → 1.506× | +0.1% | 1.501× → 1.502× | 0.0% |
| Stencil 2D, small | 1.130× → 1.139× | -0.8% | 2.974× → 3.136× | -5.2% |
| Stencil 3D, small | 1.101× → 1.062× | +3.6% | 1.567× → 1.513× | +3.6% |
| Stencil 3D, stock | 0.973× → 0.966× ✓ | +0.7% | 0.955× → 0.957× ✓ | -0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.295× → 9.411× | -1.2% | 9.194× → 9.219× | -0.3% |
| Viterbi | 8.725× → 8.692× | +0.4% | 8.605× → 8.627× | -0.2% |
| AES | 8.500× → 8.277× | +2.7% | 10.222× → 10.037× | +1.8% |
| FFT Transpose | 6.547× → 6.495× | +0.8% | 6.326× → 6.365× | -0.6% |
| BFS Queue | 3.765× → 3.667× | +2.7% | 3.664× → 3.552× | +3.2% |
| BFS Bulk | 2.992× → 2.957× | +1.2% | 2.702× → 2.742× | -1.5% |
| GEMM Blocked | 2.932× → 2.936× | -0.2% | 2.772× → 2.775× | -0.1% |
| KMP | 2.213× → 2.205× | +0.4% | 2.211× → 2.164× | +2.2% |
| GEMM Cubic | 0.270× → 0.271× ✓ | -0.3% | 0.266× → 0.267× ✓ | -0.5% |

## Compiler evidence

The compiler now consults the square fold selected for a source loop before emitting a second floating range loop for the same state and cursor. Backprop retains all six ordered square kernels and omits three redundant alternative loops. The stock root shrinks from 75,008 to 74,456 code bytes and its frame from 5,488 to 5,440 bytes.

Stock Backprop improves by 3.9% on complete calls. The stock entry interval includes zero. On large Backprop both bounds support small losses of 0.2% on complete calls and 0.3% at entry. Both small-input changes are inconclusive. These tradeoffs remain explicit while the stock gain is retained.

All 39 original and decoded cases matched audited outputs. The 358 focused tests, 2,432 independent range comparisons, 1,176 square and mixed-state comparisons and 114 Backprop recovery checks passed. The other 27 optimization cases and the nine frozen holdout cases ran byte-identical workers. Selection was frozen before holdout timing.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
