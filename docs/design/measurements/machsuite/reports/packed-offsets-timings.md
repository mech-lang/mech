# MachSuite timings for Mech `16e1e70b0b`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `8da56f539a` and `16e1e70b0b` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.313× → 1.302× | +0.9% | 5/30 | 1.403× → 1.378× | +1.8% | 5/30 |
| Frozen holdout | 3.558× → 3.574× | -0.4% | 1/9 | 3.503× → 3.508× | -0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.276× → 2.239× | +1.6% | 2.800× → 2.717× | +3.1% |
| MD Grid, small | 2.106× → 2.067× | +1.9% | 2.017× → 2.086× | -3.3% |
| MD Grid, stock | 1.701× → 1.799× | -5.5% | 1.640× → 1.627× | +0.8% |
| Backprop, small | 1.656× → 1.669× | -0.8% | 1.650× → 1.650× | 0.0% |
| MD KNN, small | 1.688× → 1.666× | +1.3% | 1.496× → 1.481× | +1.0% |
| SpMV CRS, stock | 1.696× → 1.648× | +2.9% | 1.427× → 1.340× | +6.5% |
| Radix Sort, small | 1.767× → 1.643× | +7.5% | 1.757× → 1.600× | +9.8% |
| Backprop, stock | 1.640× → 1.641× | 0.0% | 1.646× → 1.646× | 0.0% |
| MD Grid, large | 1.673× → 1.639× | +2.1% | 1.660× → 1.576× | +5.3% |
| Backprop, large | 1.634× → 1.634× | 0.0% | 1.636× → 1.635× | +0.1% |
| SpMV CRS, small | 1.575× → 1.560× | +1.0% | 1.611× → 1.629× | -1.1% |
| SpMV ELLPACK, small | 1.528× → 1.527× | 0.0% | 1.400× → 1.416× | -1.1% |
| SpMV ELLPACK, stock | 1.457× → 1.491× | -2.3% | 1.928× → 1.856× | +3.9% |
| Radix Sort, large | 1.583× → 1.402× | +12.9% | 1.599× → 1.409× | +13.5% |
| Stencil 2D, large | 1.400× → 1.389× | +0.8% | 1.618× → 1.590× | +1.8% |
| Needleman–Wunsch, small | 1.372× → 1.386× | -1.0% | 1.713× → 1.759× | -2.6% |
| Stencil 3D, large | 1.303× → 1.309× | -0.4% | 1.287× → 1.290× | -0.2% |
| Radix Sort, stock | 1.433× → 1.294× | +10.7% | 1.456× → 1.336× | +9.0% |
| SpMV ELLPACK, large | 1.272× → 1.278× | -0.4% | 1.473× → 1.497× | -1.6% |
| SpMV CRS, large | 1.253× → 1.238× | +1.2% | 1.556× → 1.542× | +0.9% |
| Merge Sort, small | 1.148× → 1.157× | -0.8% | 1.099× → 1.078× | +1.9% |
| MD KNN, stock | 1.144× → 1.135× | +0.8% | 1.205× → 1.216× | -0.9% |
| MD KNN, large | 1.130× → 1.120× | +1.0% | 1.080× → 1.093× | -1.2% |
| Stencil 2D, small | 1.000× → 1.091× | -8.4% | 2.528× → 2.345× | +7.8% |
| Stencil 3D, small | 0.931× → 0.939× | -0.8% | 1.263× → 1.197× | +5.5% |
| Merge Sort, stock | 0.832× → 0.829× ✓ | +0.4% | 0.807× → 0.812× ✓ | -0.6% |
| Needleman–Wunsch, stock | 0.794× → 0.786× ✓ | +1.0% | 0.889× → 0.887× ✓ | +0.2% |
| Merge Sort, large | 0.777× → 0.776× ✓ | +0.1% | 0.771× → 0.768× ✓ | +0.3% |
| Stencil 3D, stock | 0.736× → 0.727× ✓ | +1.3% | 0.672× → 0.677× ✓ | -0.7% |
| Needleman–Wunsch, large | 0.697× → 0.696× ✓ | +0.1% | 0.721× → 0.723× ✓ | -0.3% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.343× → 9.259× | +0.9% | 9.434× → 9.245× | +2.0% |
| Viterbi | 8.617× → 8.606× | +0.1% | 8.703× → 8.741× | -0.4% |
| AES | 8.222× → 8.223× | 0.0% | 9.067× → 9.300× | -2.5% |
| FFT Transpose | 6.869× → 6.852× | +0.2% | 6.702× → 6.732× | -0.4% |
| BFS Queue | 3.708× → 3.854× | -3.8% | 3.577× → 3.582× | -0.1% |
| BFS Bulk | 3.058× → 3.084× | -0.9% | 2.741× → 2.711× | +1.1% |
| GEMM Blocked | 2.941× → 2.947× | -0.2% | 2.763× → 2.791× | -1.0% |
| KMP | 2.252× → 2.247× | +0.2% | 2.225× → 2.234× | -0.4% |
| GEMM Cubic | 0.267× → 0.269× ✓ | -0.6% | 0.264× → 0.262× ✓ | +0.6% |

## Compiler evidence

For complete private groups of up to 16 unsigned words, offset addition computes the original vector sums and combines the wraparound masks before committing any stores. An overflowing or partial group starts the regular checked path at the same cursor, retaining the original publication order and failure position.

The compiled Radix Sort offset loop handles 512, 2,048 and 8,192 groups per call at small, stock and large sizes. A continuing 16-word group drops from 105 to 49 instructions, 20 to five branches and eight overflow decisions to one. All 16 additions, loads and stores remain. The loop has no stack accesses. Entry code grows by 148–184 bytes with the same 496-byte frame. Offset processing falls from 14.3–17.4% of samples to 5.9–7.9%. The machine code agrees between the sampled loops and both timing boundaries.

All six changed comparisons have positive 95% speedup intervals. Across three sizes Radix Sort complete calls improved from 1.588× to 1.439× (+10.3%) and compiled entry from 1.600× to 1.444× (+10.7%). The other 27 optimization cases and all nine holdouts used identical binaries. Small Stencil 3D complete calls at 0.939× have an upper confidence bound of 1.016× and do not count as a strict win. Selection preceded holdout qualification.

All 380 focused tests, 8,064 linked offset comparisons and 444 linked recovery comparisons passed. The probes cover partial and full groups, maximum values, overflows at every position and allocation denial. Original and decoded entries agree. All 3,744 scheduled measurement triplets passed verification.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
