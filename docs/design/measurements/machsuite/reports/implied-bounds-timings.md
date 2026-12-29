# MachSuite timings for Mech `44ba6586bd`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `3825fed7e5` and `44ba6586bd` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.750× → 1.759× | -0.5% | 1/30 | 1.879× → 1.874× | +0.3% | 1/30 |
| Frozen holdout | 3.713× → 3.703× | +0.3% | 1/9 | 3.776× → 3.788× | -0.3% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.923× → 2.935× | -0.4% | 3.492× → 3.457× | +1.0% |
| MD Grid, small | 2.732× → 2.780× | -1.7% | 2.850× → 2.665× | +6.9% |
| Needleman–Wunsch, small | 2.588× → 2.448× | +5.7% | 3.169× → 3.200× | -1.0% |
| Radix Sort, small | 2.365× → 2.377× | -0.5% | 2.325× → 2.320× | +0.2% |
| MD Grid, stock | 2.120× → 2.159× | -1.8% | 2.110× → 2.073× | +1.8% |
| Radix Sort, large | 2.121× → 2.139× | -0.8% | 2.173× → 2.186× | -0.6% |
| Stencil 2D, large | 2.048× → 2.057× | -0.4% | 2.482× → 2.462× | +0.8% |
| Merge Sort, small | 2.034× → 2.015× | +0.9% | 1.939× → 1.969× | -1.6% |
| SpMV ELLPACK, stock | 1.949× → 2.008× | -2.9% | 1.979× → 1.949× | +1.5% |
| Radix Sort, stock | 1.992× → 2.008× | -0.8% | 2.088× → 2.056× | +1.6% |
| MD KNN, small | 1.876× → 1.927× | -2.6% | 1.750× → 1.766× | -0.9% |
| Needleman–Wunsch, stock | 1.889× → 1.912× | -1.2% | 2.099× → 2.117× | -0.8% |
| MD Grid, large | 1.972× → 1.900× | +3.8% | 1.987× → 1.887× | +5.3% |
| Needleman–Wunsch, large | 1.908× → 1.885× | +1.2% | 1.985× → 1.996× | -0.6% |
| Stencil 3D, large | 1.819× → 1.816× | +0.2% | 1.868× → 1.869× | -0.1% |
| SpMV ELLPACK, small | 1.600× → 1.729× | -7.4% | 1.690× → 1.656× | +2.1% |
| SpMV CRS, stock | 1.818× → 1.705× | +6.6% | 1.387× → 1.449× | -4.2% |
| Backprop, small | 1.646× → 1.648× | -0.1% | 1.581× → 1.602× | -1.3% |
| Backprop, stock | 1.631× → 1.630× | +0.1% | 1.641× → 1.640× | +0.1% |
| Backprop, large | 1.623× → 1.618× | +0.4% | 1.625× → 1.626× | -0.1% |
| SpMV ELLPACK, large | 1.583× → 1.605× | -1.4% | 1.648× → 1.655× | -0.4% |
| Merge Sort, stock | 1.596× → 1.599× | -0.1% | 1.619× → 1.608× | +0.7% |
| SpMV CRS, small | 1.550× → 1.565× | -0.9% | 1.574× → 1.574× | 0.0% |
| Merge Sort, large | 1.523× → 1.528× | -0.4% | 1.492× → 1.497× | -0.4% |
| MD KNN, large | 1.434× → 1.430× | +0.3% | 1.413× → 1.414× | -0.1% |
| MD KNN, stock | 1.372× → 1.396× | -1.8% | 1.489× → 1.546× | -3.7% |
| SpMV CRS, large | 1.298× → 1.332× | -2.6% | 1.597× → 1.568× | +1.8% |
| Stencil 2D, small | 1.183× → 1.231× | -3.9% | 3.149× → 3.119× | +1.0% |
| Stencil 3D, small | 1.030× → 1.038× | -0.8% | 1.461× → 1.474× | -0.9% |
| Stencil 3D, stock | 0.968× → 0.966× ✓ | +0.2% | 0.953× → 0.946× ✓ | +0.7% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 12.272× → 12.466× | -1.6% | 17.466× → 17.716× | -1.4% |
| FFT | 9.419× → 9.526× | -1.1% | 9.283× → 9.220× | +0.7% |
| Viterbi | 8.429× → 8.441× | -0.1% | 8.573× → 8.594× | -0.2% |
| FFT Transpose | 6.607× → 6.594× | +0.2% | 6.556× → 6.503× | +0.8% |
| BFS Queue | 3.738× → 3.757× | -0.5% | 3.619× → 3.648× | -0.8% |
| GEMM Blocked | 3.009× → 2.961× | +1.6% | 2.839× → 2.793× | +1.6% |
| BFS Bulk | 2.996× → 2.935× | +2.1% | 2.718× → 2.775× | -2.1% |
| KMP | 2.250× → 2.220× | +1.4% | 2.237× → 2.236× | 0.0% |
| GEMM Cubic | 0.275× → 0.273× ✓ | +0.4% | 0.274× → 0.278× ✓ | -1.4% |

## Compiler evidence

Commit 44ba6586bd carries proven unsigned bounds across branches whose truth requires both comparisons. It removes overflow checks only where every incoming path implies safety. For all 21 changed optimization cases the input IR before cleanup matched the parent byte for byte. The remaining nine optimization objects were unchanged.

The checked MD Grid path removes seven branches and three high-half multiplications per valid neighbor block. At stock size that is 27,748 overflow checks and 11,892 high-half multiplications. All three sizes retained the same inner floating operations. Large MD Grid improved 3.8% on complete calls and 5.3% on entry. Six improvements across four kernels had paired 95% intervals above zero.

Stock MD KNN entry regressed 3.7% (95% interval −5.6% to −0.8%). Its 32-instruction neighbor loop retains one bound reload and one ordinal subtraction per term. The loop shifted by four bytes with matched entry placement. Neither changed instruction counts nor the profiles identify a definitive cause. The optimization decision retained the gains and recorded this loss before any holdout timing.

All 39 cases matched the reference in original and decoded form. For changed optimization code, 1,562 linked variants matched parent results including failure and recovery behavior. All 365 focused tests passed. Of another 365 tests, 364 passed. The managed unsigned word collection work counter differed for u8 on both the parent and this change in separately built isolated tests. This remains unresolved.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.

The two workers were linked at equal entry addresses for all 42 changed optimization comparisons and all 10 changed holdout comparisons. The audit verified plans, binary and object hashes, raw observations, schedules and point estimates across 3,744 matched timings. No holdout result influenced selection.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
