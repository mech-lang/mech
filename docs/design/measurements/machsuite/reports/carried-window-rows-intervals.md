# MachSuite matched confidence intervals

Previous compiler `9d0ae23194` and new compiler `f5713c28e1` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.266× → 1.270× | -0.3% | 3/10 | 1.346× → 1.331× | +1.1% | 2/10 |
| Stock | 1.053× → 1.081× | -2.6% | 5/10 | 1.078× → 1.088× | -1.0% | 4/10 |
| Large | 0.942× → 0.912× | +3.3% | 6/10 | 0.995× → 0.998× | -0.3% | 6/10 |
| Optimization | 1.079× → 1.078× | +0.1% | 14/30 | 1.130× → 1.131× | -0.1% | 12/30 |
| Holdout | 3.261× → 3.263× | 0.0% | 1/9 | 3.297× → 3.266× | +1.0% | 1/9 |
| All 39 | 1.393× → 1.392× | +0.1% | 15/39 | 1.447× → 1.444× | +0.2% | 13/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.108× | 2.850× | 2.427× to 3.096× | -26.0% | -31.0% to -4.1% |
| Stencil 2D, stock | 2.037× | 2.018× | 1.919× to 2.129× | +0.9% | -3.0% to +5.3% |
| SpMV CRS, stock | 1.779× | 1.771× | 1.672× to 1.966× | +0.5% | -8.7% to +8.1% |
| MD Grid, small | 1.694× | 1.689× | 1.605× to 1.831× | +0.3% | -9.3% to +6.8% |
| SpMV ELLPACK, small | 1.750× | 1.639× | 1.541× to 1.799× | +6.8% | -2.4% to +14.0% |
| SpMV CRS, small | 1.648× | 1.618× | 1.435× to 1.788× | +1.8% | -8.8% to +18.2% |
| Radix Sort, small | 1.475× | 1.503× | 1.475× to 1.525× | -1.9% | -3.1% to 0.0% |
| MD KNN, small | 1.507× | 1.486× | 1.426× to 1.577× | +1.4% | -5.3% to +7.4% |
| Needleman–Wunsch, small | 1.272× | 1.351× | 1.232× to 1.404× | -5.9% | -13.9% to +6.4% |
| Stencil 2D, large | 1.340× | 1.328× | 1.293× to 1.376× | +0.9% | -2.7% to +4.0% |
| Radix Sort, large | 1.315× | 1.289× | 1.272× to 1.315× | +2.0% | -0.7% to +3.5% |
| MD Grid, stock | 1.207× | 1.221× | 1.194× to 1.245× | -1.1% | -6.6% to +1.2% |
| SpMV ELLPACK, large | 1.266× | 1.207× | 1.130× to 1.262× | +4.9% | -1.7% to +13.5% |
| Radix Sort, stock | 1.191× | 1.182× | 1.173× to 1.194× | +0.7% | -0.5% to +1.6% |
| SpMV CRS, large | 1.379× | 1.122× | 1.070× to 1.252× | +22.9% | -0.7% to +40.0% |
| Stencil 2D, small | 0.972× | 1.019× | 0.917× to 1.085× | -4.5% | -10.5% to +4.6% |
| Backprop, small | 0.986× | 0.985× ✓ | 0.972× to 0.990× | +0.1% | -1.0% to +1.5% |
| MD Grid, large | 0.982× | 0.979× ✓ | 0.972× to 0.986× | +0.4% | -0.2% to +0.9% |
| Backprop, stock | 0.950× | 0.951× ✓ | 0.948× to 0.953× | -0.1% | -0.4% to +0.3% |
| Backprop, large | 0.949× | 0.949× ✓ | 0.947× to 0.951× | 0.0% | -0.3% to +0.2% |
| Stencil 3D, large | 0.993× | 0.946× ✓ | 0.921× to 0.999× | +5.0% | -1.1% to +8.0% |
| Merge Sort, small | 0.902× | 0.941× ✓ | 0.905× to 0.982× | -4.1% | -8.4% to +2.9% |
| MD KNN, large | 0.859× | 0.861× ✓ | 0.846× to 0.876× | -0.2% | -2.9% to +2.4% |
| Stencil 3D, small | 0.886× | 0.857× ✓ | 0.810× to 0.926× | +3.3% | -7.2% to +8.8% |
| MD KNN, stock | 0.820× | 0.815× ✓ | 0.786× to 0.841× | +0.6% | -2.3% to +3.4% |
| Stencil 3D, stock | 0.611× | 0.601× ✓ | 0.576× to 0.628× | +1.6% | -4.2% to +6.8% |
| Merge Sort, stock | 0.582× | 0.586× ✓ | 0.573× to 0.596× | -0.7% | -2.7% to +2.0% |
| Needleman–Wunsch, stock | 0.551× | 0.544× ✓ | 0.537× to 0.555× | +1.2% | -0.8% to +4.0% |
| Merge Sort, large | 0.514× | 0.516× ✓ | 0.511× to 0.521× | -0.5% | -1.7% to +0.7% |
| Needleman–Wunsch, large | 0.438× | 0.438× ✓ | 0.435× to 0.445× | 0.0% | -1.1% to +0.6% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.614× | 2.717× | 2.359× to 3.105× | -3.8% | -22.5% to +13.6% |
| Stencil 2D, stock | 2.524× | 2.434× | 2.301× to 2.549× | +3.7% | -3.3% to +6.3% |
| Stencil 2D, small | 2.205× | 2.154× | 2.000× to 2.262× | +2.4% | -3.5% to +9.8% |
| SpMV ELLPACK, large | 1.879× | 1.908× | 1.769× to 2.049× | -1.5% | -9.5% to +3.8% |
| SpMV CRS, large | 1.479× | 1.637× | 1.361× to 1.779× | -9.6% | -22.5% to +9.7% |
| SpMV ELLPACK, small | 1.684× | 1.584× | 1.500× to 1.706× | +6.3% | -4.2% to +13.3% |
| MD Grid, small | 1.553× | 1.578× | 1.441× to 1.636× | -1.6% | -9.8% to +9.7% |
| Stencil 2D, large | 1.573× | 1.524× | 1.497× to 1.560× | +3.2% | +0.3% to +5.1% |
| SpMV CRS, stock | 1.481× | 1.510× | 1.328× to 1.616× | -1.9% | -19.9% to +14.7% |
| Radix Sort, small | 1.460× | 1.456× | 1.436× to 1.499× | +0.2% | -3.5% to +2.6% |
| SpMV CRS, small | 1.533× | 1.450× | 1.349× to 1.607× | +5.7% | -4.4% to +11.9% |
| Needleman–Wunsch, small | 1.430× | 1.409× | 1.373× to 1.549× | +1.5% | -7.5% to +5.7% |
| Radix Sort, large | 1.318× | 1.322× | 1.311× to 1.328× | -0.4% | -1.4% to +0.5% |
| MD KNN, small | 1.224× | 1.284× | 1.215× to 1.344× | -4.6% | -8.0% to +0.6% |
| Radix Sort, stock | 1.228× | 1.229× | 1.219× to 1.235× | -0.1% | -0.7% to +1.2% |
| MD Grid, stock | 1.076× | 1.168× | 1.119× to 1.183× | -7.9% | -13.2% to +0.4% |
| Stencil 3D, small | 1.077× | 1.064× | 1.001× to 1.154× | +1.2% | -6.7% to +11.0% |
| Backprop, small | 0.980× | 0.978× ✓ | 0.976× to 0.981× | +0.2% | -0.3% to +0.5% |
| MD KNN, stock | 0.992× | 0.975× | 0.947× to 1.008× | +1.7% | -5.3% to +5.6% |
| MD Grid, large | 0.969× | 0.973× ✓ | 0.953× to 0.978× | -0.4% | -7.7% to +1.3% |
| Backprop, stock | 0.949× | 0.949× ✓ | 0.947× to 0.953× | 0.0% | -0.4% to +0.2% |
| Backprop, large | 0.947× | 0.949× ✓ | 0.946× to 0.951× | -0.2% | -0.4% to +0.1% |
| Stencil 3D, large | 0.955× | 0.906× ✓ | 0.882× to 0.922× | +5.4% | +3.1% to +9.4% |
| Merge Sort, small | 0.818× | 0.818× ✓ | 0.796× to 0.836× | 0.0% | -3.6% to +3.2% |
| MD KNN, large | 0.811× | 0.803× ✓ | 0.789× to 0.823× | +1.0% | -1.8% to +2.7% |
| Needleman–Wunsch, stock | 0.597× | 0.600× ✓ | 0.591× to 0.618× | -0.6% | -3.0% to +1.4% |
| Merge Sort, stock | 0.546× | 0.555× ✓ | 0.547× to 0.563× | -1.7% | -3.5% to +0.2% |
| Stencil 3D, stock | 0.533× | 0.528× ✓ | 0.513× to 0.556× | +0.9% | -4.7% to +6.3% |
| Merge Sort, large | 0.502× | 0.503× ✓ | 0.502× to 0.506× | -0.2% | -0.8% to +0.4% |
| Needleman–Wunsch, large | 0.460× | 0.460× ✓ | 0.455× to 0.467× | +0.1% | -1.1% to +1.2% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 12.108× | 12.185× | 11.007× to 13.250× | -0.6% | -3.7% to +2.6% |
| FFT | 9.327× | 9.283× | 9.153× to 9.430× | +0.5% | -0.6% to +1.3% |
| Viterbi | 8.096× | 8.109× | 8.064× to 8.143× | -0.2% | -0.5% to +0.3% |
| FFT Transpose | 6.550× | 6.563× | 6.429× to 6.721× | -0.2% | -1.5% to +1.7% |
| BFS Queue | 2.750× | 2.782× | 2.614× to 2.915× | -1.2% | -4.6% to +2.3% |
| BFS Bulk | 2.383× | 2.345× | 2.263× to 2.439× | +1.6% | -3.0% to +6.1% |
| GEMM Blocked | 2.256× | 2.253× | 2.216× to 2.280× | +0.1% | -0.8% to +1.1% |
| KMP | 1.734× | 1.729× | 1.282× to 1.753× | +0.2% | -0.2% to +0.6% |
| GEMM Cubic | 0.272× | 0.274× ✓ | 0.272× to 0.278× | -0.7% | -1.5% to +0.4% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 14.961× | 14.695× | 13.623× to 16.000× | +1.8% | -3.1% to +5.1% |
| FFT | 9.021× | 9.142× | 8.940× to 9.268× | -1.3% | -1.9% to -0.2% |
| Viterbi | 8.147× | 8.139× | 8.103× to 8.165× | +0.1% | -0.3% to +0.3% |
| FFT Transpose | 6.431× | 6.440× | 6.325× to 6.588× | -0.1% | -2.6% to +0.8% |
| BFS Queue | 2.907× | 2.671× | 2.620× to 2.788× | +8.8% | +2.7% to +14.0% |
| BFS Bulk | 2.228× | 2.237× | 2.162× to 2.355× | -0.4% | -5.6% to +3.8% |
| GEMM Blocked | 2.138× | 2.122× | 2.080× to 2.147× | +0.7% | -0.2% to +1.4% |
| KMP | 1.760× | 1.757× | 1.728× to 1.779× | +0.2% | -0.1% to +0.4% |
| GEMM Cubic | 0.267× | 0.269× ✓ | 0.267× to 0.272× | -0.8% | -1.7% to +0.3% |
