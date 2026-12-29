# MachSuite timings for Mech `3825fed7e5`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `9fdff6e8ed` and `3825fed7e5` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.764× → 1.764× | 0.0% | 1/30 | 1.894× → 1.883× | +0.6% | 1/30 |
| Frozen holdout | 3.564× → 3.536× | +0.8% | 1/9 | 3.579× → 3.500× | +2.3% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.966× → 2.973× | -0.2% | 3.424× → 3.424× | 0.0% |
| MD Grid, small | 2.966× → 2.747× | +8.0% | 2.862× → 2.848× | +0.5% |
| Needleman–Wunsch, small | 2.595× → 2.562× | +1.3% | 3.486× → 3.444× | +1.2% |
| Radix Sort, small | 2.346× → 2.334× | +0.5% | 2.319× → 2.347× | -1.2% |
| MD Grid, stock | 2.349× → 2.167× | +8.4% | 2.183× → 2.082× | +4.9% |
| Radix Sort, large | 2.118× → 2.124× | -0.3% | 2.175× → 2.167× | +0.4% |
| MD Grid, large | 2.186× → 2.046× | +6.8% | 2.133× → 2.051× | +4.0% |
| Merge Sort, small | 2.009× → 2.003× | +0.3% | 1.932× → 1.966× | -1.7% |
| Stencil 2D, large | 1.987× → 2.002× | -0.7% | 2.424× → 2.424× | 0.0% |
| Radix Sort, stock | 1.997× → 1.987× | +0.5% | 2.063× → 2.067× | -0.2% |
| SpMV ELLPACK, stock | 1.949× → 1.957× | -0.4% | 1.929× → 1.928× | 0.0% |
| MD KNN, small | 1.908× → 1.908× | 0.0% | 1.723× → 1.708× | +0.9% |
| Needleman–Wunsch, large | 1.879× → 1.896× | -0.9% | 2.006× → 2.015× | -0.5% |
| Needleman–Wunsch, stock | 1.828× → 1.843× | -0.8% | 2.115× → 2.102× | +0.6% |
| Stencil 3D, large | 1.818× → 1.820× | -0.1% | 1.831× → 1.819× | +0.7% |
| SpMV CRS, stock | 1.672× → 1.770× | -5.5% | 1.470× → 1.400× | +5.0% |
| SpMV ELLPACK, small | 1.812× → 1.740× | +4.1% | 1.754× → 1.684× | +4.2% |
| Backprop, small | 1.677× → 1.675× | +0.1% | 1.675× → 1.675× | 0.0% |
| Backprop, stock | 1.648× → 1.647× | +0.1% | 1.654× → 1.657× | -0.2% |
| Merge Sort, stock | 1.619× → 1.634× | -0.9% | 1.597× → 1.605× | -0.5% |
| Backprop, large | 1.630× → 1.633× | -0.2% | 1.655× → 1.660× | -0.3% |
| SpMV ELLPACK, large | 1.560× → 1.598× | -2.4% | 1.574× → 1.580× | -0.4% |
| SpMV CRS, small | 1.472× → 1.500× | -1.9% | 1.611× → 1.556× | +3.6% |
| Merge Sort, large | 1.477× → 1.478× | -0.1% | 1.465× → 1.467× | -0.1% |
| SpMV CRS, large | 1.272× → 1.451× | -12.3% | 1.616× → 1.623× | -0.5% |
| MD KNN, large | 1.435× → 1.433× | +0.1% | 1.430× → 1.430× | 0.0% |
| MD KNN, stock | 1.377× → 1.394× | -1.2% | 1.485× → 1.518× | -2.1% |
| Stencil 2D, small | 1.180× → 1.151× | +2.5% | 3.056× → 3.111× | -1.8% |
| Stencil 3D, small | 1.093× → 1.094× | 0.0% | 1.500× → 1.474× | +1.8% |
| Stencil 3D, stock | 0.955× → 0.968× ✓ | -1.4% | 0.947× → 0.944× ✓ | +0.4% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.200× → 9.093× | +1.2% | 9.160× → 9.080× | +0.9% |
| Viterbi | 8.364× → 8.322× | +0.5% | 8.361× → 8.272× | +1.1% |
| AES | 8.274× → 8.274× | 0.0% | 10.370× → 9.963× | +4.1% |
| FFT Transpose | 6.830× → 6.847× | -0.2% | 6.590× → 6.553× | +0.6% |
| BFS Queue | 3.798× → 3.681× | +3.2% | 3.718× → 3.435× | +8.2% |
| GEMM Blocked | 3.002× → 3.018× | -0.5% | 2.896× → 2.851× | +1.6% |
| BFS Bulk | 3.049× → 3.009× | +1.3% | 2.752× → 2.721× | +1.1% |
| KMP | 2.221× → 2.174× | +2.2% | 2.243× → 2.197× | +2.1% |
| GEMM Cubic | 0.276× → 0.277× ✓ | -0.3% | 0.277× → 0.275× ✓ | +1.0% |

## Compiler evidence

Ordered folds now load floating-point stream values directly into floating-point registers. A comparison tree made entirely of one Boolean connective branches on the first decisive comparison if both arms are independent of the intermediate conditions. All required span checks, the source arithmetic and the original predicates are preserved. Mixed predicates and arithmetic prefixes retain ordinary scalar evaluation. No input or benchmark source changed.

Disassembly and the unchanged fixtures show that the common MD Grid update path fell from 41 to 30 instructions and the coincident path from 20 to 13. The stock case used 16,234 comparisons, down from 47,166. Three integer-to-floating moves disappeared per visit. The small, stock and large inner loops execute approximately 26.9% fewer instructions, calculated by counting the emitted branch paths and classifying the actual coordinate values. The measured stock root shrank from 7,752 to 7,744 bytes and its stack frame remained 624 bytes.

The large case improved by 6.8% complete (95% interval +1.3% to +8.8%) and 4.0% at entry (+0.8% to +13.2%). All six affected point estimates moved in the same direction. Small and stock intervals include no change. The other 27 optimization cases and all nine holdout cases had byte-identical executables. Large SpMV CRS recorded a 12.3% complete-call loss on unchanged code with a −25.3% to +8.8% speedup interval. Its samples remain in the aggregate. This comparison uses a fresh baseline. The decision was recorded before timing the holdout.

All 39 cases matched their required outputs in original and decoded form. The 364 compiler tests, 6,720 synthetic comparison checks and 210 linked MD Grid checks passed. An early mixed-predicate test failed to parse on the baseline. The fixture was corrected before qualification. All 3,744 planned triplets were retained and all point estimates were independently recomputed. The six changed comparisons used matching Mech entry addresses.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
