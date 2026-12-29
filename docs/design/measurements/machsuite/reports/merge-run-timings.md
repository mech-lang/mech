# MachSuite timings for Mech `d3a38ad9eb`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `732d85e000` and `d3a38ad9eb` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 2.486× → 2.259× | +10.0% | 1/30 | 2.761× → 2.504× | +10.3% | 1/30 |
| Frozen holdout | 3.624× → 3.629× | -0.1% | 1/9 | 3.642× → 3.621× | +0.6% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 4.688× → 4.754× | -1.4% | 4.385× → 4.480× | -2.1% |
| Radix Sort, small | 4.192× → 4.197× | -0.1% | 4.236× → 4.299× | -1.5% |
| Radix Sort, large | 4.052× → 4.076× | -0.6% | 4.116× → 4.064× | +1.3% |
| Radix Sort, stock | 3.914× → 3.937× | -0.6% | 3.952× → 3.947× | +0.1% |
| MD Grid, stock | 3.731× → 3.759× | -0.7% | 3.700× → 3.653× | +1.3% |
| SpMV ELLPACK, stock | 3.315× → 3.306× | +0.3% | 3.104× → 3.142× | -1.2% |
| SpMV ELLPACK, large | 3.286× → 3.286× | 0.0% | 4.171× → 4.342× | -3.9% |
| MD Grid, large | 3.288× → 3.282× | +0.2% | 3.275× → 3.266× | +0.3% |
| MD KNN, small | 2.963× → 2.970× | -0.2% | 2.899× → 2.915× | -0.5% |
| Stencil 2D, stock | 2.888× → 2.908× | -0.7% | 3.504× → 3.462× | +1.2% |
| MD KNN, large | 2.702× → 2.740× | -1.4% | 2.666× → 2.695× | -1.1% |
| SpMV ELLPACK, small | 2.711× → 2.682× | +1.1% | 2.896× → 2.896× | 0.0% |
| Needleman–Wunsch, small | 2.549× → 2.568× | -0.7% | 3.417× → 3.366× | +1.5% |
| SpMV CRS, stock | 2.336× → 2.369× | -1.4% | 2.660× → 2.660× | 0.0% |
| MD KNN, stock | 2.303× → 2.332× | -1.2% | 2.688× → 2.676× | +0.4% |
| Merge Sort, small | 5.144× → 2.052× | +150.7% | 5.004× → 1.930× | +159.3% |
| Stencil 2D, large | 2.041× → 2.052× | -0.5% | 2.481× → 2.499× | -0.7% |
| Needleman–Wunsch, large | 1.882× → 1.915× | -1.7% | 1.962× → 2.008× | -2.3% |
| SpMV CRS, small | 1.877× → 1.862× | +0.8% | 2.156× → 2.118× | +1.8% |
| Stencil 3D, large | 1.842× → 1.843× | -0.1% | 1.891× → 1.897× | -0.3% |
| Needleman–Wunsch, stock | 1.856× → 1.837× | +1.0% | 2.122× → 2.118× | +0.2% |
| Backprop, small | 1.688× → 1.698× | -0.6% | 1.671× → 1.659× | +0.7% |
| Backprop, stock | 1.648× → 1.646× | +0.1% | 1.662× → 1.660× | +0.1% |
| Backprop, large | 1.644× → 1.643× | +0.1% | 1.644× → 1.645× | -0.1% |
| Merge Sort, stock | 4.621× → 1.638× | +182.2% | 4.485× → 1.604× | +179.7% |
| SpMV CRS, large | 1.596× → 1.616× | -1.2% | 2.436× → 2.508× | -2.8% |
| Merge Sort, large | 4.268× → 1.477× | +188.9% | 4.265× → 1.468× | +190.4% |
| Stencil 2D, small | 1.112× → 1.150× | -3.2% | 3.056× → 3.111× | -1.8% |
| Stencil 3D, small | 1.047× → 1.079× | -2.9% | 1.472× → 1.486× | -0.9% |
| Stencil 3D, stock | 0.965× → 0.953× ✓ | +1.2% | 0.934× → 0.941× ✓ | -0.7% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 10.506× → 10.862× | -3.3% | 13.972× → 13.422× | +4.1% |
| FFT | 9.395× → 9.285× | +1.2% | 9.142× → 9.191× | -0.5% |
| Viterbi | 8.469× → 8.459× | +0.1% | 8.476× → 8.441× | +0.4% |
| FFT Transpose | 6.569× → 6.516× | +0.8% | 6.448× → 6.337× | +1.8% |
| BFS Queue | 3.645× → 3.730× | -2.3% | 3.605× → 3.648× | -1.2% |
| GEMM Blocked | 2.967× → 2.956× | +0.4% | 2.871× → 2.851× | +0.7% |
| BFS Bulk | 2.956× → 2.948× | +0.3% | 2.710× → 2.710× | 0.0% |
| KMP | 2.201× → 2.172× | +1.4% | 2.131× → 2.127× | +0.2% |
| GEMM Cubic | 0.279× → 0.278× ✓ | +0.4% | 0.270× → 0.270× ✓ | -0.2% |

## Compiler evidence

Merge Sort uses 512, 2,048, and 8,192 elements. The compiler validates initialized source and disjoint writable destination intervals once per admitted merge. The inner body performs two input loads and one output store per element. Only the three Merge Sort cases changed. The other 27 optimization cases and all nine holdouts used byte-identical workers.

All 39 original and decoded cases passed the audited output checks. The 358 focused tests, 6,000 direct comparisons, and 48 linked Merge Sort output and recovery comparisons passed. The direct cases cover signed and unsigned comparisons, alternate tie behavior, changing and invariant limits, shared backing, truncated spans, arithmetic overflow and allocation denial.

Stock Stencil 3D clears both 95% bounds at 0.953× and 0.941×. This comparison used byte-identical Stencil 3D workers on both sides. The fresh baseline also clears both bounds.

The 18-instruction AArch64 merge loop has two stack reloads and takes 51.1–63.1% of sampled execution across the three sizes. The stock root grows from 4,804 to 5,296 code bytes and its stack frame from 336 to 352 bytes.

MD Grid small is now the largest gap at 4.754× complete call and 4.480× compiled entry. The exact-object samples place 28.6–38.6% of MD Grid execution in repeated coordinate reads, comparisons and bounds checks across the three sizes.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
