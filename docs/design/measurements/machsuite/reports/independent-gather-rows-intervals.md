# MachSuite matched confidence intervals

Previous compiler `884206a66c` and new compiler `7a97401cda` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.333× → 1.317× | +1.2% | 1/10 | 1.488× → 1.476× | +0.8% | 0/10 |
| Stock | 1.202× → 1.216× | -1.1% | 4/10 | 1.213× → 1.211× | +0.2% | 4/10 |
| Large | 1.115× → 1.064× | +4.9% | 3/10 | 1.137× → 1.139× | -0.2% | 3/10 |
| Optimization | 1.214× → 1.194× | +1.6% | 8/30 | 1.271× → 1.267× | +0.3% | 7/30 |
| Holdout | 3.151× → 3.147× | +0.1% | 1/9 | 3.166× → 3.140× | +0.8% | 1/9 |
| All 39 | 1.513× → 1.494× | +1.3% | 9/39 | 1.569× → 1.562× | +0.4% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.025× | 2.627× | 1.871× to 2.780× | -22.9% | -31.3% to +10.8% |
| Stencil 2D, stock | 1.914× | 1.908× | 1.845× to 2.039× | +0.3% | -4.0% to +3.2% |
| SpMV CRS, stock | 2.009× | 1.891× | 1.666× to 2.406× | +6.2% | -20.0% to +30.3% |
| MD Grid, small | 1.724× | 1.657× | 1.578× to 1.706× | +4.0% | -1.6% to +21.4% |
| SpMV ELLPACK, small | 1.666× | 1.652× | 1.448× to 1.751× | +0.9% | -5.1% to +14.0% |
| SpMV CRS, small | 1.530× | 1.545× | 1.424× to 1.671× | -1.0% | -8.3% to +7.2% |
| Needleman–Wunsch, small | 1.495× | 1.544× | 1.505× to 1.614× | -3.2% | -11.2% to +2.6% |
| Radix Sort, small | 1.460× | 1.463× | 1.443× to 1.507× | -0.2% | -1.9% to +0.9% |
| MD KNN, small | 1.486× | 1.436× | 1.377× to 1.514× | +3.5% | -2.8% to +9.9% |
| MD Grid, large | 1.277× | 1.355× | 1.228× to 1.410× | -5.7% | -11.6% to +8.6% |
| Stencil 3D, large | 1.332× | 1.342× | 1.313× to 1.361× | -0.8% | -2.8% to +1.5% |
| MD Grid, stock | 1.319× | 1.312× | 1.286× to 1.519× | +0.5% | -12.6% to +12.8% |
| Radix Sort, large | 1.291× | 1.288× | 1.269× to 1.317× | +0.3% | -0.4% to +2.8% |
| Stencil 2D, large | 1.285× | 1.284× | 1.262× to 1.298× | +0.1% | -1.6% to +1.9% |
| SpMV ELLPACK, large | 1.366× | 1.235× | 1.149× to 1.337× | +10.6% | -0.4% to +18.3% |
| Radix Sort, stock | 1.202× | 1.204× | 1.180× to 1.218× | -0.1% | -2.5% to +1.9% |
| Merge Sort, small | 1.158× | 1.164× | 1.136× to 1.180× | -0.5% | -2.1% to +1.6% |
| Backprop, small | 1.097× | 1.107× | 1.083× to 1.145× | -0.9% | -4.4% to +3.0% |
| Stencil 2D, small | 1.078× | 1.098× | 1.038× to 1.207× | -1.8% | -10.4% to +2.8% |
| SpMV CRS, large | 1.121× | 1.097× | 1.057× to 1.155× | +2.2% | -3.5% to +11.5% |
| Backprop, large | 1.331× | 1.056× | 1.048× to 1.351× | +26.0% | -20.6% to +27.7% |
| Backprop, stock | 1.050× | 1.049× | 1.046× to 1.052× | +0.2% | -0.2% to +0.5% |
| MD KNN, stock | 1.015× | 0.940× ✓ | 0.906× to 0.988× | +8.0% | +2.5% to +12.1% |
| Merge Sort, stock | 0.821× | 0.835× ✓ | 0.823× to 0.853× | -1.7% | -3.1% to +0.2% |
| Stencil 3D, small | 0.909× | 0.811× ✓ | 0.776× to 0.874× | +12.2% | -2.8% to +19.8% |
| MD KNN, large | 0.955× | 0.803× ✓ | 0.789× to 0.819× | +18.8% | +15.2% to +22.8% |
| Needleman–Wunsch, stock | 0.791× | 0.788× ✓ | 0.772× to 0.807× | +0.4% | -2.6% to +2.5% |
| Merge Sort, large | 0.778× | 0.776× ✓ | 0.772× to 0.782× | +0.2% | -0.8% to +1.0% |
| Stencil 3D, stock | 0.738× | 0.728× ✓ | 0.710× to 0.742× | +1.3% | -0.9% to +4.5% |
| Needleman–Wunsch, large | 0.697× | 0.690× ✓ | 0.672× to 0.698× | +1.0% | -1.3% to +3.1% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.817× | 2.826× | 2.519× to 3.069× | -0.3% | -7.6% to +11.5% |
| Stencil 2D, small | 2.472× | 2.472× | 2.333× to 2.654× | 0.0% | -7.1% to +5.9% |
| Stencil 2D, stock | 2.425× | 2.375× | 2.296× to 2.465× | +2.1% | -0.7% to +6.0% |
| SpMV ELLPACK, small | 1.673× | 1.783× | 1.690× to 1.943× | -6.1% | -11.8% to -1.0% |
| Needleman–Wunsch, small | 1.708× | 1.699× | 1.673× to 1.747× | +0.5% | -2.0% to +4.2% |
| MD Grid, small | 1.802× | 1.687× | 1.627× to 1.920× | +6.8% | -9.4% to +18.2% |
| SpMV CRS, small | 1.596× | 1.577× | 1.465× to 1.675× | +1.2% | -4.8% to +8.6% |
| Stencil 2D, large | 1.504× | 1.525× | 1.496× to 1.553× | -1.4% | -3.2% to +0.4% |
| SpMV ELLPACK, large | 1.397× | 1.470× | 1.383× to 1.525× | -4.9% | -10.0% to +1.3% |
| Radix Sort, small | 1.422× | 1.444× | 1.418× to 1.486× | -1.5% | -4.1% to +0.4% |
| SpMV CRS, large | 1.364× | 1.421× | 1.354× to 1.493× | -4.0% | -8.3% to +5.8% |
| MD Grid, large | 1.324× | 1.329× | 1.210× to 1.396× | -0.4% | -10.9% to +10.2% |
| Radix Sort, large | 1.323× | 1.321× | 1.308× to 1.336× | +0.1% | -1.2% to +1.3% |
| Stencil 3D, large | 1.295× | 1.312× | 1.288× to 1.337× | -1.4% | -3.0% to +0.7% |
| MD Grid, stock | 1.249× | 1.306× | 1.244× to 1.453× | -4.4% | -14.6% to +11.7% |
| SpMV CRS, stock | 1.214× | 1.262× | 1.170× to 1.390× | -3.8% | -11.8% to +4.0% |
| Radix Sort, stock | 1.220× | 1.225× | 1.199× to 1.253× | -0.4% | -2.4% to +1.8% |
| Backprop, small | 1.099× | 1.206× | 1.084× to 1.350× | -8.9% | -19.2% to +19.3% |
| MD KNN, small | 1.318× | 1.182× | 1.134× to 1.231× | +11.5% | +6.2% to +17.3% |
| Stencil 3D, small | 1.184× | 1.145× | 1.053× to 1.243× | +3.5% | -6.6% to +16.7% |
| Backprop, stock | 1.056× | 1.057× | 1.051× to 1.065× | 0.0% | -1.0% to +1.7% |
| Backprop, large | 1.043× | 1.045× | 1.043× to 1.047× | -0.2% | -0.4% to +0.1% |
| Merge Sort, small | 1.072× | 1.045× | 1.030× to 1.076× | +2.6% | -0.3% to +4.6% |
| MD KNN, stock | 1.045× | 0.960× ✓ | 0.930× to 0.989× | +8.9% | +4.9% to +13.2% |
| Needleman–Wunsch, stock | 0.893× | 0.891× ✓ | 0.875× to 0.911× | +0.2% | -2.2% to +2.7% |
| Merge Sort, stock | 0.811× | 0.810× ✓ | 0.796× to 0.827× | +0.2% | -1.6% to +2.3% |
| Needleman–Wunsch, large | 0.802× | 0.801× ✓ | 0.787× to 0.811× | 0.0% | -2.4% to +1.4% |
| MD KNN, large | 0.861× | 0.773× ✓ | 0.756× to 0.785× | +11.3% | +8.8% to +14.3% |
| Merge Sort, large | 0.769× | 0.769× ✓ | 0.764× to 0.774× | -0.1% | -0.9% to +0.6% |
| Stencil 3D, stock | 0.682× | 0.683× ✓ | 0.672× to 0.707× | -0.2% | -4.2% to +3.2% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.258× | 9.356× | 9.103× to 9.518× | -1.0% | -2.1% to +0.9% |
| Viterbi | 8.441× | 8.385× | 8.315× to 8.515× | +0.7% | -0.6% to +1.8% |
| AES | 8.522× | 8.245× | 7.770× to 8.727× | +3.4% | 0.0% to +5.5% |
| FFT Transpose | 6.409× | 6.431× | 6.333× to 6.553× | -0.4% | -2.2% to +2.1% |
| BFS Queue | 2.801× | 2.844× | 2.717× to 2.991× | -1.5% | -5.4% to +3.7% |
| GEMM Blocked | 2.385× | 2.400× | 2.357× to 2.448× | -0.6% | -2.5% to +0.6% |
| BFS Bulk | 2.298× | 2.351× | 2.256× to 2.439× | -2.2% | -5.9% to +2.0% |
| KMP | 1.730× | 1.695× | 1.648× to 1.768× | +2.1% | -0.6% to +4.0% |
| GEMM Cubic | 0.270× | 0.268× ✓ | 0.262× to 0.274× | +0.7% | -0.9% to +3.0% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 10.533× | 10.456× | 9.067× to 10.570× | +0.7% | -2.2% to +4.0% |
| FFT | 9.189× | 9.182× | 9.066× to 9.411× | +0.1% | -1.5% to +1.5% |
| Viterbi | 8.376× | 8.449× | 8.325× to 8.545× | -0.9% | -1.7% to +0.5% |
| FFT Transpose | 6.357× | 6.296× | 6.107× to 6.421× | +1.0% | -0.9% to +3.2% |
| BFS Queue | 2.599× | 2.589× | 2.448× to 2.743× | +0.4% | -4.8% to +7.6% |
| GEMM Blocked | 2.263× | 2.251× | 2.221× to 2.293× | +0.5% | -1.7% to +2.6% |
| BFS Bulk | 2.297× | 2.234× | 2.164× to 2.286× | +2.8% | -0.8% to +4.7% |
| KMP | 1.757× | 1.719× | 1.659× to 1.748× | +2.2% | +0.2% to +2.8% |
| GEMM Cubic | 0.261× | 0.260× ✓ | 0.257× to 0.268× | +0.4% | -1.6% to +2.0% |
