# MachSuite optimization experiment 4266d637f7

Splitting each independent signed product sum shortens the dependence chain from nine instructions to six. It adds two instructions for eight results, with the same twelve packed loads and zero loop spills. Complete calls across all three changed cases moved from 1.463× to 1.418× (+3.2%) and compiled entry from 2.191× to 2.154× (+1.7%). Small complete reached 0.982× with a 95% interval of 0.909× to 1.118×. All six speedup intervals include zero, so the result is inconclusive. No loss elsewhere vetoed this experiment. Preserve the trial for work on the packing path. All 386 focused tests, 4,608 independent comparisons and 972 linked replay cases passed.

Compared 41b8dd4756 and 4266d637f7 against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.270× → 1.264× (+0.5%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.124× → 2.131× | -0.3% | -3.9% to +3.9% | 1.978× to 2.248× |
| MD Grid, small | 1.880× → 1.861× | +1.1% | -7.6% to +7.6% | 1.794× to 2.042× |
| SpMV CRS, stock | 1.624× → 1.696× | -4.2% | -9.4% to +7.5% | 1.627× to 1.815× |
| MD KNN, small | 1.746× → 1.674× | +4.3% | -4.5% to +7.9% | 1.614× to 1.818× |
| Radix Sort, small | 1.604× → 1.609× | -0.3% | -2.5% to +2.4% | 1.569× to 1.644× |
| SpMV ELLPACK, small | 1.486× → 1.572× | -5.5% | -10.9% to 0.0% | 1.486× to 1.676× |
| SpMV CRS, small | 1.457× → 1.514× | -3.8% | -10.7% to +2.0% | 1.417× to 1.676× |
| MD Grid, large | 1.453× → 1.503× | -3.4% | -12.5% to +9.9% | 1.353× to 1.547× |
| SpMV ELLPACK, stock | 1.487× → 1.496× | -0.6% | -5.9% to +12.1% | 1.435× to 1.607× |
| MD Grid, stock | 1.565× → 1.491× | +4.9% | -6.2% to +12.5% | 1.450× to 1.593× |
| Backprop, large | 1.481× → 1.480× | +0.1% | -0.1% to +0.3% | 1.478× to 1.482× |
| Backprop, small | 1.448× → 1.455× | -0.4% | -1.4% to +1.1% | 1.435× to 1.459× |
| Backprop, stock | 1.423× → 1.426× | -0.2% | -0.4% to +0.2% | 1.423× to 1.429× |
| Needleman–Wunsch, small | 1.392× → 1.395× | -0.2% | -2.3% to +3.4% | 1.363× to 1.424× |
| Radix Sort, large | 1.395× → 1.390× | +0.3% | -0.5% to +1.1% | 1.380× to 1.401× |
| Stencil 2D, large | 1.383× → 1.363× | +1.5% | -1.0% to +4.0% | 1.342× to 1.404× |
| SpMV CRS, large | 1.512× → 1.345× | +12.5% | -21.1% to +33.1% | 1.213× to 1.673× |
| Stencil 3D, large | 1.328× → 1.320× | +0.6% | -5.5% to +2.7% | 1.293× to 1.401× |
| SpMV ELLPACK, large | 1.307× → 1.312× | -0.4% | -8.6% to +11.0% | 1.204× to 1.387× |
| Radix Sort, stock | 1.271× → 1.264× | +0.6% | -0.7% to +2.1% | 1.243× to 1.280× |
| Merge Sort, small | 1.173× → 1.181× | -0.7% | -3.7% to +2.6% | 1.137× to 1.202× |
| MD KNN, stock | 1.136× → 1.128× | +0.6% | -1.5% to +3.7% | 1.099× to 1.165× |
| MD KNN, large | 1.128× → 1.113× | +1.3% | -1.1% to +2.7% | 1.101× to 1.123× |
| Stencil 2D, small | 1.066× → 0.982× | +8.6% | -0.8% to +17.3% | 0.909× to 1.118× |
| Stencil 3D, small | 0.849× → 0.856× ✓ | -0.9% | -7.0% to +7.1% | 0.812× to 0.884× |
| Merge Sort, stock | 0.836× → 0.848× ✓ | -1.4% | -3.0% to +0.2% | 0.829× to 0.856× |
| Needleman–Wunsch, stock | 0.790× → 0.793× ✓ | -0.4% | -1.8% to +1.6% | 0.783× to 0.809× |
| Merge Sort, large | 0.778× → 0.776× ✓ | +0.3% | -0.4% to +0.8% | 0.772× to 0.779× |
| Stencil 3D, stock | 0.741× → 0.725× ✓ | +2.2% | -2.2% to +5.2% | 0.712× to 0.740× |
| Needleman–Wunsch, large | 0.699× → 0.698× ✓ | 0.0% | -1.6% to +1.3% | 0.687× to 0.704× |

## Compiled entry

Optimization geometric mean 1.357× → 1.355× (+0.1%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.608× → 2.567× | +1.6% | -0.7% to +3.6% | 2.509× to 2.635× |
| Stencil 2D, small | 2.473× → 2.389× | +3.5% | -2.2% to +10.7% | 2.212× to 2.648× |
| MD Grid, small | 2.084× → 1.947× | +7.1% | -4.7% to +13.4% | 1.878× to 2.135× |
| SpMV ELLPACK, stock | 1.919× → 1.879× | +2.2% | -4.3% to +6.8% | 1.722× to 1.989× |
| SpMV CRS, stock | 1.399× → 1.799× | -22.2% | -27.2% to -7.8% | 1.505× to 1.880× |
| Needleman–Wunsch, small | 1.835× → 1.791× | +2.5% | -1.7% to +9.2% | 1.746× to 1.834× |
| SpMV CRS, large | 1.664× → 1.764× | -5.7% | -20.3% to +5.7% | 1.581× to 2.072× |
| Stencil 2D, large | 1.632× → 1.630× | +0.1% | -1.2% to +1.7% | 1.597× to 1.673× |
| Radix Sort, small | 1.625× → 1.581× | +2.8% | -1.7% to +5.5% | 1.541× to 1.633× |
| SpMV CRS, small | 1.518× → 1.571× | -3.4% | -10.4% to +6.8% | 1.449× to 1.685× |
| SpMV ELLPACK, small | 1.517× → 1.552× | -2.2% | -8.7% to +3.4% | 1.434× to 1.731× |
| MD KNN, small | 1.512× → 1.466× | +3.1% | -0.5% to +5.7% | 1.439× to 1.508× |
| Backprop, small | 1.429× → 1.432× | -0.2% | -1.4% to +0.1% | 1.428× to 1.450× |
| Backprop, stock | 1.426× → 1.425× | +0.1% | -0.3% to +0.3% | 1.424× to 1.430× |
| Backprop, large | 1.421× → 1.420× | +0.1% | -0.2% to +0.2% | 1.418× to 1.423× |
| SpMV ELLPACK, large | 1.470× → 1.404× | +4.7% | -1.2% to +9.3% | 1.355× to 1.478× |
| MD Grid, stock | 1.397× → 1.391× | +0.4% | -5.5% to +7.8% | 1.366× to 1.499× |
| Radix Sort, large | 1.385× → 1.388× | -0.2% | -1.2% to +0.5% | 1.379× to 1.398× |
| MD Grid, large | 1.430× → 1.336× | +7.0% | -6.0% to +13.7% | 1.320× to 1.433× |
| Radix Sort, stock | 1.296× → 1.306× | -0.8% | -1.7% to +0.4% | 1.288× to 1.321× |
| Stencil 3D, large | 1.293× → 1.299× | -0.5% | -2.0% to +1.0% | 1.279× to 1.312× |
| MD KNN, stock | 1.258× → 1.221× | +3.1% | -0.2% to +5.9% | 1.191× to 1.249× |
| Stencil 3D, small | 1.120× → 1.120× | 0.0% | -6.7% to +10.9% | 1.026× to 1.200× |
| Merge Sort, small | 1.096× → 1.084× | +1.1% | -3.3% to +4.8% | 1.063× to 1.132× |
| MD KNN, large | 1.085× → 1.083× | +0.2% | -1.7% to +2.5% | 1.066× to 1.097× |
| Needleman–Wunsch, stock | 0.892× → 0.879× ✓ | +1.4% | -1.0% to +2.6% | 0.874× to 0.906× |
| Merge Sort, stock | 0.803× → 0.803× ✓ | 0.0% | -2.2% to +1.8% | 0.794× to 0.819× |
| Merge Sort, large | 0.772× → 0.771× ✓ | +0.1% | -0.2% to +0.7% | 0.767× to 0.773× |
| Needleman–Wunsch, large | 0.730× → 0.727× ✓ | +0.4% | -0.4% to +1.6% | 0.720× to 0.737× |
| Stencil 3D, stock | 0.695× → 0.681× ✓ | +2.0% | +0.2% to +4.5% | 0.667× to 0.690× |
