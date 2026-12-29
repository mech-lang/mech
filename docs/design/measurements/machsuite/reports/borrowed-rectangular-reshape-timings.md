# MachSuite timings for Mech `02a3f24571`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `40630f7eed` and `02a3f24571` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.140× → 1.134× | +0.5% | 11/30 | 1.216× → 1.204× | +1.0% | 10/30 |
| Frozen holdout | 3.133× → 3.119× | +0.4% | 1/9 | 3.158× → 3.163× | -0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.078× → 3.061× | +0.6% | 3.083× → 3.031× | +1.7% |
| Stencil 2D, stock | 2.093× → 2.062× | +1.5% | 2.459× → 2.450× | +0.3% |
| MD Grid, small | 1.661× → 1.757× | -5.5% | 1.412× → 1.403× | +0.6% |
| SpMV CRS, stock | 1.528× → 1.622× | -5.8% | 1.549× → 1.530× | +1.3% |
| SpMV ELLPACK, small | 1.648× → 1.580× | +4.3% | 1.797× → 1.797× | 0.0% |
| SpMV CRS, small | 1.647× → 1.573× | +4.7% | 1.653× → 1.730× | -4.4% |
| Radix Sort, small | 1.493× → 1.500× | -0.5% | 1.460× → 1.448× | +0.8% |
| MD KNN, small | 1.550× → 1.500× | +3.3% | 1.307× → 1.269× | +3.0% |
| Stencil 2D, large | 1.318× → 1.327× | -0.7% | 1.541× → 1.516× | +1.7% |
| Needleman–Wunsch, small | 1.283× → 1.318× | -2.7% | 1.531× → 1.406× | +9.0% |
| Radix Sort, large | 1.322× → 1.299× | +1.7% | 1.325× → 1.320× | +0.4% |
| MD Grid, stock | 1.279× → 1.291× | -0.9% | 1.192× → 1.198× | -0.4% |
| Stencil 3D, large | 1.250× → 1.257× | -0.6% | 1.222× → 1.226× | -0.4% |
| SpMV ELLPACK, large | 1.240× → 1.224× | +1.3% | 1.929× → 1.988× | -3.0% |
| Radix Sort, stock | 1.212× → 1.199× | +1.1% | 1.217× → 1.193× | +2.1% |
| Merge Sort, small | 1.185× → 1.167× | +1.6% | 1.090× → 1.087× | +0.3% |
| SpMV CRS, large | 1.160× → 1.102× | +5.3% | 1.387× → 1.415× | -2.0% |
| MD Grid, large | 1.083× → 1.095× | -1.1% | 1.091× → 1.090× | +0.1% |
| Backprop, small | 1.001× → 0.984× ✓ | +1.7% | 1.008× → 0.976× ✓ | +3.3% |
| Stencil 2D, small | 0.918× → 0.964× | -4.8% | 2.157× → 2.078× | +3.8% |
| Backprop, large | 0.978× → 0.947× ✓ | +3.2% | 0.974× → 0.947× ✓ | +2.9% |
| Backprop, stock | 0.977× → 0.946× ✓ | +3.3% | 0.977× → 0.945× ✓ | +3.4% |
| Stencil 3D, small | 0.919× → 0.853× ✓ | +7.7% | 1.253× → 1.187× | +5.6% |
| Merge Sort, stock | 0.858× → 0.847× ✓ | +1.3% | 0.829× → 0.832× ✓ | -0.4% |
| MD KNN, stock | 0.797× → 0.809× ✓ | -1.5% | 0.939× → 0.930× ✓ | +0.9% |
| MD KNN, large | 0.796× → 0.809× ✓ | -1.6% | 0.774× → 0.764× ✓ | +1.3% |
| Merge Sort, large | 0.783× → 0.779× ✓ | +0.5% | 0.775× → 0.773× ✓ | +0.3% |
| Stencil 3D, stock | 0.727× → 0.736× ✓ | -1.3% | 0.646× → 0.662× ✓ | -2.5% |
| Needleman–Wunsch, stock | 0.552× → 0.553× ✓ | -0.1% | 0.593× → 0.585× ✓ | +1.3% |
| Needleman–Wunsch, large | 0.448× → 0.443× ✓ | +1.1% | 0.460× → 0.461× ✓ | -0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.381× → 9.432× | -0.5% | 9.043× → 8.984× | +0.7% |
| Viterbi | 8.139× → 8.127× | +0.2% | 8.132× → 8.148× | -0.2% |
| AES | 7.714× → 7.619× | +1.3% | 9.733× → 9.733× | 0.0% |
| FFT Transpose | 6.682× → 6.577× | +1.6% | 6.550× → 6.385× | +2.6% |
| BFS Queue | 2.802× → 2.793× | +0.3% | 2.891× → 3.046× | -5.1% |
| BFS Bulk | 2.418× → 2.393× | +1.0% | 2.251× → 2.247× | +0.2% |
| GEMM Blocked | 2.252× → 2.249× | +0.2% | 2.146× → 2.148× | -0.1% |
| KMP | 1.761× → 1.760× | 0.0% | 1.757× → 1.754× | +0.2% |
| GEMM Cubic | 0.275× → 0.275× ✓ | -0.1% | 0.272× → 0.270× ✓ | +0.8% |

