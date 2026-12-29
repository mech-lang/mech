# MachSuite matched confidence intervals

Previous compiler `7f58cc610b` and new compiler `84e788fe10` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.483× → 1.466× | +1.2% | 0/10 | 1.654× → 1.665× | -0.6% | 0/10 |
| Stock | 1.323× → 1.416× | -6.5% | 3/10 | 1.428× → 1.390× | +2.7% | 3/10 |
| Large | 1.291× → 1.276× | +1.1% | 2/10 | 1.312× → 1.308× | +0.3% | 2/10 |
| Optimization | 1.363× → 1.383× | -1.5% | 5/30 | 1.458× → 1.446× | +0.8% | 5/30 |
| Holdout | 3.640× → 3.618× | +0.6% | 1/9 | 3.689× → 3.674× | +0.4% | 1/9 |
| All 39 | 1.710× → 1.727× | -1.0% | 6/39 | 1.806× → 1.794× | +0.7% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.582× | 2.817× | 2.616× to 3.000× | -43.8% | -47.6% to -38.8% |
| Stencil 2D, stock | 2.210× | 2.276× | 1.928× to 2.442× | -2.9% | -5.5% to +2.5% |
| MD Grid, small | 2.322× | 2.147× | 2.069× to 2.360× | +8.2% | -5.3% to +13.8% |
| Radix Sort, small | 2.016× | 2.012× | 1.984× to 2.049× | +0.2% | -2.1% to +1.7% |
| Radix Sort, large | 1.826× | 1.828× | 1.819× to 1.842× | -0.1% | -0.5% to +0.6% |
| SpMV CRS, stock | 1.750× | 1.792× | 1.691× to 1.906× | -2.3% | -12.7% to +4.9% |
| MD Grid, stock | 1.735× | 1.752× | 1.696× to 1.801× | -1.0% | -7.8% to +6.7% |
| MD KNN, small | 1.761× | 1.704× | 1.636× to 1.807× | +3.3% | -2.5% to +8.4% |
| Radix Sort, stock | 1.700× | 1.691× | 1.662× to 1.705× | +0.5% | -0.6% to +2.2% |
| MD Grid, large | 1.618× | 1.672× | 1.575× to 1.689× | -3.2% | -6.5% to +4.1% |
| Backprop, small | 1.651× | 1.658× | 1.650× to 1.674× | -0.4% | -1.4% to +0.1% |
| Backprop, stock | 1.643× | 1.641× | 1.638× to 1.647× | +0.1% | -0.3% to +0.3% |
| Backprop, large | 1.634× | 1.635× | 1.633× to 1.636× | 0.0% | -0.1% to +0.1% |
| SpMV CRS, small | 1.546× | 1.591× | 1.500× to 1.758× | -2.8% | -10.5% to +4.8% |
| SpMV ELLPACK, small | 1.514× | 1.473× | 1.406× to 1.571× | +2.8% | -2.7% to +12.3% |
| SpMV ELLPACK, large | 1.351× | 1.467× | 1.406× to 1.550× | -7.9% | -16.1% to -3.0% |
| Stencil 2D, large | 1.384× | 1.390× | 1.367× to 1.438× | -0.4% | -3.5% to +3.0% |
| Needleman–Wunsch, small | 1.401× | 1.373× | 1.342× to 1.416× | +2.0% | -1.2% to +3.8% |
| Stencil 3D, large | 1.316× | 1.321× | 1.290× to 1.351× | -0.4% | -2.6% to +2.8% |
| SpMV CRS, large | 1.594× | 1.288× | 1.192× to 1.607× | +23.8% | -10.4% to +34.1% |
| MD KNN, large | 1.236× | 1.208× | 1.193× to 1.227× | +2.3% | +0.4% to +4.2% |
| MD KNN, stock | 1.185× | 1.183× | 1.146× to 1.210× | +0.2% | -2.6% to +3.5% |
| Merge Sort, small | 1.185× | 1.164× | 1.149× to 1.192× | +1.8% | -1.8% to +5.1% |
| Stencil 2D, small | 1.028× | 1.056× | 0.982× to 1.180× | -2.7% | -9.4% to +4.6% |
| Stencil 3D, small | 0.948× | 0.948× | 0.897× to 1.015× | 0.0% | -6.3% to +5.9% |
| Merge Sort, stock | 0.829× | 0.840× ✓ | 0.828× to 0.852× | -1.4% | -2.7% to +0.1% |
| Needleman–Wunsch, stock | 0.788× | 0.785× ✓ | 0.776× to 0.796× | +0.4% | -0.9% to +1.7% |
| Merge Sort, large | 0.775× | 0.780× ✓ | 0.775× to 0.782× | -0.7% | -1.0% to 0.0% |
| Stencil 3D, stock | 0.718× | 0.742× ✓ | 0.726× to 0.772× | -3.2% | -6.9% to -0.4% |
| Needleman–Wunsch, large | 0.706× | 0.702× ✓ | 0.694× to 0.712× | +0.6% | -0.5% to +1.4% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.714× | 2.738× | 2.672× to 2.836× | -0.9% | -4.7% to +4.2% |
| Stencil 2D, small | 2.470× | 2.675× | 2.433× to 2.874× | -7.7% | -12.5% to 0.0% |
| MD Grid, small | 2.058× | 2.031× | 1.981× to 2.161× | +1.4% | -4.7% to +4.5% |
| Radix Sort, small | 2.005× | 2.017× | 1.992× to 2.047× | -0.6% | -2.0% to +1.3% |
| Radix Sort, large | 1.855× | 1.867× | 1.857× to 1.878× | -0.6% | -1.0% to +0.2% |
| SpMV ELLPACK, stock | 2.786× | 1.854× | 1.685× to 2.000× | +50.3% | +41.2% to +60.5% |
| Needleman–Wunsch, small | 1.778× | 1.769× | 1.725× to 1.824× | +0.5% | -3.1% to +5.6% |
| Radix Sort, stock | 1.782× | 1.765× | 1.754× to 1.779× | +1.0% | -0.2% to +2.0% |
| MD Grid, stock | 1.666× | 1.748× | 1.621× to 1.813× | -4.7% | -9.2% to +7.0% |
| Backprop, small | 1.647× | 1.651× | 1.647× to 1.668× | -0.2% | -1.2% to 0.0% |
| Backprop, stock | 1.643× | 1.644× | 1.641× to 1.647× | 0.0% | -0.2% to +0.1% |
| SpMV CRS, large | 1.583× | 1.639× | 1.549× to 1.899× | -3.4% | -18.0% to +1.3% |
| Backprop, large | 1.635× | 1.636× | 1.634× to 1.637× | -0.1% | -0.2% to +0.1% |
| Stencil 2D, large | 1.600× | 1.600× | 1.573× to 1.625× | 0.0% | -1.3% to +2.8% |
| MD Grid, large | 1.646× | 1.598× | 1.535× to 1.675× | +3.0% | -7.3% to +8.3% |
| SpMV ELLPACK, small | 1.642× | 1.589× | 1.433× to 1.740× | +3.3% | -4.2% to +10.5% |
| MD KNN, small | 1.576× | 1.584× | 1.534× to 1.630× | -0.5% | -4.8% to +1.9% |
| SpMV CRS, stock | 1.390× | 1.530× | 1.374× to 1.780× | -9.2% | -21.8% to +0.7% |
| SpMV CRS, small | 1.501× | 1.518× | 1.429× to 1.661× | -1.2% | -8.0% to +9.4% |
| SpMV ELLPACK, large | 1.474× | 1.415× | 1.345× to 1.476× | +4.1% | +1.7% to +9.7% |
| MD KNN, stock | 1.384× | 1.381× | 1.329× to 1.532× | +0.2% | -10.2% to +11.7% |
| Stencil 3D, large | 1.287× | 1.296× | 1.277× to 1.321× | -0.7% | -2.5% to +1.0% |
| Stencil 3D, small | 1.211× | 1.237× | 1.154× to 1.324× | -2.1% | -10.2% to +12.1% |
| MD KNN, large | 1.126× | 1.126× | 1.104× to 1.144× | 0.0% | -1.6% to +2.1% |
| Merge Sort, small | 1.092× | 1.080× | 1.047× to 1.095× | +1.1% | -1.1% to +4.0% |
| Needleman–Wunsch, stock | 0.890× | 0.893× ✓ | 0.883× to 0.903× | -0.3% | -1.3% to +0.9% |
| Merge Sort, stock | 0.821× | 0.816× ✓ | 0.803× to 0.831× | +0.7% | -1.5% to +2.2% |
| Merge Sort, large | 0.771× | 0.767× ✓ | 0.765× to 0.771× | +0.5% | -0.2% to +1.0% |
| Needleman–Wunsch, large | 0.727× | 0.722× ✓ | 0.718× to 0.731× | +0.6% | -0.4% to +1.3% |
| Stencil 3D, stock | 0.678× | 0.678× ✓ | 0.665× to 0.691× | 0.0% | -2.0% to +1.7% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 10.791× | 10.722× | 10.002× to 11.685× | +0.6% | -2.0% to +3.7% |
| FFT | 9.343× | 9.368× | 9.202× to 9.563× | -0.3% | -1.5% to +1.3% |
| Viterbi | 8.593× | 8.576× | 8.471× to 8.711× | +0.2% | -0.4% to +0.9% |
| FFT Transpose | 6.536× | 6.483× | 6.347× to 6.618× | +0.8% | -1.6% to +3.4% |
| BFS Queue | 3.692× | 3.692× | 3.607× to 3.838× | 0.0% | -2.8% to +3.8% |
| BFS Bulk | 2.995× | 2.987× | 2.868× to 3.131× | +0.3% | -3.5% to +3.9% |
| GEMM Blocked | 2.891× | 2.885× | 2.838× to 2.957× | +0.2% | -1.3% to +1.9% |
| KMP | 2.229× | 2.180× | 2.136× to 2.269× | +2.3% | -1.2% to +4.4% |
| GEMM Cubic | 0.278× | 0.274× ✓ | 0.269× to 0.276× | +1.4% | +0.2% to +2.3% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.223× | 15.000× | 13.822× to 15.333× | +1.5% | -1.4% to +3.7% |
| FFT | 9.055× | 9.072× | 8.946× to 9.238× | -0.2% | -1.5% to +1.3% |
| Viterbi | 8.557× | 8.537× | 8.460× to 8.627× | +0.2% | -0.5% to +1.0% |
| FFT Transpose | 6.483× | 6.447× | 6.254× to 6.556× | +0.6% | -1.5% to +2.6% |
| BFS Queue | 3.587× | 3.653× | 3.532× to 3.776× | -1.8% | -4.4% to +3.1% |
| GEMM Blocked | 2.801× | 2.800× | 2.757× to 2.836× | 0.0% | -1.3% to +1.8% |
| BFS Bulk | 2.759× | 2.689× | 2.595× to 2.794× | +2.6% | -1.6% to +8.2% |
| KMP | 2.210× | 2.214× | 2.166× to 2.258× | -0.2% | -2.0% to +1.9% |
| GEMM Cubic | 0.270× | 0.268× ✓ | 0.263× to 0.274× | +0.8% | -1.2% to +2.3% |
