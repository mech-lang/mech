# MachSuite timings for Mech `840011beba`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `24f58af79b` and `840011beba` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.257× → 1.255× | +0.2% | 7/30 | 1.358× → 1.351× | +0.5% | 6/30 |
| Frozen holdout | 3.620× → 3.632× | -0.3% | 1/9 | 3.659× → 3.651× | +0.2% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 1.932× → 2.156× | -10.4% | 2.052× → 2.219× | -7.5% |
| Stencil 2D, stock | 2.138× → 2.107× | +1.5% | 2.557× → 2.516× | +1.6% |
| SpMV CRS, small | 1.665× → 1.756× | -5.2% | 1.678× → 1.696× | -1.1% |
| SpMV CRS, stock | 1.910× → 1.662× | +15.0% | 1.815× → 1.621× | +12.0% |
| MD KNN, small | 1.646× → 1.659× | -0.8% | 1.348× → 1.379× | -2.2% |
| Needleman–Wunsch, small | 1.670× → 1.583× | +5.5% | 1.789× → 1.813× | -1.3% |
| SpMV ELLPACK, small | 1.553× → 1.540× | +0.8% | 1.484× → 1.433× | +3.5% |
| MD Grid, large | 1.520× → 1.520× | 0.0% | 1.498× → 1.505× | -0.5% |
| Radix Sort, small | 1.519× → 1.489× | +2.0% | 1.473× → 1.471× | +0.1% |
| SpMV ELLPACK, stock | 1.463× → 1.488× | -1.7% | 1.903× → 1.874× | +1.6% |
| MD Grid, stock | 1.558× → 1.487× | +4.8% | 1.618× → 1.654× | -2.1% |
| Backprop, small | 1.453× → 1.454× | -0.1% | 1.448× → 1.451× | -0.2% |
| Backprop, stock | 1.421× → 1.420× | +0.1% | 1.418× → 1.417× | +0.1% |
| Backprop, large | 1.411× → 1.412× | 0.0% | 1.412× → 1.411× | +0.1% |
| Stencil 2D, large | 1.335× → 1.352× | -1.3% | 1.592× → 1.567× | +1.6% |
| Stencil 3D, large | 1.304× → 1.310× | -0.4% | 1.314× → 1.311× | +0.2% |
| Radix Sort, large | 1.307× → 1.305× | +0.1% | 1.316× → 1.318× | -0.2% |
| SpMV ELLPACK, large | 1.283× → 1.256× | +2.2% | 1.456× → 1.491× | -2.3% |
| Merge Sort, small | 1.215× → 1.194× | +1.7% | 1.103× → 1.123× | -1.8% |
| SpMV CRS, large | 1.163× → 1.177× | -1.2% | 1.871× → 1.619× | +15.6% |
| Radix Sort, stock | 1.192× → 1.175× | +1.4% | 1.216× → 1.225× | -0.7% |
| MD KNN, stock | 1.028× → 1.056× | -2.6% | 1.081× → 1.098× | -1.5% |
| Stencil 2D, small | 1.065× → 1.037× | +2.7% | 2.317× → 2.318× | 0.0% |
| MD KNN, large | 0.946× → 0.944× ✓ | +0.2% | 0.919× → 0.917× ✓ | +0.2% |
| Stencil 3D, small | 0.841× → 0.906× ✓ | -7.2% | 1.194× → 1.156× | +3.3% |
| Merge Sort, stock | 0.844× → 0.838× ✓ | +0.8% | 0.824× → 0.820× ✓ | +0.4% |
| Needleman–Wunsch, stock | 0.793× → 0.799× ✓ | -0.7% | 0.901× → 0.902× ✓ | -0.1% |
| Merge Sort, large | 0.779× → 0.780× ✓ | -0.2% | 0.773× → 0.774× ✓ | -0.1% |
| Stencil 3D, stock | 0.723× → 0.718× ✓ | +0.7% | 0.685× → 0.693× ✓ | -1.2% |
| Needleman–Wunsch, large | 0.693× → 0.688× ✓ | +0.8% | 0.791× → 0.792× ✓ | -0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 10.899× → 10.935× | -0.3% | 14.588× → 14.588× | 0.0% |
| FFT | 9.185× → 9.224× | -0.4% | 9.190× → 9.233× | -0.5% |
| Viterbi | 8.141× → 8.152× | -0.1% | 8.178× → 8.176× | 0.0% |
| FFT Transpose | 6.485× → 6.429× | +0.9% | 6.296× → 6.299× | 0.0% |
| BFS Queue | 3.543× → 3.587× | -1.2% | 3.496× → 3.474× | +0.6% |
| BFS Bulk | 3.060× → 3.090× | -1.0% | 2.702× → 2.647× | +2.1% |
| GEMM Blocked | 2.961× → 2.963× | -0.1% | 2.883× → 2.871× | +0.4% |
| KMP | 2.299× → 2.295× | +0.2% | 2.303× → 2.305× | -0.1% |
| GEMM Cubic | 0.274× → 0.276× ✓ | -0.8% | 0.272× → 0.273× ✓ | -0.5% |

## Compiler evidence

The compact compiler checks adjacent offset ranges together on little-endian AArch64. It can load the two end offsets together and check four keys before the indirect reads. Two SIMD lanes accumulate the first and then the second product of separate rows. Each row keeps its exact seed and its original order. Unpaired, short and descending ranges keep the single-row path. A failed check abandons only the private output and resumes checked execution.

The small input runs 105 pairs and 37 single rows. Stock and large run 247 and 494 pairs respectively. Tracing the emitted row bodies with the actual offsets gives 9,129 → 8,818 instructions and 1,660 → 1,472 branches on small, 21,597 → 19,944 and 3,825 → 3,159 on stock, and 43,197 → 39,890 and 7,651 → 6,319 on large. These counts exclude setup, return and error handling. The helper grows from 240 to 540 bytes. Products and additions are unchanged, with no fused operations or stack accesses in those row bodies.

All 550 focused compiler tests, 52,470 direct checks of paired and individual ranges and 1,356 linked recovery checks passed. The additional tests cover skipped rows, a first row at an odd index, short and unequal rows, repeated data, unaligned pairs, malformed keys and endpoints, checked allocation failure and output preservation. The benchmark sources and input data are unchanged.

The stock SpMV CRS compiled entry improved from 1.815× to 1.621× (+12.0%, per-comparison paired 95% interval +0.012% to +24.5%). The lower bound just clears zero. The stock complete call moved from 1.910× to 1.662× (+15.0%, −4.4% to +27.3%) and large entry from 1.871× to 1.619× (+15.6%, −21.6% to +41.4%). Neither of these last two intervals rules out a slowdown.

Small complete calls moved from 1.665× to 1.756× (−5.2%), small entry from 1.678× to 1.696× (−1.1%) and large complete calls from 1.163× to 1.177× (−1.2%). These three estimated losses are inconclusive. On small, 37 attempts to pair two rows take the individual path, which reloads the end offset. Inspect those duplicated offset loads and comparisons in follow-up work. The three changed cases together moved from 1.547× to 1.509× on complete calls (+2.5%) and from 1.786× to 1.645× at entry (+8.6%).

Both timed executables had matching entry and helper addresses for each changed case. The paired region, including its two tails, took 54% to 56% of entry samples on small and 77% to 79% on stock and large. The profiling report initially failed to read the region bounds. The corrected profile uses the same machine code. The 48 timing blocks were collected once. Selection preceded holdout qualification. The other 27 optimization cases and all nine holdouts had identical Mech binaries. All 3,744 timing triplets passed the audit.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
