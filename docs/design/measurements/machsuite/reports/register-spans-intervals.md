# MachSuite matched confidence intervals

Previous compiler `e1a42d5ca8` and new compiler `155dd33a6b` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.272× → 1.257× | +1.2% | 2/10 | 1.401× → 1.366× | +2.5% | 1/10 |
| Stock | 1.108× → 1.109× | -0.1% | 5/10 | 1.126× → 1.125× | +0.1% | 5/10 |
| Large | 0.993× → 0.977× | +1.6% | 4/10 | 1.067× → 1.046× | +2.0% | 4/10 |
| Optimization | 1.119× → 1.109× | +0.9% | 11/30 | 1.189× → 1.172× | +1.5% | 10/30 |
| Holdout | 3.284× → 3.290× | -0.2% | 1/9 | 3.322× → 3.323× | 0.0% | 1/9 |
| All 39 | 1.434× → 1.425× | +0.6% | 12/39 | 1.508× → 1.490× | +1.2% | 11/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.790× | 2.562× | 2.106× to 2.965× | +8.9% | -23.8% to +30.3% |
| Stencil 2D, stock | 1.988× | 2.075× | 1.946× to 2.156× | -4.2% | -6.9% to +0.9% |
| SpMV CRS, stock | 1.687× | 1.728× | 1.607× to 2.034× | -2.4% | -14.4% to +5.6% |
| MD Grid, small | 1.805× | 1.564× | 1.514× to 1.746× | +15.4% | +0.5% to +19.2% |
| SpMV CRS, small | 1.515× | 1.557× | 1.386× to 1.667× | -2.7% | -11.2% to +10.2% |
| SpMV ELLPACK, small | 1.661× | 1.520× | 1.408× to 1.622× | +9.3% | +3.7% to +16.0% |
| MD KNN, small | 1.486× | 1.507× | 1.461× to 1.600× | -1.4% | -7.5% to +5.1% |
| Radix Sort, small | 1.482× | 1.485× | 1.453× to 1.528× | -0.2% | -2.6% to +1.7% |
| Stencil 2D, large | 1.350× | 1.335× | 1.313× to 1.397× | +1.2% | -4.2% to +2.9% |
| Needleman–Wunsch, small | 1.320× | 1.318× | 1.194× to 1.390× | +0.2% | -7.3% to +15.0% |
| Radix Sort, large | 1.303× | 1.289× | 1.270× to 1.324× | +1.0% | -2.3% to +3.5% |
| SpMV CRS, large | 1.398× | 1.239× | 1.095× to 1.570× | +12.9% | -14.6% to +33.6% |
| SpMV ELLPACK, large | 1.218× | 1.234× | 1.165× to 1.351× | -1.3% | -8.9% to +9.4% |
| MD Grid, stock | 1.142× | 1.227× | 1.088× to 1.274× | -7.0% | -12.2% to +9.8% |
| Radix Sort, stock | 1.199× | 1.185× | 1.159× to 1.209× | +1.2% | -0.9% to +2.9% |
| Stencil 3D, large | 1.160× | 1.155× | 1.129× to 1.184× | +0.5% | -2.3% to +8.3% |
| MD Grid, large | 1.088× | 1.052× | 0.999× to 1.105× | +3.4% | -5.3% to +8.2% |
| Merge Sort, small | 1.054× | 1.036× | 1.024× to 1.076× | +1.7% | -2.2% to +4.1% |
| Backprop, small | 0.975× | 0.973× ✓ | 0.964× to 0.984× | +0.3% | -1.5% to +1.9% |
| Stencil 2D, small | 0.972× | 0.963× | 0.906× to 1.010× | +1.0% | -4.7% to +9.4% |
| Backprop, large | 0.949× | 0.947× ✓ | 0.944× to 0.949× | +0.2% | -0.3% to +0.5% |
| Backprop, stock | 0.949× | 0.947× ✓ | 0.944× to 0.950× | +0.2% | -0.3% to +0.6% |
| Stencil 3D, small | 0.840× | 0.931× ✓ | 0.843× to 0.992× | -9.8% | -15.7% to +0.9% |
| MD KNN, large | 0.836× | 0.834× ✓ | 0.814× to 0.863× | +0.4% | -2.8% to +3.9% |
| MD KNN, stock | 0.803× | 0.825× ✓ | 0.805× to 0.846× | -2.6% | -5.8% to +0.3% |
| Merge Sort, stock | 0.759× | 0.740× ✓ | 0.733× to 0.759× | +2.5% | +0.9% to +4.2% |
| Merge Sort, large | 0.702× | 0.698× ✓ | 0.695× to 0.700× | +0.5% | +0.1% to +1.2% |
| Stencil 3D, stock | 0.688× | 0.672× ✓ | 0.658× to 0.693× | +2.4% | -2.3% to +5.7% |
| Needleman–Wunsch, stock | 0.548× | 0.543× ✓ | 0.532× to 0.556× | +0.8% | -1.5% to +3.5% |
| Needleman–Wunsch, large | 0.444× | 0.452× ✓ | 0.435× to 0.460× | -1.7% | -3.1% to +0.3% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.690× | 2.870× | 2.602× to 3.021× | -6.3% | -29.0% to +3.0% |
| Stencil 2D, stock | 2.386× | 2.410× | 2.341× to 2.508× | -1.0% | -3.7% to +2.8% |
| SpMV ELLPACK, large | 2.049× | 2.056× | 1.914× to 2.162× | -0.3% | -6.4% to +5.5% |
| Stencil 2D, small | 2.104× | 2.052× | 1.806× to 2.223× | +2.6% | -4.8% to +9.5% |
| SpMV CRS, small | 1.630× | 1.629× | 1.518× to 1.759× | 0.0% | -7.8% to +11.7% |
| Stencil 2D, large | 1.519× | 1.534× | 1.500× to 1.566× | -1.0% | -2.7% to +4.0% |
| SpMV CRS, stock | 1.490× | 1.520× | 1.204× to 1.721× | -2.0% | -19.5% to +30.1% |
| SpMV ELLPACK, small | 1.621× | 1.518× | 1.400× to 1.636× | +6.8% | 0.0% to +14.0% |
| Radix Sort, small | 1.439× | 1.456× | 1.431× to 1.479× | -1.2% | -3.1% to +0.7% |
| Needleman–Wunsch, small | 1.506× | 1.441× | 1.363× to 1.625× | +4.6% | -8.3% to +17.4% |
| MD Grid, small | 1.617× | 1.408× | 1.365× to 1.459× | +14.9% | +1.5% to +22.2% |
| SpMV CRS, large | 1.590× | 1.382× | 1.260× to 1.660× | +15.1% | -13.6% to +27.2% |
| Radix Sort, large | 1.328× | 1.329× | 1.310× to 1.353× | -0.1% | -1.6% to +1.1% |
| Stencil 3D, small | 1.253× | 1.280× | 1.154× to 1.378× | -2.1% | -9.7% to +8.0% |
| MD KNN, small | 1.216× | 1.231× | 1.198× to 1.336× | -1.2% | -8.1% to +1.9% |
| Radix Sort, stock | 1.213× | 1.219× | 1.182× to 1.243× | -0.5% | -2.2% to +2.4% |
| MD Grid, stock | 1.183× | 1.174× | 1.033× to 1.218× | +0.8% | -3.7% to +15.1% |
| Stencil 3D, large | 1.124× | 1.124× | 1.100× to 1.151× | 0.0% | -3.1% to +1.9% |
| MD Grid, large | 1.092× | 1.029× | 0.969× to 1.086× | +6.2% | -0.2% to +12.8% |
| Merge Sort, small | 1.021× | 0.985× | 0.954× to 1.012× | +3.7% | -0.3% to +6.9% |
| Backprop, small | 0.959× | 0.976× ✓ | 0.959× to 0.978× | -1.7% | -2.0% to +0.5% |
| Backprop, stock | 0.941× | 0.945× ✓ | 0.942× to 0.949× | -0.3% | -0.7% to +0.2% |
| Backprop, large | 0.944× | 0.943× ✓ | 0.939× to 0.947× | +0.2% | -0.2% to +0.6% |
| MD KNN, stock | 0.922× | 0.857× ✓ | 0.820× to 0.907× | +7.5% | +0.3% to +15.1% |
| MD KNN, large | 0.789× | 0.787× ✓ | 0.777× to 0.795× | +0.3% | -0.8% to +1.8% |
| Merge Sort, stock | 0.741× | 0.730× ✓ | 0.711× to 0.740× | +1.5% | -0.3% to +4.9% |
| Merge Sort, large | 0.695× | 0.688× ✓ | 0.685× to 0.690× | +1.0% | +0.6% to +1.5% |
| Stencil 3D, stock | 0.631× | 0.621× ✓ | 0.604× to 0.635× | +1.6% | -1.9% to +4.7% |
| Needleman–Wunsch, stock | 0.588× | 0.588× ✓ | 0.577× to 0.607× | 0.0% | -3.1% to +2.9% |
| Needleman–Wunsch, large | 0.458× | 0.461× ✓ | 0.450× to 0.468× | -0.6% | -1.5% to +1.3% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.839× | 11.993× | 10.935× to 12.377× | -1.3% | -4.4% to +5.9% |
| FFT | 9.416× | 9.374× | 9.095× to 9.631× | +0.4% | -2.1% to +2.6% |
| Viterbi | 8.387× | 8.395× | 8.114× to 8.471× | -0.1% | -0.8% to +0.3% |
| FFT Transpose | 6.550× | 6.694× | 6.532× to 6.835× | -2.1% | -3.5% to +0.2% |
| BFS Queue | 2.784× | 2.765× | 2.640× to 2.882× | +0.7% | -5.5% to +2.6% |
| BFS Bulk | 2.474× | 2.460× | 2.362× to 2.563× | +0.5% | -5.2% to +4.4% |
| GEMM Blocked | 2.219× | 2.212× | 2.163× to 2.261× | +0.3% | -1.1% to +2.4% |
| KMP | 1.754× | 1.747× | 1.696× to 1.801× | +0.4% | -2.4% to +3.1% |
| GEMM Cubic | 0.271× | 0.272× ✓ | 0.267× to 0.274× | -0.5% | -3.3% to +0.8% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.279× | 15.223× | 13.354× to 15.667× | +0.4% | -2.5% to +4.1% |
| FFT | 8.920× | 9.098× | 8.820× to 9.236× | -2.0% | -3.2% to +0.4% |
| Viterbi | 8.456× | 8.423× | 8.274× to 8.498× | +0.4% | -0.3% to +0.8% |
| FFT Transpose | 6.558× | 6.523× | 6.355× to 6.661× | +0.5% | -1.2% to +2.0% |
| BFS Queue | 2.967× | 3.005× | 2.748× to 3.217× | -1.2% | -7.8% to +6.6% |
| BFS Bulk | 2.277× | 2.273× | 2.186× to 2.384× | +0.2% | -5.8% to +4.0% |
| GEMM Blocked | 2.083× | 2.123× | 2.085× to 2.150× | -1.9% | -3.3% to +0.6% |
| KMP | 1.749× | 1.693× | 1.405× to 1.734× | +3.3% | +0.2% to +4.8% |
| GEMM Cubic | 0.265× | 0.265× ✓ | 0.259× to 0.267× | +0.2% | -1.2% to +2.6% |
