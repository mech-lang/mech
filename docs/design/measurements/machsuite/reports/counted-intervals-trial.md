# MachSuite optimization experiment 4026d8a991

The compiler moved grid table bounds and maximum stream offsets to entry, checking each count once against the remaining initialized span. Interval safety branches dropped from 3,582 to 1,289 on small, 11,892 to 4,220 on stock and 45,933 to 16,112 on large. The stock entry moved from 1.656× to 1.618× C (+2.4%, −2.2% to +10.7%), while small entry moved from 2.008× to 2.242× (−10.4%, −23.6% to −2.8%). No changed comparison had a supported gain. Keep the sparse row optimization as parent. All 550 focused tests, 66,560 direct checks across both operand orders, 162 linked replay checks and 30 program comparisons in original and decoded form passed. Small and stock frames grew by 16 bytes with unchanged arithmetic loop lengths. The companion archive retains both sets of direct outcomes. The holdout was not used.

Compared 840011beba and 4026d8a991 against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.267× → 1.269× (-0.2%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 1.992× → 2.339× | -14.9% | -22.7% to +5.3% | 1.931× to 2.396× |
| Stencil 2D, stock | 2.220× → 2.208× | +0.6% | -1.7% to +4.3% | 2.096× to 2.290× |
| SpMV CRS, stock | 2.138× → 1.917× | +11.5% | -11.0% to +33.6% | 1.471× to 2.197× |
| SpMV ELLPACK, stock | 1.467× → 1.631× | -10.0% | -15.5% to +1.5% | 1.415× to 1.710× |
| MD Grid, stock | 1.630× → 1.626× | +0.2% | -3.6% to +2.1% | 1.614× to 1.655× |
| SpMV CRS, small | 1.694× → 1.625× | +4.3% | -9.5% to +19.6% | 1.416× to 1.800× |
| Needleman–Wunsch, small | 1.643× → 1.561× | +5.2% | -1.7% to +14.1% | 1.480× to 1.642× |
| MD KNN, small | 1.588× → 1.541× | +3.1% | -3.2% to +6.8% | 1.467× to 1.634× |
| MD Grid, large | 1.508× → 1.510× | -0.2% | -8.8% to +3.1% | 1.460× to 1.526× |
| SpMV ELLPACK, small | 1.540× → 1.500× | +2.7% | -5.1% to +14.4% | 1.308× to 1.631× |
| Radix Sort, small | 1.511× → 1.483× | +1.9% | -1.5% to +6.2% | 1.432× to 1.528× |
| Backprop, small | 1.451× → 1.452× | -0.1% | -0.6% to +0.5% | 1.442× to 1.457× |
| Backprop, stock | 1.421× → 1.421× | 0.0% | -0.2% to +0.2% | 1.418× to 1.422× |
| Backprop, large | 1.411× → 1.411× | 0.0% | -0.2% to +0.2% | 1.409× to 1.413× |
| SpMV ELLPACK, large | 1.315× → 1.358× | -3.1% | -16.2% to +11.8% | 1.204× to 1.468× |
| Stencil 2D, large | 1.329× → 1.337× | -0.6% | -3.4% to +3.3% | 1.302× to 1.366× |
| Radix Sort, large | 1.324× → 1.328× | -0.3% | -1.7% to +0.6% | 1.319× to 1.340× |
| Stencil 3D, large | 1.295× → 1.309× | -1.1% | -3.0% to +1.7% | 1.276× to 1.352× |
| Stencil 2D, small | 1.096× → 1.192× | -8.0% | -13.3% to -2.5% | 1.106× to 1.289× |
| Merge Sort, small | 1.204× → 1.189× | +1.2% | -4.2% to +5.1% | 1.153× to 1.233× |
| Radix Sort, stock | 1.200× → 1.189× | +0.9% | -1.3% to +2.2% | 1.170× to 1.200× |
| SpMV CRS, large | 1.181× → 1.107× | +6.7% | -23.8% to +33.6% | 1.018× to 1.537× |
| MD KNN, stock | 1.071× → 1.047× | +2.3% | -5.1% to +6.4% | 1.007× to 1.127× |
| MD KNN, large | 0.951× → 0.956× ✓ | -0.5% | -2.9% to +2.0% | 0.928× to 0.975× |
| Stencil 3D, small | 0.827× → 0.856× ✓ | -3.4% | -10.9% to +3.6% | 0.800× to 0.900× |
| Merge Sort, stock | 0.828× → 0.832× ✓ | -0.5% | -2.2% to +1.6% | 0.817× to 0.847× |
| Needleman–Wunsch, stock | 0.793× → 0.796× ✓ | -0.3% | -2.3% to +1.9% | 0.780× to 0.810× |
| Merge Sort, large | 0.778× → 0.781× ✓ | -0.3% | -1.0% to +0.2% | 0.776× to 0.786× |
| Stencil 3D, stock | 0.717× → 0.710× ✓ | +1.1% | -2.0% to +4.0% | 0.693× to 0.735× |
| Needleman–Wunsch, large | 0.688× → 0.688× ✓ | 0.0% | -0.9% to +0.5% | 0.679× to 0.696× |

## Compiled entry

Optimization geometric mean 1.335× → 1.342× (-0.5%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.614× → 2.663× | -1.8% | -6.8% to +3.2% | 2.516× to 2.800× |
| MD Grid, small | 2.008× → 2.242× | -10.4% | -23.6% to -2.8% | 2.068× to 2.292× |
| Stencil 2D, small | 2.423× → 2.048× | +18.3% | +8.0% to +30.8% | 1.733× to 2.223× |
| SpMV ELLPACK, stock | 1.843× → 1.922× | -4.1% | -7.4% to +3.1% | 1.769× to 2.021× |
| Needleman–Wunsch, small | 1.789× → 1.813× | -1.3% | -3.8% to +1.2% | 1.765× to 1.854× |
| SpMV CRS, small | 1.552× → 1.672× | -7.2% | -19.3% to +5.7% | 1.508× to 1.963× |
| Stencil 2D, large | 1.599× → 1.637× | -2.3% | -4.6% to +1.1% | 1.584× to 1.675× |
| MD Grid, stock | 1.656× → 1.618× | +2.4% | -2.2% to +10.7% | 1.498× to 1.648× |
| SpMV CRS, large | 1.579× → 1.585× | -0.4% | -21.8% to +34.4% | 1.338× to 1.921× |
| SpMV ELLPACK, small | 1.394× → 1.525× | -8.6% | -20.8% to +0.1% | 1.377× to 1.794× |
| MD Grid, large | 1.510× → 1.503× | +0.4% | -2.1% to +2.2% | 1.482× to 1.518× |
| Radix Sort, small | 1.474× → 1.469× | +0.3% | -3.1% to +3.5% | 1.437× to 1.513× |
| SpMV ELLPACK, large | 1.535× → 1.459× | +5.2% | -2.4% to +25.4% | 1.371× to 1.612× |
| Backprop, small | 1.455× → 1.449× | +0.4% | 0.0% to +1.4% | 1.433× to 1.454× |
| Backprop, stock | 1.419× → 1.419× | 0.0% | -0.3% to +0.3% | 1.414× to 1.424× |
| Backprop, large | 1.411× → 1.411× | 0.0% | -0.2% to +0.2% | 1.409× to 1.413× |
| SpMV CRS, stock | 1.222× → 1.407× | -13.2% | -25.0% to +13.1% | 1.200× to 1.620× |
| Stencil 3D, large | 1.358× → 1.334× | +1.8% | -2.2% to +6.4% | 1.283× to 1.353× |
| Radix Sort, large | 1.316× → 1.318× | -0.1% | -1.4% to +0.9% | 1.305× to 1.337× |
| MD KNN, small | 1.401× → 1.307× | +7.3% | -2.2% to +11.3% | 1.254× to 1.401× |
| Radix Sort, stock | 1.250× → 1.225× | +2.1% | -0.5% to +3.9% | 1.201× to 1.257× |
| Stencil 3D, small | 1.225× → 1.187× | +3.1% | -7.0% to +10.7% | 1.122× to 1.250× |
| Merge Sort, small | 1.082× → 1.111× | -2.6% | -6.0% to +3.6% | 1.047× to 1.152× |
| MD KNN, stock | 1.047× → 1.072× | -2.3% | -4.8% to +0.5% | 1.008× to 1.104× |
| MD KNN, large | 0.914× → 0.917× ✓ | -0.3% | -2.1% to +1.3% | 0.906× to 0.928× |
| Needleman–Wunsch, stock | 0.900× → 0.895× ✓ | +0.5% | -1.2% to +1.8% | 0.884× to 0.909× |
| Merge Sort, stock | 0.833× → 0.832× ✓ | +0.2% | -1.9% to +1.8% | 0.819× to 0.848× |
| Needleman–Wunsch, large | 0.801× → 0.800× ✓ | +0.2% | -1.0% to +1.6% | 0.792× to 0.809× |
| Merge Sort, large | 0.777× → 0.771× ✓ | +0.7% | -0.2% to +1.4% | 0.764× to 0.776× |
| Stencil 3D, stock | 0.685× → 0.679× ✓ | +1.0% | -1.4% to +4.1% | 0.663× to 0.690× |
