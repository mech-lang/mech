# MachSuite matched confidence intervals

Previous compiler `77fcecb4f3` and new compiler `6093e48721` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.331× → 1.294× | +2.9% | 1/10 | 1.459× → 1.421× | +2.6% | 0/10 |
| Stock | 1.131× → 1.134× | -0.3% | 4/10 | 1.147× → 1.135× | +1.0% | 4/10 |
| Large | 1.031× → 1.018× | +1.2% | 3/10 | 1.074× → 1.067× | +0.7% | 3/10 |
| Optimization | 1.158× → 1.143× | +1.3% | 8/30 | 1.216× → 1.198× | +1.5% | 7/30 |
| Holdout | 3.143× → 3.165× | -0.7% | 1/9 | 3.143× → 3.112× | +1.0% | 1/9 |
| All 39 | 1.458× → 1.446× | +0.8% | 9/39 | 1.514× → 1.494× | +1.3% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.049× | 1.994× | 1.939× to 2.051× | +2.8% | 0.0% to +6.9% |
| SpMV CRS, stock | 1.750× | 1.912× | 1.606× to 2.230× | -8.4% | -21.6% to +9.6% |
| MD Grid, small | 1.953× | 1.876× | 1.652× to 1.989× | +4.1% | -9.9% to +17.3% |
| SpMV ELLPACK, stock | 1.894× | 1.837× | 1.775× to 1.967× | +3.1% | -5.1% to +11.6% |
| SpMV CRS, small | 1.575× | 1.635× | 1.486× to 1.718× | -3.7% | -7.4% to +5.9% |
| SpMV ELLPACK, small | 1.654× | 1.585× | 1.520× to 1.728× | +4.4% | -4.1% to +8.0% |
| MD KNN, small | 1.467× | 1.467× | 1.405× to 1.514× | 0.0% | -4.9% to +5.4% |
| Radix Sort, small | 1.459× | 1.464× | 1.447× to 1.493× | -0.3% | -2.1% to +1.4% |
| MD Grid, stock | 1.280× | 1.380× | 1.182× to 1.437× | -7.2% | -17.1% to +16.3% |
| SpMV ELLPACK, large | 1.282× | 1.351× | 1.260× to 1.451× | -5.1% | -11.8% to +2.1% |
| Stencil 3D, large | 1.323× | 1.316× | 1.282× to 1.346× | +0.5% | -1.7% to +3.1% |
| Stencil 2D, large | 1.307× | 1.309× | 1.280× to 1.337× | -0.1% | -2.6% to +1.3% |
| Radix Sort, large | 1.289× | 1.297× | 1.277× to 1.309× | -0.6% | -2.1% to +2.3% |
| MD Grid, large | 1.233× | 1.233× | 1.150× to 1.241× | 0.0% | -8.3% to +6.7% |
| Radix Sort, stock | 1.181× | 1.172× | 1.162× to 1.190× | +0.8% | -0.9% to +2.0% |
| Merge Sort, small | 1.139× | 1.153× | 1.121× to 1.192× | -1.3% | -4.5% to +2.1% |
| Needleman–Wunsch, small | 1.422× | 1.119× | 1.093× to 1.142× | +27.1% | +21.2% to +32.6% |
| SpMV CRS, large | 1.142× | 1.095× | 1.046× to 1.262× | +4.3% | -10.0% to +9.8% |
| Backprop, small | 1.077× | 1.068× | 1.054× to 1.073× | +0.8% | -0.6% to +2.2% |
| Backprop, stock | 1.034× | 1.034× | 1.031× to 1.035× | 0.0% | -0.2% to +0.3% |
| Backprop, large | 1.028× | 1.028× | 1.026× to 1.029× | 0.0% | -0.2% to +0.2% |
| Stencil 2D, small | 1.037× | 1.009× | 0.923× to 1.075× | +2.7% | -3.6% to +9.4% |
| MD KNN, stock | 0.897× | 0.907× ✓ | 0.877× to 0.945× | -1.1% | -4.9% to +2.1% |
| Stencil 3D, small | 0.888× | 0.903× ✓ | 0.821× to 0.969× | -1.6% | -11.1% to +9.8% |
| Merge Sort, stock | 0.826× | 0.835× ✓ | 0.825× to 0.849× | -1.1% | -2.1% to +1.7% |
| MD KNN, large | 0.836× | 0.824× ✓ | 0.814× to 0.842× | +1.4% | -0.6% to +3.0% |
| Merge Sort, large | 0.779× | 0.780× ✓ | 0.777× to 0.783× | -0.2% | -0.7% to +0.4% |
| Stencil 3D, stock | 0.722× | 0.735× ✓ | 0.722× to 0.762× | -1.7% | -5.0% to +1.5% |
| Needleman–Wunsch, stock | 0.602× | 0.542× ✓ | 0.532× to 0.553× | +11.1% | +8.4% to +13.3% |
| Needleman–Wunsch, large | 0.502× | 0.446× ✓ | 0.440× to 0.452× | +12.5% | +11.0% to +13.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.203× | 2.530× | 2.000× to 2.869× | -12.9% | -22.9% to +15.1% |
| Stencil 2D, stock | 2.442× | 2.508× | 2.371× to 2.550× | -2.6% | -5.2% to +2.0% |
| Stencil 2D, small | 2.145× | 2.048× | 1.929× to 2.251× | +4.7% | -4.5% to +12.2% |
| Needleman–Wunsch, small | 1.814× | 1.695× | 1.628× to 1.768× | +7.0% | +2.4% to +10.8% |
| MD Grid, small | 1.709× | 1.621× | 1.533× to 1.917× | +5.5% | -17.4% to +21.7% |
| SpMV CRS, small | 1.611× | 1.556× | 1.447× to 1.622× | +3.6% | -1.1% to +11.9% |
| SpMV ELLPACK, small | 1.643× | 1.554× | 1.400× to 1.667× | +5.7% | -4.4% to +11.9% |
| Stencil 2D, large | 1.525× | 1.547× | 1.525× to 1.577× | -1.4% | -2.7% to +1.2% |
| SpMV CRS, large | 1.408× | 1.507× | 1.404× to 1.686× | -6.5% | -16.5% to +3.4% |
| SpMV ELLPACK, large | 1.479× | 1.449× | 1.407× to 1.518× | +2.1% | -2.8% to +6.6% |
| Radix Sort, small | 1.434× | 1.439× | 1.423× to 1.459× | -0.4% | -2.1% to +1.4% |
| Radix Sort, large | 1.323× | 1.320× | 1.312× to 1.329× | +0.2% | -0.3% to +1.1% |
| Stencil 3D, large | 1.296× | 1.292× | 1.272× to 1.314× | +0.3% | -1.0% to +1.8% |
| MD KNN, small | 1.292× | 1.262× | 1.185× to 1.344× | +2.4% | -4.2% to +9.1% |
| SpMV CRS, stock | 1.245× | 1.226× | 1.167× to 1.304× | +1.6% | -5.9% to +9.9% |
| MD Grid, large | 1.232× | 1.224× | 1.089× to 1.234× | +0.6% | -0.3% to +12.9% |
| Stencil 3D, small | 1.162× | 1.216× | 1.143× to 1.271× | -4.4% | -11.1% to +2.2% |
| Radix Sort, stock | 1.220× | 1.211× | 1.202× to 1.226× | +0.7% | -0.4% to +2.2% |
| MD Grid, stock | 1.293× | 1.179× | 1.137× to 1.407× | +9.7% | -18.0% to +20.6% |
| Backprop, small | 1.066× | 1.063× | 1.056× to 1.074× | +0.2% | -0.9% to +1.0% |
| Merge Sort, small | 1.080× | 1.053× | 1.041× to 1.083× | +2.5% | -1.1% to +5.3% |
| Backprop, stock | 1.033× | 1.030× | 1.027× to 1.032× | +0.3% | 0.0% to +0.6% |
| Backprop, large | 1.026× | 1.027× | 1.024× to 1.028× | -0.1% | -0.3% to +0.2% |
| MD KNN, stock | 0.977× | 0.963× ✓ | 0.943× to 0.994× | +1.5% | -1.8% to +4.2% |
| Merge Sort, stock | 0.807× | 0.809× ✓ | 0.797× to 0.822× | -0.1% | -1.7% to +1.4% |
| Merge Sort, large | 0.773× | 0.772× ✓ | 0.770× to 0.773× | +0.2% | -0.1% to +0.5% |
| MD KNN, large | 0.737× | 0.743× ✓ | 0.729× to 0.753× | -0.8% | -2.5% to +1.6% |
| Stencil 3D, stock | 0.705× | 0.685× ✓ | 0.675× to 0.702× | +2.9% | 0.0% to +4.9% |
| Needleman–Wunsch, stock | 0.648× | 0.582× ✓ | 0.574× to 0.593× | +11.4% | +9.9% to +13.7% |
| Needleman–Wunsch, large | 0.521× | 0.460× ✓ | 0.454× to 0.466× | +13.3% | +12.4% to +14.3% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.336× | 9.329× | 9.109× to 9.514× | +0.1% | -1.7% to +0.8% |
| Viterbi | 8.546× | 8.559× | 8.407× to 8.687× | -0.1% | -0.6% to +0.5% |
| AES | 7.897× | 8.001× | 7.214× to 8.993× | -1.3% | -4.8% to +3.4% |
| FFT Transpose | 6.692× | 6.812× | 6.646× to 6.917× | -1.8% | -3.1% to +0.8% |
| BFS Queue | 2.712× | 2.886× | 2.706× to 3.046× | -6.0% | -11.1% to +0.2% |
| GEMM Blocked | 2.417× | 2.401× | 2.369× to 2.439× | +0.6% | -2.4% to +2.9% |
| BFS Bulk | 2.320× | 2.312× | 2.252× to 2.396× | +0.4% | -3.2% to +3.8% |
| KMP | 1.741× | 1.729× | 1.444× to 1.774× | +0.7% | -1.9% to +4.4% |
| GEMM Cubic | 0.268× | 0.265× ✓ | 0.261× to 0.268× | +1.3% | -0.8% to +3.0% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.719× | 9.373× | 8.844× to 10.455× | +3.7% | 0.0% to +5.9% |
| FFT | 9.116× | 9.225× | 9.042× to 9.387× | -1.2% | -2.4% to +0.9% |
| Viterbi | 8.556× | 8.565× | 8.472× to 8.654× | -0.1% | -0.9% to +0.4% |
| FFT Transpose | 6.636× | 6.595× | 6.500× to 6.735× | +0.6% | -1.5% to +2.7% |
| BFS Queue | 2.735× | 2.635× | 2.474× to 2.747× | +3.8% | -3.6% to +11.2% |
| GEMM Blocked | 2.287× | 2.248× | 2.209× to 2.281× | +1.7% | -0.5% to +3.2% |
| BFS Bulk | 2.120× | 2.120× | 2.086× to 2.204× | 0.0% | -2.0% to +3.6% |
| KMP | 1.719× | 1.732× | 1.685× to 1.773× | -0.7% | -2.4% to +0.3% |
| GEMM Cubic | 0.261× | 0.258× ✓ | 0.256× to 0.266× | +1.4% | -1.2% to +2.6% |
