# MachSuite optimization experiment a7606e57d6

A shared output base reduced the stock Stencil 2D main loop from 123 instructions to 107 for 24 results. Small and large have odd row strides, so only their final unbatched rows changed. Small entry improved 6.8% at the median, with a paired 95% interval from exactly 0.0% to +14.3%. Stock and large entry gains were inconclusive. Stock complete calls lost 4.0% at the median, also inconclusive. All 550 focused tests, 6,912 independent vector tests, and 1,544 linked recovery comparisons passed. Save this version and try sharing an address within each row so odd strides benefit from the main loop as well. No measured improvement excluded zero, and the 27 untouched executables did not influence the decision.

Compared 54ac4bcea9 and a7606e57d6 against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.251× → 1.252× (-0.1%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 2.238× → 2.288× | -2.2% | -20.2% to +15.5% | 2.069× to 2.500× |
| Stencil 2D, stock | 1.993× → 2.076× | -4.0% | -7.1% to +1.2% | 1.944× to 2.127× |
| MD Grid, small | 1.867× → 1.887× | -1.0% | -7.1% to +6.2% | 1.800× to 1.992× |
| SpMV CRS, small | 1.569× → 1.708× | -8.1% | -12.2% to +0.9% | 1.546× to 1.828× |
| SpMV ELLPACK, small | 1.572× → 1.571× | 0.0% | -6.8% to +6.3% | 1.507× to 1.702× |
| MD KNN, small | 1.607× → 1.564× | +2.7% | -4.4% to +6.4% | 1.521× to 1.648× |
| Radix Sort, small | 1.537× → 1.559× | -1.4% | -3.8% to +1.3% | 1.522× to 1.588× |
| Needleman–Wunsch, small | 1.526× → 1.549× | -1.5% | -9.2% to +6.7% | 1.454× to 1.619× |
| SpMV ELLPACK, stock | 1.478× → 1.521× | -2.8% | -9.3% to +5.8% | 1.400× to 1.629× |
| MD Grid, large | 1.522× → 1.484× | +2.5% | -8.0% to +13.9% | 1.340× to 1.524× |
| MD Grid, stock | 1.458× → 1.473× | -1.0% | -12.2% to +5.9% | 1.445× to 1.635× |
| Backprop, small | 1.444× → 1.441× | +0.2% | -0.8% to +1.0% | 1.434× to 1.456× |
| Backprop, stock | 1.414× → 1.417× | -0.2% | -0.4% to 0.0% | 1.415× to 1.420× |
| Backprop, large | 1.410× → 1.407× | +0.2% | -0.1% to +0.3% | 1.406× to 1.409× |
| Radix Sort, large | 1.378× → 1.383× | -0.3% | -1.8% to +0.6% | 1.372× to 1.399× |
| Stencil 3D, large | 1.301× → 1.313× | -0.9% | -2.5% to +1.8% | 1.286× to 1.337× |
| Stencil 2D, large | 1.273× → 1.289× | -1.2% | -3.4% to +0.9% | 1.264× to 1.329× |
| Radix Sort, stock | 1.250× → 1.250× | 0.0% | -1.4% to +1.6% | 1.230× to 1.265× |
| SpMV ELLPACK, large | 1.293× → 1.206× | +7.2% | +1.4% to +14.4% | 1.161× to 1.267× |
| Merge Sort, small | 1.151× → 1.154× | -0.3% | -3.3% to +3.1% | 1.130× to 1.187× |
| SpMV CRS, large | 1.125× → 1.091× | +3.1% | -5.7% to +13.3% | 1.033× to 1.202× |
| Stencil 2D, small | 1.067× → 1.057× | +0.9% | -9.8% to +11.6% | 0.962× to 1.156× |
| MD KNN, stock | 1.055× → 1.022× | +3.3% | +0.9% to +6.7% | 0.986× to 1.050× |
| MD KNN, large | 0.924× → 0.919× ✓ | +0.5% | -2.5% to +2.9% | 0.909× to 0.945× |
| Stencil 3D, small | 0.864× → 0.841× ✓ | +2.7% | -3.4% to +10.0% | 0.791× to 0.886× |
| Merge Sort, stock | 0.834× → 0.834× ✓ | 0.0% | -1.4% to +1.3% | 0.825× to 0.847× |
| Needleman–Wunsch, stock | 0.792× → 0.798× ✓ | -0.8% | -1.8% to +0.6% | 0.787× to 0.807× |
| Merge Sort, large | 0.778× → 0.778× ✓ | 0.0% | -0.4% to +0.6% | 0.775× to 0.781× |
| Stencil 3D, stock | 0.735× → 0.730× ✓ | +0.7% | -2.4% to +3.8% | 0.712× to 0.742× |
| Needleman–Wunsch, large | 0.694× → 0.692× ✓ | +0.3% | -0.5% to +1.8% | 0.679× to 0.697× |

## Compiled entry

Optimization geometric mean 1.335× → 1.332× (+0.3%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.762× → 2.585× | +6.8% | 0.0% to +14.3% | 2.333× to 2.750× |
| Stencil 2D, stock | 2.504× → 2.504× | 0.0% | -3.4% to +3.1% | 2.424× to 2.570× |
| SpMV ELLPACK, stock | 1.891× → 1.871× | +1.1% | -5.9% to +5.5% | 1.750× to 2.040× |
| MD Grid, small | 1.874× → 1.838× | +2.0% | -0.6% to +16.0% | 1.796× to 1.880× |
| SpMV CRS, stock | 1.762× → 1.772× | -0.5% | -12.4% to +5.5% | 1.717× to 2.000× |
| Needleman–Wunsch, small | 1.701× → 1.720× | -1.1% | -3.2% to +2.0% | 1.670× to 1.768× |
| Radix Sort, small | 1.518× → 1.540× | -1.4% | -2.8% to +1.2% | 1.519× to 1.561× |
| SpMV ELLPACK, small | 1.457× → 1.525× | -4.5% | -14.7% to +1.1% | 1.421× to 1.643× |
| Stencil 2D, large | 1.533× → 1.520× | +0.8% | -1.1% to +2.4% | 1.500× to 1.550× |
| SpMV CRS, small | 1.556× → 1.519× | +2.4% | -5.6% to +7.4% | 1.429× to 1.648× |
| MD Grid, large | 1.494× → 1.508× | -0.9% | -11.9% to +13.0% | 1.329× to 1.520× |
| SpMV CRS, large | 1.500× → 1.494× | +0.4% | -19.3% to +7.7% | 1.407× to 1.857× |
| SpMV ELLPACK, large | 1.452× → 1.488× | -2.4% | -10.4% to +8.0% | 1.399× to 1.581× |
| Backprop, small | 1.434× → 1.439× | -0.4% | -1.1% to +0.6% | 1.434× to 1.449× |
| MD Grid, stock | 1.458× → 1.424× | +2.4% | -8.4% to +10.1% | 1.401× to 1.562× |
| Backprop, stock | 1.418× → 1.414× | +0.3% | 0.0% to +0.4% | 1.413× to 1.417× |
| Backprop, large | 1.406× → 1.408× | -0.1% | -0.3% to +0.2% | 1.406× to 1.409× |
| Radix Sort, large | 1.358× → 1.379× | -1.5% | -2.3% to -0.1% | 1.361× to 1.390× |
| MD KNN, small | 1.328× → 1.321× | +0.6% | -3.9% to +4.7% | 1.284× to 1.384× |
| Radix Sort, stock | 1.302× → 1.298× | +0.3% | -0.5% to +1.1% | 1.286× to 1.305× |
| Stencil 3D, large | 1.295× → 1.289× | +0.5% | -0.9% to +1.8% | 1.274× to 1.308× |
| Stencil 3D, small | 1.189× → 1.162× | +2.3% | -4.4% to +7.3% | 1.105× to 1.239× |
| Merge Sort, small | 1.078× → 1.081× | -0.3% | -3.3% to +2.8% | 1.056× to 1.120× |
| MD KNN, stock | 1.048× → 1.048× | 0.0% | -3.4% to +3.8% | 1.019× to 1.073× |
| MD KNN, large | 0.900× → 0.896× ✓ | +0.4% | -2.0% to +1.8% | 0.887× to 0.914× |
| Needleman–Wunsch, stock | 0.887× → 0.876× ✓ | +1.3% | +0.2% to +2.7% | 0.865× to 0.888× |
| Merge Sort, stock | 0.801× → 0.805× ✓ | -0.5% | -2.5% to +1.0% | 0.787× to 0.819× |
| Needleman–Wunsch, large | 0.797× → 0.794× ✓ | +0.4% | -0.3% to +1.4% | 0.786× to 0.801× |
| Merge Sort, large | 0.773× → 0.773× ✓ | +0.1% | -0.4% to +0.5% | 0.771× to 0.775× |
| Stencil 3D, stock | 0.691× → 0.692× ✓ | -0.2% | -2.4% to +2.4% | 0.681× to 0.708× |
