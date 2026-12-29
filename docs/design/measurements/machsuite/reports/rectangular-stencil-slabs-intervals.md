# MachSuite matched confidence intervals

Previous compiler `757c4da361` and new compiler `e60213bc77` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.302× → 1.303× | -0.1% | 1/10 | 1.420× → 1.444× | -1.7% | 0/10 |
| Stock | 1.077× → 1.094× | -1.5% | 4/10 | 1.132× → 1.140× | -0.7% | 3/10 |
| Large | 1.027× → 1.017× | +1.0% | 3/10 | 1.064× → 1.058× | +0.6% | 3/10 |
| Optimization | 1.129× → 1.132× | -0.2% | 8/30 | 1.196× → 1.203× | -0.6% | 6/30 |
| Holdout | 3.107× → 3.103× | +0.1% | 1/9 | 3.122× → 3.129× | -0.2% | 1/9 |
| All 39 | 1.426× → 1.428× | -0.1% | 9/39 | 1.492× → 1.500× | -0.5% | 7/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.000× | 1.987× | 1.755× to 2.144× | +0.6% | -6.8% to +4.3% |
| SpMV CRS, stock | 1.602× | 1.836× | 1.381× to 2.000× | -12.8% | -19.5% to -1.3% |
| SpMV CRS, small | 1.690× | 1.720× | 1.514× to 1.819× | -1.7% | -12.9% to +9.6% |
| SpMV ELLPACK, small | 1.645× | 1.632× | 1.513× to 1.765× | +0.8% | -10.9% to +8.6% |
| SpMV ELLPACK, stock | 1.609× | 1.578× | 1.442× to 2.251× | +2.0% | -28.4% to +12.9% |
| MD KNN, small | 1.518× | 1.517× | 1.458× to 1.577× | 0.0% | -5.5% to +4.2% |
| Radix Sort, small | 1.529× | 1.498× | 1.458× to 1.517× | +2.1% | +0.3% to +5.1% |
| MD Grid, small | 1.483× | 1.483× | 1.381× to 1.622× | 0.0% | -10.1% to +12.9% |
| SpMV ELLPACK, large | 1.342× | 1.342× | 1.259× to 1.426× | 0.0% | -6.1% to +7.8% |
| Radix Sort, large | 1.311× | 1.321× | 1.301× to 1.331× | -0.7% | -2.1% to +0.9% |
| Stencil 3D, large | 1.307× | 1.292× | 1.256× to 1.327× | +1.2% | -1.1% to +4.6% |
| MD Grid, stock | 1.229× | 1.286× | 1.241× to 1.312× | -4.4% | -13.8% to +1.9% |
| Stencil 2D, large | 1.286× | 1.284× | 1.251× to 1.351× | +0.1% | -3.2% to +3.9% |
| SpMV CRS, large | 1.318× | 1.208× | 1.010× to 1.305× | +9.0% | -2.6% to +29.8% |
| Needleman–Wunsch, small | 1.157× | 1.201× | 1.158× to 1.245× | -3.7% | -8.1% to +2.8% |
| Radix Sort, stock | 1.164× | 1.183× | 1.168× to 1.206× | -1.6% | -2.9% to -0.2% |
| Merge Sort, small | 1.188× | 1.170× | 1.147× to 1.226× | +1.5% | -4.4% to +4.8% |
| Stencil 2D, small | 1.117× | 1.117× | 1.036× to 1.198× | 0.0% | -8.8% to +7.3% |
| MD Grid, large | 1.088× | 1.080× | 0.996× to 1.096× | +0.8% | -8.6% to +8.3% |
| Backprop, small | 1.037× | 1.036× | 1.021× to 1.039× | +0.1% | -0.4% to +1.6% |
| Backprop, large | 1.002× | 1.002× | 0.999× to 1.003× | 0.0% | -0.3% to +0.2% |
| Backprop, stock | 1.001× | 1.000× | 0.997× to 1.005× | +0.1% | -0.4% to +0.5% |
| Stencil 3D, small | 0.918× | 0.917× ✓ | 0.853× to 0.948× | 0.0% | -6.5% to +7.3% |
| MD KNN, large | 0.889× | 0.884× ✓ | 0.851× to 0.913× | +0.5% | -2.7% to +6.5% |
| Merge Sort, stock | 0.848× | 0.843× ✓ | 0.829× to 0.865× | +0.6% | -1.9% to +2.7% |
| MD KNN, stock | 0.817× | 0.837× ✓ | 0.811× to 0.865× | -2.3% | -5.0% to +1.8% |
| Merge Sort, large | 0.783× | 0.782× ✓ | 0.780× to 0.787× | +0.2% | -0.6% to +0.5% |
| Stencil 3D, stock | 0.759× | 0.734× ✓ | 0.719× to 0.764× | +3.5% | 0.0% to +8.4% |
| Needleman–Wunsch, stock | 0.541× | 0.541× ✓ | 0.531× to 0.563× | 0.0% | -3.6% to +2.8% |
| Needleman–Wunsch, large | 0.443× | 0.446× ✓ | 0.438× to 0.451× | -0.5% | -1.6% to +0.7% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.282× | 2.359× | 2.095× to 2.630× | -3.3% | -8.7% to +3.5% |
| Stencil 2D, stock | 2.373× | 2.302× | 2.250× to 2.417× | +3.1% | -1.0% to +6.1% |
| SpMV ELLPACK, stock | 1.867× | 1.905× | 1.785× to 2.062× | -2.0% | -10.0% to +6.0% |
| SpMV CRS, stock | 1.740× | 1.807× | 1.615× to 2.094× | -3.7% | -18.0% to +13.8% |
| SpMV ELLPACK, small | 1.656× | 1.759× | 1.468× to 1.892× | -5.9% | -12.3% to +5.2% |
| MD Grid, small | 1.518× | 1.601× | 1.448× to 1.660× | -5.2% | -11.9% to +7.2% |
| SpMV CRS, large | 1.544× | 1.557× | 1.252× to 1.727× | -0.9% | -16.2% to +24.5% |
| SpMV CRS, small | 1.571× | 1.553× | 1.384× to 1.679× | +1.2% | -8.2% to +10.9% |
| Stencil 2D, large | 1.550× | 1.531× | 1.506× to 1.569× | +1.3% | -1.8% to +4.4% |
| SpMV ELLPACK, large | 1.473× | 1.473× | 1.353× to 1.543× | 0.0% | -5.7% to +9.5% |
| Radix Sort, small | 1.441× | 1.439× | 1.409× to 1.468× | +0.1% | -2.9% to +3.6% |
| Needleman–Wunsch, small | 1.353× | 1.413× | 1.379× to 1.454× | -4.3% | -6.9% to -0.9% |
| MD KNN, small | 1.285× | 1.338× | 1.265× to 1.391× | -4.0% | -9.3% to +3.0% |
| Radix Sort, large | 1.338× | 1.331× | 1.323× to 1.345× | +0.5% | -0.8% to +1.1% |
| Stencil 3D, small | 1.343× | 1.250× | 1.206× to 1.324× | +7.4% | 0.0% to +19.1% |
| Stencil 3D, large | 1.295× | 1.224× | 1.208× to 1.260× | +5.7% | +2.5% to +7.5% |
| Radix Sort, stock | 1.210× | 1.205× | 1.186× to 1.231× | +0.4% | -1.7% to +2.0% |
| MD Grid, stock | 1.172× | 1.186× | 1.124× to 1.236× | -1.2% | -12.4% to +5.1% |
| Merge Sort, small | 1.071× | 1.095× | 1.065× to 1.118× | -2.2% | -3.8% to +0.6% |
| MD Grid, large | 1.084× | 1.086× | 0.993× to 1.092× | -0.2% | -0.8% to +9.7% |
| Backprop, small | 1.029× | 1.026× | 1.009× to 1.031× | +0.3% | -1.4% to +1.9% |
| Backprop, stock | 0.999× | 1.001× | 0.998× to 1.004× | -0.2% | -0.4% to +0.2% |
| Backprop, large | 1.000× | 1.000× | 0.998× to 1.002× | -0.1% | -0.3% to +0.2% |
| MD KNN, stock | 0.937× | 0.951× | 0.898× to 1.003× | -1.5% | -6.4% to +5.4% |
| Merge Sort, stock | 0.817× | 0.814× ✓ | 0.809× to 0.840× | +0.4% | -2.2% to +2.5% |
| MD KNN, large | 0.782× | 0.786× ✓ | 0.767× to 0.813× | -0.6% | -3.7% to +1.9% |
| Merge Sort, large | 0.775× | 0.776× ✓ | 0.774× to 0.782× | -0.2% | -1.1% to +0.3% |
| Stencil 3D, stock | 0.688× | 0.698× ✓ | 0.688× to 0.716× | -1.4% | -4.0% to +1.2% |
| Needleman–Wunsch, stock | 0.598× | 0.603× ✓ | 0.588× to 0.620× | -0.7% | -3.2% to +1.8% |
| Needleman–Wunsch, large | 0.466× | 0.463× ✓ | 0.456× to 0.474× | +0.7% | -1.9% to +2.9% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.234× | 9.279× | 9.102× to 9.420× | -0.5% | -1.7% to +1.4% |
| Viterbi | 8.401× | 8.390× | 8.291× to 8.554× | +0.1% | -1.2% to +1.5% |
| AES | 7.892× | 7.917× | 7.403× to 8.444× | -0.3% | -2.6% to +2.4% |
| FFT Transpose | 6.467× | 6.451× | 6.291× to 6.572× | +0.3% | -1.6% to +2.5% |
| BFS Queue | 2.782× | 2.663× | 2.558× to 2.785× | +4.4% | -0.9% to +10.3% |
| BFS Bulk | 2.313× | 2.352× | 2.285× to 2.420× | -1.7% | -4.8% to +2.2% |
| GEMM Blocked | 2.281× | 2.295× | 2.262× to 2.326× | -0.6% | -1.6% to +1.7% |
| KMP | 1.722× | 1.719× | 1.617× to 1.762× | +0.2% | -0.8% to +2.4% |
| GEMM Cubic | 0.270× | 0.271× ✓ | 0.264× to 0.279× | -0.6% | -1.5% to +0.7% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.120× | 9.134× | 8.951× to 9.348× | -0.2% | -1.7% to +1.9% |
| AES | 8.999× | 8.866× | 8.158× to 9.676× | +1.5% | -2.6% to +4.2% |
| Viterbi | 8.431× | 8.452× | 8.366× to 8.570× | -0.2% | -1.3% to +0.8% |
| FFT Transpose | 6.339× | 6.411× | 6.275× to 6.537× | -1.1% | -3.3% to +2.5% |
| BFS Queue | 2.702× | 2.763× | 2.614× to 2.864× | -2.2% | -6.8% to +5.3% |
| BFS Bulk | 2.423× | 2.436× | 2.357× to 2.609× | -0.5% | -7.8% to +5.8% |
| GEMM Blocked | 2.154× | 2.146× | 2.119× to 2.216× | +0.3% | -2.9% to +1.7% |
| KMP | 1.767× | 1.759× | 1.658× to 1.774× | +0.5% | -0.1% to +1.8% |
| GEMM Cubic | 0.258× | 0.258× ✓ | 0.255× to 0.267× | +0.2% | -1.1% to +3.3% |
