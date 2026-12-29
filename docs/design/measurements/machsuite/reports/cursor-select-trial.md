# MachSuite optimization experiment a0b4ceb15b

Independent pointer choices eliminated the first trial’s conversion and subtraction dependency. They did not outperform the accepted parent on any measured size. Merge Sort complete calls across the three sizes measured 1.700× → 1.708× (−0.4%) and entries 1.662× → 1.677× (−0.9%). Small entry lost 2.4% with an interval excluding zero. The other five comparisons were inconclusive. The selection loop still used 14 instructions with no stack traffic and accounted for 57.3–57.6% of stock samples. All 376 compiler tests, 6,000 synthetic checks and 48 linked recovery comparisons passed. Leave the accepted parent in place and target repeated admission around short runs.

Compared 117add23f5 and a0b4ceb15b against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.479× → 1.488× (-0.6%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.432× → 2.420× | +0.5% | -3.6% to +4.4% | 2.216× to 2.507× |
| SpMV ELLPACK, large | 2.136× → 2.267× | -5.8% | -12.2% to -1.4% | 2.182× to 2.369× |
| MD Grid, small | 2.141× → 2.160× | -0.9% | -9.9% to +8.7% | 2.032× to 2.364× |
| Radix Sort, small | 2.015× → 2.045× | -1.5% | -3.8% to +1.9% | 2.010× to 2.096× |
| Merge Sort, small | 2.020× → 2.038× | -0.9% | -2.1% to +1.7% | 2.006× to 2.059× |
| MD Grid, stock | 1.855× → 1.857× | -0.1% | -3.9% to +10.9% | 1.670× to 1.900× |
| Radix Sort, large | 1.835× → 1.837× | -0.1% | -1.0% to +0.6% | 1.819× to 1.857× |
| SpMV CRS, stock | 1.652× → 1.735× | -4.8% | -16.7% to +3.8% | 1.564× to 2.000× |
| MD KNN, small | 1.792× → 1.730× | +3.6% | -1.2% to +10.2% | 1.663× to 1.797× |
| Radix Sort, stock | 1.696× → 1.697× | -0.1% | -2.0% to +0.6% | 1.677× to 1.732× |
| Backprop, small | 1.674× → 1.672× | +0.1% | -0.2% to +1.3% | 1.653× to 1.676× |
| SpMV ELLPACK, small | 1.657× → 1.671× | -0.8% | -8.8% to +5.1% | 1.573× to 1.779× |
| MD Grid, large | 1.662× → 1.658× | +0.3% | -7.3% to +6.0% | 1.561× to 1.679× |
| Backprop, stock | 1.645× → 1.644× | 0.0% | -0.4% to +0.6% | 1.639× to 1.650× |
| Backprop, large | 1.640× → 1.637× | +0.2% | -0.2% to +1.1% | 1.635× to 1.649× |
| SpMV ELLPACK, stock | 1.759× → 1.634× | +7.6% | -2.9% to +22.3% | 1.484× to 1.791× |
| Merge Sort, stock | 1.614× → 1.615× | -0.1% | -0.6% to +0.7% | 1.602× to 1.622× |
| SpMV CRS, large | 1.234× → 1.587× | -22.2% | -29.4% to +1.2% | 1.262× to 1.700× |
| Merge Sort, large | 1.508× → 1.513× | -0.3% | -0.6% to +0.5% | 1.500× to 1.516× |
| SpMV CRS, small | 1.597× → 1.500× | +6.5% | -3.4% to +14.4% | 1.417× to 1.584× |
| Needleman–Wunsch, small | 1.401× → 1.404× | -0.2% | -3.8% to +1.8% | 1.380× to 1.445× |
| Stencil 2D, large | 1.416× → 1.388× | +2.0% | -2.6% to +6.7% | 1.359× to 1.456× |
| Stencil 3D, large | 1.308× → 1.283× | +2.0% | -1.8% to +7.2% | 1.247× to 1.325× |
| MD KNN, large | 1.254× → 1.231× | +1.9% | -0.3% to +4.5% | 1.212× to 1.248× |
| MD KNN, stock | 1.188× → 1.170× | +1.6% | -1.2% to +3.4% | 1.146× to 1.202× |
| Stencil 2D, small | 1.089× → 1.062× | +2.5% | -5.0% to +10.8% | 0.983× to 1.151× |
| Stencil 3D, small | 0.891× → 0.941× | -5.4% | -10.9% to +1.7% | 0.875× to 1.007× |
| Needleman–Wunsch, stock | 0.795× → 0.795× ✓ | -0.1% | -1.6% to +1.4% | 0.785× to 0.805× |
| Stencil 3D, stock | 0.740× → 0.745× ✓ | -0.6% | -4.1% to +3.5% | 0.717× to 0.771× |
| Needleman–Wunsch, large | 0.700× → 0.700× ✓ | -0.1% | -0.9% to +0.5% | 0.695× to 0.707× |

## Compiled entry

Optimization geometric mean 1.574× → 1.585× (-0.7%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.098× → 3.020× | +2.6% | -4.3% to +9.5% | 2.865× to 3.239× |
| Stencil 2D, stock | 2.740× → 2.813× | -2.6% | -5.1% to +0.9% | 2.709× to 2.901× |
| Stencil 2D, small | 2.352× → 2.327× | +1.1% | -6.1% to +10.6% | 2.047× to 2.564× |
| Radix Sort, small | 2.030× → 2.055× | -1.2% | -2.6% to +1.5% | 2.015× to 2.087× |
| MD Grid, small | 1.995× → 2.044× | -2.4% | -10.3% to +7.1% | 2.013× to 2.228× |
| Merge Sort, small | 1.920× → 1.967× | -2.4% | -3.4% to -0.5% | 1.938× to 1.982× |
| Radix Sort, large | 1.869× → 1.862× | +0.4% | -0.6% to +1.0% | 1.851× to 1.881× |
| MD Grid, stock | 1.673× → 1.847× | -9.4% | -12.9% to -0.1% | 1.782× to 1.871× |
| Needleman–Wunsch, small | 1.796× → 1.784× | +0.7% | -4.7% to +5.9% | 1.736× to 1.865× |
| Radix Sort, stock | 1.783× → 1.784× | -0.1% | -1.1% to +1.2% | 1.760× to 1.797× |
| SpMV CRS, large | 1.630× → 1.767× | -7.8% | -29.5% to +4.3% | 1.569× to 2.288× |
| SpMV ELLPACK, small | 1.649× → 1.684× | -2.1% | -6.3% to +3.2% | 1.549× to 1.778× |
| Backprop, small | 1.666× → 1.670× | -0.3% | -1.1% to +0.6% | 1.654× to 1.674× |
| MD Grid, large | 1.657× → 1.663× | -0.4% | -5.6% to +6.9% | 1.542× to 1.682× |
| Backprop, stock | 1.645× → 1.643× | +0.1% | -0.5% to +0.4% | 1.638× to 1.651× |
| Backprop, large | 1.639× → 1.638× | 0.0% | -0.2% to +0.2% | 1.636× to 1.643× |
| Stencil 2D, large | 1.662× → 1.622× | +2.5% | -3.4% to +4.2% | 1.601× to 1.723× |
| Merge Sort, stock | 1.594× → 1.595× | 0.0% | -0.9% to +0.6% | 1.584× to 1.606× |
| MD KNN, small | 1.582× → 1.589× | -0.5% | -2.8% to +3.9% | 1.529× to 1.636× |
| SpMV CRS, small | 1.642× → 1.589× | +3.3% | -5.0% to +9.5% | 1.508× to 1.746× |
| Merge Sort, large | 1.500× → 1.504× | -0.3% | -0.6% to +0.3% | 1.490× to 1.510× |
| SpMV CRS, stock | 1.375× → 1.490× | -7.7% | -20.3% to +3.5% | 1.327× to 1.711× |
| SpMV ELLPACK, large | 1.535× → 1.470× | +4.4% | -2.4% to +8.2% | 1.406× to 1.580× |
| MD KNN, stock | 1.453× → 1.380× | +5.3% | -9.7% to +18.1% | 1.322× to 1.571× |
| Stencil 3D, large | 1.308× → 1.279× | +2.2% | -0.9% to +4.1% | 1.240× to 1.309× |
| Stencil 3D, small | 1.272× → 1.272× | 0.0% | -5.9% to +7.7% | 1.165× to 1.342× |
| MD KNN, large | 1.149× → 1.155× | -0.5% | -3.0% to +2.1% | 1.136× to 1.186× |
| Needleman–Wunsch, stock | 0.891× → 0.887× ✓ | +0.5% | -0.9% to +1.9% | 0.874× to 0.899× |
| Needleman–Wunsch, large | 0.731× → 0.733× ✓ | -0.3% | -1.1% to +0.7% | 0.726× to 0.739× |
| Stencil 3D, stock | 0.668× → 0.695× ✓ | -3.8% | -6.5% to +0.5% | 0.669× to 0.716× |