## Compiler evidence

The three Backprop workers borrow the exact existing 192-cell buffer as a rectangular view. The compiler proves the one-based quotient and remainder of every checked row-major offset. The only consumer is the following matrix product. The original allocation and copy path preserves bounded workspace execution and unsupported current views.

The three sizes avoid 7,872, 31,296, and 62,592 intermediate cell reads and writes. The logical allocation requests change from 820 to 779, 3,260 to 3,097, and 6,520 to 6,194. The generated entry shrinks from 67,376 to 65,480 bytes and the frame from 4,304 to 3,936 bytes. Both existing column leaves and the busiest 23-instruction ordered update loop match byte for byte.

All 30 cases qualify in original and decoded form, and all 632 tests pass. The bound workspace retains every allocation failure, output word and counter. The automatic heap agrees on failure status and origin at the remaining corresponding first-step allocations and returns the same output words after retry.

Each timing boundary uses the primary matched entry and two fixed entry offsets. An independent fourth placement holds the busiest unchanged update loop at the same address. The equal-weight diagnostic resamples all 48 paired blocks within each layout.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Backprop across measured placements

| Size | Boundary | Primary Mech/C | Upper 95% bound | Primary speedup | Update loop matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| small | Complete call | 1.001× → 0.984× | 0.987× | +1.7% | +3.6% (+2.1% to +6.0%) | +3.2% (+2.6% to +4.2%) |
| small | Compiled entry | 1.008× → 0.976× | 0.978× | +3.3% | +4.4% (+2.6% to +5.7%) | +3.7% (+2.9% to +4.4%) |
| stock | Complete call | 0.977× → 0.946× | 0.949× | +3.3% | +3.4% (+3.0% to +4.1%) | +3.3% (+3.1% to +3.5%) |
| stock | Compiled entry | 0.977× → 0.945× | 0.948× | +3.4% | +3.2% (+2.1% to +3.9%) | +3.3% (+2.9% to +3.5%) |
| large | Complete call | 0.978× → 0.947× | 0.949× | +3.2% | +3.1% (+2.6% to +3.3%) | +3.1% (+3.0% to +3.3%) |
| large | Compiled entry | 0.974× → 0.947× | 0.948× | +2.9% | +3.5% (+3.2% to +3.7%) | +3.2% (+3.1% to +3.3%) |

Optimization set cases below both bounds went from 9 to 10.

Frozen holdout cases below both bounds went from 1 to 1.

All nine frozen holdout workers used byte-identical executables.
