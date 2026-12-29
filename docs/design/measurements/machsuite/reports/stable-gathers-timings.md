# MachSuite timings for Mech `373fe61225`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `7916521099` and `373fe61225` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.267× → 1.265× | +0.1% | 6/30 | 1.361× → 1.353× | +0.6% | 5/30 |
| Frozen holdout | 3.553× → 3.547× | +0.2% | 1/9 | 3.560× → 3.538× | +0.6% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.108× → 2.101× | +0.3% | 2.618× → 2.542× | +3.0% |
| MD Grid, small | 1.880× → 1.994× | -5.7% | 1.924× → 2.151× | -10.5% |
| SpMV CRS, stock | 2.093× → 1.992× | +5.1% | 1.910× → 1.800× | +6.1% |
| SpMV CRS, small | 1.576× → 1.653× | -4.6% | 1.611× → 1.518× | +6.1% |
| Radix Sort, small | 1.601× → 1.596× | +0.3% | 1.566× → 1.572× | -0.4% |
| SpMV ELLPACK, small | 1.583× → 1.569× | +0.9% | 1.491× → 1.526× | -2.3% |
| MD KNN, small | 1.591× → 1.535× | +3.6% | 1.474× → 1.376× | +7.1% |
| MD Grid, stock | 1.520× → 1.494× | +1.8% | 1.409× → 1.545× | -8.7% |
| Backprop, large | 1.479× → 1.481× | -0.2% | 1.421× → 1.420× | +0.1% |
| Backprop, small | 1.437× → 1.442× | -0.4% | 1.434× → 1.430× | +0.3% |
| Needleman–Wunsch, small | 1.418× → 1.434× | -1.1% | 1.757× → 1.766× | -0.5% |
| Backprop, stock | 1.427× → 1.426× | +0.1% | 1.429× → 1.426× | +0.2% |
| SpMV ELLPACK, stock | 1.446× → 1.395× | +3.6% | 1.807× → 1.779× | +1.6% |
| MD Grid, large | 1.436× → 1.391× | +3.2% | 1.469× → 1.511× | -2.8% |
| Radix Sort, large | 1.391× → 1.381× | +0.8% | 1.380× → 1.387× | -0.5% |
| Stencil 2D, large | 1.385× → 1.378× | +0.5% | 1.600× → 1.600× | 0.0% |
| Stencil 3D, large | 1.301× → 1.337× | -2.7% | 1.305× → 1.296× | +0.7% |
| Radix Sort, stock | 1.264× → 1.274× | -0.8% | 1.310× → 1.306× | +0.4% |
| SpMV ELLPACK, large | 1.220× → 1.251× | -2.5% | 1.447× → 1.441× | +0.4% |
| SpMV CRS, large | 1.123× → 1.197× | -6.2% | 1.601× → 1.496× | +7.0% |
| Merge Sort, small | 1.196× → 1.176× | +1.8% | 1.095× → 1.062× | +3.1% |
| Stencil 2D, small | 1.057× → 1.122× | -5.9% | 2.527× → 2.528× | 0.0% |
| MD KNN, stock | 1.142× → 1.083× | +5.5% | 1.207× → 1.185× | +1.9% |
| MD KNN, large | 1.148× → 1.029× | +11.5% | 1.091× → 1.036× | +5.4% |
| Stencil 3D, small | 0.908× → 0.908× ✓ | 0.0% | 1.184× → 1.132× | +4.6% |
| Merge Sort, stock | 0.831× → 0.837× ✓ | -0.6% | 0.807× → 0.803× ✓ | +0.5% |
| Needleman–Wunsch, stock | 0.789× → 0.797× ✓ | -1.0% | 0.884× → 0.893× ✓ | -1.0% |
| Merge Sort, large | 0.772× → 0.776× ✓ | -0.5% | 0.770× → 0.770× ✓ | 0.0% |
| Stencil 3D, stock | 0.724× → 0.735× ✓ | -1.5% | 0.683× → 0.680× ✓ | +0.5% |
| Needleman–Wunsch, large | 0.699× → 0.702× ✓ | -0.4% | 0.722× → 0.726× ✓ | -0.6% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.351× → 9.361× | -0.1% | 9.375× → 9.368× | +0.1% |
| Viterbi | 8.631× → 8.628× | 0.0% | 8.661× → 8.647× | +0.2% |
| AES | 8.277× → 8.223× | +0.7% | 9.954× → 9.704× | +2.6% |
| FFT Transpose | 6.796× → 6.755× | +0.6% | 6.698× → 6.731× | -0.5% |
| BFS Queue | 3.721× → 3.590× | +3.6% | 3.676× → 3.578× | +2.8% |
| BFS Bulk | 2.965× → 3.048× | -2.7% | 2.714× → 2.739× | -0.9% |
| GEMM Blocked | 2.934× → 2.947× | -0.4% | 2.774× → 2.762× | +0.4% |
| KMP | 2.246× → 2.245× | 0.0% | 2.292× → 2.267× | +1.1% |
| GEMM Cubic | 0.273× → 0.274× ✓ | -0.2% | 0.267× → 0.268× ✓ | -0.2% |

## Compiler evidence

The compact compiler checks immutable vector descriptors once per invocation for gathers with a fixed upper extent. Admission requires direct inputs with no redefinition on any edge. The row ordinal must fit the key table and every row-dependent read. This proves the checked multiply and add. Runtime checks still cover cursor, tag, every key and each source span. An invalid guard resumes ordinary checked Mech with the original state. Entry validation reads no payload and executes within both timing boundaries.

Across 95, 256 and 801 rows the successful path from the cursor test to the first SIMD iteration falls from 112 instructions and 21 stack references per row to 35 instructions and five references. The arithmetic loop still takes 45 instructions for two neighbors, with no spills. Its instruction words and the guard path matched each timed binary and profile for its respective build. The stack frame falls from 624 to 576 bytes. The stock guard share fell from 13.0–13.3% to 3.5–4.0% of entry samples. These are path counts and sampling shares, separate from timing.

The three MD KNN sizes together improved from 1.278× to 1.196× (+6.8%) on complete calls and 1.248× to 1.191× (+4.8%) on entry. Both large comparisons, stock complete and small entry improved with positive 95% speedup intervals. Small complete (+3.6%) and stock entry (+1.9%) were inconclusive. Large complete is still 1.029× with a 95% interval of 1.017× to 1.049×. No MD KNN size has cleared strict parity.

The 27 other optimization cases are byte-identical at both boundaries. Their measured complete-call movement of −0.6% is included in the overall result. The compiler decision was frozen before measuring the nine holdouts, which also have unchanged binaries.

All 384 focused tests passed. The 11,776 direct comparisons across 16 original and decoded variants cover short descriptors, partial ranges, arithmetic overflow, invalid keys, aliasing, nonfinite values, zero seeds, rejection and failure origins. A further 336 linked checks on all three sizes cover allocation denial, recovery and output accounting. All 39 cases matched strict Clang in original and decoded form. The audit verified all 3,744 triplets.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
