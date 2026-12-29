# MachSuite timings for Mech `e6c5107c5c`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `5463751d11` and `e6c5107c5c` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.227× → 1.203× | +2.0% | 7/30 | 1.251× → 1.251× | 0.0% | 6/30 |
| Frozen holdout | 3.297× → 3.269× | +0.8% | 1/9 | 3.281× → 3.282× | 0.0% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 1.963× → 1.975× | -0.6% | 2.369× → 2.393× | -1.0% |
| SpMV CRS, stock | 1.837× → 1.871× | -1.8% | 1.231× → 1.231× | 0.0% |
| SpMV CRS, small | 1.643× → 1.677× | -2.0% | 1.463× → 1.481× | -1.2% |
| MD Grid, small | 1.580× → 1.644× | -3.9% | 1.726× → 1.724× | +0.2% |
| SpMV ELLPACK, stock | 1.869× → 1.631× | +14.6% | 1.737× → 1.879× | -7.5% |
| SpMV ELLPACK, small | 1.647× → 1.617× | +1.9% | 1.616× → 1.433× | +12.8% |
| MD KNN, small | 1.612× → 1.583× | +1.8% | 1.313× → 1.336× | -1.7% |
| Needleman–Wunsch, small | 1.530× → 1.534× | -0.3% | 1.731× → 1.709× | +1.3% |
| Radix Sort, small | 1.460× → 1.482× | -1.5% | 1.434× → 1.440× | -0.5% |
| MD Grid, large | 1.387× → 1.413× | -1.8% | 1.370× → 1.211× | +13.1% |
| Backprop, large | 1.349× → 1.351× | -0.2% | 1.045× → 1.044× | +0.1% |
| Stencil 2D, large | 1.326× → 1.337× | -0.8% | 1.532× → 1.517× | +1.0% |
| MD Grid, stock | 1.333× → 1.335× | -0.2% | 1.283× → 1.272× | +0.8% |
| SpMV ELLPACK, large | 1.910× → 1.325× | +44.2% | 1.458× → 1.667× | -12.5% |
| Stencil 3D, large | 1.317× → 1.300× | +1.3% | 1.324× → 1.311× | +1.0% |
| Radix Sort, large | 1.299× → 1.293× | +0.5% | 1.324× → 1.324× | 0.0% |
| Radix Sort, stock | 1.165× → 1.167× | -0.1% | 1.206× → 1.202× | +0.3% |
| Merge Sort, small | 1.149× → 1.152× | -0.3% | 1.060× → 1.069× | -0.8% |
| Backprop, small | 1.143× → 1.103× | +3.6% | 1.376× → 1.358× | +1.3% |
| SpMV CRS, large | 1.127× → 1.102× | +2.2% | 1.315× → 1.308× | +0.5% |
| Backprop, stock | 1.049× → 1.049× | 0.0% | 1.055× → 1.055× | 0.0% |
| MD KNN, stock | 1.043× → 1.031× | +1.2% | 1.042× → 1.056× | -1.3% |
| Stencil 2D, small | 1.045× → 1.018× | +2.7% | 2.264× → 2.369× | -4.4% |
| MD KNN, large | 0.927× → 0.919× ✓ | +0.8% | 0.895× → 0.888× ✓ | +0.8% |
| Stencil 3D, small | 0.897× → 0.838× ✓ | +7.0% | 1.128× → 1.128× | 0.0% |
| Merge Sort, stock | 0.822× → 0.820× ✓ | +0.3% | 0.808× → 0.800× ✓ | +1.1% |
| Needleman–Wunsch, stock | 0.787× → 0.783× ✓ | +0.5% | 0.882× → 0.881× ✓ | +0.1% |
| Merge Sort, large | 0.775× → 0.776× ✓ | -0.1% | 0.773× → 0.770× ✓ | +0.4% |
| Stencil 3D, stock | 0.727× → 0.739× ✓ | -1.5% | 0.663× → 0.677× ✓ | -1.9% |
| Needleman–Wunsch, large | 0.685× → 0.686× ✓ | -0.1% | 0.797× → 0.796× ✓ | +0.1% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.519× → 11.260× | +2.3% | 15.000× → 15.389× | -2.5% |
| FFT | 9.467× → 9.261× | +2.2% | 9.253× → 9.228× | +0.3% |
| Viterbi | 8.459× → 8.376× | +1.0% | 8.383× → 8.401× | -0.2% |
| FFT Transpose | 6.474× → 6.461× | +0.2% | 6.438× → 6.317× | +1.9% |
| BFS Queue | 2.809× → 2.809× | 0.0% | 2.650× → 2.612× | +1.5% |
| GEMM Blocked | 2.404× → 2.443× | -1.6% | 2.234× → 2.228× | +0.3% |
| BFS Bulk | 2.348× → 2.321× | +1.1% | 2.239× → 2.266× | -1.2% |
| KMP | 1.758× → 1.741× | +1.0% | 1.676× → 1.711× | -2.1% |
| GEMM Cubic | 0.277× → 0.273× ✓ | +1.4% | 0.265× → 0.260× ✓ | +1.8% |

