# MachSuite timings for Mech `d7bb5b5fa0`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `596268c2ad` and `d7bb5b5fa0` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.245× → 1.240× | +0.4% | 7/30 | 1.341× → 1.328× | +1.0% | 6/30 |
| Frozen holdout | 3.621× → 3.596× | +0.7% | 1/9 | 3.672× → 3.681× | -0.2% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 2.033× → 2.082× | -2.4% | 1.757× → 1.777× | -1.1% |
| Stencil 2D, stock | 1.975× → 2.000× | -1.3% | 2.378× → 2.410× | -1.4% |
| MD Grid, small | 2.000× → 1.928× | +3.7% | 1.831× → 1.839× | -0.5% |
| SpMV CRS, small | 1.625× → 1.578× | +3.0% | 1.582× → 1.600× | -1.1% |
| Radix Sort, small | 1.543× → 1.554× | -0.8% | 1.536× → 1.531× | +0.3% |
| Needleman–Wunsch, small | 1.486× → 1.540× | -3.5% | 1.713× → 1.722× | -0.5% |
| MD Grid, large | 1.443× → 1.508× | -4.4% | 1.494× → 1.509× | -1.0% |
| SpMV ELLPACK, small | 1.479× → 1.507× | -1.8% | 1.587× → 1.552× | +2.2% |
| MD KNN, small | 1.536× → 1.485× | +3.4% | 1.311× → 1.303× | +0.6% |
| MD Grid, stock | 1.487× → 1.464× | +1.6% | 1.485× → 1.458× | +1.8% |
| Backprop, small | 1.440× → 1.439× | +0.1% | 1.434× → 1.436× | -0.1% |
| Backprop, stock | 1.429× → 1.427× | +0.1% | 1.427× → 1.425× | +0.1% |
| Backprop, large | 1.421× → 1.422× | -0.1% | 1.421× → 1.421× | 0.0% |
| SpMV ELLPACK, stock | 1.421× → 1.380× | +3.0% | 1.889× → 1.859× | +1.6% |
| Radix Sort, large | 1.381× → 1.377× | +0.3% | 1.367× → 1.390× | -1.6% |
| SpMV ELLPACK, large | 1.265× → 1.321× | -4.2% | 1.419× → 1.442× | -1.6% |
| Stencil 2D, large | 1.293× → 1.310× | -1.3% | 1.528× → 1.534× | -0.4% |
| Stencil 3D, large | 1.313× → 1.303× | +0.8% | 1.312× → 1.313× | -0.1% |
| Radix Sort, stock | 1.253× → 1.257× | -0.3% | 1.292× → 1.285× | +0.6% |
| Merge Sort, small | 1.161× → 1.167× | -0.5% | 1.060× → 1.065× | -0.5% |
| SpMV CRS, large | 1.064× → 1.113× | -4.4% | 1.535× → 1.549× | -0.9% |
| Stencil 2D, small | 1.102× → 1.084× | +1.7% | 2.416× → 2.389× | +1.1% |
| MD KNN, stock | 1.062× → 0.981× | +8.3% | 1.149× → 1.086× | +5.8% |
| MD KNN, large | 1.089× → 0.931× ✓ | +16.9% | 0.995× → 0.850× ✓ | +17.0% |
| Stencil 3D, small | 0.828× → 0.866× ✓ | -4.3% | 1.223× → 1.105× | +10.7% |
| Merge Sort, stock | 0.822× → 0.821× ✓ | +0.1% | 0.809× → 0.810× ✓ | -0.1% |
| Merge Sort, large | 0.777× → 0.775× ✓ | +0.2% | 0.770× → 0.768× ✓ | +0.2% |
| Needleman–Wunsch, stock | 0.767× → 0.767× ✓ | 0.0% | 0.883× → 0.874× ✓ | +1.1% |
| Stencil 3D, stock | 0.714× → 0.720× ✓ | -0.9% | 0.685× → 0.688× ✓ | -0.5% |
| Needleman–Wunsch, large | 0.696× → 0.687× ✓ | +1.4% | 0.787× → 0.791× ✓ | -0.5% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.005× → 10.899× | +1.0% | 15.388× → 15.723× | -2.1% |
| FFT | 9.151× → 9.216× | -0.7% | 9.069× → 9.103× | -0.4% |
| Viterbi | 8.164× → 8.170× | -0.1% | 8.466× → 8.484× | -0.2% |
| FFT Transpose | 6.362× → 6.264× | +1.6% | 6.295× → 6.267× | +0.5% |
| BFS Queue | 3.589× → 3.525× | +1.8% | 3.519× → 3.552× | -0.9% |
| BFS Bulk | 3.035× → 3.053× | -0.6% | 2.630× → 2.682× | -1.9% |
| GEMM Blocked | 2.999× → 2.981× | +0.6% | 2.809× → 2.771× | +1.4% |
| KMP | 2.287× → 2.270× | +0.8% | 2.359× → 2.334× | +1.1% |
| GEMM Cubic | 0.274× → 0.269× ✓ | +1.9% | 0.266× → 0.265× ✓ | +0.5% |

## Compiler evidence

The compiler joins a checked gather fold, its final stores and the next row’s seed transition. It proves that only the row and output cells change. It checks current exclusivity, capacity and disjointness before reusing the output banks. A failed key reenters the ordinary checked path before writing that row. The initial shared outputs and final row retain the ordinary transition.

On valid MD KNN inputs this removes the repeated state transition and separate ownership checks around three stores for each of 93, 254 and 799 interior rows. No source dimensions or kernel names select the rule. A separate single-output example with a nonzero seed, subtraction and either four or six terms demonstrated transfer. Wrong store indices, a skipped row, odd lengths and insufficient input bounds declined.

All 546 selected tests passed. Both program forms matched on 336 MD KNN checks and 20,768 synthetic row cases including invalid keys, short spans, special values and owned or borrowed inputs. Another 50,688 standalone-fold comparisons had unchanged code and outputs. The first standalone check used an obsolete expectation that its object must change, and a synthetic link initially lacked the inline runtime symbol. The corrected checks verified unchanged code and linked the full canonical native runtime.

Timed and profiled loop bytes match each compiled object. The new inner body pays 86 instructions per four keys, including three stack reads, versus 80 and zero previously. The enclosing loop now writes three completed results directly. The stock root grew from 6,028 to 7,660 bytes and the frame from 544 to 720 bytes. The interior body took 94.0–94.7% of stock samples.

Selected before the frozen holdout on supported stock and large gains at both boundaries. The three changed cases gained 9.4% on complete calls and 7.6% at entry. Stock complete improved 1.062× → 0.981× (+8.3%) with a new ratio interval of 0.964× to 1.015×. Large improved 1.089× → 0.931× (+16.9%) and 0.995× → 0.850× (+17.0%) respectively, clearing parity at both boundaries. Small is inconclusive. All other 27 optimization and nine holdout executables were identical within each comparison.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
