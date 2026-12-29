# MachSuite timings for Mech `884206a66c`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `e6c5107c5c` and `884206a66c` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.226× → 1.231× | -0.4% | 7/30 | 1.303× → 1.287× | +1.2% | 6/30 |
| Frozen holdout | 3.124× → 3.143× | -0.6% | 1/9 | 3.076× → 3.062× | +0.4% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 1.975× → 1.988× | -0.6% | 2.444× → 2.452× | -0.3% |
| SpMV ELLPACK, stock | 2.032× → 1.959× | +3.7% | 2.926× → 2.815× | +4.0% |
| SpMV CRS, stock | 1.999× → 1.883× | +6.2% | 1.317× → 1.299× | +1.4% |
| MD Grid, small | 1.734× → 1.805× | -4.0% | 1.726× → 1.740× | -0.8% |
| SpMV ELLPACK, small | 1.710× → 1.658× | +3.1% | 1.672× → 1.758× | -4.9% |
| SpMV CRS, small | 1.579× → 1.652× | -4.4% | 1.459× → 1.492× | -2.2% |
| MD KNN, small | 1.609× → 1.601× | +0.5% | 1.383× → 1.451× | -4.7% |
| Needleman–Wunsch, small | 1.630× → 1.519× | +7.3% | 1.751× → 1.736× | +0.9% |
| Radix Sort, small | 1.512× → 1.503× | +0.5% | 1.467× → 1.452× | +1.0% |
| MD Grid, large | 1.422× → 1.433× | -0.8% | 1.398× → 1.358× | +2.9% |
| SpMV ELLPACK, large | 1.438× → 1.427× | +0.8% | 1.948× → 1.480× | +31.6% |
| Backprop, large | 1.073× → 1.350× | -20.5% | 1.046× → 1.046× | 0.0% |
| Stencil 3D, large | 1.313× → 1.346× | -2.5% | 1.303× → 1.302× | +0.1% |
| MD Grid, stock | 1.432× → 1.326× | +8.0% | 1.304× → 1.400× | -6.8% |
| Stencil 2D, large | 1.318× → 1.320× | -0.1% | 1.569× → 1.548× | +1.4% |
| Radix Sort, large | 1.327× → 1.312× | +1.1% | 1.328× → 1.327× | +0.1% |
| SpMV CRS, large | 1.191× → 1.200× | -0.8% | 1.419× → 1.446× | -1.9% |
| Merge Sort, small | 1.165× → 1.188× | -2.0% | 1.089× → 1.083× | +0.5% |
| Radix Sort, stock | 1.178× → 1.180× | -0.2% | 1.226× → 1.212× | +1.1% |
| Backprop, small | 1.104× → 1.119× | -1.4% | 1.374× → 1.102× | +24.7% |
| Stencil 2D, small | 1.091× → 1.109× | -1.7% | 2.154× → 2.257× | -4.6% |
| Backprop, stock | 1.052× → 1.050× | +0.2% | 1.059× → 1.059× | -0.1% |
| MD KNN, stock | 1.009× → 1.025× | -1.6% | 1.032× → 1.035× | -0.3% |
| MD KNN, large | 0.935× → 0.930× ✓ | +0.6% | 0.902× → 0.893× ✓ | +1.0% |
| Stencil 3D, small | 0.831× → 0.845× ✓ | -1.7% | 1.179× → 1.180× | 0.0% |
| Merge Sort, stock | 0.830× → 0.830× ✓ | +0.1% | 0.806× → 0.814× ✓ | -0.9% |
| Needleman–Wunsch, stock | 0.796× → 0.793× ✓ | +0.3% | 0.879× → 0.883× ✓ | -0.4% |
| Merge Sort, large | 0.782× → 0.778× ✓ | +0.5% | 0.771× → 0.773× ✓ | -0.3% |
| Stencil 3D, stock | 0.730× → 0.728× ✓ | +0.2% | 0.705× → 0.691× ✓ | +2.1% |
| Needleman–Wunsch, large | 0.690× → 0.690× ✓ | 0.0% | 0.793× → 0.797× ✓ | -0.5% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.078× → 9.308× | -2.5% | 9.161× → 9.259× | -1.1% |
| Viterbi | 8.533× → 8.486× | +0.6% | 8.493× → 8.439× | +0.6% |
| AES | 7.996× → 7.997× | 0.0% | 8.871× → 8.682× | +2.2% |
| FFT Transpose | 6.316× → 6.338× | -0.3% | 6.339× → 6.317× | +0.4% |
| BFS Queue | 2.797× → 2.868× | -2.5% | 2.450× → 2.464× | -0.5% |
| GEMM Blocked | 2.419× → 2.415× | +0.1% | 2.278× → 2.269× | +0.4% |
| BFS Bulk | 2.332× → 2.332× | 0.0% | 2.172× → 2.167× | +0.2% |
| KMP | 1.710× → 1.704× | +0.3% | 1.746× → 1.714× | +1.8% |
| GEMM Cubic | 0.268× → 0.271× ✓ | -1.1% | 0.266× → 0.266× ✓ | 0.0% |

