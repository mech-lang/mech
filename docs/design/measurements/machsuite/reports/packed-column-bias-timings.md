# MachSuite timings for Mech `40630f7eed`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `1af4d5922d` and `40630f7eed` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.143× → 1.140× | +0.3% | 10/30 | 1.210× → 1.209× | +0.1% | 10/30 |
| Frozen holdout | 3.180× → 3.181× | 0.0% | 1/9 | 3.124× → 3.147× | -0.7% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.957× → 3.016× | -1.9% | 3.010× → 2.908× | +3.5% |
| Stencil 2D, stock | 2.019× → 2.088× | -3.3% | 2.386× → 2.386× | 0.0% |
| MD Grid, small | 1.741× → 1.790× | -2.7% | 1.357× → 1.309× | +3.6% |
| SpMV CRS, stock | 1.694× → 1.630× | +4.0% | 1.618× → 1.667× | -3.0% |
| SpMV ELLPACK, small | 1.615× → 1.629× | -0.9% | 1.873× → 1.837× | +2.0% |
| SpMV CRS, small | 1.577× → 1.593× | -1.0% | 1.518× → 1.482× | +2.5% |
| MD KNN, small | 1.552× → 1.537× | +1.0% | 1.254× → 1.300× | -3.6% |
| Radix Sort, small | 1.507× → 1.514× | -0.5% | 1.465× → 1.470× | -0.4% |
| Needleman–Wunsch, small | 1.263× → 1.349× | -6.4% | 1.396× → 1.433× | -2.6% |
| MD Grid, stock | 1.192× → 1.301× | -8.4% | 1.189× → 1.183× | +0.6% |
| Stencil 2D, large | 1.291× → 1.299× | -0.7% | 1.527× → 1.513× | +1.0% |
| Radix Sort, large | 1.313× → 1.294× | +1.4% | 1.319× → 1.322× | -0.3% |
| SpMV ELLPACK, large | 1.225× → 1.291× | -5.1% | 1.907× → 1.925× | -0.9% |
| Stencil 3D, large | 1.256× → 1.250× | +0.5% | 1.224× → 1.233× | -0.7% |
| Radix Sort, stock | 1.205× → 1.195× | +0.9% | 1.211× → 1.217× | -0.5% |
| SpMV CRS, large | 1.268× → 1.161× | +9.2% | 1.437× → 1.514× | -5.1% |
| Merge Sort, small | 1.158× → 1.139× | +1.6% | 1.098× → 1.113× | -1.4% |
| MD Grid, large | 1.095× → 1.029× | +6.4% | 1.080× → 1.079× | 0.0% |
| Backprop, small | 1.020× → 0.996× | +2.4% | 1.008× → 0.989× ✓ | +1.9% |
| Backprop, large | 0.992× → 0.975× ✓ | +1.7% | 0.991× → 0.975× ✓ | +1.7% |
| Backprop, stock | 0.991× → 0.974× ✓ | +1.8% | 0.990× → 0.977× ✓ | +1.4% |
| Stencil 2D, small | 1.009× → 0.933× | +8.1% | 2.221× → 2.195× | +1.2% |
| Stencil 3D, small | 0.886× → 0.863× ✓ | +2.7% | 1.250× → 1.222× | +2.3% |
| Merge Sort, stock | 0.853× → 0.846× ✓ | +0.8% | 0.830× → 0.824× ✓ | +0.7% |
| MD KNN, large | 0.809× → 0.811× ✓ | -0.2% | 0.758× → 0.758× ✓ | 0.0% |
| MD KNN, stock | 0.807× → 0.800× ✓ | +0.9% | 0.939× → 0.939× ✓ | 0.0% |
| Merge Sort, large | 0.783× → 0.781× ✓ | +0.3% | 0.774× → 0.772× ✓ | +0.2% |
| Stencil 3D, stock | 0.717× → 0.732× ✓ | -2.0% | 0.665× → 0.672× ✓ | -1.0% |
| Needleman–Wunsch, stock | 0.549× → 0.551× ✓ | -0.3% | 0.601× → 0.603× ✓ | -0.4% |
| Needleman–Wunsch, large | 0.444× → 0.446× ✓ | -0.3% | 0.456× → 0.458× ✓ | -0.4% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.352× → 9.176× | +1.9% | 9.055× → 9.127× | -0.8% |
| AES | 8.412× → 8.689× | -3.2% | 9.134× → 9.266× | -1.4% |
| Viterbi | 8.451× → 8.456× | -0.1% | 8.432× → 8.436× | -0.1% |
| FFT Transpose | 7.041× → 7.071× | -0.4% | 6.808× → 6.855× | -0.7% |
| BFS Queue | 2.813× → 2.878× | -2.3% | 2.826× → 2.788× | +1.4% |
| BFS Bulk | 2.433× → 2.397× | +1.5% | 2.266× → 2.266× | 0.0% |
| GEMM Blocked | 2.195× → 2.215× | -0.9% | 2.113× → 2.129× | -0.8% |
| KMP | 1.745× → 1.709× | +2.1% | 1.705× → 1.740× | -2.0% |
| GEMM Cubic | 0.271× → 0.268× ✓ | +1.2% | 0.259× → 0.265× ✓ | -2.2% |

