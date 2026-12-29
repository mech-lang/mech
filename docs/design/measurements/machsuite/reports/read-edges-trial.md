# MachSuite optimization experiment 49bf598b74

A checked array read producing a scalar may sit between a projection and its first consuming branch. The source reference must remain live and the projected destination must remain unobserved. The read, bounds check and error origin stay in place. Deferring the three claims in MD Grid removes 810, 1,920 and 6,480 retain/release pairs across the three inputs. Linking verified both timing actors against both objects. All 622 focused tests and 282 original and decoded probes passed. Successful calls checked reference counts, including shared backing, and released all claims to zero before teardown. Twenty-four short-input calls reached the same bounds failure at origin 56 and all retries succeeded. Five of six medians improved. Across the three changed cases, complete calls improved 1.658× → 1.630× C (+1.7%) and compiled entry improved 1.554× → 1.514× C (+2.7%). Small complete calls improved 2.103× → 1.925× C (+9.3%) while stock complete calls moved 1.430× → 1.521× C (−6.0%). All six primary speedup intervals included zero. At two other fixed entry positions stock complete calls moved +9.6% and +13.0%, also unresolved. Preserve the implementation for composition with more work on the outer traversal. No supported gain or regression was established. Holdouts stay sealed.

Compared 4aec4a6f63 and 49bf598b74 against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.244× → 1.240× (+0.3%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.618× → 2.553× | +2.5% | -13.8% to +29.5% | 1.917× to 2.736× |
| MD Grid, small | 2.103× → 1.925× | +9.3% | -13.4% to +16.6% | 1.857× to 2.264× |
| Stencil 2D, stock | 1.915× → 1.884× | +1.6% | -1.9% to +5.3% | 1.711× to 1.937× |
| SpMV CRS, stock | 1.975× → 1.865× | +5.9% | -14.5% to +33.2% | 1.700× to 2.173× |
| SpMV ELLPACK, small | 1.691× → 1.676× | +0.9% | -5.8% to +9.1% | 1.544× to 1.783× |
| MD KNN, small | 1.525× → 1.631× | -6.5% | -9.6% to +0.5% | 1.528× to 1.667× |
| SpMV CRS, small | 1.610× → 1.563× | +3.0% | -5.6% to +9.2% | 1.471× to 1.710× |
| Needleman–Wunsch, small | 1.586× → 1.556× | +2.0% | -3.7% to +11.5% | 1.433× to 1.601× |
| MD Grid, stock | 1.430× → 1.521× | -6.0% | -11.6% to +11.8% | 1.372× to 1.614× |
| MD Grid, large | 1.515× → 1.478× | +2.5% | -9.6% to +17.5% | 1.283× to 1.494× |
| Radix Sort, small | 1.480× → 1.465× | +1.0% | -1.1% to +2.3% | 1.445× to 1.482× |
| SpMV ELLPACK, large | 1.319× → 1.335× | -1.2% | -7.5% to +8.8% | 1.241× to 1.407× |
| Stencil 2D, large | 1.297× → 1.320× | -1.7% | -4.4% to +1.6% | 1.295× to 1.359× |
| Stencil 3D, large | 1.308× → 1.315× | -0.5% | -2.8% to +2.2% | 1.296× to 1.354× |
| Radix Sort, large | 1.289× → 1.313× | -1.9% | -3.5% to +1.1% | 1.289× to 1.335× |
| Backprop, small | 1.227× → 1.229× | -0.2% | -1.3% to +0.8% | 1.223× to 1.241× |
| Backprop, stock | 1.202× → 1.202× | 0.0% | -0.4% to +0.4% | 1.199× to 1.208× |
| Backprop, large | 1.193× → 1.194× | -0.1% | -0.4% to +0.2% | 1.192× to 1.197× |
| Radix Sort, stock | 1.182× → 1.174× | +0.7% | -1.2% to +2.6% | 1.164× to 1.189× |
| Merge Sort, small | 1.122× → 1.137× | -1.3% | -3.1% to +0.8% | 1.124× to 1.161× |
| SpMV CRS, large | 1.101× → 1.116× | -1.3% | -12.3% to +6.1% | 1.057× to 1.274× |
| Stencil 2D, small | 1.075× → 1.057× | +1.8% | -4.2% to +5.4% | 1.018× to 1.118× |
| MD KNN, stock | 1.019× → 1.002× | +1.6% | -3.7% to +5.0% | 0.981× to 1.053× |
| MD KNN, large | 0.914× → 0.904× ✓ | +1.1% | -1.2% to +3.8% | 0.886× to 0.924× |
| Stencil 3D, small | 0.851× → 0.844× ✓ | +0.9% | -4.2% to +7.6% | 0.795× to 0.885× |
| Merge Sort, stock | 0.819× → 0.824× ✓ | -0.6% | -1.8% to +0.9% | 0.817× to 0.830× |
| Needleman–Wunsch, stock | 0.794× → 0.792× ✓ | +0.2% | -1.0% to +1.8% | 0.777× to 0.802× |
| Merge Sort, large | 0.776× → 0.777× ✓ | -0.1% | -0.6% to +0.4% | 0.774× to 0.780× |
| Stencil 3D, stock | 0.725× → 0.746× ✓ | -2.8% | -5.5% to +2.5% | 0.712× to 0.759× |
| Needleman–Wunsch, large | 0.696× → 0.695× ✓ | +0.1% | -0.6% to +1.3% | 0.682× to 0.699× |

## Compiled entry

Optimization geometric mean 1.290× → 1.276× (+1.1%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.380× → 2.409× | -1.2% | -4.7% to +6.2% | 2.159× to 2.501× |
| Stencil 2D, stock | 2.427× → 2.361× | +2.8% | -1.4% to +5.6% | 2.307× to 2.482× |
| SpMV ELLPACK, stock | 2.363× → 2.098× | +12.6% | -30.9% to +43.5% | 1.777× to 2.780× |
| Needleman–Wunsch, small | 1.727× → 1.726× | 0.0% | -3.0% to +2.7% | 1.684× to 1.760× |
| MD Grid, small | 1.740× → 1.693× | +2.8% | -2.0% to +12.9% | 1.667× to 1.782× |
| SpMV CRS, small | 1.626× → 1.608× | +1.1% | -8.7% to +19.1% | 1.429× to 1.704× |
| SpMV ELLPACK, small | 1.587× → 1.535× | +3.4% | -4.4% to +9.5% | 1.433× to 1.624× |
| Stencil 2D, large | 1.502× → 1.519× | -1.1% | -3.4% to +0.9% | 1.492× to 1.555× |
| MD Grid, large | 1.516× → 1.471× | +3.1% | -2.8% to +14.4% | 1.305× to 1.486× |
| Radix Sort, small | 1.461× → 1.451× | +0.7% | -2.1% to +3.2% | 1.429× to 1.479× |
| MD Grid, stock | 1.422× → 1.393× | +2.1% | -9.5% to +5.7% | 1.355× to 1.570× |
| SpMV ELLPACK, large | 1.431× → 1.377× | +3.9% | 0.0% to +9.6% | 1.328× to 1.415× |
| SpMV CRS, large | 1.411× → 1.329× | +6.2% | -7.3% to +17.5% | 1.267× to 1.474× |
| Radix Sort, large | 1.326× → 1.326× | 0.0% | -0.5% to +0.5% | 1.316× to 1.331× |
| Stencil 3D, large | 1.310× → 1.320× | -0.8% | -1.8% to +0.4% | 1.300× to 1.330× |
| MD KNN, small | 1.331× → 1.316× | +1.1% | -3.3% to +7.2% | 1.246× to 1.364× |
| Backprop, small | 1.228× → 1.232× | -0.3% | -1.2% to +1.1% | 1.227× to 1.243× |
| SpMV CRS, stock | 1.202× → 1.230× | -2.3% | -8.5% to +4.0% | 1.189× to 1.294× |
| Radix Sort, stock | 1.221× → 1.222× | -0.1% | -1.3% to +1.1% | 1.208× to 1.235× |
| Backprop, stock | 1.202× → 1.204× | -0.2% | -0.5% to +0.2% | 1.201× to 1.208× |
| Backprop, large | 1.192× → 1.192× | 0.0% | -0.2% to +0.2% | 1.191× to 1.195× |
| Stencil 3D, small | 1.156× → 1.169× | -1.1% | -9.3% to +5.9% | 1.102× to 1.238× |
| Merge Sort, small | 1.063× → 1.062× | 0.0% | -2.5% to +3.2% | 1.033× to 1.084× |
| MD KNN, stock | 1.053× → 1.048× | +0.5% | -2.9% to +2.4% | 1.028× to 1.078× |
| MD KNN, large | 0.888× → 0.897× ✓ | -1.0% | -2.4% to +1.2% | 0.881× to 0.910× |
| Needleman–Wunsch, stock | 0.889× → 0.886× ✓ | +0.3% | -0.9% to +2.6% | 0.863× to 0.899× |
| Merge Sort, stock | 0.807× → 0.806× ✓ | +0.1% | -2.1% to +1.9% | 0.799× to 0.825× |
| Needleman–Wunsch, large | 0.795× → 0.801× ✓ | -0.7% | -1.3% to 0.0% | 0.794× to 0.810× |
| Merge Sort, large | 0.772× → 0.769× ✓ | +0.3% | -0.2% to +0.6% | 0.767× to 0.771× |
| Stencil 3D, stock | 0.687× → 0.673× ✓ | +2.0% | -1.0% to +4.5% | 0.662× to 0.692× |

## Code placement sensitivity

The comparisons below relink the exact same measured objects at two fixed entry offsets. They do not replace the primary result.

| Case | Boundary | Offset | Mech/C | Speedup | Speedup 95% interval |
| --- | --- | --- | ---: | ---: | ---: |
| MD Grid, small | Entry | 2e00 | 1.963× → 1.906× | +3.0% | -11.8% to +15.2% |
| MD Grid, small | Entry | 2e80 | 1.898× → 1.909× | -0.6% | -11.1% to +14.0% |
| MD Grid, small | Complete | 2e00 | 2.034× → 2.119× | -4.0% | -10.0% to +13.4% |
| MD Grid, small | Complete | 2e80 | 2.060× → 2.071× | -0.5% | -10.9% to +12.2% |
| MD Grid, stock | Entry | 2e00 | 1.444× → 1.457× | -0.9% | -11.0% to +12.2% |
| MD Grid, stock | Entry | 2e80 | 1.456× → 1.557× | -6.5% | -11.1% to +5.6% |
| MD Grid, stock | Complete | 2e00 | 1.607× → 1.467× | +9.6% | -8.2% to +15.5% |
| MD Grid, stock | Complete | 2e80 | 1.661× → 1.470× | +13.0% | -3.9% to +18.9% |
