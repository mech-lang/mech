# MachSuite matched confidence intervals

Previous compiler `e319c0b5ab` and new compiler `0f7155cd57` against strict Clang 23.1.4 C on Apple M3.

Each row uses all 48 interleaved blocks. Intervals are 95% paired bootstrap estimates with 10,000 resamples per comparison. ✓ requires the unrounded upper Mech/C bound to be below 1×. Each test is individual. Positive speedup favors the new build.

| Cases | Complete call | Speedup | Parity | Compiled entry | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 1.392× → 1.360× | +2.3% | 1/10 | 1.554× → 1.572× | -1.1% | 0/10 |
| Stock | 1.240× → 1.272× | -2.5% | 3/10 | 1.307× → 1.301× | +0.4% | 3/10 |
| Large | 1.158× → 1.157× | 0.0% | 2/10 | 1.238× → 1.223× | +1.2% | 2/10 |
| Optimization | 1.259× → 1.260× | -0.1% | 6/30 | 1.360× → 1.358× | +0.2% | 5/30 |
| Holdout | 3.686× → 3.678× | +0.2% | 1/9 | 3.732× → 3.722× | +0.3% | 1/9 |
| All 39 | 1.614× → 1.614× | 0.0% | 7/39 | 1.716× → 1.713× | +0.2% | 6/39 |

Each case has equal weight in the geometric mean. Each optimization kernel contributes three sizes. The frozen holdouts contribute stock inputs only.

## Optimization, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 1.877× | 2.361× | 2.067× to 2.711× | -20.5% | -31.5% to -5.6% |
| Stencil 2D, stock | 2.092× | 2.104× | 2.025× to 2.191× | -0.6% | -2.9% to +4.0% |
| MD Grid, small | 1.964× | 1.863× | 1.817× to 1.991× | +5.4% | -2.5% to +16.9% |
| MD KNN, small | 1.617× | 1.602× | 1.543× to 1.652× | +0.9% | -2.6% to +4.1% |
| SpMV CRS, small | 1.662× | 1.600× | 1.447× to 1.709× | +3.9% | -3.7% to +16.7% |
| Radix Sort, small | 1.574× | 1.570× | 1.549× to 1.607× | +0.3% | -2.0% to +2.8% |
| MD Grid, stock | 1.506× | 1.556× | 1.455× to 1.672× | -3.2% | -10.7% to +7.6% |
| SpMV ELLPACK, stock | 1.580× | 1.553× | 1.467× to 1.676× | +1.7% | -6.0% to +10.1% |
| SpMV ELLPACK, small | 1.550× | 1.507× | 1.373× to 1.629× | +2.8% | -5.6% to +8.8% |
| Backprop, large | 1.481× | 1.481× | 1.479× to 1.483× | 0.0% | -0.2% to +0.1% |
| MD Grid, large | 1.436× | 1.460× | 1.347× to 1.538× | -1.7% | -11.0% to +13.4% |
| Backprop, small | 1.455× | 1.440× | 1.433× to 1.456× | +1.1% | -0.6% to +1.6% |
| Backprop, stock | 1.426× | 1.428× | 1.425× to 1.432× | -0.2% | -0.4% to +0.1% |
| Radix Sort, large | 1.393× | 1.403× | 1.384× to 1.414× | -0.7% | -1.6% to +0.9% |
| Needleman–Wunsch, small | 1.391× | 1.375× | 1.355× to 1.415× | +1.2% | -1.7% to +3.6% |
| Stencil 2D, large | 1.386× | 1.363× | 1.328× to 1.395× | +1.8% | -0.5% to +3.5% |
| Stencil 3D, large | 1.328× | 1.306× | 1.277× to 1.330× | +1.7% | -1.0% to +6.7% |
| SpMV ELLPACK, large | 1.312× | 1.301× | 1.176× to 1.424× | +0.8% | -9.0% to +11.6% |
| Radix Sort, stock | 1.261× | 1.259× | 1.248× to 1.273× | +0.2% | -1.0% to +0.8% |
| Merge Sort, small | 1.186× | 1.151× | 1.127× to 1.196× | +3.1% | -1.5% to +7.6% |
| SpMV CRS, large | 1.076× | 1.095× | 1.028× to 1.176× | -1.7% | -12.9% to +5.5% |
| MD KNN, stock | 1.067× | 1.060× | 1.036× to 1.093× | +0.7% | -2.6% to +3.7% |
| MD KNN, large | 1.031× | 1.027× | 1.012× to 1.043× | +0.4% | -1.5% to +2.6% |
| Stencil 2D, small | 1.074× | 1.009× | 0.929× to 1.102× | +6.4% | +1.8% to +12.7% |
| Stencil 3D, small | 0.821× | 0.836× ✓ | 0.806× to 0.875× | -1.8% | -7.0% to +5.6% |
| Merge Sort, stock | 0.829× | 0.832× ✓ | 0.819× to 0.847× | -0.3% | -1.9% to +1.5% |
| Needleman–Wunsch, stock | 0.792× | 0.785× ✓ | 0.773× to 0.800× | +0.9% | -1.1% to +2.3% |
| Merge Sort, large | 0.776× | 0.778× ✓ | 0.775× to 0.780× | -0.1% | -0.8% to +0.5% |
| Stencil 3D, stock | 0.728× | 0.741× ✓ | 0.724× to 0.768× | -1.7% | -5.1% to +1.8% |
| Needleman–Wunsch, large | 0.704× | 0.703× ✓ | 0.693× to 0.710× | +0.2% | -0.7% to +0.9% |

