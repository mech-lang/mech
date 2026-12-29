# MachSuite matched confidence intervals

Previous compiler `251991a1ce` and new compiler `9de0620501` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.264× → 1.264× | 0.0% | 2/10 | 1.402× → 1.399× | +0.2% | 1/10 |
| Stock | 1.122× → 1.129× | -0.6% | 5/10 | 1.166× → 1.140× | +2.2% | 5/10 |
| Large | 0.966× → 0.976× | -1.0% | 4/10 | 1.058× → 1.040× | +1.7% | 4/10 |
| Optimization | 1.111× → 1.117× | -0.5% | 11/30 | 1.200× → 1.184× | +1.4% | 10/30 |
| Holdout | 3.272× → 3.268× | +0.1% | 1/9 | 3.316× → 3.334× | -0.5% | 1/9 |
| All 39 | 1.425× → 1.431× | -0.4% | 12/39 | 1.518× → 1.503× | +0.9% | 11/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.894× | 2.935× | 2.806× to 3.130× | -1.4% | -5.4% to +2.2% |
| Stencil 2D, stock | 2.100× | 2.094× | 1.988× to 2.244× | +0.3% | -5.2% to +3.1% |
| SpMV ELLPACK, small | 1.603× | 1.644× | 1.559× to 1.829× | -2.5% | -9.3% to +2.5% |
| MD Grid, small | 1.541× | 1.637× | 1.549× to 1.794× | -5.9% | -14.5% to +0.7% |
| SpMV CRS, stock | 1.622× | 1.630× | 1.492× to 1.757× | -0.5% | -6.5% to +9.7% |
| SpMV CRS, small | 1.618× | 1.516× | 1.450× to 1.626× | +6.8% | +1.0% to +11.0% |
| MD KNN, small | 1.444× | 1.500× | 1.466× to 1.582× | -3.7% | -9.2% to +1.4% |
| Radix Sort, small | 1.482× | 1.482× | 1.458× to 1.512× | 0.0% | -2.5% to +2.7% |
| Stencil 2D, large | 1.328× | 1.338× | 1.300× to 1.367× | -0.8% | -2.5% to +2.1% |
| Radix Sort, large | 1.298× | 1.316× | 1.296× to 1.329× | -1.3% | -2.9% to +0.6% |
| MD Grid, stock | 1.225× | 1.295× | 1.120× to 1.318× | -5.4% | -14.1% to +9.5% |
| Needleman–Wunsch, small | 1.264× | 1.264× | 1.127× to 1.372× | 0.0% | -10.8% to +13.4% |
| SpMV ELLPACK, large | 1.209× | 1.260× | 1.172× to 1.417× | -4.1% | -13.2% to +8.1% |
| Radix Sort, stock | 1.177× | 1.177× | 1.161× to 1.191× | 0.0% | -1.2% to +1.6% |
| Stencil 3D, large | 1.130× | 1.131× | 1.099× to 1.163× | -0.1% | -2.2% to +3.0% |
| SpMV CRS, large | 1.075× | 1.131× | 1.082× to 1.213× | -5.0% | -12.2% to +3.7% |
| MD Grid, large | 1.101× | 1.097× | 1.088× to 1.107× | +0.3% | -0.9% to +1.0% |
| Merge Sort, small | 1.127× | 1.065× | 1.056× to 1.098× | +5.8% | +1.9% to +8.1% |
| Stencil 2D, small | 1.000× | 1.009× | 0.915× to 1.057× | -0.9% | -6.9% to +8.8% |
| Backprop, small | 0.986× | 0.973× ✓ | 0.966× to 0.984× | +1.3% | +0.2% to +2.1% |
| Backprop, stock | 0.950× | 0.950× ✓ | 0.947× to 0.953× | 0.0% | -0.3% to +0.3% |
| Backprop, large | 0.949× | 0.948× ✓ | 0.947× to 0.950× | +0.1% | -0.1% to +0.3% |
| Stencil 3D, small | 0.866× | 0.865× ✓ | 0.824× to 0.925× | 0.0% | -8.3% to +7.0% |
| MD KNN, large | 0.842× | 0.853× ✓ | 0.837× to 0.864× | -1.4% | -2.8% to +1.4% |
| MD KNN, stock | 0.792× | 0.806× ✓ | 0.782× to 0.833× | -1.8% | -4.1% to +1.8% |
| Merge Sort, stock | 0.789× | 0.770× ✓ | 0.765× to 0.781× | +2.5% | +0.7% to +4.3% |
| Merge Sort, large | 0.726× | 0.710× ✓ | 0.709× to 0.715× | +2.3% | +1.6% to +2.7% |
| Stencil 3D, stock | 0.692× | 0.684× ✓ | 0.673× to 0.702× | +1.2% | -2.3% to +4.7% |
| Needleman–Wunsch, stock | 0.542× | 0.548× ✓ | 0.540× to 0.559× | -1.0% | -3.4% to +0.9% |
| Needleman–Wunsch, large | 0.439× | 0.438× ✓ | 0.433× to 0.441× | +0.3% | -0.3% to +1.0% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.029× | 2.912× | 2.740× to 3.122× | +4.0% | -3.3% to +14.2% |
| Stencil 2D, stock | 2.412× | 2.412× | 2.341× to 2.492× | 0.0% | -2.9% to +3.4% |
| Stencil 2D, small | 2.289× | 2.210× | 1.905× to 2.388× | +3.6% | -2.3% to +13.1% |
| SpMV ELLPACK, large | 1.983× | 1.919× | 1.770× to 2.017× | +3.3% | -2.4% to +13.2% |
| SpMV ELLPACK, small | 1.863× | 1.863× | 1.750× to 2.000× | 0.0% | -7.0% to +5.7% |
| SpMV CRS, stock | 1.670× | 1.585× | 1.430× to 1.708× | +5.4% | -13.0% to +16.3% |
| SpMV CRS, small | 1.593× | 1.574× | 1.465× to 1.660× | +1.2% | -3.4% to +7.5% |
| Stencil 2D, large | 1.530× | 1.525× | 1.513× to 1.559× | +0.3% | -2.2% to +1.4% |
| Radix Sort, small | 1.441× | 1.444× | 1.428× to 1.458× | -0.2% | -2.1% to +1.2% |
| Needleman–Wunsch, small | 1.405× | 1.429× | 1.358× to 1.581× | -1.7% | -11.9% to +5.3% |
| MD Grid, small | 1.414× | 1.417× | 1.381× to 1.475× | -0.2% | -3.8% to +3.2% |
| Radix Sort, large | 1.316× | 1.320× | 1.311× to 1.327× | -0.3% | -1.0% to 0.0% |
| Stencil 3D, small | 1.233× | 1.260× | 1.154× to 1.341× | -2.1% | -8.8% to +7.6% |
| SpMV CRS, large | 1.419× | 1.250× | 1.118× to 1.393× | +13.5% | 0.0% to +27.6% |
| MD KNN, small | 1.209× | 1.231× | 1.191× to 1.288× | -1.8% | -6.5% to +4.9% |
| Radix Sort, stock | 1.223× | 1.226× | 1.214× to 1.246× | -0.2% | -1.7% to +1.2% |
| Stencil 3D, large | 1.130× | 1.147× | 1.102× to 1.166× | -1.5% | -3.3% to +2.5% |
| MD Grid, stock | 1.221× | 1.108× | 1.016× to 1.218× | +10.2% | -12.6% to +20.4% |
| MD Grid, large | 1.085× | 1.086× | 1.073× to 1.096× | -0.1% | -0.7% to +1.2% |
| Merge Sort, small | 1.044× | 0.997× | 0.976× to 1.015× | +4.8% | +0.9% to +7.9% |
| Backprop, small | 0.970× | 0.978× ✓ | 0.975× to 0.981× | -0.8% | -1.9% to +0.2% |
| Backprop, stock | 0.946× | 0.948× ✓ | 0.946× to 0.950× | -0.3% | -0.5% to 0.0% |
| Backprop, large | 0.946× | 0.946× ✓ | 0.945× to 0.947× | 0.0% | -0.2% to +0.1% |
| MD KNN, stock | 0.916× | 0.927× ✓ | 0.820× to 0.954× | -1.2% | -6.8% to +11.3% |
| MD KNN, large | 0.809× | 0.811× ✓ | 0.793× to 0.822× | -0.2% | -2.2% to +2.4% |
| Merge Sort, stock | 0.765× | 0.748× ✓ | 0.734× to 0.755× | +2.2% | +0.8% to +4.3% |
| Merge Sort, large | 0.721× | 0.706× ✓ | 0.702× to 0.708× | +2.2% | +1.7% to +2.9% |
| Stencil 3D, stock | 0.638× | 0.622× ✓ | 0.609× to 0.634× | +2.4% | -0.5% to +5.0% |
| Needleman–Wunsch, stock | 0.603× | 0.600× ✓ | 0.588× to 0.612× | +0.3% | -2.0% to +2.6% |
| Needleman–Wunsch, large | 0.460× | 0.456× ✓ | 0.452× to 0.460× | +0.8% | -0.2% to +2.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 12.030× | 12.146× | 11.220× to 13.167× | -0.9% | -3.2% to +0.9% |
| FFT | 9.266× | 9.263× | 9.064× to 9.438× | 0.0% | -0.9% to +1.0% |
| Viterbi | 8.116× | 8.122× | 8.096× to 8.183× | -0.1% | -0.4% to +0.2% |
| FFT Transpose | 6.564× | 6.630× | 6.544× to 6.816× | -1.0% | -3.7% to +1.3% |
| BFS Queue | 2.804× | 2.703× | 2.607× to 2.783× | +3.7% | 0.0% to +9.1% |
| BFS Bulk | 2.369× | 2.387× | 2.312× to 2.439× | -0.7% | -3.5% to +4.4% |
| GEMM Blocked | 2.240× | 2.247× | 2.214× to 2.277× | -0.3% | -1.3% to +0.5% |
| KMP | 1.775× | 1.776× | 1.758× to 1.789× | 0.0% | -0.4% to +0.3% |
| GEMM Cubic | 0.274× | 0.273× ✓ | 0.272× to 0.275× | +0.3% | -0.9% to +1.0% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.723× | 15.556× | 13.956× to 16.000× | +1.1% | -2.1% to +4.3% |
| FFT | 9.202× | 9.284× | 9.026× to 9.369× | -0.9% | -1.6% to +0.3% |
| Viterbi | 8.144× | 8.137× | 8.117× to 8.183× | +0.1% | -0.5% to +0.3% |
| FFT Transpose | 6.294× | 6.338× | 6.219× to 6.466× | -0.7% | -2.1% to +0.8% |
| BFS Queue | 2.972× | 3.061× | 2.774× to 3.142× | -2.9% | -8.4% to +8.1% |
| BFS Bulk | 2.209× | 2.209× | 2.133× to 2.330× | 0.0% | -5.1% to +5.2% |
| GEMM Blocked | 2.126× | 2.139× | 2.087× to 2.173× | -0.6% | -1.4% to +0.3% |
| KMP | 1.755× | 1.755× | 1.287× to 1.786× | 0.0% | -2.3% to +0.3% |
| GEMM Cubic | 0.267× | 0.269× ✓ | 0.267× to 0.272× | -0.9% | -1.7% to +0.2% |
