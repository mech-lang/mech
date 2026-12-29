# MachSuite optimization experiment 68801b8e6e

All four complete-call point estimates improved, by 2.5% together. None of the eight individual speedup intervals excluded zero in the positive direction. Small Stencil 3D entry regressed by 13.0% with a 95% interval from −21.3% to −6.5%. The combined entry result on changed cases was −3.5%. The intended address calculation was removed in every changed loop, with no extra stack accesses. The supported 3D losses from the preceding iteration remain unresolved, so try independent storage for separated bands that would otherwise require heap scratch. 381 focused tests, 4,608 generated cases and 964 linked comparisons passed.

Compared 6802f5311e and 68801b8e6e against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.299× → 1.294× (+0.4%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.196× → 2.158× | +1.8% | -1.2% to +4.8% | 2.055× to 2.239× |
| MD Grid, small | 2.175× → 2.061× | +5.5% | +1.2% to +12.5% | 2.011× to 2.100× |
| MD Grid, stock | 1.684× → 1.700× | -1.0% | -7.2% to +2.3% | 1.656× to 1.807× |
| Backprop, small | 1.651× → 1.655× | -0.3% | -1.5% to +1.1% | 1.650× to 1.676× |
| MD KNN, small | 1.681× → 1.645× | +2.2% | -2.1% to +6.2% | 1.591× to 1.702× |
| Backprop, stock | 1.640× → 1.641× | -0.1% | -0.3% to +0.2% | 1.639× to 1.645× |
| SpMV CRS, stock | 1.688× → 1.641× | +2.9% | -6.8% to +11.4% | 1.331× to 1.798× |
| Backprop, large | 1.635× → 1.636× | -0.1% | -0.3% to +0.1% | 1.633× to 1.640× |
| MD Grid, large | 1.570× → 1.631× | -3.7% | -7.8% to +8.5% | 1.538× to 1.684× |
| Radix Sort, small | 1.598× → 1.605× | -0.4% | -2.5% to +2.0% | 1.578× to 1.638× |
| SpMV CRS, small | 1.530× → 1.561× | -2.0% | -9.0% to +4.9% | 1.453× to 1.673× |
| SpMV ELLPACK, small | 1.472× → 1.556× | -5.4% | -12.1% to +0.9% | 1.487× to 1.657× |
| SpMV ELLPACK, stock | 1.505× → 1.513× | -0.5% | -9.5% to +6.9% | 1.431× to 1.655× |
| Radix Sort, large | 1.393× → 1.393× | 0.0% | -0.8% to +0.9% | 1.377× to 1.409× |
| Needleman–Wunsch, small | 1.366× → 1.387× | -1.5% | -3.3% to +1.4% | 1.367× to 1.419× |
| Stencil 2D, large | 1.379× → 1.375× | +0.3% | -2.5% to +2.2% | 1.351× to 1.409× |
| Stencil 3D, large | 1.395× → 1.368× | +2.0% | -0.5% to +3.1% | 1.351× to 1.401× |
| Radix Sort, stock | 1.298× → 1.307× | -0.7% | -1.7% to +0.1% | 1.290× to 1.317× |
| SpMV CRS, large | 1.258× → 1.205× | +4.5% | -4.9% to +31.7% | 1.131× to 1.317× |
| SpMV ELLPACK, large | 1.267× → 1.198× | +5.8% | -5.4% to +10.9% | 1.156× to 1.342× |
| Merge Sort, small | 1.152× → 1.170× | -1.5% | -3.7% to +2.1% | 1.131× to 1.192× |
| MD KNN, stock | 1.116× → 1.123× | -0.6% | -2.1% to +1.9% | 1.098× to 1.139× |
| MD KNN, large | 1.119× → 1.118× | +0.1% | -1.6% to +2.5% | 1.098× to 1.138× |
| Stencil 2D, small | 1.077× → 1.077× | 0.0% | -6.9% to +7.2% | 1.010× to 1.137× |
| Merge Sort, stock | 0.828× → 0.837× ✓ | -1.0% | -2.3% to +0.6% | 0.825× to 0.846× |
| Stencil 3D, small | 0.873× → 0.836× ✓ | +4.4% | -5.2% to +10.9% | 0.797× to 0.897× |
| Stencil 3D, stock | 0.819× → 0.803× ✓ | +2.0% | -0.2% to +3.8% | 0.793× to 0.819× |
| Needleman–Wunsch, stock | 0.796× → 0.797× ✓ | -0.2% | -1.3% to +2.2% | 0.788× to 0.807× |
| Merge Sort, large | 0.776× → 0.775× ✓ | +0.2% | -0.5% to +0.6% | 0.773× to 0.779× |
| Needleman–Wunsch, large | 0.701× → 0.700× ✓ | +0.1% | -0.6% to +0.8% | 0.692× to 0.707× |

## Compiled entry

Optimization geometric mean 1.388× → 1.394× (-0.4%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.566× → 2.583× | -0.7% | -3.2% to +3.6% | 2.516× to 2.638× |
| Stencil 2D, small | 2.473× → 2.361× | +4.7% | -4.4% to +14.6% | 2.095× to 2.624× |
| MD Grid, small | 1.994× → 2.003× | -0.4% | -6.8% to +3.8% | 1.948× to 2.122× |
| Needleman–Wunsch, small | 1.761× → 1.789× | -1.6% | -6.3% to +2.1% | 1.727× to 1.886× |
| SpMV ELLPACK, stock | 1.781× → 1.723× | +3.3% | -2.2% to +12.2% | 1.574× to 1.842× |
| MD Grid, stock | 1.620× → 1.704× | -5.0% | -12.3% to 0.0% | 1.617× to 1.846× |
| Backprop, small | 1.651× → 1.651× | 0.0% | -1.2% to +1.2% | 1.647× to 1.670× |
| MD Grid, large | 1.609× → 1.649× | -2.4% | -7.5% to +8.1% | 1.525× to 1.667× |
| Backprop, stock | 1.643× → 1.642× | +0.1% | -0.2% to +0.4% | 1.639× to 1.646× |
| Backprop, large | 1.635× → 1.635× | 0.0% | -0.2% to +0.2% | 1.633× to 1.638× |
| Stencil 2D, large | 1.609× → 1.625× | -0.9% | -3.1% to +0.9% | 1.596× to 1.667× |
| SpMV CRS, large | 1.593× → 1.614× | -1.3% | -8.6% to +3.1% | 1.541× to 1.730× |
| Radix Sort, small | 1.578× → 1.590× | -0.8% | -2.3% to +0.5% | 1.568× to 1.610× |
| SpMV CRS, small | 1.629× → 1.518× | +7.3% | -1.2% to +15.0% | 1.345× to 1.574× |
| SpMV ELLPACK, small | 1.491× → 1.491× | 0.0% | -6.8% to +10.3% | 1.400× to 1.642× |
| MD KNN, small | 1.447× → 1.485× | -2.5% | -6.6% to +2.1% | 1.424× to 1.545× |
| SpMV ELLPACK, large | 1.471× → 1.436× | +2.4% | -6.2% to +10.7% | 1.370× to 1.566× |
| Radix Sort, large | 1.423× → 1.420× | +0.2% | -0.7% to +0.9% | 1.413× to 1.434× |
| SpMV CRS, stock | 1.373× → 1.402× | -2.1% | -9.3% to +6.2% | 1.333× to 1.520× |
| Stencil 3D, large | 1.401× → 1.388× | +1.0% | -0.2% to +2.0% | 1.373× to 1.402× |
| Stencil 3D, small | 1.175× → 1.351× | -13.0% | -21.3% to -6.5% | 1.256× to 1.459× |
| Radix Sort, stock | 1.340× → 1.340× | 0.0% | -1.2% to +0.9% | 1.329× to 1.355× |
| MD KNN, stock | 1.232× → 1.220× | +0.9% | -1.4% to +3.3% | 1.198× to 1.248× |
| MD KNN, large | 1.094× → 1.097× | -0.3% | -1.7% to +1.9% | 1.083× to 1.109× |
| Merge Sort, small | 1.083× → 1.083× | 0.0% | -2.5% to +3.3% | 1.056× to 1.108× |
| Needleman–Wunsch, stock | 0.884× → 0.884× ✓ | 0.0% | -1.4% to +1.7% | 0.870× to 0.904× |
| Merge Sort, stock | 0.803× → 0.802× ✓ | +0.1% | -1.4% to +2.0% | 0.792× to 0.818× |
| Stencil 3D, stock | 0.776× → 0.781× ✓ | -0.6% | -2.8% to +3.1% | 0.752× to 0.790× |
| Merge Sort, large | 0.769× → 0.769× ✓ | -0.1% | -0.6% to +0.7% | 0.766× to 0.773× |
| Needleman–Wunsch, large | 0.729× → 0.730× ✓ | -0.2% | -1.0% to +0.7% | 0.722× to 0.743× |