## Optimization, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.515× | 2.596× | 2.318× to 2.848× | -3.1% | -12.3% to +4.2% |
| Stencil 2D, stock | 2.617× | 2.583× | 2.496× to 2.683× | +1.3% | -1.9% to +4.0% |
| MD Grid, small | 2.078× | 1.983× | 1.900× to 2.172× | +4.8% | -7.9% to +12.6% |
| SpMV ELLPACK, stock | 1.902× | 1.892× | 1.790× to 2.031× | +0.5% | -6.1% to +4.2% |
| SpMV CRS, stock | 1.784× | 1.882× | 1.784× to 2.020× | -5.2% | -10.9% to +3.1% |
| Needleman–Wunsch, small | 1.745× | 1.782× | 1.745× to 1.835× | -2.1% | -5.5% to +0.4% |
| SpMV CRS, small | 1.577× | 1.652× | 1.519× to 1.844× | -4.6% | -13.7% to +2.4% |
| SpMV CRS, large | 1.596× | 1.602× | 1.473× to 2.061× | -0.4% | -23.0% to +19.0% |
| Stencil 2D, large | 1.614× | 1.599× | 1.577× to 1.623× | +0.9% | -0.3% to +2.5% |
| Radix Sort, small | 1.570× | 1.574× | 1.548× to 1.598× | -0.2% | -2.1% to +1.8% |
| SpMV ELLPACK, small | 1.465× | 1.568× | 1.484× to 1.661× | -6.6% | -11.6% to -1.1% |
| SpMV ELLPACK, large | 1.479× | 1.455× | 1.422× to 1.519× | +1.7% | -4.8% to +10.0% |
| Backprop, small | 1.434× | 1.432× | 1.429× to 1.440× | +0.1% | -0.4% to +0.7% |
| MD Grid, stock | 1.571× | 1.429× | 1.378× to 1.590× | +9.9% | -6.8% to +16.4% |
| Backprop, stock | 1.427× | 1.427× | 1.424× to 1.432× | 0.0% | -0.3% to +0.2% |
| Backprop, large | 1.420× | 1.420× | 1.418× to 1.422× | 0.0% | -0.2% to +0.3% |
| Radix Sort, large | 1.402× | 1.406× | 1.395× to 1.415× | -0.3% | -1.3% to +0.9% |
| MD KNN, small | 1.392× | 1.385× | 1.336× to 1.473× | +0.5% | -5.9% to +3.4% |
| MD Grid, large | 1.486× | 1.335× | 1.310× to 1.520× | +11.3% | -8.0% to +15.2% |
| Stencil 3D, large | 1.302× | 1.311× | 1.290× to 1.332× | -0.7% | -2.3% to +0.9% |
| Radix Sort, stock | 1.302× | 1.310× | 1.302× to 1.321× | -0.6% | -1.6% to +0.4% |
| Stencil 3D, small | 1.135× | 1.162× | 1.118× to 1.263× | -2.3% | -9.4% to +3.4% |
| MD KNN, stock | 1.143× | 1.152× | 1.126× to 1.184× | -0.7% | -3.4% to +2.0% |
| Merge Sort, small | 1.098× | 1.068× | 1.048× to 1.089× | +2.8% | +0.6% to +6.5% |
| MD KNN, large | 1.035× | 1.031× | 1.014× to 1.042× | +0.4% | -1.0% to +3.3% |
| Needleman–Wunsch, stock | 0.880× | 0.884× ✓ | 0.871× to 0.893× | -0.4% | -1.9% to +1.1% |
| Merge Sort, stock | 0.814× | 0.804× ✓ | 0.796× to 0.815× | +1.2% | -0.9% to +2.7% |
| Merge Sort, large | 0.768× | 0.771× ✓ | 0.770× to 0.773× | -0.5% | -0.8% to +0.1% |
| Needleman–Wunsch, large | 0.724× | 0.723× ✓ | 0.715× to 0.729× | +0.2% | -0.5% to +0.9% |
| Stencil 3D, stock | 0.685× | 0.693× ✓ | 0.676× to 0.709× | -1.2% | -3.4% to +2.2% |

