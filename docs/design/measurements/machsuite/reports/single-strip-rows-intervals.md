# MachSuite matched confidence intervals

Previous compiler `bef5b707d6` and new compiler `f07c0d6338` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.238× → 1.273× | -2.7% | 3/10 | 1.355× → 1.360× | -0.4% | 2/10 |
| Stock | 1.020× → 1.047× | -2.6% | 5/10 | 1.090× → 1.074× | +1.5% | 5/10 |
| Large | 0.922× → 0.911× | +1.2% | 6/10 | 0.987× → 1.001× | -1.4% | 6/10 |
| Optimization | 1.052× → 1.067× | -1.4% | 14/30 | 1.134× → 1.135× | -0.1% | 13/30 |
| Holdout | 3.246× → 3.228× | +0.6% | 1/9 | 3.325× → 3.350× | -0.8% | 1/9 |
| All 39 | 1.364× → 1.377× | -0.9% | 15/39 | 1.453× → 1.457× | -0.2% | 14/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.001× | 2.342× | 1.890× to 2.715× | -14.6% | -28.0% to +10.5% |
| Stencil 2D, stock | 1.976× | 1.982× | 1.881× to 2.108× | -0.3% | -4.7% to +3.7% |
| MD Grid, small | 1.648× | 1.767× | 1.684× to 1.844× | -6.7% | -12.9% to +0.8% |
| SpMV CRS, stock | 1.534× | 1.689× | 1.354× to 1.984× | -9.2% | -17.1% to 0.0% |
| SpMV ELLPACK, small | 1.618× | 1.605× | 1.526× to 1.726× | +0.8% | -7.8% to +6.9% |
| SpMV CRS, small | 1.514× | 1.588× | 1.460× to 1.718× | -4.6% | -12.2% to +3.7% |
| MD KNN, small | 1.538× | 1.553× | 1.450× to 1.612× | -0.9% | -7.8% to +6.6% |
| Radix Sort, small | 1.484× | 1.496× | 1.474× to 1.539× | -0.8% | -4.0% to +1.9% |
| Stencil 2D, large | 1.310× | 1.319× | 1.284× to 1.354× | -0.7% | -3.4% to +2.2% |
| Needleman–Wunsch, small | 1.315× | 1.289× | 1.250× to 1.380× | +2.0% | -11.5% to +7.0% |
| Radix Sort, large | 1.313× | 1.283× | 1.269× to 1.311× | +2.3% | -1.0% to +3.6% |
| SpMV ELLPACK, large | 1.273× | 1.215× | 1.140× to 1.323× | +4.8% | -4.4% to +11.3% |
| MD Grid, stock | 1.196× | 1.197× | 1.086× to 1.210× | -0.1% | -8.8% to +10.2% |
| Radix Sort, stock | 1.193× | 1.179× | 1.171× to 1.197× | +1.1% | -0.2% to +1.9% |
| SpMV CRS, large | 1.214× | 1.143× | 1.076× to 1.238× | +6.2% | -7.6% to +36.1% |
| Stencil 2D, small | 0.927× | 1.018× | 0.964× to 1.113× | -8.9% | -16.4% to -1.9% |
| Backprop, small | 0.985× | 0.985× ✓ | 0.978× to 0.989× | 0.0% | -0.8% to +0.7% |
| MD Grid, large | 0.975× | 0.975× ✓ | 0.937× to 0.980× | 0.0% | -0.7% to +3.9% |
| Backprop, stock | 0.950× | 0.951× ✓ | 0.950× to 0.954× | -0.1% | -0.6% to +0.2% |
| Backprop, large | 0.948× | 0.948× ✓ | 0.947× to 0.949× | 0.0% | -0.1% to +0.2% |
| Stencil 3D, large | 0.937× | 0.930× ✓ | 0.906× to 0.953× | +0.8% | -2.8% to +3.7% |
| Merge Sort, small | 0.932× | 0.911× ✓ | 0.896× to 0.946× | +2.3% | -2.2% to +4.3% |
| Stencil 3D, small | 0.819× | 0.906× ✓ | 0.837× to 0.955× | -9.6% | -14.1% to +0.8% |
| MD KNN, large | 0.854× | 0.864× ✓ | 0.848× to 0.883× | -1.1% | -3.5% to +2.3% |
| MD KNN, stock | 0.803× | 0.808× ✓ | 0.791× to 0.826× | -0.6% | -3.9% to +2.4% |
| Stencil 3D, stock | 0.575× | 0.581× ✓ | 0.563× to 0.600× | -1.1% | -3.2% to +2.5% |
| Merge Sort, stock | 0.580× | 0.573× ✓ | 0.565× to 0.580× | +1.2% | -1.3% to +2.7% |
| Needleman–Wunsch, stock | 0.552× | 0.556× ✓ | 0.545× to 0.570× | -0.9% | -3.3% to +1.6% |
| Merge Sort, large | 0.510× | 0.510× ✓ | 0.508× to 0.513× | 0.0% | -0.6% to +0.8% |
| Needleman–Wunsch, large | 0.442× | 0.443× ✓ | 0.439× to 0.448× | -0.1% | -1.2% to +0.8% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.031× | 2.594× | 1.812× to 3.001× | +16.9% | -11.6% to +63.2% |
| Stencil 2D, stock | 2.404× | 2.420× | 2.339× to 2.533× | -0.7% | -4.2% to +2.7% |
| Stencil 2D, small | 2.417× | 2.279× | 2.052× to 2.417× | +6.1% | -0.1% to +13.7% |
| SpMV ELLPACK, large | 2.023× | 1.965× | 1.774× to 2.049× | +3.0% | -3.3% to +15.2% |
| SpMV ELLPACK, small | 1.491× | 1.649× | 1.500× to 1.821× | -9.6% | -16.7% to 0.0% |
| SpMV CRS, large | 1.393× | 1.633× | 1.302× to 1.737× | -14.7% | -24.1% to +17.8% |
| SpMV CRS, small | 1.518× | 1.625× | 1.500× to 1.796× | -6.6% | -16.0% to +2.3% |
| SpMV CRS, stock | 1.600× | 1.552× | 1.264× to 1.716× | +3.1% | -18.6% to +26.1% |
| Stencil 2D, large | 1.509× | 1.531× | 1.500× to 1.544× | -1.4% | -3.2% to +0.8% |
| MD Grid, small | 1.542× | 1.507× | 1.433× to 1.654× | +2.4% | -7.7% to +8.2% |
| Radix Sort, small | 1.445× | 1.462× | 1.435× to 1.495× | -1.1% | -3.5% to +2.2% |
| Needleman–Wunsch, small | 1.375× | 1.454× | 1.386× to 1.591× | -5.4% | -13.7% to 0.0% |
| Radix Sort, large | 1.320× | 1.323× | 1.310× to 1.333× | -0.2% | -0.8% to +0.4% |
| MD KNN, small | 1.316× | 1.271× | 1.185× to 1.338× | +3.5% | -1.1% to +11.1% |
| Radix Sort, stock | 1.216× | 1.220× | 1.206× to 1.230× | -0.3% | -0.9% to +1.5% |
| MD Grid, stock | 1.152× | 1.130× | 1.027× to 1.159× | +2.0% | -1.8% to +12.3% |
| Stencil 3D, small | 1.184× | 1.105× | 1.050× to 1.169× | +7.1% | 0.0% to +16.2% |
| Backprop, small | 0.979× | 0.974× ✓ | 0.959× to 0.981× | +0.6% | -0.2% to +2.1% |
| MD Grid, large | 0.969× | 0.967× ✓ | 0.904× to 0.973× | +0.2% | -0.2% to +7.4% |
| Backprop, stock | 0.949× | 0.948× ✓ | 0.947× to 0.950× | +0.1% | -0.2% to +0.3% |
| Backprop, large | 0.946× | 0.947× ✓ | 0.945× to 0.950× | -0.1% | -0.4% to +0.1% |
| MD KNN, stock | 0.890× | 0.916× ✓ | 0.867× to 0.966× | -2.8% | -11.4% to +5.7% |
| Stencil 3D, large | 0.905× | 0.909× ✓ | 0.888× to 0.930× | -0.5% | -2.8% to +2.8% |
| Merge Sort, small | 0.817× | 0.811× ✓ | 0.783× to 0.843× | +0.7% | -4.7% to +3.8% |
| MD KNN, large | 0.816× | 0.805× ✓ | 0.790× to 0.813× | +1.3% | -0.1% to +3.4% |
| Needleman–Wunsch, stock | 0.590× | 0.600× ✓ | 0.590× to 0.608× | -1.7% | -3.7% to +0.1% |
| Merge Sort, stock | 0.560× | 0.552× ✓ | 0.548× to 0.561× | +1.6% | -0.9% to +3.7% |
| Stencil 3D, stock | 0.517× | 0.527× ✓ | 0.507× to 0.545× | -1.9% | -5.0% to +2.7% |
| Merge Sort, large | 0.504× | 0.504× ✓ | 0.501× to 0.507× | 0.0% | -0.5% to +0.7% |
| Needleman–Wunsch, large | 0.456× | 0.458× ✓ | 0.453× to 0.462× | -0.4% | -0.9% to +0.8% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.328× | 10.864× | 10.656× to 12.077× | +4.3% | +1.0% to +6.0% |
| FFT | 9.163× | 9.153× | 9.027× to 9.424× | +0.1% | -1.0% to +0.9% |
| Viterbi | 8.096× | 8.098× | 8.071× to 8.139× | 0.0% | -0.4% to +0.3% |
| FFT Transpose | 6.856× | 6.895× | 6.747× to 7.114× | -0.6% | -1.8% to +1.5% |
| BFS Queue | 2.692× | 2.697× | 2.591× to 2.803× | -0.2% | -3.6% to +6.4% |
| BFS Bulk | 2.392× | 2.352× | 2.278× to 2.431× | +1.7% | -2.0% to +4.0% |
| GEMM Blocked | 2.245× | 2.244× | 2.222× to 2.263× | 0.0% | -0.9% to +1.5% |
| KMP | 1.765× | 1.771× | 1.745× to 1.775× | -0.3% | -0.6% to +0.1% |
| GEMM Cubic | 0.272× | 0.272× ✓ | 0.269× to 0.276× | +0.2% | -1.2% to +1.2% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.444× | 15.776× | 13.923× to 16.112× | -2.1% | -5.5% to +1.4% |
| FFT | 9.006× | 9.010× | 8.877× to 9.141× | 0.0% | -0.9% to +0.8% |
| Viterbi | 8.143× | 8.141× | 8.096× to 8.177× | 0.0% | -0.4% to +0.5% |
| FFT Transpose | 6.778× | 6.801× | 6.698× to 6.920× | -0.3% | -1.8% to +1.0% |
| BFS Queue | 2.874× | 2.963× | 2.753× to 3.102× | -3.0% | -9.9% to +6.3% |
| BFS Bulk | 2.250× | 2.250× | 2.158× to 2.347× | 0.0% | -3.7% to +4.9% |
| GEMM Blocked | 2.125× | 2.133× | 2.086× to 2.165× | -0.4% | -1.0% to +0.4% |
| KMP | 1.759× | 1.759× | 1.739× to 1.769× | 0.0% | -0.3% to +0.3% |
| GEMM Cubic | 0.267× | 0.270× ✓ | 0.267× to 0.275× | -0.9% | -2.5% to +0.1% |
