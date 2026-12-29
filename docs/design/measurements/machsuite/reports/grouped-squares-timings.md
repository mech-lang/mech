# MachSuite timings for Mech `fed1754445`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `af59fba300` and `fed1754445` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 2.080× → 2.078× | +0.1% | 1/30 | 2.304× → 2.306× | -0.1% | 1/30 |
| Frozen holdout | 3.570× → 3.552× | +0.5% | 1/9 | 3.530× → 3.551× | -0.6% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 4.019× → 4.100× | -2.0% | 4.034× → 3.983× | +1.3% |
| SpMV ELLPACK, large | 3.262× → 3.353× | -2.7% | 3.965× → 4.219× | -6.0% |
| SpMV ELLPACK, stock | 3.372× → 3.173× | +6.3% | 3.295× → 3.448× | -4.4% |
| MD Grid, stock | 3.106× → 3.084× | +0.7% | 2.992× → 3.063× | -2.3% |
| MD KNN, small | 2.972× → 2.972× | 0.0% | 2.862× → 2.877× | -0.5% |
| Stencil 2D, stock | 2.838× → 2.857× | -0.7% | 3.526× → 3.602× | -2.1% |
| MD Grid, large | 2.740× → 2.738× | +0.1% | 2.728× → 2.723× | +0.2% |
| MD KNN, large | 2.662× → 2.733× | -2.6% | 2.654× → 2.608× | +1.8% |
| SpMV ELLPACK, small | 2.672× → 2.701× | -1.1% | 3.234× → 3.163× | +2.3% |
| Needleman–Wunsch, small | 2.583× → 2.611× | -1.1% | 3.428× → 3.440× | -0.4% |
| MD KNN, stock | 2.358× → 2.371× | -0.5% | 2.606× → 2.623× | -0.7% |
| Radix Sort, small | 2.317× → 2.319× | -0.1% | 2.263× → 2.260× | +0.1% |
| SpMV CRS, stock | 2.331× → 2.315× | +0.7% | 2.739× → 2.619× | +4.6% |
| Radix Sort, large | 2.166× → 2.169× | -0.2% | 2.195× → 2.199× | -0.2% |
| Stencil 2D, large | 1.993× → 1.995× | -0.1% | 2.453× → 2.442× | +0.4% |
| Merge Sort, small | 1.976× → 1.970× | +0.3% | 1.904× → 1.892× | +0.6% |
| Radix Sort, stock | 2.003× → 1.964× | +1.9% | 2.063× → 2.066× | -0.2% |
| Needleman–Wunsch, large | 1.916× → 1.949× | -1.7% | 2.035× → 2.018× | +0.9% |
| SpMV CRS, small | 1.984× → 1.906× | +4.1% | 2.037× → 1.963× | +3.8% |
| Needleman–Wunsch, stock | 1.871× → 1.892× | -1.1% | 2.115× → 2.115× | 0.0% |
| Stencil 3D, large | 1.806× → 1.813× | -0.4% | 1.842× → 1.842× | 0.0% |
| Merge Sort, stock | 1.622× → 1.653× | -1.9% | 1.597× → 1.598× | -0.1% |
| Backprop, small | 1.665× → 1.651× | +0.8% | 1.659× → 1.647× | +0.7% |
| Backprop, stock | 1.654× → 1.639× | +0.9% | 1.654× → 1.641× | +0.8% |
| Backprop, large | 1.644× → 1.632× | +0.8% | 1.647× → 1.630× | +1.0% |
| SpMV CRS, large | 1.647× → 1.603× | +2.7% | 2.394× → 2.443× | -2.0% |
| Merge Sort, large | 1.507× → 1.506× | 0.0% | 1.556× → 1.557× | 0.0% |
| Stencil 2D, small | 1.173× → 1.154× | +1.6% | 2.820× → 2.769× | +1.8% |
| Stencil 3D, small | 1.037× → 1.044× | -0.7% | 1.462× → 1.526× | -4.2% |
| Stencil 3D, stock | 0.958× → 0.970× ✓ | -1.2% | 0.953× → 0.955× ✓ | -0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.233× → 9.271× | -0.4% | 9.203× → 9.189× | +0.2% |
| AES | 8.910× → 8.740× | +2.0% | 10.302× → 10.454× | -1.5% |
| Viterbi | 8.590× → 8.603× | -0.1% | 8.549× → 8.597× | -0.6% |
| FFT Transpose | 6.956× → 6.888× | +1.0% | 6.617× → 6.641× | -0.4% |
| BFS Queue | 3.527× → 3.563× | -1.0% | 3.632× → 3.660× | -0.8% |
| BFS Bulk | 3.035× → 2.983× | +1.8% | 2.655× → 2.728× | -2.7% |
| GEMM Blocked | 2.987× → 2.937× | +1.7% | 2.804× → 2.840× | -1.3% |
| KMP | 2.244× → 2.241× | +0.2% | 2.247× → 2.197× | +2.3% |
| GEMM Cubic | 0.267× → 0.268× ✓ | -0.3% | 0.261× → 0.263× ✓ | -0.5% |

## Compiler evidence

The existing contiguous dot schedule now handles a single square stream and a supplied accumulator. Eight ordered terms share a loop branch. Each pair loads the same operand once, multiplies both lanes and adds them in the original scalar order. The helper grows from 116 to 232 bytes. Across six norms per training example, loop iterations fall from 2,625 to 657. All three root functions have identical machine bytes before relocation. Both the root and helper addresses match in every changed worker.

Backprop gained on all three complete calls and on stock and large entries with positive 95% speedup intervals. The small entry point estimate improved and its interval includes zero. The other 27 optimization cases and all nine holdouts used byte-identical workers. Selection preceded holdout timing.

All 39 original and decoded cases matched their audited outputs. The 358 focused tests, 3,840 comparisons covering all remainders, signed zero, nonfinite data, partial starts and rejected spans, and 114 linked recovery comparisons passed.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
