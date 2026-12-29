# MachSuite timings for Mech `ce7d0405d5`

The optimization set has 30 cases across ten kernels and three input sizes. The holdout has nine stock cases. Apple M3, strict Clang 23.1.4 C, and 48 matched blocks per case and timing boundary.

The previous and current ratios use fresh samples of `65b59988d4` and `ce7d0405d5`. Speedup uses the paired previous-to-new runtime ratio minus one. A check marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Complete call parity | Compiled entry Mech/C | Speedup | Entry parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 3.471× → 3.358× | +3.4% | 1/30 | 3.847× → 3.759× | +2.3% | 1/30 |
| Frozen holdout | 4.202× → 4.162× | +1.0% | 1/9 | 4.226× → 4.220× | +0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Radix Sort, large | 12.657× → 12.681× | -0.2% | 12.717× → 12.719× | -0.0% |
| Radix Sort, small | 12.227× → 12.195× | +0.3% | 12.615× → 12.560× | +0.4% |
| Radix Sort, stock | 12.068× → 11.961× | +0.9% | 12.544× → 12.381× | +1.3% |
| Merge Sort, small | 7.685× → 7.725× | -0.5% | 7.633× → 7.606× | +0.4% |
| Merge Sort, stock | 6.780× → 6.785× | -0.1% | 6.822× → 6.750× | +1.1% |
| Merge Sort, large | 6.793× → 6.728× | +1.0% | 6.742× → 6.699× | +0.6% |
| Needleman–Wunsch, large | 6.533× → 6.490× | +0.7% | 6.904× → 6.920× | -0.2% |
| Needleman–Wunsch, small | 6.222× → 6.168× | +0.9% | 8.274× → 8.375× | -1.2% |
| Needleman–Wunsch, stock | 5.939× → 5.996× | -1.0% | 6.948× → 6.940× | +0.1% |
| MD Grid, small | 4.846× → 4.641× | +4.4% | 4.518× → 4.573× | -1.2% |
| MD Grid, stock | 3.879× → 3.735× | +3.9% | 3.822× → 3.774× | +1.3% |
| MD KNN, small | 3.842× → 3.632× | +5.8% | 3.865× → 3.556× | +8.7% |
| SpMV ELLPACK, stock | 3.790× → 3.347× | +13.3% | 4.058× → 3.247× | +25.0% |
| MD Grid, large | 3.344× → 3.294× | +1.5% | 3.307× → 3.301× | +0.2% |
| SpMV ELLPACK, large | 3.850× → 3.289× | +17.1% | 4.262× → 4.232× | +0.7% |
| MD KNN, large | 3.299× → 3.116× | +5.9% | 3.455× → 3.156× | +9.5% |
| Stencil 2D, stock | 2.792× → 2.817× | -0.9% | 3.492× → 3.517× | -0.7% |
| MD KNN, stock | 3.044× → 2.804× | +8.6% | 3.324× → 3.048× | +9.0% |
| SpMV ELLPACK, small | 2.972× → 2.586× | +14.9% | 3.502× → 3.073× | +14.0% |
| SpMV CRS, stock | 2.483× → 2.352× | +5.6% | 2.590× → 2.590× | +0.0% |
| Backprop, large | 2.092× → 2.077× | +0.7% | 2.059× → 2.048× | +0.6% |
| Backprop, stock | 2.063× → 2.052× | +0.5% | 2.065× → 2.039× | +1.2% |
| Stencil 2D, large | 2.033× → 2.037× | -0.2% | 2.460× → 2.462× | -0.1% |
| Backprop, small | 2.041× → 2.002× | +1.9% | 2.061× → 2.051× | +0.5% |
| SpMV CRS, small | 1.953× → 1.872× | +4.3% | 1.983× → 2.019× | -1.8% |
| Stencil 3D, large | 1.833× → 1.850× | -0.9% | 1.867× → 1.869× | -0.1% |
| SpMV CRS, large | 1.859× → 1.636× | +13.6% | 2.433× → 2.426× | +0.3% |
| Stencil 2D, small | 1.167× → 1.157× | +0.8% | 3.167× → 3.112× | +1.8% |
| Stencil 3D, small | 1.040× → 1.032× | +0.8% | 1.583× → 1.528× | +3.6% |
| Stencil 3D, stock | 0.974× → 0.963× ✓ | +1.2% | 0.946× → 0.953× ✓ | -0.7% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.401× → 9.379× | +0.2% | 9.151× → 9.119× | +0.3% |
| AES | 9.631× → 9.345× | +3.1% | 10.184× → 10.292× | -1.0% |
| Viterbi | 9.094× → 8.877× | +2.4% | 8.991× → 8.885× | +1.2% |
| FFT Transpose | 6.874× → 7.010× | -1.9% | 6.812× → 6.855× | -0.6% |
| BFS Queue | 6.181× → 6.124× | +0.9% | 6.262× → 6.389× | -2.0% |
| BFS Bulk | 5.767× → 5.690× | +1.4% | 6.089× → 6.129× | -0.7% |
| GEMM Blocked | 2.953× → 2.894× | +2.0% | 2.828× → 2.789× | +1.4% |
| KMP | 2.495× → 2.486× | +0.4% | 2.566× → 2.514× | +2.1% |
| GEMM Cubic | 0.275× → 0.274× ✓ | +0.3% | 0.272× → 0.271× ✓ | +0.5% |

Stock Stencil 3D qualifies at both timing boundaries, with upper bounds of 0.993× complete call and 0.966× compiled entry. The revision emits the same Stencil 3D executable as its comparator, which also qualifies in this measurement.

The stock SpMV CRS point estimate improves on complete calls. Its matched speedup interval runs from −1.7% to +11.9%. The linked entry addresses are equal for each boundary. The emitted dot removes two operand moves per term and retains the accumulator spill. Needleman–Wunsch emits the same executable as its comparator at all three sizes.

All 39 cases pass the reference checks at both timing boundaries in source and decoded forms. The nine holdouts ran after the optimization selection was frozen.

[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
