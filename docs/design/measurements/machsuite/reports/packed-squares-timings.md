# MachSuite timings for Mech `9e412bf69c`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `0bf4cc36bf` and `9e412bf69c` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.204× → 1.208× | -0.3% | 7/30 | 1.255× → 1.263× | -0.7% | 6/30 |
| Frozen holdout | 3.340× → 3.299× | +1.2% | 1/9 | 3.346× → 3.344× | 0.0% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.774× → 2.631× | +5.4% | 1.922× → 2.402× | -20.0% |
| Stencil 2D, stock | 1.969× → 1.951× | +1.0% | 2.311× → 2.401× | -3.8% |
| SpMV CRS, stock | 1.684× → 1.801× | -6.5% | 1.221× → 1.211× | +0.8% |
| SpMV ELLPACK, small | 1.610× → 1.666× | -3.3% | 1.569× → 1.587× | -1.1% |
| MD Grid, small | 1.656× → 1.589× | +4.2% | 1.746× → 1.677× | +4.2% |
| SpMV CRS, small | 1.575× → 1.560× | +1.0% | 1.730× → 1.614× | +7.1% |
| MD KNN, small | 1.557× → 1.529× | +1.9% | 1.285× → 1.292× | -0.6% |
| Radix Sort, small | 1.473× → 1.480× | -0.5% | 1.413× → 1.438× | -1.8% |
| Needleman–Wunsch, small | 1.469× → 1.444× | +1.8% | 1.682× → 1.676× | +0.4% |
| MD Grid, large | 1.250× → 1.373× | -8.9% | 1.396× → 1.399× | -0.2% |
| Stencil 3D, large | 1.322× → 1.335× | -1.0% | 1.303× → 1.294× | +0.7% |
| SpMV ELLPACK, large | 1.290× → 1.321× | -2.4% | 1.391× → 1.426× | -2.5% |
| MD Grid, stock | 1.444× → 1.306× | +10.5% | 1.355× → 1.245× | +8.9% |
| Radix Sort, large | 1.298× → 1.306× | -0.6% | 1.328× → 1.331× | -0.3% |
| Stencil 2D, large | 1.302× → 1.304× | -0.1% | 1.528× → 1.536× | -0.6% |
| Radix Sort, stock | 1.185× → 1.180× | +0.4% | 1.221× → 1.215× | +0.5% |
| Merge Sort, small | 1.130× → 1.138× | -0.8% | 1.071× → 1.071× | 0.0% |
| SpMV CRS, large | 1.077× → 1.135× | -5.1% | 1.417× → 1.479× | -4.2% |
| Backprop, small | 1.097× → 1.100× | -0.3% | 1.105× → 1.070× | +3.3% |
| Stencil 2D, small | 1.088× → 1.059× | +2.8% | 2.333× → 2.361× | -1.2% |
| Backprop, stock | 1.068× → 1.059× | +0.8% | 1.060× → 1.052× | +0.7% |
| Backprop, large | 1.060× → 1.048× | +1.1% | 1.055× → 1.048× | +0.6% |
| MD KNN, stock | 1.012× → 1.038× | -2.5% | 1.063× → 1.091× | -2.6% |
| MD KNN, large | 0.896× → 0.930× ✓ | -3.6% | 0.894× → 0.887× ✓ | +0.8% |
| Stencil 3D, small | 0.885× → 0.886× ✓ | 0.0% | 1.105× → 1.171× | -5.6% |
| Merge Sort, stock | 0.816× → 0.826× ✓ | -1.1% | 0.809× → 0.817× ✓ | -1.0% |
| Needleman–Wunsch, stock | 0.791× → 0.793× ✓ | -0.2% | 0.872× → 0.881× ✓ | -1.0% |
| Merge Sort, large | 0.778× → 0.776× ✓ | +0.3% | 0.771× → 0.771× ✓ | 0.0% |
| Stencil 3D, stock | 0.731× → 0.736× ✓ | -0.7% | 0.687× → 0.673× ✓ | +2.0% |
| Needleman–Wunsch, large | 0.683× → 0.685× ✓ | -0.3% | 0.792× → 0.794× ✓ | -0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 12.108× → 11.877× | +1.9% | 15.445× → 15.444× | 0.0% |
| FFT | 9.385× → 9.395× | -0.1% | 9.302× → 9.316× | -0.1% |
| Viterbi | 8.427× → 8.429× | 0.0% | 8.480× → 8.488× | -0.1% |
| FFT Transpose | 6.619× → 6.494× | +1.9% | 6.368× → 6.380× | -0.2% |
| BFS Queue | 2.873× → 2.840× | +1.2% | 2.665× → 2.670× | -0.2% |
| GEMM Blocked | 2.441× → 2.427× | +0.6% | 2.321× → 2.324× | -0.1% |
| BFS Bulk | 2.418× → 2.336× | +3.5% | 2.314× → 2.300× | +0.6% |
| KMP | 1.756× → 1.744× | +0.7% | 1.763× → 1.763× | 0.0% |
| GEMM Cubic | 0.274× → 0.270× ✓ | +1.6% | 0.268× → 0.267× ✓ | +0.5% |

