# MachSuite optimization experiment 2aeaf983fa

The grouped signed-key test reduced the number of conversion branches from four to one and used two paired loads. Continuing groups in the stock histogram fell from 72 to 63 instructions and scatter from 63 to 53. The frame grew by 16 bytes and the large loops incurred extra stack accesses. No changed comparison had a supported speedup. Radix Sort complete calls averaged 1.442× → 1.463× (−1.4%) and entry 1.447× → 1.471× (−1.7%). Stock complete calls and small and stock entry slowed beyond measurement uncertainty. All 381 focused tests, 122,400 direct checks and 444 recovery cases passed. Retain the parent.

Compared 16e1e70b0b and 2aeaf983fa against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.313× → 1.329× (-1.2%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.268× → 2.347× | -3.4% | -6.8% to +0.5% | 2.196× to 2.456× |
| MD Grid, small | 2.139× → 2.164× | -1.2% | -7.1% to +9.2% | 2.081× to 2.247× |
| MD KNN, small | 1.715× → 1.751× | -2.1% | -6.2% to +3.5% | 1.629× to 1.801× |
| SpMV CRS, stock | 1.678× → 1.746× | -3.9% | -12.1% to +3.4% | 1.653× to 1.864× |
| MD Grid, stock | 1.740× → 1.719× | +1.2% | -5.4% to +7.1% | 1.669× to 1.792× |
| SpMV CRS, small | 1.544× → 1.691× | -8.7% | -14.3% to +0.9% | 1.550× to 1.858× |
| MD Grid, large | 1.682× → 1.686× | -0.2% | -5.2% to +5.0% | 1.596× to 1.695× |
| Radix Sort, small | 1.639× → 1.676× | -2.2% | -4.7% to +0.1% | 1.638× to 1.710× |
| Backprop, small | 1.661× → 1.654× | +0.4% | -1.1% to +1.4% | 1.650× to 1.673× |
| SpMV ELLPACK, small | 1.571× → 1.642× | -4.3% | -11.7% to +1.7% | 1.541× to 1.793× |
| Backprop, stock | 1.646× → 1.642× | +0.2% | 0.0% to +0.5% | 1.638× to 1.644× |
| SpMV CRS, large | 1.625× → 1.640× | -0.9% | -23.0% to +19.2% | 1.390× to 1.749× |
| Backprop, large | 1.635× → 1.635× | 0.0% | -0.2% to +0.2% | 1.633× to 1.638× |
| SpMV ELLPACK, stock | 1.453× → 1.488× | -2.3% | -9.2% to +7.0% | 1.402× to 1.605× |
| Needleman–Wunsch, small | 1.424× → 1.412× | +0.8% | -3.0% to +5.6% | 1.372× to 1.448× |
| Radix Sort, large | 1.407× → 1.410× | -0.2% | -0.8% to +0.2% | 1.405× to 1.420× |
| Stencil 2D, large | 1.369× → 1.392× | -1.6% | -3.6% to +1.4% | 1.369× to 1.421× |
| Radix Sort, stock | 1.299× → 1.324× | -1.9% | -3.2% to -0.2% | 1.302× to 1.348× |
| Stencil 3D, large | 1.320× → 1.303× | +1.3% | -0.7% to +7.5% | 1.285× to 1.322× |
| SpMV ELLPACK, large | 1.236× → 1.247× | -0.9% | -7.0% to +7.9% | 1.186× to 1.324× |
| Merge Sort, small | 1.189× → 1.183× | +0.5% | -2.5% to +4.6% | 1.140× to 1.230× |
| MD KNN, stock | 1.103× → 1.131× | -2.5% | -4.8% to +1.3% | 1.106× to 1.162× |
| MD KNN, large | 1.122× → 1.117× | +0.4% | -1.8% to +3.7% | 1.095× to 1.137× |
| Stencil 2D, small | 1.019× → 1.037× | -1.8% | -7.6% to +7.1% | 0.980× to 1.123× |
| Stencil 3D, small | 0.910× → 0.932× ✓ | -2.4% | -7.2% to +3.3% | 0.890× to 0.984× |
| Merge Sort, stock | 0.829× → 0.832× ✓ | -0.4% | -2.2% to +1.7% | 0.817× to 0.848× |
| Needleman–Wunsch, stock | 0.795× → 0.792× ✓ | +0.3% | -1.2% to +2.9% | 0.774× to 0.805× |
| Merge Sort, large | 0.775× → 0.778× ✓ | -0.4% | -1.1% to +0.3% | 0.775× to 0.782× |
| Stencil 3D, stock | 0.744× → 0.734× ✓ | +1.3% | -1.3% to +9.1% | 0.713× to 0.745× |
| Needleman–Wunsch, large | 0.690× → 0.687× ✓ | +0.3% | -1.3% to +1.8% | 0.675× to 0.701× |

## Compiled entry

Optimization geometric mean 1.400× → 1.391× (+0.7%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.796× → 2.813× | -0.6% | -3.0% to +2.5% | 2.692× to 2.865× |
| Stencil 2D, small | 2.943× → 2.619× | +12.4% | +2.2% to +25.0% | 2.382× to 2.762× |
| MD Grid, small | 2.022× → 2.072× | -2.4% | -6.5% to +2.4% | 1.972× to 2.151× |
| Needleman–Wunsch, small | 1.755× → 1.792× | -2.1% | -4.8% to +3.3% | 1.712× to 1.837× |
| SpMV ELLPACK, stock | 1.738× → 1.777× | -2.2% | -7.3% to +6.3% | 1.690× to 1.907× |
| Backprop, small | 1.659× → 1.651× | +0.5% | -1.1% to +1.3% | 1.645× to 1.671× |
| Backprop, stock | 1.643× → 1.642× | 0.0% | -0.2% to +0.2% | 1.640× to 1.648× |
| Radix Sort, small | 1.590× → 1.642× | -3.1% | -4.9% to -1.1% | 1.608× to 1.668× |
| MD Grid, stock | 1.645× → 1.633× | +0.7% | -7.4% to +8.7% | 1.609× to 1.770× |
| Backprop, large | 1.632× → 1.633× | 0.0% | -0.2% to +0.2% | 1.631× to 1.635× |
| Stencil 2D, large | 1.612× → 1.618× | -0.4% | -2.3% to +1.7% | 1.587× to 1.647× |
| MD Grid, large | 1.669× → 1.616× | +3.3% | -2.6% to +9.2% | 1.532× to 1.682× |
| SpMV CRS, large | 1.602× → 1.580× | +1.3% | -2.6% to +8.0% | 1.521× to 1.643× |
| SpMV CRS, small | 1.584× → 1.566× | +1.2% | -2.3% to +10.0% | 1.447× to 1.679× |
| SpMV ELLPACK, small | 1.654× → 1.527× | +8.3% | -5.3% to +14.6% | 1.464× to 1.777× |
| SpMV ELLPACK, large | 1.446× → 1.500× | -3.6% | -26.6% to +2.9% | 1.401× to 1.952× |
| MD KNN, small | 1.493× → 1.455× | +2.6% | -2.0% to +5.9% | 1.403× to 1.515× |
| Radix Sort, large | 1.424× → 1.418× | +0.5% | -0.5% to +1.7% | 1.402× to 1.432× |
| Radix Sort, stock | 1.337× → 1.369× | -2.4% | -3.8% to -0.6% | 1.346× to 1.383× |
| SpMV CRS, stock | 1.372× → 1.353× | +1.4% | -7.6% to +10.9% | 1.299× to 1.466× |
| Stencil 3D, large | 1.288× → 1.295× | -0.6% | -1.8% to +1.3% | 1.274× to 1.309× |
| Stencil 3D, small | 1.276× → 1.210× | +5.4% | -2.1% to +13.5% | 1.128× to 1.290× |
| MD KNN, stock | 1.209× → 1.198× | +0.9% | -1.9% to +3.5% | 1.171× to 1.233× |
| MD KNN, large | 1.083× → 1.092× | -0.8% | -4.1% to +1.1% | 1.077× to 1.119× |
| Merge Sort, small | 1.060× → 1.065× | -0.6% | -2.2% to +3.1% | 1.042× to 1.086× |
| Needleman–Wunsch, stock | 0.899× → 0.898× ✓ | +0.1% | -1.0% to +1.5% | 0.882× to 0.910× |
| Merge Sort, stock | 0.823× → 0.818× ✓ | +0.5% | -1.0% to +2.1% | 0.799× to 0.827× |
| Merge Sort, large | 0.771× → 0.767× ✓ | +0.5% | 0.0% to +0.9% | 0.765× to 0.771× |
| Needleman–Wunsch, large | 0.729× → 0.732× ✓ | -0.4% | -1.4% to +0.3% | 0.719× to 0.741× |
| Stencil 3D, stock | 0.678× → 0.671× ✓ | +1.0% | -2.5% to +4.0% | 0.657× to 0.688× |
