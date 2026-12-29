# MachSuite matched confidence intervals

Previous compiler `ce6b15b845` and new compiler `fcaf78cded` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.285× → 1.313× | -2.1% | 1/10 | 1.393× → 1.392× | +0.1% | 0/10 |
| Stock | 1.132× → 1.153× | -1.8% | 4/10 | 1.093× → 1.099× | -0.5% | 4/10 |
| Large | 1.001× → 1.009× | -0.8% | 3/10 | 1.046× → 1.058× | -1.1% | 3/10 |
| Optimization | 1.133× → 1.152× | -1.6% | 8/30 | 1.168× → 1.174× | -0.5% | 7/30 |
| Holdout | 3.147× → 3.144× | +0.1% | 1/9 | 3.127× → 3.112× | +0.5% | 1/9 |
| All 39 | 1.435× → 1.452× | -1.2% | 9/39 | 1.466× → 1.470× | -0.3% | 8/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.406× | 2.690× | 2.155× to 3.035× | -10.6% | -25.9% to +26.1% |
| Stencil 2D, stock | 1.915× | 1.909× | 1.810× to 2.019× | +0.3% | -2.2% to +4.2% |
| SpMV CRS, stock | 1.821× | 1.758× | 1.520× to 1.991× | +3.6% | -7.2% to +20.1% |
| SpMV ELLPACK, small | 1.660× | 1.717× | 1.605× to 1.824× | -3.3% | -9.5% to +2.5% |
| MD Grid, small | 1.585× | 1.626× | 1.535× to 1.798× | -2.6% | -12.8% to +8.3% |
| SpMV CRS, small | 1.588× | 1.617× | 1.506× to 1.720× | -1.8% | -7.3% to +5.8% |
| Radix Sort, small | 1.465× | 1.472× | 1.442× to 1.485× | -0.5% | -1.7% to +2.0% |
| MD KNN, small | 1.417× | 1.451× | 1.379× to 1.541× | -2.4% | -8.9% to +4.0% |
| Stencil 2D, large | 1.308× | 1.322× | 1.288× to 1.353× | -1.0% | -3.4% to +1.6% |
| SpMV ELLPACK, large | 1.259× | 1.306× | 1.240× to 1.384× | -3.6% | -8.8% to +2.4% |
| Radix Sort, large | 1.293× | 1.301× | 1.282× to 1.327× | -0.7% | -2.6% to +1.4% |
| Stencil 3D, large | 1.309× | 1.292× | 1.275× to 1.327× | +1.3% | -1.5% to +4.1% |
| MD Grid, stock | 1.110× | 1.272× | 1.118× to 1.314× | -12.7% | -15.2% to +10.4% |
| Needleman–Wunsch, small | 1.223× | 1.255× | 1.188× to 1.368× | -2.6% | -12.0% to +5.8% |
| Merge Sort, small | 1.161× | 1.185× | 1.152× to 1.208× | -2.0% | -5.0% to +1.8% |
| Radix Sort, stock | 1.184× | 1.183× | 1.168× to 1.210× | +0.1% | -2.3% to +1.3% |
| SpMV CRS, large | 1.127× | 1.175× | 1.118× to 1.377× | -4.0% | -17.6% to +16.9% |
| Stencil 2D, small | 1.094× | 1.113× | 1.036× to 1.167× | -1.7% | -10.2% to +5.3% |
| MD Grid, large | 1.106× | 1.100× | 1.048× to 1.114× | +0.6% | -0.6% to +6.1% |
| Backprop, small | 1.072× | 1.067× | 1.059× to 1.073× | +0.5% | -0.6% to +1.6% |
| Backprop, stock | 1.033× | 1.026× | 1.024× to 1.029× | +0.6% | +0.3% to +0.8% |
| Backprop, large | 1.028× | 1.021× | 1.020× to 1.023× | +0.6% | +0.4% to +0.8% |
| Stencil 3D, small | 0.851× | 0.895× ✓ | 0.848× to 0.952× | -5.0% | -12.7% to +4.2% |
| MD KNN, stock | 0.905× | 0.888× ✓ | 0.863× to 0.918× | +1.9% | -1.8% to +6.4% |
| MD KNN, large | 0.830× | 0.839× ✓ | 0.822× to 0.860× | -1.0% | -3.5% to +2.8% |
| Merge Sort, stock | 0.825× | 0.831× ✓ | 0.822× to 0.846× | -0.8% | -2.1% to +1.5% |
| Merge Sort, large | 0.779× | 0.780× ✓ | 0.776× to 0.784× | -0.1% | -0.7% to +0.3% |
| Stencil 3D, stock | 0.750× | 0.754× ✓ | 0.738× to 0.770× | -0.6% | -4.0% to +3.7% |
| Needleman–Wunsch, stock | 0.542× | 0.534× ✓ | 0.528× to 0.548× | +1.4% | -1.7% to +3.4% |
| Needleman–Wunsch, large | 0.437× | 0.435× ✓ | 0.430× to 0.440× | +0.3% | -0.9% to +1.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.394× | 2.393× | 2.336× to 2.500× | 0.0% | -3.0% to +2.8% |
| Stencil 2D, small | 2.185× | 2.132× | 2.000× to 2.410× | +2.5% | -4.9% to +12.5% |
| SpMV ELLPACK, small | 1.673× | 1.794× | 1.661× to 1.930× | -6.8% | -14.1% to +3.0% |
| SpMV ELLPACK, stock | 1.602× | 1.683× | 1.505× to 1.775× | -4.9% | -12.6% to +10.2% |
| SpMV CRS, large | 1.473× | 1.574× | 1.381× to 1.840× | -6.4% | -22.4% to +7.1% |
| SpMV CRS, small | 1.592× | 1.537× | 1.447× to 1.673× | +3.6% | -6.8% to +9.8% |
| Stencil 2D, large | 1.514× | 1.510× | 1.488× to 1.563× | +0.3% | -2.6% to +2.8% |
| SpMV ELLPACK, large | 1.430× | 1.471× | 1.407× to 1.570× | -2.8% | -8.2% to +1.6% |
| Radix Sort, small | 1.451× | 1.446× | 1.424× to 1.471× | +0.4% | -1.7% to +2.4% |
| MD Grid, small | 1.389× | 1.389× | 1.326× to 1.468× | 0.0% | -4.4% to +11.6% |
| Needleman–Wunsch, small | 1.354× | 1.360× | 1.321× to 1.395× | -0.5% | -3.4% to +2.3% |
| Radix Sort, large | 1.319× | 1.322× | 1.315× to 1.329× | -0.2% | -1.4% to +0.2% |
| Stencil 3D, large | 1.300× | 1.322× | 1.298× to 1.355× | -1.7% | -3.3% to +0.6% |
| SpMV CRS, stock | 1.291× | 1.282× | 1.226× to 1.360× | +0.7% | -7.7% to +12.9% |
| MD Grid, stock | 1.253× | 1.258× | 1.160× to 1.285× | -0.4% | -11.4% to +5.9% |
| MD KNN, small | 1.246× | 1.246× | 1.223× to 1.308× | 0.0% | -5.9% to +4.9% |
| Radix Sort, stock | 1.231× | 1.227× | 1.215× to 1.247× | +0.3% | -1.4% to +1.6% |
| Stencil 3D, small | 1.229× | 1.203× | 1.157× to 1.250× | +2.2% | -4.4% to +5.7% |
| MD Grid, large | 1.080× | 1.086× | 1.009× to 1.096× | -0.5% | -6.8% to +5.9% |
| Merge Sort, small | 1.065× | 1.077× | 1.042× to 1.098× | -1.1% | -4.1% to +2.8% |
| Backprop, small | 1.064× | 1.057× | 1.047× to 1.068× | +0.7% | -0.7% to +1.8% |
| Backprop, stock | 1.031× | 1.022× | 1.019× to 1.024× | +0.9% | +0.5% to +1.0% |
| Backprop, large | 1.026× | 1.018× | 1.016× to 1.019× | +0.8% | +0.5% to +0.9% |
| MD KNN, stock | 0.940× | 0.966× ✓ | 0.933× to 0.977× | -2.6% | -5.0% to +0.3% |
| Merge Sort, stock | 0.812× | 0.812× ✓ | 0.798× to 0.830× | -0.1% | -1.8% to +3.1% |
| Merge Sort, large | 0.775× | 0.773× ✓ | 0.771× to 0.775× | +0.3% | -0.1% to +0.8% |
| MD KNN, large | 0.737× | 0.736× ✓ | 0.727× to 0.751× | +0.1% | -2.1% to +1.9% |
| Stencil 3D, stock | 0.692× | 0.677× ✓ | 0.663× to 0.698× | +2.2% | -1.0% to +5.1% |
| Needleman–Wunsch, stock | 0.588× | 0.592× ✓ | 0.586× to 0.609× | -0.7% | -3.7% to +1.6% |
| Needleman–Wunsch, large | 0.452× | 0.456× ✓ | 0.447× to 0.468× | -1.0% | -2.5% to +0.8% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.280× | 9.319× | 9.096× to 9.471× | -0.4% | -1.9% to +1.2% |
| AES | 8.283× | 8.534× | 8.049× to 9.402× | -2.9% | -5.8% to +2.0% |
| Viterbi | 8.511× | 8.503× | 8.426× to 8.565× | +0.1% | -0.4% to +0.7% |
| FFT Transpose | 6.438× | 6.448× | 6.262× to 6.540× | -0.2% | -1.9% to +2.3% |
| BFS Queue | 2.778× | 2.718× | 2.676× to 2.883× | +2.2% | -3.0% to +9.3% |
| GEMM Blocked | 2.410× | 2.379× | 2.330× to 2.447× | +1.3% | -2.0% to +2.9% |
| BFS Bulk | 2.387× | 2.374× | 2.332× to 2.458× | +0.6% | -3.3% to +2.9% |
| KMP | 1.696× | 1.702× | 1.195× to 1.747× | -0.3% | -1.9% to +1.1% |
| GEMM Cubic | 0.265× | 0.263× ✓ | 0.259× to 0.270× | +0.6% | -1.7% to +3.1% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.934× | 9.934× | 9.200× to 10.860× | 0.0% | -2.1% to +1.8% |
| FFT | 9.253× | 9.284× | 9.090× to 9.474× | -0.3% | -1.7% to +1.8% |
| Viterbi | 8.530× | 8.512× | 8.431× to 8.605× | +0.2% | -0.5% to +0.8% |
| FFT Transpose | 6.258× | 6.220× | 6.121× to 6.338× | +0.6% | -0.9% to +2.1% |
| BFS Queue | 2.630× | 2.587× | 2.509× to 2.709× | +1.7% | -3.4% to +7.7% |
| GEMM Blocked | 2.257× | 2.239× | 2.200× to 2.291× | +0.8% | -2.4% to +2.9% |
| BFS Bulk | 2.189× | 2.189× | 2.143× to 2.241× | 0.0% | -2.0% to +2.8% |
| KMP | 1.698× | 1.712× | 1.677× to 1.765× | -0.8% | -2.6% to +0.2% |
| GEMM Cubic | 0.264× | 0.258× ✓ | 0.256× to 0.264× | +2.3% | -0.7% to +3.5% |