## Compiler evidence

The macOS AArch64 compact compiler selects the integer padding test only for short suffixes whose declared working set exceeds 128 KiB. The integer test branches on the raw OR and reuses the suffix keys when the ordinary gather is needed. The other fixed rows still emit the existing vector test. No Mech source, fixtures, numerical operations or timing boundaries changed.

Large ELLPACK is the single changed optimization case. Compiled entry improved 1.948× → 1.480× C (+31.6%, paired 95% speedup interval +18.4% to +47.3%). The gain kept its sign in all four 12-block quarters. Complete call moved 1.438× → 1.427× (+0.8%, −4.7% to +7.3%). At the two additional fixed addresses, compiled entry estimated +45.0% and −26.5%. Complete calls estimated +18.6% and −7.8%. The second address regressed at both boundaries. Keep those losses open.

The new path removes one separate comparison per row relative to the broad integer trial. Compared with the published parent, it removes the SIMD-to-integer transfer and reuses three pairs of keys on the ordinary path. Reached row instructions increase from 54,034 to 59,512. Branches, indirect reads and all ordered arithmetic counts are unchanged.

All 628 focused release tests, 121,216 direct cases and 1,356 linked recovery checks passed. All 39 original and decoded cases qualified. The selected change leaves 29 optimization programs and all nine holdouts byte-identical. Selection used the optimization evidence and was frozen before holdout qualification and timing.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

A diagnostic sampler relink moved the large numerical helper. The samples are excluded from attribution. The timing comparisons and executed instruction count use the verified bytes in the matched timing workers.

## Sparse row instructions and placement diagnostics

The fixed loop tests short suffixes over raw 64-bit words in integer registers. A nonzero record enters the checked gather with the same loaded keys. The weights and arithmetic are unchanged. The loop eliminates the SIMD-to-integer test and the three suffix-key pair reloads on the unpadded path. The short-suffix guard uses more load and OR instructions. Longer fixed suffixes retain the vector test. The declared working-set sizes for small, stock and large are 43,472, 86,944 and 173,888 bytes. The integer path is selected above 128 KiB, the performance-core L1 data-cache capacity on the benchmark machine. The final raw OR now branches directly, removing one instruction per reached row relative to the preceding integer version. Only large ELLPACK changes here.

| Size | Reached row instructions | Branches | Indirect reads |
| --- | ---: | ---: | ---: |
| Large | 54,034 → 59,512 | 7,065 → 7,065 | 4,852 |

The counts use the actual emitted row branches and fixture values. Root and numerical function addresses match inside each pair. The two additional fixed offsets provide separate placement diagnostics. Each uses all 48 preselected blocks, with every output verified and all six execution orders equally represented.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: | ---: |
| Large | Complete call | +0.8% (-4.7% to +7.3%) | +18.6% (-2.6% to +33.8%) | -7.8% (-14.0% to -1.7%) |
| Large | Compiled entry | +31.6% (+18.4% to +47.3%) | +45.0% (+32.1% to +59.9%) | -26.5% (-35.9% to -8.2%) |
