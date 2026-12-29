# MachSuite timings for Mech `2fa8486465`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `387a1cfa2c` and `2fa8486465` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.549× → 1.533× | +1.0% | 3/30 | 1.626× → 1.620× | +0.4% | 1/30 |
| Frozen holdout | 3.505× → 3.509× | -0.1% | 1/9 | 3.523× → 3.506× | +0.5% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.296× → 2.321× | -1.1% | 2.738× → 2.738× | 0.0% |
| Radix Sort, small | 2.307× → 2.299× | +0.4% | 2.288× → 2.298× | -0.4% |
| Radix Sort, large | 2.152× → 2.156× | -0.2% | 2.174× → 2.168× | +0.3% |
| MD Grid, small | 2.097× → 2.086× | +0.5% | 2.005× → 2.036× | -1.5% |
| Radix Sort, stock | 1.990× → 2.004× | -0.7% | 2.048× → 2.043× | +0.3% |
| Merge Sort, small | 1.991× → 1.991× | 0.0% | 1.899× → 1.917× | -0.9% |
| SpMV ELLPACK, stock | 2.000× → 1.966× | +1.7% | 1.904× → 2.019× | -5.7% |
| MD KNN, small | 1.857× → 1.829× | +1.5% | 1.708× → 1.685× | +1.4% |
| SpMV CRS, stock | 1.798× → 1.824× | -1.4% | 1.379× → 1.369× | +0.7% |
| MD Grid, stock | 1.692× → 1.736× | -2.5% | 1.633× → 1.749× | -6.6% |
| SpMV ELLPACK, small | 1.829× → 1.700× | +7.6% | 1.667× → 1.700× | -2.0% |
| Backprop, small | 1.659× → 1.656× | +0.2% | 1.651× → 1.651× | 0.0% |
| Backprop, stock | 1.642× → 1.641× | +0.1% | 1.642× → 1.642× | 0.0% |
| SpMV CRS, small | 1.636× → 1.636× | 0.0% | 1.518× → 1.574× | -3.6% |
| Backprop, large | 1.636× → 1.633× | +0.2% | 1.634× → 1.633× | +0.1% |
| Merge Sort, stock | 1.601× → 1.610× | -0.5% | 1.598× → 1.602× | -0.3% |
| SpMV ELLPACK, large | 1.535× → 1.594× | -3.7% | 1.625× → 1.643× | -1.1% |
| MD Grid, large | 1.572× → 1.592× | -1.3% | 1.677× → 1.570× | +6.8% |
| Needleman–Wunsch, small | 1.853× → 1.540× | +20.3% | 2.102× → 1.938× | +8.4% |
| Merge Sort, large | 1.502× → 1.501× | +0.1% | 1.497× → 1.498× | -0.1% |
| Stencil 2D, large | 1.417× → 1.396× | +1.5% | 1.642× → 1.614× | +1.7% |
| MD KNN, large | 1.365× → 1.369× | -0.3% | 1.328× → 1.337× | -0.7% |
| MD KNN, stock | 1.331× → 1.352× | -1.6% | 1.466× → 1.463× | +0.2% |
| Stencil 3D, large | 1.305× → 1.305× | 0.0% | 1.312× → 1.314× | -0.1% |
| SpMV CRS, large | 1.236× → 1.245× | -0.7% | 1.614× → 1.607× | +0.4% |
| Stencil 2D, small | 1.048× → 1.077× | -2.7% | 2.500× → 2.583× | -3.2% |
| Needleman–Wunsch, stock | 1.084× → 0.988× | +9.7% | 1.224× → 1.115× | +9.8% |
| Stencil 3D, small | 0.918× → 0.948× ✓ | -3.1% | 1.205× → 1.179× | +2.2% |
| Needleman–Wunsch, large | 1.040× → 0.936× ✓ | +11.1% | 1.079× → 0.993× | +8.6% |
| Stencil 3D, stock | 0.722× → 0.727× ✓ | -0.7% | 0.670× → 0.682× ✓ | -1.7% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.533× → 9.233× | +3.2% | 9.367× → 9.231× | +1.5% |
| Viterbi | 8.568× → 8.567× | 0.0% | 8.695× → 8.685× | +0.1% |
| AES | 7.817× → 7.922× | -1.3% | 10.024× → 9.989× | +0.4% |
| FFT Transpose | 6.385× → 6.407× | -0.3% | 6.378× → 6.378× | 0.0% |
| BFS Queue | 3.604× → 3.696× | -2.5% | 3.634× → 3.607× | +0.8% |
| BFS Bulk | 3.066× → 3.089× | -0.7% | 2.694× → 2.746× | -1.9% |
| GEMM Blocked | 2.906× → 2.960× | -1.8% | 2.715× → 2.686× | +1.1% |
| KMP | 2.243× → 2.205× | +1.7% | 2.254× → 2.224× | +1.4% |
| GEMM Cubic | 0.272× → 0.269× ✓ | +0.9% | 0.268× → 0.265× ✓ | +1.0% |

## Compiler evidence

For each private score row, the compiler bounds the largest absolute signed adjustment times the maximum step count using wide arithmetic. If the product is at most 2⁶² it checks the two initial scores once and validates only the new score from the prior row in each cell. Each result descends from an admitted seed through at most one adjustment per column. An out-of-range seed resumes the source path before the current stores. Wider adjustments retain the original checked loop.

On the three Needleman–Wunsch sizes complete calls improved from 1.278× to 1.125× C (+13.6%) and compiled entry from 1.405× to 1.290× (+8.9%). All six paired speedup intervals favor the change. Large complete reached 0.936× (0.919× to 0.948×). Stock complete at 0.988× and large entry at 0.993× still have upper bounds of 1.004× and 1.002×. Selection preceded holdout qualification and timing.

At 4,225, 16,384 and 66,049 cells the hot loop loses three checked additions with flag extraction per cell. The new loop checks one biased value per cell plus two seeds per row. It falls from 36 to 33 instructions and retains both stack reloads. Entry code grows by 20, 32 and 32 bytes, with the same 512-byte frame. Sampled loop bytes matched the timed entry and complete workers. After the change the loop still accounts for 73.9–83.9% of execution samples, depending on shape and sampling period.

All 39 cases matched C from source and decoded programs. 372 focused tests passed. Another 102 linked alignment cases and 23,520 synthetic results matched on values, ownership, denial, recovery and errors. Increasing the synthetic gain one step beyond the admitted margin preserved the original object. The audit verified all 3,744 triplets. The 27 other optimization cases and all nine holdouts used identical executables, including the apparent slowdown in stock ELLPACK entry. The earlier small Stencil 2D complete loss and stock MD KNN entry loss remain unconfirmed as recovered.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
