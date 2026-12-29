# MachSuite optimization experiment 9369d53dc6

For odd interior heights the output suffix replaced 7,824 bytes of stack or a 132,624-byte heap allocation. One address operation was added per repeating group on both altered paths. No changed case had a supported gain. Large Stencil 2D regressed on both boundaries and small regressed at entry. The apparent complete-call aggregate gain occurred on unchanged binaries. Keep the previous layout. All 383 tests, 968 recovery comparisons, 4,608 direct comparisons and an exhaustive bounded layout test passed.

Compared 6545c916b2 and 9369d53dc6 against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.302× → 1.300× (+0.2%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.101× → 2.164× | -2.9% | -5.2% to +1.2% | 2.043× to 2.245× |
| MD Grid, small | 2.143× → 2.108× | +1.7% | -4.8% to +11.5% | 2.039× to 2.186× |
| MD Grid, stock | 1.688× → 1.772× | -4.8% | -10.5% to +6.1% | 1.664× to 1.871× |
| MD KNN, small | 1.676× → 1.704× | -1.6% | -5.7% to +4.3% | 1.648× to 1.743× |
| MD Grid, large | 1.680× → 1.685× | -0.3% | -6.5% to +5.1% | 1.585× to 1.698× |
| SpMV CRS, stock | 1.680× → 1.664× | +1.0% | -10.0% to +6.3% | 1.546× to 1.821× |
| Backprop, small | 1.669× → 1.659× | +0.6% | -0.9% to +1.2% | 1.651× to 1.677× |
| Backprop, stock | 1.642× → 1.638× | +0.2% | 0.0% to +0.5% | 1.636× to 1.642× |
| Backprop, large | 1.636× → 1.638× | -0.1% | -0.2% to 0.0% | 1.636× to 1.640× |
| Radix Sort, small | 1.616× → 1.604× | +0.7% | -1.0% to +2.7% | 1.574× to 1.624× |
| SpMV ELLPACK, small | 1.685× → 1.557× | +8.2% | 0.0% to +15.6% | 1.444× to 1.637× |
| SpMV ELLPACK, stock | 1.442× → 1.492× | -3.3% | -10.6% to +4.1% | 1.388× to 1.603× |
| SpMV CRS, small | 1.607× → 1.485× | +8.2% | -6.6% to +20.8% | 1.394× to 1.724× |
| Stencil 2D, large | 1.401× → 1.465× | -4.4% | -5.5% to -1.4% | 1.443× to 1.480× |
| Radix Sort, large | 1.407× → 1.402× | +0.4% | -0.7% to +1.0% | 1.395× to 1.414× |
| Needleman–Wunsch, small | 1.382× → 1.382× | 0.0% | -2.6% to +2.1% | 1.350× to 1.419× |
| SpMV ELLPACK, large | 1.238× → 1.335× | -7.3% | -15.0% to +6.9% | 1.186× to 1.395× |
| Stencil 3D, large | 1.315× → 1.308× | +0.5% | -1.5% to +4.0% | 1.277× to 1.329× |
| Radix Sort, stock | 1.292× → 1.295× | -0.2% | -1.2% to +0.9% | 1.280× to 1.309× |
| SpMV CRS, large | 1.244× → 1.230× | +1.2% | -22.6% to +26.8% | 1.161× to 1.613× |
| Merge Sort, small | 1.157× → 1.154× | +0.3% | -3.5% to +2.6% | 1.138× to 1.189× |
| MD KNN, large | 1.109× → 1.118× | -0.9% | -3.2% to +1.9% | 1.093× to 1.142× |
| MD KNN, stock | 1.129× → 1.112× | +1.5% | -0.6% to +3.0% | 1.090× to 1.138× |
| Stencil 2D, small | 1.103× → 1.094× | +0.8% | -11.3% to +9.7% | 1.037× to 1.209× |
| Stencil 3D, small | 0.906× → 0.859× ✓ | +5.5% | -4.5% to +14.1% | 0.791× to 0.906× |
| Merge Sort, stock | 0.828× → 0.819× ✓ | +1.1% | -0.6% to +2.8% | 0.814× to 0.836× |
| Needleman–Wunsch, stock | 0.793× → 0.785× ✓ | +1.0% | -0.9% to +2.3% | 0.773× to 0.799× |
| Merge Sort, large | 0.776× → 0.777× ✓ | -0.2% | -0.8% to +0.5% | 0.774× to 0.782× |
| Stencil 3D, stock | 0.733× → 0.728× ✓ | +0.7% | -3.0% to +3.5% | 0.715× to 0.755× |
| Needleman–Wunsch, large | 0.703× → 0.705× ✓ | -0.3% | -1.6% to +0.7% | 0.695× to 0.711× |

## Compiled entry

Optimization geometric mean 1.386× → 1.390× (-0.3%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.388× → 2.667× | -10.5% | -17.3% to -2.1% | 2.449× to 2.942× |
| Stencil 2D, stock | 2.567× → 2.558× | +0.3% | -2.6% to +2.7% | 2.492× to 2.655× |
| MD Grid, small | 1.995× → 2.017× | -1.1% | -3.8% to +5.9% | 1.978× to 2.061× |
| SpMV ELLPACK, stock | 1.839× → 1.829× | +0.5% | -3.8% to +6.1% | 1.735× to 1.906× |
| Needleman–Wunsch, small | 1.747× → 1.765× | -1.0% | -8.6% to +2.5% | 1.712× to 1.899× |
| MD Grid, stock | 1.678× → 1.713× | -2.0% | -10.3% to +7.5% | 1.622× to 1.839× |
| Stencil 2D, large | 1.625× → 1.704× | -4.6% | -6.0% to -3.1% | 1.677× to 1.733× |
| Backprop, small | 1.651× → 1.670× | -1.1% | -1.3% to +0.2% | 1.650× to 1.672× |
| MD Grid, large | 1.665× → 1.655× | +0.6% | -5.1% to +9.2% | 1.527× to 1.672× |
| Backprop, stock | 1.645× → 1.648× | -0.2% | -0.5% to 0.0% | 1.646× to 1.652× |
| Backprop, large | 1.634× → 1.636× | -0.1% | -0.3% to +0.1% | 1.633× to 1.639× |
| Radix Sort, small | 1.581× → 1.603× | -1.4% | -2.4% to +1.1% | 1.568× to 1.621× |
| SpMV CRS, small | 1.710× → 1.595× | +7.2% | -2.3% to +14.9% | 1.455× to 1.720× |
| SpMV CRS, large | 1.606× → 1.571× | +2.2% | -12.0% to +18.9% | 1.521× to 1.868× |
| SpMV ELLPACK, small | 1.552× → 1.517× | +2.3% | -4.3% to +8.1% | 1.414× to 1.643× |
| MD KNN, small | 1.447× → 1.462× | -1.0% | -4.1% to +2.6% | 1.444× to 1.515× |
| SpMV ELLPACK, large | 1.400× → 1.429× | -2.1% | -7.0% to +7.1% | 1.361× to 1.530× |
| Radix Sort, large | 1.432× → 1.425× | +0.5% | -0.8% to +1.1% | 1.418× to 1.438× |
| SpMV CRS, stock | 1.392× → 1.382× | +0.7% | -10.0% to +8.8% | 1.298× to 1.510× |
| Radix Sort, stock | 1.334× → 1.352× | -1.4% | -3.0% to -0.3% | 1.339× to 1.366× |
| Stencil 3D, large | 1.306× → 1.295× | +0.8% | -1.1% to +2.4% | 1.279× to 1.321× |
| MD KNN, stock | 1.209× → 1.225× | -1.4% | -4.5% to +0.2% | 1.202× to 1.257× |
| Stencil 3D, small | 1.210× → 1.131× | +7.0% | -5.1% to +12.8% | 1.075× to 1.250× |
| MD KNN, large | 1.082× → 1.106× | -2.1% | -4.2% to +0.8% | 1.089× to 1.123× |
| Merge Sort, small | 1.095× → 1.077× | +1.6% | -1.1% to +5.0% | 1.048× to 1.104× |
| Needleman–Wunsch, stock | 0.900× → 0.895× ✓ | +0.6% | -0.7% to +2.1% | 0.884× to 0.906× |
| Merge Sort, stock | 0.801× → 0.807× ✓ | -0.7% | -1.9% to +0.5% | 0.803× to 0.819× |
| Merge Sort, large | 0.771× → 0.771× ✓ | +0.1% | -0.4% to +0.8% | 0.766× to 0.775× |
| Needleman–Wunsch, large | 0.734× → 0.737× ✓ | -0.3% | -1.4% to +0.6% | 0.726× to 0.745× |
| Stencil 3D, stock | 0.680× → 0.682× ✓ | -0.2% | -3.9% to +3.0% | 0.669× to 0.704× |
