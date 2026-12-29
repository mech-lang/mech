# MachSuite matched confidence intervals

Previous compiler `c1f0a3b3eb` and new compiler `387a1cfa2c` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.667× → 1.636× | +1.9% | 1/10 | 1.842× → 1.826× | +0.9% | 0/10 |
| Stock | 1.561× → 1.566× | -0.3% | 1/10 | 1.589× → 1.591× | -0.1% | 1/10 |
| Large | 1.519× → 1.477× | +2.9% | 0/10 | 1.556× → 1.542× | +0.9% | 0/10 |
| Optimization | 1.581× → 1.558× | +1.5% | 2/30 | 1.658× → 1.648× | +0.6% | 1/30 |
| Holdout | 3.532× → 3.534× | 0.0% | 1/9 | 3.545× → 3.536× | +0.3% | 1/9 |
| All 39 | 1.904× → 1.882× | +1.1% | 3/39 | 1.975× → 1.966× | +0.5% | 2/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.404× | 2.367× | 2.233× to 2.539× | +1.6% | -0.5% to +6.1% |
| Radix Sort, small | 2.316× | 2.318× | 2.282× to 2.375× | -0.1% | -2.1% to +1.2% |
| Radix Sort, large | 2.158× | 2.153× | 2.132× to 2.168× | +0.2% | -0.6% to +0.9% |
| SpMV ELLPACK, stock | 2.034× | 2.093× | 1.967× to 2.317× | -2.8% | -13.3% to +5.0% |
| MD Grid, small | 2.085× | 2.038× | 1.995× to 2.303× | +2.3% | -9.4% to +6.2% |
| Merge Sort, small | 2.003× | 1.997× | 1.962× to 2.035× | +0.3% | -1.7% to +2.4% |
| Radix Sort, stock | 1.986× | 1.980× | 1.955× to 2.007× | +0.3% | -1.0% to +1.4% |
| MD KNN, small | 1.951× | 1.889× | 1.781× to 1.985× | +3.3% | -1.8% to +8.7% |
| MD Grid, stock | 1.728× | 1.838× | 1.718× to 1.904× | -6.0% | -10.6% to +4.1% |
| Needleman–Wunsch, small | 1.691× | 1.705× | 1.666× to 1.738× | -0.8% | -2.5% to +1.3% |
| SpMV CRS, stock | 1.726× | 1.702× | 1.411× to 1.833× | +1.4% | -5.5% to +6.8% |
| SpMV ELLPACK, small | 1.771× | 1.689× | 1.590× to 1.800× | +4.8% | 0.0% to +15.3% |
| Backprop, small | 1.673× | 1.675× | 1.653× to 1.679× | -0.2% | -1.2% to +1.2% |
| MD Grid, large | 1.621× | 1.660× | 1.595× to 1.681× | -2.3% | -7.2% to +4.3% |
| SpMV ELLPACK, large | 1.650× | 1.656× | 1.548× to 1.714× | -0.3% | -4.4% to +5.2% |
| Backprop, stock | 1.640× | 1.644× | 1.641× to 1.648× | -0.2% | -0.5% to 0.0% |
| Backprop, large | 1.635× | 1.635× | 1.633× to 1.639× | 0.0% | -0.3% to +0.2% |
| SpMV CRS, small | 1.621× | 1.606× | 1.484× to 1.711× | +0.9% | -6.6% to +15.0% |
| Merge Sort, stock | 1.601× | 1.597× | 1.586× to 1.607× | +0.2% | -0.3% to +0.9% |
| Merge Sort, large | 1.502× | 1.503× | 1.501× to 1.505× | 0.0% | -0.2% to +0.1% |
| Stencil 2D, large | 1.491× | 1.416× | 1.367× to 1.467× | +5.3% | +2.1% to +9.1% |
| MD KNN, large | 1.390× | 1.378× | 1.371× to 1.408× | +0.9% | -1.3% to +1.8% |
| MD KNN, stock | 1.355× | 1.343× | 1.314× to 1.366× | +0.9% | -1.6% to +2.6% |
| Stencil 3D, large | 1.374× | 1.332× | 1.304× to 1.355× | +3.2% | +0.8% to +6.7% |
| SpMV CRS, large | 1.562× | 1.257× | 1.182× to 1.613× | +24.2% | -12.6% to +39.5% |
| Stencil 2D, small | 1.113× | 1.076× | 1.037× to 1.153× | +3.5% | -3.4% to +9.6% |
| Needleman–Wunsch, stock | 1.068× | 1.071× | 1.057× to 1.092× | -0.3% | -1.8% to +1.3% |
| Needleman–Wunsch, large | 1.038× | 1.040× | 1.023× to 1.050× | -0.2% | -1.4% to +0.8% |
| Stencil 3D, small | 0.969× | 0.924× ✓ | 0.866× to 0.961× | +4.9% | +0.8% to +10.3% |
| Stencil 3D, stock | 0.782× | 0.763× ✓ | 0.731× to 0.781× | +2.5% | -1.0% to +9.2% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.934× | 2.778× | 2.683× to 2.883× | +5.6% | +0.3% to +8.9% |
| Radix Sort, small | 2.313× | 2.328× | 2.286× to 2.357× | -0.7% | -1.8% to +1.0% |
| Stencil 2D, small | 2.397× | 2.239× | 2.050× to 2.472× | +7.1% | -4.2% to +13.2% |
| Radix Sort, large | 2.162× | 2.166× | 2.154× to 2.182× | -0.2% | -0.8% to +0.4% |
| Needleman–Wunsch, small | 2.091× | 2.079× | 2.036× to 2.126× | +0.6% | -1.0% to +2.1% |
| MD Grid, small | 2.036× | 2.058× | 2.033× to 2.187× | -1.1% | -6.4% to +4.8% |
| Radix Sort, stock | 2.048× | 2.031× | 2.014× to 2.051× | +0.8% | -0.5% to +1.7% |
| SpMV ELLPACK, stock | 1.989× | 2.000× | 1.853× to 2.060× | -0.5% | -3.9% to +7.5% |
| Merge Sort, small | 1.908× | 1.905× | 1.891× to 1.935× | +0.2% | -1.4% to +1.1% |
| SpMV ELLPACK, small | 1.714× | 1.785× | 1.643× to 1.889× | -4.0% | -14.0% to +4.0% |
| MD Grid, stock | 1.668× | 1.772× | 1.646× to 1.851× | -5.8% | -11.3% to +1.6% |
| MD KNN, small | 1.689× | 1.750× | 1.656× to 1.788× | -3.5% | -6.3% to +1.8% |
| SpMV CRS, large | 1.664× | 1.671× | 1.599× to 1.778× | -0.4% | -7.1% to +25.6% |
| Backprop, small | 1.658× | 1.668× | 1.650× to 1.673× | -0.6% | -1.4% to +1.1% |
| MD Grid, large | 1.670× | 1.667× | 1.569× to 1.676× | +0.2% | -6.9% to +5.8% |
| SpMV ELLPACK, large | 1.637× | 1.649× | 1.580× to 1.693× | -0.7% | -3.5% to +3.3% |
| Backprop, stock | 1.644× | 1.642× | 1.640× to 1.646× | +0.1% | -0.2% to +0.3% |
| Stencil 2D, large | 1.761× | 1.637× | 1.610× to 1.699× | +7.6% | +3.8% to +9.9% |
| Backprop, large | 1.635× | 1.635× | 1.633× to 1.637× | 0.0% | -0.2% to +0.1% |
| Merge Sort, stock | 1.573× | 1.578× | 1.567× to 1.609× | -0.3% | -1.0% to +0.7% |
| SpMV CRS, stock | 1.441× | 1.539× | 1.385× to 1.815× | -6.3% | -21.3% to +4.3% |
| SpMV CRS, small | 1.508× | 1.526× | 1.388× to 1.740× | -1.2% | -10.9% to +2.4% |
| Merge Sort, large | 1.497× | 1.497× | 1.494× to 1.500× | 0.0% | -0.2% to +0.2% |
| MD KNN, stock | 1.454× | 1.460× | 1.414× to 1.505× | -0.4% | -3.5% to +2.8% |
| MD KNN, large | 1.337× | 1.332× | 1.314× to 1.356× | +0.4% | -1.7% to +1.8% |
| Stencil 3D, large | 1.349× | 1.309× | 1.287× to 1.329× | +3.1% | +1.5% to +5.0% |
| Needleman–Wunsch, stock | 1.288× | 1.293× | 1.281× to 1.312× | -0.4% | -1.5% to +0.4% |
| Stencil 3D, small | 1.377× | 1.221× | 1.117× to 1.325× | +12.8% | +5.1% to +23.4% |
| Needleman–Wunsch, large | 1.089× | 1.093× | 1.083× to 1.104× | -0.3% | -1.2% to +0.6% |
| Stencil 3D, stock | 0.737× | 0.690× ✓ | 0.682× to 0.706× | +6.8% | +3.9% to +9.8% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| FFT | 9.460× | 9.525× | 9.307× to 9.598× | -0.7% | -2.0% to +1.2% |
| Viterbi | 8.406× | 8.406× | 8.267× to 8.626× | 0.0% | -0.2% to +0.4% |
| AES | 8.080× | 8.054× | 7.161× to 8.962× | +0.3% | -2.2% to +3.0% |
| FFT Transpose | 6.519× | 6.503× | 6.365× to 6.662× | +0.2% | -1.9% to +2.6% |
| BFS Queue | 3.741× | 3.759× | 3.648× to 3.916× | -0.5% | -4.3% to +2.6% |
| BFS Bulk | 2.983× | 2.970× | 2.854× to 3.096× | +0.4% | -2.9% to +4.4% |
| GEMM Blocked | 2.941× | 2.959× | 2.910× to 2.997× | -0.6% | -1.9% to +1.3% |
| KMP | 2.255× | 2.253× | 1.665× to 2.308× | +0.1% | -0.4% to +1.7% |
| GEMM Cubic | 0.276× | 0.275× ✓ | 0.272× to 0.278× | +0.4% | -0.7% to +1.7% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 10.060× | 10.167× | 9.233× to 10.416× | -1.1% | -3.4% to +2.8% |
| FFT | 9.368× | 9.374× | 9.226× to 9.524× | -0.1% | -1.1% to +1.3% |
| Viterbi | 8.495× | 8.494× | 8.305× to 8.675× | 0.0% | -0.4% to +0.5% |
| FFT Transpose | 6.447× | 6.428× | 6.318× to 6.528× | +0.3% | -1.2% to +2.5% |
| BFS Queue | 3.694× | 3.572× | 3.460× to 3.741× | +3.4% | -2.1% to +9.7% |
| BFS Bulk | 2.754× | 2.759× | 2.689× to 2.817× | -0.2% | -2.3% to +1.3% |
| GEMM Blocked | 2.761× | 2.745× | 2.702× to 2.798× | +0.6% | -1.4% to +2.1% |
| KMP | 2.254× | 2.254× | 2.218× to 2.283× | 0.0% | -1.0% to +0.9% |
| GEMM Cubic | 0.270× | 0.272× ✓ | 0.270× to 0.275× | -0.7% | -2.0% to +0.4% |
