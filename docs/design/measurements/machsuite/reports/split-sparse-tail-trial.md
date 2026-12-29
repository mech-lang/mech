# Ordered gather-fold padding after the first active pair

The first version did not qualify for publication. Stock ELLPACK improved at some placements, with an 11.4% complete-call gain across the three measured layouts. The primary stock complete call lost 9.3%. Large compiled entry lost 25.0% in primary and 31.5% at 0x2e00. The numerical leaf and hot-loop entry addresses match in the primary comparison. The new reduction reassociates the common suffix OR. Sampling still puts substantial time at the padding guard. A follow-up keeps the original OR order and computes the remainder union only on the ordinary path. The holdout stayed sealed.

Compared c41c965ef0 with b2660aba4d against the same strict Clang 23.1.4 workers on Apple M3. Each optimization case and boundary uses 48 balanced matched blocks. All 30 cases matched the reference in source and decoded form. All 631 focused native tests and 69,568 linked output and recovery checks passed.

The compiler keeps a separate summary of the words after the first suffix pair. It keeps the original whole-suffix shortcut, and after the first suffix pair passes bounds checks and accumulates in order, it can finish with one correctly signed zero. Nonfinite zero products or unordered carries execute the original remaining terms.

| Input size | Shortened rows | Reached indexed loads | Reached instructions |
| --- | ---: | ---: | ---: |
| small | 16 of 247 | 933 → 869 | 11,066 → 10,816 |
| stock | 53 of 494 | 2,323 → 2,111 | 24,544 → 23,762 |
| large | 106 of 988 | 4,853 → 4,429 | 57,578 → 55,926 |

The traces verify every output word against the ordered reference and all issued addresses. Native stack traffic and prefetch addresses agree.

## ELLPACK ratios

| Size | Boundary | Primary Mech/C and speedup interval | Fixed 0x2e00 | Fixed 0x2e80 |
| --- | --- | --- | --- | --- |
| stock | Complete call | 1.571× → 1.732×, -9.3% (-18.7% to -3.8%) | 2.775× → 1.850×, +50.0% (+30.2% to +70.0%) | 1.991× → 1.957×, +1.7% (-2.5% to +9.1%) |
| stock | Compiled entry | 1.917× → 2.021×, -5.2% (-16.1% to +1.6%) | 1.699× → 1.806×, -5.9% (-14.1% to -1.1%) | 2.720× → 1.869×, +45.5% (+15.2% to +64.4%) |
| small | Complete call | 1.528× → 1.570×, -2.7% (-7.8% to +5.4%) | 1.642× → 1.765×, -7.0% (-14.1% to +3.0%) | 1.789× → 1.894×, -5.5% (-12.9% to +3.6%) |
| small | Compiled entry | 1.852× → 1.778×, +4.2% (-2.1% to +8.5%) | 1.867× → 1.833×, +1.9% (-4.3% to +10.7%) | 1.671× → 1.796×, -7.0% (-14.6% to +4.9%) |
| large | Complete call | 1.321× → 1.508×, -12.4% (-16.3% to -2.3%) | 1.519× → 1.503×, +1.1% (-5.4% to +8.0%) | 1.458× → 1.443×, +1.1% (-6.4% to +6.2%) |
| large | Compiled entry | 1.175× → 1.566×, -25.0% (-32.4% to -15.9%) | 1.401× → 2.047×, -31.5% (-35.0% to -28.3%) | 1.500× → 1.463×, +2.5% (-19.1% to +15.7%) |

All 18 linked comparisons match the complete entry address. The numerical leaves start at the same address in 18/18. All numerical words match their respective emitted object in every comparison. The other 27 linked optimization workers are byte-identical. Verified all 2,880 primary and 576 fixed-placement matched observations.

## All optimization cases

