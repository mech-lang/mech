# MachSuite matched confidence intervals

Previous compiler `95ee2f8f8c` and new compiler `1af4d5922d` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.285× → 1.301× | -1.3% | 1/10 | 1.401× → 1.381× | +1.4% | 0/10 |
| Stock | 1.164× → 1.179× | -1.2% | 5/10 | 1.200× → 1.198× | +0.2% | 5/10 |
| Large | 0.999× → 0.989× | +1.1% | 4/10 | 1.063× → 1.036× | +2.7% | 4/10 |
| Optimization | 1.143× → 1.149× | -0.5% | 10/30 | 1.214× → 1.197× | +1.4% | 9/30 |
| Holdout | 3.123× → 3.135× | -0.4% | 1/9 | 3.186× → 3.183× | +0.1% | 1/9 |
| All 39 | 1.442× → 1.448× | -0.5% | 11/39 | 1.516× → 1.500× | +1.1% | 10/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.976× | 3.043× | 2.934× to 3.290× | -2.2% | -8.4% to +2.8% |
| Stencil 2D, stock | 2.094× | 2.101× | 2.012× to 2.205× | -0.3% | -5.5% to +4.2% |
| SpMV CRS, stock | 1.716× | 1.903× | 1.623× to 2.050× | -9.8% | -16.1% to 0.0% |
| SpMV ELLPACK, small | 1.643× | 1.715× | 1.614× to 1.796× | -4.2% | -9.8% to +4.5% |
| MD Grid, small | 1.558× | 1.635× | 1.563× to 1.820× | -4.7% | -14.5% to -0.5% |
| MD KNN, small | 1.437× | 1.549× | 1.465× to 1.620× | -7.2% | -11.5% to +2.9% |
| SpMV CRS, small | 1.577× | 1.507× | 1.432× to 1.686× | +4.7% | -7.1% to +15.4% |
| Radix Sort, small | 1.492× | 1.500× | 1.475× to 1.530× | -0.5% | -2.2% to +1.6% |
| Stencil 2D, large | 1.346× | 1.340× | 1.312× to 1.374× | +0.4% | -2.2% to +3.3% |
| Needleman–Wunsch, small | 1.315× | 1.329× | 1.248× to 1.392× | -1.0% | -11.5% to +7.6% |
| Radix Sort, large | 1.313× | 1.297× | 1.279× to 1.316× | +1.2% | -0.7% to +2.8% |
| MD Grid, stock | 1.288× | 1.288× | 1.143× to 1.314× | +0.1% | -12.6% to +10.4% |
| SpMV ELLPACK, large | 1.258× | 1.263× | 1.185× to 1.335× | -0.4% | -9.6% to +8.3% |
| Stencil 3D, large | 1.252× | 1.255× | 1.227× to 1.284× | -0.2% | -2.5% to +3.3% |
| Radix Sort, stock | 1.184× | 1.191× | 1.177× to 1.202× | -0.6% | -1.3% to +0.6% |
| Merge Sort, small | 1.166× | 1.181× | 1.130× to 1.189× | -1.3% | -3.0% to +4.7% |
| MD Grid, large | 1.097× | 1.097× | 1.026× to 1.103× | 0.0% | -5.4% to +5.3% |
| SpMV CRS, large | 1.144× | 1.037× | 0.911× to 1.256× | +10.3% | -7.9% to +26.8% |
| Backprop, small | 1.031× | 1.031× | 1.027× to 1.036× | 0.0% | -0.6% to +0.4% |
| Stencil 2D, small | 0.990× | 1.009× | 0.918× to 1.077× | -1.9% | -7.6% to +6.0% |
| Backprop, stock | 0.996× | 0.996× ✓ | 0.993× to 0.999× | 0.0% | -0.2% to +0.3% |
| Backprop, large | 0.994× | 0.993× ✓ | 0.991× to 0.995× | +0.1% | -0.1% to +0.3% |
| Stencil 3D, small | 0.903× | 0.866× ✓ | 0.824× to 0.904× | +4.3% | -3.4% to +8.9% |
| Merge Sort, stock | 0.842× | 0.842× ✓ | 0.831× to 0.851× | +0.1% | -1.6% to +2.1% |
| MD KNN, stock | 0.833× | 0.835× ✓ | 0.816× to 0.852× | -0.3% | -2.9% to +2.4% |
| MD KNN, large | 0.828× | 0.829× ✓ | 0.810× to 0.838× | -0.1% | -2.0% to +3.0% |
| Merge Sort, large | 0.782× | 0.784× ✓ | 0.780× to 0.787× | -0.2% | -0.7% to +0.2% |
| Stencil 3D, stock | 0.738× | 0.725× ✓ | 0.713× to 0.764× | +1.8% | -5.2% to +4.0% |
| Needleman–Wunsch, stock | 0.544× | 0.546× ✓ | 0.536× to 0.558× | -0.3% | -2.2% to +1.4% |
| Needleman–Wunsch, large | 0.442× | 0.442× ✓ | 0.437× to 0.449× | 0.0% | -1.8% to +1.3% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.117× | 2.941× | 2.679× to 3.070× | +6.0% | +0.6% to +13.8% |
| Stencil 2D, stock | 2.377× | 2.401× | 2.270× to 2.475× | -1.0% | -4.6% to +3.1% |
| Stencil 2D, small | 2.250× | 2.167× | 2.079× to 2.412× | +3.8% | -4.7% to +7.9% |
| SpMV ELLPACK, large | 2.012× | 1.946× | 1.691× to 2.191× | +3.4% | -10.1% to +19.6% |
| SpMV CRS, stock | 1.784× | 1.863× | 1.745× to 1.971× | -4.2% | -10.3% to +2.3% |
| SpMV ELLPACK, small | 1.776× | 1.673× | 1.549× to 1.822× | +6.2% | -4.0% to +14.5% |
| SpMV CRS, small | 1.536× | 1.554× | 1.455× to 1.685× | -1.2% | -7.5% to +8.4% |
| Stencil 2D, large | 1.496× | 1.502× | 1.485× to 1.539× | -0.4% | -2.7% to +1.2% |
| Radix Sort, small | 1.453× | 1.442× | 1.423× to 1.477× | +0.8% | -1.8% to +2.5% |
| Needleman–Wunsch, small | 1.401× | 1.383× | 1.344× to 1.458× | +1.3% | -4.6% to +7.1% |
| MD Grid, small | 1.351× | 1.320× | 1.262× to 1.418× | +2.3% | -8.5% to +9.1% |
| Radix Sort, large | 1.311× | 1.311× | 1.296× to 1.322× | 0.0% | -0.6% to +0.9% |
| Stencil 3D, small | 1.298× | 1.257× | 1.202× to 1.338× | +3.2% | -3.1% to +7.9% |
| Stencil 3D, large | 1.212× | 1.239× | 1.216× to 1.275× | -2.1% | -5.1% to +0.7% |
| MD KNN, small | 1.211× | 1.233× | 1.163× to 1.315× | -1.8% | -7.7% to +4.5% |
| Radix Sort, stock | 1.217× | 1.211× | 1.199× to 1.229× | +0.5% | -1.0% to +1.8% |
| MD Grid, stock | 1.205× | 1.194× | 1.059× to 1.242× | +0.9% | -14.4% to +15.2% |
| MD Grid, large | 1.076× | 1.082× | 1.072× to 1.089× | -0.5% | -13.1% to +0.4% |
| Merge Sort, small | 1.074× | 1.074× | 1.047× to 1.101× | 0.0% | -3.5% to +3.4% |
| Backprop, small | 1.021× | 1.024× | 1.021× to 1.026× | -0.2% | -1.8% to +0.3% |
| SpMV CRS, large | 1.318× | 1.014× | 0.966× to 1.108× | +30.0% | +18.2% to +51.0% |
| Backprop, stock | 0.995× | 0.994× ✓ | 0.992× to 0.997× | +0.1% | -0.2% to +0.3% |
| Backprop, large | 0.993× | 0.993× ✓ | 0.990× to 0.994× | +0.1% | -0.1% to +0.2% |
| MD KNN, stock | 0.986× | 0.963× ✓ | 0.923× to 0.991× | +2.4% | -1.5% to +6.8% |
| Merge Sort, stock | 0.812× | 0.819× ✓ | 0.805× to 0.825× | -0.8% | -2.0% to +0.9% |
| MD KNN, large | 0.783× | 0.778× ✓ | 0.756× to 0.804× | +0.6% | -3.3% to +4.1% |
| Merge Sort, large | 0.774× | 0.774× ✓ | 0.771× to 0.776× | 0.0% | -0.4% to +0.5% |
| Stencil 3D, stock | 0.667× | 0.694× ✓ | 0.666× to 0.710× | -3.9% | -6.2% to +0.5% |
| Needleman–Wunsch, stock | 0.600× | 0.588× ✓ | 0.579× to 0.600× | +2.2% | -0.2% to +3.8% |
| Needleman–Wunsch, large | 0.453× | 0.456× ✓ | 0.451× to 0.461× | -0.6% | -1.9% to +0.3% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.266× | 9.207× | 9.037× to 9.342× | +0.6% | -0.7% to +2.1% |
| AES | 8.602× | 8.631× | 7.895× to 9.078× | -0.3% | -3.8% to +2.7% |
| Viterbi | 8.501× | 8.485× | 8.339× to 8.606× | +0.2% | -0.4% to +0.6% |
| FFT Transpose | 6.531× | 6.577× | 6.400× to 6.670× | -0.7% | -2.4% to +2.0% |
| BFS Queue | 2.760× | 2.817× | 2.673× to 2.932× | -2.0% | -5.7% to +0.9% |
| BFS Bulk | 2.380× | 2.371× | 2.321× to 2.438× | +0.4% | -3.2% to +3.8% |
| GEMM Blocked | 2.189× | 2.185× | 2.145× to 2.211× | +0.2% | -0.8% to +2.3% |
| KMP | 1.704× | 1.707× | 1.232× to 1.772× | -0.2% | -2.1% to +2.0% |
| GEMM Cubic | 0.261× | 0.265× ✓ | 0.260× to 0.269× | -1.4% | -2.7% to +2.4% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 10.609× | 10.531× | 9.478× to 10.686× | +0.7% | -2.5% to +5.1% |
| FFT | 9.053× | 9.166× | 8.966× to 9.395× | -1.2% | -2.9% to -0.2% |
| Viterbi | 8.569× | 8.547× | 8.324× to 8.691× | +0.3% | -0.2% to +0.7% |
| FFT Transpose | 6.418× | 6.474× | 6.302× to 6.650× | -0.9% | -2.1% to +1.5% |
| BFS Queue | 2.879× | 2.966× | 2.767× to 3.113× | -2.9% | -8.6% to +5.5% |
| BFS Bulk | 2.327× | 2.259× | 2.168× to 2.337× | +3.0% | -2.2% to +11.3% |
| GEMM Blocked | 2.111× | 2.074× | 2.040× to 2.131× | +1.8% | -0.9% to +3.5% |
| KMP | 1.753× | 1.713× | 1.615× to 1.737× | +2.3% | +0.1% to +3.8% |
| GEMM Cubic | 0.259× | 0.264× ✓ | 0.255× to 0.266× | -2.1% | -3.7% to +1.9% |
