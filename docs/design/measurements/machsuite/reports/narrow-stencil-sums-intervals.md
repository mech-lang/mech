# MachSuite matched confidence intervals

Previous compiler `02a3f24571` and new compiler `6199f33732` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.323× → 1.343× | -1.4% | 2/10 | 1.421× → 1.417× | +0.3% | 1/10 |
| Stock | 1.157× → 1.161× | -0.3% | 5/10 | 1.183× → 1.186× | -0.3% | 4/10 |
| Large | 1.021× → 0.994× | +2.8% | 4/10 | 1.083× → 1.079× | +0.4% | 4/10 |
| Optimization | 1.161× → 1.157× | +0.3% | 11/30 | 1.221× → 1.219× | +0.1% | 9/30 |
| Holdout | 3.115× → 3.116× | 0.0% | 1/9 | 3.082× → 3.098× | -0.5% | 1/9 |
| All 39 | 1.458× → 1.454× | +0.2% | 12/39 | 1.512× → 1.512× | 0.0% | 10/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.043× | 3.136× | 2.983× to 3.283× | -3.0% | -6.6% to +4.7% |
| Stencil 2D, stock | 2.072× | 2.097× | 2.000× to 2.178× | -1.2% | -6.3% to +1.2% |
| SpMV CRS, small | 1.743× | 1.879× | 1.782× to 2.032× | -7.2% | -15.9% to +1.6% |
| MD Grid, small | 1.747× | 1.772× | 1.610× to 1.834× | -1.4% | -11.1% to +9.5% |
| SpMV CRS, stock | 1.697× | 1.744× | 1.416× to 1.921× | -2.7% | -12.3% to +12.0% |
| SpMV ELLPACK, small | 1.605× | 1.579× | 1.487× to 1.680× | +1.7% | -4.9% to +8.4% |
| MD KNN, small | 1.545× | 1.574× | 1.473× to 1.669× | -1.8% | -7.3% to +5.6% |
| Radix Sort, small | 1.512× | 1.530× | 1.489× to 1.568× | -1.2% | -4.2% to +2.0% |
| Needleman–Wunsch, small | 1.379× | 1.361× | 1.287× to 1.423× | +1.4% | -5.6% to +8.8% |
| Stencil 2D, large | 1.325× | 1.320× | 1.297× to 1.346× | +0.4% | -1.6% to +5.3% |
| MD Grid, stock | 1.265× | 1.318× | 1.266× to 1.342× | -4.0% | -13.6% to +1.2% |
| Radix Sort, large | 1.312× | 1.308× | 1.275× to 1.325× | +0.4% | -2.3% to +3.4% |
| SpMV ELLPACK, large | 1.218× | 1.282× | 1.170× to 1.355× | -5.0% | -10.8% to +2.7% |
| SpMV CRS, large | 1.500× | 1.190× | 1.092× to 1.440× | +26.1% | -2.0% to +38.0% |
| Merge Sort, small | 1.163× | 1.187× | 1.154× to 1.216× | -2.0% | -4.9% to +1.5% |
| Radix Sort, stock | 1.177× | 1.184× | 1.168× to 1.201× | -0.6% | -1.3% to +1.1% |
| Stencil 3D, large | 1.326× | 1.162× | 1.136× to 1.191× | +14.1% | +9.6% to +18.1% |
| MD Grid, large | 1.099× | 1.104× | 1.093× to 1.109× | -0.4% | -1.2% to +0.3% |
| Stencil 2D, small | 0.991× | 1.037× | 0.982× to 1.101× | -4.4% | -9.4% to +1.8% |
| Backprop, small | 0.988× | 0.985× ✓ | 0.971× to 0.989× | +0.2% | -0.4% to +1.7% |
| Backprop, stock | 0.952× | 0.951× ✓ | 0.946× to 0.953× | +0.1% | -0.1% to +0.6% |
| Backprop, large | 0.948× | 0.947× ✓ | 0.945× to 0.950× | 0.0% | -0.3% to +0.3% |
| Stencil 3D, small | 0.919× | 0.911× ✓ | 0.856× to 0.962× | +0.8% | -4.8% to +6.4% |
| MD KNN, large | 0.815× | 0.848× ✓ | 0.815× to 0.865× | -4.0% | -6.1% to +0.8% |
| Merge Sort, stock | 0.843× | 0.848× ✓ | 0.841× to 0.854× | -0.5% | -2.4% to +0.8% |
| MD KNN, stock | 0.829× | 0.843× ✓ | 0.810× to 0.870× | -1.7% | -4.8% to +2.3% |
| Merge Sort, large | 0.781× | 0.779× ✓ | 0.775× to 0.782× | +0.3% | -0.2% to +1.2% |
| Stencil 3D, stock | 0.738× | 0.667× ✓ | 0.652× to 0.681× | +10.7% | +7.4% to +14.3% |
| Needleman–Wunsch, stock | 0.552× | 0.548× ✓ | 0.536× to 0.556× | +0.6% | -0.8% to +2.8% |
| Needleman–Wunsch, large | 0.443× | 0.445× ✓ | 0.437× to 0.452× | -0.3% | -1.9% to +1.2% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.050× | 3.228× | 3.010× to 3.601× | -5.5% | -14.9% to +2.6% |
| Stencil 2D, stock | 2.439× | 2.455× | 2.365× to 2.581× | -0.7% | -5.4% to +4.0% |
| Stencil 2D, small | 2.125× | 2.251× | 1.909× to 2.473× | -5.6% | -14.1% to +7.3% |
| SpMV ELLPACK, large | 1.977× | 1.989× | 1.837× to 2.102× | -0.6% | -7.7% to +9.1% |
| SpMV ELLPACK, small | 1.898× | 1.728× | 1.588× to 1.929× | +9.8% | -3.7% to +16.0% |
| SpMV CRS, stock | 1.608× | 1.637× | 1.280× to 1.778× | -1.8% | -14.8% to +26.8% |
| SpMV CRS, large | 1.490× | 1.603× | 1.390× to 1.716× | -7.0% | -19.6% to +15.6% |
| Stencil 2D, large | 1.584× | 1.556× | 1.517× to 1.579× | +1.8% | -1.1% to +5.7% |
| SpMV CRS, small | 1.571× | 1.536× | 1.432× to 1.714× | +2.3% | -7.3% to +14.9% |
| Radix Sort, small | 1.461× | 1.512× | 1.453× to 1.529× | -3.4% | -5.0% to +0.3% |
| Needleman–Wunsch, small | 1.421× | 1.436× | 1.409× to 1.559× | -1.1% | -6.8% to +4.9% |
| MD Grid, small | 1.463× | 1.430× | 1.340× to 1.558× | +2.3% | -13.1% to +12.3% |
| Radix Sort, large | 1.317× | 1.317× | 1.301× to 1.325× | 0.0% | -0.4% to +0.8% |
| MD KNN, small | 1.261× | 1.291× | 1.214× to 1.358× | -2.3% | -7.8% to +3.6% |
| Stencil 3D, small | 1.291× | 1.266× | 1.200× to 1.388× | +2.0% | -8.2% to +7.3% |
| MD Grid, stock | 1.189× | 1.234× | 1.202× to 1.259× | -3.7% | -14.8% to +1.1% |
| Radix Sort, stock | 1.220× | 1.211× | 1.197× to 1.226× | +0.7% | -0.4% to +2.2% |
| Stencil 3D, large | 1.234× | 1.122× | 1.094× to 1.153× | +10.0% | +7.4% to +14.1% |
| Merge Sort, small | 1.095× | 1.110× | 1.065× to 1.143× | -1.3% | -5.6% to +2.2% |
| MD Grid, large | 1.087× | 1.086× | 1.041× to 1.096× | +0.1% | -1.5% to +4.4% |
| Backprop, small | 0.977× | 0.968× ✓ | 0.956× to 0.978× | +0.9% | -0.8% to +2.1% |
| MD KNN, stock | 0.966× | 0.963× | 0.919× to 1.011× | +0.3% | -5.4% to +6.5% |
| Backprop, stock | 0.948× | 0.948× ✓ | 0.947× to 0.950× | 0.0% | -0.2% to +0.2% |
| Backprop, large | 0.946× | 0.946× ✓ | 0.943× to 0.947× | 0.0% | -0.1% to +0.3% |
| Merge Sort, stock | 0.813× | 0.820× ✓ | 0.814× to 0.834× | -0.8% | -2.1% to +0.4% |
| MD KNN, large | 0.793× | 0.789× ✓ | 0.761× to 0.807× | +0.6% | -2.3% to +5.3% |
| Merge Sort, large | 0.775× | 0.776× ✓ | 0.773× to 0.777× | 0.0% | -0.5% to +0.4% |
| Stencil 3D, stock | 0.685× | 0.630× ✓ | 0.617× to 0.654× | +8.7% | +4.6% to +11.6% |
| Needleman–Wunsch, stock | 0.605× | 0.603× ✓ | 0.595× to 0.613× | +0.2% | -2.1% to +2.7% |
| Needleman–Wunsch, large | 0.464× | 0.463× ✓ | 0.457× to 0.469× | +0.2% | -1.1% to +1.1% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.268× | 9.120× | 8.990× to 9.334× | +1.6% | -1.5% to +3.2% |
| Viterbi | 8.560× | 8.563× | 8.499× to 8.664× | 0.0% | -0.6% to +0.4% |
| AES | 7.728× | 7.678× | 7.469× to 8.499× | +0.6% | -3.7% to +3.3% |
| FFT Transpose | 6.499× | 6.563× | 6.434× to 6.710× | -1.0% | -1.9% to +1.0% |
| BFS Queue | 2.916× | 2.763× | 2.651× to 2.888× | +5.6% | -2.3% to +12.3% |
| BFS Bulk | 2.317× | 2.435× | 2.312× to 2.566× | -4.8% | -8.9% to +0.4% |
| GEMM Blocked | 2.209× | 2.243× | 2.194× to 2.259× | -1.5% | -3.3% to +0.8% |
| KMP | 1.738× | 1.732× | 1.699× to 1.800× | +0.3% | -3.2% to +3.3% |
| GEMM Cubic | 0.267× | 0.269× ✓ | 0.262× to 0.275× | -0.9% | -2.7% to +1.9% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.028× | 9.049× | 8.931× to 9.255× | -0.2% | -2.4% to +1.4% |
| AES | 8.972× | 8.973× | 8.269× to 10.531× | 0.0% | -2.2% to +2.2% |
| Viterbi | 8.472× | 8.456× | 8.277× to 8.575× | +0.2% | -0.3% to +0.8% |
| FFT Transpose | 6.397× | 6.394× | 6.300× to 6.533× | +0.1% | -1.2% to +2.2% |
| BFS Queue | 2.838× | 2.824× | 2.649× to 3.014× | +0.5% | -6.8% to +8.3% |
| BFS Bulk | 2.223× | 2.214× | 2.124× to 2.315× | +0.4% | -4.5% to +7.5% |
| GEMM Blocked | 2.076× | 2.127× | 2.096× to 2.155× | -2.4% | -4.0% to +0.4% |
| KMP | 1.684× | 1.713× | 1.640× to 1.763× | -1.7% | -2.5% to +2.6% |
| GEMM Cubic | 0.259× | 0.263× ✓ | 0.256× to 0.265× | -1.5% | -3.1% to +1.7% |