Complete call geometric mean 1.097× → 1.111× (-1.2%). Upper 95% bound below 1× in 10/30 → 7/30.
Compiled entry geometric mean 1.179× → 1.189× (-0.8%). Upper 95% bound below 1× in 9/30 → 9/30.
Both boundaries 9/30 → 7/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.096× → 2.084× | +0.6% | 2.366× → 2.400× | -1.4% |
| SpMV ELLPACK, stock | 1.571× → 1.732× | -9.3% | 1.917× → 2.021× | -5.2% |
| SpMV CRS, stock | 1.525× → 1.583× | -3.7% | 1.604× → 1.679× | -4.5% |
| SpMV ELLPACK, small | 1.528× → 1.570× | -2.7% | 1.852× → 1.778× | +4.2% |
| MD KNN, small | 1.456× → 1.521× | -4.3% | 1.233× → 1.263× | -2.4% |
| SpMV ELLPACK, large | 1.321× → 1.508× | -12.4% | 1.175× → 1.566× | -25.0% |
| SpMV CRS, small | 1.500× → 1.484× | +1.0% | 1.615× → 1.634× | -1.2% |
| Radix Sort, small | 1.480× → 1.482× | -0.1% | 1.453× → 1.460× | -0.5% |
| MD Grid, small | 1.404× → 1.378× | +1.9% | 1.436× → 1.436× | 0.0% |
| Stencil 3D, large | 1.329× → 1.354× | -1.9% | 1.291× → 1.296× | -0.3% |
| Stencil 2D, large | 1.314× → 1.300× | +1.1% | 1.510× → 1.503× | +0.4% |
| Radix Sort, large | 1.296× → 1.285× | +0.9% | 1.335× → 1.331× | +0.3% |
| MD Grid, stock | 1.264× → 1.247× | +1.4% | 1.212× → 1.085× | +11.7% |
| Radix Sort, stock | 1.174× → 1.191× | -1.4% | 1.223× → 1.230× | -0.5% |
| Merge Sort, small | 1.148× → 1.173× | -2.1% | 1.068× → 1.074× | -0.6% |
| Needleman–Wunsch, small | 1.150× → 1.110× | +3.6% | 1.369× → 1.369× | 0.0% |
| Stencil 2D, small | 0.990× → 1.078× | -8.1% | 2.389× → 2.389× | 0.0% |
| MD Grid, large | 1.090× → 1.035× | +5.4% | 1.047× → 1.030× | +1.6% |
| Backprop, small | 1.015× → 1.016× | -0.1% | 1.007× → 1.007× | 0.0% |
| Backprop, large | 0.998× → 0.999× | -0.1% | 0.996× → 0.996× ✓ | -0.1% |
| Backprop, stock | 0.998× → 0.997× | +0.1% | 0.998× → 0.997× ✓ | +0.1% |
| Stencil 3D, small | 0.917× → 0.977× | -6.2% | 1.378× → 1.311× | +5.1% |
| SpMV CRS, large | 1.015× → 0.960× | +5.7% | 1.218× → 1.282× | -5.0% |
| MD KNN, large | 0.839× → 0.856× ✓ | -1.9% | 0.779× → 0.781× ✓ | -0.3% |
| Merge Sort, stock | 0.843× → 0.849× ✓ | -0.8% | 0.829× → 0.828× ✓ | +0.1% |
| MD KNN, stock | 0.811× → 0.791× ✓ | +2.5% | 0.953× → 0.936× ✓ | +1.9% |
| Merge Sort, large | 0.790× → 0.789× ✓ | +0.1% | 0.774× → 0.773× ✓ | +0.1% |
| Stencil 3D, stock | 0.727× → 0.745× ✓ | -2.4% | 0.690× → 0.693× ✓ | -0.5% |
| Needleman–Wunsch, stock | 0.548× → 0.552× ✓ | -0.7% | 0.594× → 0.586× ✓ | +1.3% |
| Needleman–Wunsch, large | 0.436× → 0.436× ✓ | -0.1% | 0.456× → 0.456× ✓ | +0.1% |

## Speedup across three measured layouts

This diagnostic gives each measured layout equal weight and resamples the paired blocks within that layout.

| Case | Boundary | Speedup and 95% interval |
| --- | --- | --- |
| small | Complete call | -5.1% (-8.8% to +0.4%) |
| small | Compiled entry | -0.4% (-4.3% to +4.7%) |
| stock | Complete call | +11.4% (+4.8% to +17.6%) |
| stock | Compiled entry | +9.1% (-0.3% to +14.6%) |
| large | Complete call | -3.6% (-7.1% to +0.7%) |
| large | Compiled entry | -19.3% (-26.3% to -14.1%) |

## Last frozen holdout

Complete call geometric mean 3.192× → 3.187× (+0.1%). Upper 95% bound below 1× in 1/9 → 1/9.
Compiled entry geometric mean 3.173× → 3.155× (+0.6%). Upper 95% bound below 1× in 1/9 → 1/9.
Both boundaries 1/9 → 1/9.
