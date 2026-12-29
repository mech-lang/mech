# MachSuite matched confidence intervals

Previous compiler `c0ab28bd25` and new compiler `e7c57b3e4d` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.261× → 1.255× | +0.5% | 3/10 | 1.369× → 1.332× | +2.8% | 2/10 |
| Stock | 1.077× → 1.047× | +2.8% | 5/10 | 1.109× → 1.064× | +4.2% | 5/10 |
| Large | 0.924× → 0.913× | +1.2% | 5/10 | 0.989× → 1.004× | -1.5% | 6/10 |
| Optimization | 1.078× → 1.062× | +1.5% | 13/30 | 1.145× → 1.125× | +1.8% | 13/30 |
| Holdout | 3.170× → 3.173× | -0.1% | 1/9 | 3.155× → 3.133× | +0.7% | 1/9 |
| All 39 | 1.383× → 1.368× | +1.1% | 14/39 | 1.447× → 1.425× | +1.5% | 14/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.719× | 2.082× | 1.884× to 2.420× | +30.6% | -8.2% to +48.7% |
| Stencil 2D, stock | 2.095× | 2.064× | 1.950× to 2.154× | +1.5% | -3.6% to +6.0% |
| SpMV ELLPACK, small | 1.750× | 1.823× | 1.658× to 1.925× | -4.0% | -10.2% to +10.5% |
| SpMV CRS, stock | 1.624× | 1.688× | 1.465× to 1.794× | -3.8% | -10.4% to +2.3% |
| SpMV CRS, small | 1.486× | 1.541× | 1.360× to 1.808× | -3.6% | -16.3% to +7.5% |
| MD Grid, small | 1.566× | 1.533× | 1.462× to 1.583× | +2.2% | -3.1% to +13.4% |
| MD KNN, small | 1.497× | 1.510× | 1.451× to 1.577× | -0.9% | -5.0% to +6.5% |
| Radix Sort, small | 1.497× | 1.482× | 1.447× to 1.513× | +1.0% | -1.0% to +3.1% |
| Stencil 2D, large | 1.305× | 1.332× | 1.297× to 1.368× | -2.1% | -4.6% to +1.3% |
| Radix Sort, large | 1.308× | 1.300× | 1.279× to 1.316× | +0.6% | -1.7% to +2.7% |
| Needleman–Wunsch, small | 1.302× | 1.277× | 1.190× to 1.362× | +2.0% | -5.8% to +11.3% |
| MD Grid, stock | 1.158× | 1.227× | 1.162× to 1.247× | -5.7% | -12.2% to +1.6% |
| Radix Sort, stock | 1.188× | 1.189× | 1.173× to 1.211× | 0.0% | -1.6% to +2.2% |
| SpMV ELLPACK, large | 1.170× | 1.144× | 1.105× to 1.200× | +2.2% | -4.5% to +6.8% |
| SpMV CRS, large | 1.172× | 1.110× | 1.067× to 1.439× | +5.6% | -17.4% to +19.0% |
| Stencil 2D, small | 1.000× | 1.019× | 0.963× to 1.110× | -1.8% | -8.8% to +4.8% |
| MD Grid, large | 0.993× | 0.993× ✓ | 0.926× to 0.998× | 0.0% | -4.2% to +4.7% |
| Backprop, small | 0.985× | 0.986× ✓ | 0.976× to 0.990× | -0.2% | -1.2% to +0.8% |
| Stencil 3D, large | 0.992× | 0.983× | 0.958× to 1.016× | +0.9% | -2.6% to +4.8% |
| Backprop, stock | 0.950× | 0.950× ✓ | 0.948× to 0.952× | 0.0% | -0.2% to +0.3% |
| Backprop, large | 0.949× | 0.949× ✓ | 0.946× to 0.951× | 0.0% | -0.3% to +0.3% |
| Merge Sort, small | 0.965× | 0.909× ✓ | 0.879× to 0.971× | +6.2% | -1.2% to +11.0% |
| MD KNN, large | 0.858× | 0.862× ✓ | 0.841× to 0.874× | -0.6% | -3.1% to +1.8% |
| Stencil 3D, small | 0.897× | 0.860× ✓ | 0.797× to 0.911× | +4.3% | -4.3% to +14.2% |
| MD KNN, stock | 0.829× | 0.827× ✓ | 0.808× to 0.853× | +0.3% | -2.9% to +4.1% |
| Stencil 3D, stock | 0.603× | 0.603× ✓ | 0.586× to 0.628× | 0.0% | -4.0% to +4.2% |
| Merge Sort, stock | 0.627× | 0.575× ✓ | 0.570× to 0.594× | +9.1% | +5.4% to +11.1% |
| Needleman–Wunsch, stock | 0.551× | 0.549× ✓ | 0.538× to 0.555× | +0.3% | -1.1% to +2.4% |
| Merge Sort, large | 0.547× | 0.512× ✓ | 0.510× to 0.514× | +6.8% | +6.1% to +7.6% |
| Needleman–Wunsch, large | 0.444× | 0.448× ✓ | 0.440× to 0.453× | -0.9% | -1.6% to +0.5% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.815× | 2.611× | 1.852× to 2.787× | +7.8% | -0.3% to +51.0% |
| Stencil 2D, stock | 2.426× | 2.434× | 2.357× to 2.542× | -0.3% | -6.4% to +4.1% |
| Stencil 2D, small | 2.369× | 2.290× | 2.096× to 2.473× | +3.4% | -3.4% to +14.5% |
| SpMV ELLPACK, large | 1.925× | 2.011× | 1.907× to 2.106× | -4.3% | -8.4% to +0.6% |
| SpMV CRS, large | 1.333× | 1.585× | 1.315× to 1.712× | -15.9% | -23.2% to +11.7% |
| SpMV CRS, small | 1.607× | 1.535× | 1.424× to 1.679× | +4.7% | -3.3% to +13.1% |
| Stencil 2D, large | 1.521× | 1.534× | 1.506× to 1.579× | -0.8% | -3.6% to +1.3% |
| SpMV ELLPACK, small | 1.484× | 1.483× | 1.376× to 1.679× | 0.0% | -7.4% to +10.3% |
| MD Grid, small | 1.539× | 1.462× | 1.423× to 1.572× | +5.3% | -3.2% to +14.1% |
| Radix Sort, small | 1.459× | 1.427× | 1.414× to 1.466× | +2.2% | +0.1% to +3.5% |
| Needleman–Wunsch, small | 1.382× | 1.385× | 1.338× to 1.454× | -0.2% | -5.1% to +5.8% |
| SpMV CRS, stock | 1.558× | 1.366× | 1.231× to 1.616× | +14.1% | -8.5% to +33.6% |
| Radix Sort, large | 1.320× | 1.313× | 1.304× to 1.321× | +0.5% | -0.6% to +1.3% |
| MD KNN, small | 1.273× | 1.303× | 1.237× to 1.385× | -2.3% | -7.7% to +3.7% |
| Radix Sort, stock | 1.237× | 1.228× | 1.212× to 1.246× | +0.7% | -0.8% to +1.9% |
| MD Grid, stock | 1.176× | 1.190× | 1.091× to 1.216× | -1.1% | -4.4% to +7.3% |
| Stencil 3D, small | 1.158× | 1.079× | 0.975× to 1.221× | +7.4% | -5.4% to +17.3% |
| MD Grid, large | 0.977× | 0.975× ✓ | 0.968× to 0.986× | +0.2% | -2.4% to +0.8% |
| Backprop, small | 0.979× | 0.973× ✓ | 0.960× to 0.981× | +0.6% | -0.5% to +2.0% |
| Backprop, stock | 0.947× | 0.947× ✓ | 0.945× to 0.948× | +0.1% | -0.1% to +0.3% |
| Backprop, large | 0.947× | 0.946× ✓ | 0.945× to 0.948× | +0.1% | -0.1% to +0.2% |
| Stencil 3D, large | 0.925× | 0.941× ✓ | 0.913× to 0.978× | -1.7% | -5.8% to +1.9% |
| MD KNN, stock | 0.983× | 0.889× ✓ | 0.833× to 0.930× | +10.5% | +3.7% to +17.6% |
| Merge Sort, small | 0.914× | 0.849× ✓ | 0.824× to 0.861× | +7.7% | +4.5% to +12.2% |
| MD KNN, large | 0.817× | 0.814× ✓ | 0.799× to 0.828× | +0.4% | -3.0% to +2.5% |
| Needleman–Wunsch, stock | 0.598× | 0.595× ✓ | 0.581× to 0.609× | +0.6% | -2.0% to +3.2% |
| Merge Sort, stock | 0.606× | 0.558× ✓ | 0.550× to 0.569× | +8.5% | +3.5% to +11.0% |
| Stencil 3D, stock | 0.537× | 0.525× ✓ | 0.507× to 0.549× | +2.2% | -4.0% to +6.6% |
| Merge Sort, large | 0.542× | 0.503× ✓ | 0.501× to 0.505× | +7.8% | +7.1% to +8.3% |
| Needleman–Wunsch, large | 0.458× | 0.456× ✓ | 0.452× to 0.462× | +0.4% | -0.7% to +2.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.481× | 9.478× | 9.252× to 9.604× | 0.0% | -0.9% to +0.9% |
| AES | 8.833× | 8.861× | 7.571× to 9.057× | -0.3% | -3.4% to +6.5% |
| Viterbi | 8.107× | 8.119× | 8.081× to 8.156× | -0.1% | -0.6% to +0.3% |
| FFT Transpose | 6.692× | 6.601× | 6.516× to 6.688× | +1.4% | -0.8% to +2.8% |
| BFS Queue | 2.744× | 2.856× | 2.711× to 2.996× | -3.9% | -8.6% to +1.1% |
| BFS Bulk | 2.405× | 2.376× | 2.308× to 2.491× | +1.2% | -4.2% to +7.2% |
| GEMM Blocked | 2.250× | 2.240× | 2.206× to 2.274× | +0.5% | -0.8% to +1.4% |
| KMP | 1.748× | 1.742× | 1.199× to 1.770× | +0.3% | -0.1% to +0.9% |
| GEMM Cubic | 0.274× | 0.273× ✓ | 0.271× to 0.275× | +0.2% | -0.5% to +1.1% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.393× | 9.295× | 8.417× to 10.132× | +1.0% | -1.4% to +3.6% |
| FFT | 9.170× | 9.211× | 8.960× to 9.397× | -0.4% | -1.3% to +0.6% |
| Viterbi | 8.133× | 8.126× | 8.081× to 8.154× | +0.1% | -0.2% to +0.5% |
| FFT Transpose | 6.495× | 6.539× | 6.314× to 6.637× | -0.7% | -2.5% to +1.7% |
| BFS Queue | 2.886× | 2.835× | 2.655× to 2.990× | +1.8% | -6.4% to +8.8% |
| BFS Bulk | 2.317× | 2.240× | 2.171× to 2.417× | +3.4% | -5.1% to +7.9% |
| GEMM Blocked | 2.135× | 2.129× | 2.096× to 2.151× | +0.3% | -0.4% to +0.6% |
| KMP | 1.765× | 1.767× | 1.741× to 1.781× | -0.1% | -0.3% to +0.7% |
| GEMM Cubic | 0.270× | 0.268× ✓ | 0.265× to 0.270× | +0.7% | -0.7% to +2.0% |
