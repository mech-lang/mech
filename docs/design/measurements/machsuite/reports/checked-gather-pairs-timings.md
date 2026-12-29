# MachSuite timings for Mech `5463751d11`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `9e412bf69c` and `5463751d11` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.216× → 1.222× | -0.5% | 7/30 | 1.265× → 1.270× | -0.4% | 6/30 |
| Frozen holdout | 3.311× → 3.290× | +0.6% | 1/9 | 3.308× → 3.321× | -0.4% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, large | 1.839× → 2.106× | -12.7% | 1.262× → 1.427× | -11.5% |
| Stencil 2D, stock | 1.937× → 1.943× | -0.3% | 2.406× → 2.398× | +0.4% |
| SpMV ELLPACK, stock | 1.641× → 1.863× | -11.9% | 1.814× → 1.706× | +6.3% |
| SpMV CRS, small | 1.645× → 1.725× | -4.7% | 1.592× → 1.537× | +3.6% |
| MD Grid, small | 1.677× → 1.705× | -1.7% | 2.045× → 1.887× | +8.4% |
| SpMV CRS, stock | 1.728× → 1.696× | +1.9% | 1.260× → 1.241× | +1.6% |
| SpMV ELLPACK, small | 1.672× → 1.657× | +0.9% | 1.552× → 1.689× | -8.2% |
| MD KNN, small | 1.579× → 1.579× | 0.0% | 1.360× → 1.328× | +2.4% |
| Needleman–Wunsch, small | 1.546× → 1.551× | -0.3% | 1.774× → 1.761× | +0.7% |
| Radix Sort, small | 1.474× → 1.484× | -0.7% | 1.472× → 1.454× | +1.3% |
| MD Grid, large | 1.308× → 1.347× | -2.9% | 1.354× → 1.386× | -2.3% |
| Stencil 3D, large | 1.310× → 1.313× | -0.2% | 1.301× → 1.301× | 0.0% |
| Stencil 2D, large | 1.311× → 1.304× | +0.5% | 1.536× → 1.558× | -1.4% |
| Radix Sort, large | 1.305× → 1.290× | +1.2% | 1.323× → 1.333× | -0.8% |
| MD Grid, stock | 1.316× → 1.276× | +3.1% | 1.273× → 1.358× | -6.2% |
| Radix Sort, stock | 1.193× → 1.189× | +0.3% | 1.207× → 1.214× | -0.6% |
| Backprop, large | 1.328× → 1.189× | +11.7% | 1.043× → 1.045× | -0.1% |
| Merge Sort, small | 1.171× → 1.156× | +1.3% | 1.075× → 1.060× | +1.4% |
| SpMV CRS, large | 1.132× → 1.127× | +0.4% | 1.451× → 1.597× | -9.1% |
| Backprop, small | 1.094× → 1.090× | +0.4% | 1.318× → 1.311× | +0.5% |
| MD KNN, stock | 1.051× → 1.066× | -1.4% | 1.049× → 1.058× | -0.8% |
| Backprop, stock | 1.047× → 1.046× | +0.1% | 1.052× → 1.049× | +0.3% |
| Stencil 2D, small | 1.019× → 1.019× | 0.0% | 2.212× → 2.107× | +5.0% |
| MD KNN, large | 0.910× → 0.925× ✓ | -1.6% | 0.889× → 0.893× ✓ | -0.4% |
| Stencil 3D, small | 0.885× → 0.862× ✓ | +2.7% | 1.190× → 1.189× | 0.0% |
| Merge Sort, stock | 0.843× → 0.844× ✓ | -0.1% | 0.813× → 0.808× ✓ | +0.7% |
| Needleman–Wunsch, stock | 0.792× → 0.800× ✓ | -0.9% | 0.877× → 0.886× ✓ | -1.0% |
| Merge Sort, large | 0.776× → 0.775× ✓ | +0.1% | 0.772× → 0.768× ✓ | +0.5% |
| Stencil 3D, stock | 0.732× → 0.720× ✓ | +1.8% | 0.681× → 0.689× ✓ | -1.2% |
| Needleman–Wunsch, large | 0.684× → 0.681× ✓ | +0.5% | 0.811× → 0.800× ✓ | +1.4% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 12.944× → 12.364× | +4.7% | 15.500× → 15.555× | -0.4% |
| FFT | 9.270× → 9.221× | +0.5% | 9.174× → 9.277× | -1.1% |
| Viterbi | 8.301× → 8.296× | +0.1% | 8.403× → 8.328× | +0.9% |
| FFT Transpose | 6.431× → 6.395× | +0.6% | 6.342× → 6.368× | -0.4% |
| BFS Queue | 2.828× → 2.884× | -1.9% | 2.704× → 2.689× | +0.5% |
| GEMM Blocked | 2.443× → 2.445× | -0.1% | 2.290× → 2.290× | 0.0% |
| BFS Bulk | 2.371× → 2.366× | +0.2% | 2.175× → 2.227× | -2.4% |
| KMP | 1.679× → 1.661× | +1.1% | 1.727× → 1.726× | 0.0% |
| GEMM Cubic | 0.271× → 0.270× ✓ | +0.7% | 0.269× → 0.271× ✓ | -0.9% |

