# MachSuite timings for Mech `fcbc47fc61`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `2c07edc22f` and `fcbc47fc61` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.783× → 1.721× | +3.6% | 2/30 | 1.864× → 1.831× | +1.8% | 1/30 |
| Frozen holdout | 3.666× → 3.676× | -0.3% | 1/9 | 3.677× → 3.678× | 0.0% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 2.927× → 2.841× | +3.1% | 2.716× → 2.782× | -2.4% |
| Stencil 2D, stock | 2.973× → 2.722× | +9.2% | 3.548× → 3.200× | +10.9% |
| Needleman–Wunsch, small | 2.473× → 2.490× | -0.7% | 3.228× → 3.316× | -2.6% |
| Radix Sort, small | 2.325× → 2.328× | -0.1% | 2.339× → 2.288× | +2.2% |
| Radix Sort, large | 2.141× → 2.137× | +0.2% | 2.153× → 2.146× | +0.3% |
| MD Grid, stock | 2.080× → 2.114× | -1.6% | 1.989× → 2.043× | -2.6% |
| SpMV ELLPACK, stock | 1.991× → 2.070× | -3.8% | 1.980× → 1.949× | +1.6% |
| Merge Sort, small | 2.015× → 2.006× | +0.5% | 1.926× → 1.935× | -0.5% |
| Radix Sort, stock | 1.989× → 2.003× | -0.7% | 2.029× → 2.038× | -0.5% |
| MD KNN, small | 1.906× → 1.927× | -1.1% | 1.679× → 1.703× | -1.4% |
| Needleman–Wunsch, stock | 1.915× → 1.914× | 0.0% | 2.130× → 2.147× | -0.8% |
| Needleman–Wunsch, large | 1.906× → 1.895× | +0.6% | 1.971× → 1.967× | +0.2% |
| MD Grid, large | 1.961× → 1.888× | +3.9% | 1.969× → 1.958× | +0.6% |
| Stencil 2D, large | 2.098× → 1.804× | +16.3% | 2.452× → 2.094× | +17.1% |
| SpMV CRS, stock | 1.727× → 1.760× | -1.9% | 1.370× → 1.380× | -0.7% |
| SpMV CRS, small | 1.688× → 1.719× | -1.8% | 1.508× → 1.584× | -4.8% |
| SpMV ELLPACK, small | 1.780× → 1.707× | +4.3% | 1.656× → 1.587× | +4.3% |
| Backprop, small | 1.667× → 1.685× | -1.1% | 1.657× → 1.660× | -0.2% |
| Backprop, stock | 1.651× → 1.656× | -0.3% | 1.634× → 1.646× | -0.8% |
| Backprop, large | 1.626× → 1.624× | +0.1% | 1.639× → 1.638× | +0.1% |
| SpMV ELLPACK, large | 1.645× → 1.618× | +1.7% | 1.652× → 1.633× | +1.2% |
| Merge Sort, stock | 1.600× → 1.606× | -0.4% | 1.590× → 1.591× | -0.1% |
| Stencil 3D, large | 1.857× → 1.547× | +20.0% | 1.921× → 1.599× | +20.1% |
| Merge Sort, large | 1.472× → 1.475× | -0.2% | 1.468× → 1.470× | -0.1% |
| MD KNN, large | 1.395× → 1.398× | -0.1% | 1.344× → 1.362× | -1.3% |
| MD KNN, stock | 1.332× → 1.359× | -2.0% | 1.470× → 1.467× | +0.2% |
| SpMV CRS, large | 1.602× → 1.243× | +28.9% | 1.607× → 1.666× | -3.6% |
| Stencil 2D, small | 1.301× → 1.146× | +13.5% | 3.086× → 2.938× | +5.0% |
| Stencil 3D, small | 1.069× → 0.908× ✓ | +17.8% | 1.507× → 1.493× | +0.9% |
| Stencil 3D, stock | 0.977× → 0.862× ✓ | +13.4% | 0.954× → 0.821× ✓ | +16.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 12.125× → 12.167× | -0.3% | 15.000× → 15.168× | -1.1% |
| FFT | 9.329× → 9.336× | -0.1% | 8.983× → 9.041× | -0.6% |
| Viterbi | 8.464× → 8.471× | -0.1% | 8.561× → 8.544× | +0.2% |
| FFT Transpose | 6.448× → 6.395× | +0.8% | 6.381× → 6.308× | +1.1% |
| BFS Queue | 3.674× → 3.693× | -0.5% | 3.651× → 3.627× | +0.7% |
| BFS Bulk | 2.911× → 3.053× | -4.7% | 2.754× → 2.781× | -0.9% |
| GEMM Blocked | 2.927× → 2.892× | +1.2% | 2.802× → 2.791× | +0.4% |
| KMP | 2.247× → 2.224× | +1.0% | 2.194× → 2.197× | -0.1% |
| GEMM Cubic | 0.275× → 0.275× ✓ | +0.2% | 0.270× → 0.269× ✓ | +0.4% |

## Compiler evidence

Commit fcbc47fc61 checks each 16-cell group while packing signed integer inputs. Once a proven magnitude is strictly below i32::MAX, saturating to either endpoint still guarantees rejection for every value outside the narrower type. The SIMD comparison uses unsigned absolute magnitudes so i32::MIN cannot pass. Wider admissible ranges, short inputs, remaining elements and unsupported targets keep the wide check. Inputs, output widths, arithmetic and failure recovery are unchanged.

On Apple M3 the scan takes 26 instructions per 16 elements, previously 60. The pair instructions carry raw bits without floating-point conversion. In two diagnostic sampling runs the scan fell from 43.9% to 27.7% of stock Stencil 2D numerical function samples and from 43.2% to 27.7% on stock Stencil 3D. All six matched the numerical function bytes in both measured workers. The 2D arithmetic loop still takes 45 instructions per four full interior outputs against 27 in Clang, which uses eight integer multiply-accumulates.

The six stencil cases improved from 1.583× to 1.377× complete (+15.0%) and 2.050× to 1.838× at entry (+11.5%). All six complete-call improvements and four entry improvements have paired 95% intervals above zero. Small Stencil 3D crossed complete-call parity at 0.908× (95% interval 0.866×–0.959×). Its compiled entry remains above parity. The 24 unchanged optimization cases and nine holdouts retain identical binaries within each comparison. The +28.9% complete-call estimate for large SpMV CRS is timing variation on an unchanged executable and is included in the overall mean.

All 365 focused tests passed, including 2,618 generated scan checks with signed extrema, sentinel positions and short tails. The 976 linked failure and recovery comparisons include each source and decoded stencil at all three sizes. All 39 cases match their reference outputs at both boundaries. A wider test in the previous unsigned-bound experiment exposed a separate managed word-collection work-counter mismatch, reproduced on its parent and still open.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.

The first relink stopped before sampling because stock Stencil 3D complete had page offset zero. A full page of padding preserves that offset with a nonempty linker symbol. The original preflight log and both harness versions are archived. All 12 changed comparisons matched both the entry address and the numerical function address. The audit verified 3,744 matched triplets, worker digests, raw schedules and point estimates. Selection was frozen before holdout qualification.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