## Compiler evidence

The final output address and the prefetch cutoff now stay in registers across the fixed sparse row loop. The first pair still starts its indexed loads after its own check. A later four-term group shares one bounds check. Stock reaches 27,009 row instructions and 3,532 branches, down from 28,072 and 3,607. Across all three sizes the first loads, ordered floating arithmetic, zero padding and checked recovery were verified.

Stock and large complete calls gained 14.6% and 44.2% in the primary comparison. Small compiled entry gained 12.8%. Stock entry lost 7.5% with a paired 95% interval of −14.0% to −3.2%. Its alternate placement estimates were −34.2% and −9.5%, with the latter interval reaching zero. Complete-call results changed direction across addresses. The selected change preserves the confirmed gains in the primary comparison. The stock entry loss remains open.

All 628 focused release tests, 38,976 direct cases and 654 linked recovery checks passed. All 30 optimization cases qualified from source and decoded forms against the audited C results. Another nine stock holdouts qualified after selection. The three ELLPACK executables alone changed. The timing evidence retains all 3,744 primary triplets and 576 additional placement triplets.

Independent warm instruction sampling used identical numerical helper bytes and the same entry and helper addresses as the two timed stock entry workers. About 97% of relevant samples fell in those helpers. The transfer from a SIMD register for the padding check took 17.5–18.7% of the candidate samples. The paired key loads were also hot. The sample locations identify reached instructions. They do not isolate the slowdown to one operation.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Sparse row instructions and placement diagnostics

The fixed loop checks the first two indices before gathering the first pair. A single check covers each later group of four. The prefetch cutoff and final output address are computed once before the row loop. Each checked row uses the same floating-point order and the same validated private buffers.

| Size | Reached row instructions | Branches | Indirect reads |
| --- | ---: | ---: | ---: |
| Small | 13,404 → 12,892 | 1,764 → 1,746 | 1,096 |
| Stock | 28,072 → 27,009 | 3,607 → 3,532 | 2,426 |
| Large | 56,160 → 54,034 | 7,215 → 7,065 | 4,852 |

The counts use the actual emitted row branches and fixture values. Root and numerical function addresses match inside each pair. The two additional fixed offsets provide separate placement diagnostics. Each uses all 48 preselected blocks, with every output verified and all six execution orders equally represented.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: | ---: |
| Small | Complete call | +1.9% (-4.5% to +9.1%) | +2.3% (-4.1% to +12.8%) | -0.8% (-9.7% to +3.1%) |
| Small | Compiled entry | +12.8% (+4.4% to +20.0%) | +8.1% (-3.9% to +16.7%) | -3.5% (-11.2% to +8.4%) |
| Stock | Complete call | +14.6% (+5.6% to +23.7%) | -0.9% (-7.8% to +5.9%) | -18.4% (-27.7% to -4.9%) |
| Stock | Compiled entry | -7.5% (-14.0% to -3.2%) | -34.2% (-43.2% to -19.9%) | -9.5% (-17.5% to +0.5%) |
| Large | Complete call | +44.2% (+36.0% to +54.8%) | -31.7% (-36.4% to -18.7%) | +3.2% (-10.3% to +10.7%) |
| Large | Compiled entry | -12.5% (-26.7% to +0.8%) | -34.4% (-37.7% to -28.5%) | +39.1% (+20.5% to +51.8%) |
