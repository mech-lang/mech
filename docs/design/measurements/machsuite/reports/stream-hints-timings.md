# MachSuite timings for Mech `e9f3c44efe`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `4b8e69b7b4` and `e9f3c44efe` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.247× → 1.260× | -1.0% | 7/30 | 1.306× → 1.307× | -0.1% | 6/30 |
| Frozen holdout | 3.466× → 3.473× | -0.2% | 1/9 | 3.485× → 3.479× | +0.2% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, large | 1.467× → 2.005× | -26.8% | 1.685× → 1.327× | +26.9% |
| Stencil 2D, stock | 2.000× → 2.000× | 0.0% | 2.361× → 2.402× | -1.7% |
| MD Grid, small | 1.876× → 1.956× | -4.1% | 1.876× → 1.879× | -0.1% |
| SpMV CRS, stock | 1.794× → 1.885× | -4.8% | 1.243× → 1.243× | 0.0% |
| SpMV ELLPACK, small | 1.433× → 1.609× | -10.9% | 1.467× → 1.584× | -7.4% |
| SpMV ELLPACK, stock | 1.850× → 1.584× | +16.8% | 1.840× → 1.880× | -2.1% |
| MD KNN, small | 1.531× → 1.552× | -1.4% | 1.379× → 1.364× | +1.1% |
| MD Grid, large | 1.525× → 1.515× | +0.7% | 1.511× → 1.516× | -0.3% |
| Needleman–Wunsch, small | 1.587× → 1.494× | +6.2% | 1.756× → 1.728× | +1.6% |
| Radix Sort, small | 1.475× → 1.480× | -0.3% | 1.436× → 1.453× | -1.2% |
| SpMV CRS, small | 1.514× → 1.456× | +3.9% | 1.546× → 1.619× | -4.5% |
| Backprop, small | 1.443× → 1.449× | -0.4% | 1.434× → 1.445× | -0.7% |
| MD Grid, stock | 1.534× → 1.443× | +6.3% | 1.435× → 1.450× | -1.0% |
| Backprop, stock | 1.417× → 1.418× | -0.1% | 1.416× → 1.413× | +0.2% |
| Backprop, large | 1.408× → 1.408× | 0.0% | 1.407× → 1.406× | 0.0% |
| Radix Sort, large | 1.290× → 1.301× | -0.8% | 1.330× → 1.329× | +0.1% |
| Stencil 3D, large | 1.305× → 1.296× | +0.7% | 1.280× → 1.288× | -0.7% |
| Stencil 2D, large | 1.294× → 1.283× | +0.9% | 1.547× → 1.545× | +0.1% |
| Radix Sort, stock | 1.181× → 1.182× | -0.1% | 1.225× → 1.232× | -0.6% |
| SpMV CRS, large | 1.165× → 1.150× | +1.3% | 1.391× → 1.433× | -2.9% |
| Merge Sort, small | 1.145× → 1.148× | -0.3% | 1.062× → 1.077× | -1.4% |
| Stencil 2D, small | 1.047× → 1.076× | -2.6% | 2.210× → 2.262× | -2.3% |
| MD KNN, stock | 1.067× → 1.045× | +2.1% | 1.068× → 1.059× | +0.8% |
| Stencil 3D, small | 0.853× → 0.927× ✓ | -7.9% | 1.175× → 1.175× | 0.0% |
| MD KNN, large | 0.915× → 0.924× ✓ | -1.0% | 0.893× → 0.908× ✓ | -1.6% |
| Merge Sort, stock | 0.828× → 0.830× ✓ | -0.2% | 0.810× → 0.815× ✓ | -0.5% |
| Needleman–Wunsch, stock | 0.798× → 0.787× ✓ | +1.3% | 0.881× → 0.884× ✓ | -0.3% |
| Merge Sort, large | 0.779× → 0.778× ✓ | +0.2% | 0.773× → 0.770× ✓ | +0.4% |
| Stencil 3D, stock | 0.739× → 0.739× ✓ | 0.0% | 0.690× → 0.701× ✓ | -1.7% |
| Needleman–Wunsch, large | 0.696× → 0.698× ✓ | -0.4% | 0.799× → 0.794× ✓ | +0.6% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.374× → 9.480× | -1.1% | 9.279× → 9.372× | -1.0% |
| Viterbi | 8.178× → 8.174× | +0.1% | 8.454× → 8.450× | 0.0% |
| AES | 7.733× → 7.587× | +1.9% | 9.534× → 9.467× | +0.7% |
| FFT Transpose | 6.371× → 6.381× | -0.1% | 6.254× → 6.282× | -0.5% |
| BFS Queue | 3.469× → 3.523× | -1.5% | 3.403× → 3.407× | -0.1% |
| BFS Bulk | 3.039× → 3.000× | +1.3% | 2.698× → 2.724× | -1.0% |
| GEMM Blocked | 2.932× → 2.956× | -0.8% | 2.825× → 2.783× | +1.5% |
| KMP | 2.282× → 2.310× | -1.2% | 2.307× → 2.306× | 0.0% |
| GEMM Cubic | 0.271× → 0.272× ✓ | -0.2% | 0.271× → 0.266× ✓ | +1.9% |

