# MachSuite timings for Mech `ecfbedb055`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `e9f3c44efe` and `ecfbedb055` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.284× → 1.261× | +1.8% | 7/30 | 1.333× → 1.323× | +0.7% | 6/30 |
| Frozen holdout | 3.579× → 3.571× | +0.2% | 1/9 | 3.498× → 3.497× | 0.0% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.634× → 2.576× | +2.2% | 2.444× → 2.227× | +9.8% |
| MD Grid, small | 1.975× → 2.036× | -3.0% | 1.940× → 2.066× | -6.1% |
| Stencil 2D, stock | 1.822× → 1.765× | +3.3% | 2.358× → 2.408× | -2.1% |
| SpMV CRS, stock | 1.867× → 1.734× | +7.7% | 1.377× → 1.320× | +4.3% |
| SpMV ELLPACK, small | 1.733× → 1.719× | +0.8% | 1.541× → 1.590× | -3.1% |
| SpMV CRS, small | 1.632× → 1.573× | +3.8% | 1.527× → 1.738× | -12.1% |
| Needleman–Wunsch, small | 1.600× → 1.570× | +1.9% | 1.718× → 1.718× | 0.0% |
| MD KNN, small | 1.597× → 1.570× | +1.8% | 1.386× → 1.402× | -1.1% |
| MD Grid, stock | 1.519× → 1.476× | +2.9% | 1.486× → 1.484× | +0.1% |
| Radix Sort, small | 1.485× → 1.467× | +1.2% | 1.473× → 1.473× | 0.0% |
| MD Grid, large | 1.519× → 1.464× | +3.8% | 1.495× → 1.516× | -1.4% |
| SpMV CRS, large | 1.458× → 1.416× | +3.0% | 1.556× → 1.451× | +7.3% |
| Backprop, small | 1.458× → 1.363× | +7.0% | 1.453× → 1.361× | +6.7% |
| Stencil 2D, large | 1.310× → 1.341× | -2.3% | 1.530× → 1.540× | -0.7% |
| Backprop, stock | 1.419× → 1.328× | +6.9% | 1.414× → 1.326× | +6.6% |
| Backprop, large | 1.409× → 1.319× | +6.8% | 1.407× → 1.318× | +6.8% |
| Stencil 3D, large | 1.320× → 1.313× | +0.5% | 1.296× → 1.303× | -0.6% |
| Radix Sort, large | 1.288× → 1.301× | -1.0% | 1.319× → 1.317× | +0.1% |
| SpMV ELLPACK, large | 1.289× → 1.273× | +1.2% | 1.622× → 1.448× | +12.0% |
| Radix Sort, stock | 1.198× → 1.196× | +0.2% | 1.211× → 1.217× | -0.5% |
| Merge Sort, small | 1.176× → 1.182× | -0.5% | 1.079× → 1.079× | 0.0% |
| MD KNN, stock | 1.068× → 1.031× | +3.7% | 1.047× → 1.042× | +0.5% |
| Stencil 2D, small | 1.074× → 1.028× | +4.5% | 2.264× → 2.264× | 0.0% |
| MD KNN, large | 0.926× → 0.943× ✓ | -1.7% | 0.904× → 0.915× ✓ | -1.2% |
| Stencil 3D, small | 0.863× → 0.855× ✓ | +0.9% | 1.205× → 1.205× | 0.0% |
| Merge Sort, stock | 0.839× → 0.832× ✓ | +0.8% | 0.802× → 0.818× ✓ | -2.0% |
| Needleman–Wunsch, stock | 0.787× → 0.802× ✓ | -1.8% | 0.879× → 0.887× ✓ | -0.9% |
| Merge Sort, large | 0.783× → 0.781× ✓ | +0.3% | 0.776× → 0.772× ✓ | +0.6% |
| Stencil 3D, stock | 0.730× → 0.734× ✓ | -0.4% | 0.694× → 0.678× ✓ | +2.5% |
| Needleman–Wunsch, large | 0.691× → 0.686× ✓ | +0.7% | 0.801× → 0.802× ✓ | -0.1% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.354× → 9.419× | -0.7% | 9.261× → 9.220× | +0.4% |
| AES | 8.500× → 8.667× | -1.9% | 9.200× → 9.333× | -1.4% |
| Viterbi | 8.451× → 8.385× | +0.8% | 8.453× → 8.427× | +0.3% |
| FFT Transpose | 6.762× → 6.708× | +0.8% | 6.620× → 6.547× | +1.1% |
| BFS Queue | 3.688× → 3.688× | 0.0% | 3.458× → 3.366× | +2.8% |
| BFS Bulk | 3.082× → 3.013× | +2.3% | 2.711× → 2.807× | -3.4% |
| GEMM Blocked | 2.969× → 2.973× | -0.1% | 2.790× → 2.809× | -0.7% |
| KMP | 2.317× → 2.301× | +0.7% | 2.327× → 2.329× | -0.1% |
| GEMM Cubic | 0.271× → 0.270× ✓ | +0.4% | 0.270× → 0.267× ✓ | +1.4% |

## Compiler evidence

Stock Backprop profiles from the parent object placed 14.1% to 16.0% of warm entry samples in the shared matrix division helper. The previous loop rematerialized the scalar and its vector broadcast for every two outputs. The compiler now broadcasts before the complete groups, loads and divides four independent F64 pairs, then uses the existing flat loop for the final zero through seven cells. It keeps direct division and the original operand order, including when the owner is reused in place.

In each training example, 5,251 cells require the same 2,625 vector divisions and one scalar division. The main loop executes 656 groups, followed by one pair and one scalar across the six calls. The emitted helper trace reduces broadcasts from 2,625 to 7, branches from 5,262 to 682 and instructions from 28,945 to 8,684 per training example (70.0% fewer). The helper grows from 92 to 208 bytes. The caller code and frame sizes are unchanged. Small, stock and large perform 41, 163 and 326 training steps, respectively.

All six Backprop speedup intervals exclude zero. Its three-case geometric mean improved 1.429× → 1.337× C (+6.9%) on complete calls and 1.425× → 1.335× C (+6.7%) on compiled entry. Other optimization programs emitted identical code. Their combined complete time changed by 1.3% despite identical binaries. The 30-case change therefore overstates the causal improvement on complete calls.

In separately sampled, placement-matched executables, the division helper fell from 14.39–16.36% to 9.80–11.36% of warm entry samples across three sizes and two sampling periods. The helper addresses matched between the candidate and parent and between the timing and sampling executables. These samples corroborate the loop trace independently of the matched runtime intervals.

The 552 selected native tests passed, including the direct JIT check of in-place and distinct destinations, exact canaries and lengths 0 through 35. In addition, 30,250 original and decoded comparisons covered matrix and scalar operand order, odd lengths, short inputs, signed zero, NaNs, subnormals and infinities. Automatic and bounded storage checks covered 114 outcomes each, including allocation denial, invalid target descriptors, cleanup and recovery. All 5,251 Backprop output words per input matched exactly in both artifact forms. All 39 cases qualified against the audited outputs. Selection used only the 30 optimization cases and was recorded before the nine stock holdouts. All 3,744 scheduled triplets are present.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
