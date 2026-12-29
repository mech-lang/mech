# MachSuite timings for Mech `9fdff6e8ed`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `86ead5f6f9` and `9fdff6e8ed` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.832× → 1.768× | +3.6% | 1/30 | 1.953× → 1.898× | +2.9% | 1/30 |
| Frozen holdout | 3.548× → 3.535× | +0.4% | 1/9 | 3.507× → 3.507× | 0.0% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 4.099× → 3.037× | +35.0% | 3.980× → 2.853× | +39.5% |
| Stencil 2D, stock | 2.759× → 2.759× | 0.0% | 3.556× → 3.521× | +1.0% |
| Needleman–Wunsch, small | 2.513× → 2.686× | -6.5% | 3.402× → 3.415× | -0.4% |
| Radix Sort, small | 2.338× → 2.324× | +0.6% | 2.312× → 2.321× | -0.4% |
| MD Grid, stock | 3.206× → 2.287× | +40.2% | 3.177× → 2.277× | +39.5% |
| MD Grid, large | 2.783× → 2.185× | +27.4% | 2.822× → 2.194× | +28.6% |
| Radix Sort, large | 2.120× → 2.119× | 0.0% | 2.189× → 2.181× | +0.4% |
| Stencil 2D, large | 2.061× → 2.052× | +0.4% | 2.427× → 2.429× | -0.1% |
| Merge Sort, small | 1.988× → 2.003× | -0.8% | 1.948× → 1.938× | +0.5% |
| MD KNN, small | 1.956× → 1.970× | -0.7% | 1.777× → 1.761× | +0.9% |
| Radix Sort, stock | 1.969× → 1.970× | -0.1% | 2.056× → 2.047× | +0.4% |
| SpMV ELLPACK, stock | 2.000× → 1.958× | +2.2% | 2.104× → 2.104× | 0.0% |
| Needleman–Wunsch, large | 1.919× → 1.896× | +1.2% | 1.988× → 1.974× | +0.7% |
| Needleman–Wunsch, stock | 1.869× → 1.837× | +1.8% | 2.114× → 2.111× | +0.1% |
| Stencil 3D, large | 1.830× → 1.818× | +0.6% | 1.835× → 1.852× | -0.9% |
| SpMV CRS, stock | 1.720× → 1.703× | +1.0% | 1.382× → 1.422× | -2.8% |
| SpMV ELLPACK, small | 1.634× → 1.691× | -3.4% | 1.586× → 1.585× | +0.1% |
| SpMV ELLPACK, large | 1.676× → 1.687× | -0.7% | 1.539× → 1.604× | -4.0% |
| Backprop, small | 1.648× → 1.656× | -0.5% | 1.650× → 1.659× | -0.5% |
| Backprop, stock | 1.639× → 1.641× | -0.1% | 1.634× → 1.636× | -0.1% |
| Backprop, large | 1.633× → 1.629× | +0.3% | 1.625× → 1.626× | -0.1% |
| Merge Sort, stock | 1.620× → 1.602× | +1.1% | 1.584× → 1.596× | -0.7% |
| SpMV CRS, small | 1.485× → 1.532× | -3.0% | 1.614× → 1.633× | -1.2% |
| Merge Sort, large | 1.494× → 1.477× | +1.1% | 1.483× → 1.469× | +0.9% |
| MD KNN, large | 1.440× → 1.444× | -0.3% | 1.416× → 1.413× | +0.2% |
| MD KNN, stock | 1.371× → 1.361× | +0.7% | 1.476× → 1.502× | -1.7% |
| SpMV CRS, large | 1.650× → 1.354× | +21.9% | 1.546× → 1.581× | -2.2% |
| Stencil 2D, small | 1.162× → 1.162× | 0.0% | 3.056× → 3.028× | +0.9% |
| Stencil 3D, small | 1.076× → 1.060× | +1.5% | 1.621× → 1.567× | +3.5% |
| Stencil 3D, stock | 0.971× → 0.953× ✓ | +1.9% | 0.952× → 0.959× ✓ | -0.7% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.317× → 9.268× | +0.5% | 9.091× → 9.136× | -0.5% |
| Viterbi | 8.647× → 8.678× | -0.4% | 8.619× → 8.575× | +0.5% |
| AES | 8.506× → 8.450× | +0.7% | 9.756× → 9.756× | 0.0% |
| FFT Transpose | 6.457× → 6.454× | 0.0% | 6.392× → 6.540× | -2.3% |
| BFS Queue | 3.614× → 3.568× | +1.3% | 3.612× → 3.560× | +1.5% |
| BFS Bulk | 2.991× → 3.000× | -0.3% | 2.747× → 2.721× | +1.0% |
| GEMM Blocked | 2.960× → 2.963× | -0.1% | 2.796× → 2.809× | -0.4% |
| KMP | 2.297× → 2.270× | +1.2% | 2.175× → 2.184× | -0.4% |
| GEMM Cubic | 0.274× → 0.273× ✓ | +0.3% | 0.272× → 0.270× ✓ | +0.8% |

## Compiler evidence

The compiler keeps ordered floating-point sums live across a sequence of ranges when their bounds are computed without side effects. It proves that both state transitions preserve the cursor, sums and ownership. It validates the immutable arrays once per outer loop and checks each populated range against the shortest initialized stream. On any failed check the original state is available for precise checked execution. The Mech programs, C references and input fixtures are unchanged.

On MD Grid small, stock and large, the number of coordinate descriptor checks in groups of three fell from 1,194 to 95, from 3,964 to 256 and from 15,311 to 801. Recomputing the range counts from each fixture confirmed the same 4,139, 15,722 and 57,691 member visits. The 41-instruction inner body still executes the ordered arithmetic. The stock native function grew from 6,564 to 7,752 bytes and the frame from 528 to 624 bytes. Across two sampling periods, the fraction of samples on stack accesses dropped from 49.3% to 14.0%, 38.8% to 13.4% and 34.1% to 12.9%. Each profiled Mech object matched the timed object by SHA-256.

All 39 cases passed the output checks in original and decoded form. The 363 compiler tests, 4,032 synthetic comparisons and 210 linked MD Grid checks passed. The latter included short inputs, coincident coordinates, empty ranges, invalid counts late in the input, allocation denial and recovery.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.

The compiler change was selected on the 30 optimization cases before the nine holdouts were timed. All six changed results improved with matching Mech entry addresses and positive lower 95% speedup bounds. The other 27 optimization cases and all nine holdouts had identical executables across revisions. The three negative speedup intervals for unchanged optimization executables were small Needleman–Wunsch complete call (−6.5%), large SpMV ELLPACK entry (−4.0%) and large Stencil 3D entry (−0.9%). Large SpMV CRS complete call also showed a +21.9% point estimate with unchanged code. These movements are included in the aggregates. They cannot be attributed to changed instructions. The audit verified all 3,744 scheduled triplets and independently recalculated every point estimate.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
