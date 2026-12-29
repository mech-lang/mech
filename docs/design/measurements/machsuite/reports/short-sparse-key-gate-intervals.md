# MachSuite matched confidence intervals

Previous compiler `d9f0ce5388` and new compiler `5c8b5ad9bf` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.343× → 1.351× | -0.5% | 1/10 | 1.442× → 1.444× | -0.2% | 0/10 |
| Stock | 1.137× → 1.156× | -1.6% | 4/10 | 1.199× → 1.165× | +3.0% | 3/10 |
| Large | 1.038× → 1.058× | -1.9% | 3/10 | 1.085× → 1.104× | -1.8% | 3/10 |
| Optimization | 1.166× → 1.182× | -1.3% | 8/30 | 1.233× → 1.229× | +0.3% | 6/30 |
| Holdout | 3.165× → 3.151× | +0.4% | 1/9 | 3.109× → 3.158× | -1.6% | 1/9 |
| All 39 | 1.468× → 1.482× | -0.9% | 9/39 | 1.527× → 1.528× | -0.1% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| MD Grid, small | 2.098× | 2.065× | 1.984× to 2.147× | +1.6% | -4.8% to +12.9% |
| SpMV CRS, stock | 1.757× | 2.043× | 1.471× to 2.388× | -14.0% | -27.0% to +5.3% |
| SpMV ELLPACK, stock | 1.951× | 2.040× | 1.901× to 2.281× | -4.3% | -13.4% to +0.8% |
| Stencil 2D, stock | 1.787× | 1.856× | 1.362× to 2.105× | -3.7% | -12.9% to +1.4% |
| SpMV ELLPACK, small | 1.652× | 1.686× | 1.509× to 1.986× | -2.1% | -16.3% to +13.6% |
| MD KNN, small | 1.489× | 1.607× | 1.487× to 1.708× | -7.3% | -13.8% to -2.2% |
| SpMV CRS, small | 1.551× | 1.589× | 1.391× to 1.808× | -2.4% | -15.4% to +15.7% |
| Radix Sort, small | 1.510× | 1.487× | 1.446× to 1.538× | +1.6% | -2.1% to +7.0% |
| MD Grid, stock | 1.435× | 1.424× | 1.370× to 1.458× | +0.8% | -11.6% to +5.3% |
| Stencil 3D, large | 1.366× | 1.417× | 1.367× to 1.477× | -3.6% | -9.9% to +1.0% |
| Stencil 2D, large | 1.338× | 1.387× | 1.348× to 1.448× | -3.5% | -7.1% to +0.8% |
| SpMV ELLPACK, large | 1.300× | 1.365× | 1.148× to 1.482× | -4.8% | -13.1% to +12.1% |
| Radix Sort, large | 1.318× | 1.314× | 1.285× to 1.327× | +0.3% | -2.1% to +1.4% |
| SpMV CRS, large | 1.218× | 1.298× | 1.135× to 1.458× | -6.2% | -18.2% to +22.5% |
| Needleman–Wunsch, small | 1.307× | 1.291× | 1.188× to 1.404× | +1.2% | -10.2% to +13.1% |
| MD Grid, large | 1.230× | 1.245× | 1.207× to 1.272× | -1.2% | -3.3% to +1.6% |
| Merge Sort, small | 1.201× | 1.189× | 1.165× to 1.263× | +1.0% | -5.9% to +3.0% |
| Radix Sort, stock | 1.201× | 1.186× | 1.160× to 1.206× | +1.3% | -1.2% to +3.3% |
| Stencil 2D, small | 1.123× | 1.088× | 0.901× to 1.153× | +3.2% | -3.2% to +13.6% |
| Backprop, small | 1.073× | 1.074× | 1.056× to 1.085× | -0.2% | -1.1% to +0.9% |
| Backprop, stock | 1.041× | 1.036× | 1.028× to 1.054× | +0.5% | -1.4% to +1.3% |
| Backprop, large | 1.027× | 1.030× | 1.022× to 1.040× | -0.3% | -0.8% to +2.6% |
| MD KNN, stock | 0.899× | 0.899× ✓ | 0.779× to 0.958× | 0.0% | -4.3% to +5.2% |
| MD KNN, large | 0.870× | 0.860× ✓ | 0.841× to 0.885× | +1.1% | -3.6% to +4.3% |
| Stencil 3D, small | 0.838× | 0.851× ✓ | 0.797× to 0.945× | -1.6% | -10.9% to +6.4% |
| Merge Sort, stock | 0.856× | 0.847× ✓ | 0.835× to 0.859× | +1.1% | -0.6% to +2.4% |
| Merge Sort, large | 0.780× | 0.777× ✓ | 0.768× to 0.787× | +0.4% | -0.9% to +1.6% |
| Stencil 3D, stock | 0.763× | 0.751× ✓ | 0.717× to 0.785× | +1.7% | -3.5% to +5.6% |
| Needleman–Wunsch, stock | 0.560× | 0.552× ✓ | 0.541× to 0.589× | +1.5% | -3.1% to +4.8% |
| Needleman–Wunsch, large | 0.444× | 0.446× ✓ | 0.440× to 0.456× | -0.6% | -2.5% to +0.8% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.476× | 2.524× | 2.376× to 2.612× | -1.9% | -5.3% to +3.5% |
| SpMV ELLPACK, stock | 3.046× | 2.127× | 1.943× to 2.257× | +43.2% | +24.4% to +59.3% |
| Stencil 2D, small | 2.022× | 2.045× | 1.779× to 2.191× | -1.1% | -9.1% to +8.0% |
| MD Grid, small | 1.909× | 1.891× | 1.842× to 1.965× | +1.0% | -2.3% to +3.8% |
| SpMV CRS, large | 1.627× | 1.844× | 1.397× to 2.064× | -11.8% | -26.2% to +5.7% |
| SpMV ELLPACK, small | 1.774× | 1.822× | 1.667× to 2.017× | -2.6% | -8.6% to +6.5% |
| Stencil 2D, large | 1.558× | 1.591× | 1.533× to 1.635× | -2.1% | -4.6% to +1.6% |
| SpMV ELLPACK, large | 1.511× | 1.556× | 1.340× to 1.629× | -2.9% | -8.3% to +6.0% |
| SpMV CRS, small | 1.431× | 1.492× | 1.210× to 1.834× | -4.1% | -18.2% to +17.2% |
| Radix Sort, small | 1.470× | 1.487× | 1.440× to 1.547× | -1.1% | -4.4% to +2.7% |
| SpMV CRS, stock | 1.270× | 1.432× | 1.237× to 1.715× | -11.3% | -27.1% to +16.0% |
| Needleman–Wunsch, small | 1.388× | 1.408× | 1.227× to 1.575× | -1.4% | -8.1% to +8.7% |
| MD Grid, stock | 1.407× | 1.385× | 1.304× to 1.407× | +1.6% | -0.1% to +7.8% |
| Stencil 3D, large | 1.311× | 1.330× | 1.236× to 1.373× | -1.4% | -3.9% to +1.1% |
| Radix Sort, large | 1.316× | 1.317× | 1.308× to 1.341× | -0.1% | -1.5% to +1.4% |
| MD KNN, small | 1.286× | 1.279× | 1.206× to 1.363× | +0.6% | -5.2% to +7.1% |
| Radix Sort, stock | 1.246× | 1.235× | 1.217× to 1.253× | +0.9% | -1.4% to +2.6% |
| MD Grid, large | 1.220× | 1.208× | 1.166× to 1.224× | +1.0% | -0.3% to +4.6% |
| Stencil 3D, small | 1.226× | 1.176× | 1.075× to 1.250× | +4.2% | -2.0% to +16.1% |
| Merge Sort, small | 1.156× | 1.116× | 1.081× to 1.165× | +3.6% | -1.0% to +6.6% |
| Backprop, small | 1.065× | 1.070× | 1.051× to 1.086× | -0.4% | -1.7% to +0.5% |
| Backprop, stock | 1.038× | 1.031× | 1.025× to 1.040× | +0.7% | -0.3% to +2.0% |
| Backprop, large | 1.035× | 1.030× | 1.021× to 1.053× | +0.5% | -1.6% to +1.7% |
| MD KNN, stock | 0.965× | 0.965× | 0.930× to 1.011× | 0.0% | -3.3% to +6.6% |
| Merge Sort, stock | 0.832× | 0.831× ✓ | 0.819× to 0.845× | +0.1% | -2.2% to +1.5% |
| Merge Sort, large | 0.767× | 0.769× ✓ | 0.758× to 0.778× | -0.3% | -1.7% to +0.1% |
| MD KNN, large | 0.752× | 0.752× ✓ | 0.739× to 0.771× | 0.0% | -2.3% to +2.3% |
| Stencil 3D, stock | 0.720× | 0.684× ✓ | 0.671× to 0.712× | +5.2% | -0.7% to +9.3% |
| Needleman–Wunsch, stock | 0.612× | 0.617× ✓ | 0.560× to 0.633× | -0.8% | -4.3% to +3.2% |
| Needleman–Wunsch, large | 0.468× | 0.468× ✓ | 0.457× to 0.473× | 0.0% | -1.3% to +2.7% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.452× | 9.347× | 9.230× to 9.457× | +1.1% | -0.1% to +1.4% |
| AES | 8.523× | 8.365× | 7.893× to 8.944× | +1.9% | -1.2% to +3.8% |
| Viterbi | 8.181× | 8.155× | 8.101× to 8.210× | +0.3% | -0.2% to +0.5% |
| FFT Transpose | 6.347× | 6.312× | 6.225× to 6.421× | +0.5% | -1.0% to +1.7% |
| BFS Queue | 2.761× | 2.766× | 2.652× to 3.018× | -0.2% | -8.1% to +6.6% |
| GEMM Blocked | 2.438× | 2.429× | 2.385× to 2.455× | +0.4% | -0.4% to +0.9% |
| BFS Bulk | 2.360× | 2.365× | 2.279× to 2.440× | -0.2% | -2.8% to +3.4% |
| KMP | 1.751× | 1.753× | 1.291× to 1.778× | -0.1% | -0.6% to +0.5% |
| GEMM Cubic | 0.273× | 0.274× ✓ | 0.272× to 0.278× | -0.1% | -1.4% to +1.5% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.600× | 9.666× | 8.386× to 10.364× | -0.7% | -2.4% to +2.5% |
| FFT | 9.244× | 9.217× | 9.080× to 9.483× | +0.3% | -0.4% to +1.1% |
| Viterbi | 8.154× | 8.144× | 8.101× to 8.178× | +0.1% | -0.3% to +0.5% |
| FFT Transpose | 6.325× | 6.268× | 6.166× to 6.437× | +0.9% | -1.4% to +3.2% |
| BFS Queue | 2.546× | 2.889× | 2.697× to 2.972× | -11.9% | -15.5% to -6.7% |
| GEMM Blocked | 2.308× | 2.309× | 2.288× to 2.331× | -0.1% | -0.8% to +0.6% |
| BFS Bulk | 2.136× | 2.182× | 2.147× to 2.233× | -2.1% | -4.4% to 0.0% |
| KMP | 1.763× | 1.762× | 1.743× to 1.779× | 0.0% | -0.2% to +0.5% |
| GEMM Cubic | 0.268× | 0.268× ✓ | 0.266× to 0.270× | 0.0% | -1.1% to +1.3% |