## Compiler evidence

For long fixed-width indirect reductions on macOS AArch64, the compiler requests the next weights and index words about four cache lines in advance. Admission proves the full linear spans. The read hints are row aligned and stop at the first word of the final row. Each actual gather still checks the index before using it. No request follows a data-dependent key, and the input format and timer remain unchanged.

The three ELLPACK cases alone emitted new code. For these streams the lead is seven rows. Disassembly and the branch trace give 480, 974 and 1,962 read hints on the small, stock and large inputs. They cost an extra 1,221, 2,456 and 4,926 row instructions including one extra branch per row. All three keep the exact previous gather, multiply and addition counts. The helper gains 20 bytes on small and stock, 24 on large. The intended saving is waiting for input data. No hardware miss counters were measured.

Stock complete improved 1.850× → 1.584× (+16.8%, paired 95% interval +7.7% to +24.2%). Large entry improved 1.685× → 1.327× (+26.9%, +12.4% to +40.8%). Large complete regressed 1.467× → 2.005× (−26.8%, −30.9% to −19.4%). Small complete lost 10.9% and small entry lost 7.4%, both supported. Stock entry lost 2.1% with an interval spanning zero. Among just the three changed cases, aggregate entry improved 1.657× → 1.581× (+4.8%) and complete slowed 1.573× → 1.722× (−8.7%). Both gains were kept and the losses remain open.

Both primary gains reversed direction at the other two fixed placements. For stock complete, the alternate results were −16.4% and −32.0%. For large entry they were −16.8% and −9.5%, with only the latter interval excluding zero. Small entry slowed at all three placements. Large complete moved −21.6% and +19.2% at the alternate placements. The two Mech entry addresses and the two helper addresses match within each comparison. These 576 separately verified observations do not replace any primary samples. Each supported primary gain kept its direction in every 12-block quarter, but neither is robust across placements. Warm helper samples use the same machine instructions as the measured workers, with a different profiling address for large.

All 551 selected tests, 58,432 direct comparisons and 1,356 linked checks passed. The new bound test covers widths 0 through 17 and lengths 0 through 65 rows. Separate original and decoded numerical probes ran 33 rows at widths 7 through 17. They cover signed zero, subnormals, infinity, quiet and signaling NaNs, invalid indices, cleanup and recovery. All 39 original and decoded programs matched the audited outputs. The selection was frozen after the 30 optimization cases, before qualification and timing of the nine stock holdouts. The primary comparison retained all 3,744 interleaved triplets.

Separate diagnostic profiles of stock Backprop compared the current object and strict Clang code. At two sampling periods, 31.3% and 31.4% of Mech entry samples fell in the ordered square fold, and 16.0% and 14.1% in its separate matrix division helper. The helper moves and splats the same divisor on every two cells. Clang’s hot weight-update loop consumes each updated value in its ordered sum of squares before moving on. In the corresponding division loop Clang issues 32 pair divisions per backedge. The raw profile maps and scripts are in the archive. These profiles used warmed repetitions, a separate link and no timing ratios. The instruction checks allow relocation differences.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
