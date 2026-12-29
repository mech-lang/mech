# MachSuite timings for Mech `301684338a`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `2f22fee78b` and `301684338a` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.715× → 1.702× | +0.8% | 2/30 | 1.806× → 1.793× | +0.7% | 1/30 |
| Frozen holdout | 3.684× → 3.685× | 0.0% | 1/9 | 3.713× → 3.705× | +0.2% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 2.933× → 2.933× | 0.0% | 2.602× → 2.771× | -6.1% |
| Stencil 2D, stock | 2.595× → 2.519× | +3.0% | 3.068× → 3.051× | +0.6% |
| Needleman–Wunsch, small | 2.461× → 2.471× | -0.4% | 3.281× → 3.232× | +1.5% |
| Radix Sort, small | 2.320× → 2.350× | -1.3% | 2.320× → 2.320× | 0.0% |
| Radix Sort, large | 2.155× → 2.156× | -0.1% | 2.173× → 2.170× | +0.1% |
| MD Grid, stock | 2.137× → 2.059× | +3.8% | 2.057× → 2.071× | -0.7% |
| SpMV ELLPACK, stock | 2.009× → 2.043× | -1.7% | 2.041× → 2.041× | 0.0% |
| Merge Sort, small | 2.012× → 2.006× | +0.3% | 1.893× → 1.896× | -0.2% |
| Radix Sort, stock | 1.978× → 1.959× | +0.9% | 2.043× → 2.037× | +0.3% |
| Needleman–Wunsch, stock | 1.917× → 1.916× | +0.1% | 2.123× → 2.130× | -0.3% |
| MD KNN, small | 1.929× → 1.908× | +1.1% | 1.703× → 1.703× | 0.0% |
| Needleman–Wunsch, large | 1.897× → 1.893× | +0.2% | 2.030× → 2.034× | -0.2% |
| MD Grid, large | 1.917× → 1.879× | +2.0% | 1.875× → 1.867× | +0.4% |
| SpMV CRS, stock | 1.699× → 1.740× | -2.3% | 1.412× → 1.363× | +3.6% |
| SpMV ELLPACK, small | 1.630× → 1.671× | -2.5% | 1.586× → 1.688× | -6.1% |
| Backprop, small | 1.652× → 1.651× | 0.0% | 1.645× → 1.649× | -0.2% |
| Merge Sort, stock | 1.618× → 1.647× | -1.7% | 1.597× → 1.564× | +2.1% |
| Backprop, stock | 1.642× → 1.640× | +0.1% | 1.639× → 1.645× | -0.3% |
| Backprop, large | 1.637× → 1.635× | +0.1% | 1.634× → 1.632× | +0.1% |
| SpMV CRS, small | 1.738× → 1.630× | +6.6% | 1.611× → 1.556× | +3.6% |
| SpMV ELLPACK, large | 1.638× → 1.621× | +1.0% | 1.650× → 1.632× | +1.1% |
| Stencil 2D, large | 1.653× → 1.615× | +2.4% | 1.940× → 1.908× | +1.7% |
| SpMV CRS, large | 1.292× → 1.571× | -17.7% | 1.611× → 1.632× | -1.3% |
| Merge Sort, large | 1.504× → 1.504× | 0.0% | 1.499× → 1.499× | 0.0% |
| Stencil 3D, large | 1.526× → 1.381× | +10.5% | 1.527× → 1.384× | +10.4% |
| MD KNN, large | 1.379× → 1.365× | +1.0% | 1.312× → 1.308× | +0.3% |
| MD KNN, stock | 1.333× → 1.349× | -1.2% | 1.463× → 1.451× | +0.8% |
| Stencil 2D, small | 1.150× → 1.094× | +5.2% | 2.645× → 2.585× | +2.3% |
| Stencil 3D, small | 1.000× → 0.893× ✓ | +12.1% | 1.387× → 1.373× | +1.0% |
| Stencil 3D, stock | 0.849× → 0.799× ✓ | +6.2% | 0.804× → 0.745× ✓ | +7.9% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 12.166× → 12.458× | -2.3% | 15.779× → 15.612× | +1.1% |
| FFT | 9.214× → 9.204× | +0.1% | 9.210× → 9.303× | -1.0% |
| Viterbi | 8.650× → 8.619× | +0.4% | 8.713× → 8.685× | +0.3% |
| FFT Transpose | 6.411× → 6.392× | +0.3% | 6.425× → 6.428× | -0.1% |
| BFS Queue | 3.711× → 3.692× | +0.5% | 3.652× → 3.614× | +1.1% |
| BFS Bulk | 3.027× → 3.018× | +0.3% | 2.824× → 2.815× | +0.3% |
| GEMM Blocked | 2.923× → 2.937× | -0.5% | 2.747× → 2.726× | +0.8% |
| KMP | 2.275× → 2.259× | +0.7% | 2.204× → 2.235× | -1.4% |
| GEMM Cubic | 0.269× → 0.268× ✓ | +0.4% | 0.264× → 0.262× ✓ | +0.8% |

## Compiler evidence

Each group of reads from an immutable packed input now shares the address of its first reached cell. All other displacements stay within the independently proved span. The current source programs, element types, checked range scans, published outputs and Clang controls are unchanged.

Small Stencil 3D recovered on complete calls from 1.000× to 0.893× C (+12.1%). Its 95% interval for Mech/C was 0.864× to 0.952×. The corresponding compiled-entry change is inconclusive. Stock Stencil 3D improved 6.2% on complete calls and 7.9% at entry. Large improved 10.5% and 10.4%. The six changed cases together improved 6.5% on complete calls and 3.9% at entry. All 24 other optimization executables and all nine holdouts were identical between builds at both boundaries.

The small Stencil 3D loop fell from 122 to 95 instructions, including scalar tails. Stock and large vector loops fell from 38 to 29 instructions. All six stencil loops kept the preceding multiply-accumulate optimization. The three Stencil 2D sizes went from 37 to 29, 34 and 35 instructions per full group. The timed entry and numerical function addresses matched across all twelve changed comparisons. The diagnostic workers used the same numerical function bytes as both timed binaries.

All 39 matched C in original and decoded form. All 366 focused tests and 976 linked recovery and output comparisons passed. The added JIT test checks reads from two independent banks with differing starts, signed displacements and a scalar tail. The 3,744 matched blocks were checked against the execution schedule and binary hashes. Two vendored instruction layout test failures and an earlier managed word-collection accounting discrepancy remain open on their respective parents.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
