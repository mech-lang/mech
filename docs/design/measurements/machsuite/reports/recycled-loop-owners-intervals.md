# MachSuite matched confidence intervals

Previous compiler `e60213bc77` and new compiler `c03fd7b20f` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.280× → 1.289× | -0.7% | 1/10 | 1.445× → 1.446× | 0.0% | 0/10 |
| Stock | 1.074× → 1.116× | -3.7% | 5/10 | 1.123× → 1.102× | +1.9% | 5/10 |
| Large | 1.032× → 1.019× | +1.3% | 4/10 | 1.007× → 1.022× | -1.4% | 4/10 |
| Optimization | 1.124× → 1.136× | -1.1% | 10/30 | 1.178× → 1.177× | +0.1% | 9/30 |
| Holdout | 3.170× → 3.173× | -0.1% | 1/9 | 3.129× → 3.067× | +2.0% | 1/9 |
| All 39 | 1.428× → 1.440× | -0.8% | 11/39 | 1.476× → 1.468× | +0.6% | 10/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.013× | 2.044× | 1.963× to 2.179× | -1.5% | -7.4% to +2.7% |
| SpMV ELLPACK, stock | 1.602× | 1.832× | 1.651× to 1.946× | -12.6% | -18.6% to -5.1% |
| SpMV CRS, stock | 1.574× | 1.791× | 1.641× to 2.068× | -12.1% | -24.4% to -1.4% |
| SpMV CRS, small | 1.681× | 1.788× | 1.695× to 1.907× | -6.0% | -11.9% to +1.8% |
| SpMV ELLPACK, small | 1.676× | 1.744× | 1.654× to 1.957× | -3.9% | -13.4% to +3.8% |
| Radix Sort, small | 1.499× | 1.522× | 1.500× to 1.549× | -1.5% | -3.2% to +0.9% |
| MD Grid, small | 1.547× | 1.472× | 1.397× to 1.557× | +5.1% | -3.6% to +13.3% |
| MD KNN, small | 1.472× | 1.465× | 1.408× to 1.557× | +0.5% | -7.1% to +6.0% |
| SpMV ELLPACK, large | 1.456× | 1.338× | 1.273× to 1.428× | +8.8% | +2.5% to +14.1% |
| Stencil 2D, large | 1.318× | 1.318× | 1.296× to 1.338× | 0.0% | -2.0% to +1.8% |
| SpMV CRS, large | 1.353× | 1.280× | 1.147× to 1.548× | +5.7% | -18.7% to +31.7% |
| Radix Sort, large | 1.290× | 1.279× | 1.268× to 1.314× | +0.8% | -2.0% to +3.0% |
| Stencil 3D, large | 1.267× | 1.276× | 1.259× to 1.325× | -0.7% | -4.1% to +2.0% |
| MD Grid, stock | 1.162× | 1.215× | 1.099× to 1.288× | -4.4% | -13.4% to +14.8% |
| Radix Sort, stock | 1.183× | 1.192× | 1.173× to 1.202× | -0.7% | -1.8% to +0.8% |
| Merge Sort, small | 1.172× | 1.166× | 1.137× to 1.209× | +0.5% | -3.5% to +5.1% |
| Needleman–Wunsch, small | 1.118× | 1.129× | 1.099× to 1.158× | -1.0% | -3.3% to +2.7% |
| Stencil 2D, small | 1.055× | 1.111× | 1.054× to 1.154× | -5.0% | -9.2% to 0.0% |
| MD Grid, large | 1.100× | 1.098× | 1.082× to 1.113× | +0.2% | -1.0% to +1.2% |
| Backprop, small | 1.038× | 1.033× | 1.031× to 1.035× | +0.5% | 0.0% to +0.9% |
| Backprop, stock | 1.003× | 0.995× ✓ | 0.993× to 0.997× | +0.8% | +0.6% to +1.0% |
| Backprop, large | 1.001× | 0.994× ✓ | 0.993× to 0.995× | +0.7% | +0.5% to +0.8% |
| MD KNN, stock | 0.845× | 0.932× ✓ | 0.866× to 0.961× | -9.4% | -12.3% to -2.7% |
| MD KNN, large | 0.850× | 0.864× ✓ | 0.855× to 0.876× | -1.7% | -3.8% to +0.9% |
| Merge Sort, stock | 0.842× | 0.833× ✓ | 0.823× to 0.848× | +1.0% | -0.7% to +2.4% |
| Stencil 3D, small | 0.858× | 0.821× ✓ | 0.776× to 0.885× | +4.5% | -3.4% to +11.9% |
| Merge Sort, large | 0.781× | 0.784× ✓ | 0.782× to 0.787× | -0.3% | -0.8% to +0.3% |
| Stencil 3D, stock | 0.748× | 0.718× ✓ | 0.707× to 0.734× | +4.2% | +1.1% to +8.3% |
| Needleman–Wunsch, stock | 0.549× | 0.554× ✓ | 0.547× to 0.566× | -1.0% | -3.2% to +0.7% |
| Needleman–Wunsch, large | 0.443× | 0.443× ✓ | 0.440× to 0.448× | -0.1% | -0.8% to +0.6% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.678× | 2.530× | 2.265× to 2.688× | +5.8% | -1.1% to +12.8% |
| Stencil 2D, stock | 2.442× | 2.418× | 2.315× to 2.492× | +1.0% | -1.3% to +4.2% |
| SpMV ELLPACK, small | 1.828× | 1.759× | 1.638× to 1.912× | +3.9% | -5.9% to +13.7% |
| SpMV CRS, stock | 1.865× | 1.731× | 1.642× to 1.806× | +7.8% | 0.0% to +15.6% |
| Needleman–Wunsch, small | 1.305× | 1.713× | 1.669× to 1.766× | -23.8% | -25.9% to -21.5% |
| SpMV CRS, small | 1.648× | 1.611× | 1.491× to 1.773× | +2.3% | -7.5% to +12.8% |
| Stencil 2D, large | 1.524× | 1.522× | 1.485× to 1.553× | +0.1% | -1.8% to +5.3% |
| SpMV ELLPACK, stock | 1.904× | 1.471× | 1.342× to 1.538× | +29.4% | +21.6% to +39.6% |
| Radix Sort, small | 1.471× | 1.438× | 1.428× to 1.478× | +2.3% | -1.1% to +3.9% |
| MD Grid, small | 1.641× | 1.395× | 1.267× to 1.522× | +17.6% | +5.6% to +31.2% |
| SpMV CRS, large | 1.136× | 1.361× | 1.285× to 1.577× | -16.5% | -27.1% to +4.0% |
| Radix Sort, large | 1.314× | 1.317× | 1.303× to 1.325× | -0.2% | -1.0% to +0.8% |
| MD Grid, stock | 1.049× | 1.281× | 1.251× to 1.300× | -18.1% | -20.0% to -3.0% |
| MD KNN, small | 1.207× | 1.254× | 1.194× to 1.320× | -3.7% | -8.8% to 0.0% |
| Stencil 3D, large | 1.245× | 1.251× | 1.229× to 1.269× | -0.5% | -2.7% to +2.1% |
| Radix Sort, stock | 1.209× | 1.213× | 1.201× to 1.225× | -0.3% | -1.2% to +0.5% |
| SpMV ELLPACK, large | 1.207× | 1.207× | 1.128× to 1.307× | 0.0% | -10.3% to +9.5% |
| Stencil 3D, small | 1.158× | 1.197× | 1.141× to 1.270× | -3.2% | -9.6% to +4.5% |
| MD Grid, large | 1.076× | 1.081× | 1.043× to 1.089× | -0.5% | -12.4% to +2.0% |
| Merge Sort, small | 1.086× | 1.056× | 1.039× to 1.083× | +2.8% | -0.6% to +5.1% |
| Backprop, small | 1.031× | 1.024× | 1.011× to 1.027× | +0.7% | +0.4% to +2.1% |
| Backprop, stock | 1.001× | 0.994× ✓ | 0.991× to 0.995× | +0.8% | +0.4% to +1.1% |
| Backprop, large | 0.999× | 0.991× ✓ | 0.989× to 0.991× | +0.8% | +0.7% to +1.0% |
| MD KNN, stock | 0.873× | 0.839× ✓ | 0.816× to 0.858× | +4.1% | +1.0% to +8.2% |
| Merge Sort, stock | 0.820× | 0.814× ✓ | 0.802× to 0.825× | +0.8% | -0.9% to +2.9% |
| MD KNN, large | 0.824× | 0.792× ✓ | 0.780× to 0.808× | +4.0% | +1.1% to +6.3% |
| Merge Sort, large | 0.774× | 0.776× ✓ | 0.773× to 0.780× | -0.2% | -0.9% to +0.2% |
| Stencil 3D, stock | 0.681× | 0.685× ✓ | 0.676× to 0.698× | -0.5% | -2.9% to +2.0% |
| Needleman–Wunsch, stock | 0.595× | 0.598× ✓ | 0.583× to 0.609× | -0.6% | -3.0% to +2.4% |
| Needleman–Wunsch, large | 0.458× | 0.458× ✓ | 0.453× to 0.464× | 0.0% | -1.0% to +0.8% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.360× | 9.165× | 8.888× to 9.487× | +2.1% | +0.8% to +4.5% |
| AES | 7.929× | 8.406× | 7.699× to 9.791× | -5.7% | -16.2% to +1.4% |
| Viterbi | 8.159× | 8.170× | 8.124× to 8.201× | -0.1% | -0.6% to +0.3% |
| FFT Transpose | 6.375× | 6.417× | 6.065× to 6.528× | -0.7% | -3.0% to +1.4% |
| BFS Queue | 2.813× | 2.898× | 2.746× to 3.014× | -2.9% | -8.2% to +2.8% |
| BFS Bulk | 2.704× | 2.616× | 2.526× to 2.829× | +3.4% | -4.8% to +8.2% |
| GEMM Blocked | 2.351× | 2.274× | 2.232× to 2.291× | +3.4% | +2.3% to +4.8% |
| KMP | 1.724× | 1.714× | 1.567× to 1.748× | +0.5% | +0.1% to +2.6% |
| GEMM Cubic | 0.271× | 0.273× ✓ | 0.271× to 0.277× | -0.6% | -1.9% to +0.3% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.256× | 9.168× | 8.113× to 10.467× | +1.0% | -5.7% to +6.8% |
| FFT | 9.278× | 9.137× | 8.971× to 9.299× | +1.5% | +0.7% to +2.9% |
| Viterbi | 8.127× | 8.134× | 8.088× to 8.182× | -0.1% | -0.5% to +0.3% |
| FFT Transpose | 6.211× | 6.328× | 6.236× to 6.503× | -1.9% | -3.9% to +0.9% |
| BFS Queue | 2.860× | 2.664× | 2.443× to 2.828× | +7.4% | -0.5% to +16.2% |
| BFS Bulk | 2.304× | 2.219× | 2.134× to 2.368× | +3.8% | -1.2% to +7.1% |
| GEMM Blocked | 2.195× | 2.082× | 2.058× to 2.137× | +5.4% | +4.5% to +6.2% |
| KMP | 1.692× | 1.693× | 1.603× to 1.760× | -0.1% | -1.2% to +0.5% |
| GEMM Cubic | 0.271× | 0.267× ✓ | 0.266× to 0.273× | +1.3% | -0.6% to +2.8% |
