# MachSuite optimization experiment 8313721d74

All six measured Merge Sort comparisons regressed. The three sizes moved from 1.694× to 1.856× C on complete calls (−8.7%) and 1.651× to 1.817× on entry (−9.1%). Carrying bounds as addresses eliminated both stack re-reads and reduced the continuing loop from 18 instructions to 14. Both updates waited on CSET, UXTB and subtraction. Selection moved from 51.1–52.4% of execution samples to 56.8–57.5% at stock size. Preserve this version and test independent address choices against the same accepted parent. All 376 focused tests, 6,000 direct checks and 48 linked recovery comparisons passed.

Compared 117add23f5 and 8313721d74 against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.465× → 1.477× (-0.8%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.405× → 2.348× | +2.4% | -0.5% to +6.5% | 2.241× to 2.415× |
| Merge Sort, small | 2.006× → 2.151× | -6.7% | -7.8% to -5.1% | 2.124× to 2.183× |
| SpMV ELLPACK, large | 2.081× → 2.119× | -1.8% | -11.2% to +3.2% | 1.995× to 2.241× |
| MD Grid, small | 2.125× → 2.078× | +2.3% | -3.6% to +7.1% | 2.011× to 2.167× |
| Radix Sort, small | 2.010× → 2.052× | -2.0% | -3.2% to -0.6% | 2.018× to 2.071× |
| Radix Sort, large | 1.846× → 1.845× | +0.1% | -0.6% to +0.8% | 1.831× to 1.852× |
| Merge Sort, stock | 1.610× → 1.773× | -9.2% | -9.9% to -8.4% | 1.759× to 1.792× |
| SpMV CRS, stock | 1.780× → 1.703× | +4.5% | -2.0% to +11.6% | 1.565× to 1.824× |
| Radix Sort, stock | 1.713× → 1.694× | +1.1% | 0.0% to +2.0% | 1.676× to 1.713× |
| Merge Sort, large | 1.505× → 1.677× | -10.3% | -10.4% to -10.0% | 1.676× to 1.679× |
| MD KNN, small | 1.697× → 1.676× | +1.2% | -4.4% to +5.0% | 1.629× to 1.767× |
| SpMV ELLPACK, stock | 1.636× → 1.670× | -2.0% | -13.1% to +15.5% | 1.517× to 1.902× |
| MD Grid, stock | 1.743× → 1.668× | +4.5% | -2.3% to +7.5% | 1.643× to 1.759× |
| Backprop, small | 1.663× → 1.651× | +0.7% | -0.5% to +1.5% | 1.648× to 1.670× |
| SpMV CRS, small | 1.644× → 1.644× | 0.0% | -3.7% to +10.8% | 1.507× to 1.700× |
| Backprop, stock | 1.639× → 1.640× | 0.0% | -0.2% to +0.1% | 1.637× to 1.644× |
| Backprop, large | 1.636× → 1.634× | +0.1% | -0.1% to +0.3% | 1.632× to 1.636× |
| SpMV ELLPACK, small | 1.666× → 1.611× | +3.4% | +0.9% to +11.1% | 1.500× to 1.671× |
| MD Grid, large | 1.566× → 1.564× | +0.1% | -7.2% to +8.0% | 1.530× to 1.678× |
| Stencil 2D, large | 1.387× → 1.410× | -1.6% | -3.4% to +0.4% | 1.378× to 1.443× |
| Needleman–Wunsch, small | 1.366× → 1.373× | -0.5% | -4.5% to +2.8% | 1.338× to 1.419× |
| Stencil 3D, large | 1.308× → 1.322× | -1.1% | -4.3% to +0.9% | 1.289× to 1.374× |
| SpMV CRS, large | 1.228× → 1.299× | -5.5% | -24.2% to +25.4% | 1.173× to 1.631× |
| MD KNN, large | 1.232× → 1.217× | +1.2% | -2.6% to +3.8% | 1.198× to 1.240× |
| MD KNN, stock | 1.174× → 1.172× | +0.2% | -2.0% to +3.3% | 1.141× to 1.198× |
| Stencil 2D, small | 1.059× → 1.098× | -3.5% | -5.3% to +3.9% | 1.027× to 1.137× |
| Stencil 3D, small | 0.914× → 0.930× ✓ | -1.7% | -6.7% to +3.4% | 0.884× to 0.939× |
| Needleman–Wunsch, stock | 0.803× → 0.812× ✓ | -1.2% | -2.4% to +1.3% | 0.794× to 0.827× |
| Stencil 3D, stock | 0.730× → 0.719× ✓ | +1.6% | -1.7% to +2.9% | 0.711× to 0.739× |
| Needleman–Wunsch, large | 0.694× → 0.692× ✓ | +0.3% | -0.5% to +1.9% | 0.682× to 0.699× |

## Compiled entry

Optimization geometric mean 1.556× → 1.568× (-0.7%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.040× → 3.030× | +0.3% | -8.6% to +7.4% | 2.747× to 3.297× |
| Stencil 2D, stock | 2.783× → 2.758× | +0.9% | -2.7% to +5.8% | 2.700× to 2.864× |
| Stencil 2D, small | 2.500× → 2.473× | +1.1% | -4.4% to +8.0% | 2.200× to 2.684× |
| Merge Sort, small | 1.902× → 2.054× | -7.4% | -9.2% to -5.8% | 2.036× to 2.095× |
| Radix Sort, small | 2.019× → 2.026× | -0.3% | -1.8% to +1.2% | 2.000× to 2.041× |
| MD Grid, small | 2.003× → 1.975× | +1.4% | -1.1% to +3.5% | 1.939× to 2.017× |
| Radix Sort, large | 1.856× → 1.853× | +0.2% | -0.1% to +0.5% | 1.844× to 1.861× |
| Radix Sort, stock | 1.775× → 1.778× | -0.2% | -1.0% to +1.8% | 1.748× to 1.796× |
| Needleman–Wunsch, small | 1.747× → 1.759× | -0.7% | -4.0% to +7.1% | 1.716× to 1.812× |
| Merge Sort, stock | 1.578× → 1.747× | -9.6% | -10.2% to -9.1% | 1.743× to 1.768× |
| Merge Sort, large | 1.499× → 1.673× | -10.4% | -10.5% to -10.3% | 1.671× to 1.675× |
| Backprop, small | 1.652× → 1.652× | 0.0% | -1.0% to +1.2% | 1.648× to 1.668× |
| Backprop, stock | 1.644× → 1.642× | +0.1% | -0.1% to +0.3% | 1.638× to 1.645× |
| Backprop, large | 1.636× → 1.636× | 0.0% | -0.2% to +0.2% | 1.633× to 1.638× |
| MD Grid, stock | 1.633× → 1.634× | 0.0% | -11.2% to +10.4% | 1.586× to 1.849× |
| Stencil 2D, large | 1.618× → 1.634× | -0.9% | -2.1% to +0.8% | 1.605× to 1.650× |
| SpMV ELLPACK, small | 1.620× → 1.603× | +1.1% | -6.4% to +9.3% | 1.458× to 1.741× |
| SpMV CRS, large | 1.604× → 1.597× | +0.4% | -3.9% to +8.8% | 1.544× to 1.687× |
| MD Grid, large | 1.663× → 1.594× | +4.4% | -6.2% to +7.8% | 1.545× to 1.668× |
| MD KNN, small | 1.545× → 1.561× | -1.0% | -4.7% to +3.0% | 1.500× to 1.624× |
| SpMV CRS, small | 1.537× → 1.501× | +2.4% | -2.2% to +10.0% | 1.430× to 1.595× |
| SpMV ELLPACK, large | 1.476× → 1.463× | +0.8% | -5.9% to +6.7% | 1.382× to 1.543× |
| SpMV CRS, stock | 1.340× → 1.388× | -3.5% | -10.6% to +16.2% | 1.320× to 1.490× |
| MD KNN, stock | 1.345× → 1.328× | +1.3% | -1.6% to +11.0% | 1.285× to 1.382× |
| Stencil 3D, large | 1.301× → 1.295× | +0.5% | -0.8% to +2.2% | 1.275× to 1.309× |
| Stencil 3D, small | 1.270× → 1.284× | -1.1% | -6.1% to +6.4% | 1.217× to 1.352× |
| MD KNN, large | 1.133× → 1.124× | +0.8% | -1.2% to +1.9% | 1.116× to 1.136× |
| Needleman–Wunsch, stock | 0.881× → 0.889× ✓ | -0.9% | -1.8% to -0.1% | 0.882× to 0.898× |
| Needleman–Wunsch, large | 0.726× → 0.728× ✓ | -0.2% | -1.3% to +0.4% | 0.719× to 0.735× |
| Stencil 3D, stock | 0.683× → 0.681× ✓ | +0.2% | -2.0% to +2.5% | 0.668× to 0.698× |
