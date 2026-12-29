# MachSuite matched confidence intervals

Previous compiler `ff41a9cf89` and new compiler `0c3efcc96d` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.400× → 1.392× | +0.6% | 1/10 | 1.591× → 1.573× | +1.1% | 0/10 |
| Stock | 1.236× → 1.237× | 0.0% | 3/10 | 1.296× → 1.276× | +1.6% | 3/10 |
| Large | 1.215× → 1.194× | +1.8% | 2/10 | 1.264× → 1.265× | -0.1% | 2/10 |
| Optimization | 1.281× → 1.271× | +0.8% | 6/30 | 1.376× → 1.364× | +0.9% | 5/30 |
| Holdout | 3.520× → 3.519× | 0.0% | 1/9 | 3.517× → 3.523× | -0.2% | 1/9 |
| All 39 | 1.618× → 1.608× | +0.6% | 7/39 | 1.709× → 1.698× | +0.6% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.069× | 2.069× | 1.976× to 2.138× | 0.0% | -2.4% to +2.1% |
| MD Grid, small | 1.867× | 1.919× | 1.846× to 2.189× | -2.8% | -13.8% to +8.4% |
| SpMV CRS, stock | 1.712× | 1.754× | 1.581× to 1.863× | -2.4% | -8.6% to +4.0% |
| Backprop, small | 1.663× | 1.658× | 1.652× to 1.675× | +0.3% | -1.1% to +1.3% |
| SpMV CRS, small | 1.644× | 1.644× | 1.562× to 1.790× | 0.0% | -10.5% to +7.1% |
| Backprop, stock | 1.639× | 1.641× | 1.638× to 1.645× | -0.1% | -0.3% to +0.2% |
| Backprop, large | 1.635× | 1.635× | 1.634× to 1.638× | 0.0% | -0.2% to +0.1% |
| MD KNN, small | 1.655× | 1.620× | 1.562× to 1.699× | +2.2% | -2.5% to +4.4% |
| Radix Sort, small | 1.648× | 1.600× | 1.582× to 1.636× | +3.0% | -0.3% to +5.5% |
| MD Grid, large | 1.545× | 1.531× | 1.402× to 1.546× | +0.9% | -0.6% to +9.9% |
| MD Grid, stock | 1.501× | 1.514× | 1.439× to 1.626× | -0.9% | -9.3% to +10.9% |
| SpMV ELLPACK, small | 1.459× | 1.473× | 1.389× to 1.648× | -0.9% | -8.0% to +5.8% |
| SpMV ELLPACK, stock | 1.371× | 1.419× | 1.347× to 1.533× | -3.4% | -7.6% to +3.5% |
| Needleman–Wunsch, small | 1.407× | 1.412× | 1.376× to 1.445× | -0.3% | -3.0% to +2.4% |
| Radix Sort, large | 1.393× | 1.394× | 1.385× to 1.404× | -0.1% | -0.8% to +0.4% |
| Stencil 2D, large | 1.358× | 1.389× | 1.357× to 1.413× | -2.2% | -4.3% to +0.4% |
| Stencil 3D, large | 1.307× | 1.302× | 1.281× to 1.335× | +0.3% | -2.1% to +1.8% |
| Radix Sort, stock | 1.302× | 1.257× | 1.249× to 1.277× | +3.5% | +2.0% to +4.3% |
| SpMV ELLPACK, large | 1.201× | 1.256× | 1.174× to 1.361× | -4.3% | -12.3% to +3.7% |
| SpMV CRS, large | 1.541× | 1.206× | 1.140× to 1.500× | +27.8% | -8.4% to +41.1% |
| Merge Sort, small | 1.165× | 1.147× | 1.119× to 1.182× | +1.5% | -2.6% to +6.5% |
| MD KNN, large | 1.120× | 1.130× | 1.111× to 1.157× | -0.9% | -3.6% to +1.9% |
| MD KNN, stock | 1.105× | 1.098× | 1.074× to 1.134× | +0.7% | -2.4% to +3.7% |
| Stencil 2D, small | 1.009× | 1.028× | 0.964× to 1.075× | -1.8% | -7.1% to +4.8% |
| Merge Sort, stock | 0.834× | 0.823× ✓ | 0.811× to 0.836× | +1.3% | -0.3% to +2.8% |
| Stencil 3D, small | 0.858× | 0.821× ✓ | 0.765× to 0.874× | +4.6% | -3.4% to +15.3% |
| Needleman–Wunsch, stock | 0.798× | 0.794× ✓ | 0.781× to 0.805× | +0.5% | -0.8% to +1.6% |
| Merge Sort, large | 0.778× | 0.779× ✓ | 0.777× to 0.781× | -0.2% | -0.7% to +0.3% |
| Stencil 3D, stock | 0.730× | 0.724× ✓ | 0.705× to 0.745× | +0.9% | -2.4% to +4.0% |
| Needleman–Wunsch, large | 0.698× | 0.698× ✓ | 0.693× to 0.706× | 0.0% | -0.8% to +0.8% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.444× | 2.556× | 2.369× to 2.757× | -4.4% | -10.4% to +1.1% |
| Stencil 2D, stock | 2.558× | 2.533× | 2.427× to 2.610× | +1.0% | -2.6% to +5.4% |
| MD Grid, small | 2.031× | 1.980× | 1.873× to 2.183× | +2.5% | -11.9% to +15.9% |
| SpMV ELLPACK, stock | 1.793× | 1.812× | 1.736× to 1.980× | -1.0% | -5.4% to +2.2% |
| Needleman–Wunsch, small | 1.728× | 1.725× | 1.678× to 1.783× | +0.2% | -2.6% to +4.4% |
| Backprop, small | 1.649× | 1.655× | 1.648× to 1.668× | -0.4% | -1.1% to +0.1% |
| Stencil 2D, large | 1.635× | 1.654× | 1.616× to 1.691× | -1.2% | -3.1% to +1.1% |
| Backprop, stock | 1.643× | 1.644× | 1.641× to 1.648× | -0.1% | -0.3% to +0.1% |
| SpMV ELLPACK, small | 1.607× | 1.643× | 1.449× to 1.750× | -2.1% | -8.7% to +9.8% |
| Backprop, large | 1.635× | 1.636× | 1.634× to 1.639× | 0.0% | -0.3% to +0.1% |
| SpMV CRS, large | 1.569× | 1.583× | 1.531× to 1.718× | -0.9% | -8.1% to +4.8% |
| Radix Sort, small | 1.603× | 1.574× | 1.546× to 1.592× | +1.8% | -0.2% to +4.6% |
| MD Grid, large | 1.509× | 1.506× | 1.347× to 1.530× | +0.2% | -5.0% to +12.5% |
| MD KNN, small | 1.515× | 1.455× | 1.394× to 1.504× | +4.2% | +1.0% to +10.3% |
| SpMV ELLPACK, large | 1.442× | 1.442× | 1.326× to 1.482× | 0.0% | -4.6% to +6.6% |
| SpMV CRS, stock | 1.422× | 1.422× | 1.353× to 1.571× | 0.0% | -8.4% to +8.1% |
| SpMV CRS, small | 1.518× | 1.414× | 1.333× to 1.537× | +7.3% | +2.3% to +12.9% |
| MD Grid, stock | 1.567× | 1.409× | 1.381× to 1.562× | +11.2% | -0.4% to +14.9% |
| Radix Sort, large | 1.416× | 1.391× | 1.384× to 1.409× | +1.8% | +0.5% to +2.4% |
| Stencil 3D, large | 1.294× | 1.305× | 1.274× to 1.326× | -0.8% | -2.3% to +2.0% |
| Radix Sort, stock | 1.330× | 1.291× | 1.278× to 1.303× | +3.0% | +2.1% to +4.3% |
| MD KNN, stock | 1.210× | 1.196× | 1.163× to 1.226× | +1.2% | -0.9% to +4.2% |
| MD KNN, large | 1.099× | 1.108× | 1.091× to 1.124× | -0.8% | -3.2% to +1.3% |
| Stencil 3D, small | 1.144× | 1.105× | 1.052× to 1.161× | +3.6% | -2.3% to +11.9% |
| Merge Sort, small | 1.086× | 1.095× | 1.077× to 1.101× | -0.8% | -3.0% to +2.7% |
| Needleman–Wunsch, stock | 0.896× | 0.889× ✓ | 0.872× to 0.900× | +0.7% | -0.7% to +2.2% |
| Merge Sort, stock | 0.809× | 0.801× ✓ | 0.795× to 0.821× | +1.1% | -1.8% to +2.1% |
| Merge Sort, large | 0.772× | 0.769× ✓ | 0.765× to 0.772× | +0.4% | -0.2% to +1.0% |
| Needleman–Wunsch, large | 0.731× | 0.731× ✓ | 0.723× to 0.743× | -0.1% | -0.6% to +1.0% |
| Stencil 3D, stock | 0.683× | 0.686× ✓ | 0.675× to 0.698× | -0.5% | -2.9% to +1.2% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.231× | 9.251× | 9.161× to 9.392× | -0.2% | -1.0% to +0.5% |
| Viterbi | 8.292× | 8.312× | 8.227× to 8.519× | -0.2% | -0.5% to 0.0% |
| AES | 8.251× | 8.223× | 7.294× to 9.151× | +0.3% | -2.3% to +3.4% |
| FFT Transpose | 6.712× | 6.774× | 6.678× to 6.915× | -0.9% | -3.1% to +0.8% |
| BFS Queue | 3.586× | 3.622× | 3.500× to 3.771× | -1.0% | -5.4% to +3.2% |
| GEMM Blocked | 2.931× | 2.969× | 2.926× to 3.012× | -1.3% | -2.4% to +0.3% |
| BFS Bulk | 3.026× | 2.965× | 2.897× to 3.065× | +2.0% | -1.6% to +5.1% |
| KMP | 2.238× | 2.232× | 1.598× to 2.290× | +0.3% | -0.7% to +0.5% |
| GEMM Cubic | 0.275× | 0.271× ✓ | 0.267× to 0.276× | +1.5% | +0.2% to +3.0% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 9.703× | 9.667× | 8.464× to 10.455× | +0.4% | -3.2% to +3.8% |
| FFT | 9.370× | 9.356× | 9.131× to 9.493× | +0.1% | -1.0% to +1.2% |
| Viterbi | 8.403× | 8.396× | 8.330× to 8.667× | +0.1% | -0.1% to +0.2% |
| FFT Transpose | 6.693× | 6.740× | 6.642× to 6.812× | -0.7% | -1.3% to +0.3% |
| BFS Queue | 3.579× | 3.652× | 3.473× to 3.834× | -2.0% | -5.2% to +2.2% |
| GEMM Blocked | 2.807× | 2.797× | 2.761× to 2.835× | +0.4% | -1.0% to +1.1% |
| BFS Bulk | 2.665× | 2.640× | 2.586× to 2.724× | +1.0% | -1.3% to +3.2% |
| KMP | 2.250× | 2.247× | 2.206× to 2.285× | +0.1% | -0.2% to +0.7% |
| GEMM Cubic | 0.268× | 0.270× ✓ | 0.267× to 0.272× | -0.8% | -1.8% to +1.2% |
