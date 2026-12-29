# MachSuite timings for Mech `4aec4a6f63`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `419c3d3e14` and `4aec4a6f63` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.243× → 1.243× | 0.0% | 7/30 | 1.293× → 1.294× | 0.0% | 6/30 |
| Frozen holdout | 3.450× → 3.374× | +2.3% | 1/9 | 3.434× → 3.416× | +0.5% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.598× → 2.647× | -1.9% | 2.170× → 2.277× | -4.7% |
| Stencil 2D, stock | 1.994× → 1.974× | +1.0% | 2.367× → 2.408× | -1.7% |
| MD Grid, small | 1.867× → 1.920× | -2.7% | 1.950× → 1.887× | +3.4% |
| SpMV CRS, stock | 1.921× → 1.801× | +6.6% | 1.211× → 1.211× | 0.0% |
| SpMV ELLPACK, small | 1.757× → 1.729× | +1.6% | 1.579× → 1.596× | -1.1% |
| MD KNN, small | 1.572× → 1.607× | -2.2% | 1.303× → 1.303× | 0.0% |
| MD Grid, stock | 1.466× → 1.557× | -5.9% | 1.423× → 1.462× | -2.7% |
| SpMV CRS, small | 1.501× → 1.515× | -0.9% | 1.593× → 1.629× | -2.2% |
| MD Grid, large | 1.517× → 1.509× | +0.5% | 1.513× → 1.509× | +0.2% |
| Needleman–Wunsch, small | 1.478× → 1.497× | -1.2% | 1.705× → 1.675× | +1.8% |
| Radix Sort, small | 1.475× → 1.483× | -0.6% | 1.459× → 1.434× | +1.8% |
| SpMV ELLPACK, large | 1.357× → 1.374× | -1.2% | 1.390× → 1.367× | +1.7% |
| Stencil 3D, large | 1.322× → 1.345× | -1.7% | 1.302× → 1.302× | 0.0% |
| Stencil 2D, large | 1.293× → 1.295× | -0.1% | 1.527× → 1.531× | -0.3% |
| Radix Sort, large | 1.303× → 1.289× | +1.1% | 1.322× → 1.326× | -0.3% |
| Backprop, small | 1.261× → 1.239× | +1.8% | 1.250× → 1.228× | +1.8% |
| Backprop, stock | 1.222× → 1.203× | +1.5% | 1.223× → 1.203× | +1.7% |
| Backprop, large | 1.216× → 1.195× | +1.7% | 1.217× → 1.192× | +2.1% |
| Radix Sort, stock | 1.200× → 1.177× | +1.9% | 1.219× → 1.222× | -0.2% |
| Merge Sort, small | 1.136× → 1.133× | +0.3% | 1.068× → 1.080× | -1.1% |
| SpMV CRS, large | 1.120× → 1.096× | +2.2% | 1.394× → 1.493× | -6.6% |
| Stencil 2D, small | 1.018× → 1.018× | 0.0% | 2.445× → 2.333× | +4.8% |
| MD KNN, stock | 1.007× → 1.012× | -0.5% | 1.080× → 1.074× | +0.5% |
| MD KNN, large | 0.924× → 0.934× ✓ | -1.0% | 0.903× → 0.897× ✓ | +0.7% |
| Stencil 3D, small | 0.879× → 0.871× ✓ | +0.9% | 1.189× → 1.189× | 0.0% |
| Merge Sort, stock | 0.816× → 0.826× ✓ | -1.3% | 0.804× → 0.812× ✓ | -1.0% |
| Needleman–Wunsch, stock | 0.781× → 0.789× ✓ | -0.9% | 0.876× → 0.885× ✓ | -1.0% |
| Merge Sort, large | 0.775× → 0.778× ✓ | -0.3% | 0.772× → 0.769× ✓ | +0.3% |
| Stencil 3D, stock | 0.740× → 0.732× ✓ | +1.1% | 0.696× → 0.684× ✓ | +1.7% |
| Needleman–Wunsch, large | 0.689× → 0.688× ✓ | +0.2% | 0.796× → 0.794× ✓ | +0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.360× → 9.227× | +1.4% | 9.117× → 9.116× | 0.0% |
| Viterbi | 8.031× → 8.103× | -0.9% | 8.160× → 8.102× | +0.7% |
| AES | 6.999× → 7.142× | -2.0% | 7.905× → 8.929× | -11.5% |
| FFT Transpose | 6.792× → 6.761× | +0.5% | 6.672× → 6.675× | 0.0% |
| BFS Queue | 3.690× → 3.598× | +2.6% | 3.474× → 3.513× | -1.1% |
| BFS Bulk | 3.278× → 3.303× | -0.8% | 2.711× → 2.784× | -2.6% |
| GEMM Blocked | 2.964× → 2.446× | +21.2% | 2.811× → 2.306× | +21.9% |
| KMP | 1.979× → 1.970× | +0.5% | 2.339× → 2.342× | -0.1% |
| GEMM Cubic | 0.273× → 0.274× ✓ | -0.2% | 0.273× → 0.272× ✓ | +0.4% |

## Compiler evidence

On little-endian AArch64 the paired row emitter reads and writes four columns at a time when the affine path has up to four prepared streams. A varying matrix input can take four SIMD registers. Limiting the streams leaves at least half of the vector bank for the cell expression and its nonfinite masks. Each pack keeps the original arithmetic tree. The whole tile is loaded before the first store, preserving the admitted same-cell alias. Strided windows, odd rows and paths with more inputs retain the existing schedule. Two-column and scalar tails finish the remaining columns, and the checked transaction records the bound for the selected step.

The direct second-weight update covers 4,096 cells per training example. Its steady loop falls from 1,024 passes of 40 instructions to 512 passes of 56 instructions. This removes 12,288 of 40,960 instructions (30.0%). The two passing paths execute 3,072 versus 1,536 input loads, 2,048 versus 1,024 output stores and 3,072 versus 1,536 stack reloads. Paired loads and stores move the same 49,152 source bytes and 32,768 result bytes. All 8,192 multiplications and 4,096 subtractions and all nonfinite masks remain. These counts exclude setup, exits and unrelated update loops. The root grows from 72,716 to 73,008 bytes while the frame drops from 5,376 to 5,360 bytes.

The six matched Backprop intervals favor the new compiler. Across the three sizes complete calls improved from 1.233× to 1.212× C (+1.7%) and entry from 1.230× to 1.208× C (+1.9%). The other 27 optimization executables were byte-identical and measured 0.2% slower at both boundaries. We kept the supported gain despite the flat aggregate. The decision was frozen before timing any holdouts.

The main loop instruction words match both linked timing executables and a separately sampled executable. The two same-address profiles of stock Backprop put 12.98% and 13.53% of parent samples and 13.04% and 10.47% of new samples on this path. Sample shares vary by period. The timing intervals establish the improvement. After selection, the one changed frozen program, GEMM Blocked, improved from 2.964× to 2.446× C on complete calls (+21.2%, 95% interval +19.3% to +23.0%), and from 2.811× to 2.306× C at entry (+21.9%, +20.4% to +23.7%).

All 622 focused tests passed, including expanded dynamic JIT coverage for every width from 0 through 13 and shifted update windows. Original and decoded probes agreed in 10,880 checks over 17 geometries, including odd lengths, malformed descriptors, nonfinite inputs and recovery. The automatic and bounded Backprop tests compared 114 outcomes each, including all 5,251 result words on successful calls. All 39 cases qualified against the audited C outputs and the independent audit verified 3,744 scheduled triplets.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
