# MachSuite optimization experiment 7b149f283a

AArch64 paired stores reduced the main loop by four instructions per eight outputs or two per four. The strongest observed gain was small Stencil 2D on complete calls at +6.6%, with a paired 95% interval from exactly 0.0% to +18.7%. No changed case had a supported gain. Small Stencil 3D entry lost 9.1% with a paired interval wholly below zero. All 382 tests, 972 linked recovery comparisons and 4,608 direct comparisons passed. Keep the previous stores.

Compared 6545c916b2 and 7b149f283a against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.298× → 1.304× (-0.5%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.116× → 2.166× | -2.3% | -5.3% to +2.1% | 2.030× to 2.287× |
| MD Grid, small | 2.053× → 2.022× | +1.5% | -5.3% to +10.0% | 1.953× to 2.154× |
| MD Grid, stock | 1.687× → 1.740× | -3.0% | -7.9% to +3.4% | 1.666× to 1.828× |
| MD KNN, small | 1.636× → 1.714× | -4.6% | -7.8% to +1.7% | 1.612× to 1.758× |
| SpMV CRS, stock | 1.705× → 1.704× | 0.0% | -7.0% to +9.5% | 1.540× to 1.813× |
| MD Grid, large | 1.670× → 1.662× | +0.4% | -7.4% to +7.9% | 1.547× to 1.687× |
| Backprop, small | 1.657× → 1.653× | +0.2% | -0.5% to +1.0% | 1.650× to 1.664× |
| Backprop, stock | 1.643× → 1.643× | 0.0% | -0.2% to +0.4% | 1.638× to 1.645× |
| SpMV ELLPACK, small | 1.609× → 1.638× | -1.8% | -7.2% to +4.8% | 1.486× to 1.757× |
| Backprop, large | 1.634× → 1.635× | 0.0% | -0.2% to +0.1% | 1.634× to 1.637× |
| Radix Sort, small | 1.613× → 1.626× | -0.8% | -2.3% to +0.9% | 1.605× to 1.646× |
| SpMV CRS, small | 1.561× → 1.607× | -2.8% | -11.0% to +3.8% | 1.537× to 1.774× |
| SpMV ELLPACK, stock | 1.487× → 1.487× | 0.0% | -9.9% to +10.9% | 1.383× to 1.630× |
| Needleman–Wunsch, small | 1.400× → 1.416× | -1.2% | -3.1% to +2.5% | 1.374× to 1.443× |
| Radix Sort, large | 1.402× → 1.404× | -0.1% | -1.3% to +0.7% | 1.395× to 1.417× |
| Stencil 2D, large | 1.401× → 1.399× | +0.1% | -2.8% to +1.6% | 1.367× to 1.422× |
| SpMV ELLPACK, large | 1.267× → 1.332× | -4.8% | -12.9% to +4.6% | 1.230× to 1.435× |
| Stencil 3D, large | 1.290× → 1.311× | -1.6% | -4.6% to +0.6% | 1.290× to 1.347× |
| Radix Sort, stock | 1.279× → 1.280× | -0.1% | -1.2% to +1.1% | 1.266× to 1.297× |
| SpMV CRS, large | 1.263× → 1.277× | -1.1% | -21.2% to +9.6% | 1.193× to 1.609× |
| Merge Sort, small | 1.167× → 1.173× | -0.5% | -4.0% to +1.0% | 1.155× to 1.201× |
| MD KNN, stock | 1.151× → 1.115× | +3.2% | -0.6% to +6.1% | 1.077× to 1.149× |
| MD KNN, large | 1.117× → 1.105× | +1.1% | -1.1% to +3.0% | 1.084× to 1.123× |
| Stencil 2D, small | 1.107× → 1.039× | +6.6% | 0.0% to +18.7% | 0.930× to 1.100× |
| Stencil 3D, small | 0.871× → 0.871× ✓ | 0.0% | -8.9% to +12.0% | 0.801× to 0.954× |
| Merge Sort, stock | 0.833× → 0.832× ✓ | +0.1% | -1.3% to +2.1% | 0.811× to 0.842× |
| Needleman–Wunsch, stock | 0.792× → 0.794× ✓ | -0.3% | -1.5% to +2.6% | 0.781× to 0.804× |
| Merge Sort, large | 0.779× → 0.779× ✓ | 0.0% | -0.6% to +1.0% | 0.772× to 0.781× |
| Stencil 3D, stock | 0.717× → 0.736× ✓ | -2.6% | -4.5% to +1.6% | 0.717× to 0.748× |
| Needleman–Wunsch, large | 0.701× → 0.701× ✓ | 0.0% | -0.7% to +0.6% | 0.696× to 0.712× |

## Compiled entry

Optimization geometric mean 1.386× → 1.395× (-0.7%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.644× → 2.554× | +3.6% | -1.6% to +5.2% | 2.479× to 2.650× |
| Stencil 2D, small | 2.377× → 2.432× | -2.2% | -8.9% to +4.8% | 2.151× to 2.639× |
| MD Grid, small | 2.025× → 2.066× | -2.0% | -10.2% to +3.8% | 1.972× to 2.267× |
| SpMV ELLPACK, stock | 1.822× → 1.832× | -0.6% | -6.1% to +3.8% | 1.722× to 1.980× |
| Needleman–Wunsch, small | 1.764× → 1.804× | -2.2% | -9.7% to +3.3% | 1.707× to 1.974× |
| MD Grid, stock | 1.692× → 1.710× | -1.1% | -7.2% to +5.8% | 1.650× to 1.792× |
| SpMV ELLPACK, small | 1.592× → 1.704× | -6.5% | -12.5% to +3.4% | 1.537× to 1.796× |
| Backprop, small | 1.649× → 1.653× | -0.2% | -1.2% to +0.4% | 1.647× to 1.669× |
| Backprop, stock | 1.644× → 1.645× | -0.1% | -0.2% to +0.1% | 1.641× to 1.648× |
| Stencil 2D, large | 1.615× → 1.643× | -1.7% | -3.0% to +0.7% | 1.605× to 1.682× |
| Backprop, large | 1.635× → 1.636× | -0.1% | -0.3% to +0.2% | 1.633× to 1.639× |
| SpMV CRS, large | 1.623× → 1.623× | 0.0% | -7.0% to +7.1% | 1.534× to 1.734× |
| MD Grid, large | 1.666× → 1.615× | +3.1% | -7.9% to +8.7% | 1.535× to 1.678× |
| Radix Sort, small | 1.590× → 1.577× | +0.9% | -1.1% to +2.7% | 1.551× to 1.602× |
| SpMV CRS, small | 1.518× → 1.518× | 0.0% | -7.1% to +5.0% | 1.397× to 1.654× |
| SpMV ELLPACK, large | 1.389× → 1.491× | -6.8% | -12.1% to +0.8% | 1.389× to 1.629× |
| MD KNN, small | 1.516× → 1.477× | +2.6% | -0.5% to +7.5% | 1.431× to 1.528× |
| Radix Sort, large | 1.435× → 1.421× | +0.9% | -0.1% to +1.7% | 1.416× to 1.435× |
| SpMV CRS, stock | 1.412× → 1.363× | +3.6% | -4.2% to +21.2% | 1.294× to 1.447× |
| Radix Sort, stock | 1.338× → 1.331× | +0.5% | -0.5% to +1.4% | 1.319× to 1.352× |
| Stencil 3D, small | 1.184× → 1.302× | -9.1% | -16.0% to -5.1% | 1.246× to 1.385× |
| Stencil 3D, large | 1.296× → 1.296× | 0.0% | -1.5% to +2.4% | 1.269× to 1.312× |
| MD KNN, stock | 1.196× → 1.201× | -0.5% | -3.4% to +2.3% | 1.179× to 1.236× |
| MD KNN, large | 1.084× → 1.091× | -0.6% | -2.0% to +1.5% | 1.069× to 1.108× |
| Merge Sort, small | 1.080× → 1.077× | +0.3% | -3.0% to +4.6% | 1.044× to 1.105× |
| Needleman–Wunsch, stock | 0.879× → 0.898× ✓ | -2.0% | -3.0% to -0.1% | 0.877× to 0.909× |
| Merge Sort, stock | 0.813× → 0.812× ✓ | +0.1% | -1.7% to +1.8% | 0.800× to 0.825× |
| Merge Sort, large | 0.770× → 0.770× ✓ | -0.1% | -0.8% to +0.7% | 0.766× to 0.775× |
| Needleman–Wunsch, large | 0.733× → 0.730× ✓ | +0.4% | -0.4% to +0.7% | 0.724× to 0.737× |
| Stencil 3D, stock | 0.698× → 0.691× ✓ | +1.0% | -1.9% to +4.2% | 0.670× to 0.707× |
