# MachSuite timings for Mech `15c40902f2`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `117add23f5` and `15c40902f2` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.461× → 1.435× | +1.8% | 4/30 | 1.559× → 1.520× | +2.6% | 3/30 |
| Frozen holdout | 3.681× → 3.680× | 0.0% | 1/9 | 3.712× → 3.701× | +0.3% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.385× → 2.392× | -0.3% | 2.717× → 2.767× | -1.8% |
| MD Grid, small | 2.100× → 2.131× | -1.4% | 1.994× → 2.005× | -0.6% |
| Radix Sort, small | 2.045× → 2.038× | +0.3% | 2.038× → 2.029× | +0.4% |
| SpMV ELLPACK, large | 2.027× → 2.022× | +0.3% | 1.547× → 1.484× | +4.2% |
| Radix Sort, large | 1.843× → 1.844× | -0.1% | 1.875× → 1.863× | +0.6% |
| MD KNN, small | 1.755× → 1.741× | +0.8% | 1.570× → 1.609× | -2.4% |
| MD Grid, stock | 1.765× → 1.737× | +1.6% | 1.745× → 1.727× | +1.1% |
| SpMV CRS, stock | 1.662× → 1.719× | -3.4% | 1.346× → 1.308× | +2.9% |
| Radix Sort, stock | 1.705× → 1.709× | -0.2% | 1.799× → 1.776× | +1.3% |
| SpMV ELLPACK, small | 1.695× → 1.680× | +0.9% | 1.516× → 1.484× | +2.2% |
| Backprop, small | 1.667× → 1.671× | -0.2% | 1.658× → 1.669× | -0.7% |
| Backprop, stock | 1.642× → 1.640× | +0.1% | 1.643× → 1.643× | 0.0% |
| Backprop, large | 1.636× → 1.636× | 0.0% | 1.635× → 1.633× | +0.1% |
| SpMV ELLPACK, stock | 1.602× → 1.627× | -1.6% | 2.880× → 2.930× | -1.7% |
| SpMV CRS, small | 1.472× → 1.559× | -5.6% | 1.481× → 1.537× | -3.7% |
| MD Grid, large | 1.555× → 1.555× | 0.0% | 1.668× → 1.626× | +2.6% |
| Merge Sort, small | 2.012× → 1.525× | +31.9% | 1.934× → 1.469× | +31.7% |
| SpMV CRS, large | 1.300× → 1.443× | -9.9% | 1.611× → 1.667× | -3.3% |
| Stencil 2D, large | 1.425× → 1.431× | -0.4% | 1.626× → 1.609× | +1.1% |
| Needleman–Wunsch, small | 1.382× → 1.401× | -1.3% | 1.758× → 1.801× | -2.4% |
| Stencil 3D, large | 1.304× → 1.326× | -1.7% | 1.307× → 1.300× | +0.6% |
| MD KNN, large | 1.224× → 1.236× | -0.9% | 1.135× → 1.129× | +0.5% |
| Merge Sort, stock | 1.635× → 1.235× | +32.4% | 1.592× → 1.212× | +31.4% |
| Merge Sort, large | 1.505× → 1.182× | +27.3% | 1.497× → 1.176× | +27.3% |
| MD KNN, stock | 1.163× → 1.166× | -0.2% | 1.405× → 1.442× | -2.6% |
| Stencil 2D, small | 1.076× → 1.086× | -0.9% | 2.513× → 2.513× | 0.0% |
| Stencil 3D, small | 0.932× → 0.924× ✓ | +0.8% | 1.224× → 1.224× | 0.0% |
| Needleman–Wunsch, stock | 0.789× → 0.792× ✓ | -0.4% | 0.895× → 0.898× ✓ | -0.3% |
| Stencil 3D, stock | 0.714× → 0.725× ✓ | -1.5% | 0.666× → 0.667× ✓ | -0.3% |
| Needleman–Wunsch, large | 0.701× → 0.700× ✓ | +0.1% | 0.732× → 0.733× ✓ | -0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.609× → 11.610× | 0.0% | 15.223× → 15.279× | -0.4% |
| FFT | 9.138× → 9.041× | +1.1% | 9.148× → 9.101× | +0.5% |
| Viterbi | 8.599× → 8.604× | -0.1% | 8.543× → 8.540× | 0.0% |
| FFT Transpose | 6.703× → 6.710× | -0.1% | 6.743× → 6.692× | +0.8% |
| BFS Queue | 3.820× → 3.769× | +1.4% | 3.596× → 3.606× | -0.3% |
| BFS Bulk | 3.004× → 3.039× | -1.2% | 2.754× → 2.728× | +1.0% |
| GEMM Blocked | 2.891× → 2.917× | -0.9% | 2.785× → 2.775× | +0.3% |
| KMP | 2.272× → 2.266× | +0.3% | 2.270× → 2.239× | +1.4% |
| GEMM Cubic | 0.269× → 0.270× ✓ | -0.1% | 0.267× → 0.268× ✓ | -0.5% |

## Compiler evidence

The compiler proves the reflected copy and inward selection individually, then traces each active handoff and the return to the original outer cursor. It carries the two owner slots unchanged. A single admission covers the consecutive complete spans for an invariant width. The first borrowed write, incomplete trailing span and width transitions retain their checked paths. No algorithms, sizes or benchmark names are used to select this lowering.

At small, stock and large sizes, the source has 511, 2,047 and 8,191 copy and selection pairs across 9, 11 and 13 widths. After the borrowed first group, each width needs just one successful admission to the combined loop. Disassembly of the objects, timed workers and sampled workers matched for the full outer loop, including both packed copies and the 18-instruction selection. The combined loop accounted for 92.3–97.2% of profile samples. The inner selection alone accounted for 76.8–85.6%. Code grew from 5,256 to 5,572 bytes and the frame from 352 to 400 bytes.

Complete calls for the three changed cases improved from 1.704× to 1.306× C (+30.5%). Compiled entry improved from 1.664× to 1.279× (+30.1%). All six matched 95% speedup intervals exclude zero. The 27 unchanged optimization cases together varied by −1.0% on complete calls. All 27 used identical executables, as did all nine frozen holdouts. The selection was recorded before holdout qualification.

All 376 focused compiler tests passed. Both original and decoded programs matched the expected outputs. Another 16,320 native comparisons checked both resulting arrays, the final cursor, partial and invalid spans, shared and borrowed owners, allocation denial and signed or unsigned comparison order against the prior compiler and a separate oracle. All 48 linked recovery checks and 3,744 scheduled timing triplets passed.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