## Compiler evidence

The compiler adds the bias to an ordered dot in SIMD registers before the final paired store. The existing product owns the single output allocation. The unchanged 21-instruction dot loops continue to perform separate multiplies and additions in source order. Caller workspace execution preserves the checked source allocation order. Only the three Backprop Objects changed.

The three inputs omit 5,248, 20,864, and 41,728 intermediate cell stores and the corresponding loads. The entry grows from 65,048 to 67,376 bytes and its frame from 4,240 to 4,304 bytes. Its new outlined leaf occupies 456 bytes. The existing 424-byte leaf remains available.

The comparison holds the entry address constant at the primary placement and at both fixed offsets. The final control holds the busiest unchanged weight-update loop at the same absolute address and verifies all 23 machine words. Each layout contributes equal weight. Its 95% intervals resample all 48 paired blocks within each layout.

All 30 optimization cases qualified in original and decoded form. The packed leaf and 630 other native tests passed, as did the exact allocation-denial comparisons. The qualification, output digests, and matched schedules are retained with every sample.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Backprop across code placements

| Size | Boundary | Primary Mech/C | Primary 95% upper bound | Primary speedup | Weight-update loop matched | All four layouts |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| small | Complete call | 1.020× → 0.996× | 1.008× | +2.4% | +1.3% (+0.7% to +1.6%) | +1.2% (+0.4% to +2.5%) |
| small | Compiled entry | 1.008× → 0.989× | 0.994× | +1.9% | +1.1% (-0.8% to +1.5%) | +2.1% (+1.1% to +2.8%) |
| stock | Complete call | 0.991× → 0.974× | 0.978× | +1.8% | +1.7% (+0.7% to +2.8%) | +1.8% (+1.3% to +2.3%) |
| stock | Compiled entry | 0.990× → 0.977× | 0.981× | +1.4% | +1.4% (+0.8% to +2.9%) | +1.3% (+1.0% to +1.9%) |
| large | Complete call | 0.992× → 0.975× | 0.977× | +1.7% | +1.8% (+1.4% to +2.2%) | +1.7% (+1.5% to +1.9%) |
| large | Compiled entry | 0.991× → 0.975× | 0.978× | +1.7% | +1.6% (+1.1% to +2.0%) | +1.6% (+1.4% to +1.8%) |

Optimization set cases below both upper bounds went from 9 to 9.

Frozen holdout cases below both upper bounds went from 1 to 1.

Holdout workers match byte for byte. Their timing differences measure run-to-run variation.
