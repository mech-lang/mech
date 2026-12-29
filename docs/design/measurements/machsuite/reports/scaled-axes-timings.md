# MachSuite timings for Mech `eb9d8fd0c4`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `9c67a7f174` and `eb9d8fd0c4` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.246× → 1.230× | +1.3% | 7/30 | 1.272× → 1.290× | -1.4% | 6/30 |
| Frozen holdout | 3.173× → 3.183× | -0.3% | 1/9 | 3.120× → 3.100× | +0.6% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.539× → 2.570× | -1.2% | 1.868× → 2.510× | -25.6% |
| Stencil 2D, stock | 2.025× → 1.987× | +1.9% | 2.422× → 2.430× | -0.3% |
| SpMV CRS, stock | 1.782× → 1.774× | +0.4% | 1.226× → 1.255× | -2.3% |
| MD Grid, small | 2.146× → 1.750× | +22.6% | 1.630× → 1.596× | +2.1% |
| SpMV ELLPACK, small | 1.640× → 1.627× | +0.8% | 1.684× → 1.631× | +3.3% |
| Needleman–Wunsch, small | 1.526× → 1.586× | -3.8% | 1.695× → 1.695× | 0.0% |
| MD KNN, small | 1.543× → 1.557× | -0.9% | 1.348× → 1.326× | +1.7% |
| SpMV CRS, small | 1.544× → 1.530× | +0.9% | 1.544× → 1.579× | -2.2% |
| MD Grid, stock | 1.577× → 1.508× | +4.6% | 1.371× → 1.442× | -4.9% |
| Radix Sort, small | 1.477× → 1.453× | +1.6% | 1.452× → 1.472× | -1.4% |
| Stencil 3D, large | 1.328× → 1.335× | -0.5% | 1.311× → 1.303× | +0.6% |
| SpMV ELLPACK, large | 1.340× → 1.319× | +1.6% | 1.450× → 1.467× | -1.2% |
| Radix Sort, large | 1.306× → 1.311× | -0.4% | 1.320× → 1.321× | -0.1% |
| MD Grid, large | 1.449× → 1.302× | +11.3% | 1.379× → 1.366× | +0.9% |
| Stencil 2D, large | 1.299× → 1.299× | 0.0% | 1.552× → 1.552× | 0.0% |
| Backprop, small | 1.232× → 1.222× | +0.8% | 1.226× → 1.229× | -0.2% |
| Backprop, stock | 1.200× → 1.201× | -0.1% | 1.202× → 1.200× | +0.2% |
| Backprop, large | 1.194× → 1.193× | +0.1% | 1.191× → 1.191× | 0.0% |
| Radix Sort, stock | 1.194× → 1.188× | +0.6% | 1.212× → 1.203× | +0.8% |
| Merge Sort, small | 1.137× → 1.161× | -2.1% | 1.092× → 1.057× | +3.4% |
| Stencil 2D, small | 1.094× → 1.113× | -1.7% | 2.389× → 2.473× | -3.4% |
| SpMV CRS, large | 1.099× → 1.085× | +1.3% | 1.385× → 1.433× | -3.3% |
| MD KNN, stock | 1.067× → 1.041× | +2.5% | 1.068× → 1.057× | +1.1% |
| MD KNN, large | 0.915× → 0.910× ✓ | +0.5% | 0.893× → 0.894× ✓ | -0.1% |
| Stencil 3D, small | 0.845× → 0.830× ✓ | +1.8% | 1.105× → 1.171× | -5.6% |
| Merge Sort, stock | 0.825× → 0.827× ✓ | -0.2% | 0.811× → 0.807× ✓ | +0.5% |
| Needleman–Wunsch, stock | 0.792× → 0.791× ✓ | +0.2% | 0.878× → 0.874× ✓ | +0.5% |
| Merge Sort, large | 0.777× → 0.778× ✓ | -0.2% | 0.770× → 0.770× ✓ | 0.0% |
| Stencil 3D, stock | 0.738× → 0.741× ✓ | -0.4% | 0.676× → 0.689× ✓ | -1.9% |
| Needleman–Wunsch, large | 0.691× → 0.697× ✓ | -0.9% | 0.798× → 0.798× ✓ | 0.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.135× → 9.252× | -1.3% | 9.109× → 9.208× | -1.1% |
| Viterbi | 8.466× → 8.470× | 0.0% | 8.457× → 8.518× | -0.7% |
| AES | 8.214× → 8.214× | 0.0% | 8.727× → 8.759× | -0.4% |
| FFT Transpose | 6.813× → 6.779× | +0.5% | 6.763× → 6.638× | +1.9% |
| BFS Queue | 2.860× → 2.977× | -3.9% | 2.722× → 2.641× | +3.0% |
| GEMM Blocked | 2.436× → 2.421× | +0.6% | 2.253× → 2.239× | +0.6% |
| BFS Bulk | 2.329× → 2.333× | -0.2% | 2.183× → 2.226× | -2.0% |
| KMP | 1.734× → 1.706× | +1.7% | 1.748× → 1.684× | +3.8% |
| GEMM Cubic | 0.267× → 0.268× ✓ | -0.2% | 0.264× → 0.262× ✓ | +0.7% |

## Compiler evidence

The compiler proves that a table index and a range start are driven by the same linear expression. It scales each clipped coordinate once, including the exclusive endpoint. The inner traversal can add those scaled coordinates directly. It checks each count against the remaining initialized span and preserves the original checked path for an unproved expression or failed guard.

MD Grid was the only changed optimization program. For each nonempty range the setup path went from 31 to 12 instructions on small, 28 to 11 on stock and 30 to 11 on large. With 1,194, 3,964 and 15,311 nonempty spans this removes 22,686, 67,388 and 290,909 instructions in that part of the loop. The count excludes the new setup outside the loop. Both arithmetic paths still use 38 instructions for a pair and 34 for the full scalar path. The frame grew from 704, 688 and 688 bytes respectively to 736 bytes.

The primary small complete call improved 2.146× → 1.750× C (+22.6%, 95% speedup interval +8.9% to +29.9%). Large improved 1.449× → 1.302× (+11.3%, +2.4% to +18.8%). Stock moved 1.577× → 1.508× (+4.6%, −3.9% to +21.2%). The three sizes together improved 1.699× → 1.509× (+12.6%). Compiled entry across those sizes moved 1.455× → 1.465× (−0.7%). All three entry intervals include zero. We retained both supported complete-call gains.

Observed compiled entry across all 30 cases moved 1.272× → 1.290× (−1.4%). The 27 unchanged optimization cases measured 1.5% slower at entry despite identical binaries. The selection was frozen before the nine holdouts were built. All nine used identical executables on both sides. Their measured differences do not establish compiler effects.

Two extra placements of the same objects gave small complete-call gains of 5.6% and 5.0%, and large gains of 5.2% and 2.8%. One interval for each size still includes zero. Stock changed direction across placements. The 576 diagnostic triplets were audited separately and never contributed to the primary estimate. Across two sampling periods the stock setup path fell from 13.1–13.3% to 5.0% of samples. The measured and sampled bodies matched the audited machine instructions.

All 626 focused tests passed. Three independent checks covered 99,840 exact comparisons across both operand orders and a layout with swapped strides, different origins and unit record width. Another 282 linked checks verified outputs, failures, account balances and recovery. Six ineligible variations preserved the original object in both forms. All 39 cases matched the C outputs from source and decoded programs. The audit verified the 3,744 primary triplets and matched placements.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
