# MachSuite matched confidence intervals

Previous compiler `596268c2ad` and new compiler `d7bb5b5fa0` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.384× → 1.383× | +0.1% | 1/10 | 1.532× → 1.514× | +1.2% | 0/10 |
| Stock | 1.219× → 1.210× | +0.8% | 3/10 | 1.284× → 1.274× | +0.8% | 3/10 |
| Large | 1.143× → 1.139× | +0.4% | 3/10 | 1.225× → 1.214× | +1.0% | 3/10 |
| Optimization | 1.245× → 1.240× | +0.4% | 7/30 | 1.341× → 1.328× | +1.0% | 6/30 |
| Holdout | 3.621× → 3.596× | +0.7% | 1/9 | 3.672× → 3.681× | -0.2% | 1/9 |
| All 39 | 1.593× → 1.585× | +0.5% | 8/39 | 1.692× → 1.680× | +0.7% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 2.033× | 2.082× | 1.563× to 2.452× | -2.4% | -19.3% to +15.7% |
| Stencil 2D, stock | 1.975× | 2.000× | 1.881× to 2.092× | -1.3% | -4.7% to +2.2% |
| MD Grid, small | 2.000× | 1.928× | 1.830× to 2.139× | +3.7% | -6.5% to +14.1% |
| SpMV CRS, small | 1.625× | 1.578× | 1.457× to 1.723× | +3.0% | -5.5% to +8.1% |
| Radix Sort, small | 1.543× | 1.554× | 1.535× to 1.576× | -0.8% | -2.2% to +1.1% |
| Needleman–Wunsch, small | 1.486× | 1.540× | 1.453× to 1.618× | -3.5% | -11.2% to +6.5% |
| MD Grid, large | 1.443× | 1.508× | 1.409× to 1.535× | -4.4% | -9.9% to +4.1% |
| SpMV ELLPACK, small | 1.479× | 1.507× | 1.406× to 1.612× | -1.8% | -6.9% to +3.9% |
| MD KNN, small | 1.536× | 1.485× | 1.436× to 1.526× | +3.4% | -0.5% to +10.8% |
| MD Grid, stock | 1.487× | 1.464× | 1.428× to 1.646× | +1.6% | -10.9% to +9.6% |
| Backprop, small | 1.440× | 1.439× | 1.435× to 1.455× | +0.1% | -1.1% to +1.1% |
| Backprop, stock | 1.429× | 1.427× | 1.424× to 1.431× | +0.1% | -0.1% to +0.4% |
| Backprop, large | 1.421× | 1.422× | 1.421× to 1.424× | -0.1% | -0.2% to 0.0% |
| SpMV ELLPACK, stock | 1.421× | 1.380× | 1.323× to 1.491× | +3.0% | -2.3% to +10.1% |
| Radix Sort, large | 1.381× | 1.377× | 1.357× to 1.393× | +0.3% | -1.4% to +1.8% |
| SpMV ELLPACK, large | 1.265× | 1.321× | 1.239× to 1.414× | -4.2% | -12.4% to +5.3% |
| Stencil 2D, large | 1.293× | 1.310× | 1.289× to 1.346× | -1.3% | -3.9% to +1.3% |
| Stencil 3D, large | 1.313× | 1.303× | 1.270× to 1.319× | +0.8% | -0.4% to +2.8% |
| Radix Sort, stock | 1.253× | 1.257× | 1.246× to 1.276× | -0.3% | -1.4% to +0.8% |
| Merge Sort, small | 1.161× | 1.167× | 1.132× to 1.191× | -0.5% | -3.0% to +4.0% |
| SpMV CRS, large | 1.064× | 1.113× | 1.034× to 1.181× | -4.4% | -11.1% to +2.3% |
| Stencil 2D, small | 1.102× | 1.084× | 1.017× to 1.157× | +1.7% | -6.4% to +8.8% |
| MD KNN, stock | 1.062× | 0.981× | 0.964× to 1.015× | +8.3% | +5.5% to +11.5% |
| MD KNN, large | 1.089× | 0.931× ✓ | 0.918× to 0.950× | +16.9% | +14.5% to +21.2% |
| Stencil 3D, small | 0.828× | 0.866× ✓ | 0.826× to 0.930× | -4.3% | -18.3% to +4.4% |
| Merge Sort, stock | 0.822× | 0.821× ✓ | 0.812× to 0.836× | +0.1% | -1.4% to +1.2% |
| Merge Sort, large | 0.777× | 0.775× ✓ | 0.772× to 0.778× | +0.2% | -0.4% to +0.9% |
| Needleman–Wunsch, stock | 0.767× | 0.767× ✓ | 0.752× to 0.784× | 0.0% | -1.4% to +2.0% |
| Stencil 3D, stock | 0.714× | 0.720× ✓ | 0.709× to 0.744× | -0.9% | -3.6% to +1.8% |
| Needleman–Wunsch, large | 0.696× | 0.687× ✓ | 0.679× to 0.698× | +1.4% | +0.1% to +2.1% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.378× | 2.410× | 2.331× to 2.483× | -1.4% | -6.1% to +2.8% |
| Stencil 2D, small | 2.416× | 2.389× | 2.159× to 2.648× | +1.1% | -8.0% to +12.2% |
| SpMV ELLPACK, stock | 1.889× | 1.859× | 1.745× to 1.939× | +1.6% | -3.6% to +7.8% |
| MD Grid, small | 1.831× | 1.839× | 1.816× to 1.901× | -0.5% | -3.8% to +2.7% |
| SpMV CRS, stock | 1.757× | 1.777× | 1.689× to 1.900× | -1.1% | -5.9% to +3.9% |
| Needleman–Wunsch, small | 1.713× | 1.722× | 1.671× to 1.770× | -0.5% | -3.5% to +3.1% |
| SpMV CRS, small | 1.582× | 1.600× | 1.417× to 1.709× | -1.1% | -8.9% to +7.3% |
| SpMV ELLPACK, small | 1.587× | 1.552× | 1.500× to 1.711× | +2.2% | -5.6% to +6.8% |
| SpMV CRS, large | 1.535× | 1.549× | 1.466× to 1.718× | -0.9% | -9.8% to +10.4% |
| Stencil 2D, large | 1.528× | 1.534× | 1.504× to 1.564× | -0.4% | -2.9% to +1.4% |
| Radix Sort, small | 1.536× | 1.531× | 1.514× to 1.545× | +0.3% | -1.8% to +1.6% |
| MD Grid, large | 1.494× | 1.509× | 1.448× to 1.525× | -1.0% | -11.5% to +3.4% |
| MD Grid, stock | 1.485× | 1.458× | 1.404× to 1.591× | +1.8% | -10.0% to +12.7% |
| SpMV ELLPACK, large | 1.419× | 1.442× | 1.366× to 1.558× | -1.6% | -8.8% to +3.3% |
| Backprop, small | 1.434× | 1.436× | 1.431× to 1.452× | -0.1% | -1.2% to +0.7% |
| Backprop, stock | 1.427× | 1.425× | 1.423× to 1.431× | +0.1% | -0.3% to +0.4% |
| Backprop, large | 1.421× | 1.421× | 1.419× to 1.424× | 0.0% | -0.3% to +0.2% |
| Radix Sort, large | 1.367× | 1.390× | 1.360× to 1.405× | -1.6% | -2.7% to +1.3% |
| Stencil 3D, large | 1.312× | 1.313× | 1.290× to 1.328× | -0.1% | -1.8% to +2.3% |
| MD KNN, small | 1.311× | 1.303× | 1.250× to 1.354× | +0.6% | -3.5% to +6.3% |
| Radix Sort, stock | 1.292× | 1.285× | 1.274× to 1.306× | +0.6% | -0.6% to +1.7% |
| Stencil 3D, small | 1.223× | 1.105× | 1.051× to 1.179× | +10.7% | +2.2% to +15.7% |
| MD KNN, stock | 1.149× | 1.086× | 1.046× to 1.110× | +5.8% | +3.1% to +9.8% |
| Merge Sort, small | 1.060× | 1.065× | 1.048× to 1.106× | -0.5% | -4.3% to +1.4% |
| Needleman–Wunsch, stock | 0.883× | 0.874× ✓ | 0.862× to 0.886× | +1.1% | -0.9% to +2.4% |
| MD KNN, large | 0.995× | 0.850× ✓ | 0.835× to 0.876× | +17.0% | +13.3% to +19.5% |
| Merge Sort, stock | 0.809× | 0.810× ✓ | 0.794× to 0.818× | -0.1% | -1.7% to +1.1% |
| Needleman–Wunsch, large | 0.787× | 0.791× ✓ | 0.784× to 0.808× | -0.5% | -2.2% to +0.3% |
| Merge Sort, large | 0.770× | 0.768× ✓ | 0.765× to 0.773× | +0.2% | -0.4% to +0.8% |
| Stencil 3D, stock | 0.685× | 0.688× ✓ | 0.673× to 0.695× | -0.5% | -2.4% to +2.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.005× | 10.899× | 10.702× to 12.500× | +1.0% | -2.2% to +3.6% |
| FFT | 9.151× | 9.216× | 9.063× to 9.429× | -0.7% | -1.8% to +1.4% |
| Viterbi | 8.164× | 8.170× | 8.108× to 8.382× | -0.1% | -0.7% to +0.5% |
| FFT Transpose | 6.362× | 6.264× | 6.174× to 6.349× | +1.6% | -0.1% to +3.7% |
| BFS Queue | 3.589× | 3.525× | 3.397× to 3.685× | +1.8% | -1.7% to +5.7% |
| BFS Bulk | 3.035× | 3.053× | 2.956× to 3.114× | -0.6% | -2.9% to +2.8% |
| GEMM Blocked | 2.999× | 2.981× | 2.892× to 3.017× | +0.6% | -0.9% to +3.1% |
| KMP | 2.287× | 2.270× | 2.041× to 2.317× | +0.8% | -1.3% to +2.7% |
| GEMM Cubic | 0.274× | 0.269× ✓ | 0.266× to 0.274× | +1.9% | +0.1% to +3.2% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.388× | 15.723× | 14.022× to 16.000× | -2.1% | -4.2% to +0.7% |
| FFT | 9.069× | 9.103× | 8.953× to 9.400× | -0.4% | -1.1% to +0.7% |
| Viterbi | 8.466× | 8.484× | 8.192× to 8.531× | -0.2% | -0.7% to +0.3% |
| FFT Transpose | 6.295× | 6.267× | 6.179× to 6.450× | +0.5% | -1.3% to +2.4% |
| BFS Queue | 3.519× | 3.552× | 3.438× to 3.600× | -0.9% | -2.5% to +2.0% |
| GEMM Blocked | 2.809× | 2.771× | 2.705× to 2.821× | +1.4% | -0.5% to +3.0% |
| BFS Bulk | 2.630× | 2.682× | 2.627× to 2.763× | -1.9% | -4.0% to +0.2% |
| KMP | 2.359× | 2.334× | 2.248× to 2.387× | +1.1% | -1.6% to +2.0% |
| GEMM Cubic | 0.266× | 0.265× ✓ | 0.263× to 0.267× | +0.5% | -1.7% to +2.4% |