## Compiler evidence

The compiler now checks fixed sparse rows two indices at a time and starts each pair of indexed loads after its own check. One register holds the fixed bounds limit across rows. The same packed weights, ordered sums, padding proof and checked recovery still apply.

Stock SpMV ELLPACK entry improved from 1.814× to 1.706× C (+6.3%, paired 95% interval +0.5% to +13.8%). Stock and large complete calls lost 11.9% and 12.7%. Large entry lost 11.5%. The small outcomes were inconclusive. The first alternate placement estimated +6.7% for stock entry with a lower bound of exactly zero. The other placement was inconclusive. Stock complete-call comparisons and both large boundaries changed direction across addresses.

The change was retained for the stock entry gain and the losses remain open. Only the three ELLPACK executables changed. Selection used the 30 optimization cases and placement diagnostics before holdout qualification. All 628 focused tests, 38,976 direct comparisons and 654 linked recovery checks passed.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Sparse row instructions and placement diagnostics

The fixed loop loads two weights packs together and checks each pair of indices immediately before gathering its values. One register holds the bound across all rows. The first pair can issue its value loads before the second pair finishes its bounds check. The order of the floating-point additions, the zero-padding check, and the private failure recovery follow the prior compiler.

| Size | Reached row instructions | Branches | Indirect reads |
| --- | ---: | ---: | ---: |
| Small | 13,422 → 13,404 | 1,499 → 1,764 | 1,096 |
| Stock | 28,147 → 28,072 | 3,038 → 3,607 | 2,426 |
| Large | 56,310 → 56,160 | 6,077 → 7,215 | 4,852 |

The counts use the actual emitted row branches and fixture values. Root and numerical function addresses match inside each pair. The two additional fixed offsets provide separate placement diagnostics. Each uses all 48 preselected blocks, with every output verified and all six execution orders equally represented.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: | ---: |
| Small | Complete call | +0.9% (-5.8% to +9.5%) | -5.7% (-10.7% to +3.6%) | +8.5% (-6.5% to +16.2%) |
| Small | Compiled entry | -8.2% (-11.8% to +1.1%) | -3.5% (-10.3% to +14.4%) | -13.3% (-18.0% to -1.8%) |
| Stock | Complete call | -11.9% (-18.2% to -5.1%) | +2.6% (-2.9% to +6.6%) | +36.2% (+17.9% to +54.5%) |
| Stock | Compiled entry | +6.3% (+0.5% to +13.8%) | +6.7% (+0.0% to +16.8%) | -1.8% (-14.9% to +6.6%) |
| Large | Complete call | -12.7% (-23.6% to -1.4%) | +45.2% (+16.9% to +60.9%) | -10.6% (-18.0% to -1.2%) |
| Large | Compiled entry | -11.5% (-21.8% to -5.2%) | +23.2% (-2.6% to +33.3%) | -27.7% (-36.3% to -9.7%) |