## Frozen holdout, complete call

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 11.646× | 11.339× | 10.506× to 12.292× | +2.7% | -1.3% to +7.2% |
| FFT | 9.271× | 9.357× | 9.161× to 9.479× | -0.9% | -2.6% to +0.3% |
| Viterbi | 8.495× | 8.491× | 8.288× to 8.670× | 0.0% | -0.3% to +0.3% |
| FFT Transpose | 6.812× | 6.832× | 6.705× to 7.004× | -0.3% | -2.1% to +1.7% |
| BFS Queue | 3.671× | 3.704× | 3.599× to 3.813× | -0.9% | -3.9% to +3.5% |
| BFS Bulk | 3.057× | 3.026× | 2.979× to 3.121× | +1.0% | -2.4% to +4.2% |
| GEMM Blocked | 2.948× | 2.937× | 2.898× to 2.969× | +0.4% | -1.7% to +1.4% |
| KMP | 2.224× | 2.221× | 1.565× to 2.284× | +0.1% | -0.3% to +1.4% |
| GEMM Cubic | 0.274× | 0.273× ✓ | 0.269× to 0.276× | +0.1% | -0.8% to +1.7% |

## Frozen holdout, compiled entry

| Benchmark | Previous Mech/C | Current Mech/C | Current 95% interval | Speedup | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| AES | 15.333× | 14.889× | 14.612× to 16.841× | +3.0% | +0.7% to +6.4% |
| FFT | 9.460× | 9.380× | 9.070× to 9.507× | +0.8% | -0.3% to +2.1% |
| Viterbi | 8.656× | 8.666× | 8.367× to 8.729× | -0.1% | -0.4% to +0.2% |
| FFT Transpose | 6.751× | 6.774× | 6.658× to 6.901× | -0.3% | -2.4% to +0.6% |
| BFS Queue | 3.625× | 3.596× | 3.493× to 3.708× | +0.8% | -1.3% to +4.6% |
| GEMM Blocked | 2.791× | 2.798× | 2.762× to 2.815× | -0.2% | -0.8% to +0.9% |
| BFS Bulk | 2.699× | 2.729× | 2.675× to 2.840× | -1.1% | -4.9% to +1.3% |
| KMP | 2.285× | 2.284× | 2.213× to 2.319× | 0.0% | -3.6% to +1.7% |
| GEMM Cubic | 0.266× | 0.266× ✓ | 0.262× to 0.271× | -0.3% | -2.1% to +1.5% |
