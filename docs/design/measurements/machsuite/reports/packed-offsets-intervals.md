# MachSuite matched confidence intervals

Previous compiler `8da56f539a` and new compiler `16e1e70b0b` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.434× → 1.435× | -0.1% | 0/10 | 1.612× → 1.585× | +1.7% | 0/10 |
| Stock | 1.287× → 1.274× | +1.0% | 3/10 | 1.332× → 1.305× | +2.1% | 3/10 |
| Large | 1.226× → 1.206× | +1.7% | 2/10 | 1.287× → 1.264× | +1.8% | 2/10 |
| Optimization | 1.313× → 1.302× | +0.9% | 5/30 | 1.403× → 1.378× | +1.8% | 5/30 |
| Holdout | 3.558× → 3.574× | -0.4% | 1/9 | 3.503× → 3.508× | -0.1% | 1/9 |
| All 39 | 1.653× → 1.643× | +0.6% | 6/39 | 1.733× → 1.709× | +1.4% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.276× | 2.239× | 2.120× to 2.370× | +1.6% | -1.1% to +6.1% |
| MD Grid, small | 2.106× | 2.067× | 2.000× to 2.165× | +1.9% | -2.5% to +5.0% |
| MD Grid, stock | 1.701× | 1.799× | 1.675× to 1.850× | -5.5% | -9.0% to +5.5% |
| Backprop, small | 1.656× | 1.669× | 1.650× to 1.675× | -0.8% | -1.3% to +0.6% |
| MD KNN, small | 1.688× | 1.666× | 1.581× to 1.711× | +1.3% | -2.6% to +5.4% |
| SpMV CRS, stock | 1.696× | 1.648× | 1.457× to 1.810× | +2.9% | -5.0% to +10.1% |
| Radix Sort, small | 1.767× | 1.643× | 1.601× to 1.677× | +7.5% | +5.5% to +10.9% |
| Backprop, stock | 1.640× | 1.641× | 1.638× to 1.645× | 0.0% | -0.2% to +0.2% |
| MD Grid, large | 1.673× | 1.639× | 1.530× to 1.683× | +2.1% | -6.4% to +9.5% |
| Backprop, large | 1.634× | 1.634× | 1.632× to 1.637× | 0.0% | -0.2% to +0.2% |
| SpMV CRS, small | 1.575× | 1.560× | 1.442× to 1.692× | +1.0% | -7.5% to +8.2% |
| SpMV ELLPACK, small | 1.528× | 1.527× | 1.393× to 1.602× | 0.0% | -9.1% to +9.6% |
| SpMV ELLPACK, stock | 1.457× | 1.491× | 1.367× to 1.595× | -2.3% | -8.9% to +9.0% |
| Radix Sort, large | 1.583× | 1.402× | 1.396× to 1.412× | +12.9% | +12.0% to +13.5% |
| Stencil 2D, large | 1.400× | 1.389× | 1.356× to 1.425× | +0.8% | -1.0% to +2.0% |
| Needleman–Wunsch, small | 1.372× | 1.386× | 1.357× to 1.425× | -1.0% | -3.8% to +1.4% |
| Stencil 3D, large | 1.303× | 1.309× | 1.290× to 1.343× | -0.4% | -2.2% to +0.8% |
| Radix Sort, stock | 1.433× | 1.294× | 1.285× to 1.308× | +10.7% | +9.3% to +11.8% |
| SpMV ELLPACK, large | 1.272× | 1.278× | 1.182× to 1.380× | -0.4% | -9.5% to +8.9% |
| SpMV CRS, large | 1.253× | 1.238× | 1.184× to 1.678× | +1.2% | -26.5% to +39.8% |
| Merge Sort, small | 1.148× | 1.157× | 1.136× to 1.202× | -0.8% | -4.0% to +2.3% |
| MD KNN, stock | 1.144× | 1.135× | 1.105× to 1.162× | +0.8% | -2.1% to +3.0% |
| MD KNN, large | 1.130× | 1.120× | 1.102× to 1.136× | +1.0% | -1.3% to +2.6% |
| Stencil 2D, small | 1.000× | 1.091× | 1.035× to 1.148× | -8.4% | -14.7% to -1.7% |
| Stencil 3D, small | 0.931× | 0.939× | 0.897× to 1.016× | -0.8% | -9.2% to +4.2% |
| Merge Sort, stock | 0.832× | 0.829× ✓ | 0.817× to 0.839× | +0.4% | -1.5% to +1.6% |
| Needleman–Wunsch, stock | 0.794× | 0.786× ✓ | 0.779× to 0.797× | +1.0% | -0.5% to +1.8% |
| Merge Sort, large | 0.777× | 0.776× ✓ | 0.771× to 0.779× | +0.1% | -0.4% to +0.9% |
| Stencil 3D, stock | 0.736× | 0.727× ✓ | 0.708× to 0.744× | +1.3% | -1.9% to +4.8% |
| Needleman–Wunsch, large | 0.697× | 0.696× ✓ | 0.691× to 0.707× | +0.1% | -0.8% to +0.8% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.800× | 2.717× | 2.634× to 2.811× | +3.1% | -0.3% to +4.9% |
| Stencil 2D, small | 2.528× | 2.345× | 2.161× to 2.611× | +7.8% | -4.4% to +15.9% |
| MD Grid, small | 2.017× | 2.086× | 1.992× to 2.267× | -3.3% | -10.4% to +2.5% |
| SpMV ELLPACK, stock | 1.928× | 1.856× | 1.750× to 1.969× | +3.9% | -2.2% to +11.4% |
| Needleman–Wunsch, small | 1.713× | 1.759× | 1.712× to 1.823× | -2.6% | -6.3% to +0.4% |
| Backprop, small | 1.650× | 1.650× | 1.647× to 1.666× | 0.0% | -1.1% to +1.2% |
| Backprop, stock | 1.646× | 1.646× | 1.643× to 1.647× | 0.0% | -0.1% to +0.2% |
| Backprop, large | 1.636× | 1.635× | 1.633× to 1.636× | +0.1% | 0.0% to +0.3% |
| SpMV CRS, small | 1.611× | 1.629× | 1.509× to 1.778× | -1.1% | -10.7% to +7.0% |
| MD Grid, stock | 1.640× | 1.627× | 1.609× to 1.762× | +0.8% | -7.1% to +8.7% |
| Radix Sort, small | 1.757× | 1.600× | 1.576× to 1.637× | +9.8% | +6.7% to +11.7% |
| Stencil 2D, large | 1.618× | 1.590× | 1.563× to 1.612× | +1.8% | +0.1% to +3.6% |
| MD Grid, large | 1.660× | 1.576× | 1.528× to 1.669× | +5.3% | -4.4% to +8.6% |
| SpMV CRS, large | 1.556× | 1.542× | 1.500× to 1.634× | +0.9% | -6.5% to +5.8% |
| SpMV ELLPACK, large | 1.473× | 1.497× | 1.402× to 1.655× | -1.6% | -11.5% to +8.8% |
| MD KNN, small | 1.496× | 1.481× | 1.424× to 1.540× | +1.0% | -3.1% to +5.3% |
| SpMV ELLPACK, small | 1.400× | 1.416× | 1.333× to 1.517× | -1.1% | -8.0% to +7.1% |
| Radix Sort, large | 1.599× | 1.409× | 1.401× to 1.419× | +13.5% | +12.8% to +14.2% |
| SpMV CRS, stock | 1.427× | 1.340× | 1.298× to 1.476× | +6.5% | -4.7% to +15.4% |
| Radix Sort, stock | 1.456× | 1.336× | 1.320× to 1.352× | +9.0% | +7.8% to +10.3% |
| Stencil 3D, large | 1.287× | 1.290× | 1.269× to 1.306× | -0.2% | -1.8% to +2.1% |
| MD KNN, stock | 1.205× | 1.216× | 1.197× to 1.254× | -0.9% | -2.8% to +0.9% |
| Stencil 3D, small | 1.263× | 1.197× | 1.128× to 1.263× | +5.5% | +2.1% to +14.6% |
| MD KNN, large | 1.080× | 1.093× | 1.080× to 1.107× | -1.2% | -2.8% to +0.5% |
| Merge Sort, small | 1.099× | 1.078× | 1.060× to 1.093× | +1.9% | -0.6% to +5.3% |
| Needleman–Wunsch, stock | 0.889× | 0.887× ✓ | 0.874× to 0.900× | +0.2% | -1.3% to +1.4% |
| Merge Sort, stock | 0.807× | 0.812× ✓ | 0.797× to 0.825× | -0.6% | -1.8% to +0.9% |
| Merge Sort, large | 0.771× | 0.768× ✓ | 0.765× to 0.773× | +0.3% | -0.6% to +0.8% |
| Needleman–Wunsch, large | 0.721× | 0.723× ✓ | 0.713× to 0.733× | -0.3% | -1.2% to +0.6% |
| Stencil 3D, stock | 0.672× | 0.677× ✓ | 0.666× to 0.690× | -0.7% | -3.0% to +4.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.343× | 9.259× | 9.146× to 9.486× | +0.9% | -1.3% to +2.4% |
| Viterbi | 8.617× | 8.606× | 8.537× to 8.703× | +0.1% | -0.6% to +0.7% |
| AES | 8.222× | 8.223× | 7.410× to 8.874× | 0.0% | -4.2% to +4.1% |
| FFT Transpose | 6.869× | 6.852× | 6.693× to 6.999× | +0.2% | -2.0% to +1.6% |
| BFS Queue | 3.708× | 3.854× | 3.679× to 3.951× | -3.8% | -6.1% to -0.1% |
| BFS Bulk | 3.058× | 3.084× | 2.974× to 3.169× | -0.9% | -3.9% to +2.7% |
| GEMM Blocked | 2.941× | 2.947× | 2.877× to 3.005× | -0.2% | -2.1% to +2.3% |
| KMP | 2.252× | 2.247× | 2.194× to 2.305× | +0.2% | -2.1% to +2.1% |
| GEMM Cubic | 0.267× | 0.269× ✓ | 0.264× to 0.273× | -0.6% | -2.5% to +1.5% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.067× | 9.300× | 8.664× to 10.533× | -2.5% | -5.0% to +3.3% |
| FFT | 9.434× | 9.245× | 9.017× to 9.450× | +2.0% | -0.7% to +3.6% |
| Viterbi | 8.703× | 8.741× | 8.608× to 8.889× | -0.4% | -1.2% to 0.0% |
| FFT Transpose | 6.702× | 6.732× | 6.571× to 6.857× | -0.4% | -2.4% to +2.2% |
| BFS Queue | 3.577× | 3.582× | 3.467× to 3.686× | -0.1% | -3.4% to +4.6% |
| GEMM Blocked | 2.763× | 2.791× | 2.755× to 2.837× | -1.0% | -3.0% to +1.5% |
| BFS Bulk | 2.741× | 2.711× | 2.576× to 2.821× | +1.1% | -2.1% to +5.2% |
| KMP | 2.225× | 2.234× | 2.160× to 2.284× | -0.4% | -2.5% to +1.6% |
| GEMM Cubic | 0.264× | 0.262× ✓ | 0.258× to 0.269× | +0.6% | -0.9% to +2.4% |
