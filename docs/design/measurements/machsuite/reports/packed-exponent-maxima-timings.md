# MachSuite timings for Mech `406cc3d11a`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `679bb88a76` and `406cc3d11a` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.210× → 1.207× | +0.2% | 8/30 | 1.272× → 1.274× | -0.1% | 7/30 |
| Frozen holdout | 3.128× → 3.120× | +0.2% | 1/9 | 3.103× → 3.077× | +0.8% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.050× → 2.380× | -13.9% | 2.858× → 2.858× | 0.0% |
| Stencil 2D, stock | 1.964× → 1.982× | -0.9% | 2.374× → 2.341× | +1.4% |
| SpMV CRS, stock | 1.682× → 1.734× | -3.0% | 1.265× → 1.294× | -2.3% |
| SpMV ELLPACK, small | 1.618× → 1.684× | -3.9% | 1.566× → 1.617× | -3.1% |
| MD Grid, small | 1.693× → 1.679× | +0.8% | 1.717× → 1.887× | -9.0% |
| SpMV CRS, small | 1.696× → 1.665× | +1.9% | 1.567× → 1.516× | +3.3% |
| Needleman–Wunsch, small | 1.551× → 1.604× | -3.3% | 1.741× → 1.726× | +0.9% |
| Radix Sort, small | 1.473× → 1.495× | -1.5% | 1.446× → 1.434× | +0.8% |
| MD Grid, stock | 1.514× → 1.459× | +3.8% | 1.412× → 1.481× | -4.6% |
| MD KNN, small | 1.411× → 1.418× | -0.5% | 1.243× → 1.280× | -2.9% |
| MD Grid, large | 1.414× → 1.408× | +0.5% | 1.392× → 1.409× | -1.2% |
| Stencil 2D, large | 1.315× → 1.320× | -0.4% | 1.549× → 1.530× | +1.2% |
| Stencil 3D, large | 1.337× → 1.301× | +2.7% | 1.286× → 1.308× | -1.7% |
| Radix Sort, large | 1.315× → 1.299× | +1.2% | 1.321× → 1.319× | +0.2% |
| SpMV CRS, large | 1.230× → 1.244× | -1.1% | 1.383× → 1.459× | -5.2% |
| SpMV ELLPACK, large | 1.337× → 1.227× | +9.0% | 1.452× → 1.488× | -2.4% |
| Radix Sort, stock | 1.173× → 1.172× | +0.1% | 1.232× → 1.216× | +1.3% |
| Merge Sort, small | 1.162× → 1.144× | +1.5% | 1.065× → 1.053× | +1.1% |
| Backprop, small | 1.109× → 1.106× | +0.3% | 1.377× → 1.087× | +26.7% |
| Stencil 2D, small | 1.074× → 1.101× | -2.5% | 2.291× → 2.345× | -2.3% |
| Backprop, stock | 1.054× → 1.050× | +0.4% | 1.055× → 1.061× | -0.6% |
| Backprop, large | 1.345× → 1.046× | +28.6% | 1.043× → 1.048× | -0.4% |
| MD KNN, stock | 0.875× → 0.922× ✓ | -5.1% | 0.944× → 0.964× ✓ | -2.0% |
| Stencil 3D, small | 0.826× → 0.855× ✓ | -3.4% | 1.180× → 1.166× | +1.1% |
| MD KNN, large | 0.849× → 0.842× ✓ | +0.8% | 0.745× → 0.736× ✓ | +1.2% |
| Merge Sort, stock | 0.830× → 0.832× ✓ | -0.3% | 0.818× → 0.811× ✓ | +0.9% |
| Needleman–Wunsch, stock | 0.780× → 0.789× ✓ | -1.1% | 0.887× → 0.882× ✓ | +0.6% |
| Merge Sort, large | 0.783× → 0.779× ✓ | +0.4% | 0.773× → 0.773× ✓ | 0.0% |
| Stencil 3D, stock | 0.747× → 0.746× ✓ | +0.2% | 0.696× → 0.713× ✓ | -2.4% |
| Needleman–Wunsch, large | 0.683× → 0.687× ✓ | -0.6% | 0.792× → 0.792× ✓ | 0.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.282× → 9.229× | +0.6% | 9.101× → 9.115× | -0.1% |
| Viterbi | 8.141× → 8.142× | 0.0% | 8.252× → 8.259× | -0.1% |
| AES | 7.499× → 7.738× | -3.1% | 9.340× → 8.808× | +6.0% |
| FFT Transpose | 6.390× → 6.349× | +0.6% | 6.182× → 6.176× | +0.1% |
| BFS Queue | 2.924× → 2.834× | +3.2% | 2.539× → 2.504× | +1.4% |
| GEMM Blocked | 2.407× → 2.416× | -0.4% | 2.310× → 2.305× | +0.2% |
| BFS Bulk | 2.338× → 2.325× | +0.5% | 2.210× → 2.236× | -1.1% |
| KMP | 1.756× → 1.752× | +0.2% | 1.771× → 1.760× | +0.7% |
| GEMM Cubic | 0.274× → 0.272× ✓ | +0.6% | 0.267× → 0.266× ✓ | +0.6% |

## Compiler evidence

Keep the small Backprop compiled-entry gain (1.377× to 1.087× C, +26.7%, paired 95% interval +14.2% to +28.9%) and the large complete-call gain (1.345× to 1.046× C, +28.6%, +0.4% to +29.3%) at matched primary entry addresses. Both effects are placement-sensitive. The alternate estimates are under 1% in magnitude. The large primary compiled entry moves from 1.043× to 1.048× C (−0.4%). That small loss remains open. The 27 other optimization executables are byte-identical. The reached four-cell loop saves three validation instructions and preserves arithmetic, nonfinite checks and recovery.

The reached four-cell Backprop weight-update loop uses 30 instructions, down from 33. One high-word shuffle, sign-removing shift, and unsigned maximum replace six per-cell validation instructions. At the original publication guard the combined exponent test detects the same nonfinite cells. Both builds retain the same two stack accesses, ordered additions, two packed loads and one packed store per group. The main loop executes 1,024 groups per input example, saving 3,072 reached instructions per example.

All 628 focused tests, 16,920 numerical comparisons, and 114 probes each for replay and publication passed. All 30 optimization cases qualified in both original and decoded form against strict Clang output. Only Backprop's three cases changed.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Fixed placement diagnostics

Each estimate uses its own fixed schedule of 48 matched blocks. The alternate placements measure location sensitivity. The primary and alternate observations stay separate.

| Size | Boundary | Primary speedup and 95% interval | 0x2e00 | 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | +0.3% (-1.1% to +1.6%) | +0.2% (-0.4% to +1.2%) | -0.3% (-1.3% to +0.8%) |
| Small | Compiled entry | +26.7% (+14.2% to +28.9%) | +0.5% (-0.3% to +1.1%) | +0.6% (-1.7% to +2.1%) |
| Stock | Complete call | +0.4% (-0.9% to +0.6%) | +0.1% (-0.1% to +1.3%) | +0.1% (-1.5% to +1.0%) |
| Stock | Compiled entry | -0.6% (-4.2% to +0.4%) | +0.1% (-0.2% to +0.5%) | +0.5% (-0.9% to +2.1%) |
| Large | Complete call | +28.6% (+0.4% to +29.3%) | +0.2% (+0.0% to +0.4%) | +0.0% (-0.2% to +0.2%) |
| Large | Compiled entry | -0.4% (-1.1% to -0.0%) | +0.0% (-0.2% to +0.3%) | -0.2% (-0.5% to +0.1%) |
