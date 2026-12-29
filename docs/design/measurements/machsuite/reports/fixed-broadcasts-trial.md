# MachSuite optimization experiment 38d98589bb

The MD KNN trial broadcasts fixed inputs once per private row. Four groups of four neighbors use three broadcasts in total instead of twelve, saving 837, 2,286 and 7,191 on the small, stock and large interiors. Each group still loads three vectors from the stack. Across these three changed cases, complete calls moved from 1.145× to 1.121× C (+2.1%) and compiled entry from 1.091× to 1.112× C (−1.9%). No individual improvement cleared the primary paired 95% interval. Large entry slowed from 0.871× to 0.902× C (−3.5%, interval −6.3% to −1.3%). At two alternative linked positions that loss was unresolved (+3.0% and −0.2%). Stock complete calls improved at one alternative position (+4.9%, interval +0.5% to +8.7%) but the other interval includes zero. This sensitivity limits causal attribution. All placements and the patch are retained for diagnosis. The original comparison determines selection. The three earlier Backprop changes stay in the compiler. All 622 focused tests, 50,688 standalone calls, 20,768 row checks and 336 linked recovery checks passed.

Compared 4aec4a6f63 and 38d98589bb against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.252× → 1.245× (+0.5%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.785× → 2.669× | +4.3% | -1.5% to +16.4% | 2.413× to 2.799× |
| Stencil 2D, stock | 1.994× → 1.925× | +3.5% | -0.9% to +5.2% | 1.790× to 2.013× |
| MD Grid, small | 1.908× → 1.883× | +1.3% | -6.4% to +13.4% | 1.820× to 2.017× |
| SpMV CRS, stock | 2.123× → 1.793× | +18.4% | +4.1% to +34.6% | 1.436× to 2.000× |
| SpMV CRS, small | 1.687× → 1.734× | -2.7% | -11.9% to +7.4% | 1.594× to 1.873× |
| SpMV ELLPACK, small | 1.657× → 1.656× | 0.0% | -8.0% to +7.2% | 1.567× to 1.817× |
| MD Grid, stock | 1.458× → 1.628× | -10.4% | -13.4% to -0.1% | 1.463× to 1.680× |
| MD KNN, small | 1.518× → 1.518× | 0.0% | -4.1% to +5.3% | 1.423× to 1.577× |
| MD Grid, large | 1.473× → 1.513× | -2.6% | -12.5% to +3.2% | 1.437× to 1.528× |
| Radix Sort, small | 1.475× → 1.497× | -1.4% | -4.2% to +1.4% | 1.459× to 1.528× |
| Needleman–Wunsch, small | 1.451× → 1.454× | -0.2% | -6.8% to +10.4% | 1.357× to 1.547× |
| SpMV ELLPACK, large | 1.382× → 1.360× | +1.6% | -7.0% to +8.0% | 1.273× to 1.455× |
| Stencil 3D, large | 1.319× → 1.324× | -0.4% | -3.0% to +3.4% | 1.284× to 1.344× |
| Radix Sort, large | 1.297× → 1.312× | -1.2% | -3.2% to +0.6% | 1.291× to 1.333× |
| Stencil 2D, large | 1.309× → 1.290× | +1.5% | -0.9% to +2.4% | 1.276× to 1.325× |
| Backprop, small | 1.240× → 1.238× | +0.2% | -0.4% to +1.2% | 1.227× to 1.244× |
| Backprop, stock | 1.203× → 1.205× | -0.1% | -0.4% to +0.2% | 1.202× to 1.207× |
| Backprop, large | 1.195× → 1.195× | 0.0% | -0.2% to +0.1% | 1.194× to 1.197× |
| Radix Sort, stock | 1.182× → 1.173× | +0.8% | -0.1% to +1.8% | 1.160× to 1.190× |
| Merge Sort, small | 1.173× → 1.149× | +2.1% | -0.3% to +4.7% | 1.131× to 1.170× |
| SpMV CRS, large | 1.140× → 1.130× | +0.8% | -12.9% to +7.7% | 1.076× to 1.261× |
| Stencil 2D, small | 1.056× → 1.075× | -1.7% | -5.1% to +3.7% | 1.019× to 1.125× |
| MD KNN, stock | 1.046× → 1.017× | +2.9% | -0.9% to +8.7% | 0.972× to 1.054× |
| MD KNN, large | 0.947× → 0.914× ✓ | +3.6% | -0.2% to +8.6% | 0.889× to 0.932× |
| Stencil 3D, small | 0.810× → 0.869× ✓ | -6.7% | -12.0% to +0.9% | 0.797× to 0.939× |
| Merge Sort, stock | 0.832× → 0.825× ✓ | +0.8% | -0.8% to +2.2% | 0.817× to 0.838× |
| Needleman–Wunsch, stock | 0.795× → 0.780× ✓ | +2.0% | +0.4% to +3.0% | 0.770× to 0.793× |
| Merge Sort, large | 0.780× → 0.778× ✓ | +0.2% | -0.2% to +0.6% | 0.775× to 0.781× |
| Stencil 3D, stock | 0.731× → 0.717× ✓ | +2.0% | -2.5% to +4.0% | 0.705× to 0.751× |
| Needleman–Wunsch, large | 0.695× → 0.692× ✓ | +0.5% | -0.7% to +1.0% | 0.686× to 0.699× |

## Compiled entry

Optimization geometric mean 1.305× → 1.312× (-0.5%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.412× → 2.667× | -9.6% | -35.0% to +33.0% | 1.922× to 2.861× |
| Stencil 2D, stock | 2.441× → 2.450× | -0.3% | -3.7% to +3.2% | 2.383× to 2.544× |
| Stencil 2D, small | 2.306× → 2.278× | +1.2% | -9.0% to +11.7% | 2.000× to 2.500× |
| MD Grid, small | 1.915× → 1.882× | +1.7% | -7.8% to +18.3% | 1.840× to 2.050× |
| Needleman–Wunsch, small | 1.735× → 1.744× | -0.5% | -3.2% to +2.2% | 1.697× to 1.775× |
| SpMV CRS, small | 1.642× → 1.696× | -3.2% | -10.2% to +9.6% | 1.567× to 1.863× |
| MD Grid, stock | 1.562× → 1.594× | -2.0% | -12.6% to +12.7% | 1.430× to 1.641× |
| SpMV ELLPACK, small | 1.604× → 1.552× | +3.3% | -3.3% to +10.5% | 1.434× to 1.678× |
| SpMV ELLPACK, large | 1.494× → 1.548× | -3.5% | -10.0% to +5.2% | 1.440× to 1.653× |
| Stencil 2D, large | 1.515× → 1.521× | -0.4% | -1.3% to +2.0% | 1.494× to 1.549× |
| MD Grid, large | 1.507× → 1.507× | 0.0% | -10.7% to +0.9% | 1.491× to 1.528× |
| Radix Sort, small | 1.451× → 1.441× | +0.7% | -1.8% to +2.7% | 1.422× to 1.475× |
| SpMV CRS, large | 1.403× → 1.396× | +0.5% | -6.4% to +19.2% | 1.358× to 1.511× |
| MD KNN, small | 1.374× → 1.374× | 0.0% | -4.5% to +6.2% | 1.308× to 1.429× |
| Radix Sort, large | 1.320× → 1.325× | -0.4% | -0.8% to +0.3% | 1.316× to 1.329× |
| Stencil 3D, large | 1.306× → 1.322× | -1.2% | -2.7% to +0.6% | 1.299× to 1.341× |
| Backprop, small | 1.230× → 1.240× | -0.8% | -1.3% to +0.2% | 1.228× to 1.247× |
| SpMV CRS, stock | 1.286× → 1.219× | +5.5% | -4.4% to +27.3% | 1.176× to 1.307× |
| Radix Sort, stock | 1.217× → 1.207× | +0.9% | -0.5% to +2.4% | 1.194× to 1.219× |
| Backprop, stock | 1.203× → 1.204× | 0.0% | -0.4% to +0.2% | 1.202× to 1.207× |
| Backprop, large | 1.193× → 1.193× | 0.0% | -0.3% to +0.3% | 1.190× to 1.196× |
| Stencil 3D, small | 1.184× → 1.184× | 0.0% | -6.4% to +4.7% | 1.105× to 1.256× |
| MD KNN, stock | 1.085× → 1.111× | -2.3% | -6.5% to +0.8% | 1.083× to 1.159× |
| Merge Sort, small | 1.053× → 1.065× | -1.1% | -3.3% to +1.4% | 1.044× to 1.086× |
| MD KNN, large | 0.871× → 0.902× ✓ | -3.5% | -6.3% to -1.3% | 0.884× to 0.920× |
| Needleman–Wunsch, stock | 0.868× → 0.874× ✓ | -0.6% | -1.9% to +1.4% | 0.865× to 0.884× |
| Merge Sort, stock | 0.806× → 0.808× ✓ | -0.3% | -1.5% to +1.1% | 0.800× to 0.817× |
| Needleman–Wunsch, large | 0.799× → 0.797× ✓ | +0.2% | -0.4% to +0.6% | 0.786× to 0.804× |
| Merge Sort, large | 0.772× → 0.770× ✓ | +0.3% | -0.2% to +0.7% | 0.768× to 0.772× |
| Stencil 3D, stock | 0.693× → 0.684× ✓ | +1.2% | -2.4% to +5.3% | 0.662× to 0.696× |

## Code placement sensitivity

The comparisons below relink the exact same measured objects at two fixed entry offsets. They do not replace the primary result.

| Case | Boundary | Offset | Mech/C | Speedup | Speedup 95% interval |
| --- | --- | --- | ---: | ---: | ---: |
| MD KNN, large | Entry | 2e00 | 0.927× → 0.900× ✓ | +3.0% | -0.6% to +5.0% |
| MD KNN, large | Entry | 2e80 | 0.914× → 0.916× ✓ | -0.2% | -2.1% to +3.3% |
| MD KNN, large | Complete | 2e00 | 0.959× → 0.957× ✓ | +0.2% | -1.3% to +3.1% |
| MD KNN, large | Complete | 2e80 | 0.956× → 0.942× ✓ | +1.5% | -1.2% to +3.5% |
| MD KNN, stock | Entry | 2e00 | 1.087× → 1.073× | +1.3% | -3.6% to +5.4% |
| MD KNN, stock | Entry | 2e80 | 1.077× → 1.036× | +4.0% | -1.8% to +8.7% |
| MD KNN, stock | Complete | 2e00 | 1.026× → 0.978× | +4.9% | +0.5% to +8.7% |
| MD KNN, stock | Complete | 2e80 | 1.057× → 1.019× | +3.7% | -0.4% to +8.6% |
