# MachSuite timings for Mech `54ac4bcea9`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `d7bb5b5fa0` and `54ac4bcea9` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.240× → 1.240× | 0.0% | 7/30 | 1.323× → 1.324× | -0.1% | 6/30 |
| Frozen holdout | 3.555× → 3.545× | +0.3% | 1/9 | 3.473× → 3.483× | -0.3% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 2.167× → 2.150× | +0.8% | 1.824× → 1.912× | -4.6% |
| Stencil 2D, stock | 1.931× → 1.931× | 0.0% | 2.375× → 2.383× | -0.3% |
| MD Grid, small | 1.901× → 1.879× | +1.2% | 1.992× → 1.882× | +5.8% |
| MD KNN, small | 1.557× → 1.579× | -1.4% | 1.354× → 1.323× | +2.3% |
| SpMV ELLPACK, small | 1.479× → 1.578× | -6.2% | 1.579× → 1.544× | +2.2% |
| Radix Sort, small | 1.567× → 1.577× | -0.6% | 1.508× → 1.530× | -1.4% |
| SpMV CRS, small | 1.501× → 1.547× | -2.9% | 1.509× → 1.491× | +1.2% |
| MD Grid, stock | 1.427× → 1.478× | -3.4% | 1.415× → 1.436× | -1.5% |
| Needleman–Wunsch, small | 1.540× → 1.469× | +4.9% | 1.663× → 1.718× | -3.2% |
| MD Grid, large | 1.458× → 1.461× | -0.2% | 1.445× → 1.476× | -2.1% |
| Backprop, small | 1.435× → 1.440× | -0.3% | 1.438× → 1.433× | +0.4% |
| Backprop, stock | 1.429× → 1.418× | +0.8% | 1.425× → 1.411× | +1.0% |
| SpMV ELLPACK, stock | 1.501× → 1.417× | +5.9% | 2.010× → 1.978× | +1.6% |
| Backprop, large | 1.421× → 1.405× | +1.1% | 1.420× → 1.407× | +1.0% |
| Radix Sort, large | 1.366× → 1.364× | +0.1% | 1.368× → 1.377× | -0.6% |
| Stencil 3D, large | 1.297× → 1.310× | -1.0% | 1.296× → 1.278× | +1.4% |
| Stencil 2D, large | 1.287× → 1.288× | -0.1% | 1.509× → 1.532× | -1.5% |
| SpMV ELLPACK, large | 1.293× → 1.282× | +0.8% | 1.457× → 1.481× | -1.7% |
| Radix Sort, stock | 1.267× → 1.246× | +1.7% | 1.293× → 1.289× | +0.3% |
| Merge Sort, small | 1.154× → 1.151× | +0.3% | 1.054× → 1.063× | -0.9% |
| SpMV CRS, large | 1.121× → 1.140× | -1.7% | 1.513× → 1.493× | +1.4% |
| MD KNN, stock | 1.063× → 1.044× | +1.9% | 1.040× → 1.045× | -0.5% |
| Stencil 2D, small | 1.056× → 1.009× | +4.7% | 2.056× → 2.112× | -2.7% |
| MD KNN, large | 0.909× → 0.924× ✓ | -1.6% | 0.890× → 0.890× ✓ | 0.0% |
| Stencil 3D, small | 0.854× → 0.861× ✓ | -0.9% | 1.145× → 1.158× | -1.1% |
| Merge Sort, stock | 0.825× → 0.838× ✓ | -1.5% | 0.798× → 0.802× ✓ | -0.6% |
| Needleman–Wunsch, stock | 0.780× → 0.787× ✓ | -0.9% | 0.884× → 0.894× ✓ | -1.2% |
| Merge Sort, large | 0.774× → 0.774× ✓ | +0.1% | 0.770× → 0.770× ✓ | 0.0% |
| Stencil 3D, stock | 0.735× → 0.726× ✓ | +1.3% | 0.689× → 0.671× ✓ | +2.7% |
| Needleman–Wunsch, large | 0.687× → 0.694× ✓ | -1.0% | 0.805× → 0.799× ✓ | +0.8% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.423× → 9.388× | +0.4% | 9.342× → 9.482× | -1.5% |
| AES | 8.910× → 8.910× | 0.0% | 9.775× → 9.632× | +1.5% |
| Viterbi | 8.495× → 8.484× | +0.1% | 8.246× → 8.273× | -0.3% |
| FFT Transpose | 6.394× → 6.458× | -1.0% | 6.451× → 6.448× | +0.1% |
| BFS Queue | 3.646× → 3.604× | +1.2% | 3.456× → 3.420× | +1.1% |
| BFS Bulk | 3.030× → 3.008× | +0.7% | 2.609× → 2.691× | -3.1% |
| GEMM Blocked | 2.941× → 2.946× | -0.2% | 2.762× → 2.755× | +0.3% |
| KMP | 2.244× → 2.244× | 0.0% | 2.283× → 2.297× | -0.6% |
| GEMM Cubic | 0.273× → 0.269× ✓ | +1.3% | 0.266× → 0.266× ✓ | +0.3% |

## Compiler evidence

The compiler now shares the local backing proof used for inverse transposes. It recognizes a collection builder and its matching materialized result. The final pointwise operation can take the storage when the result dominates the use, the source is dead, current ownership is exclusive, capacity and shape match and other reads do not overlap. Caller-funded storage keeps the original reservations.

Only Backprop changed among the 30 optimization programs. Its three weight normalizations reuse a total of 5,120 F64 cells in each training step. This saved 123, 489 and 978 requests for small, stock and large. Stock cumulative requested payload fell from 14,317,920 to 7,641,440 bytes (46.6% less). Live result payload stayed at 42,008 bytes. Root code grew by 224 bytes and the frame shrank by 64 bytes.

All 549 selected tests passed. Original and decoded outputs matched bit for bit on 5,251 words per case. The linked checks included allocation denial, cleanup, recovery, and invalid inputs. Workspace-backed runs preserved all counters, errors and outputs. The 2,688 independent pointwise checks additionally exercised live references, overlapping operands, borrowed inputs, both operand positions and insufficient workspace.

Retained the supported gains on stock and large before observing holdouts. Stock complete calls went 1.429× → 1.418× (+0.8%) and large 1.421× → 1.405× (+1.1%). Entry improved by 1.0% for each. Small was inconclusive. The other 27 optimization cases were byte-identical. The aggregate entry movement does not outweigh the supported local gains.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
