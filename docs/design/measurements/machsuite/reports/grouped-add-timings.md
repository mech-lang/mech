# MachSuite timings for Mech `956c90c779`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `b3a3f585a1` and `956c90c779` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 2.865× → 2.833× | +1.1% | 1/30 | 3.212× → 3.169× | +1.4% | 1/30 |
| Frozen holdout | 3.699× → 3.686× | +0.4% | 1/9 | 3.703× → 3.674× | +0.8% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Radix Sort, small | 6.809× → 6.160× | +10.5% | 7.052× → 6.332× | +11.4% |
| Radix Sort, large | 6.855× → 6.086× | +12.6% | 7.116× → 6.380× | +11.5% |
| Radix Sort, stock | 6.382× → 5.738× | +11.2% | 6.902× → 6.151× | +12.2% |
| Needleman–Wunsch, small | 5.356× → 5.330× | +0.5% | 7.095× → 7.048× | +0.7% |
| Needleman–Wunsch, large | 5.105× → 5.153× | -0.9% | 5.453× → 5.436× | +0.3% |
| Merge Sort, small | 5.049× → 5.046× | +0.1% | 4.988× → 5.034× | -0.9% |
| Needleman–Wunsch, stock | 4.839× → 4.810× | +0.6% | 5.529× → 5.505× | +0.4% |
| MD Grid, small | 4.647× → 4.630× | +0.4% | 4.289× → 4.418× | -2.9% |
| Merge Sort, stock | 4.441× → 4.444× | -0.1% | 4.462× → 4.551× | -2.0% |
| Merge Sort, large | 4.293× → 4.297× | -0.1% | 4.296× → 4.346× | -1.1% |
| MD Grid, stock | 3.765× → 3.759× | +0.2% | 3.748× → 3.702× | +1.2% |
| SpMV ELLPACK, large | 3.362× → 3.368× | -0.2% | 4.091× → 3.958× | +3.4% |
| SpMV ELLPACK, stock | 3.288× → 3.330× | -1.3% | 3.454× → 3.495× | -1.2% |
| MD Grid, large | 3.228× → 3.203× | +0.8% | 3.327× → 3.272× | +1.7% |
| MD KNN, small | 2.913× → 2.993× | -2.7% | 2.906× → 2.875× | +1.1% |
| Stencil 2D, stock | 2.853× → 2.860× | -0.2% | 3.534× → 3.534× | 0.0% |
| MD KNN, large | 2.723× → 2.714× | +0.3% | 2.675× → 2.690× | -0.5% |
| SpMV ELLPACK, small | 2.666× → 2.651× | +0.5% | 3.182× → 3.128× | +1.7% |
| MD KNN, stock | 2.347× → 2.334× | +0.5% | 2.663× → 2.707× | -1.6% |
| SpMV CRS, stock | 2.319× → 2.328× | -0.4% | 2.670× → 2.650× | +0.8% |
| Stencil 2D, large | 2.054× → 2.063× | -0.4% | 2.447× → 2.451× | -0.2% |
| SpMV CRS, small | 1.902× → 1.982× | -4.1% | 1.963× → 1.963× | 0.0% |
| Stencil 3D, large | 1.851× → 1.848× | +0.2% | 1.866× → 1.865× | +0.1% |
| Backprop, large | 1.634× → 1.644× | -0.6% | 1.633× → 1.633× | 0.0% |
| Backprop, small | 1.644× → 1.636× | +0.5% | 1.658× → 1.672× | -0.8% |
| Backprop, stock | 1.627× → 1.621× | +0.4% | 1.656× → 1.654× | +0.2% |
| SpMV CRS, large | 1.643× → 1.549× | +6.1% | 2.568× → 2.496× | +2.9% |
| Stencil 2D, small | 1.190× → 1.190× | 0.0% | 3.195× → 3.000× | +6.5% |
| Stencil 3D, small | 1.095× → 1.080× | +1.4% | 1.528× → 1.542× | -0.9% |
| Stencil 3D, stock | 0.980× → 0.980× ✓ | 0.0% | 0.949× → 0.961× ✓ | -1.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.455× → 11.110× | +3.1% | 15.445× → 14.777× | +4.5% |
| FFT | 9.337× → 9.271× | +0.7% | 9.340× → 9.234× | +1.1% |
| Viterbi | 8.565× → 8.581× | -0.2% | 8.676× → 8.668× | +0.1% |
| FFT Transpose | 6.761× → 6.856× | -1.4% | 6.558× → 6.477× | +1.3% |
| BFS Queue | 3.670× → 3.747× | -2.0% | 3.528× → 3.524× | +0.1% |
| BFS Bulk | 3.095× → 3.027× | +2.3% | 2.702× → 2.719× | -0.6% |
| GEMM Blocked | 2.970× → 2.952× | +0.6% | 2.826× → 2.823× | +0.1% |
| KMP | 2.259× → 2.272× | -0.6% | 2.189× → 2.192× | -0.1% |
| GEMM Cubic | 0.275× → 0.273× ✓ | +0.9% | 0.271× → 0.269× ✓ | +0.7% |

## Compiler evidence

The compiler derives the group width from the source index division, validates both initialized spans and the destination owner, then reuses a single offset across each group. A wrapped pair resumes the checked source at the first unwritten cell. Only the three Radix Sort optimization objects change. Each changed worker used equal linked entry addresses at both boundaries.

Stock Radix Sort needs 2,048 offset loads across 16 passes on the admitted path, compared with 32,768 in the original offset-add loop. The native pair body uses a packed add and an unsigned overflow check. Root machine code grows from 8,576 to 9,284 bytes and its frame from 384 to 400 bytes.

All 39 cases match the audited C outputs in original and decoded forms. The 358 focused tests, 1,344 direct grouped-add comparisons, 444 real Radix output and recovery comparisons, and 1,008 reflected-copy regression comparisons passed. The frozen holdout used identical binaries.

The sampled grouped-add body accounts for 3.4–4.7% of current generated-entry samples. The scatter region now accounts for 41.1–43.4% across all three sizes and two sampling periods.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
