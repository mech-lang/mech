# MachSuite optimization experiment 511da9eb27

Ordered SIMD accumulation removed two instructions per completed pair in MD Grid, with no additional stack accesses inside either loop. Small, stock and large executed 1,584, 6,481 and 23,940 such pairs. The source grids, arithmetic order and result words were unchanged. The scalar remainder still requires unpacking and repacking totals. That path is more common for the smaller workload. Stock and large complete calls improved by 5.4% and 3.2% at the median, but all four stock and large confidence intervals include no change. Small complete calls slowed by 11.1% with a paired 95% interval entirely below zero. The 27 other optimization executables were identical. Archive this version for further work on the scalar transitions and repeated per-span broadcasts. No changed executable showed a supported gain. All 549 focused tests, 54,720 independent comparisons and 162 original and decoded recovery comparisons passed.

Compared 54ac4bcea9 and 511da9eb27 against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.228× → 1.238× (-0.8%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 1.834× → 2.064× | -11.1% | -14.9% to -6.5% | 1.953× to 2.172× |
| Stencil 2D, stock | 1.950× → 1.950× | 0.0% | -3.2% to +3.0% | 1.744× to 2.033× |
| SpMV CRS, stock | 1.789× → 1.935× | -7.6% | -16.7% to +6.5% | 1.715× to 2.204× |
| SpMV CRS, small | 1.710× → 1.694× | +1.0% | -8.7% to +8.9% | 1.517× to 1.839× |
| SpMV ELLPACK, small | 1.486× → 1.571× | -5.4% | -10.3% to +3.0% | 1.436× to 1.692× |
| MD KNN, small | 1.543× → 1.558× | -0.9% | -4.1% to +2.9% | 1.497× to 1.608× |
| Radix Sort, small | 1.525× → 1.537× | -0.8% | -2.2% to +0.8% | 1.510× to 1.561× |
| Needleman–Wunsch, small | 1.502× → 1.528× | -1.7% | -7.4% to +5.6% | 1.454× to 1.591× |
| SpMV ELLPACK, stock | 1.509× → 1.491× | +1.2% | -5.0% to +6.7% | 1.381× to 1.600× |
| Backprop, small | 1.447× → 1.438× | +0.6% | -0.3% to +1.4% | 1.431× to 1.443× |
| Backprop, stock | 1.418× → 1.419× | -0.1% | -0.3% to +0.2% | 1.415× to 1.421× |
| Backprop, large | 1.409× → 1.408× | +0.1% | -0.1% to +0.3% | 1.406× to 1.410× |
| MD Grid, stock | 1.479× → 1.404× | +5.4% | -5.5% to +13.5% | 1.367× to 1.557× |
| MD Grid, large | 1.443× → 1.398× | +3.2% | -6.8% to +16.0% | 1.298× to 1.488× |
| Radix Sort, large | 1.379× → 1.381× | -0.1% | -1.7% to +1.3% | 1.363× to 1.394× |
| Stencil 3D, large | 1.328× → 1.325× | +0.2% | -1.8% to +2.1% | 1.303× to 1.342× |
| Stencil 2D, large | 1.284× → 1.298× | -1.1% | -2.9% to +0.9% | 1.271× to 1.317× |
| Radix Sort, stock | 1.258× → 1.258× | 0.0% | -1.4% to +1.1% | 1.246× to 1.280× |
| SpMV ELLPACK, large | 1.248× → 1.247× | 0.0% | -6.2% to +7.5% | 1.185× to 1.337× |
| Merge Sort, small | 1.155× → 1.128× | +2.4% | -1.3% to +4.8% | 1.110× to 1.152× |
| SpMV CRS, large | 1.069× → 1.093× | -2.2% | -8.8% to +3.7% | 1.044× to 1.167× |
| MD KNN, stock | 1.031× → 1.040× | -0.9% | -3.9% to +2.8% | 1.014× to 1.067× |
| Stencil 2D, small | 0.955× → 0.955× | 0.0% | -4.6% to +8.7% | 0.919× to 1.039× |
| MD KNN, large | 0.909× → 0.918× ✓ | -1.1% | -3.3% to +1.5% | 0.903× to 0.938× |
| Stencil 3D, small | 0.846× → 0.890× ✓ | -4.9% | -11.7% to +4.1% | 0.855× to 0.916× |
| Merge Sort, stock | 0.827× → 0.824× ✓ | +0.3% | -1.3% to +2.6% | 0.805× to 0.837× |
| Needleman–Wunsch, stock | 0.784× → 0.786× ✓ | -0.2% | -1.4% to +1.8% | 0.771× to 0.793× |
| Merge Sort, large | 0.775× → 0.775× ✓ | 0.0% | -0.4% to +0.4% | 0.773× to 0.778× |
| Stencil 3D, stock | 0.736× → 0.728× ✓ | +1.1% | -2.8% to +4.9% | 0.711× to 0.747× |
| Needleman–Wunsch, large | 0.696× → 0.696× ✓ | -0.1% | -0.7% to +1.1% | 0.686× to 0.703× |

## Compiled entry

Optimization geometric mean 1.322× → 1.325× (-0.2%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.383× → 2.383× | 0.0% | -3.4% to +5.4% | 2.295× to 2.457× |
| Stencil 2D, small | 2.111× → 2.194× | -3.8% | -12.1% to +6.5% | 2.055× to 2.439× |
| SpMV ELLPACK, stock | 1.919× → 1.928× | -0.5% | -4.2% to +7.5% | 1.770× to 2.000× |
| MD Grid, small | 1.799× → 1.902× | -5.4% | -11.2% to +1.3% | 1.849× to 1.994× |
| SpMV CRS, stock | 1.775× → 1.804× | -1.6% | -10.0% to +5.7% | 1.693× to 1.980× |
| Needleman–Wunsch, small | 1.723× → 1.698× | +1.4% | -1.5% to +3.6% | 1.670× to 1.725× |
| SpMV CRS, large | 1.557× → 1.613× | -3.5% | -19.6% to +2.3% | 1.528× to 1.951× |
| SpMV CRS, small | 1.500× → 1.592× | -5.8% | -11.4% to +1.3% | 1.500× to 1.674× |
| Radix Sort, small | 1.522× → 1.529× | -0.4% | -2.8% to +1.9% | 1.505× to 1.567× |
| SpMV ELLPACK, small | 1.562× → 1.510× | +3.5% | -5.4% to +11.9% | 1.400× to 1.660× |
| Stencil 2D, large | 1.500× → 1.487× | +0.9% | -0.3% to +3.0% | 1.458× to 1.506× |
| MD Grid, stock | 1.536× → 1.465× | +4.8% | -6.6% to +17.5% | 1.357× to 1.555× |
| Backprop, small | 1.435× → 1.436× | 0.0% | -0.9% to +0.3% | 1.432× to 1.447× |
| SpMV ELLPACK, large | 1.426× → 1.426× | 0.0% | -5.9% to +4.2% | 1.333× to 1.515× |
| Backprop, stock | 1.414× → 1.412× | +0.2% | -0.2% to +0.4% | 1.410× to 1.416× |
| MD Grid, large | 1.495× → 1.407× | +6.3% | -3.7% to +16.2% | 1.290× to 1.474× |
| Backprop, large | 1.406× → 1.404× | +0.1% | 0.0% to +0.3% | 1.403× to 1.405× |
| Radix Sort, large | 1.369× → 1.364× | +0.3% | -0.2% to +1.8% | 1.354× to 1.373× |
| MD KNN, small | 1.298× → 1.321× | -1.7% | -8.5% to +1.8% | 1.266× to 1.413× |
| Radix Sort, stock | 1.299× → 1.303× | -0.3% | -1.0% to +0.4% | 1.294× to 1.314× |
| Stencil 3D, large | 1.302× → 1.296× | +0.5% | -1.1% to +1.4% | 1.283× to 1.316× |
| Stencil 3D, small | 1.169× → 1.130× | +3.4% | -5.8% to +9.5% | 1.077× to 1.189× |
| Merge Sort, small | 1.074× → 1.065× | +0.8% | -1.6% to +3.9% | 1.050× to 1.084× |
| MD KNN, stock | 1.049× → 1.060× | -1.1% | -4.7% to +2.5% | 1.023× to 1.103× |
| MD KNN, large | 0.889× → 0.896× ✓ | -0.8% | -2.6% to +0.9% | 0.881× to 0.908× |
| Needleman–Wunsch, stock | 0.880× → 0.890× ✓ | -1.1% | -2.2% to +0.2% | 0.879× to 0.901× |
| Merge Sort, stock | 0.807× → 0.807× ✓ | 0.0% | -1.2% to +1.3% | 0.796× to 0.818× |
| Needleman–Wunsch, large | 0.796× → 0.797× ✓ | -0.1% | -0.8% to +0.6% | 0.791× to 0.802× |
| Merge Sort, large | 0.767× → 0.768× ✓ | -0.1% | -0.6% to +0.3% | 0.765× to 0.771× |
| Stencil 3D, stock | 0.695× → 0.695× ✓ | 0.0% | -2.6% to +3.0% | 0.673× to 0.709× |