## Compiler evidence

The ordered producer can now process a proven contiguous prefix four cells at a time. Two adjacent F64 packs share the row addresses and byte counter. The full terms still enter the accumulator in source order. Short and strided spans use the previous checked pair and scalar paths. The wider path is restricted to little-endian AArch64 and at most four streams. No benchmark name, input dimension, source program or numerical rule changed.

In the dense 4,096-cell weight update, the continuing body decreased from 2,048 repeats of 32 instructions to 1,024 repeats of 33. That removes 31,744 of its 65,536 steady instructions per example, excluding row setup and exits. The sum still spills. Its stack loads and stores together fall from 4,096 to 2,048, the two per-pair stride comparisons move outside the body, and loop branches fall from 6,144 to 1,024. Every result store and ordered addition remains. Emitted root code grew by 1,240 bytes and its frame shrank by 32 bytes.

Backprop compiled entry gains on small, stock and large were +3.3%, +0.7% and +0.6%, with all three paired 95% intervals above zero. Large complete calls improved +1.1% (+0.7% to +1.6%). Small and stock complete-call intervals include zero. No new case crossed parity. The other 27 optimization executables were byte-identical and explain the adverse aggregate movement. The change was kept for its confirmed local wins.

The 628 focused release tests and 16,920 linked comparisons matched across both artifact forms, ordinary and regrouped matrices, tails, prefixes, bad descriptors and exceptional values. Every Backprop output word, allocation count and recovery behavior matched at each size in the automatic and bounded versions of the thin host. Changed pairs were linked at identical entry addresses. All 48 planned timing blocks contribute to each estimate. Selection was frozen before testing the unchanged holdouts. Every confidence interval is per comparison.

The counted body matches byte for byte in both measured links and the independent profile. It was reached at all three sizes. Its share of entry samples fell from 37.1–41.2% to 33.6–36.8% over all sizes and both sampling periods. These are shares of samples, with no claim that they equal elapsed time saved.

Stock Backprop was also sampled against strict C. The diagnostic Mech link reproduced 18,342 checked instructions without relocation differences. The strict C diagnostic matched 6,091 instructions after allowing 20 address relocations. C keeps its running sum in a register through eight cells with 32 instructions in that loop. This loop reads a previously computed gradient buffer, while the Mech loop computes the gradient term as it writes the weight. The surrounding work is therefore different. Mech has an avoidable register spill alongside its finite-result checks. See the strict profile for the reached loops of both compilers.


Stock SpMV ELLPACK is the largest remaining complete-call gap in this snapshot at 2.631× C. A separate warm profile reproduced the exact 116-instruction Mech leaf and strict Clang kernel. The profile used a different leaf address from both timed links. At both sampling periods 97.5–97.6% of Mech execution samples were in the leaf, with 21.7–22.0% at its first group bounds branch. The largest other points include a paired suffix-key load and the transfer of the padding test result out of a vector register. Clang reads 32-bit keys and does no bounds checks in its ordered row loop. Mech's typed source uses 64-bit keys and checks before gathering. These samples locate the costs. They do not measure cache misses or branch mispredictions. The original matched timings are unchanged.

[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
