# MachSuite optimization experiment 9714b77d36

Pairing one-term rows reduced visited row-body instructions from 8,818 to 8,466 on small and branches from 1,472 to 1,376. The redundant 74 offset words disappeared. Stock and large both kept the same instruction and branch counts, but the helper grew from 540 to 628 bytes. Small complete improved 1.758× → 1.667× (+5.5%) and large complete 1.096× → 0.957× (+14.6%), with both intervals crossing zero speedup. The only supported change was a stock entry regression 1.615× → 1.865× (−13.4%, 95% interval −31.0% to −6.1%). No supported gain on a changed executable. All 550 selected tests, 52,470 direct comparisons and 1,356 linked checks passed. Keep the accepted adjacent-span compiler and the full trial evidence.

Compared 840011beba and 9714b77d36 against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.244× → 1.242× (+0.1%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 1.884× → 2.157× | -12.6% | -17.0% to +1.5% | 1.936× to 2.210× |
| Stencil 2D, stock | 2.125× → 2.106× | +0.9% | -2.3% to +3.0% | 1.971× to 2.202× |
| SpMV CRS, stock | 1.619× → 1.738× | -6.8% | -18.0% to +1.0% | 1.570× to 1.920× |
| SpMV CRS, small | 1.758× → 1.667× | +5.5% | -6.9% to +12.0% | 1.543× to 1.813× |
| MD Grid, stock | 1.653× → 1.643× | +0.6% | -12.8% to +15.0% | 1.450× to 1.677× |
| Needleman–Wunsch, small | 1.679× → 1.635× | +2.7% | -2.5% to +10.2% | 1.518× to 1.692× |
| SpMV ELLPACK, small | 1.598× → 1.569× | +1.8% | -3.5% to +10.2% | 1.453× to 1.700× |
| MD Grid, large | 1.518× → 1.517× | +0.1% | -1.2% to +1.4% | 1.496× to 1.534× |
| MD KNN, small | 1.493× → 1.500× | -0.5% | -4.9% to +2.8% | 1.442× to 1.569× |
| Radix Sort, small | 1.495× → 1.485× | +0.7% | -1.9% to +2.2% | 1.467× to 1.507× |
| Backprop, small | 1.453× → 1.454× | -0.1% | -0.6% to +0.7% | 1.438× to 1.457× |
| SpMV ELLPACK, stock | 1.432× → 1.449× | -1.2% | -10.1% to +7.3% | 1.364× to 1.561× |
| Backprop, stock | 1.419× → 1.419× | 0.0% | -0.2% to +0.2% | 1.417× to 1.421× |
| Backprop, large | 1.412× → 1.412× | 0.0% | -0.2% to +0.2% | 1.409× to 1.413× |
| Stencil 2D, large | 1.312× → 1.322× | -0.8% | -2.5% to +2.2% | 1.300× to 1.342× |
| Stencil 3D, large | 1.309× → 1.306× | +0.2% | -1.1% to +1.4% | 1.286× to 1.321× |
| Radix Sort, large | 1.294× → 1.296× | -0.2% | -2.0% to +1.5% | 1.284× to 1.312× |
| SpMV ELLPACK, large | 1.313× → 1.260× | +4.3% | -5.7% to +16.5% | 1.172× to 1.357× |
| Radix Sort, stock | 1.177× → 1.179× | -0.2% | -1.1% to +1.2% | 1.164× to 1.190× |
| Merge Sort, small | 1.163× → 1.175× | -1.0% | -5.0% to +2.6% | 1.142× to 1.196× |
| Stencil 2D, small | 1.088× → 1.107× | -1.7% | -7.6% to +5.3% | 1.036× to 1.190× |
| MD KNN, stock | 1.012× → 1.031× | -1.8% | -7.1% to +3.7% | 1.000× to 1.091× |
| SpMV CRS, large | 1.096× → 0.957× | +14.6% | -5.9% to +35.7% | 0.846× to 1.202× |
| MD KNN, large | 0.924× → 0.932× ✓ | -0.8% | -2.5% to +1.3% | 0.913× to 0.949× |
| Stencil 3D, small | 0.851× → 0.836× ✓ | +1.8% | -4.2% to +9.6% | 0.778× to 0.894× |
| Merge Sort, stock | 0.833× → 0.829× ✓ | +0.4% | -0.4% to +1.6% | 0.822× to 0.834× |
| Needleman–Wunsch, stock | 0.791× → 0.792× ✓ | -0.1% | -1.7% to +1.8% | 0.782× to 0.804× |
| Merge Sort, large | 0.779× → 0.778× ✓ | +0.1% | -0.3% to +0.5% | 0.776× to 0.781× |
| Stencil 3D, stock | 0.730× → 0.730× ✓ | 0.0% | -1.5% to +2.5% | 0.714× to 0.737× |
| Needleman–Wunsch, large | 0.686× → 0.687× ✓ | -0.1% | -0.5% to +0.6% | 0.682× to 0.693× |

## Compiled entry

Optimization geometric mean 1.329× → 1.339× (-0.7%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.524× → 2.541× | -0.6% | -3.1% to +2.9% | 2.454× to 2.591× |
| Stencil 2D, small | 2.213× → 2.133× | +3.8% | -4.8% to +11.7% | 2.000× to 2.333× |
| MD Grid, small | 1.876× → 2.113× | -11.2% | -16.3% to +15.2% | 1.840× to 2.221× |
| SpMV ELLPACK, stock | 1.979× → 1.979× | 0.0% | -4.1% to +4.8% | 1.917× to 2.062× |
| SpMV CRS, stock | 1.615× → 1.865× | -13.4% | -31.0% to -6.1% | 1.717× to 1.932× |
| Needleman–Wunsch, small | 1.825× → 1.797× | +1.5% | -2.3% to +3.8% | 1.758× to 1.864× |
| SpMV CRS, small | 1.622× → 1.660× | -2.2% | -10.9% to +4.6% | 1.574× to 1.809× |
| MD Grid, stock | 1.654× → 1.597× | +3.6% | -1.4% to +14.3% | 1.444× to 1.655× |
| SpMV ELLPACK, small | 1.466× → 1.586× | -7.6% | -12.5% to +7.1% | 1.438× to 1.678× |
| Stencil 2D, large | 1.564× → 1.575× | -0.7% | -2.6% to +2.5% | 1.531× to 1.608× |
| SpMV ELLPACK, large | 1.534× → 1.497× | +2.5% | -3.5% to +42.4% | 1.435× to 1.566× |
| MD Grid, large | 1.491× → 1.491× | 0.0% | -12.8% to +14.1% | 1.314× to 1.518× |
| Backprop, small | 1.432× → 1.443× | -0.8% | -1.5% to +1.2% | 1.428× to 1.449× |
| Radix Sort, small | 1.448× → 1.431× | +1.2% | -1.8% to +3.1% | 1.417× to 1.467× |
| Backprop, stock | 1.416× → 1.417× | -0.1% | -0.4% to +0.2% | 1.414× to 1.420× |
| Backprop, large | 1.408× → 1.410× | -0.1% | -0.3% to +0.1% | 1.408× to 1.411× |
| MD KNN, small | 1.336× → 1.343× | -0.6% | -5.5% to +4.1% | 1.299× to 1.406× |
| Radix Sort, large | 1.327× → 1.329× | -0.2% | -0.5% to +0.2% | 1.323× to 1.333× |
| SpMV CRS, large | 1.403× → 1.285× | +9.2% | -18.9% to +26.5% | 1.097× to 1.736× |
| Stencil 3D, large | 1.293× → 1.284× | +0.7% | -0.9% to +2.2% | 1.262× to 1.301× |
| Radix Sort, stock | 1.214× → 1.224× | -0.8% | -2.5% to +0.6% | 1.208× to 1.244× |
| Stencil 3D, small | 1.230× → 1.216× | +1.1% | -4.2% to +6.8% | 1.149× to 1.237× |
| Merge Sort, small | 1.044× → 1.077× | -3.0% | -5.3% to +0.5% | 1.065× to 1.106× |
| MD KNN, stock | 1.045× → 1.054× | -0.8% | -3.9% to +1.3% | 1.042× to 1.090× |
| MD KNN, large | 0.901× → 0.909× ✓ | -1.0% | -2.8% to +1.0% | 0.894× to 0.925× |
| Needleman–Wunsch, stock | 0.898× → 0.897× ✓ | +0.1% | -1.1% to +1.3% | 0.887× to 0.906× |
| Merge Sort, stock | 0.809× → 0.804× ✓ | +0.6% | -1.4% to +2.3% | 0.793× to 0.822× |
| Needleman–Wunsch, large | 0.791× → 0.792× ✓ | -0.2% | -0.5% to +0.2% | 0.783× to 0.798× |
| Merge Sort, large | 0.773× → 0.774× ✓ | -0.2% | -0.5% to +0.3% | 0.771× to 0.776× |
| Stencil 3D, stock | 0.681× → 0.681× ✓ | 0.0% | -1.5% to +1.2% | 0.673× to 0.690× |
