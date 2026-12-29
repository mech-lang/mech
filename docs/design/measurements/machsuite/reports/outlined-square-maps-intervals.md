# MachSuite matched confidence intervals

Previous compiler `ba8e89e32c` and new compiler `62d189e6a5` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.321× → 1.336× | -1.1% | 1/10 | 1.423× → 1.446× | -1.6% | 0/10 |
| Stock | 1.176× → 1.184× | -0.7% | 4/10 | 1.190× → 1.154× | +3.2% | 4/10 |
| Large | 1.058× → 1.057× | 0.0% | 3/10 | 1.109× → 1.115× | -0.6% | 3/10 |
| Optimization | 1.180× → 1.187× | -0.6% | 8/30 | 1.234× → 1.230× | +0.3% | 7/30 |
| Holdout | 3.163× → 3.162× | 0.0% | 1/9 | 3.150× → 3.150× | 0.0% | 1/9 |
| All 39 | 1.482× → 1.488× | -0.4% | 9/39 | 1.532× → 1.528× | +0.2% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 1.982× | 1.976× | 1.869× to 2.090× | +0.3% | -3.6% to +5.7% |
| SpMV ELLPACK, stock | 1.828× | 1.957× | 1.814× to 2.035× | -6.6% | -9.5% to +2.6% |
| MD Grid, small | 1.673× | 1.828× | 1.646× to 2.003× | -8.5% | -16.5% to +8.9% |
| SpMV CRS, stock | 1.805× | 1.788× | 1.619× to 2.050× | +0.9% | -13.7% to +23.1% |
| SpMV CRS, small | 1.640× | 1.687× | 1.529× to 1.808× | -2.8% | -10.5% to +8.5% |
| SpMV ELLPACK, small | 1.608× | 1.607× | 1.400× to 1.672× | 0.0% | -7.1% to +7.4% |
| Needleman–Wunsch, small | 1.470× | 1.508× | 1.440× to 1.610× | -2.5% | -9.3% to +7.0% |
| MD KNN, small | 1.434× | 1.463× | 1.379× to 1.552× | -2.0% | -8.6% to +3.7% |
| Radix Sort, small | 1.476× | 1.456× | 1.431× to 1.481× | +1.4% | -0.2% to +2.8% |
| MD Grid, stock | 1.397× | 1.424× | 1.182× to 1.463× | -1.9% | -14.1% to +18.2% |
| SpMV ELLPACK, large | 1.322× | 1.355× | 1.266× to 1.444× | -2.4% | -9.1% to +9.7% |
| Stencil 2D, large | 1.315× | 1.310× | 1.286× to 1.334× | +0.4% | -1.6% to +1.7% |
| Stencil 3D, large | 1.294× | 1.299× | 1.284× to 1.324× | -0.3% | -2.6% to +1.9% |
| Radix Sort, large | 1.288× | 1.287× | 1.280× to 1.314× | 0.0% | -1.8% to +1.6% |
| Radix Sort, stock | 1.187× | 1.189× | 1.175× to 1.210× | -0.1% | -1.9% to +2.2% |
| Merge Sort, small | 1.184× | 1.184× | 1.135× to 1.204× | 0.0% | -3.1% to +4.0% |
| MD Grid, large | 1.159× | 1.166× | 1.103× to 1.204× | -0.6% | -8.3% to +4.6% |
| SpMV CRS, large | 1.150× | 1.126× | 1.051× to 1.193× | +2.2% | -4.6% to +13.9% |
| Stencil 2D, small | 1.078× | 1.098× | 0.991× to 1.188× | -1.8% | -8.5% to +5.6% |
| Backprop, small | 1.095× | 1.068× | 1.059× to 1.074× | +2.6% | +0.7% to +5.0% |
| Backprop, stock | 1.046× | 1.038× | 1.033× to 1.040× | +0.7% | +0.3% to +1.5% |
| Backprop, large | 1.043× | 1.033× | 1.031× to 1.036× | +1.0% | +0.6% to +1.3% |
| MD KNN, stock | 0.912× | 0.909× ✓ | 0.883× to 0.932× | +0.3% | -3.2% to +3.6% |
| Merge Sort, stock | 0.848× | 0.849× ✓ | 0.833× to 0.864× | -0.1% | -1.3% to +1.9% |
| MD KNN, large | 0.829× | 0.822× ✓ | 0.805× to 0.840× | +0.8% | -2.0% to +4.5% |
| Stencil 3D, small | 0.844× | 0.821× ✓ | 0.792× to 0.903× | +2.7% | -5.0% to +7.7% |
| Needleman–Wunsch, stock | 0.801× | 0.802× ✓ | 0.788× to 0.816× | -0.2% | -2.5% to +1.4% |
| Merge Sort, large | 0.776× | 0.780× ✓ | 0.777× to 0.788× | -0.5% | -1.2% to 0.0% |
| Stencil 3D, stock | 0.723× | 0.721× ✓ | 0.712× to 0.734× | +0.2% | -1.1% to +2.9% |
| Needleman–Wunsch, large | 0.677× | 0.678× ✓ | 0.665× to 0.699× | -0.1% | -2.8% to +2.9% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.306× | 2.417× | 2.218× to 2.611× | -4.6% | -11.3% to +2.4% |
| Stencil 2D, stock | 2.378× | 2.345× | 2.304× to 2.466× | +1.4% | -3.7% to +4.2% |
| SpMV ELLPACK, stock | 2.434× | 2.142× | 1.930× to 2.816× | +13.7% | -24.8% to +34.0% |
| Needleman–Wunsch, small | 1.700× | 1.715× | 1.679× to 1.763× | -0.9% | -3.2% to +1.3% |
| MD Grid, small | 1.571× | 1.557× | 1.503× to 1.868× | +0.9% | -16.8% to +21.5% |
| SpMV ELLPACK, small | 1.466× | 1.552× | 1.483× to 1.674× | -5.5% | -10.0% to +3.3% |
| Stencil 2D, large | 1.524× | 1.537× | 1.513× to 1.568× | -0.8% | -2.6% to +2.5% |
| SpMV CRS, small | 1.483× | 1.536× | 1.466× to 1.630× | -3.5% | -8.0% to +4.9% |
| SpMV CRS, large | 1.500× | 1.458× | 1.386× to 1.535× | +2.9% | -6.2% to +15.1% |
| Radix Sort, small | 1.457× | 1.447× | 1.418× to 1.485× | +0.7% | -1.4% to +2.1% |
| SpMV ELLPACK, large | 1.390× | 1.366× | 1.310× to 1.439× | +1.7% | -2.1% to +10.2% |
| Radix Sort, large | 1.314× | 1.321× | 1.307× to 1.334× | -0.5% | -1.2% to +0.9% |
| Stencil 3D, large | 1.307× | 1.302× | 1.288× to 1.326× | +0.3% | -1.3% to +2.0% |
| MD KNN, small | 1.281× | 1.258× | 1.203× to 1.317× | +1.8% | -4.8% to +6.5% |
| MD Grid, large | 1.111× | 1.230× | 1.182× to 1.245× | -9.7% | -13.2% to -3.5% |
| Radix Sort, stock | 1.224× | 1.219× | 1.204× to 1.240× | +0.4% | -1.6% to +1.8% |
| Stencil 3D, small | 1.176× | 1.217× | 1.163× to 1.277× | -3.3% | -10.2% to +3.5% |
| SpMV CRS, stock | 1.202× | 1.212× | 1.162× to 1.290× | -0.8% | -7.7% to +6.4% |
| MD Grid, stock | 1.301× | 1.145× | 1.117× to 1.349× | +13.7% | -12.3% to +19.7% |
| Merge Sort, small | 1.082× | 1.100× | 1.078× to 1.130× | -1.6% | -4.4% to +0.3% |
| Backprop, small | 1.067× | 1.067× | 1.060× to 1.084× | 0.0% | -1.7% to +1.2% |
| Backprop, large | 1.043× | 1.036× | 1.033× to 1.038× | +0.7% | +0.5% to +0.9% |
| Backprop, stock | 1.045× | 1.034× | 1.025× to 1.036× | +1.1% | +0.2% to +1.9% |
| MD KNN, stock | 0.977× | 0.945× ✓ | 0.917× to 0.985× | +3.4% | -0.6% to +5.7% |
| Needleman–Wunsch, stock | 0.882× | 0.879× ✓ | 0.862× to 0.904× | +0.3% | -2.7% to +1.5% |
| Merge Sort, stock | 0.826× | 0.824× ✓ | 0.803× to 0.835× | +0.2% | -1.9% to +1.3% |
| Needleman–Wunsch, large | 0.796× | 0.799× ✓ | 0.781× to 0.813× | -0.4% | -3.1% to +3.3% |
| Merge Sort, large | 0.771× | 0.771× ✓ | 0.767× to 0.775× | 0.0% | -0.8% to +0.7% |
| MD KNN, large | 0.726× | 0.721× ✓ | 0.706× to 0.734× | +0.7% | -1.3% to +3.2% |
| Stencil 3D, stock | 0.692× | 0.695× ✓ | 0.682× to 0.708× | -0.5% | -2.9% to +1.9% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.301× | 9.351× | 9.139× to 9.583× | -0.5% | -1.6% to +0.3% |
| AES | 8.555× | 8.639× | 8.058× to 9.652× | -1.0% | -4.4% to +3.3% |
| Viterbi | 8.438× | 8.356× | 8.299× to 8.519× | +1.0% | 0.0% to +2.2% |
| FFT Transpose | 6.502× | 6.419× | 6.299× to 6.633× | +1.3% | -1.7% to +3.0% |
| BFS Queue | 2.763× | 2.693× | 2.556× to 2.812× | +2.6% | -1.2% to +8.4% |
| GEMM Blocked | 2.385× | 2.405× | 2.354× to 2.445× | -0.8% | -2.4% to +1.4% |
| BFS Bulk | 2.319× | 2.354× | 2.285× to 2.435× | -1.5% | -4.6% to +1.7% |
| KMP | 1.728× | 1.728× | 1.683× to 1.773× | 0.0% | -1.3% to +0.9% |
| GEMM Cubic | 0.275× | 0.277× ✓ | 0.271× to 0.281× | -0.7% | -2.4% to +1.1% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.989× | 9.916× | 9.133× to 10.762× | +0.7% | -2.9% to +5.1% |
| FFT | 9.202× | 9.319× | 9.065× to 9.410× | -1.3% | -1.9% to +0.5% |
| Viterbi | 8.446× | 8.446× | 8.324× to 8.583× | 0.0% | -1.3% to +1.1% |
| FFT Transpose | 6.329× | 6.395× | 6.194× to 6.493× | -1.0% | -2.6% to +2.0% |
| BFS Queue | 2.671× | 2.600× | 2.500× to 2.726× | +2.7% | -2.8% to +8.2% |
| GEMM Blocked | 2.267× | 2.264× | 2.231× to 2.303× | +0.1% | -1.0% to +1.3% |
| BFS Bulk | 2.221× | 2.235× | 2.173× to 2.315× | -0.6% | -3.8% to +2.7% |
| KMP | 1.716× | 1.713× | 1.605× to 1.759× | +0.2% | -3.2% to +0.8% |
| GEMM Cubic | 0.270× | 0.271× ✓ | 0.266× to 0.274× | -0.6% | -2.1% to +0.9% |
