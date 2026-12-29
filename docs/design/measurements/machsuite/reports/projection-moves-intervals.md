# MachSuite matched confidence intervals

Previous compiler `d1703f56a7` and new compiler `596268c2ad` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.409× → 1.367× | +3.0% | 1/10 | 1.513× → 1.501× | +0.8% | 0/10 |
| Stock | 1.218× → 1.217× | +0.1% | 3/10 | 1.268× → 1.289× | -1.6% | 3/10 |
| Large | 1.137× → 1.131× | +0.5% | 2/10 | 1.213× → 1.222× | -0.7% | 2/10 |
| Optimization | 1.249× → 1.235× | +1.2% | 6/30 | 1.325× → 1.332× | -0.5% | 5/30 |
| Holdout | 3.606× → 3.565× | +1.1% | 1/9 | 3.567× → 3.574× | -0.2% | 1/9 |
| All 39 | 1.596× → 1.577× | +1.2% | 7/39 | 1.665× → 1.673× | -0.4% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 1.926× | 1.939× | 1.879× to 2.013× | -0.6% | -2.5% to +1.6% |
| MD Grid, small | 2.067× | 1.935× | 1.866× to 2.050× | +6.8% | +0.8% to +18.1% |
| SpMV CRS, stock | 1.908× | 1.871× | 1.562× to 2.270× | +2.0% | -18.9% to +31.9% |
| Radix Sort, small | 1.614× | 1.593× | 1.561× to 1.624× | +1.4% | -0.7% to +3.5% |
| SpMV ELLPACK, small | 1.529× | 1.588× | 1.431× to 1.691× | -3.7% | -7.2% to +3.0% |
| SpMV CRS, small | 1.589× | 1.529× | 1.413× to 1.610× | +3.9% | -3.9% to +12.2% |
| MD KNN, small | 1.443× | 1.493× | 1.429× to 1.550× | -3.4% | -7.0% to +1.0% |
| Backprop, stock | 1.424× | 1.460× | 1.458× to 1.464× | -2.5% | -2.7% to -2.2% |
| MD Grid, stock | 1.524× | 1.456× | 1.439× to 1.560× | +4.7% | -1.6% to +11.8% |
| SpMV ELLPACK, stock | 1.457× | 1.439× | 1.355× to 1.534× | +1.2% | -5.1% to +8.4% |
| Backprop, small | 1.434× | 1.434× | 1.431× to 1.444× | 0.0% | -0.5% to +0.3% |
| MD Grid, large | 1.346× | 1.434× | 1.336× to 1.516× | -6.1% | -11.0% to +6.6% |
| Backprop, large | 1.479× | 1.420× | 1.418× to 1.422× | +4.2% | +4.0% to +4.4% |
| Radix Sort, large | 1.384× | 1.383× | 1.377× to 1.400× | +0.1% | -0.7% to +0.4% |
| Needleman–Wunsch, small | 1.605× | 1.374× | 1.336× to 1.411× | +16.8% | +13.4% to +21.1% |
| Stencil 3D, large | 1.296× | 1.310× | 1.283× to 1.332× | -1.1% | -2.6% to +2.2% |
| Stencil 2D, large | 1.273× | 1.281× | 1.270× to 1.318× | -0.7% | -2.9% to +1.3% |
| Radix Sort, stock | 1.265× | 1.267× | 1.232× to 1.284× | -0.2% | -1.3% to +1.4% |
| SpMV ELLPACK, large | 1.270× | 1.185× | 1.128× to 1.314× | +7.1% | -2.9% to +15.1% |
| Merge Sort, small | 1.177× | 1.138× | 1.107× to 1.158× | +3.4% | +1.0% to +8.6% |
| MD KNN, stock | 1.029× | 1.092× | 1.065× to 1.126× | -5.8% | -8.7% to -2.7% |
| SpMV CRS, large | 1.150× | 1.087× | 1.019× to 1.199× | +5.8% | -8.7% to +13.0% |
| Stencil 2D, small | 1.125× | 1.057× | 0.981× to 1.202× | +6.4% | -6.2% to +15.7% |
| MD KNN, large | 0.998× | 1.048× | 1.032× to 1.063× | -4.7% | -6.3% to -2.9% |
| Stencil 3D, small | 0.863× | 0.863× ✓ | 0.788× to 0.939× | 0.0% | -9.0% to +11.3% |
| Merge Sort, stock | 0.822× | 0.812× ✓ | 0.802× to 0.836× | +1.3% | -1.2% to +2.5% |
| Needleman–Wunsch, stock | 0.792× | 0.780× ✓ | 0.769× to 0.793× | +1.7% | -0.2% to +3.0% |
| Merge Sort, large | 0.776× | 0.778× ✓ | 0.774× to 0.780× | -0.1% | -0.6% to +0.5% |
| Stencil 3D, stock | 0.731× | 0.736× ✓ | 0.712× to 0.760× | -0.7% | -4.4% to +3.9% |
| Needleman–Wunsch, large | 0.700× | 0.692× ✓ | 0.680× to 0.706× | +1.2% | -1.5% to +2.6% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.400× | 2.384× | 2.312× to 2.474× | +0.7% | -3.1% to +4.2% |
| Stencil 2D, small | 2.184× | 2.078× | 1.857× to 2.364× | +5.1% | -2.5% to +11.5% |
| Needleman–Wunsch, small | 1.817× | 1.888× | 1.747× to 2.019× | -3.8% | -13.8% to +6.6% |
| MD Grid, small | 1.891× | 1.858× | 1.828× to 1.941× | +1.8% | -2.6% to +4.3% |
| SpMV ELLPACK, stock | 1.760× | 1.808× | 1.639× to 1.980× | -2.7% | -5.2% to +5.4% |
| SpMV CRS, stock | 1.810× | 1.760× | 1.686× to 1.829× | +2.8% | -2.2% to +8.3% |
| SpMV CRS, large | 1.497× | 1.638× | 1.486× to 1.793× | -8.7% | -16.2% to +1.9% |
| MD Grid, stock | 1.425× | 1.597× | 1.476× to 1.642× | -10.8% | -13.6% to -1.9% |
| SpMV ELLPACK, small | 1.483× | 1.518× | 1.399× to 1.667× | -2.3% | -7.5% to +4.7% |
| Radix Sort, small | 1.554× | 1.514× | 1.488× to 1.546× | +2.7% | +0.9% to +5.0% |
| Stencil 2D, large | 1.517× | 1.513× | 1.497× to 1.538× | +0.3% | -1.4% to +1.8% |
| SpMV CRS, small | 1.536× | 1.500× | 1.447× to 1.667× | +2.4% | -5.6% to +7.5% |
| Backprop, small | 1.432× | 1.435× | 1.431× to 1.439× | -0.2% | -0.5% to +0.1% |
| Backprop, stock | 1.426× | 1.427× | 1.424× to 1.431× | -0.1% | -0.3% to +0.1% |
| Backprop, large | 1.419× | 1.422× | 1.419× to 1.423× | -0.2% | -0.3% to 0.0% |
| MD Grid, large | 1.510× | 1.413× | 1.312× to 1.499× | +6.8% | -2.3% to +15.2% |
| SpMV ELLPACK, large | 1.391× | 1.409× | 1.349× to 1.481× | -1.3% | -5.5% to +5.6% |
| Radix Sort, large | 1.390× | 1.404× | 1.386× to 1.421× | -1.0% | -2.2% to +0.2% |
| MD KNN, small | 1.323× | 1.323× | 1.303× to 1.387× | 0.0% | -5.2% to +2.3% |
| Stencil 3D, large | 1.315× | 1.294× | 1.281× to 1.324× | +1.6% | -0.8% to +3.2% |
| Radix Sort, stock | 1.297× | 1.285× | 1.261× to 1.308× | +0.9% | -1.0% to +3.1% |
| MD KNN, stock | 1.076× | 1.141× | 1.112× to 1.178× | -5.7% | -8.8% to -3.0% |
| Stencil 3D, small | 1.158× | 1.105× | 1.053× to 1.198× | +4.7% | -4.4% to +11.1% |
| Merge Sort, small | 1.080× | 1.101× | 1.080× to 1.141× | -1.9% | -5.6% to +1.4% |
| MD KNN, large | 0.984× | 1.030× | 1.022× to 1.047× | -4.4% | -6.2% to -3.5% |
| Needleman–Wunsch, stock | 0.888× | 0.883× ✓ | 0.870× to 0.903× | +0.6% | -1.2% to +2.8% |
| Merge Sort, stock | 0.821× | 0.828× ✓ | 0.812× to 0.840× | -0.9% | -3.0% to +1.4% |
| Merge Sort, large | 0.767× | 0.768× ✓ | 0.766× to 0.772× | -0.2% | -0.7% to +0.2% |
| Needleman–Wunsch, large | 0.740× | 0.734× ✓ | 0.723× to 0.743× | +0.8% | -0.1% to +1.6% |
| Stencil 3D, stock | 0.677× | 0.682× ✓ | 0.665× to 0.700× | -0.7% | -3.9% to +4.0% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.615× | 9.629× | 9.418× to 9.741× | -0.1% | -1.3% to +1.0% |
| AES | 9.468× | 9.263× | 8.322× to 9.823× | +2.2% | -0.6% to +5.1% |
| Viterbi | 8.267× | 8.150× | 8.095× to 8.181× | +1.4% | +1.2% to +1.9% |
| FFT Transpose | 6.939× | 6.849× | 6.691× to 6.980× | +1.3% | -0.5% to +3.6% |
| BFS Queue | 3.713× | 3.537× | 3.464× to 3.670× | +5.0% | +1.2% to +8.7% |
| GEMM Blocked | 2.970× | 2.974× | 2.946× to 2.995× | -0.1% | -1.5% to +1.1% |
| BFS Bulk | 2.895× | 2.825× | 2.744× to 2.904× | +2.5% | -0.9% to +7.1% |
| KMP | 2.273× | 2.308× | 2.282× to 2.321× | -1.5% | -2.1% to -0.9% |
| GEMM Cubic | 0.272× | 0.273× ✓ | 0.269× to 0.277× | -0.3% | -1.3% to +0.9% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 10.364× | 10.292× | 10.069× to 11.301× | +0.7% | -3.1% to +4.3% |
| FFT | 9.238× | 9.258× | 9.073× to 9.375× | -0.2% | -0.6% to +0.9% |
| Viterbi | 8.494× | 8.298× | 8.113× to 8.523× | +2.4% | +2.0% to +2.9% |
| FFT Transpose | 6.673× | 6.531× | 6.411× to 6.658× | +2.2% | +0.8% to +3.7% |
| BFS Queue | 3.613× | 3.594× | 3.394× to 3.717× | +0.5% | -2.1% to +5.4% |
| BFS Bulk | 2.727× | 2.916× | 2.807× to 3.009× | -6.5% | -8.7% to -4.6% |
| GEMM Blocked | 2.860× | 2.802× | 2.772× to 2.849× | +2.1% | +0.4% to +2.7% |
| KMP | 2.281× | 2.322× | 2.296× to 2.347× | -1.8% | -2.7% to -0.7% |
| GEMM Cubic | 0.268× | 0.270× ✓ | 0.267× to 0.274× | -0.7% | -2.3% to +1.2% |
