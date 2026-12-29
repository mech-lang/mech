# MachSuite timings for Mech `7916521099`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `41b8dd4756` and `7916521099` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.271× → 1.257× | +1.1% | 6/30 | 1.352× → 1.349× | +0.3% | 5/30 |
| Frozen holdout | 3.541× → 3.576× | -1.0% | 1/9 | 3.543× → 3.541× | +0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.106× → 2.112× | -0.3% | 2.524× → 2.475× | +2.0% |
| MD Grid, small | 1.892× → 1.833× | +3.2% | 1.950× → 1.892× | +3.1% |
| SpMV CRS, stock | 1.800× → 1.792× | +0.5% | 1.702× → 1.741× | -2.2% |
| SpMV CRS, small | 1.609× → 1.609× | 0.0% | 1.587× → 1.552× | +2.2% |
| MD Grid, stock | 1.466× → 1.605× | -8.6% | 1.386× → 1.480× | -6.4% |
| MD KNN, small | 1.671× → 1.601× | +4.4% | 1.444× → 1.474× | -2.0% |
| Radix Sort, small | 1.582× → 1.577× | +0.3% | 1.582× → 1.611× | -1.8% |
| SpMV ELLPACK, small | 1.564× → 1.550× | +0.9% | 1.434× → 1.533× | -6.5% |
| MD Grid, large | 1.508× → 1.522× | -0.9% | 1.515× → 1.394× | +8.7% |
| Backprop, large | 1.481× → 1.482× | 0.0% | 1.421× → 1.420× | 0.0% |
| Backprop, small | 1.436× → 1.446× | -0.7% | 1.432× → 1.437× | -0.3% |
| Backprop, stock | 1.427× → 1.427× | 0.0% | 1.429× → 1.425× | +0.3% |
| Needleman–Wunsch, small | 1.396× → 1.415× | -1.3% | 1.760× → 1.794× | -1.9% |
| Radix Sort, large | 1.398× → 1.395× | +0.2% | 1.392× → 1.390× | +0.1% |
| SpMV ELLPACK, stock | 1.471× → 1.395× | +5.4% | 1.837× → 1.750× | +5.0% |
| Stencil 2D, large | 1.359× → 1.365× | -0.5% | 1.632× → 1.626× | +0.4% |
| Stencil 3D, large | 1.309× → 1.299× | +0.8% | 1.283× → 1.284× | -0.1% |
| Radix Sort, stock | 1.276× → 1.274× | +0.2% | 1.298× → 1.299× | -0.1% |
| SpMV ELLPACK, large | 1.207× → 1.212× | -0.4% | 1.434× → 1.423× | +0.8% |
| Merge Sort, small | 1.168× → 1.165× | +0.2% | 1.083× → 1.080× | +0.3% |
| SpMV CRS, large | 1.628× → 1.150× | +41.6% | 1.681× → 1.438× | +16.9% |
| MD KNN, large | 1.111× → 1.126× | -1.3% | 1.103× → 1.109× | -0.5% |
| MD KNN, stock | 1.131× → 1.119× | +1.1% | 1.215× → 1.218× | -0.2% |
| Stencil 2D, small | 1.053× → 1.044× | +0.8% | 2.444× → 2.583× | -5.4% |
| Stencil 3D, small | 0.822× → 0.859× ✓ | -4.3% | 1.115× → 1.128× | -1.1% |
| Merge Sort, stock | 0.828× → 0.827× ✓ | +0.1% | 0.808× → 0.810× ✓ | -0.3% |
| Needleman–Wunsch, stock | 0.789× → 0.795× ✓ | -0.8% | 0.898× → 0.896× ✓ | +0.3% |
| Merge Sort, large | 0.776× → 0.776× ✓ | +0.1% | 0.772× → 0.768× ✓ | +0.4% |
| Stencil 3D, stock | 0.724× → 0.721× ✓ | +0.4% | 0.678× → 0.688× ✓ | -1.5% |
| Needleman–Wunsch, large | 0.702× → 0.702× ✓ | 0.0% | 0.729× → 0.729× ✓ | 0.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.343× → 9.272× | +0.8% | 9.397× → 9.309× | +1.0% |
| Viterbi | 8.546× → 8.584× | -0.4% | 8.571× → 8.573× | 0.0% |
| AES | 8.083× → 8.167× | -1.0% | 9.747× → 9.747× | 0.0% |
| FFT Transpose | 6.827× → 6.857× | -0.4% | 6.677× → 6.609× | +1.0% |
| BFS Queue | 3.681× → 3.814× | -3.5% | 3.638× → 3.648× | -0.3% |
| BFS Bulk | 3.027× → 3.113× | -2.7% | 2.747× → 2.778× | -1.1% |
| GEMM Blocked | 2.899× → 2.906× | -0.2% | 2.772× → 2.781× | -0.3% |
| KMP | 2.239× → 2.241× | -0.1% | 2.250× → 2.219× | +1.4% |
| GEMM Cubic | 0.275× → 0.277× ✓ | -0.8% | 0.269× → 0.273× ✓ | -1.2% |

## Compiler evidence

The compact compiler now handles the first two terms of a variable-length indexed reduction together. A single unsigned range test proves a complete nonempty pair and its suffix. The operands share a packed multiply and feed the original two ordered additions. Zero, one and descending ranges retain the scalar route. Invalid keys or spans return to checked Mech before publication. No source program or benchmark dimensions enter this rule.

This path handles 446 of 647, 988 of 1,666 and 1,976 of 3,332 terms for small, stock and large SpMV CRS. Each full pair takes 22 instead of 25 instructions including its segment guards. Each singleton pays five more. Reconstructing these paths from the linked code and actual offsets gives 7,705 → 7,156, 19,130 → 17,648 and 38,260 → 35,296 instructions respectively, excluding common offset reads and publication. These are path counts. Two sampling periods independently reached the paired block at every size. The helper grows from 148 to 240 bytes. The entry and its stack frame remain 2,896 and 368 bytes.

Large SpMV CRS improves from 1.628× to 1.150× (+41.6%, 95% interval +9.5% to +52.5%) on complete calls and from 1.681× to 1.438× (+16.9%, +1.6% to +33.8%) at entry. Small and stock results were inconclusive, including the stock entry decline of 2.2%. The three changed cases together move from 1.677× to 1.491× (+12.5%) on complete calls and 1.656× to 1.572× (+5.3%) at entry. The other 27 optimization cases and nine holdouts have unchanged binaries.

The two prespecified placement controls used the same objects and matched entry and helper offsets between builds. At offsets 0x2e00 and 0x2e80 large complete-call speedups were +6.4% and −3.4%, both inconclusive. Large entry speedups were +18.2% and +36.4%, the latter supported. Stock complete calls varied by −1.3% and +23.5%, and entry by +14.1% and −9.7%. Only +23.5% and +14.1% had positive lower bounds. Neither small case changed conclusively. The large complete-call magnitude is sensitive to layout. Controls remain separate from the selected primary results.

All 384 focused tests passed alongside 10,548 direct comparisons and 1,356 linked checks of original and decoded programs, including signed zero, cancellation, allocation denial, recovery, invalid keys, aliasing and exact error origins. All 39 cases matched strict Clang. The primary audit verified 3,744 matched triplets. Selection preceded holdout timing.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
