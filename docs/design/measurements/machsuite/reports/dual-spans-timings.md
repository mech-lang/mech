# MachSuite timings for Mech `7f58cc610b`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `4fc47b3ecd` and `7f58cc610b` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.425× → 1.376× | +3.5% | 6/30 | 1.508× → 1.459× | +3.3% | 5/30 |
| Frozen holdout | 3.690× → 3.673× | +0.5% | 1/9 | 3.709× → 3.714× | -0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.379× → 2.380× | 0.0% | 2.783× → 2.742× | +1.5% |
| SpMV ELLPACK, large | 2.189× → 2.105× | +4.0% | 1.387× → 1.381× | +0.4% |
| MD Grid, small | 2.145× → 2.104× | +2.0% | 2.064× → 2.028× | +1.8% |
| Radix Sort, small | 2.018× → 2.020× | -0.1% | 2.002× → 2.020× | -0.9% |
| Radix Sort, large | 1.839× → 1.841× | -0.1% | 1.860× → 1.861× | 0.0% |
| MD KNN, small | 1.725× → 1.754× | -1.7% | 1.562× → 1.594× | -2.0% |
| MD Grid, stock | 1.757× → 1.738× | +1.1% | 1.639× → 1.724× | -4.9% |
| Radix Sort, stock | 1.702× → 1.710× | -0.4% | 1.799× → 1.784× | +0.8% |
| SpMV CRS, small | 1.622× → 1.672× | -3.0% | 1.554× → 1.572× | -1.1% |
| MD Grid, large | 1.680× → 1.671× | +0.5% | 1.620× → 1.668× | -2.9% |
| Backprop, small | 1.653× → 1.651× | +0.1% | 1.648× → 1.648× | 0.0% |
| Backprop, stock | 1.639× → 1.640× | -0.1% | 1.644× → 1.644× | 0.0% |
| Backprop, large | 1.633× → 1.633× | 0.0% | 1.633× → 1.635× | -0.1% |
| SpMV CRS, stock | 1.699× → 1.601× | +6.1% | 1.400× → 1.380× | +1.5% |
| SpMV ELLPACK, small | 1.610× → 1.583× | +1.7% | 1.667× → 1.685× | -1.1% |
| SpMV CRS, large | 1.265× → 1.529× | -17.3% | 1.596× → 1.553× | +2.7% |
| SpMV ELLPACK, stock | 1.521× → 1.496× | +1.7% | 2.991× → 2.952× | +1.3% |
| Needleman–Wunsch, small | 1.387× → 1.403× | -1.2% | 1.749× → 1.731× | +1.1% |
| Stencil 2D, large | 1.377× → 1.372× | +0.4% | 1.618× → 1.596× | +1.3% |
| Stencil 3D, large | 1.319× → 1.316× | +0.2% | 1.300× → 1.302× | -0.1% |
| MD KNN, large | 1.221× → 1.194× | +2.3% | 1.121× → 1.120× | +0.1% |
| MD KNN, stock | 1.185× → 1.188× | -0.2% | 1.386× → 1.383× | +0.2% |
| Merge Sort, small | 1.482× → 1.158× | +28.0% | 1.372× → 1.092× | +25.6% |
| Stencil 2D, small | 1.077× → 1.058× | +1.8% | 2.326× → 2.379× | -2.2% |
| Stencil 3D, small | 0.919× → 0.846× ✓ | +8.7% | 1.237× → 1.184× | +4.4% |
| Merge Sort, stock | 1.186× → 0.840× ✓ | +41.1% | 1.163× → 0.817× ✓ | +42.4% |
| Needleman–Wunsch, stock | 0.788× → 0.787× ✓ | +0.2% | 0.889× → 0.886× ✓ | +0.4% |
| Merge Sort, large | 1.161× → 0.776× ✓ | +49.6% | 1.154× → 0.772× ✓ | +49.4% |
| Stencil 3D, stock | 0.741× → 0.735× ✓ | +0.9% | 0.664× → 0.682× ✓ | -2.7% |
| Needleman–Wunsch, large | 0.700× → 0.700× ✓ | 0.0% | 0.737× → 0.735× ✓ | +0.3% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 12.335× → 12.500× | -1.3% | 15.499× → 15.444× | +0.4% |
| FFT | 9.353× → 9.208× | +1.6% | 9.321× → 9.335× | -0.1% |
| Viterbi | 8.579× → 8.578× | 0.0% | 8.735× → 8.712× | +0.3% |
| FFT Transpose | 6.584× → 6.510× | +1.1% | 6.503× → 6.425× | +1.2% |
| BFS Queue | 3.672× → 3.649× | +0.6% | 3.691× → 3.695× | -0.1% |
| GEMM Blocked | 2.901× → 2.910× | -0.3% | 2.787× → 2.798× | -0.4% |
| BFS Bulk | 2.987× → 2.896× | +3.1% | 2.635× → 2.687× | -1.9% |
| KMP | 2.257× → 2.252× | +0.2% | 2.237× → 2.236× | 0.0% |
| GEMM Cubic | 0.271× → 0.274× ✓ | -0.8% | 0.267× → 0.268× ✓ | -0.5% |

## Compiler evidence

The compiler stages two consecutive reflected spans only after proving the entire private region disjoint, both groups complete, and all intermediate state unobservable. The two choices have independent cursor dependencies and share loop control. A final unpaired span uses the existing single-range path. Borrowed or overlapping views and incomplete spans retain checked execution.

The new AArch64 loop uses 26 instructions for two outputs with no stack reads. Two previous single selections used 36 instructions, including four stack reads. The output cell counts covered by paired selections are 3,584, 18,432 and 90,112 at small, stock and large. In two profiles per size, paired selections accounted for 54.7–65.0% of samples. Both linked boundaries and the sampled functions matched the selection code in the objects. Code grew 308 bytes to 5,948 bytes. The frame stayed at 400 bytes.

The three changed cases improved from 1.268× to 0.911× C (+39.3%) on complete calls and from 1.226× to 0.883× (+38.8%) on compiled entry. All six speedup intervals exclude zero. Stock and large Merge Sort cleared the individual parity threshold at both boundaries. Small still needs work at 1.158× complete and 1.092× entry. All 27 other optimization cases and nine frozen holdouts had identical executables at both boundaries. Selection preceded holdout qualification.

All 378 focused tests passed, including two independently advancing selections with signed extrema, ties and guard cells. The 16,320 additional native comparisons and 48 linked recovery checks agreed on both original and decoded programs. All 3,744 scheduled triplets and both input sets passed verification.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
