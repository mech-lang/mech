# MachSuite matched confidence intervals

Previous compiler `e7c57b3e4d` and new compiler `9d0ae23194` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.294× → 1.289× | +0.4% | 3/10 | 1.336× → 1.322× | +1.0% | 2/10 |
| Stock | 1.054× → 1.056× | -0.2% | 5/10 | 1.093× → 1.079× | +1.3% | 5/10 |
| Large | 0.924× → 0.933× | -1.0% | 5/10 | 1.002× → 0.993× | +0.8% | 6/10 |
| Optimization | 1.080× → 1.083× | -0.3% | 13/30 | 1.135× → 1.123× | +1.1% | 13/30 |
| Holdout | 3.165× → 3.153× | +0.4% | 1/9 | 3.170× → 3.142× | +0.9% | 1/9 |
| All 39 | 1.384× → 1.386× | -0.1% | 14/39 | 1.439× → 1.424× | +1.0% | 14/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.249× | 2.538× | 2.134× to 2.793× | -11.4% | -23.0% to +17.5% |
| Stencil 2D, stock | 2.031× | 2.055× | 1.889× to 2.159× | -1.2% | -5.2% to +2.8% |
| SpMV CRS, small | 1.514× | 1.643× | 1.473× to 1.832× | -7.8% | -16.6% to +5.4% |
| SpMV ELLPACK, small | 1.683× | 1.643× | 1.501× to 1.752× | +2.5% | -4.8% to +12.1% |
| MD KNN, small | 1.582× | 1.610× | 1.458× to 1.717× | -1.8% | -10.1% to +9.0% |
| MD Grid, small | 1.863× | 1.607× | 1.448× to 1.667× | +16.0% | +1.0% to +29.7% |
| SpMV CRS, stock | 1.715× | 1.525× | 1.262× to 1.812× | +12.4% | -7.7% to +24.5% |
| Radix Sort, small | 1.508× | 1.487× | 1.464× to 1.526× | +1.4% | -1.4% to +4.3% |
| SpMV CRS, large | 1.217× | 1.363× | 1.091× to 1.581× | -10.7% | -28.3% to +20.5% |
| Stencil 2D, large | 1.309× | 1.311× | 1.278× to 1.355× | -0.1% | -3.3% to +2.5% |
| Needleman–Wunsch, small | 1.310× | 1.296× | 1.221× to 1.359× | +1.1% | -7.2% to +9.1% |
| Radix Sort, large | 1.316× | 1.290× | 1.276× to 1.311× | +2.0% | -0.1% to +3.1% |
| SpMV ELLPACK, large | 1.179× | 1.224× | 1.147× to 1.326× | -3.7% | -9.5% to +3.5% |
| MD Grid, stock | 1.191× | 1.217× | 1.163× to 1.234× | -2.1% | -4.3% to +1.7% |
| Radix Sort, stock | 1.204× | 1.188× | 1.172× to 1.203× | +1.3% | -0.3% to +2.6% |
| Stencil 2D, small | 1.087× | 1.107× | 1.027× to 1.160× | -1.8% | -11.1% to +3.5% |
| Backprop, small | 0.987× | 0.985× ✓ | 0.976× to 0.989× | +0.2% | -0.2% to +1.0% |
| MD Grid, large | 0.995× | 0.983× ✓ | 0.973× to 0.987× | +1.3% | +0.4% to +2.2% |
| Stencil 3D, large | 0.997× | 0.972× | 0.957× to 1.022× | +2.6% | -2.8% to +5.0% |
| Backprop, large | 0.949× | 0.950× ✓ | 0.949× to 0.952× | -0.1% | -0.4% to +0.1% |
| Backprop, stock | 0.952× | 0.950× ✓ | 0.948× to 0.951× | +0.3% | 0.0% to +0.5% |
| Merge Sort, small | 0.938× | 0.932× ✓ | 0.885× to 0.959× | +0.6% | -3.1% to +5.6% |
| Stencil 3D, small | 0.881× | 0.925× ✓ | 0.864× to 0.969× | -4.8% | -11.3% to +3.3% |
| MD KNN, large | 0.854× | 0.859× ✓ | 0.845× to 0.883× | -0.7% | -3.4% to +1.7% |
| MD KNN, stock | 0.847× | 0.818× ✓ | 0.804× to 0.843× | +3.5% | -0.6% to +5.9% |
| Stencil 3D, stock | 0.594× | 0.596× ✓ | 0.578× to 0.676× | -0.3% | -11.7% to +3.3% |
| Merge Sort, stock | 0.572× | 0.587× ✓ | 0.578× to 0.595× | -2.5% | -3.9% to -0.9% |
| Needleman–Wunsch, stock | 0.547× | 0.551× ✓ | 0.538× to 0.558× | -0.7% | -2.2% to +1.9% |
| Merge Sort, large | 0.514× | 0.511× ✓ | 0.509× to 0.516× | +0.5% | -0.7% to +1.3% |
| Needleman–Wunsch, large | 0.445× | 0.444× ✓ | 0.440× to 0.450× | +0.3% | -0.9% to +1.3% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.759× | 2.634× | 2.019× to 2.798× | +4.7% | -4.0% to +39.2% |
| Stencil 2D, stock | 2.374× | 2.382× | 2.322× to 2.442× | -0.3% | -2.4% to +2.8% |
| Stencil 2D, small | 2.125× | 2.325× | 2.143× to 2.543× | -8.6% | -15.7% to 0.0% |
| SpMV ELLPACK, large | 1.955× | 1.966× | 1.846× to 2.090× | -0.6% | -6.0% to +7.5% |
| SpMV CRS, stock | 1.635× | 1.673× | 1.471× to 1.824× | -2.3% | -22.4% to +11.6% |
| SpMV CRS, small | 1.607× | 1.536× | 1.466× to 1.741× | +4.6% | -6.7% to +9.5% |
| SpMV ELLPACK, small | 1.525× | 1.525× | 1.434× to 1.637× | 0.0% | -8.4% to +12.5% |
| Stencil 2D, large | 1.539× | 1.518× | 1.496× to 1.558× | +1.4% | -2.5% to +3.8% |
| SpMV CRS, large | 1.562× | 1.486× | 1.267× to 1.685× | +5.1% | -17.6% to +39.7% |
| Radix Sort, small | 1.508× | 1.459× | 1.444× to 1.480× | +3.4% | -0.2% to +5.0% |
| Needleman–Wunsch, small | 1.436× | 1.394× | 1.349× to 1.429× | +3.0% | -2.6% to +11.1% |
| MD Grid, small | 1.481× | 1.335× | 1.260× to 1.494× | +10.9% | -1.7% to +20.8% |
| Radix Sort, large | 1.319× | 1.317× | 1.307× to 1.327× | +0.2% | -0.4% to +1.1% |
| MD KNN, small | 1.228× | 1.272× | 1.217× to 1.343× | -3.5% | -9.4% to +0.6% |
| Radix Sort, stock | 1.219× | 1.220× | 1.205× to 1.232× | -0.1% | -1.2% to +1.3% |
| MD Grid, stock | 1.165× | 1.146× | 1.132× to 1.162× | +1.7% | -5.5% to +3.3% |
| Stencil 3D, small | 1.102× | 1.090× | 1.050× to 1.169× | +1.2% | -11.6% to +7.3% |
| Backprop, small | 0.980× | 0.978× ✓ | 0.975× to 0.982× | +0.1% | -0.3% to +0.6% |
| MD Grid, large | 0.983× | 0.970× ✓ | 0.963× to 0.976× | +1.4% | +1.0% to +1.8% |
| Backprop, stock | 0.947× | 0.948× ✓ | 0.946× to 0.949× | -0.1% | -0.5% to +0.2% |
| Backprop, large | 0.946× | 0.947× ✓ | 0.945× to 0.948× | -0.1% | -0.2% to +0.1% |
| Stencil 3D, large | 0.941× | 0.933× ✓ | 0.915× to 0.951× | +0.8% | -1.3% to +2.6% |
| MD KNN, stock | 0.933× | 0.890× ✓ | 0.844× to 0.941× | +4.7% | -3.2% to +12.4% |
| Merge Sort, small | 0.818× | 0.815× ✓ | 0.788× to 0.846× | +0.4% | -4.2% to +3.8% |
| MD KNN, large | 0.816× | 0.810× ✓ | 0.798× to 0.823× | +0.7% | -1.7% to +2.6% |
| Needleman–Wunsch, stock | 0.612× | 0.591× ✓ | 0.583× to 0.604× | +3.7% | +0.8% to +6.2% |
| Merge Sort, stock | 0.550× | 0.556× ✓ | 0.544× to 0.567× | -1.0% | -3.1% to +3.0% |
| Stencil 3D, stock | 0.537× | 0.525× ✓ | 0.510× to 0.544× | +2.2% | -1.9% to +5.6% |
| Merge Sort, large | 0.503× | 0.504× ✓ | 0.502× to 0.506× | -0.1% | -0.6% to +0.9% |
| Needleman–Wunsch, large | 0.457× | 0.459× ✓ | 0.454× to 0.464× | -0.3% | -1.2% to +0.4% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.368× | 9.334× | 9.233× to 9.456× | +0.4% | -0.5% to +0.9% |
| AES | 8.391× | 8.312× | 7.437× to 9.144× | +1.0% | -3.1% to +4.8% |
| Viterbi | 8.086× | 8.074× | 8.051× to 8.130× | +0.2% | -0.6% to +0.6% |
| FFT Transpose | 6.889× | 6.872× | 6.817× to 7.040× | +0.2% | -2.0% to +1.9% |
| BFS Queue | 2.766× | 2.752× | 2.676× to 2.837× | +0.5% | -2.5% to +4.3% |
| BFS Bulk | 2.442× | 2.395× | 2.326× to 2.477× | +2.0% | -2.1% to +8.7% |
| GEMM Blocked | 2.244× | 2.252× | 2.229× to 2.289× | -0.4% | -1.8% to +1.1% |
| KMP | 1.769× | 1.771× | 1.750× to 1.788× | -0.1% | -0.4% to +0.2% |
| GEMM Cubic | 0.271× | 0.272× ✓ | 0.270× to 0.277× | -0.4% | -1.5% to +0.9% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.434× | 9.534× | 8.791× to 10.310× | -1.0% | -4.1% to +2.5% |
| FFT | 9.067× | 9.125× | 9.024× to 9.260× | -0.6% | -1.6% to +0.4% |
| Viterbi | 8.135× | 8.113× | 8.022× to 8.150× | +0.3% | 0.0% to +0.6% |
| FFT Transpose | 6.845× | 6.727× | 6.611× to 6.857× | +1.8% | -0.9% to +2.7% |
| BFS Queue | 2.940× | 2.793× | 2.651× to 2.959× | +5.3% | -2.2% to +10.7% |
| BFS Bulk | 2.289× | 2.241× | 2.171× to 2.331× | +2.1% | -2.7% to +7.1% |
| GEMM Blocked | 2.142× | 2.136× | 2.116× to 2.151× | +0.3% | -0.2% to +1.1% |
| KMP | 1.762× | 1.761× | 1.741× to 1.780× | 0.0% | -0.2% to +0.3% |
| GEMM Cubic | 0.267× | 0.267× ✓ | 0.266× to 0.270× | +0.2% | -1.2% to +1.1% |
